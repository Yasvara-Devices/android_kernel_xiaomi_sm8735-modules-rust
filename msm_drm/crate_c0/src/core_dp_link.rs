// ===========================================================================
// LAYER 1: Module Core Logic — dp_link
// Source: qcom/opensource/display-drivers/msm/dp/dp_link.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 68
unsafe extern "C" fn dp_link_get_audio_test_pattern(mut pattern: u32) -> *mut u8 {
    match ((pattern) as i128) {
        0 => '__kf_sw_1: {
            return ((b"AUDIO_TEST_PATTERN_OPERATOR_DEFINED\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"AUDIO_TEST_PATTERN_SAWTOOTH\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"unknown\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 80
unsafe extern "C" fn dp_link_get_audio_sample_rate(mut rate: u32) -> *mut u8 {
    match ((rate) as i128) {
        0 => '__kf_sw_1: {
            return ((b"AUDIO_SAMPLE_RATE_32_KHZ\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"AUDIO_SAMPLE_RATE_44_1_KHZ\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"AUDIO_SAMPLE_RATE_48_KHZ\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"AUDIO_SAMPLE_RATE_88_2_KHZ\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"AUDIO_SAMPLE_RATE_96_KHZ\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"AUDIO_SAMPLE_RATE_176_4_KHZ\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"AUDIO_SAMPLE_RATE_192_KHZ\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"unknown\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 102
unsafe extern "C" fn dp_link_get_period(mut link: *mut dp_link_private, mut addr: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut bp: u8 = 0 as u8;
    let mut data: u8 = 0 as u8;
    let mut param_len: u32 = 0 as u32;
    let mut max_audio_period: u32 = 0 as u32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit: {
        ret = (0 as i32);
        param_len = (((1 as i32)) as u32);
        max_audio_period = (((10 as i32)) as u32);
        if ((drm_dp_dpcd_read((*((*(link)).aux)).drm_aux, ((addr) as u32), (((((&raw mut (bp))) as *mut u8)) as *mut core::ffi::c_void), ((param_len) as u64))) < (((param_len) as i64))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to read test_audio_period (0x%x)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, addr);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read test_audio_period (0x%x)\n\0".as_ptr()) as *const u8), ((b"dp_link_get_period\0".as_ptr()) as *const u8), (*(get_current())).pid, addr) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        data = bp;
        data = ((((((data) as i32)) & ((15 as i32)))) as u8);
        if ((((((data) as i32)) as u32)) > (max_audio_period)) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]invalid test_audio_period_ch_1 = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((data) as i32));
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid test_audio_period_ch_1 = 0x%x\n\0".as_ptr()) as *const u8), ((b"dp_link_get_period\0".as_ptr()) as *const u8), (*(get_current())).pid, ((data) as i32)) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        ret = ((data) as i32);
    } // label: exit
    return ret;
    0 as i32
}

// source line 133
unsafe extern "C" fn dp_link_parse_audio_channel_period(mut link: *mut dp_link_private) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut dp_link_test_audio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_link_test_audio);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__6: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit: {
        ret = (0 as i32);
        req = (((&raw mut ((*(link)).dp_link).test_audio)) as *mut dp_link_test_audio);
        ret = dp_link_get_period(link, (627 as i32));
        if ((ret) == (((22 as i32)).wrapping_neg())) {
            break '__lbl_exit;
        }
        (*(req)).test_audio_period_ch_1 = ((ret) as u32);
        {
            {
                ipc_logging_context = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]test_audio_period_ch_1 = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ret);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]test_audio_period_ch_1 = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ret);
                } else {
                    (0 as i32);
                }
            }
        }
        ret = dp_link_get_period(link, (628 as i32));
        if ((ret) == (((22 as i32)).wrapping_neg())) {
            break '__lbl_exit;
        }
        (*(req)).test_audio_period_ch_2 = ((ret) as u32);
        {
            {
                ipc_logging_context__1 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]test_audio_period_ch_2 = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ret);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]test_audio_period_ch_2 = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ret);
                } else {
                    (0 as i32);
                }
            }
        }
        ret = dp_link_get_period(link, (629 as i32));
        if ((ret) == (((22 as i32)).wrapping_neg())) {
            break '__lbl_exit;
        }
        (*(req)).test_audio_period_ch_3 = ((ret) as u32);
        {
            {
                ipc_logging_context__2 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]test_audio_period_ch_3 = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ret);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]test_audio_period_ch_3 = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ret);
                } else {
                    (0 as i32);
                }
            }
        }
        ret = dp_link_get_period(link, (630 as i32));
        if ((ret) == (((22 as i32)).wrapping_neg())) {
            break '__lbl_exit;
        }
        (*(req)).test_audio_period_ch_4 = ((ret) as u32);
        {
            {
                ipc_logging_context__3 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__3, ((b"[d][%-4d]test_audio_period_ch_4 = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ret);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]test_audio_period_ch_4 = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ret);
                } else {
                    (0 as i32);
                }
            }
        }
        ret = dp_link_get_period(link, (631 as i32));
        if ((ret) == (((22 as i32)).wrapping_neg())) {
            break '__lbl_exit;
        }
        (*(req)).test_audio_period_ch_5 = ((ret) as u32);
        {
            {
                ipc_logging_context__4 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__4, ((b"[d][%-4d]test_audio_period_ch_5 = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ret);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]test_audio_period_ch_5 = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ret);
                } else {
                    (0 as i32);
                }
            }
        }
        ret = dp_link_get_period(link, (632 as i32));
        if ((ret) == (((22 as i32)).wrapping_neg())) {
            break '__lbl_exit;
        }
        (*(req)).test_audio_period_ch_6 = ((ret) as u32);
        {
            {
                ipc_logging_context__5 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__5, ((b"[d][%-4d]test_audio_period_ch_6 = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ret);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]test_audio_period_ch_6 = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ret);
                } else {
                    (0 as i32);
                }
            }
        }
        ret = dp_link_get_period(link, (633 as i32));
        if ((ret) == (((22 as i32)).wrapping_neg())) {
            break '__lbl_exit;
        }
        (*(req)).test_audio_period_ch_7 = ((ret) as u32);
        {
            {
                ipc_logging_context__6 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__6, ((b"[d][%-4d]test_audio_period_ch_7 = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ret);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]test_audio_period_ch_7 = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ret);
                } else {
                    (0 as i32);
                }
            }
        }
        ret = dp_link_get_period(link, (634 as i32));
        if ((ret) == (((22 as i32)).wrapping_neg())) {
            break '__lbl_exit;
        }
        (*(req)).test_audio_period_ch_8 = ((ret) as u32);
        {
            {
                ipc_logging_context__7 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__7, ((b"[d][%-4d]test_audio_period_ch_8 = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ret);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]test_audio_period_ch_8 = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ret);
                } else {
                    (0 as i32);
                }
            }
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 198
unsafe extern "C" fn dp_link_parse_audio_pattern_type(mut link: *mut dp_link_private) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut bp: u8 = 0 as u8;
    let mut data: u8 = 0 as u8;
    let mut rlen: i32 = 0 as i32;
    let mut param_len: i32 = 0 as i32;
    let mut max_audio_pattern_type: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit: {
        ret = (0 as i32);
        param_len = (1 as i32);
        max_audio_pattern_type = (1 as i32);
        rlen = ((drm_dp_dpcd_read((*((*(link)).aux)).drm_aux, (((626 as i32)) as u32), (((((&raw mut (bp))) as *mut u8)) as *mut core::ffi::c_void), ((param_len) as u64))) as i32);
        if ((rlen) < (param_len)) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to read link audio mode data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read link audio mode data\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_audio_pattern_type\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        data = bp;
        if ((((data) as i32)) > (max_audio_pattern_type)) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]invalid audio pattern type = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((data) as i32));
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid audio pattern type = 0x%x\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_audio_pattern_type\0".as_ptr()) as *const u8), (*(get_current())).pid, ((data) as i32)) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (((*(link)).dp_link).test_audio).test_audio_pattern_type = ((data) as u32);
        {
            {
                ipc_logging_context__2 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]audio pattern type = %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_link_get_audio_test_pattern(((data) as u32)));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]audio pattern type = %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_link_get_audio_test_pattern(((data) as u32)));
                } else {
                    (0 as i32);
                }
            }
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 230
unsafe extern "C" fn dp_link_parse_audio_mode(mut link: *mut dp_link_private) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut bp: u8 = 0 as u8;
    let mut data: u8 = 0 as u8;
    let mut rlen: i32 = 0 as i32;
    let mut param_len: i32 = 0 as i32;
    let mut max_audio_sampling_rate: i32 = 0 as i32;
    let mut max_audio_channel_count: i32 = 0 as i32;
    let mut sampling_rate: i32 = 0 as i32;
    let mut channel_count: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit: {
        ret = (0 as i32);
        param_len = (1 as i32);
        max_audio_sampling_rate = (6 as i32);
        max_audio_channel_count = (8 as i32);
        sampling_rate = (0 as i32);
        channel_count = (0 as i32);
        rlen = ((drm_dp_dpcd_read((*((*(link)).aux)).drm_aux, (((625 as i32)) as u32), (((((&raw mut (bp))) as *mut u8)) as *mut core::ffi::c_void), ((param_len) as u64))) as i32);
        if ((rlen) < (param_len)) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to read link audio mode data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read link audio mode data\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_audio_mode\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        data = bp;
        sampling_rate = ((((data) as i32)) & ((15 as i32)));
        if ((sampling_rate) > (max_audio_sampling_rate)) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]sampling rate (0x%x) greater than max (0x%x)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, sampling_rate, max_audio_sampling_rate);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]sampling rate (0x%x) greater than max (0x%x)\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_audio_mode\0".as_ptr()) as *const u8), (*(get_current())).pid, sampling_rate, max_audio_sampling_rate) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        channel_count = ((((((((data) as i32)) & ((240 as i32)))) >> (((4 as i32)) as u32))).wrapping_add((1 as i32)));
        if ((channel_count) > (max_audio_channel_count)) {
            {
                {
                    ipc_logging_context__2 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]channel_count (0x%x) greater than max (0x%x)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, channel_count, max_audio_channel_count);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]channel_count (0x%x) greater than max (0x%x)\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_audio_mode\0".as_ptr()) as *const u8), (*(get_current())).pid, channel_count, max_audio_channel_count) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (((*(link)).dp_link).test_audio).test_audio_sampling_rate = ((sampling_rate) as u32);
        (((*(link)).dp_link).test_audio).test_audio_channel_count = ((channel_count) as u32);
        {
            {
                ipc_logging_context__3 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__3, ((b"[d][%-4d]sampling_rate = %s, channel_count = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_link_get_audio_sample_rate(((sampling_rate) as u32)), channel_count);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]sampling_rate = %s, channel_count = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_link_get_audio_sample_rate(((sampling_rate) as u32)), channel_count);
                } else {
                    (0 as i32);
                }
            }
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 283
unsafe extern "C" fn dp_link_parse_audio_pattern_params(mut link: *mut dp_link_private) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        ret = (0 as i32);
        ret = dp_link_parse_audio_mode(link);
        if (ret) != 0 {
            break '__lbl_exit;
        }
        ret = dp_link_parse_audio_pattern_type(link);
        if (ret) != 0 {
            break '__lbl_exit;
        }
        ret = dp_link_parse_audio_channel_period(link);
    } // label: exit
    return ret;
    0 as i32
}

// source line 307
unsafe extern "C" fn dp_link_is_video_pattern_valid(mut pattern: u32) -> bool {
    match ((pattern) as i128) {
        0 | 1 | 2 | 3 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 320
unsafe extern "C" fn dp_link_video_pattern_to_string(mut test_video_pattern: u32) -> *mut u8 {
    match ((test_video_pattern) as i128) {
        0 => '__kf_sw_1: {
            return ((b"DP_NO_TEST_PATTERN\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"DP_COLOR_RAMP\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"DP_BLACK_AND_WHITE_VERTICAL_LINES\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"DP_COLOR_SQUARE\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"unknown\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 342
unsafe extern "C" fn dp_link_is_dynamic_range_valid(mut dr: u32) -> bool {
    match ((dr) as i128) {
        0 | 1 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 353
unsafe extern "C" fn dp_link_dynamic_range_to_string(mut dr: u32) -> *mut u8 {
    match ((dr) as i128) {
        0 => '__kf_sw_1: {
            return ((b"DP_DYNAMIC_RANGE_RGB_VESA\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"DP_DYNAMIC_RANGE_RGB_CEA\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"unknown\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 372
unsafe extern "C" fn dp_link_is_bit_depth_valid(mut tbd: u32) -> bool {
    match ((tbd) as i128) {
        0 | 32 | 64 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 385
unsafe extern "C" fn dp_link_bit_depth_to_string(mut tbd: u32) -> *mut u8 {
    match ((tbd) as i128) {
        0 => '__kf_sw_1: {
            return ((b"DP_TEST_BIT_DEPTH_6\0".as_ptr()) as *mut u8);
        },
        32 => '__kf_sw_1: {
            return ((b"DP_TEST_BIT_DEPTH_8\0".as_ptr()) as *mut u8);
        },
        64 => '__kf_sw_1: {
            return ((b"DP_TEST_BIT_DEPTH_10\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"unknown\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 400
unsafe extern "C" fn dp_link_parse_timing_params1(mut link: *mut dp_link_private, mut addr: i32, mut len: i32, mut val: *mut u32) -> i32 {
    let mut bp: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    let mut rlen: i32 = 0 as i32;
    if ((len) < ((2 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    rlen = ((drm_dp_dpcd_read((*((*(link)).aux)).drm_aux, ((addr) as u32), (((((&raw mut (bp))) as *mut u8)) as *mut core::ffi::c_void), ((len) as u64))) as i32);
    if ((rlen) < (len)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to read 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, addr);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read 0x%x\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_timing_params1\0".as_ptr()) as *const u8), (*(get_current())).pid, addr) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(val)) = (((((((*((((&raw mut (bp))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (bp))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    return (0 as i32);
}

// source line 421
unsafe extern "C" fn dp_link_parse_timing_params2(mut link: *mut dp_link_private, mut addr: i32, mut len: i32, mut val1: *mut u32, mut val2: *mut u32) -> i32 {
    let mut bp: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    let mut rlen: i32 = 0 as i32;
    if ((len) < ((2 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    rlen = ((drm_dp_dpcd_read((*((*(link)).aux)).drm_aux, ((addr) as u32), (((((&raw mut (bp))) as *mut u8)) as *mut core::ffi::c_void), ((len) as u64))) as i32);
    if ((rlen) < (len)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to read 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, addr);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read 0x%x\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_timing_params2\0".as_ptr()) as *const u8), (*(get_current())).pid, addr) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(val1)) = (((((((((*((((&raw mut (bp))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u64)) & ((128 as u64)))) >> (((7 as i32)) as u32))) as u32);
    (*(val2)) = (((((((*((((&raw mut (bp))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) | ((((((((*((((&raw mut (bp))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((127 as i32)))) << (((8 as i32)) as u32))))) as u32);
    return (0 as i32);
}

// source line 443
unsafe extern "C" fn dp_link_parse_timing_params3(mut link: *mut dp_link_private, mut addr: i32, mut val: *mut u32) -> i32 {
    let mut bp: u8 = 0 as u8;
    let mut len: u32 = (((1 as i32)) as u32);
    let mut rlen: i32 = ((drm_dp_dpcd_read((*((*(link)).aux)).drm_aux, ((addr) as u32), (((((&raw mut (bp))) as *mut u8)) as *mut core::ffi::c_void), ((len) as u64))) as i32);
    if ((rlen) < ((1 as i32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to read 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, addr);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read 0x%x\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_timing_params3\0".as_ptr()) as *const u8), (*(get_current())).pid, addr) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(val)) = ((bp) as u32);
    return (0 as i32);
}

// source line 467
unsafe extern "C" fn dp_link_parse_video_pattern_params(mut link: *mut dp_link_private) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut rlen: i32 = 0 as i32;
    let mut bp: u8 = 0 as u8;
    let mut data: u8 = 0 as u8;
    let mut dyn_range: u32 = 0 as u32;
    let mut param_len: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__6: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__8: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__9: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__10: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__11: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__12: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__13: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__14: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__15: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__16: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__17: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__18: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__19: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__20: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__21: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__22: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__23: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__24: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__25: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__26: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__27: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__28: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__29: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit: {
        ret = (0 as i32);
        param_len = (1 as i32);
        rlen = ((drm_dp_dpcd_read((*((*(link)).aux)).drm_aux, (((545 as i32)) as u32), (((((&raw mut (bp))) as *mut u8)) as *mut core::ffi::c_void), ((param_len) as u64))) as i32);
        if ((rlen) < (param_len)) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to read link video pattern\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read link video pattern\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_video_pattern_params\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        data = bp;
        if (!(dp_link_is_video_pattern_valid(((data) as u32)))) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]invalid link video pattern = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((data) as i32));
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid link video pattern = 0x%x\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_video_pattern_params\0".as_ptr()) as *const u8), (*(get_current())).pid, ((data) as i32)) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (((*(link)).dp_link).test_video).test_video_pattern = ((data) as u32);
        {
            {
                ipc_logging_context__2 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]link video pattern = 0x%x (%s)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_video_pattern, dp_link_video_pattern_to_string((((*(link)).dp_link).test_video).test_video_pattern));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]link video pattern = 0x%x (%s)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_video_pattern, dp_link_video_pattern_to_string((((*(link)).dp_link).test_video).test_video_pattern));
                } else {
                    (0 as i32);
                }
            }
        }
        rlen = ((drm_dp_dpcd_read((*((*(link)).aux)).drm_aux, (((562 as i32)) as u32), (((((&raw mut (bp))) as *mut u8)) as *mut core::ffi::c_void), ((param_len) as u64))) as i32);
        if ((rlen) < (param_len)) {
            {
                {
                    ipc_logging_context__3 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]failed to read link bit depth\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read link bit depth\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_video_pattern_params\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        data = bp;
        dyn_range = ((((((((data) as i32)) & ((8 as i32)))) >> (((3 as i32)) as u32))) as u32);
        if (!(dp_link_is_dynamic_range_valid(dyn_range))) {
            {
                {
                    ipc_logging_context__4 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__4, ((b"[e][%-4d]invalid link dynamic range = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dyn_range);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid link dynamic range = 0x%x\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_video_pattern_params\0".as_ptr()) as *const u8), (*(get_current())).pid, dyn_range) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (((*(link)).dp_link).test_video).test_dyn_range = dyn_range;
        {
            {
                ipc_logging_context__5 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__5, ((b"[d][%-4d]link dynamic range = 0x%x (%s)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_dyn_range, dp_link_dynamic_range_to_string((((*(link)).dp_link).test_video).test_dyn_range));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]link dynamic range = 0x%x (%s)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_dyn_range, dp_link_dynamic_range_to_string((((*(link)).dp_link).test_video).test_dyn_range));
                } else {
                    (0 as i32);
                }
            }
        }
        { let __old = data; let __nv = (__old & ((((224 as i32)) as u8))); data = __nv; __nv };
        if (!(dp_link_is_bit_depth_valid(((data) as u32)))) {
            {
                {
                    ipc_logging_context__6 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__6, ((b"[e][%-4d]invalid link bit depth = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((data) as i32));
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid link bit depth = 0x%x\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_video_pattern_params\0".as_ptr()) as *const u8), (*(get_current())).pid, ((data) as i32)) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (((*(link)).dp_link).test_video).test_bit_depth = ((data) as u32);
        {
            {
                ipc_logging_context__7 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__7, ((b"[d][%-4d]link bit depth = 0x%x (%s)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_bit_depth, dp_link_bit_depth_to_string((((*(link)).dp_link).test_video).test_bit_depth));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]link bit depth = 0x%x (%s)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_bit_depth, dp_link_bit_depth_to_string((((*(link)).dp_link).test_video).test_bit_depth));
                } else {
                    (0 as i32);
                }
            }
        }
        ret = dp_link_parse_timing_params1(link, (546 as i32), (2 as i32), (((&raw mut (((*(link)).dp_link).test_video).test_h_total)) as *mut u32));
        if (ret) != 0 {
            {
                {
                    ipc_logging_context__8 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__8, ((b"[e][%-4d]failed to parse test_h_total (DP_TEST_H_TOTAL_HI)\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to parse test_h_total (DP_TEST_H_TOTAL_HI)\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_video_pattern_params\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_exit;
        }
        {
            {
                ipc_logging_context__9 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__9, ((b"[d][%-4d]TEST_H_TOTAL = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_h_total);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TEST_H_TOTAL = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_h_total);
                } else {
                    (0 as i32);
                }
            }
        }
        ret = dp_link_parse_timing_params1(link, (548 as i32), (2 as i32), (((&raw mut (((*(link)).dp_link).test_video).test_v_total)) as *mut u32));
        if (ret) != 0 {
            {
                {
                    ipc_logging_context__10 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__10, ((b"[e][%-4d]failed to parse test_v_total (DP_TEST_V_TOTAL_HI)\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to parse test_v_total (DP_TEST_V_TOTAL_HI)\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_video_pattern_params\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_exit;
        }
        {
            {
                ipc_logging_context__11 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__11, ((b"[d][%-4d]TEST_V_TOTAL = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_v_total);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TEST_V_TOTAL = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_v_total);
                } else {
                    (0 as i32);
                }
            }
        }
        ret = dp_link_parse_timing_params1(link, (550 as i32), (2 as i32), (((&raw mut (((*(link)).dp_link).test_video).test_h_start)) as *mut u32));
        if (ret) != 0 {
            {
                {
                    ipc_logging_context__12 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__12, ((b"[e][%-4d]failed to parse test_h_start (DP_TEST_H_START_HI)\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to parse test_h_start (DP_TEST_H_START_HI)\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_video_pattern_params\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_exit;
        }
        {
            {
                ipc_logging_context__13 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__13, ((b"[d][%-4d]TEST_H_START = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_h_start);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TEST_H_START = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_h_start);
                } else {
                    (0 as i32);
                }
            }
        }
        ret = dp_link_parse_timing_params1(link, (552 as i32), (2 as i32), (((&raw mut (((*(link)).dp_link).test_video).test_v_start)) as *mut u32));
        if (ret) != 0 {
            {
                {
                    ipc_logging_context__14 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__14, ((b"[e][%-4d]failed to parse test_v_start (DP_TEST_V_START_HI)\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to parse test_v_start (DP_TEST_V_START_HI)\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_video_pattern_params\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_exit;
        }
        {
            {
                ipc_logging_context__15 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__15, ((b"[d][%-4d]TEST_V_START = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_v_start);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TEST_V_START = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_v_start);
                } else {
                    (0 as i32);
                }
            }
        }
        ret = dp_link_parse_timing_params2(link, (554 as i32), (2 as i32), (((&raw mut (((*(link)).dp_link).test_video).test_hsync_pol)) as *mut u32), (((&raw mut (((*(link)).dp_link).test_video).test_hsync_width)) as *mut u32));
        if (ret) != 0 {
            {
                {
                    ipc_logging_context__16 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__16, ((b"[e][%-4d]failed to parse (DP_TEST_HSYNC_HI)\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to parse (DP_TEST_HSYNC_HI)\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_video_pattern_params\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_exit;
        }
        {
            {
                ipc_logging_context__17 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__17, ((b"[d][%-4d]TEST_HSYNC_POL = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_hsync_pol);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TEST_HSYNC_POL = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_hsync_pol);
                } else {
                    (0 as i32);
                }
            }
        }
        {
            {
                ipc_logging_context__18 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__18, ((b"[d][%-4d]TEST_HSYNC_WIDTH = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_hsync_width);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TEST_HSYNC_WIDTH = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_hsync_width);
                } else {
                    (0 as i32);
                }
            }
        }
        ret = dp_link_parse_timing_params2(link, (556 as i32), (2 as i32), (((&raw mut (((*(link)).dp_link).test_video).test_vsync_pol)) as *mut u32), (((&raw mut (((*(link)).dp_link).test_video).test_vsync_width)) as *mut u32));
        if (ret) != 0 {
            {
                {
                    ipc_logging_context__19 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__19, ((b"[e][%-4d]failed to parse (DP_TEST_VSYNC_HI)\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to parse (DP_TEST_VSYNC_HI)\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_video_pattern_params\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_exit;
        }
        {
            {
                ipc_logging_context__20 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__20, ((b"[d][%-4d]TEST_VSYNC_POL = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_vsync_pol);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TEST_VSYNC_POL = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_vsync_pol);
                } else {
                    (0 as i32);
                }
            }
        }
        {
            {
                ipc_logging_context__21 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__21, ((b"[d][%-4d]TEST_VSYNC_WIDTH = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_vsync_width);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TEST_VSYNC_WIDTH = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_vsync_width);
                } else {
                    (0 as i32);
                }
            }
        }
        ret = dp_link_parse_timing_params1(link, (558 as i32), (2 as i32), (((&raw mut (((*(link)).dp_link).test_video).test_h_width)) as *mut u32));
        if (ret) != 0 {
            {
                {
                    ipc_logging_context__22 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__22, ((b"[e][%-4d]failed to parse test_h_width (DP_TEST_H_WIDTH_HI)\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to parse test_h_width (DP_TEST_H_WIDTH_HI)\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_video_pattern_params\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_exit;
        }
        {
            {
                ipc_logging_context__23 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__23, ((b"[d][%-4d]TEST_H_WIDTH = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_h_width);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TEST_H_WIDTH = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_h_width);
                } else {
                    (0 as i32);
                }
            }
        }
        ret = dp_link_parse_timing_params1(link, (560 as i32), (2 as i32), (((&raw mut (((*(link)).dp_link).test_video).test_v_height)) as *mut u32));
        if (ret) != 0 {
            {
                {
                    ipc_logging_context__24 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__24, ((b"[e][%-4d]failed to parse test_v_height (DP_TEST_V_HEIGHT_HI)\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to parse test_v_height (DP_TEST_V_HEIGHT_HI)\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_video_pattern_params\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_exit;
        }
        {
            {
                ipc_logging_context__25 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__25, ((b"[d][%-4d]TEST_V_HEIGHT = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_v_height);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TEST_V_HEIGHT = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_v_height);
                } else {
                    (0 as i32);
                }
            }
        }
        ret = dp_link_parse_timing_params3(link, (563 as i32), (((&raw mut (((*(link)).dp_link).test_video).test_rr_d)) as *mut u32));
        { let __lp = ((&raw mut (((*(link)).dp_link).test_video).test_rr_d)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((1 as i32)) as u32))); *__lp = __nv; __nv };
        if (ret) != 0 {
            {
                {
                    ipc_logging_context__26 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__26, ((b"[e][%-4d]failed to parse test_rr_d (DP_TEST_MISC1)\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to parse test_rr_d (DP_TEST_MISC1)\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_video_pattern_params\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_exit;
        }
        {
            {
                ipc_logging_context__27 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__27, ((b"[d][%-4d]TEST_REFRESH_DENOMINATOR = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_rr_d);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TEST_REFRESH_DENOMINATOR = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_rr_d);
                } else {
                    (0 as i32);
                }
            }
        }
        ret = dp_link_parse_timing_params3(link, (564 as i32), (((&raw mut (((*(link)).dp_link).test_video).test_rr_n)) as *mut u32));
        if (ret) != 0 {
            {
                {
                    ipc_logging_context__28 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__28, ((b"[e][%-4d]failed to parse test_rr_n (DP_TEST_REFRESH_RATE_NUMERATOR)\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to parse test_rr_n (DP_TEST_REFRESH_RATE_NUMERATOR)\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_video_pattern_params\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_exit;
        }
        {
            {
                ipc_logging_context__29 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__29, ((b"[d][%-4d]TEST_REFRESH_NUMERATOR = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_rr_n);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TEST_REFRESH_NUMERATOR = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_video).test_rr_n);
                } else {
                    (0 as i32);
                }
            }
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 638
unsafe extern "C" fn dp_link_parse_link_training_params(mut link: *mut dp_link_private) -> i32 {
    let mut bp: u8 = 0 as u8;
    let mut data: u8 = 0 as u8;
    let mut ret: i32 = 0 as i32;
    let mut rlen: i32 = 0 as i32;
    let mut param_len: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit: {
        ret = (0 as i32);
        param_len = (1 as i32);
        rlen = ((drm_dp_dpcd_read((*((*(link)).aux)).drm_aux, (((537 as i32)) as u32), (((((&raw mut (bp))) as *mut u8)) as *mut core::ffi::c_void), ((param_len) as u64))) as i32);
        if ((rlen) < (param_len)) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to read link rate\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read link rate\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_link_training_params\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        data = bp;
        if (!(is_link_rate_valid(((data) as u32)))) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]invalid link rate = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((data) as i32));
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid link rate = 0x%x\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_link_training_params\0".as_ptr()) as *const u8), (*(get_current())).pid, ((data) as i32)) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        ((*(link)).request).test_link_rate = ((data) as u32);
        {
            {
                ipc_logging_context__2 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]link rate = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(link)).request).test_link_rate);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]link rate = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(link)).request).test_link_rate);
                } else {
                    (0 as i32);
                }
            }
        }
        rlen = ((drm_dp_dpcd_read((*((*(link)).aux)).drm_aux, (((544 as i32)) as u32), (((((&raw mut (bp))) as *mut u8)) as *mut core::ffi::c_void), ((param_len) as u64))) as i32);
        if ((rlen) < (param_len)) {
            {
                {
                    ipc_logging_context__3 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]failed to read lane count\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read lane count\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_link_training_params\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        data = bp;
        { let __old = data; let __nv = (__old & ((((31 as i32)) as u8))); data = __nv; __nv };
        if (!(is_lane_count_valid(((data) as u32)))) {
            {
                {
                    ipc_logging_context__4 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__4, ((b"[e][%-4d]invalid lane count = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((data) as i32));
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid lane count = 0x%x\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_link_training_params\0".as_ptr()) as *const u8), (*(get_current())).pid, ((data) as i32)) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        ((*(link)).request).test_lane_count = ((data) as u32);
        {
            {
                ipc_logging_context__5 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__5, ((b"[d][%-4d]lane count = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(link)).request).test_lane_count);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]lane count = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(link)).request).test_lane_count);
                } else {
                    (0 as i32);
                }
            }
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 686
unsafe extern "C" fn dp_link_is_phy_test_pattern_supported(mut phy_test_pattern_sel: u32) -> bool {
    match ((phy_test_pattern_sel) as i128) {
        0 | 1 | 2 | 3 | 4 | 5 | 7 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 709
unsafe extern "C" fn dp_link_parse_phy_test_params(mut link: *mut dp_link_private) -> i32 {
    let mut bp: u8 = 0 as u8;
    let mut data: u8 = 0 as u8;
    let mut rlen: i32 = 0 as i32;
    let mut param_len: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        param_len = (1 as i32);
        ret = (0 as i32);
        rlen = ((drm_dp_dpcd_read((*((*(link)).aux)).drm_aux, (((584 as i32)) as u32), (((((&raw mut (bp))) as *mut u8)) as *mut core::ffi::c_void), ((param_len) as u64))) as i32);
        if ((rlen) < (param_len)) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to read phy link pattern\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read phy link pattern\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_phy_test_params\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        data = bp;
        (((*(link)).dp_link).phy_params).phy_test_pattern_sel = ((data) as u32);
        {
            {
                ipc_logging_context__1 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]phy_test_pattern_sel = %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_link_get_phy_test_pattern(((data) as u32)));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]phy_test_pattern_sel = %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_link_get_phy_test_pattern(((data) as u32)));
                } else {
                    (0 as i32);
                }
            }
        }
        if (!(dp_link_is_phy_test_pattern_supported(((data) as u32)))) {
            ret = ((22 as i32)).wrapping_neg();
        }
    } // label: end
    return ret;
    0 as i32
}

// source line 744
unsafe extern "C" fn dp_link_is_video_audio_test_requested(mut link: u32) -> bool {
    return ((((((((link) == ((((2 as i32)) as u32)))) || (((link) == ((((34 as i32)) as u32)))))) || (((link) == ((((32 as i32)) as u32)))))) || (((link) == ((((96 as i32)) as u32)))));
}

// source line 760
unsafe extern "C" fn dp_link_is_test_supported(mut test_requested: u32) -> bool {
    return ((((((((test_requested) == ((((1 as i32)) as u32)))) || (((test_requested) == ((((4 as i32)) as u32)))))) || (((test_requested) == ((((8 as i32)) as u32)))))) || ((((dp_link_is_video_audio_test_requested(test_requested)) as i32)) != 0));
}

// source line 768
unsafe extern "C" fn dp_link_is_test_edid_read(mut link: *mut dp_link_private) -> bool {
    return ((((*(link)).request).test_requested) == ((((4 as i32)) as u32)));
}

// source line 780
unsafe extern "C" fn dp_link_parse_request(mut link: *mut dp_link_private) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut bp: u8 = 0 as u8;
    let mut data: u8 = 0 as u8;
    let mut rlen: i32 = 0 as i32;
    let mut param_len: u32 = 0 as u32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        ret = (0 as i32);
        param_len = (((1 as i32)) as u32);
        rlen = ((drm_dp_dpcd_read((*((*(link)).aux)).drm_aux, (((513 as i32)) as u32), (((((&raw mut (bp))) as *mut u8)) as *mut core::ffi::c_void), ((param_len) as u64))) as i32);
        if ((((rlen) as u32)) < (param_len)) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]aux read failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]aux read failed\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_request\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        data = bp;
        if (!((((((data) as i32)) & ((2 as i32)))) != 0)) {
            return (0 as i32);
        }
        rlen = ((drm_dp_dpcd_read((*((*(link)).aux)).drm_aux, (((536 as i32)) as u32), (((((&raw mut (bp))) as *mut u8)) as *mut core::ffi::c_void), ((param_len) as u64))) as i32);
        if ((((rlen) as u32)) < (param_len)) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]aux read failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]aux read failed\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_request\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        data = bp;
        if (!(dp_link_is_test_supported(((data) as u32)))) {
            {
                {
                    ipc_logging_context__2 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]link 0x%x not supported\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((data) as i32));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]link 0x%x not supported\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((data) as i32));
                    } else {
                        (0 as i32);
                    }
                }
            }
            break '__lbl_end;
        }
        ((*(link)).request).test_requested = ((data) as u32);
        if ((((*(link)).request).test_requested) == ((((8 as i32)) as u32))) {
            ret = dp_link_parse_phy_test_params(link);
            if (ret) != 0 {
                break '__lbl_end;
            }
            ret = dp_link_parse_link_training_params(link);
        }
        if ((((*(link)).request).test_requested) == ((((1 as i32)) as u32))) {
            ret = dp_link_parse_link_training_params(link);
        }
        if dp_link_is_video_audio_test_requested(((*(link)).request).test_requested) {
            ret = dp_link_parse_video_pattern_params(link);
            if (ret) != 0 {
                break '__lbl_end;
            }
            ret = dp_link_parse_audio_pattern_params(link);
        }
    } // label: end
    if (ret) != 0 {
        ((*(link)).dp_link).test_response = (((2 as i32)) as u32);
    } else {
        if (!(dp_link_is_test_edid_read(link))) {
            ((*(link)).dp_link).test_response = (((1 as i32)) as u32);
        } else {
            ((*(link)).dp_link).test_response = (((4 as i32)) as u32);
        }
    }
    return ret;
    0 as i32
}

// source line 869
unsafe extern "C" fn dp_link_parse_sink_count(mut dp_link: *mut dp_link) -> i32 {
    let mut rlen: i32 = 0 as i32;
    let mut param_len: i32 = (1 as i32);
    let mut link: *mut dp_link_private = { {
}
(((((((dp_link) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_link_private) };
    rlen = ((drm_dp_dpcd_read((*((*(link)).aux)).drm_aux, (((512 as i32)) as u32), (((((&raw mut (((*(link)).dp_link).sink_count).count)) as *mut u32)) as *mut core::ffi::c_void), ((param_len) as u64))) as i32);
    if ((rlen) < (param_len)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to read sink count\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read sink count\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_sink_count\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    (((*(link)).dp_link).sink_count).cp_ready = ((((((*(link)).dp_link).sink_count).count) & ((((64 as i32)) as u32)))) != 0;
    (((*(link)).dp_link).sink_count).count = (((((((((*(link)).dp_link).sink_count).count) & ((((128 as i32)) as u32)))) >> (((1 as i32)) as u32))) | ((((((*(link)).dp_link).sink_count).count) & ((((63 as i32)) as u32)))));
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]sink_count = 0x%x, cp_ready = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).sink_count).count, (((((*(link)).dp_link).sink_count).cp_ready) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]sink_count = 0x%x, cp_ready = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).sink_count).count, (((((*(link)).dp_link).sink_count).cp_ready) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    return (0 as i32);
}

// source line 895
unsafe extern "C" fn dp_link_parse_sink_status_field(mut link: *mut dp_link_private) {
    let mut len: i32 = (0 as i32);
    (*(link)).prev_sink_count = (((*(link)).dp_link).sink_count).count;
    dp_link_parse_sink_count((((&raw mut (*(link)).dp_link)) as *mut dp_link));
    len = drm_dp_dpcd_read_link_status((*((*(link)).aux)).drm_aux, (((&raw mut (*(link)).link_status)) as *mut u8));
    if ((len) < ((6 as i32))) {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[e][%-4d]DP link status read failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]DP link status read failed\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_sink_status_field\0".as_ptr()) as *const u8), (*(get_current())).pid) };
    }
    dp_link_parse_request(link);
}

// source line 909
unsafe extern "C" fn dp_link_is_link_training_requested(mut link: *mut dp_link_private) -> bool {
    return ((((*(link)).request).test_requested) == ((((1 as i32)) as u32)));
}

// source line 925
unsafe extern "C" fn dp_link_process_link_training_request(mut link: *mut dp_link_private) -> i32 {
    if (!(dp_link_is_link_training_requested(link))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s link rate = 0x%x, lane count = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_link_get_test_name((((1 as i32)) as u32)), ((*(link)).request).test_link_rate, ((*(link)).request).test_lane_count);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s link rate = 0x%x, lane count = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_link_get_test_name((((1 as i32)) as u32)), ((*(link)).request).test_link_rate, ((*(link)).request).test_lane_count);
            } else {
                (0 as i32);
            }
        }
    }
    (((*(link)).dp_link).link_params).lane_count = ((*(link)).request).test_lane_count;
    (((*(link)).dp_link).link_params).bw_code = ((*(link)).request).test_link_rate;
    return (0 as i32);
}

// source line 941
unsafe extern "C" fn dp_link_send_test_response(mut dp_link: *mut dp_link) {
    let mut link: *mut dp_link_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_link_private);
    let mut response_len: u32 = (((1 as i32)) as u32);
    if (!(!(dp_link).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_link_send_test_response\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    link = { {
}
(((((((dp_link) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_link_private) };
    drm_dp_dpcd_write((*((*(link)).aux)).drm_aux, (((608 as i32)) as u32), (((((&raw mut (*(dp_link)).test_response)) as *mut u32)) as *mut core::ffi::c_void), ((response_len) as u64));
}

// source line 957
unsafe extern "C" fn dp_link_psm_config(mut dp_link: *mut dp_link, mut link_info: *mut drm_dp_link, mut enable: bool) -> i32 {
    let mut link: *mut dp_link_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_link_private);
    let mut ret: i32 = (0 as i32);
    if (!(!(dp_link).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid params\n\0".as_ptr()) as *const u8), ((b"dp_link_psm_config\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    link = { {
}
(((((((dp_link) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_link_private) };
    if enable {
        ret = dp_link_power_down((*((*(link)).aux)).drm_aux, link_info);
    } else {
        ret = dp_link_power_up((*((*(link)).aux)).drm_aux, link_info);
    }
    if (ret) != 0 {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Failed to %s low power mode\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((enable) as i32)) != 0 { ((b"enter\0".as_ptr()) as *mut u8) } else { ((b"exit\0".as_ptr()) as *mut u8) }));
        }
        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Failed to %s low power mode\n\0".as_ptr()) as *const u8), ((b"dp_link_psm_config\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((enable) as i32)) != 0 { ((b"enter\0".as_ptr()) as *mut u8) } else { ((b"exit\0".as_ptr()) as *mut u8) })) };
    }
    return ret;
}

// source line 982
unsafe extern "C" fn dp_link_send_edid_checksum(mut dp_link: *mut dp_link, mut checksum: u8) {
    let mut link: *mut dp_link_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_link_private);
    let mut response_len: u32 = (((1 as i32)) as u32);
    if (!(!(dp_link).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_link_send_edid_checksum\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    link = { {
}
(((((((dp_link) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_link_private) };
    drm_dp_dpcd_write((*((*(link)).aux)).drm_aux, (((609 as i32)) as u32), (((((&raw mut (checksum))) as *mut u8)) as *mut core::ffi::c_void), ((response_len) as u64));
}

// source line 998
unsafe extern "C" fn dp_link_parse_vx_px(mut link: *mut dp_link_private) -> i32 {
    let mut bp: u8 = 0 as u8;
    let mut data: u8 = 0 as u8;
    let mut param_len: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut v0: u32 = 0 as u32;
    let mut p0: u32 = 0 as u32;
    let mut v1: u32 = 0 as u32;
    let mut p1: u32 = 0 as u32;
    let mut v2: u32 = 0 as u32;
    let mut p2: u32 = 0 as u32;
    let mut v3: u32 = 0 as u32;
    let mut p3: u32 = 0 as u32;
    let mut rlen: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__6: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__8: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__9: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        param_len = (1 as i32);
        ret = (0 as i32);
        {
            {
                ipc_logging_context = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        rlen = ((drm_dp_dpcd_read((*((*(link)).aux)).drm_aux, (((518 as i32)) as u32), (((((&raw mut (bp))) as *mut u8)) as *mut core::ffi::c_void), ((param_len) as u64))) as i32);
        if ((rlen) < (param_len)) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]failed reading lanes 0/1\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed reading lanes 0/1\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_vx_px\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        data = bp;
        {
            {
                ipc_logging_context__2 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]lanes 0/1 (Byte 0x206): 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((data) as i32));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]lanes 0/1 (Byte 0x206): 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((data) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
        v0 = ((((((data) as i32)) & ((3 as i32)))) as u32);
        data = ((((((data) as i32)) >> (((2 as i32)) as u32))) as u8);
        p0 = ((((((data) as i32)) & ((3 as i32)))) as u32);
        data = ((((((data) as i32)) >> (((2 as i32)) as u32))) as u8);
        v1 = ((((((data) as i32)) & ((3 as i32)))) as u32);
        data = ((((((data) as i32)) >> (((2 as i32)) as u32))) as u8);
        p1 = ((((((data) as i32)) & ((3 as i32)))) as u32);
        data = ((((((data) as i32)) >> (((2 as i32)) as u32))) as u8);
        rlen = ((drm_dp_dpcd_read((*((*(link)).aux)).drm_aux, (((519 as i32)) as u32), (((((&raw mut (bp))) as *mut u8)) as *mut core::ffi::c_void), ((param_len) as u64))) as i32);
        if ((rlen) < (param_len)) {
            {
                {
                    ipc_logging_context__3 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]failed reading lanes 2/3\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed reading lanes 2/3\n\0".as_ptr()) as *const u8), ((b"dp_link_parse_vx_px\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        data = bp;
        {
            {
                ipc_logging_context__4 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__4, ((b"[d][%-4d]lanes 2/3 (Byte 0x207): 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((data) as i32));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]lanes 2/3 (Byte 0x207): 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((data) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
        v2 = ((((((data) as i32)) & ((3 as i32)))) as u32);
        data = ((((((data) as i32)) >> (((2 as i32)) as u32))) as u8);
        p2 = ((((((data) as i32)) & ((3 as i32)))) as u32);
        data = ((((((data) as i32)) >> (((2 as i32)) as u32))) as u8);
        v3 = ((((((data) as i32)) & ((3 as i32)))) as u32);
        data = ((((((data) as i32)) >> (((2 as i32)) as u32))) as u8);
        p3 = ((((((data) as i32)) & ((3 as i32)))) as u32);
        data = ((((((data) as i32)) >> (((2 as i32)) as u32))) as u8);
        {
            {
                ipc_logging_context__5 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__5, ((b"[d][%-4d]vx: 0=%d, 1=%d, 2=%d, 3=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, v0, v1, v2, v3);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]vx: 0=%d, 1=%d, 2=%d, 3=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, v0, v1, v2, v3);
                } else {
                    (0 as i32);
                }
            }
        }
        {
            {
                ipc_logging_context__6 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__6, ((b"[d][%-4d]px: 0=%d, 1=%d, 2=%d, 3=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, p0, p1, p2, p3);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]px: 0=%d, 1=%d, 2=%d, 3=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, p0, p1, p2, p3);
                } else {
                    (0 as i32);
                }
            }
        }
        {
            {
                ipc_logging_context__7 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__7, ((b"[d][%-4d]Current: v_level = 0x%x, p_level = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((((*(link)).dp_link).phy_params).v_level) as i32), (((((*(link)).dp_link).phy_params).p_level) as i32));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Current: v_level = 0x%x, p_level = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((((*(link)).dp_link).phy_params).v_level) as i32), (((((*(link)).dp_link).phy_params).p_level) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
        {
            {
                ipc_logging_context__8 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__8, ((b"[d][%-4d]Requested: v_level = 0x%x, p_level = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, v0, p0);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Requested: v_level = 0x%x, p_level = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, v0, p0);
                } else {
                    (0 as i32);
                }
            }
        }
        (((*(link)).dp_link).phy_params).v_level = ((v0) as u8);
        (((*(link)).dp_link).phy_params).p_level = ((p0) as u8);
        {
            {
                ipc_logging_context__9 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__9, ((b"[d][%-4d]Success\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Success\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
    } // label: end
    return ret;
    0 as i32
}

// source line 1080
unsafe extern "C" fn dp_link_process_phy_test_pattern_request(mut link: *mut dp_link_private) -> i32 {
    let mut test_link_rate: u32 = (0 as u32);
    let mut test_lane_count: u32 = (0 as u32);
    if (!((((((*(link)).request).test_requested) & ((((8 as i32)) as u32)))) != 0)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]no phy test\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]no phy test\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    test_link_rate = ((*(link)).request).test_link_rate;
    test_lane_count = ((*(link)).request).test_lane_count;
    if (((!(is_link_rate_valid(test_link_rate)))) || ((!(is_lane_count_valid(test_lane_count))))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid params: link rate = 0x%x, lane count = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, test_link_rate, test_lane_count);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid params: link rate = 0x%x, lane count = 0x%x\n\0".as_ptr()) as *const u8), ((b"dp_link_process_phy_test_pattern_request\0".as_ptr()) as *const u8), (*(get_current())).pid, test_link_rate, test_lane_count) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]start\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]start\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d]Current: bw_code = 0x%x, lane count = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).link_params).bw_code, (((*(link)).dp_link).link_params).lane_count);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]Current: bw_code = 0x%x, lane count = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).link_params).bw_code, (((*(link)).dp_link).link_params).lane_count) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]Current: bw_code = 0x%x, lane count = 0x%x\n\0".as_ptr()) as *const u8), ((b"dp_link_process_phy_test_pattern_request\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).link_params).bw_code, (((*(link)).dp_link).link_params).lane_count) };
            }
        }
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d]Requested: bw_code = 0x%x, lane count = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, test_link_rate, test_lane_count);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]Requested: bw_code = 0x%x, lane count = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, test_link_rate, test_lane_count) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]Requested: bw_code = 0x%x, lane count = 0x%x\n\0".as_ptr()) as *const u8), ((b"dp_link_process_phy_test_pattern_request\0".as_ptr()) as *const u8), (*(get_current())).pid, test_link_rate, test_lane_count) };
            }
        }
    }
    (((*(link)).dp_link).link_params).lane_count = ((*(link)).request).test_lane_count;
    (((*(link)).dp_link).link_params).bw_code = ((*(link)).request).test_link_rate;
    dp_link_parse_vx_px(link);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]end\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]end\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
    }
    return (0 as i32);
}

// source line 1119
unsafe extern "C" fn get_link_status(mut link_status: *mut u8, mut r: i32) -> u8 {
    return (*(link_status).wrapping_offset((((r).wrapping_sub((514 as i32)))) as isize));
}

// source line 1135
unsafe extern "C" fn dp_link_process_link_status_update(mut link: *mut dp_link_private) -> i32 {
    let mut channel_eq_done: bool = drm_dp_channel_eq_ok((((&raw mut (*(link)).link_status)) as *mut u8), (((((*(link)).dp_link).link_params).lane_count) as i32));
    let mut clock_recovery_done: bool = drm_dp_clock_recovery_ok((((&raw mut (*(link)).link_status)) as *mut u8), (((((*(link)).dp_link).link_params).lane_count) as i32));
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]channel_eq_done = %d, clock_recovery_done = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((channel_eq_done) as i32), ((clock_recovery_done) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]channel_eq_done = %d, clock_recovery_done = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((channel_eq_done) as i32), ((clock_recovery_done) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    if (((((channel_eq_done) as i32)) != 0) && ((((clock_recovery_done) as i32)) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1150
unsafe extern "C" fn dp_link_is_ds_port_status_changed(mut link: *mut dp_link_private) -> bool {
    if (((((get_link_status((((&raw mut (*(link)).link_status)) as *mut u8), (516 as i32))) as i32)) & ((64 as i32)))) != 0 {
        return ((1 as i32)) != 0;
    }
    if (((*(link)).prev_sink_count) != ((((*(link)).dp_link).sink_count).count)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1173
unsafe extern "C" fn dp_link_process_ds_port_status_change(mut link: *mut dp_link_private) -> i32 {
    if (!(dp_link_is_ds_port_status_changed(link))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(link)).prev_sink_count = (((*(link)).dp_link).sink_count).count;
    return (0 as i32);
}

// source line 1184
unsafe extern "C" fn dp_link_is_video_pattern_requested(mut link: *mut dp_link_private) -> bool {
    return (((((((*(link)).request).test_requested) & ((((2 as i32)) as u32)))) != 0) && ((!((((((*(link)).request).test_requested) & ((((64 as i32)) as u32)))) != 0))));
}

// source line 1191
unsafe extern "C" fn dp_link_is_audio_pattern_requested(mut link: *mut dp_link_private) -> bool {
    return (((((*(link)).request).test_requested) & ((((32 as i32)) as u32)))) != 0;
}

// source line 1206
unsafe extern "C" fn dp_link_process_video_pattern_request(mut link: *mut dp_link_private) -> i32 {
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        if (!(dp_link_is_video_pattern_requested(link))) {
            break '__lbl_end;
        }
        {
            {
                ipc_logging_context = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s: bit depth=%d(%d bpp) pattern=%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_link_get_test_name((((2 as i32)) as u32)), (((*(link)).dp_link).test_video).test_bit_depth, dp_link_bit_depth_to_bpp((((*(link)).dp_link).test_video).test_bit_depth), dp_link_video_pattern_to_string((((*(link)).dp_link).test_video).test_video_pattern));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: bit depth=%d(%d bpp) pattern=%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_link_get_test_name((((2 as i32)) as u32)), (((*(link)).dp_link).test_video).test_bit_depth, dp_link_bit_depth_to_bpp((((*(link)).dp_link).test_video).test_bit_depth), dp_link_video_pattern_to_string((((*(link)).dp_link).test_video).test_video_pattern));
                } else {
                    (0 as i32);
                }
            }
        }
        return (0 as i32);
    } // label: end
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 1233
unsafe extern "C" fn dp_link_process_audio_pattern_request(mut link: *mut dp_link_private) -> i32 {
    if (!(dp_link_is_audio_pattern_requested(link))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]sampling_rate=%s, channel_count=%d, pattern_type=%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_link_get_audio_sample_rate((((*(link)).dp_link).test_audio).test_audio_sampling_rate), (((*(link)).dp_link).test_audio).test_audio_channel_count, dp_link_get_audio_test_pattern((((*(link)).dp_link).test_audio).test_audio_pattern_type));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]sampling_rate=%s, channel_count=%d, pattern_type=%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_link_get_audio_sample_rate((((*(link)).dp_link).test_audio).test_audio_sampling_rate), (((*(link)).dp_link).test_audio).test_audio_channel_count, dp_link_get_audio_test_pattern((((*(link)).dp_link).test_audio).test_audio_pattern_type));
            } else {
                (0 as i32);
            }
        }
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]audio_period: ch1=0x%x, ch2=0x%x, ch3=0x%x, ch4=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_audio).test_audio_period_ch_1, (((*(link)).dp_link).test_audio).test_audio_period_ch_2, (((*(link)).dp_link).test_audio).test_audio_period_ch_3, (((*(link)).dp_link).test_audio).test_audio_period_ch_4);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]audio_period: ch1=0x%x, ch2=0x%x, ch3=0x%x, ch4=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_audio).test_audio_period_ch_1, (((*(link)).dp_link).test_audio).test_audio_period_ch_2, (((*(link)).dp_link).test_audio).test_audio_period_ch_3, (((*(link)).dp_link).test_audio).test_audio_period_ch_4);
            } else {
                (0 as i32);
            }
        }
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]audio_period: ch5=0x%x, ch6=0x%x, ch7=0x%x, ch8=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_audio).test_audio_period_ch_5, (((*(link)).dp_link).test_audio).test_audio_period_ch_6, (((*(link)).dp_link).test_audio).test_audio_period_ch_7, (((*(link)).dp_link).test_audio).test_audio_period_ch_8);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]audio_period: ch5=0x%x, ch6=0x%x, ch7=0x%x, ch8=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(link)).dp_link).test_audio).test_audio_period_ch_5, (((*(link)).dp_link).test_audio).test_audio_period_ch_6, (((*(link)).dp_link).test_audio).test_audio_period_ch_7, (((*(link)).dp_link).test_audio).test_audio_period_ch_8);
            } else {
                (0 as i32);
            }
        }
    }
    return (0 as i32);
}

// source line 1260
unsafe extern "C" fn dp_link_reset_data(mut link: *mut dp_link_private) {
    (*(link)).request = { let mut __init: dp_link_request = core::mem::zeroed();
__init.test_requested = (0 as u32);
__init };
    ((*(link)).dp_link).test_video = { let mut __init: dp_link_test_video = core::mem::zeroed();
__init.test_video_pattern = (0 as u32);
__init };
    (((*(link)).dp_link).test_video).test_bit_depth = (4294967295 as u32);
    ((*(link)).dp_link).test_audio = { let mut __init: dp_link_test_audio = core::mem::zeroed();
__init.test_audio_sampling_rate = (0 as u32);
__init };
    (((*(link)).dp_link).phy_params).phy_test_pattern_sel = (0 as u32);
    ((*(link)).dp_link).sink_request = (0 as u32);
    ((*(link)).dp_link).test_response = (0 as u32);
}

// source line 1279
unsafe extern "C" fn dp_link_process_request(mut dp_link: *mut dp_link) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut link: *mut dp_link_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_link_private);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit: {
        ret = (0 as i32);
        if (!(!(dp_link).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_link_process_request\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        link = { {
}
(((((((dp_link) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_link_private) };
        dp_link_reset_data(link);
        dp_link_parse_sink_status_field(link);
        if dp_link_is_test_edid_read(link) {
            { let __lp = ((&raw mut (*(dp_link)).sink_request)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
            break '__lbl_exit;
        }
        ret = dp_link_process_ds_port_status_change(link);
        if (!((ret) != 0)) {
            { let __lp = ((&raw mut (*(dp_link)).sink_request)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((512 as i32)) as u32))); *__lp = __nv; __nv };
            break '__lbl_exit;
        }
        ret = dp_link_process_link_training_request(link);
        if (!((ret) != 0)) {
            { let __lp = ((&raw mut (*(dp_link)).sink_request)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
            break '__lbl_exit;
        }
        ret = dp_link_process_phy_test_pattern_request(link);
        if (!((ret) != 0)) {
            { let __lp = ((&raw mut (*(dp_link)).sink_request)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
            break '__lbl_exit;
        }
        ret = dp_link_process_link_status_update(link);
        if (!((ret) != 0)) {
            { let __lp = ((&raw mut (*(dp_link)).sink_request)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u32))); *__lp = __nv; __nv };
            break '__lbl_exit;
        }
        ret = dp_link_process_video_pattern_request(link);
        if (!((ret) != 0)) {
            { let __lp = ((&raw mut (*(dp_link)).sink_request)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
            break '__lbl_exit;
        }
        ret = dp_link_process_audio_pattern_request(link);
        if (!((ret) != 0)) {
            { let __lp = ((&raw mut (*(dp_link)).sink_request)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u32))); *__lp = __nv; __nv };
            break '__lbl_exit;
        }
        {
            {
                ipc_logging_context__1 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]no test requested\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]no test requested\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        return ret;
    } // label: exit
    {
        {
            ipc_logging_context__2 = get_ipc_log_context();
            ipc_log_string(ipc_logging_context__2, ((b"[i][%-4d]event: %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_link_get_test_name((*(dp_link)).sink_request));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]event: %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_link_get_test_name((*(dp_link)).sink_request)) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]event: %s\n\0".as_ptr()) as *const u8), ((b"dp_link_process_request\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_link_get_test_name((*(dp_link)).sink_request)) };
            }
        }
    }
    return (0 as i32);
    0 as i32
}

// source line 1350
unsafe extern "C" fn dp_link_get_colorimetry_config(mut dp_link: *mut dp_link) -> i32 {
    let mut cc: u32 = 0 as u32;
    let mut dr: u32 = 0 as u32;
    let mut link: *mut dp_link_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_link_private);
    if (!(!(dp_link).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_link_get_colorimetry_config\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    link = { {
}
(((((((dp_link) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_link_private) };
    if dp_link_is_video_pattern_requested(link) {
        dr = (((*(link)).dp_link).test_video).test_dyn_range;
    } else {
        dr = (0 as u32);
    }
    match ((dr) as i128) {
        1 => '__kf_sw_1: {
            cc = (((4 as u64)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cc = (0 as u32);
        },
    }
    return ((cc) as i32);
}

// source line 1382
unsafe extern "C" fn dp_link_adjust_levels(mut dp_link: *mut dp_link, mut link_status: *mut u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut max: i32 = (0 as i32);
    let mut data: u8 = 0 as u8;
    let mut link: *mut dp_link_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_link_private);
    let mut buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut offset: u8 = (0 as u8);
    if (!(!(dp_link).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_link_adjust_levels\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    link = { {
}
(((((((dp_link) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_link_private) };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*(dp_link)).link_params).lane_count))) { break '__kf_loop_1; }
            data = drm_dp_get_adjust_request_voltage(link_status, i);
            { let __old = data; let __nv = ((((__old) as i32) >> (((0 as i32)) as u32)) as u8); data = __nv; __nv };
            offset = ((((i).wrapping_mul((2 as i32)))) as u8);
            if ((((offset) as u64)) < ((8u64))) {
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((offset) as isize)) = data;
            }
            if ((max) < (((data) as i32))) {
                max = ((data) as i32);
            }
        }
    }
    ((*(dp_link)).phy_params).v_level = ((max) as u8);
    max = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*(dp_link)).link_params).lane_count))) { break '__kf_loop_2; }
            data = drm_dp_get_adjust_request_pre_emphasis(link_status, i);
            { let __old = data; let __nv = ((((__old) as i32) >> (((3 as i32)) as u32)) as u8); data = __nv; __nv };
            offset = ((((((i).wrapping_mul((2 as i32)))).wrapping_add((1 as i32)))) as u8);
            if ((((offset) as u64)) < ((8u64))) {
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((offset) as isize)) = data;
            }
            if ((max) < (((data) as i32))) {
                max = ((data) as i32);
            }
        }
    }
    ((*(dp_link)).phy_params).p_level = ((max) as u8);
    print_hex_dump_debug(((b"[drm-dp] Req (VxPx): \0".as_ptr()) as *const u8), (0 as i32), (8 as i32), (2 as i32), (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), (8u64), ((0 as i32)) != 0);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Current (VxPx): 0x%x, 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((*(dp_link)).phy_params).v_level) as i32), ((((*(dp_link)).phy_params).p_level) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Current (VxPx): 0x%x, 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((*(dp_link)).phy_params).v_level) as i32), ((((*(dp_link)).phy_params).p_level) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    if ((((((*(dp_link)).phy_params).v_level) as i32)) > (((((*(dp_link)).phy_params).max_v_level) as i32))) {
        ((*(dp_link)).phy_params).v_level = ((*(dp_link)).phy_params).max_v_level;
    }
    if ((((((*(dp_link)).phy_params).p_level) as i32)) > (((((*(dp_link)).phy_params).max_p_level) as i32))) {
        ((*(dp_link)).phy_params).p_level = ((*(dp_link)).phy_params).max_p_level;
    }
    if ((((((((*(dp_link)).phy_params).p_level) as i32)) > ((1 as i32)))) && (((((((*(dp_link)).phy_params).v_level) as i32)) == ((2 as i32))))) {
        ((*(dp_link)).phy_params).p_level = (((1 as i32)) as u8);
    }
    if ((((((((*(dp_link)).phy_params).p_level) as i32)) > ((2 as i32)))) && (((((((*(dp_link)).phy_params).v_level) as i32)) == ((1 as i32))))) {
        ((*(dp_link)).phy_params).p_level = (((2 as i32)) as u8);
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Set (VxPx): 0x%x, 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((*(dp_link)).phy_params).v_level) as i32), ((((*(dp_link)).phy_params).p_level) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Set (VxPx): 0x%x, 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((*(dp_link)).phy_params).v_level) as i32), ((((*(dp_link)).phy_params).p_level) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    return (0 as i32);
}

// source line 1458
unsafe extern "C" fn dp_link_send_psm_request(mut dp_link: *mut dp_link, mut req: bool) -> i32 {
    let mut link: *mut dp_link_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_link_private);
    if (!(!(dp_link).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_link_send_psm_request\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    link = { {
}
(((((((dp_link) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_link_private) };
    return (0 as i32);
}

// source line 1472
unsafe extern "C" fn dp_link_get_test_bits_depth(mut dp_link: *mut dp_link, mut bpp: u32) -> u32 {
    let mut tbd: u32 = 0 as u32;
    match ((bpp) as i128) {
        18 => '__kf_sw_1: {
            tbd = (0 as u32);
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            tbd = (((32 as i32)) as u32);
            break '__kf_sw_1;
        },
        30 => '__kf_sw_1: {
            tbd = (((64 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            tbd = (4294967295 as u32);
            break '__kf_sw_1;
        },
    }
    if ((tbd) != ((4294967295 as u32))) {
        tbd = ((tbd) >> (((5 as i32)) as u32));
    }
    return tbd;
}

// source line 1513
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_link_probe(mut aux: *mut drm_dp_aux, mut link: *mut drm_dp_link) -> i32 {
    let mut values: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut ret: i32 = 0 as i32;
    memset(((link) as *mut core::ffi::c_void), (0 as i32), (24u64));
    ret = ((drm_dp_dpcd_read(aux, (0 as u32), (((((&raw mut (values))) as *mut u8)) as *mut core::ffi::c_void), (3u64))) as i32);
    if ((ret) < ((3 as i32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to probe link, ret:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ret);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to probe link, ret:%d\n\0".as_ptr()) as *const u8), ((b"dp_link_probe\0".as_ptr()) as *const u8), (*(get_current())).pid, ret) };
        }
        ret = ((5 as i32)).wrapping_neg();
    }
    (*(link)).revision = (*((((&raw mut (values))) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
    (*(link)).rate = ((drm_dp_bw_code_to_link_rate((*((((&raw mut (values))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)))) as u32);
    (*(link)).num_lanes = (((((((*((((&raw mut (values))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((31 as i32)))) as u32);
    if ((((((*((((&raw mut (values))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((128 as i32)))) != 0 {
        { let __lp = ((&raw mut (*(link)).capabilities)) as *mut u64; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u64))); *__lp = __nv; __nv };
    }
    return (0 as i32);
}

// source line 1543
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_link_power_up(mut aux: *mut drm_dp_aux, mut link: *mut drm_dp_link) -> i32 {
    let mut value: u8 = 0 as u8;
    let mut ret: i32 = 0 as i32;
    if (((((*(link)).revision) as i32)) < ((17 as i32))) {
        return (0 as i32);
    }
    ret = ((drm_dp_dpcd_readb(aux, (((1536 as i32)) as u32), (((&raw mut (value))) as *mut u8))) as i32);
    if ((ret) != ((1 as i32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to read sink power when powering up, ret:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ret);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read sink power when powering up, ret:%d\n\0".as_ptr()) as *const u8), ((b"dp_link_power_up\0".as_ptr()) as *const u8), (*(get_current())).pid, ret) };
        }
        return ((5 as i32)).wrapping_neg();
    }
    { let __old = value; let __nv = (__old & ((((!((3 as i32)))) as u8))); value = __nv; __nv };
    { let __old = value; let __nv = (__old | ((((1 as i32)) as u8))); value = __nv; __nv };
    ret = ((drm_dp_dpcd_writeb(aux, (((1536 as i32)) as u32), value)) as i32);
    if ((ret) != ((1 as i32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to power up[0x%x] sink, ret:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((value) as i32), ret);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to power up[0x%x] sink, ret:%d\n\0".as_ptr()) as *const u8), ((b"dp_link_power_up\0".as_ptr()) as *const u8), (*(get_current())).pid, ((value) as i32), ret) };
        }
        return ((5 as i32)).wrapping_neg();
    }
    usleep_range((((1000 as i32)) as u64), (((2000 as i32)) as u64));
    return (0 as i32);
}

// source line 1584
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_link_power_down(mut aux: *mut drm_dp_aux, mut link: *mut drm_dp_link) -> i32 {
    let mut value: u8 = 0 as u8;
    let mut ret: i32 = 0 as i32;
    if (((((*(link)).revision) as i32)) < ((17 as i32))) {
        return (0 as i32);
    }
    ret = ((drm_dp_dpcd_readb(aux, (((1536 as i32)) as u32), (((&raw mut (value))) as *mut u8))) as i32);
    if ((ret) != ((1 as i32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to read sink power when powering down, ret:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ret);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read sink power when powering down, ret:%d\n\0".as_ptr()) as *const u8), ((b"dp_link_power_down\0".as_ptr()) as *const u8), (*(get_current())).pid, ret) };
        }
        return ((5 as i32)).wrapping_neg();
    }
    { let __old = value; let __nv = (__old & ((((!((3 as i32)))) as u8))); value = __nv; __nv };
    { let __old = value; let __nv = (__old | ((((2 as i32)) as u8))); value = __nv; __nv };
    ret = ((drm_dp_dpcd_writeb(aux, (((1536 as i32)) as u32), value)) as i32);
    if ((ret) != ((1 as i32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to power down[0x%x] sink, ret:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((value) as i32), ret);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to power down[0x%x] sink, ret:%d\n\0".as_ptr()) as *const u8), ((b"dp_link_power_down\0".as_ptr()) as *const u8), (*(get_current())).pid, ((value) as i32), ret) };
        }
        return ((5 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1618
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_link_configure(mut aux: *mut drm_dp_aux, mut link: *mut drm_dp_link) -> i32 {
    let mut values: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    let mut ret: i32 = 0 as i32;
    (*((((&raw mut (values))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = drm_dp_link_rate_to_bw_code((((*(link)).rate) as i32));
    (*((((&raw mut (values))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((*(link)).num_lanes) as u8);
    if ((((*(link)).capabilities) & ((((1 as i32)) as u64)))) != 0 {
        { let __lp = ((((((&raw mut (values))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u8))); *__lp = __nv; __nv };
    }
    ret = ((drm_dp_dpcd_write(aux, (((256 as i32)) as u32), (((((&raw mut (values))) as *mut u8)) as *mut core::ffi::c_void), (2u64))) as i32);
    if ((ret) != ((2 as i32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to configure link, ret:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ret);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to configure link, ret:%d\n\0".as_ptr()) as *const u8), ((b"dp_link_configure\0".as_ptr()) as *const u8), (*(get_current())).pid, ret) };
        }
        return ((5 as i32)).wrapping_neg();
    }
    ret = ((drm_dp_dpcd_readb(aux, (((1 as i32)) as u32), (((((((&raw mut (values))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8))) as i32);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    if (!(((*((((&raw mut (values))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) != 0)) {
        drm_dp_dpcd_writeb(aux, (((277 as i32)) as u32), (((6 as i32)) as u8));
    }
    return (0 as i32);
}

// source line 1649
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_link_get(mut dev: *mut device, mut aux: *mut dp_aux, mut dp_core_revision: u32) -> *mut dp_link {
    let mut rc: i32 = 0 as i32;
    let mut link: *mut dp_link_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_link_private);
    let mut dp_link: *mut dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_link);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error: {
        rc = (0 as i32);
        if (((!(!(dev).is_null()))) || ((!(!(aux).is_null())))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_link_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        link = ((devm_kzalloc(dev, (256u64), (3264 as u32))) as *mut dp_link_private);
        if (!(!(link).is_null())) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (*(link)).dev = dev;
        (*(link)).aux = aux;
        dp_link = (((&raw mut (*(link)).dp_link)) as *mut dp_link);
        if ((dp_core_revision) >= ((((268566531 as i32)) as u32))) {
            ((*(dp_link)).phy_params).max_v_level = (((3 as i32)) as u8);
        } else {
            ((*(dp_link)).phy_params).max_v_level = (((2 as i32)) as u8);
        }
        ((*(dp_link)).phy_params).max_p_level = (((3 as i32)) as u8);
        (*(dp_link)).process_request = Some(dp_link_process_request);
        (*(dp_link)).get_test_bits_depth = Some(dp_link_get_test_bits_depth);
        (*(dp_link)).get_colorimetry_config = Some(dp_link_get_colorimetry_config);
        (*(dp_link)).adjust_levels = Some(dp_link_adjust_levels);
        (*(dp_link)).send_psm_request = Some(dp_link_send_psm_request);
        (*(dp_link)).send_test_response = Some(dp_link_send_test_response);
        (*(dp_link)).psm_config = Some(dp_link_psm_config);
        (*(dp_link)).send_edid_checksum = Some(dp_link_send_edid_checksum);
        return dp_link;
    } // label: error
    return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut dp_link);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_link)
}

// source line 1693
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_link_put(mut dp_link: *mut dp_link) {
    let mut link: *mut dp_link_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_link_private);
    if (!(!(dp_link).is_null())) {
        return;
    }
    link = { {
}
(((((((dp_link) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_link_private) };
    devm_kfree((*(link)).dev, ((link) as *const core::ffi::c_void));
}

