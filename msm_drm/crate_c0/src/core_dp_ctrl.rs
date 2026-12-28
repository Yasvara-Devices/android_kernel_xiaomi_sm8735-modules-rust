// ===========================================================================
// LAYER 1: Module Core Logic — dp_ctrl
// Source: qcom/opensource/display-drivers/msm/dp/dp_ctrl.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c0_t19_init_completion"]
    fn init_completion(x: *mut completion);
}

// source line 99
unsafe extern "C" fn dp_ctrl_idle_patterns_sent(mut ctrl: *mut dp_ctrl_private) {
    complete((((&raw mut (*(ctrl)).idle_comp)) as *mut completion));
}

// source line 104
unsafe extern "C" fn dp_ctrl_video_ready(mut ctrl: *mut dp_ctrl_private) {
    complete((((&raw mut (*(ctrl)).video_comp)) as *mut completion));
}

// source line 109
unsafe extern "C" fn dp_ctrl_abort(mut dp_ctrl: *mut dp_ctrl, mut abort: bool) {
    let mut ctrl: *mut dp_ctrl_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ctrl_private);
    if (!(!(dp_ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid input data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid input data\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_abort\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    ctrl = { {
}
(((((((dp_ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_ctrl_private) };
    atomic_set((((&raw mut (*(ctrl)).aborted)) as *mut atomic_t), ((abort) as i32));
}

// source line 123
unsafe extern "C" fn dp_ctrl_state_ctrl(mut ctrl: *mut dp_ctrl_private, mut state: u32) {
    (((*((*(ctrl)).catalog)).state_ctrl).unwrap_unchecked())((*(ctrl)).catalog, state);
}

// source line 128
unsafe extern "C" fn dp_ctrl_push_idle(mut ctrl: *mut dp_ctrl_private, mut strm: u32) {
    let mut idle_pattern_completion_timeout_ms: i32 = 0 as i32;
    let mut state: u32 = 0 as u32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_trigger_idle: {
        idle_pattern_completion_timeout_ms = (30 as i32);
        state = (0 as u32);
        if (!((*(ctrl)).power_on)) {
            return;
        }
        if (!((*(ctrl)).mst_mode)) {
            state = (((256 as u64)) as u32);
            break '__lbl_trigger_idle;
        }
        if ((strm) >= ((((2 as i32)) as u32))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]mst push idle, invalid stream:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, strm);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]mst push idle, invalid stream:%d\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_push_idle\0".as_ptr()) as *const u8), (*(get_current())).pid, strm) };
            }
            return;
        }
        { let __old = state; let __nv = (__old | ((((if ((strm) == ((0 as u32))) { (4096 as u64) } else { (16384 as u64) })) as u32))); state = __nv; __nv };
    } // label: trigger_idle
    reinit_completion((((&raw mut (*(ctrl)).idle_comp)) as *mut completion));
    dp_ctrl_state_ctrl(ctrl, state);
    if (!((wait_for_completion_timeout((((&raw mut (*(ctrl)).idle_comp)) as *mut completion), ((idle_pattern_completion_timeout_ms) as u64))) != 0)) {
        {
            ipc_logging_context__1 = get_ipc_log_context();
            ipc_log_string(ipc_logging_context__1, ((b"[w][%-4d]time out\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]time out\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_push_idle\0".as_ptr()) as *const u8), (*(get_current())).pid) };
    } else {
        {
            ipc_logging_context__2 = get_ipc_log_context();
            ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]mainlink off done\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mainlink off done\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 168
unsafe extern "C" fn dp_ctrl_configure_source_link_params(mut ctrl: *mut dp_ctrl_private, mut enable: bool) {
    if (!((((*((*(ctrl)).power)).clk_status).unwrap_unchecked())((*(ctrl)).power, (((5 as i32)) as u32)))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[w][%-4d]DP link clocks are off\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]DP link clocks are off\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_configure_source_link_params\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if (!((((*((*(ctrl)).power)).clk_status).unwrap_unchecked())((*(ctrl)).power, (0 as u32)))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[w][%-4d]DP core clocks are off\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]DP core clocks are off\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_configure_source_link_params\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if enable {
        (((*((*(ctrl)).catalog)).lane_mapping).unwrap_unchecked())((*(ctrl)).catalog, (*(ctrl)).orientation, (((&raw mut (*((*(ctrl)).parser)).l_map)) as *mut u8));
        (((*((*(ctrl)).catalog)).lane_pnswap).unwrap_unchecked())((*(ctrl)).catalog, (*((*(ctrl)).parser)).l_pnswap);
        (((*((*(ctrl)).catalog)).mst_config).unwrap_unchecked())((*(ctrl)).catalog, (*(ctrl)).mst_mode);
        (((*((*(ctrl)).catalog)).config_ctrl).unwrap_unchecked())((*(ctrl)).catalog, ((((*((*(ctrl)).link)).link_params).lane_count) as u8));
        (((*((*(ctrl)).catalog)).mainlink_levels).unwrap_unchecked())((*(ctrl)).catalog, ((((*((*(ctrl)).link)).link_params).lane_count) as u8));
        (((*((*(ctrl)).catalog)).mainlink_ctrl).unwrap_unchecked())((*(ctrl)).catalog, ((1 as i32)) != 0);
    } else {
        (((*((*(ctrl)).catalog)).mainlink_ctrl).unwrap_unchecked())((*(ctrl)).catalog, ((0 as i32)) != 0);
    }
}

// source line 197
unsafe extern "C" fn dp_ctrl_wait4video_ready(mut ctrl: *mut dp_ctrl_private) {
    if (!((wait_for_completion_timeout((((&raw mut (*(ctrl)).video_comp)) as *mut completion), (((150 as i32)) as u64))) != 0)) {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[w][%-4d]SEND_VIDEO time out\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]SEND_VIDEO time out\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_wait4video_ready\0".as_ptr()) as *const u8), (*(get_current())).pid) };
    } else {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]SEND_VIDEO triggered\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]SEND_VIDEO triggered\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 205
unsafe extern "C" fn dp_ctrl_update_sink_vx_px(mut ctrl: *mut dp_ctrl_private) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut buf: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut v_level: u8 = ((*((*(ctrl)).link)).phy_params).v_level;
    let mut p_level: u8 = ((*((*(ctrl)).link)).phy_params).p_level;
    let mut size: u8 = (({ let mut __UNIQUE_ID_x__719: u8 = (((4u64)) as u8);
let mut __UNIQUE_ID_y__720: u8 = ((((*((*(ctrl)).link)).link_params).lane_count) as u8);
(if ((((__UNIQUE_ID_x__719) as i32)) < (((__UNIQUE_ID_y__720) as i32))) { ((__UNIQUE_ID_x__719) as i32) } else { ((__UNIQUE_ID_y__720) as i32) }) }) as u8);
    let mut max_level_reached: u32 = (0 as u32);
    if ((((v_level) as i32)) == (((((*((*(ctrl)).link)).phy_params).max_v_level) as i32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]max voltage swing level reached %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((v_level) as i32));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]max voltage swing level reached %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((v_level) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
        { let __old = max_level_reached; let __nv = (__old | ((((4 as i32)) as u32))); max_level_reached = __nv; __nv };
    }
    if ((((p_level) as i32)) == (((((*((*(ctrl)).link)).phy_params).max_p_level) as i32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]max pre-emphasis level reached %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((p_level) as i32));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]max pre-emphasis level reached %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((p_level) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
        { let __old = max_level_reached; let __nv = (__old | ((((32 as i32)) as u32))); max_level_reached = __nv; __nv };
    }
    { let __old = p_level; let __nv = ((((__old) as i32) << (((3 as i32)) as u32)) as u8); p_level = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((size) as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((i) as isize)) = ((((((((((v_level) as i32)) | (((p_level) as i32)))) as u32)) | (max_level_reached))) as u8);
        }
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]lanes: %d, swing: 0x%x, pre-emp: 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((size) as i32), ((v_level) as i32), ((p_level) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]lanes: %d, swing: 0x%x, pre-emp: 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((size) as i32), ((v_level) as i32), ((p_level) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    ret = ((drm_dp_dpcd_write((*((*(ctrl)).aux)).drm_aux, (((259 as i32)) as u32), (((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((size) as u64))) as i32);
    return (if ((ret) <= ((0 as i32))) { ((22 as i32)).wrapping_neg() } else { (0 as i32) });
}

// source line 238
unsafe extern "C" fn dp_ctrl_update_hw_vx_px(mut ctrl: *mut dp_ctrl_private) {
    let mut link: *mut dp_link = (*(ctrl)).link;
    let mut high: bool = ((0 as i32)) != 0;
    if ((((((*((*(ctrl)).link)).link_params).bw_code) == ((((20 as i32)) as u32)))) || (((((*((*(ctrl)).link)).link_params).bw_code) == ((((30 as i32)) as u32))))) {
        high = ((1 as i32)) != 0;
    }
    (((*((*(ctrl)).catalog)).update_vx_px).unwrap_unchecked())((*(ctrl)).catalog, ((*(link)).phy_params).v_level, ((*(link)).phy_params).p_level, high);
}

// source line 251
unsafe extern "C" fn dp_ctrl_update_sink_pattern(mut ctrl: *mut dp_ctrl_private, mut pattern: u8) -> i32 {
    let mut buf: u8 = pattern;
    let mut ret: i32 = 0 as i32;
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]sink: pattern=%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((pattern) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]sink: pattern=%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((pattern) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    if (((((pattern) as i32)) != 0) && (((((pattern) as i32)) != ((7 as i32))))) {
        { let __old = buf; let __nv = (__old | ((((32 as i32)) as u8))); buf = __nv; __nv };
    }
    ret = ((drm_dp_dpcd_writeb((*((*(ctrl)).aux)).drm_aux, (((258 as i32)) as u32), buf)) as i32);
    return (if ((ret) <= ((0 as i32))) { ((22 as i32)).wrapping_neg() } else { (0 as i32) });
}

// source line 267
unsafe extern "C" fn dp_ctrl_read_link_status(mut ctrl: *mut dp_ctrl_private, mut link_status: *mut u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut len: i32 = 0 as i32;
    len = drm_dp_dpcd_read_link_status((*((*(ctrl)).aux)).drm_aux, link_status);
    if ((len) != ((6 as i32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]DP link status read failed, err: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, len);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]DP link status read failed, err: %d\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_read_link_status\0".as_ptr()) as *const u8), (*(get_current())).pid, len) };
        }
        ret = len;
    }
    return ret;
}

// source line 281
unsafe extern "C" fn dp_ctrl_lane_count_down_shift(mut ctrl: *mut dp_ctrl_private) -> i32 {
    let mut ret: i32 = ((11 as i32)).wrapping_neg();
    let mut lanes: u8 = ((((*((*(ctrl)).link)).link_params).lane_count) as u8);
    if ((((((*((*(ctrl)).panel)).link_info).revision) as i32)) != ((20 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    match ((((lanes) as i32)) as i128) {
        4 => '__kf_sw_1: {
            ((*((*(ctrl)).link)).link_params).lane_count = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ((*((*(ctrl)).link)).link_params).lane_count = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            if ((((lanes) as i32)) != ((((*(ctrl)).initial_lane_count) as i32))) {
                ret = ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]new lane count=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*((*(ctrl)).link)).link_params).lane_count);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]new lane count=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*((*(ctrl)).link)).link_params).lane_count);
            } else {
                (0 as i32);
            }
        }
    }
    return ret;
}

// source line 307
unsafe extern "C" fn dp_ctrl_is_link_rate_rbr(mut ctrl: *mut dp_ctrl_private) -> bool {
    return ((((*((*(ctrl)).link)).link_params).bw_code) == ((((6 as i32)) as u32)));
}

// source line 312
unsafe extern "C" fn dp_ctrl_get_active_lanes(mut ctrl: *mut dp_ctrl_private, mut link_status: *mut u8) -> u8 {
    let mut lane: u8 = 0 as u8;
    let mut count: u8 = (0 as u8);
    {
        lane = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = lane; let __nv = (__old).wrapping_add(1); lane = __nv; __old }; }
            if !(((((lane) as u32)) < (((*((*(ctrl)).link)).link_params).lane_count))) { break '__kf_loop_1; }
            if ((((((*(link_status).wrapping_offset(({ let __a: i32 = ((lane) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))) as i32)) & ((((1 as i32)) << (((({ let __a: i32 = ((lane) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }).wrapping_mul((4 as i32)))) as u32))))) != 0 {
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            } else {
                break '__kf_loop_1;
            }
        }
    }
    return count;
}

// source line 327
unsafe extern "C" fn dp_ctrl_link_training_1(mut ctrl: *mut dp_ctrl_private) -> i32 {
    let mut tries: i32 = 0 as i32;
    let mut old_v_level: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut link_status: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut pattern: u8 = 0 as u8;
    let mut maximum_retries: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut active_lanes: u8 = 0 as u8;
    '__lbl_skip_training: {
        ret = ((22 as i32)).wrapping_neg();
        pattern = (0 as u8);
        maximum_retries = (5 as i32);
        { let __lp = ((&raw mut (*((*(ctrl)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((8 as u64)))) as u32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*((*(ctrl)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((4 as u64)))) as u32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*((*(ctrl)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
        if (*(ctrl)).sim_mode {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]simulation enabled, skip clock recovery\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]simulation enabled, skip clock recovery\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            ret = (0 as i32);
            break '__lbl_skip_training;
        }
        dp_ctrl_state_ctrl(ctrl, (0 as u32));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        tries = (0 as i32);
        old_v_level = ((((*((*(ctrl)).link)).phy_params).v_level) as i32);
        '__kf_loop_1: while (!((atomic_read((((((&raw mut (*(ctrl)).aborted)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            dp_ctrl_update_hw_vx_px(ctrl);
            if (!((pattern) != 0)) {
                pattern = (((1 as i32)) as u8);
                (((*((*(ctrl)).catalog)).set_pattern).unwrap_unchecked())((*(ctrl)).catalog, ((pattern) as u32));
                ret = dp_ctrl_update_sink_pattern(ctrl, pattern);
                if (ret) != 0 {
                    break '__kf_loop_1;
                }
            }
            ret = dp_ctrl_update_sink_vx_px(ctrl);
            if (ret) != 0 {
                break '__kf_loop_1;
            }
            drm_dp_link_train_clock_recovery_delay((((*((*(ctrl)).aux)).drm_aux) as *const drm_dp_aux), (((&raw mut (*((*(ctrl)).panel)).dpcd)) as *mut u8));
            ret = dp_ctrl_read_link_status(ctrl, (((&raw mut (link_status))) as *mut u8));
            if (ret) != 0 {
                break '__kf_loop_1;
            }
            if (!(drm_dp_clock_recovery_ok((((&raw mut (link_status))) as *mut u8), ((((*((*(ctrl)).link)).link_params).lane_count) as i32)))) {
                ret = ((22 as i32)).wrapping_neg();
            } else {
                break '__kf_loop_1;
            }
            if ((((((*((*(ctrl)).link)).phy_params).v_level) as i32)) == (((((*((*(ctrl)).link)).phy_params).max_v_level) as i32))) {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"dp_ctrl_link_training_1\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]max v_level reached\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_link_training_1\0".as_ptr()) as *const u8), (*(get_current())).pid) };
}
 };
                break '__kf_loop_1;
            }
            if ((old_v_level) == (((((*((*(ctrl)).link)).phy_params).v_level) as i32))) {
                if (({ let __old = tries; let __nv = (__old).wrapping_add(1); tries = __nv; __nv }) >= (maximum_retries)) {
                    {
                        {
                            ipc_logging_context__1 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]max tries reached\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                        }
                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]max tries reached\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_link_training_1\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                    }
                    ret = ((110 as i32)).wrapping_neg();
                    break '__kf_loop_1;
                }
            } else {
                tries = (0 as i32);
                old_v_level = ((((*((*(ctrl)).link)).phy_params).v_level) as i32);
            }
            {
                {
                    ipc_logging_context__2 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]clock recovery not done, adjusting vx px\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]clock recovery not done, adjusting vx px\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            (((*((*(ctrl)).link)).adjust_levels).unwrap_unchecked())((*(ctrl)).link, (((&raw mut (link_status))) as *mut u8));
        }
        if (((ret) != 0) && ((((dp_ctrl_is_link_rate_rbr(ctrl)) as i32)) != 0)) {
            active_lanes = dp_ctrl_get_active_lanes(ctrl, (((&raw mut (link_status))) as *mut u8));
            if (active_lanes) != 0 {
                ((*((*(ctrl)).link)).link_params).lane_count = ((active_lanes) as u32);
                ((*((*(ctrl)).link)).link_params).bw_code = (((*(ctrl)).initial_bw_code) as u32);
                ret = ((11 as i32)).wrapping_neg();
            }
        }
    } // label: skip_training
    { let __lp = ((&raw mut (*((*(ctrl)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as u64)))) as u32))); *__lp = __nv; __nv };
    if (ret) != 0 {
        { let __lp = ((&raw mut (*((*(ctrl)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as u64)) as u32))); *__lp = __nv; __nv };
    } else {
        { let __lp = ((&raw mut (*((*(ctrl)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as u64)) as u32))); *__lp = __nv; __nv };
    }
    return ret;
    0 as i32
}

// source line 429
unsafe extern "C" fn dp_ctrl_link_rate_down_shift(mut ctrl: *mut dp_ctrl_private) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(ctrl).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    match ((((*((*(ctrl)).link)).link_params).bw_code) as i128) {
        30 => '__kf_sw_1: {
            ((*((*(ctrl)).link)).link_params).bw_code = (((20 as i32)) as u32);
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            ((*((*(ctrl)).link)).link_params).bw_code = (((10 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ((*((*(ctrl)).link)).link_params).bw_code = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]new bw code=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*((*(ctrl)).link)).link_params).bw_code);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]new bw code=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*((*(ctrl)).link)).link_params).bw_code);
            } else {
                (0 as i32);
            }
        }
    }
    return ret;
}

// source line 455
unsafe extern "C" fn dp_ctrl_clear_training_pattern(mut ctrl: *mut dp_ctrl_private) {
    dp_ctrl_update_sink_pattern(ctrl, (0 as u8));
    drm_dp_link_train_channel_eq_delay((((*((*(ctrl)).aux)).drm_aux) as *const drm_dp_aux), (((&raw mut (*((*(ctrl)).panel)).dpcd)) as *mut u8));
}

// source line 465
unsafe extern "C" fn dp_ctrl_link_training_2(mut ctrl: *mut dp_ctrl_private) -> i32 {
    let mut tries: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut dpcd_pattern: u8 = 0 as u8;
    let mut pattern: u8 = 0 as u8;
    let mut maximum_retries: i32 = 0 as i32;
    let mut link_status: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_skip_training: {
        tries = (0 as i32);
        ret = ((22 as i32)).wrapping_neg();
        pattern = (0 as u8);
        maximum_retries = (5 as i32);
        { let __lp = ((&raw mut (*((*(ctrl)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((64 as u64)))) as u32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*((*(ctrl)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((32 as u64)))) as u32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*((*(ctrl)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as u64)) as u32))); *__lp = __nv; __nv };
        if (*(ctrl)).sim_mode {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]simulation enabled, skip channel equalization\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]simulation enabled, skip channel equalization\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            ret = (0 as i32);
            break '__lbl_skip_training;
        }
        dp_ctrl_state_ctrl(ctrl, (0 as u32));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        dpcd_pattern = (((*(ctrl)).training_2_pattern) as u8);
        '__kf_loop_1: while (!((atomic_read((((((&raw mut (*(ctrl)).aborted)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            dp_ctrl_update_hw_vx_px(ctrl);
            if (!((pattern) != 0)) {
                pattern = dpcd_pattern;
                (((*((*(ctrl)).catalog)).set_pattern).unwrap_unchecked())((*(ctrl)).catalog, ((pattern) as u32));
                ret = dp_ctrl_update_sink_pattern(ctrl, pattern);
                if (ret) != 0 {
                    break '__kf_loop_1;
                }
            }
            ret = dp_ctrl_update_sink_vx_px(ctrl);
            if (ret) != 0 {
                break '__kf_loop_1;
            }
            drm_dp_link_train_channel_eq_delay((((*((*(ctrl)).aux)).drm_aux) as *const drm_dp_aux), (((&raw mut (*((*(ctrl)).panel)).dpcd)) as *mut u8));
            ret = dp_ctrl_read_link_status(ctrl, (((&raw mut (link_status))) as *mut u8));
            if (ret) != 0 {
                break '__kf_loop_1;
            }
            if (!(drm_dp_clock_recovery_ok((((&raw mut (link_status))) as *mut u8), ((((*((*(ctrl)).link)).link_params).lane_count) as i32)))) {
                ret = ((22 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            if (!(drm_dp_channel_eq_ok((((&raw mut (link_status))) as *mut u8), ((((*((*(ctrl)).link)).link_params).lane_count) as i32)))) {
                ret = ((22 as i32)).wrapping_neg();
            } else {
                break '__kf_loop_1;
            }
            if ((tries) >= (maximum_retries)) {
                ret = dp_ctrl_lane_count_down_shift(ctrl);
                break '__kf_loop_1;
            }
            { let __old = tries; let __nv = (__old).wrapping_add(1); tries = __nv; __old };
            (((*((*(ctrl)).link)).adjust_levels).unwrap_unchecked())((*(ctrl)).link, (((&raw mut (link_status))) as *mut u8));
        }
    } // label: skip_training
    { let __lp = ((&raw mut (*((*(ctrl)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((16 as u64)))) as u32))); *__lp = __nv; __nv };
    if (ret) != 0 {
        { let __lp = ((&raw mut (*((*(ctrl)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as u64)) as u32))); *__lp = __nv; __nv };
    } else {
        { let __lp = ((&raw mut (*((*(ctrl)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32 as u64)) as u32))); *__lp = __nv; __nv };
    }
    return ret;
    0 as i32
}

// source line 550
unsafe extern "C" fn dp_ctrl_link_train(mut ctrl: *mut dp_ctrl_private) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut encoding: u8 = 0 as u8;
    let mut downspread: u8 = 0 as u8;
    let mut link_info: drm_dp_link = core::mem::zeroed::<drm_dp_link>();
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        ret = (0 as i32);
        encoding = (((1 as i32)) as u8);
        downspread = (0 as u8);
        link_info = { let mut __init: drm_dp_link = core::mem::zeroed();
__init.revision = (0 as u8);
__init };
        ((*((*(ctrl)).link)).phy_params).p_level = (0 as u8);
        ((*((*(ctrl)).link)).phy_params).v_level = (0 as u8);
        (link_info).num_lanes = ((*((*(ctrl)).link)).link_params).lane_count;
        (link_info).rate = ((drm_dp_bw_code_to_link_rate(((((*((*(ctrl)).link)).link_params).bw_code) as u8))) as u32);
        (link_info).capabilities = ((*((*(ctrl)).panel)).link_info).capabilities;
        ret = dp_link_configure((*((*(ctrl)).aux)).drm_aux, (((&raw mut (link_info))) as *mut drm_dp_link));
        if (ret) != 0 {
            break '__lbl_end;
        }
        ret = ((drm_dp_dpcd_writeb((*((*(ctrl)).aux)).drm_aux, (((263 as i32)) as u32), downspread)) as i32);
        if ((ret) <= ((0 as i32))) {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        ret = ((drm_dp_dpcd_writeb((*((*(ctrl)).aux)).drm_aux, (((264 as i32)) as u32), encoding)) as i32);
        if ((ret) <= ((0 as i32))) {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (((*((*(ctrl)).catalog)).fec_config).unwrap_unchecked())((*(ctrl)).catalog, ((0 as i32)) != 0);
        ret = dp_ctrl_link_training_1(ctrl);
        if (ret) != 0 {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]link training #1 failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]link training #1 failed\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_link_train\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_end;
        }
        {
            {
                ipc_logging_context__1 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__1, ((b"[i][%-4d]link training #1 successful\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]link training #1 successful\n\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                } else {
                    { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]link training #1 successful\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_link_train\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
            }
        }
        ret = dp_ctrl_link_training_2(ctrl);
        if (ret) != 0 {
            {
                {
                    ipc_logging_context__2 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]link training #2 failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]link training #2 failed\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_link_train\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_end;
        }
        {
            {
                ipc_logging_context__3 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__3, ((b"[i][%-4d]link training #2 successful\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]link training #2 successful\n\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                } else {
                    { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]link training #2 successful\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_link_train\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
            }
        }
    } // label: end
    dp_ctrl_state_ctrl(ctrl, (0 as u32));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    dp_ctrl_clear_training_pattern(ctrl);
    return ret;
    0 as i32
}

// source line 612
unsafe extern "C" fn dp_ctrl_setup_main_link(mut ctrl: *mut dp_ctrl_private) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_end: {
        ret = (0 as i32);
        if ((((*((*(ctrl)).link)).sink_request) & ((((8 as i32)) as u32)))) != 0 {
            break '__lbl_end;
        }
        (((*((*(ctrl)).catalog)).reset).unwrap_unchecked())((*(ctrl)).catalog);
        if (*(ctrl)).fec_mode {
            drm_dp_dpcd_writeb((*((*(ctrl)).aux)).drm_aux, (((288 as i32)) as u32), (((1 as i32)) as u8));
        }
        ret = dp_ctrl_link_train(ctrl);
    } // label: end
    return ret;
    0 as i32
}

// source line 636
unsafe extern "C" fn dp_ctrl_set_clock_rate(mut ctrl: *mut dp_ctrl_private, mut name: *mut u8, mut clk_type: u32, mut rate: u32) {
    let mut num: u32 = ((*((((&raw mut (*((*(ctrl)).parser)).mp)) as *mut dss_module_power)).wrapping_offset((clk_type) as isize))).num_clk;
    let mut cfg: *mut dss_clk = ((*((((&raw mut (*((*(ctrl)).parser)).mp)) as *mut dss_module_power)).wrapping_offset((clk_type) as isize))).clk_config;
    { let __old = rate; let __nv = __old.wrapping_mul((*((*(ctrl)).pll)).clk_factor); rate = __nv; __nv };
    '__kf_loop_1: while (((num) != 0) && ((strcmp((((((&raw mut (*(cfg)).clk_name)) as *mut u8)) as *const u8), ((name) as *const u8))) != 0)) {
        { let __old = num; let __nv = (__old).wrapping_sub(1); num = __nv; __old };
        { let __old = cfg; let __nv = (__old).wrapping_offset(1); cfg = __nv; __old };
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]setting rate=%d on clk=%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rate, name);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]setting rate=%d on clk=%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rate, name);
            } else {
                (0 as i32);
            }
        }
    }
    if (num) != 0 {
        (*(cfg)).rate = ((rate) as u64);
    } else {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[e][%-4d]%s clock could not be set with rate %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, name, rate);
        }
        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]%s clock could not be set with rate %d\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_set_clock_rate\0".as_ptr()) as *const u8), (*(get_current())).pid, name, rate) };
    }
}

// source line 658
unsafe extern "C" fn dp_ctrl_enable_link_clock(mut ctrl: *mut dp_ctrl_private) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut rate: u32 = ((drm_dp_bw_code_to_link_rate(((((*((*(ctrl)).link)).link_params).bw_code) as u8))) as u32);
    let mut r#type: u32 = (((5 as i32)) as u32);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]rate=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rate);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]rate=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rate);
            } else {
                (0 as i32);
            }
        }
    }
    dp_ctrl_set_clock_rate(ctrl, ((b"link_clk_src\0".as_ptr()) as *mut u8), r#type, rate);
    if ((*((*(ctrl)).pll)).pll_cfg).is_some() {
        ret = (((*((*(ctrl)).pll)).pll_cfg).unwrap_unchecked())((*(ctrl)).pll, ((rate) as u64));
        if ((ret) < ((0 as i32))) {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]DP pll cfg failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]DP pll cfg failed\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_enable_link_clock\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ret;
        }
    }
    if ((*((*(ctrl)).pll)).pll_prepare).is_some() {
        ret = (((*((*(ctrl)).pll)).pll_prepare).unwrap_unchecked())((*(ctrl)).pll);
        if ((ret) < ((0 as i32))) {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]DP pll prepare failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]DP pll prepare failed\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_enable_link_clock\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ret;
        }
    }
    ret = (((*((*(ctrl)).power)).clk_enable).unwrap_unchecked())((*(ctrl)).power, r#type, ((1 as i32)) != 0);
    if (ret) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Unabled to start link clocks\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Unabled to start link clocks\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_enable_link_clock\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        ret = ((22 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 693
unsafe extern "C" fn dp_ctrl_disable_link_clock(mut ctrl: *mut dp_ctrl_private) {
    let mut rc: i32 = (0 as i32);
    (((*((*(ctrl)).power)).clk_enable).unwrap_unchecked())((*(ctrl)).power, (((5 as i32)) as u32), ((0 as i32)) != 0);
    if ((*((*(ctrl)).pll)).pll_unprepare).is_some() {
        rc = (((*((*(ctrl)).pll)).pll_unprepare).unwrap_unchecked())((*(ctrl)).pll);
        if ((rc) < ((0 as i32))) {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]pll unprepare failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]pll unprepare failed\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_disable_link_clock\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
    }
}

// source line 705
unsafe extern "C" fn dp_ctrl_select_training_pattern(mut ctrl: *mut dp_ctrl_private, mut downgrade: bool) {
    let mut pattern: u32 = 0 as u32;
    '__lbl_end: {
        if drm_dp_tps4_supported((((&raw mut (*((*(ctrl)).panel)).dpcd)) as *mut u8)) {
            pattern = (((7 as i32)) as u32);
        } else {
            if drm_dp_tps3_supported((((&raw mut (*((*(ctrl)).panel)).dpcd)) as *mut u8)) {
                pattern = (((3 as i32)) as u32);
            } else {
                pattern = (((2 as i32)) as u32);
            }
        }
        if (!(downgrade)) {
            break '__lbl_end;
        }
        match ((pattern) as i128) {
            7 => '__kf_sw_1: {
                pattern = (((3 as i32)) as u32);
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                pattern = (((2 as i32)) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
    } // label: end
    (*(ctrl)).training_2_pattern = pattern;
}

// source line 734
unsafe extern "C" fn dp_ctrl_link_setup(mut ctrl: *mut dp_ctrl_private, mut shallow: bool) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut downgrade: bool = ((0 as i32)) != 0;
    let mut link_train_max_retries: u32 = (((100 as i32)) as u32);
    let mut catalog: *mut dp_catalog_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_ctrl);
    let mut link_params: *mut dp_link_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_link_params);
    catalog = (*(ctrl)).catalog;
    link_params = (((&raw mut (*((*(ctrl)).link)).link_params)) as *mut dp_link_params);
    (((*(catalog)).phy_lane_cfg).unwrap_unchecked())(catalog, (*(ctrl)).orientation, (((*(link_params)).lane_count) as u8));
    '__kf_loop_1: while ((1 as i32)) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]bw_code=%d, lane_count=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(link_params)).bw_code, (*(link_params)).lane_count);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]bw_code=%d, lane_count=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(link_params)).bw_code, (*(link_params)).lane_count);
                } else {
                    (0 as i32);
                }
            }
        }
        rc = dp_ctrl_enable_link_clock(ctrl);
        if (rc) != 0 {
            break '__kf_loop_1;
        }
        (((*((*(ctrl)).catalog)).late_phy_init).unwrap_unchecked())((*(ctrl)).catalog, ((((*((*(ctrl)).link)).link_params).lane_count) as u8), (*(ctrl)).orientation);
        dp_ctrl_configure_source_link_params(ctrl, ((1 as i32)) != 0);
        if (!(({ let __a: u32 = { let __old = link_train_max_retries; let __nv = (__old).wrapping_sub(1); link_train_max_retries = __nv; __nv }; let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
            let mut link: *mut dp_link_params = (((&raw mut (*((*(ctrl)).link)).link_params)) as *mut dp_link_params);
            (*(link)).lane_count = (((*(ctrl)).initial_lane_count) as u32);
            (*(link)).bw_code = (((*(ctrl)).initial_bw_code) as u32);
            downgrade = ((1 as i32)) != 0;
        }
        dp_ctrl_select_training_pattern(ctrl, downgrade);
        rc = dp_ctrl_setup_main_link(ctrl);
        if (!((rc) != 0)) {
            break '__kf_loop_1;
        }
        if shallow {
            rc = (0 as i32);
            break '__kf_loop_1;
        }
        if (((!((link_train_max_retries) != 0))) || ((atomic_read((((((&raw mut (*(ctrl)).aborted)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            dp_ctrl_disable_link_clock(ctrl);
            break '__kf_loop_1;
        }
        if ((rc) != (((11 as i32)).wrapping_neg())) {
            dp_ctrl_link_rate_down_shift(ctrl);
            (((*((*(ctrl)).panel)).init).unwrap_unchecked())((*(ctrl)).panel);
        }
        dp_ctrl_configure_source_link_params(ctrl, ((0 as i32)) != 0);
        dp_ctrl_disable_link_clock(ctrl);
        msleep((((20 as i32)) as u32));
    }
    return rc;
}

// source line 808
unsafe extern "C" fn dp_ctrl_enable_stream_clocks(mut ctrl: *mut dp_ctrl_private, mut dp_panel: *mut dp_panel) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut pclk: u32 = 0 as u32;
    let mut clk_type: u32 = 0 as u32;
    let mut clk_name: [u8; 32] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8];
    ret = (((*((*(ctrl)).power)).set_pixel_clk_parent).unwrap_unchecked())((*(ctrl)).power, (*(dp_panel)).stream_id);
    if (ret) != 0 {
        return ret;
    }
    if (((*(dp_panel)).stream_id) == ((0 as u32))) {
        clk_type = (((3 as i32)) as u32);
        sized_strscpy((((&raw mut (clk_name))) as *mut u8), ((b"strm0_pixel_clk\0".as_ptr()) as *const u8), (((32 as i32)) as u64));
    } else {
        if (((*(dp_panel)).stream_id) == ((((1 as i32)) as u32))) {
            clk_type = (((4 as i32)) as u32);
            sized_strscpy((((&raw mut (clk_name))) as *mut u8), ((b"strm1_pixel_clk\0".as_ptr()) as *const u8), (((32 as i32)) as u64));
        } else {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid stream:%d for clk enable\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_panel)).stream_id);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid stream:%d for clk enable\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_enable_stream_clocks\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_panel)).stream_id) };
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    pclk = { let __a: u32 = ((*(dp_panel)).pinfo).pixel_clk_khz; let __b: u32 = (*(dp_panel)).pclk_factor; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    dp_ctrl_set_clock_rate(ctrl, (((&raw mut (clk_name))) as *mut u8), clk_type, pclk);
    ret = (((*((*(ctrl)).power)).clk_enable).unwrap_unchecked())((*(ctrl)).power, clk_type, ((1 as i32)) != 0);
    if (ret) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Unabled to start stream:%d clocks\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_panel)).stream_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Unabled to start stream:%d clocks\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_enable_stream_clocks\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_panel)).stream_id) };
        }
        ret = ((22 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 848
unsafe extern "C" fn dp_ctrl_disable_stream_clocks(mut ctrl: *mut dp_ctrl_private, mut dp_panel: *mut dp_panel) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((*(dp_panel)).stream_id) == ((0 as u32))) {
        return (((*((*(ctrl)).power)).clk_enable).unwrap_unchecked())((*(ctrl)).power, (((3 as i32)) as u32), ((0 as i32)) != 0);
    } else {
        if (((*(dp_panel)).stream_id) == ((((1 as i32)) as u32))) {
            return (((*((*(ctrl)).power)).clk_enable).unwrap_unchecked())((*(ctrl)).power, (((4 as i32)) as u32), ((0 as i32)) != 0);
        } else {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid stream:%d for clk disable\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_panel)).stream_id);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid stream:%d for clk disable\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_disable_stream_clocks\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_panel)).stream_id) };
            }
            ret = ((22 as i32)).wrapping_neg();
        }
    }
    return ret;
}

// source line 866
unsafe extern "C" fn dp_ctrl_host_init(mut dp_ctrl: *mut dp_ctrl, mut flip: bool, mut reset: bool) -> i32 {
    let mut ctrl: *mut dp_ctrl_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ctrl_private);
    let mut catalog: *mut dp_catalog_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_ctrl);
    if (!(!(dp_ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid input data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid input data\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_host_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    ctrl = { {
}
(((((((dp_ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_ctrl_private) };
    (*(ctrl)).orientation = flip;
    catalog = (*(ctrl)).catalog;
    if reset {
        (((*(catalog)).usb_reset).unwrap_unchecked())((*(ctrl)).catalog, flip);
        (((*(catalog)).phy_reset).unwrap_unchecked())((*(ctrl)).catalog);
    }
    (((*(catalog)).enable_irq).unwrap_unchecked())((*(ctrl)).catalog, ((1 as i32)) != 0);
    atomic_set((((&raw mut (*(ctrl)).aborted)) as *mut atomic_t), (0 as i32));
    return (0 as i32);
}

// source line 898
unsafe extern "C" fn dp_ctrl_host_deinit(mut dp_ctrl: *mut dp_ctrl) {
    let mut ctrl: *mut dp_ctrl_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ctrl_private);
    if (!(!(dp_ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid input data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid input data\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_host_deinit\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    ctrl = { {
}
(((((((dp_ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_ctrl_private) };
    (((*((*(ctrl)).catalog)).enable_irq).unwrap_unchecked())((*(ctrl)).catalog, ((0 as i32)) != 0);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Host deinitialized successfully\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Host deinitialized successfully\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 914
unsafe extern "C" fn dp_ctrl_send_video(mut ctrl: *mut dp_ctrl_private) {
    reinit_completion((((&raw mut (*(ctrl)).video_comp)) as *mut completion));
    (((*((*(ctrl)).catalog)).state_ctrl).unwrap_unchecked())((*(ctrl)).catalog, (((128 as u64)) as u32));
}

// source line 920
unsafe extern "C" fn dp_ctrl_fec_setup(mut ctrl: *mut dp_ctrl_private) {
    let mut fec_sts: u8 = (0 as u8);
    let mut i: i32 = 0 as i32;
    let mut max_retries: i32 = (3 as i32);
    let mut fec_en_detected: bool = ((0 as i32)) != 0;
    if (!((*(ctrl)).fec_mode)) {
        return;
    }
    if (((*(ctrl)).stream_count) > ((((1 as i32)) as u32))) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (max_retries))) { break '__kf_loop_1; }
            (((*((*(ctrl)).catalog)).fec_config).unwrap_unchecked())((*(ctrl)).catalog, (*(ctrl)).fec_mode);
            usleep_range((((900 as i32)) as u64), (((1000 as i32)) as u64));
            drm_dp_dpcd_readb((*((*(ctrl)).aux)).drm_aux, (((640 as i32)) as u32), (((&raw mut (fec_sts))) as *mut u8));
            if (((((fec_sts) as i32)) & ((1 as i32)))) != 0 {
                fec_en_detected = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_ctrl_fec_setup\0".as_ptr()) as *const u8), (948 as i32), (8 as i32), i, ((fec_en_detected) as i32), (3235823343 as u32));
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]retries %d, fec_en_detected %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, i, ((fec_en_detected) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]retries %d, fec_en_detected %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, i, ((fec_en_detected) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    if (!(fec_en_detected)) {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[w][%-4d]failed to enable sink fec\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]failed to enable sink fec\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_fec_setup\0".as_ptr()) as *const u8), (*(get_current())).pid) };
    }
}

// source line 955
unsafe extern "C" fn dp_ctrl_mst_send_act(mut ctrl: *mut dp_ctrl_private) -> i32 {
    let mut act_complete: bool = false;
    if (!((*(ctrl)).mst_mode)) {
        return (0 as i32);
    }
    (((*((*(ctrl)).catalog)).trigger_act).unwrap_unchecked())((*(ctrl)).catalog);
    msleep((((20 as i32)) as u32));
    (((*((*(ctrl)).catalog)).read_act_complete_sts).unwrap_unchecked())((*(ctrl)).catalog, (((&raw mut (act_complete))) as *mut bool));
    if (!(act_complete)) {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[e][%-4d]mst act trigger complete failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]mst act trigger complete failed\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_mst_send_act\0".as_ptr()) as *const u8), (*(get_current())).pid) };
    } else {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst ACT trigger complete SUCCESS\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst ACT trigger complete SUCCESS\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
    }
    return (0 as i32);
}

// source line 975
unsafe extern "C" fn dp_ctrl_link_maintenance(mut dp_ctrl: *mut dp_ctrl) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ctrl: *mut dp_ctrl_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ctrl_private);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        ret = (0 as i32);
        if (!(!(dp_ctrl).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid input data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid input data\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_link_maintenance\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        ctrl = { {
}
(((((((dp_ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_ctrl_private) };
        { let __lp = ((&raw mut (*((*(ctrl)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1024 as u64)))) as u32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*((*(ctrl)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2048 as u64)))) as u32))); *__lp = __nv; __nv };
        if (!((*(ctrl)).power_on)) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]ctrl off\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]ctrl off\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_link_maintenance\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (atomic_read((((((&raw mut (*(ctrl)).aborted)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            break '__lbl_end;
        }
        { let __lp = ((&raw mut (*((*(ctrl)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((512 as u64)) as u32))); *__lp = __nv; __nv };
        ret = dp_ctrl_setup_main_link(ctrl);
        { let __lp = ((&raw mut (*((*(ctrl)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((512 as u64)))) as u32))); *__lp = __nv; __nv };
        if (ret) != 0 {
            { let __lp = ((&raw mut (*((*(ctrl)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2048 as u64)) as u32))); *__lp = __nv; __nv };
            break '__lbl_end;
        }
        { let __lp = ((&raw mut (*((*(ctrl)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1024 as u64)) as u32))); *__lp = __nv; __nv };
        if ((*(ctrl)).stream_count) != 0 {
            dp_ctrl_send_video(ctrl);
            dp_ctrl_mst_send_act(ctrl);
            dp_ctrl_wait4video_ready(ctrl);
            dp_ctrl_fec_setup(ctrl);
        }
    } // label: end
    return ret;
    0 as i32
}

// source line 1020
unsafe extern "C" fn dp_ctrl_process_phy_test_request(mut dp_ctrl: *mut dp_ctrl) {
    let mut ret: i32 = (0 as i32);
    let mut ctrl: *mut dp_ctrl_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ctrl_private);
    if (!(!(dp_ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid input data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid input data\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_process_phy_test_request\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    ctrl = { {
}
(((((((dp_ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_ctrl_private) };
    if (!((((*((*(ctrl)).link)).phy_params).phy_test_pattern_sel) != 0)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]no test pattern selected by sink\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]no test pattern selected by sink\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        return;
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
    (((*((*(ctrl)).catalog)).reset).unwrap_unchecked())((*(ctrl)).catalog);
    ((((*(ctrl)).dp_ctrl).stream_pre_off).unwrap_unchecked())((((&raw mut (*(ctrl)).dp_ctrl)) as *mut dp_ctrl), (*(ctrl)).panel);
    ((((*(ctrl)).dp_ctrl).stream_off).unwrap_unchecked())((((&raw mut (*(ctrl)).dp_ctrl)) as *mut dp_ctrl), (*(ctrl)).panel);
    ((((*(ctrl)).dp_ctrl).off).unwrap_unchecked())((((&raw mut (*(ctrl)).dp_ctrl)) as *mut dp_ctrl));
    (((*((*(ctrl)).aux)).init).unwrap_unchecked())((*(ctrl)).aux, (((&raw mut (*((*(ctrl)).parser)).aux_cfg)) as *mut dp_aux_cfg));
    ret = ((((*(ctrl)).dp_ctrl).on).unwrap_unchecked())((((&raw mut (*(ctrl)).dp_ctrl)) as *mut dp_ctrl), (*(ctrl)).mst_mode, (*(ctrl)).fec_mode, (*(ctrl)).dsc_mode, ((0 as i32)) != 0);
    if (ret) != 0 {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to enable DP controller\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to enable DP controller\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_process_phy_test_request\0".as_ptr()) as *const u8), (*(get_current())).pid) };
    }
    ((((*(ctrl)).dp_ctrl).stream_on).unwrap_unchecked())((((&raw mut (*(ctrl)).dp_ctrl)) as *mut dp_ctrl), (*(ctrl)).panel);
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
}

// source line 1060
unsafe extern "C" fn dp_ctrl_send_phy_test_pattern(mut ctrl: *mut dp_ctrl_private) {
    let mut success: bool = ((0 as i32)) != 0;
    let mut pattern_sent: u32 = (0 as u32);
    let mut pattern_requested: u32 = ((*((*(ctrl)).link)).phy_params).phy_test_pattern_sel;
    dp_ctrl_update_hw_vx_px(ctrl);
    (((*((*(ctrl)).catalog)).send_phy_pattern).unwrap_unchecked())((*(ctrl)).catalog, pattern_requested);
    dp_ctrl_update_sink_vx_px(ctrl);
    (((*((*(ctrl)).link)).send_test_response).unwrap_unchecked())((*(ctrl)).link);
    pattern_sent = (((*((*(ctrl)).catalog)).read_phy_pattern).unwrap_unchecked())((*(ctrl)).catalog);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]pattern_request: %s. pattern_sent: 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_link_get_phy_test_pattern(pattern_requested), pattern_sent);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]pattern_request: %s. pattern_sent: 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_link_get_phy_test_pattern(pattern_requested), pattern_sent);
            } else {
                (0 as i32);
            }
        }
    }
    match ((pattern_sent) as i128) {
        8 => '__kf_sw_1: {
            if ((pattern_requested) == ((((1 as i32)) as u32))) {
                success = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        128 => '__kf_sw_1: {
            if ((((pattern_requested) == ((((2 as i32)) as u32)))) || (((pattern_requested) == ((((5 as i32)) as u32))))) {
                success = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        256 => '__kf_sw_1: {
            if ((pattern_requested) == ((((3 as i32)) as u32))) {
                success = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        512 => '__kf_sw_1: {
            if ((pattern_requested) == ((((4 as i32)) as u32))) {
                success = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        64 => '__kf_sw_1: {
            if ((pattern_requested) == ((((7 as i32)) as u32))) {
                success = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            success = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s: %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((success) as i32)) != 0 { ((b"success\0".as_ptr()) as *mut u8) } else { ((b"failed\0".as_ptr()) as *mut u8) }), dp_link_get_phy_test_pattern(pattern_requested));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((success) as i32)) != 0 { ((b"success\0".as_ptr()) as *mut u8) } else { ((b"failed\0".as_ptr()) as *mut u8) }), dp_link_get_phy_test_pattern(pattern_requested));
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 1107
unsafe extern "C" fn dp_ctrl_mst_stream_setup(mut ctrl: *mut dp_ctrl_private, mut panel: *mut dp_panel) {
    let mut x_int: u32 = 0 as u32;
    let mut y_frac_enum: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut mst_rg_calc_in: dp_tu_mst_rg_in = core::mem::zeroed::<dp_tu_mst_rg_in>();
    let mut mst_rg_calc_out: dp_tu_mst_rg_out = core::mem::zeroed::<dp_tu_mst_rg_out>();
    if (!((*(ctrl)).mst_mode)) {
        return;
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst stream channel allocation\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst stream channel allocation\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            (((*((*(ctrl)).catalog)).channel_alloc).unwrap_unchecked())((*(ctrl)).catalog, ((i) as u32), ((*((((&raw mut ((*(ctrl)).mst_ch_info).slot_info)) as *mut dp_mst_ch_slot_info)).wrapping_offset((i) as isize))).start_slot, ((*((((&raw mut ((*(ctrl)).mst_ch_info).slot_info)) as *mut dp_mst_ch_slot_info)).wrapping_offset((i) as isize))).tot_slots);
        }
    }
    (mst_rg_calc_in).lclk_khz = ((drm_dp_bw_code_to_link_rate(((((*((*(ctrl)).link)).link_params).bw_code) as u8))) as u64);
    (mst_rg_calc_in).pclk_khz = ((((*(panel)).pinfo).pixel_clk_khz) as u64);
    (mst_rg_calc_in).nlanes = ((((*((*(ctrl)).link)).link_params).lane_count) as u8);
    (mst_rg_calc_in).src_bpp = ((((*(panel)).pinfo).bpp) as u8);
    (mst_rg_calc_in).tgt_bpp = (((((*(panel)).pinfo).comp_info).tgt_bpp) as u8);
    (mst_rg_calc_in).fec_en = ((if ((*(panel)).fec_overhead_fp) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    (mst_rg_calc_in).dsc_en = ((if ((((((*(panel)).pinfo).comp_info).enabled) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    (mst_rg_calc_in).fec_overhead_fp = (*(panel)).fec_overhead_fp;
    (mst_rg_calc_in).dsc_overhead_fp = ((*(panel)).pinfo).dsc_overhead_fp;
    (mst_rg_calc_in).pbn = ((((*(panel)).pinfo).pbn_no_overhead) as u64);
    dp_tu_mst_rg_calc((((&raw mut (mst_rg_calc_in))) as *mut dp_tu_mst_rg_in), (((&raw mut (mst_rg_calc_out))) as *mut dp_tu_mst_rg_out));
    x_int = (mst_rg_calc_out).x_int;
    y_frac_enum = (mst_rg_calc_out).y_frac_enum;
    (((*((*(ctrl)).catalog)).update_rg).unwrap_unchecked())((*(ctrl)).catalog, (*(panel)).stream_id, x_int, y_frac_enum);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst stream:%d, start_slot:%d, tot_slots:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id, (*(panel)).channel_start_slot, (*(panel)).channel_total_slots);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst stream:%d, start_slot:%d, tot_slots:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(panel)).stream_id, (*(panel)).channel_start_slot, (*(panel)).channel_total_slots);
            } else {
                (0 as i32);
            }
        }
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst lane_cnt:%d, bw:%d, x_int:%d, y_frac:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*((*(ctrl)).link)).link_params).lane_count, ((*((*(ctrl)).link)).link_params).bw_code, x_int, y_frac_enum);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst lane_cnt:%d, bw:%d, x_int:%d, y_frac:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*((*(ctrl)).link)).link_params).lane_count, ((*((*(ctrl)).link)).link_params).bw_code, x_int, y_frac_enum);
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 1155
unsafe extern "C" fn dp_ctrl_dsc_setup(mut ctrl: *mut dp_ctrl_private, mut panel: *mut dp_panel) {
    let mut rlen: i32 = 0 as i32;
    let mut dsc_enable: u32 = 0 as u32;
    let mut pinfo: *mut dp_panel_info = (((&raw mut (*(panel)).pinfo)) as *mut dp_panel_info);
    let mut dsc_status: u8 = (0 as u8);
    if (!((*(ctrl)).fec_mode)) {
        return;
    }
    dsc_enable = (((if ((((((*(pinfo)).comp_info).enabled) as i32)) == ((1 as i32))) { (1 as i32) } else { (0 as i32) })) as u32);
    if ((((((((*(ctrl)).mst_mode) as i32)) != 0) && ((((*(panel)).stream_id) == ((((1 as i32)) as u32)))))) && ((!((dsc_enable) != 0)))) {
        return;
    }
    if (((((dsc_enable) != 0) && (((((*(ctrl)).mst_mode) as i32)) != 0))) && ((((*(ctrl)).stream_count) > ((((1 as i32)) as u32))))) {
        drm_dp_dpcd_readb((*((*(ctrl)).aux)).drm_aux, (((352 as i32)) as u32), (((&raw mut (dsc_status))) as *mut u8));
        if (((((dsc_status) as i32)) & ((1 as i32)))) != 0 {
            return;
        }
    }
    rlen = ((drm_dp_dpcd_writeb((*((*(ctrl)).aux)).drm_aux, (((352 as i32)) as u32), ((dsc_enable) as u8))) as i32);
    if ((rlen) < ((1 as i32))) {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[w][%-4d]failed to enable sink dsc\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]failed to enable sink dsc\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_dsc_setup\0".as_ptr()) as *const u8), (*(get_current())).pid) };
    }
}

// source line 1188
unsafe extern "C" fn dp_ctrl_stream_on(mut dp_ctrl: *mut dp_ctrl, mut panel: *mut dp_panel) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut link_ready: bool = ((0 as i32)) != 0;
    let mut ctrl: *mut dp_ctrl_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ctrl_private);
    if (((!(!(dp_ctrl).is_null()))) || ((!(!(panel).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    ctrl = { {
}
(((((((dp_ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_ctrl_private) };
    if (!((*(ctrl)).power_on)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]controller powered off\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]controller powered off\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    rc = dp_ctrl_enable_stream_clocks(ctrl, panel);
    if (rc) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failure on stream clock enable\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failure on stream clock enable\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_stream_on\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return rc;
    }
    (*(panel)).pclk_on = ((1 as i32)) != 0;
    rc = (((*(panel)).hw_cfg).unwrap_unchecked())(panel, ((1 as i32)) != 0);
    if (rc) != 0 {
        return rc;
    }
    if ((((*((*(ctrl)).link)).sink_request) & ((((8 as i32)) as u32)))) != 0 {
        dp_ctrl_send_phy_test_pattern(ctrl);
        return (0 as i32);
    }
    dp_ctrl_mst_stream_setup(ctrl, panel);
    dp_ctrl_send_video(ctrl);
    dp_ctrl_mst_send_act(ctrl);
    dp_ctrl_wait4video_ready(ctrl);
    { let __lp = ((&raw mut (*(ctrl)).stream_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    link_ready = (((*((*(ctrl)).catalog)).mainlink_ready).unwrap_unchecked())((*(ctrl)).catalog);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mainlink %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((link_ready) as i32)) != 0 { ((b"READY\0".as_ptr()) as *mut u8) } else { ((b"NOT READY\0".as_ptr()) as *mut u8) }));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mainlink %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((link_ready) as i32)) != 0 { ((b"READY\0".as_ptr()) as *mut u8) } else { ((b"NOT READY\0".as_ptr()) as *mut u8) }));
            } else {
                (0 as i32);
            }
        }
    }
    dp_ctrl_fec_setup(ctrl);
    dp_ctrl_dsc_setup(ctrl, panel);
    return rc;
}

// source line 1247
unsafe extern "C" fn dp_ctrl_mst_stream_pre_off(mut dp_ctrl: *mut dp_ctrl, mut panel: *mut dp_panel) {
    let mut ctrl: *mut dp_ctrl_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ctrl_private);
    let mut act_complete: bool = false;
    let mut i: i32 = 0 as i32;
    ctrl = { {
}
(((((((dp_ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_ctrl_private) };
    if (!((*(ctrl)).mst_mode)) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            (((*((*(ctrl)).catalog)).channel_alloc).unwrap_unchecked())((*(ctrl)).catalog, ((i) as u32), ((*((((&raw mut ((*(ctrl)).mst_ch_info).slot_info)) as *mut dp_mst_ch_slot_info)).wrapping_offset((i) as isize))).start_slot, ((*((((&raw mut ((*(ctrl)).mst_ch_info).slot_info)) as *mut dp_mst_ch_slot_info)).wrapping_offset((i) as isize))).tot_slots);
        }
    }
    (((*((*(ctrl)).catalog)).trigger_act).unwrap_unchecked())((*(ctrl)).catalog);
    msleep((((20 as i32)) as u32));
    (((*((*(ctrl)).catalog)).read_act_complete_sts).unwrap_unchecked())((*(ctrl)).catalog, (((&raw mut (act_complete))) as *mut bool));
    if (!(act_complete)) {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[e][%-4d]mst stream_off act trigger complete failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]mst stream_off act trigger complete failed\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_mst_stream_pre_off\0".as_ptr()) as *const u8), (*(get_current())).pid) };
    } else {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst stream_off ACT trigger complete SUCCESS\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst stream_off ACT trigger complete SUCCESS\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 1276
unsafe extern "C" fn dp_ctrl_stream_pre_off(mut dp_ctrl: *mut dp_ctrl, mut panel: *mut dp_panel) {
    let mut ctrl: *mut dp_ctrl_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ctrl_private);
    if (((!(!(dp_ctrl).is_null()))) || ((!(!(panel).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_stream_pre_off\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    ctrl = { {
}
(((((((dp_ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_ctrl_private) };
    dp_ctrl_push_idle(ctrl, (*(panel)).stream_id);
    dp_ctrl_mst_stream_pre_off(dp_ctrl, panel);
}

// source line 1293
unsafe extern "C" fn dp_ctrl_stream_off(mut dp_ctrl: *mut dp_ctrl, mut panel: *mut dp_panel) {
    let mut ctrl: *mut dp_ctrl_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ctrl_private);
    if (((!(!(dp_ctrl).is_null()))) || ((!(!(panel).is_null())))) {
        return;
    }
    ctrl = { {
}
(((((((dp_ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_ctrl_private) };
    if (!((*(ctrl)).power_on)) {
        return;
    }
    (((*(panel)).hw_cfg).unwrap_unchecked())(panel, ((0 as i32)) != 0);
    (*(panel)).pclk_on = ((0 as i32)) != 0;
    dp_ctrl_disable_stream_clocks(ctrl, panel);
    { let __lp = ((&raw mut (*(ctrl)).stream_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
}

// source line 1312
unsafe extern "C" fn dp_ctrl_on(mut dp_ctrl: *mut dp_ctrl, mut mst_mode: bool, mut fec_mode: bool, mut dsc_mode: bool, mut shallow: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ctrl: *mut dp_ctrl_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ctrl_private);
    let mut rate: u32 = 0 as u32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        rate = (0 as u32);
        if (!(!(dp_ctrl).is_null())) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        ctrl = { {
}
(((((((dp_ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_ctrl_private) };
        if (*(ctrl)).power_on {
            break '__lbl_end;
        }
        if (atomic_read((((((&raw mut (*(ctrl)).aborted)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(ctrl)).mst_mode = mst_mode;
        if fec_mode {
            (*(ctrl)).fec_mode = fec_mode;
            (*(ctrl)).dsc_mode = dsc_mode;
        }
        rate = ((*((*(ctrl)).panel)).link_info).rate;
        if ((((*((*(ctrl)).link)).sink_request) & ((((8 as i32)) as u32)))) != 0 {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]using phy test link parameters\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]using phy test link parameters\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
        } else {
            ((*((*(ctrl)).link)).link_params).bw_code = ((drm_dp_link_rate_to_bw_code(((rate) as i32))) as u32);
            ((*((*(ctrl)).link)).link_params).lane_count = ((*((*(ctrl)).panel)).link_info).num_lanes;
        }
        {
            {
                ipc_logging_context__1 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]bw_code=%d, lane_count=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*((*(ctrl)).link)).link_params).bw_code, ((*((*(ctrl)).link)).link_params).lane_count);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]bw_code=%d, lane_count=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*((*(ctrl)).link)).link_params).bw_code, ((*((*(ctrl)).link)).link_params).lane_count);
                } else {
                    (0 as i32);
                }
            }
        }
        (*(ctrl)).initial_lane_count = ((((*((*(ctrl)).link)).link_params).lane_count) as u8);
        (*(ctrl)).initial_bw_code = ((((*((*(ctrl)).link)).link_params).bw_code) as u8);
        rc = dp_ctrl_link_setup(ctrl, shallow);
        if (!((rc) != 0)) {
            (*(ctrl)).power_on = ((1 as i32)) != 0;
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 1366
unsafe extern "C" fn dp_ctrl_off(mut dp_ctrl: *mut dp_ctrl) {
    let mut ctrl: *mut dp_ctrl_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ctrl_private);
    if (!(!(dp_ctrl).is_null())) {
        return;
    }
    ctrl = { {
}
(((((((dp_ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_ctrl_private) };
    if (!((*(ctrl)).power_on)) {
        return;
    }
    (((*((*(ctrl)).catalog)).fec_config).unwrap_unchecked())((*(ctrl)).catalog, ((0 as i32)) != 0);
    dp_ctrl_configure_source_link_params(ctrl, ((0 as i32)) != 0);
    dp_ctrl_state_ctrl(ctrl, (0 as u32));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    dp_ctrl_disable_link_clock(ctrl);
    (*(ctrl)).mst_mode = ((0 as i32)) != 0;
    (*(ctrl)).fec_mode = ((0 as i32)) != 0;
    (*(ctrl)).dsc_mode = ((0 as i32)) != 0;
    (*(ctrl)).power_on = ((0 as i32)) != 0;
    memset((((((&raw mut (*(ctrl)).mst_ch_info)) as *mut dp_mst_channel_info)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP off done\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP off done\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 1395
unsafe extern "C" fn dp_ctrl_set_mst_channel_info(mut dp_ctrl: *mut dp_ctrl, mut strm: u32, mut start_slot: u32, mut tot_slots: u32) {
    let mut ctrl: *mut dp_ctrl_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ctrl_private);
    if (((!(!(dp_ctrl).is_null()))) || (((strm) >= ((((2 as i32)) as u32))))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_set_mst_channel_info\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    ctrl = { {
}
(((((((dp_ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_ctrl_private) };
    ((*((((&raw mut ((*(ctrl)).mst_ch_info).slot_info)) as *mut dp_mst_ch_slot_info)).wrapping_offset((strm) as isize))).start_slot = start_slot;
    ((*((((&raw mut ((*(ctrl)).mst_ch_info).slot_info)) as *mut dp_mst_ch_slot_info)).wrapping_offset((strm) as isize))).tot_slots = tot_slots;
}

// source line 1412
unsafe extern "C" fn dp_ctrl_isr(mut dp_ctrl: *mut dp_ctrl) {
    let mut ctrl: *mut dp_ctrl_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ctrl_private);
    if (!(!(dp_ctrl).is_null())) {
        return;
    }
    ctrl = { {
}
(((((((dp_ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_ctrl_private) };
    (((*((*(ctrl)).catalog)).get_interrupt).unwrap_unchecked())((*(ctrl)).catalog);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_ctrl_isr\0".as_ptr()) as *const u8), (1423 as i32), (8 as i32), (*((*(ctrl)).catalog)).isr, (*((*(ctrl)).catalog)).isr3, (*((*(ctrl)).catalog)).isr5, (*((*(ctrl)).catalog)).isr6, (3235823343 as u32));
    if ((((((*((*(ctrl)).catalog)).isr) as u64)) & ((1 as u64)))) != 0 {
        dp_ctrl_video_ready(ctrl);
    }
    if ((((((*((*(ctrl)).catalog)).isr) as u64)) & ((8 as u64)))) != 0 {
        dp_ctrl_idle_patterns_sent(ctrl);
    }
    if ((((((*((*(ctrl)).catalog)).isr5) as u64)) & ((1 as u64)))) != 0 {
        dp_ctrl_idle_patterns_sent(ctrl);
    }
    if ((((((*((*(ctrl)).catalog)).isr5) as u64)) & ((8 as u64)))) != 0 {
        dp_ctrl_idle_patterns_sent(ctrl);
    }
}

// source line 1438
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_ctrl_set_sim_mode(mut dp_ctrl: *mut dp_ctrl, mut en: bool) {
    let mut ctrl: *mut dp_ctrl_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ctrl_private);
    if (!(!(dp_ctrl).is_null())) {
        return;
    }
    ctrl = { {
}
(((((((dp_ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_ctrl_private) };
    (*(ctrl)).sim_mode = en;
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d]sim_mode=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(ctrl)).sim_mode) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]sim_mode=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(ctrl)).sim_mode) as i32)) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]sim_mode=%d\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_set_sim_mode\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(ctrl)).sim_mode) as i32)) };
            }
        }
    }
}

// source line 1450
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_ctrl_setup_misr(mut dp_ctrl: *mut dp_ctrl) -> i32 {
    let mut ctrl: *mut dp_ctrl_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ctrl_private);
    if (!(!(dp_ctrl).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ctrl = { {
}
(((((((dp_ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_ctrl_private) };
    return (((*((*(ctrl)).catalog)).setup_misr).unwrap_unchecked())((*(ctrl)).catalog);
}

// source line 1462
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_ctrl_read_misr(mut dp_ctrl: *mut dp_ctrl, mut data: *mut dp_misr40_data) -> i32 {
    let mut ctrl: *mut dp_ctrl_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ctrl_private);
    if (!(!(dp_ctrl).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ctrl = { {
}
(((((((dp_ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_ctrl_private) };
    return (((*((*(ctrl)).catalog)).read_misr).unwrap_unchecked())((*(ctrl)).catalog, data);
}

// source line 1474
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_ctrl_get(mut r#in: *mut dp_ctrl_in) -> *mut dp_ctrl {
    let mut rc: i32 = 0 as i32;
    let mut ctrl: *mut dp_ctrl_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ctrl_private);
    let mut dp_ctrl: *mut dp_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ctrl);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error: {
        rc = (0 as i32);
        if (((((((((!(!((*(r#in)).dev).is_null()))) || ((!(!((*(r#in)).panel).is_null()))))) || ((!(!((*(r#in)).aux).is_null()))))) || ((!(!((*(r#in)).link).is_null()))))) || ((!(!((*(r#in)).catalog).is_null())))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_ctrl_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ctrl = ((devm_kzalloc((*(r#in)).dev, (304u64), (3264 as u32))) as *mut dp_ctrl_private);
        if (!(!(ctrl).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        init_completion((((&raw mut (*(ctrl)).idle_comp)) as *mut completion));
        init_completion((((&raw mut (*(ctrl)).video_comp)) as *mut completion));
        (*(ctrl)).parser = (*(r#in)).parser;
        (*(ctrl)).panel = (*(r#in)).panel;
        (*(ctrl)).power = (*(r#in)).power;
        (*(ctrl)).aux = (*(r#in)).aux;
        (*(ctrl)).link = (*(r#in)).link;
        (*(ctrl)).catalog = (*(r#in)).catalog;
        (*(ctrl)).pll = (*(r#in)).pll;
        (*(ctrl)).dev = (*(r#in)).dev;
        (*(ctrl)).mst_mode = ((0 as i32)) != 0;
        (*(ctrl)).fec_mode = ((0 as i32)) != 0;
        dp_ctrl = (((&raw mut (*(ctrl)).dp_ctrl)) as *mut dp_ctrl);
        (*(dp_ctrl)).init = Some(dp_ctrl_host_init);
        (*(dp_ctrl)).deinit = Some(dp_ctrl_host_deinit);
        (*(dp_ctrl)).on = Some(dp_ctrl_on);
        (*(dp_ctrl)).off = Some(dp_ctrl_off);
        (*(dp_ctrl)).abort = Some(dp_ctrl_abort);
        (*(dp_ctrl)).isr = Some(dp_ctrl_isr);
        (*(dp_ctrl)).link_maintenance = Some(dp_ctrl_link_maintenance);
        (*(dp_ctrl)).process_phy_test_request = Some(dp_ctrl_process_phy_test_request);
        (*(dp_ctrl)).stream_on = Some(dp_ctrl_stream_on);
        (*(dp_ctrl)).stream_off = Some(dp_ctrl_stream_off);
        (*(dp_ctrl)).stream_pre_off = Some(dp_ctrl_stream_pre_off);
        (*(dp_ctrl)).set_mst_channel_info = Some(dp_ctrl_set_mst_channel_info);
        (*(dp_ctrl)).set_sim_mode = Some(dp_ctrl_set_sim_mode);
        (*(dp_ctrl)).setup_misr = Some(dp_ctrl_setup_misr);
        (*(dp_ctrl)).read_misr = Some(dp_ctrl_read_misr);
        return dp_ctrl;
    } // label: error
    return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut dp_ctrl);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ctrl)
}

// source line 1532
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_ctrl_put(mut dp_ctrl: *mut dp_ctrl) {
    let mut ctrl: *mut dp_ctrl_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ctrl_private);
    if (!(!(dp_ctrl).is_null())) {
        return;
    }
    ctrl = { {
}
(((((((dp_ctrl) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_ctrl_private) };
    devm_kfree((*(ctrl)).dev, ((ctrl) as *const core::ffi::c_void));
}

