// ===========================================================================
// LAYER 1: Module Core Logic — dp_display
// Source: qcom/opensource/display-drivers/msm/dp/dp_display.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c0_t29_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut g_dp_display: [*mut dp_display; 8] = [(core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display); 8];
    pub static dp_info: dp_display_type_info = unsafe { { let mut __init: dp_display_type_info = core::mem::zeroed();
__init.display_type = (10 as i32);
__init } };
    pub static edp_info: dp_display_type_info = unsafe { { let mut __init: dp_display_type_info = core::mem::zeroed();
__init.display_type = (14 as i32);
__init } };
    pub static dp_dt_match: [of_device_id; 3] = unsafe { { let mut __init: [of_device_id; 3] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 100u8;
__init[0].compatible[6] = 112u8;
__init[0].compatible[7] = 45u8;
__init[0].compatible[8] = 100u8;
__init[0].compatible[9] = 105u8;
__init[0].compatible[10] = 115u8;
__init[0].compatible[11] = 112u8;
__init[0].compatible[12] = 108u8;
__init[0].compatible[13] = 97u8;
__init[0].compatible[14] = 121u8;
__init[0].data = (((((&raw const (dp_info))) as *const dp_display_type_info)) as *const core::ffi::c_void);
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 101u8;
__init[1].compatible[6] = 100u8;
__init[1].compatible[7] = 112u8;
__init[1].compatible[8] = 45u8;
__init[1].compatible[9] = 100u8;
__init[1].compatible[10] = 105u8;
__init[1].compatible[11] = 115u8;
__init[1].compatible[12] = 112u8;
__init[1].compatible[13] = 108u8;
__init[1].compatible[14] = 97u8;
__init[1].compatible[15] = 121u8;
__init[1].data = (((((&raw const (edp_info))) as *const dp_display_type_info)) as *const core::ffi::c_void);
__init } };
    pub static dp_display_comp_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(dp_display_bind);
__init.unbind = Some(dp_display_unbind);
__init } };
    pub static dp_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.prepare = Some(dp_pm_prepare);
__init.complete = Some(dp_pm_complete);
__init } };
    pub static mut dp_display_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(dp_display_probe);
__init.remove = Some(dp_display_remove);
__init.driver.name = ((b"msm-dp-display\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (dp_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init.driver.pm = (((&raw const (dp_pm_ops))) as *const dev_pm_ops);
__init } };
}
use __globals::g_dp_display;
use __globals::dp_info;
use __globals::edp_info;
use __globals::dp_dt_match;
use __globals::dp_display_comp_ops;
use __globals::dp_pm_ops;
use __globals::dp_display_driver;

// source line 90
unsafe extern "C" fn dp_display_state_name(mut state: u32) -> *mut u8 {
    static mut buf: [u8; 1024] = [0 as u8; 1024];
    let mut len: u32 = (0 as u32);
    memset((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((1024 as i32)) as u64));
    if (((state) & ((((1 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"CONFIGURED\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (((state) & ((((2 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"INITIALIZED\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (((state) & ((((4 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"READY\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (((state) & ((((8 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"CONNECTED\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (((state) & ((((16 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"CONNECT_NOTIFIED\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (((state) & ((((32 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"DISCONNECT_NOTIFIED\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (((state) & ((((64 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"ENABLED\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (((state) & ((((128 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"SUSPENDED\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (((state) & ((((256 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"ABORTED\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (((state) & ((((512 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"HDCP_ABORTED\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (((state) & ((((1024 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"SRC_PWRDN\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (((state) & ((((2048 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"TUI_ACTIVE\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (((state) & ((((4096 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"PANEL_RECONNECT\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (!((strlen((((((&raw mut (buf))) as *mut u8)) as *const u8))) != 0)) {
        return ((b"DISCONNECTED\0".as_ptr()) as *mut u8);
    }
    return (((&raw mut (buf))) as *mut u8);
}

// source line 263
#[inline(always)]
unsafe extern "C" fn dp_display_is_hdcp_enabled(mut dp: *mut dp_display_private) -> bool {
    return (((((*((*(dp)).link)).hdcp_status).hdcp_version) != 0) && (!(((*(dp)).hdcp).ops).is_null()));
}

// source line 268
unsafe extern "C" fn dp_display_irq(mut irq: i32, mut dev_id: *mut core::ffi::c_void) -> u32 {
    let mut dp: *mut dp_display_private = ((dev_id) as *mut dp_display_private);
    if (!(!(dp).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid data\n\0".as_ptr()) as *const u8), ((b"dp_display_irq\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return (0 as u32);
    }
    if (((*((*(dp)).hpd)).r#type) == ((((3 as i32)) as u32))) {
        (((*((*(dp)).hpd)).isr).unwrap_unchecked())((*(dp)).hpd);
    }
    (((*((*(dp)).ctrl)).isr).unwrap_unchecked())((*(dp)).ctrl);
    (((*((*(dp)).aux)).isr).unwrap_unchecked())((*(dp)).aux);
    if (((((dp_display_is_hdcp_enabled(dp)) as i32)) != 0) && (((*(((*(dp)).hdcp).ops)).isr).is_some())) {
        if ((((*(((*(dp)).hdcp).ops)).isr).unwrap_unchecked())(((*(dp)).hdcp).data)) != 0 {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]dp_hdcp_isr failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]dp_hdcp_isr failed\n\0".as_ptr()) as *const u8), ((b"dp_display_irq\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
    }
    return (((1 as i32)) as u32);
}

// source line 295
unsafe extern "C" fn dp_display_is_ds_bridge(mut panel: *mut dp_panel) -> bool {
    return ((((((*((((&raw mut (*(panel)).dpcd)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) & ((1 as i32)))) != 0;
}

// source line 301
unsafe extern "C" fn dp_display_is_sink_count_zero(mut dp: *mut dp_display_private) -> bool {
    return (((((dp_display_is_ds_bridge((*(dp)).panel)) as i32)) != 0) && (((((*((*(dp)).link)).sink_count).count) == ((0 as u32)))));
}

// source line 307
unsafe extern "C" fn dp_display_is_ready(mut dp: *mut dp_display_private) -> bool {
    return ((((((((((*((*(dp)).hpd)).hpd_high) as i32)) != 0) && (((((*(dp)).state) & ((((8 as i32)) as u32)))) != 0))) && ((!(dp_display_is_sink_count_zero(dp)))))) && (((((*((*(dp)).hpd)).alt_mode_cfg_done) as i32)) != 0));
}

// source line 314
unsafe extern "C" fn dp_audio_enable(mut dp: *mut dp_display_private, mut enable: bool) {
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut idx: i32 = 0 as i32;
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(dp)).active_panels)) as *mut *mut dp_panel)).wrapping_offset((idx) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            dp_panel = (*((((&raw mut (*(dp)).active_panels)) as *mut *mut dp_panel)).wrapping_offset((idx) as isize));
            if (*(dp_panel)).audio_supported {
                if enable {
                    (*((*(dp_panel)).audio)).bw_code = ((*((*(dp)).link)).link_params).bw_code;
                    (*((*(dp_panel)).audio)).lane_count = ((*((*(dp)).link)).link_params).lane_count;
                    (((*((*(dp_panel)).audio)).on).unwrap_unchecked())((*(dp_panel)).audio);
                } else {
                    (((*((*(dp_panel)).audio)).off).unwrap_unchecked())((*(dp_panel)).audio, ((0 as i32)) != 0);
                }
            }
        }
    }
}

// source line 338
unsafe extern "C" fn dp_display_qos_request(mut dp: *mut dp_display_private, mut add_vote: bool) {
    let mut cpu_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut cpu: i32 = (0 as i32);
    let mut cpu_mask: *mut cpumask = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpumask);
    let mut latency: u32 = (((*((*(dp)).parser)).qos_cpu_latency) as u32);
    let mut mask: u64 = (((*((*(dp)).parser)).qos_cpu_mask) as u64);
    if (((!(((*((*(dp)).parser)).qos_cpu_mask) != 0))) || ((((((*(dp)).pm_qos_requested) as i32)) == (((add_vote) as i32))))) {
        return;
    }
    cpu_mask = (((((((&raw mut (mask))) as *mut u64)) as *mut core::ffi::c_void)) as *mut cpumask);
    {
        cpu = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
            if !({ { let __v: i32 = ((find_next_bit((((((&raw mut (*(cpu_mask)).bits)) as *mut u64)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpu) as u64))) as i32); cpu = __v; __v }; ((((cpu) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            cpu_dev = get_cpu_device(((cpu) as u32));
            if (!(!(cpu_dev).is_null())) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s: failed to get cpu%d device\n\0".as_ptr()) as *const u8), ((b"dp_display_qos_request\0".as_ptr()) as *const u8), cpu);
                    } else {
                        (0 as i32);
                    }
                }
                continue '__kf_loop_1;
            }
            if add_vote {
                dev_pm_qos_add_request(cpu_dev, (((((((&raw mut (*(dp)).pm_qos_req)) as *mut dev_pm_qos_request)).wrapping_offset((cpu) as isize))) as *mut dev_pm_qos_request), (((1 as i32)) as u32), ((latency) as i32));
            } else {
                dev_pm_qos_remove_request((((((((&raw mut (*(dp)).pm_qos_req)) as *mut dev_pm_qos_request)).wrapping_offset((cpu) as isize))) as *mut dev_pm_qos_request));
            }
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_qos_request\0".as_ptr()) as *const u8), (364 as i32), (8 as i32), ((add_vote) as i32), mask, latency, (3235823343 as u32));
    (*(dp)).pm_qos_requested = add_vote;
}

// source line 368
unsafe extern "C" fn dp_display_update_hdcp_status(mut dp: *mut dp_display_private, mut reset: bool) {
    if reset {
        ((*((*(dp)).link)).hdcp_status).hdcp_state = (0 as i32);
        ((*((*(dp)).link)).hdcp_status).hdcp_version = (0 as i32);
    }
    memset((((((&raw mut (*((*(dp)).debug)).hdcp_status)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (128u64));
    snprintf((((&raw mut (*((*(dp)).debug)).hdcp_status)) as *mut u8), (128u64), ((b"%s: %s\ncaps: %d\n\0".as_ptr()) as *const u8), sde_hdcp_version(((((*((*(dp)).link)).hdcp_status).hdcp_version) as u32)), sde_hdcp_state_name(((((*((*(dp)).link)).hdcp_status).hdcp_state) as u32)), ((*(dp)).hdcp).source_cap);
}

// source line 385
unsafe extern "C" fn dp_display_update_hdcp_info(mut dp: *mut dp_display_private) {
    let mut fd: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut dev: *mut dp_hdcp_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_hdcp_dev);
    let mut ops: *mut sde_hdcp_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_ops);
    let mut i: i32 = (2 as i32);
    dp_display_update_hdcp_status(dp, ((1 as i32)) != 0);
    ((*(dp)).hdcp).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ((*(dp)).hdcp).ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_ops);
    if ((((((*((*(dp)).debug)).hdcp_disabled) as i32)) != 0) || (((((*((*(dp)).debug)).sim_mode) as i32)) != 0)) {
        return;
    }
    '__kf_loop_1: while (i) != 0 {
        dev = (((((((&raw mut ((*(dp)).hdcp).dev)) as *mut dp_hdcp_dev)).wrapping_offset((i) as isize))) as *mut dp_hdcp_dev);
        ops = (*(dev)).ops;
        fd = (*(dev)).fd;
        { let __old = i; let __nv = (__old >> (((1 as i32)) as u32)); i = __nv; __nv };
        if (!((((((*(dp)).hdcp).source_cap) & ((*(dev)).ver))) != 0)) {
            continue '__kf_loop_1;
        }
        if (((*(ops)).sink_support).unwrap_unchecked())(fd) {
            ((*(dp)).hdcp).data = fd;
            ((*(dp)).hdcp).ops = ops;
            ((*((*(dp)).link)).hdcp_status).hdcp_version = (((*(dev)).ver) as i32);
            break '__kf_loop_1;
        }
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]HDCP version supported: %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, sde_hdcp_version(((((*((*(dp)).link)).hdcp_status).hdcp_version) as u32)));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]HDCP version supported: %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, sde_hdcp_version(((((*((*(dp)).link)).hdcp_status).hdcp_version) as u32)));
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 422
unsafe extern "C" fn dp_display_check_source_hdcp_caps(mut dp: *mut dp_display_private) {
    let mut i: i32 = 0 as i32;
    let mut hdcp_dev: *mut dp_hdcp_dev = (((&raw mut ((*(dp)).hdcp).dev)) as *mut dp_hdcp_dev);
    if (*((*(dp)).debug)).hdcp_disabled {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]hdcp disabled\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]hdcp disabled\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            let mut dev: *mut dp_hdcp_dev = ((((hdcp_dev).wrapping_offset((i) as isize))) as *mut dp_hdcp_dev);
            let mut ops: *mut sde_hdcp_ops = (*(dev)).ops;
            let mut fd: *mut core::ffi::c_void = (*(dev)).fd;
            if (((!(!(fd).is_null()))) || ((!(!(ops).is_null())))) {
                continue '__kf_loop_1;
            }
            if ((((*(ops)).set_mode).is_some()) && (((((*(ops)).set_mode).unwrap_unchecked())(fd, ((*(dp)).mst).mst_active)) != 0)) {
                continue '__kf_loop_1;
            }
            if (((((!((((((*(dp)).hdcp).source_cap) & ((*(dev)).ver))) != 0))) && (((*(ops)).feature_supported).is_some()))) && (((((((*(ops)).feature_supported).unwrap_unchecked())(fd)) as i32)) != 0)) {
                { let __lp = ((&raw mut ((*(dp)).hdcp).source_cap)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(dev)).ver)); *__lp = __nv; __nv };
            }
        }
    }
    dp_display_update_hdcp_status(dp, ((0 as i32)) != 0);
}

// source line 452
unsafe extern "C" fn dp_display_hdcp_register_streams(mut dp: *mut dp_display_private) {
    let mut rc: i32 = 0 as i32;
    let mut i: u64 = 0 as u64;
    let mut ops: *mut sde_hdcp_ops = ((*(dp)).hdcp).ops;
    let mut data: *mut core::ffi::c_void = ((*(dp)).hdcp).data;
    if (((((((((dp_display_is_ready(dp)) as i32)) != 0) && ((((((*(dp)).mst).mst_active) as i32)) != 0))) && (!(ops).is_null()))) && (((*(ops)).register_streams).is_some())) {
        let mut streams: [stream_info; 2] = core::mem::zeroed::<[stream_info; 2]>();
        let mut index: i32 = (0 as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Registering all active panel streams with HDCP\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Registering all active panel streams with HDCP\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        {
            i = (0 as u64);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((2 as i32)) as u64)))) { break '__kf_loop_1; }
                if (!(!((*((((&raw mut (*(dp)).active_panels)) as *mut *mut dp_panel)).wrapping_offset((i) as isize))).is_null())) {
                    continue '__kf_loop_1;
                }
                ((*((((&raw mut (streams))) as *mut stream_info)).wrapping_offset((index) as isize))).stream_id = ((i) as u8);
                ((*((((&raw mut (streams))) as *mut stream_info)).wrapping_offset((index) as isize))).virtual_channel = (((*((*((((&raw mut (*(dp)).active_panels)) as *mut *mut dp_panel)).wrapping_offset((i) as isize)))).vcpi) as u8);
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
            }
        }
        if ((index) > ((0 as i32))) {
            rc = (((*(ops)).register_streams).unwrap_unchecked())(data, ((index) as u8), (((&raw mut (streams))) as *mut stream_info));
            if (rc) != 0 {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to register streams. rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to register streams. rc = %d\n\0".as_ptr()) as *const u8), ((b"dp_display_hdcp_register_streams\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
        }
    }
}

// source line 483
unsafe extern "C" fn dp_display_hdcp_deregister_stream(mut dp: *mut dp_display_private, mut stream_id: u32) {
    if ((((*(((*(dp)).hdcp).ops)).deregister_streams).is_some()) && (!((*((((&raw mut (*(dp)).active_panels)) as *mut *mut dp_panel)).wrapping_offset((stream_id) as isize))).is_null())) {
        let mut stream: stream_info = { let mut __init: stream_info = core::mem::zeroed();
__init.stream_id = ((stream_id) as u8);
__init.virtual_channel = (((*((*((((&raw mut (*(dp)).active_panels)) as *mut *mut dp_panel)).wrapping_offset((stream_id) as isize)))).vcpi) as u8);
__init };
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Deregistering stream within HDCP library\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Deregistering stream within HDCP library\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        (((*(((*(dp)).hdcp).ops)).deregister_streams).unwrap_unchecked())(((*(dp)).hdcp).data, (((1 as i32)) as u8), (((&raw mut (stream))) as *mut stream_info));
    }
}

// source line 495
unsafe extern "C" fn dp_display_hdcp_process_delayed_off(mut dp: *mut dp_display_private) {
    if (*(dp)).hdcp_delayed_off {
        if ((!(((*(dp)).hdcp).ops).is_null()) && (((*(((*(dp)).hdcp).ops)).off).is_some())) {
            (((*(((*(dp)).hdcp).ops)).off).unwrap_unchecked())(((*(dp)).hdcp).data);
        }
        dp_display_update_hdcp_status(dp, ((1 as i32)) != 0);
        (*(dp)).hdcp_delayed_off = ((0 as i32)) != 0;
    }
}

// source line 505
unsafe extern "C" fn dp_display_hdcp_process_sink_sync(mut dp: *mut dp_display_private) -> i32 {
    let mut sink_status: u8 = (0 as u8);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_hdcp_process_sink_sync\0".as_ptr()) as *const u8), (508 as i32), (8 as i32), (4369 as i32), (3235823343 as u32));
    if (*((*(dp)).debug)).hdcp_wait_sink_sync {
        drm_dp_dpcd_readb((*((*(dp)).aux)).drm_aux, (((517 as i32)) as u32), (((&raw mut (sink_status))) as *mut u8));
        { let __old = sink_status; let __nv = (__old & ((((3 as i32)) as u8))); sink_status = __nv; __nv };
        if ((((sink_status) as i32)) < ((1 as i32))) {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Sink not synchronized. Queuing again then exiting\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Sink not synchronized. Queuing again then exiting\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            queue_delayed_work((*(dp)).wq, (((&raw mut (*(dp)).hdcp_cb_work)) as *mut delayed_work), (((300 as i32)) as u64));
            return ((11 as i32)).wrapping_neg();
        }
        msleep((((6000 as i32)) as u32));
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_hdcp_process_sink_sync\0".as_ptr()) as *const u8), (527 as i32), (8 as i32), (8738 as i32), (3235823343 as u32));
    return (0 as i32);
}

// source line 532
unsafe extern "C" fn dp_display_hdcp_start(mut dp: *mut dp_display_private) -> i32 {
    if ((((*((*(dp)).link)).hdcp_status).hdcp_state) != ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    dp_display_check_source_hdcp_caps(dp);
    dp_display_update_hdcp_info(dp);
    if dp_display_is_hdcp_enabled(dp) {
        if ((((!(((*(dp)).hdcp).ops).is_null()) && (((*(((*(dp)).hdcp).ops)).on).is_some()))) && (((((*(((*(dp)).hdcp).ops)).on).unwrap_unchecked())(((*(dp)).hdcp).data)) != 0)) {
            dp_display_update_hdcp_status(dp, ((1 as i32)) != 0);
            return (0 as i32);
        }
    } else {
        dp_display_update_hdcp_status(dp, ((1 as i32)) != 0);
        return (0 as i32);
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 554
unsafe extern "C" fn dp_display_hdcp_print_auth_state(mut dp: *mut dp_display_private) {
    let mut hdcp_auth_state: u32 = 0 as u32;
    let mut rc: i32 = ((((((*((*(dp)).catalog)).ctrl).read_hdcp_status).unwrap_unchecked())((((&raw mut (*((*(dp)).catalog)).ctrl)) as *mut dp_catalog_ctrl))) as i32);
    if ((rc) >= ((0 as i32))) {
        hdcp_auth_state = ((((((rc) >> (((20 as i32)) as u32))) & ((3 as i32)))) as u32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]hdcp auth state %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, hdcp_auth_state);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]hdcp auth state %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, hdcp_auth_state);
                } else {
                    (0 as i32);
                }
            }
        }
    }
}

// source line 566
unsafe extern "C" fn dp_display_hdcp_process_state(mut dp: *mut dp_display_private) {
    let mut status: *mut dp_link_hdcp_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_link_hdcp_status);
    let mut ops: *mut sde_hdcp_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_ops);
    let mut data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rc: i32 = (0 as i32);
    status = (((&raw mut (*((*(dp)).link)).hdcp_status)) as *mut dp_link_hdcp_status);
    ops = ((*(dp)).hdcp).ops;
    data = ((*(dp)).hdcp).data;
    if (((((((((*(status)).hdcp_state) != ((2 as i32)))) && (((((*((*(dp)).debug)).force_encryption) as i32)) != 0))) && (!(ops).is_null()))) && (((*(ops)).force_encryption).is_some())) {
        (((*(ops)).force_encryption).unwrap_unchecked())(data, (*((*(dp)).debug)).force_encryption);
    }
    if (((*(status)).hdcp_state) == ((2 as i32))) {
        dp_display_qos_request(dp, ((0 as i32)) != 0);
    } else {
        dp_display_qos_request(dp, ((1 as i32)) != 0);
    }
    match (((*(status)).hdcp_state) as i128) {
        0 => '__kf_sw_1: {
            dp_display_hdcp_register_streams(dp);
            if ((!(((*(dp)).hdcp).ops).is_null()) && (((*(((*(dp)).hdcp).ops)).authenticate).is_some())) {
                rc = (((*(((*(dp)).hdcp).ops)).authenticate).unwrap_unchecked())(data);
            }
            if (!((rc) != 0)) {
                (*(status)).hdcp_state = (1 as i32);
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if (((((dp_display_is_ready(dp)) as i32)) != 0) && (((((*(dp)).state) & ((((64 as i32)) as u32)))) != 0)) {
                if ((((!(ops).is_null()) && (((*(ops)).on).is_some()))) && (((((*(ops)).on).unwrap_unchecked())(data)) != 0)) {
                    dp_display_update_hdcp_status(dp, ((1 as i32)) != 0);
                    return;
                }
                dp_display_hdcp_register_streams(dp);
                if ((!(ops).is_null()) && (((*(ops)).reauthenticate).is_some())) {
                    rc = (((*(ops)).reauthenticate).unwrap_unchecked())(data);
                    if (rc) != 0 {
                        {
                            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                        }
                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_display_hdcp_process_state\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                    }
                }
                (*(status)).hdcp_state = (1 as i32);
            } else {
                {
                    {
                        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]not reauthenticating, cable disconnected\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]not reauthenticating, cable disconnected\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                        } else {
                            (0 as i32);
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            dp_display_hdcp_register_streams(dp);
            break '__kf_sw_1;
        },
    }
}

// source line 619
unsafe extern "C" fn dp_display_abort_hdcp(mut dp: *mut dp_display_private, mut abort: bool) {
    let mut i: u8 = (((2 as i32)) as u8);
    let mut dev: *mut dp_hdcp_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_hdcp_dev);
    '__kf_loop_1: while (i) != 0 {
        dev = (((((((&raw mut ((*(dp)).hdcp).dev)) as *mut dp_hdcp_dev)).wrapping_offset((i) as isize))) as *mut dp_hdcp_dev);
        { let __old = i; let __nv = ((((__old) as i32) >> (((1 as i32)) as u32)) as u8); i = __nv; __nv };
        if (!((((((*(dp)).hdcp).source_cap) & ((*(dev)).ver))) != 0)) {
            continue '__kf_loop_1;
        }
        (((*((*(dev)).ops)).abort).unwrap_unchecked())((*(dev)).fd, abort);
    }
}

// source line 635
unsafe extern "C" fn dp_display_hdcp_cb_work(mut work: *mut work_struct) {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut dw: *mut delayed_work = to_delayed_work(work);
    let mut status: *mut dp_link_hdcp_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_link_hdcp_status);
    let mut rc: i32 = (0 as i32);
    dp = { {
}
(((((((dw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1520 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    if (((!(((((*(dp)).state) & ((((72 as i32)) as u32)))) != 0))) || (((((*(dp)).state) & ((((768 as i32)) as u32)))) != 0)) {
        return;
    }
    if ((((*(dp)).state) & ((((128 as i32)) as u32)))) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]System suspending. Delay HDCP operations\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]System suspending. Delay HDCP operations\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        queue_delayed_work((*(dp)).wq, (((&raw mut (*(dp)).hdcp_cb_work)) as *mut delayed_work), (((300 as i32)) as u64));
        return;
    }
    dp_display_hdcp_process_delayed_off(dp);
    rc = dp_display_hdcp_process_sink_sync(dp);
    if (rc) != 0 {
        return;
    }
    rc = dp_display_hdcp_start(dp);
    if (!((rc) != 0)) {
        return;
    }
    dp_display_hdcp_print_auth_state(dp);
    status = (((&raw mut (*((*(dp)).link)).hdcp_status)) as *mut dp_link_hdcp_status);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s: %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, sde_hdcp_version((((*(status)).hdcp_version) as u32)), sde_hdcp_state_name((((*(status)).hdcp_state) as u32)));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, sde_hdcp_version((((*(status)).hdcp_version) as u32)), sde_hdcp_state_name((((*(status)).hdcp_state) as u32)));
            } else {
                (0 as i32);
            }
        }
    }
    dp_display_update_hdcp_status(dp, ((0 as i32)) != 0);
    dp_display_hdcp_process_state(dp);
}

// source line 675
unsafe extern "C" fn dp_display_notify_hdcp_status_cb(mut ptr: *mut core::ffi::c_void, mut state: u32) {
    let mut dp: *mut dp_display_private = ((ptr) as *mut dp_display_private);
    if (!(!(dp).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_notify_hdcp_status_cb\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_notify_hdcp_status_cb\0".as_ptr()) as *const u8), (686 as i32), (8 as i32), (4369 as i32), ((*((*(dp)).link)).hdcp_status).hdcp_state, (3235823343 as u32));
    ((*((*(dp)).link)).hdcp_status).hdcp_state = ((state) as i32);
    queue_delayed_work((*(dp)).wq, (((&raw mut (*(dp)).hdcp_cb_work)) as *mut delayed_work), (((75 as i32)) as u64));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_notify_hdcp_status_cb\0".as_ptr()) as *const u8), (692 as i32), (8 as i32), (8738 as i32), ((*((*(dp)).link)).hdcp_status).hdcp_state, (3235823343 as u32));
}

// source line 695
unsafe extern "C" fn dp_display_deinitialize_hdcp(mut dp: *mut dp_display_private) {
    if (!(!(dp).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_deinitialize_hdcp\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    sde_hdcp_1x_deinit(((*((((&raw mut ((*(dp)).hdcp).dev)) as *mut dp_hdcp_dev)).wrapping_offset(((1 as i32)) as isize))).fd);
    sde_dp_hdcp2p2_deinit(((*((((&raw mut ((*(dp)).hdcp).dev)) as *mut dp_hdcp_dev)).wrapping_offset(((2 as i32)) as isize))).fd);
}

// source line 706
unsafe extern "C" fn dp_display_initialize_hdcp(mut dp: *mut dp_display_private) -> i32 {
    let mut hdcp_init_data: sde_hdcp_init_data = core::mem::zeroed::<sde_hdcp_init_data>();
    let mut parser: *mut dp_parser = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_parser);
    let mut fd: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rc: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(dp).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_initialize_hdcp\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        parser = (*(dp)).parser;
        (hdcp_init_data).client_id = (((1 as i32)) as u32);
        (hdcp_init_data).drm_aux = (*((*(dp)).aux)).drm_aux;
        (hdcp_init_data).cb_data = ((dp) as *mut core::ffi::c_void);
        (hdcp_init_data).workq = (*(dp)).wq;
        (hdcp_init_data).sec_access = ((1 as i32)) != 0;
        (hdcp_init_data).notify_status = Some(dp_display_notify_hdcp_status_cb);
        (hdcp_init_data).dp_ahb = (((&raw mut (*((((*(parser)).get_io).unwrap_unchecked())(parser, ((b"dp_ahb\0".as_ptr()) as *mut u8)))).io)) as *mut dss_io_data);
        (hdcp_init_data).dp_aux = (((&raw mut (*((((*(parser)).get_io).unwrap_unchecked())(parser, ((b"dp_aux\0".as_ptr()) as *mut u8)))).io)) as *mut dss_io_data);
        (hdcp_init_data).dp_link = (((&raw mut (*((((*(parser)).get_io).unwrap_unchecked())(parser, ((b"dp_link\0".as_ptr()) as *mut u8)))).io)) as *mut dss_io_data);
        (hdcp_init_data).dp_p0 = (((&raw mut (*((((*(parser)).get_io).unwrap_unchecked())(parser, ((b"dp_p0\0".as_ptr()) as *mut u8)))).io)) as *mut dss_io_data);
        (hdcp_init_data).hdcp_io = (((&raw mut (*((((*(parser)).get_io).unwrap_unchecked())(parser, ((b"hdcp_physical\0".as_ptr()) as *mut u8)))).io)) as *mut dss_io_data);
        (hdcp_init_data).revision = (((&raw mut ((*((*(dp)).panel)).link_info).revision)) as *mut u8);
        (hdcp_init_data).msm_hdcp_dev = (*((*(dp)).parser)).msm_hdcp_dev;
        fd = sde_hdcp_1x_init((((&raw mut (hdcp_init_data))) as *mut sde_hdcp_init_data));
        if IS_ERR_OR_NULL(((fd) as *const core::ffi::c_void)) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]Error initializing HDCP 1.x\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Error initializing HDCP 1.x\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        ((*((((&raw mut ((*(dp)).hdcp).dev)) as *mut dp_hdcp_dev)).wrapping_offset(((1 as i32)) as isize))).fd = fd;
        ((*((((&raw mut ((*(dp)).hdcp).dev)) as *mut dp_hdcp_dev)).wrapping_offset(((1 as i32)) as isize))).ops = sde_hdcp_1x_get(fd);
        ((*((((&raw mut ((*(dp)).hdcp).dev)) as *mut dp_hdcp_dev)).wrapping_offset(((1 as i32)) as isize))).ver = (((1 as i32)) as u32);
        {
            {
                ipc_logging_context__2 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__2, ((b"[i][%-4d]HDCP 1.3 initialized\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]HDCP 1.3 initialized\n\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                } else {
                    { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]HDCP 1.3 initialized\n\0".as_ptr()) as *const u8), ((b"dp_display_initialize_hdcp\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
            }
        }
        fd = sde_dp_hdcp2p2_init((((&raw mut (hdcp_init_data))) as *mut sde_hdcp_init_data));
        if IS_ERR_OR_NULL(((fd) as *const core::ffi::c_void)) {
            {
                {
                    ipc_logging_context__3 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__3, ((b"[d][%-4d]Error initializing HDCP 2.x\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Error initializing HDCP 2.x\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ((*((((&raw mut ((*(dp)).hdcp).dev)) as *mut dp_hdcp_dev)).wrapping_offset(((2 as i32)) as isize))).fd = fd;
        ((*((((&raw mut ((*(dp)).hdcp).dev)) as *mut dp_hdcp_dev)).wrapping_offset(((2 as i32)) as isize))).ops = sde_dp_hdcp2p2_get(fd);
        ((*((((&raw mut ((*(dp)).hdcp).dev)) as *mut dp_hdcp_dev)).wrapping_offset(((2 as i32)) as isize))).ver = (((2 as i32)) as u32);
        {
            {
                ipc_logging_context__4 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__4, ((b"[i][%-4d]HDCP 2.2 initialized\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]HDCP 2.2 initialized\n\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                } else {
                    { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]HDCP 2.2 initialized\n\0".as_ptr()) as *const u8), ((b"dp_display_initialize_hdcp\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
            }
        }
        return (0 as i32);
    } // label: error
    sde_hdcp_1x_deinit(((*((((&raw mut ((*(dp)).hdcp).dev)) as *mut dp_hdcp_dev)).wrapping_offset(((1 as i32)) as isize))).fd);
    return rc;
    0 as i32
}

// source line 765
unsafe extern "C" fn dp_display_pause_audio(mut dp: *mut dp_display_private, mut pause: bool) {
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut idx: i32 = 0 as i32;
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(dp)).active_panels)) as *mut *mut dp_panel)).wrapping_offset((idx) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            dp_panel = (*((((&raw mut (*(dp)).active_panels)) as *mut *mut dp_panel)).wrapping_offset((idx) as isize));
            if (*(dp_panel)).audio_supported {
                (*((*(dp_panel)).audio)).tui_active = pause;
            }
        }
    }
}

// source line 780
unsafe extern "C" fn dp_display_pre_hw_release(mut data: *mut core::ffi::c_void) -> i32 {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut dp_display: *mut dp_display = ((data) as *mut dp_display);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_pre_hw_release\0".as_ptr()) as *const u8), (785 as i32), (8 as i32), (4369 as i32), (3235823343 as u32));
    if (!(!(dp_display).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    mutex_lock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    {
        { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2048 as i32)) as u32))); *__lp = __nv; __nv };
        {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_TUI_ACTIVE\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_TUI_ACTIVE\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    } else {
                        (0 as i32);
                    }
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_pre_hw_release\0".as_ptr()) as *const u8), (794 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
        }
    }
    cancel_work_sync((((&raw mut (*(dp)).connect_work)) as *mut work_struct));
    cancel_work_sync((((&raw mut (*(dp)).attention_work)) as *mut work_struct));
    cancel_work_sync((((&raw mut (*(dp)).disconnect_work)) as *mut work_struct));
    { let mut _wq: *mut workqueue_struct = (*(dp)).wq;
__flush_workqueue(_wq);
 };
    dp_display_pause_audio(dp, ((1 as i32)) != 0);
    disable_irq((((*(dp)).irq) as u32));
    mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_pre_hw_release\0".as_ptr()) as *const u8), (805 as i32), (8 as i32), (8738 as i32), (3235823343 as u32));
    return (0 as i32);
}

// source line 809
unsafe extern "C" fn dp_display_post_hw_acquire(mut data: *mut core::ffi::c_void) -> i32 {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut dp_display: *mut dp_display = ((data) as *mut dp_display);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_post_hw_acquire\0".as_ptr()) as *const u8), (814 as i32), (8 as i32), (4369 as i32), (3235823343 as u32));
    if (!(!(dp_display).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    mutex_lock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    {
        { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2048 as i32)))) as u32))); *__lp = __nv; __nv };
        {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_TUI_ACTIVE\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_TUI_ACTIVE\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    } else {
                        (0 as i32);
                    }
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_post_hw_acquire\0".as_ptr()) as *const u8), (823 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
        }
    }
    dp_display_pause_audio(dp, ((0 as i32)) != 0);
    enable_irq((((*(dp)).irq) as u32));
    mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_post_hw_acquire\0".as_ptr()) as *const u8), (829 as i32), (8 as i32), (8738 as i32), (3235823343 as u32));
    return (0 as i32);
}

// source line 833
unsafe extern "C" fn dp_display_get_cell_info(mut dp: *mut dp_display_private) -> i32 {
    let mut of_node: *mut device_node = ((*((*(dp)).pdev)).dev).of_node;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    of_property_read_u32(((of_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (*(dp)).cell_idx)) as *mut u32));
    if of_property_read_bool(((of_node) as *const device_node), ((b"qcom,mst-enable\0".as_ptr()) as *const u8)) {
        (*(dp)).stream_cnt = (((2 as i32)) as u32);
    }
    of_property_read_u32_index(((of_node) as *const device_node), ((b"qcom,intf-index\0".as_ptr()) as *const u8), (0 as u32), (((((((&raw mut (*(dp)).intf_idx)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(dp)).stream_cnt))) { break '__kf_loop_1; }
            rc = of_property_read_u32_index(((of_node) as *const device_node), ((b"qcom,intf-index\0".as_ptr()) as *const u8), ((i) as u32), (((((((&raw mut (*(dp)).intf_idx)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32));
            if (rc) != 0 {
                (*((((&raw mut (*(dp)).intf_idx)) as *mut u32)).wrapping_offset((i) as isize)) = (((*((((&raw mut (*(dp)).intf_idx)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_add(((i) as u32)));
            }
        }
    }
    of_property_read_u32(((of_node) as *const device_node), ((b"qcom,phy-index\0".as_ptr()) as *const u8), (((&raw mut (*(dp)).phy_idx)) as *mut u32));
    return (0 as i32);
}

// source line 860
unsafe extern "C" fn dp_display_bind(mut dev: *mut device, mut master: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut drm: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut vm_event_ops: msm_vm_ops = core::mem::zeroed::<msm_vm_ops>();
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
        vm_event_ops = { let mut __init: msm_vm_ops = core::mem::zeroed();
__init.vm_pre_hw_release = Some(dp_display_pre_hw_release);
__init.vm_post_hw_acquire = Some(dp_display_post_hw_acquire);
__init };
        if (((((!(!(dev).is_null()))) || ((!(!(pdev).is_null()))))) || ((!(!(master).is_null())))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid param(s), dev %pK, pdev %pK, master %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dev, pdev, master);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid param(s), dev %pK, pdev %pK, master %pK\n\0".as_ptr()) as *const u8), ((b"dp_display_bind\0".as_ptr()) as *const u8), (*(get_current())).pid, dev, pdev, master) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        drm = ((dev_get_drvdata(((master) as *const device))) as *mut drm_device);
        dp = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut dp_display_private);
        if (((!(!(drm).is_null()))) || ((!(!(dp).is_null())))) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]invalid param(s), drm %pK, dp %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, drm, dp);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid param(s), drm %pK, dp %pK\n\0".as_ptr()) as *const u8), ((b"dp_display_bind\0".as_ptr()) as *const u8), (*(get_current())).pid, drm, dp) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        ((*(dp)).dp_display).drm_dev = drm;
        (*(dp)).r#priv = (((*(drm)).dev_private) as *mut msm_drm_private);
        msm_register_vm_event(master, dev, (((&raw mut (vm_event_ops))) as *mut msm_vm_ops), (((((&raw mut (*(dp)).dp_display)) as *mut dp_display)) as *mut core::ffi::c_void));
    } // label: end
    return rc;
    0 as i32
}

// source line 896
unsafe extern "C" fn dp_display_unbind(mut dev: *mut device, mut master: *mut device, mut data: *mut core::ffi::c_void) {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    if (((!(!(dev).is_null()))) || ((!(!(pdev).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid param(s)\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid param(s)\n\0".as_ptr()) as *const u8), ((b"dp_display_unbind\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    dp = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut dp_display_private);
    if (!(!(dp).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid params\n\0".as_ptr()) as *const u8), ((b"dp_display_unbind\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if !((*(dp)).power).is_null() {
        (((*((*(dp)).power)).power_client_deinit).unwrap_unchecked())((*(dp)).power);
    }
    if !((*(dp)).aux).is_null() {
        (((*((*(dp)).aux)).drm_aux_deregister).unwrap_unchecked())((*(dp)).aux);
    }
    dp_display_deinitialize_hdcp(dp);
}

// source line 925
unsafe extern "C" fn dp_display_send_hpd_event(mut dp: *mut dp_display_private) -> bool {
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut name: [u8; 30] = core::mem::zeroed::<[u8; 30]>();
    let mut status: [u8; 30] = core::mem::zeroed::<[u8; 30]>();
    let mut bpp: [u8; 30] = core::mem::zeroed::<[u8; 30]>();
    let mut pattern: [u8; 30] = core::mem::zeroed::<[u8; 30]>();
    let mut envp: [*mut u8; 5] = core::mem::zeroed::<[*mut u8; 5]>();
    let mut display: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut rc: i32 = (0 as i32);
    connector = ((*(dp)).dp_display).base_connector;
    display = (((&raw mut (*(dp)).dp_display)) as *mut dp_display);
    if (!(!(connector).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]connector not set\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]connector not set\n\0".as_ptr()) as *const u8), ((b"dp_display_send_hpd_event\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((0 as i32)) != 0;
    }
    (*(connector)).status = (((if ((((*(display)).is_sst_connected) as i32)) != 0 { (1 as i32) } else { (2 as i32) })) as u32);
    dev = (*(connector)).dev;
    if (*((*(dp)).debug)).skip_uevent {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[i][%-4d]skipping uevent\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]skipping uevent\n\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                } else {
                    { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]skipping uevent\n\0".as_ptr()) as *const u8), ((b"dp_display_send_hpd_event\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
            }
        }
        return ((0 as i32)) != 0;
    }
    snprintf((((&raw mut (name))) as *mut u8), (((30 as i32)) as u64), ((b"name=%s\0".as_ptr()) as *const u8), (*(connector)).name);
    snprintf((((&raw mut (status))) as *mut u8), (((30 as i32)) as u64), ((b"status=%s\0".as_ptr()) as *const u8), drm_get_connector_status_name((*(connector)).status));
    snprintf((((&raw mut (bpp))) as *mut u8), (((30 as i32)) as u64), ((b"bpp=%d\0".as_ptr()) as *const u8), dp_link_bit_depth_to_bpp(((*((*(dp)).link)).test_video).test_bit_depth));
    snprintf((((&raw mut (pattern))) as *mut u8), (((30 as i32)) as u64), ((b"pattern=%d\0".as_ptr()) as *const u8), ((*((*(dp)).link)).test_video).test_video_pattern);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d][%s]:[%s] [%s] [%s]\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (name))) as *mut u8), (((&raw mut (status))) as *mut u8), (((&raw mut (bpp))) as *mut u8), (((&raw mut (pattern))) as *mut u8));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d][%s]:[%s] [%s] [%s]\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (name))) as *mut u8), (((&raw mut (status))) as *mut u8), (((&raw mut (bpp))) as *mut u8), (((&raw mut (pattern))) as *mut u8)) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d][%s]:[%s] [%s] [%s]\n\0".as_ptr()) as *const u8), ((b"dp_display_send_hpd_event\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (name))) as *mut u8), (((&raw mut (status))) as *mut u8), (((&raw mut (bpp))) as *mut u8), (((&raw mut (pattern))) as *mut u8)) };
            }
        }
    }
    (*((((&raw mut (envp))) as *mut *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((&raw mut (name))) as *mut u8);
    (*((((&raw mut (envp))) as *mut *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((&raw mut (status))) as *mut u8);
    (*((((&raw mut (envp))) as *mut *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((&raw mut (bpp))) as *mut u8);
    (*((((&raw mut (envp))) as *mut *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((&raw mut (pattern))) as *mut u8);
    (*((((&raw mut (envp))) as *mut *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    rc = kobject_uevent_env((((&raw mut (*((*((*(dev)).primary)).kdev)).kobj)) as *mut kobject), (((2 as i32)) as u32), (((&raw mut (envp))) as *mut *mut u8));
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d]uevent %s: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (rc) != 0 { ((b"failure\0".as_ptr()) as *mut u8) } else { ((b"success\0".as_ptr()) as *mut u8) }), rc);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]uevent %s: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (rc) != 0 { ((b"failure\0".as_ptr()) as *mut u8) } else { ((b"success\0".as_ptr()) as *mut u8) }), rc) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]uevent %s: %d\n\0".as_ptr()) as *const u8), ((b"dp_display_send_hpd_event\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (rc) != 0 { ((b"failure\0".as_ptr()) as *mut u8) } else { ((b"success\0".as_ptr()) as *mut u8) }), rc) };
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 975
unsafe extern "C" fn dp_display_send_hpd_notification(mut dp: *mut dp_display_private, mut skip_wait: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut hpd: bool = false;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__6: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_skip_wait: {
        ret = (0 as i32);
        hpd = (!((!(((((*(dp)).state) & ((((8 as i32)) as u32)))) != 0))));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_send_hpd_notification\0".as_ptr()) as *const u8), (980 as i32), (8 as i32), (4369 as i32), (*(dp)).state, ((hpd) as i32), (3235823343 as u32));
        if ((((((((*(dp)).state) & ((((16 as i32)) as u32)))) != 0) && ((((hpd) as i32)) != 0))) && ((!((*((*(dp)).debug)).skip_uevent)))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]connection notified already, skip notification\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]connection notified already, skip notification\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            break '__lbl_skip_wait;
        } else {
            if ((((((((*(dp)).state) & ((((32 as i32)) as u32)))) != 0) && ((!(hpd))))) && ((!((*((*(dp)).debug)).skip_uevent)))) {
                {
                    {
                        ipc_logging_context__1 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]disonnect notified already, skip notification\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]disonnect notified already, skip notification\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                        } else {
                            (0 as i32);
                        }
                    }
                }
                break '__lbl_skip_wait;
            }
        }
        { let __lp = ((&raw mut (*((*(dp)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
        reinit_completion((((&raw mut (*(dp)).notification_comp)) as *mut completion));
        if (!(((*(dp)).mst).mst_active)) {
            ((*(dp)).dp_display).is_sst_connected = hpd;
            if (!(dp_display_send_hpd_event(dp))) {
                break '__lbl_skip_wait;
            }
        } else {
            ((*(dp)).dp_display).is_sst_connected = ((0 as i32)) != 0;
            if (!(((((*(dp)).mst).cbs).hpd).is_some())) {
                break '__lbl_skip_wait;
            }
            (((((*(dp)).mst).cbs).hpd).unwrap_unchecked())((((((&raw mut (*(dp)).dp_display)) as *mut dp_display)) as *mut core::ffi::c_void), hpd);
        }
        if hpd {
            {
                { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
                {
                    {
                        {
                            ipc_logging_context__2 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_CONNECT_NOTIFIED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        }
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_CONNECT_NOTIFIED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                            } else {
                                (0 as i32);
                            }
                        }
                    }
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_send_hpd_notification\0".as_ptr()) as *const u8), (1028 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
                }
            }
            {
                { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((32 as i32)))) as u32))); *__lp = __nv; __nv };
                {
                    {
                        {
                            ipc_logging_context__3 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__3, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_DISCONNECT_NOTIFIED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        }
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_DISCONNECT_NOTIFIED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                            } else {
                                (0 as i32);
                            }
                        }
                    }
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_send_hpd_notification\0".as_ptr()) as *const u8), (1029 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
                }
            }
        } else {
            {
                { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u32))); *__lp = __nv; __nv };
                {
                    {
                        {
                            ipc_logging_context__4 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__4, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_DISCONNECT_NOTIFIED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        }
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_DISCONNECT_NOTIFIED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                            } else {
                                (0 as i32);
                            }
                        }
                    }
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_send_hpd_notification\0".as_ptr()) as *const u8), (1031 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
                }
            }
            {
                { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((16 as i32)))) as u32))); *__lp = __nv; __nv };
                {
                    {
                        {
                            ipc_logging_context__5 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__5, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_CONNECT_NOTIFIED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        }
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_CONNECT_NOTIFIED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                            } else {
                                (0 as i32);
                            }
                        }
                    }
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_send_hpd_notification\0".as_ptr()) as *const u8), (1032 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
                }
            }
        }
        if ((((*(dp)).state) & ((((2048 as i32)) as u32)))) != 0 {
            {
                {
                    {
                        ipc_logging_context__6 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__6, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[TUI is active, skipping wait]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[TUI is active, skipping wait]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        } else {
                            (0 as i32);
                        }
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_send_hpd_notification\0".as_ptr()) as *const u8), (1040 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
            break '__lbl_skip_wait;
        }
        if (((((skip_wait) as i32)) != 0) || ((((((hpd) as i32)) != 0) && ((((((*(dp)).mst).mst_active) as i32)) != 0)))) {
            break '__lbl_skip_wait;
        }
        if (((!(((*(dp)).mst).mst_active))) && ((((((!((!(((((*(dp)).state) & ((((64 as i32)) as u32)))) != 0))))) as i32)) == (((hpd) as i32))))) {
            break '__lbl_skip_wait;
        }
        if (wait_for_completion_timeout((((&raw mut (*(dp)).notification_comp)) as *mut completion), (((1200 as i32)) as u64))) != 0 {
            break '__lbl_skip_wait;
        }
        if ((*(dp)).mst).mst_active {
            (((((*(dp)).mst).cbs).hpd).unwrap_unchecked())((((((&raw mut (*(dp)).dp_display)) as *mut dp_display)) as *mut core::ffi::c_void), hpd);
        } else {
            dp_display_send_hpd_event(dp);
        }
        if (!((wait_for_completion_timeout((((&raw mut (*(dp)).notification_comp)) as *mut completion), (((600 as i32)) as u64))) != 0)) {
            {
                {
                    ipc_logging_context__7 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__7, ((b"[w][%-4d]%s timeout\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((hpd) as i32)) != 0 { ((b"connect\0".as_ptr()) as *mut u8) } else { ((b"disconnect\0".as_ptr()) as *mut u8) }));
                }
                { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]%s timeout\n\0".as_ptr()) as *const u8), ((b"dp_display_send_hpd_notification\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((hpd) as i32)) != 0 { ((b"connect\0".as_ptr()) as *mut u8) } else { ((b"disconnect\0".as_ptr()) as *mut u8) })) };
            }
            ret = ((22 as i32)).wrapping_neg();
        }
    } // label: skip_wait
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_send_hpd_notification\0".as_ptr()) as *const u8), (1068 as i32), (8 as i32), (8738 as i32), (*(dp)).state, ((hpd) as i32), ret, (3235823343 as u32));
    return ret;
    0 as i32
}

// source line 1072
unsafe extern "C" fn dp_display_update_mst_state(mut dp: *mut dp_display_private, mut state: bool) {
    ((*(dp)).mst).mst_active = state;
    (*((*(dp)).panel)).mst_state = state;
}

// source line 1079
unsafe extern "C" fn dp_display_mst_init(mut dp: *mut dp_display_private) {
    let mut is_mst_receiver: bool = false;
    let mut clear_mstm_ctrl_timeout_us: u64 = (((100000 as i32)) as u64);
    let mut old_mstm_ctrl: u8 = 0 as u8;
    let mut ret: i32 = 0 as i32;
    if (((!((*((*(dp)).parser)).has_mst))) || ((!(((*(dp)).mst).drm_registered)))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst not enabled. has_mst:%d, registered:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*((*(dp)).parser)).has_mst) as i32), ((((*(dp)).mst).drm_registered) as i32));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst not enabled. has_mst:%d, registered:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*((*(dp)).parser)).has_mst) as i32), ((((*(dp)).mst).drm_registered) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
        return;
    }
    is_mst_receiver = (((*((*(dp)).panel)).read_mst_cap).unwrap_unchecked())((*(dp)).panel);
    if (!(is_mst_receiver)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]sink doesn't support mst\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]sink doesn't support mst\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        return;
    }
    drm_dp_dpcd_readb((*((*(dp)).aux)).drm_aux, (((273 as i32)) as u32), (((&raw mut (old_mstm_ctrl))) as *mut u8));
    drm_dp_dpcd_writeb((*((*(dp)).aux)).drm_aux, (((273 as i32)) as u32), (0 as u8));
    if (old_mstm_ctrl) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]MSTM_CTRL is not cleared, wait %luus\n\0".as_ptr()) as *const u8), (*(get_current())).pid, clear_mstm_ctrl_timeout_us);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]MSTM_CTRL is not cleared, wait %luus\n\0".as_ptr()) as *const u8), (*(get_current())).pid, clear_mstm_ctrl_timeout_us);
                } else {
                    (0 as i32);
                }
            }
        }
        usleep_range(clear_mstm_ctrl_timeout_us, ((clear_mstm_ctrl_timeout_us).wrapping_add((((1000 as i32)) as u64))));
    }
    ret = ((drm_dp_dpcd_writeb((*((*(dp)).aux)).drm_aux, (((273 as i32)) as u32), (((7 as i32)) as u8))) as i32);
    if ((ret) < ((0 as i32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]sink mst enablement failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]sink mst enablement failed\n\0".as_ptr()) as *const u8), ((b"dp_display_mst_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    dp_display_update_mst_state(dp, ((1 as i32)) != 0);
}

// source line 1121
unsafe extern "C" fn dp_display_set_mst_mgr_state(mut dp: *mut dp_display_private, mut state: bool) {
    if (!(((*(dp)).mst).mst_active)) {
        return;
    }
    if ((((*(dp)).mst).cbs).set_mgr_state).is_some() {
        (((((*(dp)).mst).cbs).set_mgr_state).unwrap_unchecked())((((((&raw mut (*(dp)).dp_display)) as *mut dp_display)) as *mut core::ffi::c_void), state);
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst_mgr_state: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((state) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst_mgr_state: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((state) as i32));
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 1133
unsafe extern "C" fn dp_display_host_init(mut dp: *mut dp_display_private) -> i32 {
    let mut flip: bool = false;
    let mut reset: bool = false;
    let mut rc: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error_ctrl: {
        flip = ((0 as i32)) != 0;
        rc = (0 as i32);
        if ((((*(dp)).state) & ((((2 as i32)) as u32)))) != 0 {
            {
                {
                    {
                        ipc_logging_context = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[already initialized]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[already initialized]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        } else {
                            (0 as i32);
                        }
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_host_init\0".as_ptr()) as *const u8), (1140 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
            return rc;
        }
        if (((*((*(dp)).hpd)).orientation) == ((((2 as i32)) as u32))) {
            flip = ((1 as i32)) != 0;
        }
        reset = ((if ((((*((*(dp)).debug)).sim_mode) as i32)) != 0 { (0 as i32) } else { (((!((*((*(dp)).hpd)).multi_func))) as i32) })) != 0;
        rc = (((*((*(dp)).power)).init).unwrap_unchecked())((*(dp)).power, flip);
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[w][%-4d]Power init failed.\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]Power init failed.\n\0".as_ptr()) as *const u8), ((b"dp_display_host_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_host_init\0".as_ptr()) as *const u8), (1152 as i32), (8 as i32), (13107 as i32), (*(dp)).state, (3235823343 as u32));
            return rc;
        }
        (((*((*(dp)).hpd)).host_init).unwrap_unchecked())((*(dp)).hpd, (((&raw mut (*((*(dp)).catalog)).hpd)) as *mut dp_catalog_hpd));
        rc = (((*((*(dp)).ctrl)).init).unwrap_unchecked())((*(dp)).ctrl, flip, reset);
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__2 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__2, ((b"[w][%-4d]Ctrl init Failed.\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]Ctrl init Failed.\n\0".as_ptr()) as *const u8), ((b"dp_display_host_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_host_init\0".as_ptr()) as *const u8), (1160 as i32), (8 as i32), (17476 as i32), (*(dp)).state, (3235823343 as u32));
            break '__lbl_error_ctrl;
        }
        enable_irq((((*(dp)).irq) as u32));
        dp_display_abort_hdcp(dp, ((0 as i32)) != 0);
        {
            { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
            {
                {
                    {
                        ipc_logging_context__3 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__3, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_INITIALIZED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_INITIALIZED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        } else {
                            (0 as i32);
                        }
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_host_init\0".as_ptr()) as *const u8), (1167 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
        }
        {
            {
                ipc_logging_context__4 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__4, ((b"[i][%-4d][OK]\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d][OK]\n\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                } else {
                    { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d][OK]\n\0".as_ptr()) as *const u8), ((b"dp_display_host_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
            }
        }
        return rc;
    } // label: error_ctrl
    (((*((*(dp)).hpd)).host_deinit).unwrap_unchecked())((*(dp)).hpd, (((&raw mut (*((*(dp)).catalog)).hpd)) as *mut dp_catalog_hpd));
    (((*((*(dp)).power)).deinit).unwrap_unchecked())((*(dp)).power);
    return rc;
    0 as i32
}

// source line 1179
unsafe extern "C" fn dp_display_panel_ready(mut dp: *mut dp_display_private) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((*(dp)).dp_display).is_edp {
        rc = (((*((*(dp)).power)).edp_panel_set_gpio).unwrap_unchecked())((*(dp)).power, (((3 as i32)) as u32), ((1 as i32)) != 0);
        if (rc) != 0 {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Cannot turn edp panel power on\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Cannot turn edp panel power on\0".as_ptr()) as *const u8), ((b"dp_display_panel_ready\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return rc;
        }
        if (!(((((*((*(dp)).catalog)).hpd).wait_for_edp_panel_ready).unwrap_unchecked())((((&raw mut (*((*(dp)).catalog)).hpd)) as *mut dp_catalog_hpd)))) {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]EDP PANEL is not ready yet, powering off panel\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]EDP PANEL is not ready yet, powering off panel\n\0".as_ptr()) as *const u8), ((b"dp_display_panel_ready\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = (((*((*(dp)).power)).edp_panel_set_gpio).unwrap_unchecked())((*(dp)).power, (((3 as i32)) as u32), ((0 as i32)) != 0);
            if (rc) != 0 {
                {
                    {
                        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Cannot turn edp panel power off\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Cannot turn edp panel power off\0".as_ptr()) as *const u8), ((b"dp_display_panel_ready\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                return rc;
            }
            return ((110 as i32)).wrapping_neg();
        }
    }
    (((*((*(dp)).panel)).init).unwrap_unchecked())((*(dp)).panel);
    return (0 as i32);
}

// source line 1205
unsafe extern "C" fn dp_display_host_ready(mut dp: *mut dp_display_private) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(((((*(dp)).state) & ((((2 as i32)) as u32)))) != 0)) {
        rc = dp_display_host_init(dp);
        if (rc) != 0 {
            {
                {
                    {
                        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[e][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not initialized]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"dp_display_host_ready\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not initialized]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state)) };
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_host_ready\0".as_ptr()) as *const u8), (1212 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
            return rc;
        }
    }
    if ((((*(dp)).state) & ((((4 as i32)) as u32)))) != 0 {
        {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[already ready]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[already ready]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    } else {
                        (0 as i32);
                    }
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_host_ready\0".as_ptr()) as *const u8), (1218 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
        }
        return rc;
    }
    (((*((*(dp)).aux)).abort).unwrap_unchecked())((*(dp)).aux, ((0 as i32)) != 0);
    (((*((*(dp)).ctrl)).abort).unwrap_unchecked())((*(dp)).ctrl, ((0 as i32)) != 0);
    (((*((*(dp)).aux)).init).unwrap_unchecked())((*(dp)).aux, (((&raw mut (*((*(dp)).parser)).aux_cfg)) as *mut dp_aux_cfg));
    rc = dp_display_panel_ready(dp);
    {
        { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
        {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_READY\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_READY\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    } else {
                        (0 as i32);
                    }
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_host_ready\0".as_ptr()) as *const u8), (1244 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
        }
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d][OK]\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d][OK]\n\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d][OK]\n\0".as_ptr()) as *const u8), ((b"dp_display_host_ready\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
        }
    }
    return rc;
}

// source line 1250
unsafe extern "C" fn dp_display_host_unready(mut dp: *mut dp_display_private) {
    if (!(((((*(dp)).state) & ((((2 as i32)) as u32)))) != 0)) {
        {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[w][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not initialized]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                }
                { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"dp_display_host_unready\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not initialized]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state)) };
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_host_unready\0".as_ptr()) as *const u8), (1253 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
        }
        return;
    }
    if (!(((((*(dp)).state) & ((((4 as i32)) as u32)))) != 0)) {
        {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not ready]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"dp_display_host_unready\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not ready]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state)) };
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_host_unready\0".as_ptr()) as *const u8), (1258 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
        }
        return;
    }
    {
        { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((4 as i32)))) as u32))); *__lp = __nv; __nv };
        {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_READY\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_READY\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    } else {
                        (0 as i32);
                    }
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_host_unready\0".as_ptr()) as *const u8), (1262 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
        }
    }
    (((*((*(dp)).aux)).deinit).unwrap_unchecked())((*(dp)).aux);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d][OK]\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d][OK]\n\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d][OK]\n\0".as_ptr()) as *const u8), ((b"dp_display_host_unready\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
        }
    }
}

// source line 1268
unsafe extern "C" fn dp_display_host_deinit(mut dp: *mut dp_display_private) {
    if ((*(dp)).active_stream_cnt) != 0 {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_host_deinit\0".as_ptr()) as *const u8), (1271 as i32), (8 as i32), (*(dp)).state, (*(dp)).active_stream_cnt, (3235823343 as u32));
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]active stream present\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]active stream present\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        return;
    }
    if (!(((((*(dp)).state) & ((((2 as i32)) as u32)))) != 0)) {
        {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not initialized]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"dp_display_host_deinit\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not initialized]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state)) };
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_host_deinit\0".as_ptr()) as *const u8), (1277 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
        }
        return;
    }
    if ((((*(dp)).state) & ((((4 as i32)) as u32)))) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]dp deinit before unready\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]dp deinit before unready\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        dp_display_host_unready(dp);
    }
    dp_display_abort_hdcp(dp, ((1 as i32)) != 0);
    (((*((*(dp)).ctrl)).deinit).unwrap_unchecked())((*(dp)).ctrl);
    (((*((*(dp)).hpd)).host_deinit).unwrap_unchecked())((*(dp)).hpd, (((&raw mut (*((*(dp)).catalog)).hpd)) as *mut dp_catalog_hpd));
    (((*((*(dp)).power)).deinit).unwrap_unchecked())((*(dp)).power);
    disable_irq((((*(dp)).irq) as u32));
    (*((*(dp)).aux)).state = (0 as u32);
    {
        { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u32))); *__lp = __nv; __nv };
        {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_INITIALIZED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_INITIALIZED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    } else {
                        (0 as i32);
                    }
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_host_deinit\0".as_ptr()) as *const u8), (1293 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
        }
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d][OK]\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d][OK]\n\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d][OK]\n\0".as_ptr()) as *const u8), ((b"dp_display_host_deinit\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
        }
    }
}

// source line 1299
unsafe extern "C" fn dp_display_hpd_irq_pending(mut dp: *mut dp_display_private) -> bool {
    let mut wait_timeout_ms: u64 = (0 as u64);
    let mut t_out: u64 = (0 as u64);
    let mut wait_time: u64 = (0 as u64);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            if (((!(((*(dp)).mst).mst_active))) && (((work_busy((((&raw mut (*(dp)).attention_work)) as *mut work_struct))) == ((((1 as i32)) as u32))))) {
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_hpd_irq_pending\0".as_ptr()) as *const u8), (1321 as i32), (8 as i32), (*(dp)).state, (99 as i32), jiffies_to_msecs(t_out), (3235823343 as u32));
                {
                    {
                        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Attention pending, skip HPD notification\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Attention pending, skip HPD notification\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                        } else {
                            (0 as i32);
                        }
                    }
                }
                return ((1 as i32)) != 0;
            }
            reinit_completion((((&raw mut (*(dp)).attention_comp)) as *mut completion));
            wait_timeout_ms = { let mut __UNIQUE_ID_x__724: u64 = (*((*(dp)).debug)).connect_notification_delay_ms;
let mut __UNIQUE_ID_y__725: u64 = (((((5000 as i32)) as u64)).wrapping_sub(wait_time));
(if ((__UNIQUE_ID_x__724) < (__UNIQUE_ID_y__725)) { __UNIQUE_ID_x__724 } else { __UNIQUE_ID_y__725 }) };
            t_out = wait_for_completion_timeout((((&raw mut (*(dp)).attention_comp)) as *mut completion), msecs_to_jiffies(((wait_timeout_ms) as u32)));
            { let __old = wait_time; let __nv = __old.wrapping_add((if ((t_out) == ((0 as u64))) { wait_timeout_ms } else { t_out })); wait_time = __nv; __nv };
        }
        if !(((((wait_timeout_ms) < (wait_time))) && (((wait_time) < ((((5000 as i32)) as u64)))))) { break '__kf_loop_1; }
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]wait_timeout=%lu ms, time_waited=%lu ms\n\0".as_ptr()) as *const u8), (*(get_current())).pid, wait_timeout_ms, wait_time);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]wait_timeout=%lu ms, time_waited=%lu ms\n\0".as_ptr()) as *const u8), (*(get_current())).pid, wait_timeout_ms, wait_time);
            } else {
                (0 as i32);
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1348
unsafe extern "C" fn dp_display_process_hpd_high(mut dp: *mut dp_display_private) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut __UNIQUE_ID_x__726: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__727: u32 = 0 as u32;
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__6: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__8: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__9: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        '__lbl_err_unlock: {
            '__lbl_err_state: {
                '__lbl_err_unready: {
                    '__lbl_err_mst: {
                        rc = ((22 as i32)).wrapping_neg();
                        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_process_hpd_high\0".as_ptr()) as *const u8), (1352 as i32), (8 as i32), (4369 as i32), (*(dp)).state, (3235823343 as u32));
                        mutex_lock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
                        if ((((*(dp)).state) & ((((8 as i32)) as u32)))) != 0 {
                            {
                                {
                                    ipc_logging_context = get_ipc_log_context();
                                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]dp already connected, skipping hpd high\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                                }
                                {
                                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]dp already connected, skipping hpd high\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                                    } else {
                                        (0 as i32);
                                    }
                                }
                            }
                            mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
                            return ((106 as i32)).wrapping_neg();
                        }
                        {
                            { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
                            {
                                {
                                    {
                                        ipc_logging_context__1 = get_ipc_log_context();
                                        ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_CONNECTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                                    }
                                    {
                                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_CONNECTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                                        } else {
                                            (0 as i32);
                                        }
                                    }
                                }
                                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_process_hpd_high\0".as_ptr()) as *const u8), (1361 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
                            }
                        }
                        ((*(dp)).dp_display).max_pclk_khz = { let mut __UNIQUE_ID_x__726: u32 = (*((*(dp)).parser)).max_pclk_khz;
let mut __UNIQUE_ID_y__727: u32 = (*((*(dp)).debug)).max_pclk_khz;
{
    {
    }
}
(if ((__UNIQUE_ID_x__726) < (__UNIQUE_ID_y__727)) { __UNIQUE_ID_x__726 } else { __UNIQUE_ID_y__727 }) };
                        if (((((((((!((*((*(dp)).debug)).sim_mode))) && ((!((*(dp)).no_aux_switch))))) && ((!((*((*(dp)).parser)).gpio_aux_switch))))) && (!((*(dp)).aux_switch_node).is_null()))) && (((*((*(dp)).aux)).switch_configure).is_some())) {
                            rc = (((*((*(dp)).aux)).switch_configure).unwrap_unchecked())((*(dp)).aux, ((1 as i32)) != 0, (((*((*(dp)).hpd)).orientation) as i32));
                            if (rc) != 0 {
                                break '__lbl_err_state;
                            }
                        }
                        if ((((((*(dp)).state) & ((((1024 as i32)) as u32)))) != 0) && (((((*(dp)).state) & ((((1 as i32)) as u32)))) != 0)) {
                            rc = dp_display_host_init(dp);
                            if (rc) != 0 {
                                {
                                    {
                                        ipc_logging_context__2 = get_ipc_log_context();
                                        ipc_log_string(ipc_logging_context__2, ((b"[w][%-4d]Host init Failed\0".as_ptr()) as *const u8), (*(get_current())).pid);
                                    }
                                    { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]Host init Failed\0".as_ptr()) as *const u8), ((b"dp_display_process_hpd_high\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                                }
                                if (!(((((*(dp)).state) & ((((128 as i32)) as u32)))) != 0)) {
                                    {
                                        { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((8 as i32)))) as u32))); *__lp = __nv; __nv };
                                        {
                                            {
                                                {
                                                    ipc_logging_context__3 = get_ipc_log_context();
                                                    ipc_log_string(ipc_logging_context__3, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_CONNECTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                                                }
                                                {
                                                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_CONNECTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                                                    } else {
                                                        (0 as i32);
                                                    }
                                                }
                                            }
                                            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_process_hpd_high\0".as_ptr()) as *const u8), (1396 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
                                        }
                                    }
                                }
                                break '__lbl_err_unlock;
                            }
                            {
                                { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1024 as i32)))) as u32))); *__lp = __nv; __nv };
                                {
                                    {
                                        {
                                            ipc_logging_context__4 = get_ipc_log_context();
                                            ipc_log_string(ipc_logging_context__4, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_SRC_PWRDN\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                                        }
                                        {
                                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_SRC_PWRDN\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                                            } else {
                                                (0 as i32);
                                            }
                                        }
                                    }
                                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_process_hpd_high\0".as_ptr()) as *const u8), (1406 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
                                }
                            }
                        }
                        rc = dp_display_host_ready(dp);
                        if (rc) != 0 {
                            {
                                {
                                    {
                                        ipc_logging_context__5 = get_ipc_log_context();
                                        ipc_log_string(ipc_logging_context__5, ((b"[e][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[ready failed]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                                    }
                                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"dp_display_process_hpd_high\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[ready failed]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state)) };
                                }
                                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_process_hpd_high\0".as_ptr()) as *const u8), (1411 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
                            }
                            break '__lbl_err_state;
                        }
                        (((*((*(dp)).link)).psm_config).unwrap_unchecked())((*(dp)).link, (((&raw mut (*((*(dp)).panel)).link_info)) as *mut drm_dp_link), ((0 as i32)) != 0);
                        (*((*(dp)).debug)).psm_enabled = ((0 as i32)) != 0;
                        if (!(!(((*(dp)).dp_display).base_connector).is_null())) {
                            break '__lbl_err_unready;
                        }
                        rc = (((*((*(dp)).panel)).read_sink_caps).unwrap_unchecked())((*(dp)).panel, ((*(dp)).dp_display).base_connector, (*((*(dp)).hpd)).multi_func);
                        if ((((rc) == (((110 as i32)).wrapping_neg()))) || (((rc) == (((107 as i32)).wrapping_neg())))) {
                            break '__lbl_err_unready;
                        }
                        if ((((((*((*(dp)).debug)).read_edid_error) as i32)) != 0) || (((rc) == (((67 as i32)).wrapping_neg())))) {
                            (*((*(dp)).debug)).read_edid_error = ((0 as i32)) != 0;
                            if ((((*(dp)).state) & ((((4096 as i32)) as u32)))) != 0 {
                                { let __lp = ((&raw mut (*(dp)).reconnect_times)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                                if (((*(dp)).reconnect_times) <= ((0 as i32))) {
                                    { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((4096 as i32)))) as u32))); *__lp = __nv; __nv };
                                    {
                                        {
                                            {
                                                ipc_logging_context__6 = get_ipc_log_context();
                                                ipc_log_string(ipc_logging_context__6, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_PANEL_RECONNECT\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                                            }
                                            {
                                                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_PANEL_RECONNECT\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                                                } else {
                                                    (0 as i32);
                                                }
                                            }
                                        }
                                        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_process_hpd_high\0".as_ptr()) as *const u8), (1443 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
                                    }
                                }
                                {
                                    {
                                        ipc_logging_context__7 = get_ipc_log_context();
                                        ipc_log_string(ipc_logging_context__7, ((b"[i][%-4d]dp reconnected, read edid error. reconnect:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp)).reconnect_times);
                                    }
                                    {
                                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                            { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]dp reconnected, read edid error. reconnect:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp)).reconnect_times) };
                                        } else {
                                            { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]dp reconnected, read edid error. reconnect:%d\n\0".as_ptr()) as *const u8), ((b"dp_display_process_hpd_high\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp)).reconnect_times) };
                                        }
                                    }
                                }
                                break '__lbl_err_unready;
                            }
                        }
                        {
                            {
                                ipc_logging_context__8 = get_ipc_log_context();
                                ipc_log_string(ipc_logging_context__8, ((b"[i][%-4d]Process panel status Ok!!!\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                            }
                            {
                                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                    { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]Process panel status Ok!!!\n\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                                } else {
                                    { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]Process panel status Ok!!!\n\0".as_ptr()) as *const u8), ((b"dp_display_process_hpd_high\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                                }
                            }
                        }
                        if (drm_dp_lttpr_count((((&raw mut (*((*(dp)).panel)).lttpr_common_caps)) as *mut u8))) != 0 {
                            (((*((*(dp)).panel)).set_lttpr_mode).unwrap_unchecked())((*(dp)).panel, ((1 as i32)) != 0);
                        }
                        (((*((*(dp)).link)).process_request).unwrap_unchecked())((*(dp)).link);
                        (((*((*(dp)).panel)).handle_sink_request).unwrap_unchecked())((*(dp)).panel);
                        dp_display_mst_init(dp);
                        rc = (((*((*(dp)).ctrl)).on).unwrap_unchecked())((*(dp)).ctrl, ((*(dp)).mst).mst_active, (*((*(dp)).panel)).fec_en, (*((*(dp)).panel)).dsc_en, ((0 as i32)) != 0);
                        if (rc) != 0 {
                            break '__lbl_err_mst;
                        }
                        (*(dp)).process_hpd_connect = ((0 as i32)) != 0;
                        dp_display_set_mst_mgr_state(dp, ((1 as i32)) != 0);
                        mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
                        if dp_display_hpd_irq_pending(dp) {
                            break '__lbl_end;
                        }
                        if (((!((rc) != 0))) && ((!(((((*(dp)).state) & ((((256 as i32)) as u32)))) != 0)))) {
                            dp_display_send_hpd_notification(dp, ((0 as i32)) != 0);
                        }
                        break '__lbl_end;
                    } // label: err_mst
                    dp_display_update_mst_state(dp, ((0 as i32)) != 0);
                } // label: err_unready
                dp_display_host_deinit(dp);
            } // label: err_state
            {
                { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((8 as i32)))) as u32))); *__lp = __nv; __nv };
                {
                    {
                        {
                            ipc_logging_context__9 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__9, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_CONNECTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        }
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_CONNECTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                            } else {
                                (0 as i32);
                            }
                        }
                    }
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_process_hpd_high\0".as_ptr()) as *const u8), (1498 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
                }
            }
        } // label: err_unlock
        mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    } // label: end
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_process_hpd_high\0".as_ptr()) as *const u8), (1502 as i32), (8 as i32), (8738 as i32), (*(dp)).state, rc, (3235823343 as u32));
    return rc;
    0 as i32
}

// source line 1506
unsafe extern "C" fn dp_display_process_mst_hpd_low(mut dp: *mut dp_display_private, mut skip_wait: bool) {
    let mut rc: i32 = (0 as i32);
    if ((*(dp)).mst).mst_active {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst_hpd_low work\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst_hpd_low work\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        if ((((((*(dp)).state) & ((((16 as i32)) as u32)))) != 0) || (((((*(dp)).state) & ((((64 as i32)) as u32)))) != 0)) {
            rc = dp_display_send_hpd_notification(dp, skip_wait);
        }
        dp_display_set_mst_mgr_state(dp, ((0 as i32)) != 0);
        dp_display_update_mst_state(dp, ((0 as i32)) != 0);
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst_hpd_low. mst_active:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((*(dp)).mst).mst_active) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst_hpd_low. mst_active:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((*(dp)).mst).mst_active) as i32));
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 1532
unsafe extern "C" fn dp_display_process_hpd_low(mut dp: *mut dp_display_private, mut skip_wait: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    {
        { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((8 as i32)))) as u32))); *__lp = __nv; __nv };
        {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_CONNECTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_CONNECTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    } else {
                        (0 as i32);
                    }
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_process_hpd_low\0".as_ptr()) as *const u8), (1536 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
        }
    }
    (*(dp)).process_hpd_connect = ((0 as i32)) != 0;
    dp_audio_enable(dp, ((0 as i32)) != 0);
    if ((*(dp)).mst).mst_active {
        dp_display_process_mst_hpd_low(dp, skip_wait);
    } else {
        if ((((((*(dp)).state) & ((((16 as i32)) as u32)))) != 0) || (((((*(dp)).state) & ((((64 as i32)) as u32)))) != 0)) {
            rc = dp_display_send_hpd_notification(dp, skip_wait);
        }
    }
    mutex_lock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    if (!(((*(dp)).active_stream_cnt) != 0)) {
        (((*((*(dp)).ctrl)).off).unwrap_unchecked())((*(dp)).ctrl);
    }
    mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    (*((*(dp)).panel)).video_test = ((0 as i32)) != 0;
    return rc;
}

// source line 1558
unsafe extern "C" fn dp_display_aux_switch_callback(mut __kw_self: *mut notifier_block, mut event: u64, mut data: *mut core::ffi::c_void) -> i32 {
    return (0 as i32);
}

// source line 1564
unsafe extern "C" fn dp_display_init_aux_switch(mut dp: *mut dp_display_private) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut nb: notifier_block = core::mem::zeroed::<notifier_block>();
    let mut max_retries: u32 = (((50 as i32)) as u32);
    let mut retry: u32 = 0 as u32;
    if (*(dp)).aux_switch_ready {
        return rc;
    }
    if (!(((*((*(dp)).aux)).switch_register_notifier).is_some())) {
        return rc;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_init_aux_switch\0".as_ptr()) as *const u8), (1577 as i32), (8 as i32), (4369 as i32), (3235823343 as u32));
    (nb).notifier_call = Some(dp_display_aux_switch_callback);
    (nb).priority = (0 as i32);
    {
        retry = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old }; }
            if !(((retry) < (max_retries))) { break '__kf_loop_1; }
            rc = (((*((*(dp)).aux)).switch_register_notifier).unwrap_unchecked())((((&raw mut (nb))) as *mut notifier_block), (*(dp)).aux_switch_node);
            if ((rc) == ((0 as i32))) {
                {
                    {
                        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]registered notifier successfully\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]registered notifier successfully\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                        } else {
                            (0 as i32);
                        }
                    }
                }
                (*(dp)).aux_switch_ready = ((1 as i32)) != 0;
                break '__kf_loop_1;
            } else {
                {
                    {
                        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]failed to register notifier retry=%d rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, retry, rc);
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]failed to register notifier retry=%d rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, retry, rc);
                        } else {
                            (0 as i32);
                        }
                    }
                }
                msleep((((100 as i32)) as u32));
            }
        }
    }
    if ((retry) == (max_retries)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[w][%-4d]Failed to register fsa notifier\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]Failed to register fsa notifier\n\0".as_ptr()) as *const u8), ((b"dp_display_init_aux_switch\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        (*(dp)).aux_switch_ready = ((0 as i32)) != 0;
        return rc;
    }
    if ((*((*(dp)).aux)).switch_unregister_notifier).is_some() {
        (((*((*(dp)).aux)).switch_unregister_notifier).unwrap_unchecked())((((&raw mut (nb))) as *mut notifier_block), (*(dp)).aux_switch_node);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_init_aux_switch\0".as_ptr()) as *const u8), (1607 as i32), (8 as i32), (8738 as i32), rc, (3235823343 as u32));
    return rc;
}

// source line 1611
unsafe extern "C" fn dp_display_usbpd_configure_cb(mut dev: *mut device) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    if (!(!(dev).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid dev\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid dev\n\0".as_ptr()) as *const u8), ((b"dp_display_usbpd_configure_cb\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    dp = ((dev_get_drvdata(((dev) as *const device))) as *mut dp_display_private);
    if (!(!(dp).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]no driver data found\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]no driver data found\n\0".as_ptr()) as *const u8), ((b"dp_display_usbpd_configure_cb\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((19 as i32)).wrapping_neg();
    }
    if (!(((*(((*(dp)).dp_display).drm_dev)).mode_config).poll_enabled)) {
        let mut poll_timeout: i32 = (10000 as i32);
        let mut i: i32 = 0 as i32;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !((((!(((*(((*(dp)).dp_display).drm_dev)).mode_config).poll_enabled))) && (((i) < (poll_timeout))))) { break '__kf_loop_1; }
                usleep_range((((1000 as i32)) as u64), (((1100 as i32)) as u64));
            }
        }
        if ((i) == (poll_timeout)) {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]driver is not loaded\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]driver is not loaded\n\0".as_ptr()) as *const u8), ((b"dp_display_usbpd_configure_cb\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((19 as i32)).wrapping_neg();
        }
    }
    if (((((((((!((*((*(dp)).debug)).sim_mode))) && ((!((*(dp)).no_aux_switch))))) && ((!((*((*(dp)).parser)).gpio_aux_switch))))) && (!((*(dp)).aux_switch_node).is_null()))) && (((*((*(dp)).aux)).switch_configure).is_some())) {
        rc = dp_display_init_aux_switch(dp);
        if (rc) != 0 {
            return rc;
        }
        rc = (((*((*(dp)).aux)).switch_configure).unwrap_unchecked())((*(dp)).aux, ((1 as i32)) != 0, (((*((*(dp)).hpd)).orientation) as i32));
        if (rc) != 0 {
            return rc;
        }
    }
    mutex_lock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    (*(dp)).reconnect_times = (4 as i32);
    if ((((*(dp)).state) & ((((2048 as i32)) as u32)))) != 0 {
        {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[TUI is active]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[TUI is active]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    } else {
                        (0 as i32);
                    }
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_usbpd_configure_cb\0".as_ptr()) as *const u8), (1664 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
        }
        mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
        return (0 as i32);
    }
    {
        { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((256 as i32)))) as u32))); *__lp = __nv; __nv };
        {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_ABORTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_ABORTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    } else {
                        (0 as i32);
                    }
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_usbpd_configure_cb\0".as_ptr()) as *const u8), (1669 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
        }
    }
    {
        { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
        {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_CONFIGURED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_CONFIGURED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    } else {
                        (0 as i32);
                    }
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_usbpd_configure_cb\0".as_ptr()) as *const u8), (1670 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
        }
    }
    {
        { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4096 as i32)) as u32))); *__lp = __nv; __nv };
        {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_PANEL_RECONNECT\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_PANEL_RECONNECT\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    } else {
                        (0 as i32);
                    }
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_usbpd_configure_cb\0".as_ptr()) as *const u8), (1672 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
        }
    }
    rc = dp_display_host_init(dp);
    if (rc) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Host init Failed\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Host init Failed\0".as_ptr()) as *const u8), ((b"dp_display_usbpd_configure_cb\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
        return rc;
    }
    if (*((*(dp)).hpd)).hpd_high {
        queue_work((*(dp)).wq, (((&raw mut (*(dp)).connect_work)) as *mut work_struct));
    } else {
        (*(dp)).process_hpd_connect = ((1 as i32)) != 0;
    }
    mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 1692
unsafe extern "C" fn dp_display_clear_reservation(mut dp: *mut dp_display, mut panel: *mut dp_panel) {
    let mut dp_display: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    if (((!(!(dp).is_null()))) || ((!(!(panel).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid params\n\0".as_ptr()) as *const u8), ((b"dp_display_clear_reservation\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    dp_display = { {
}
(((((((dp) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    mutex_lock((((&raw mut (*(dp_display)).accounting_lock)) as *mut mutex));
    { let __lp = ((&raw mut (*(dp_display)).tot_lm_blks_in_use)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((*(panel)).max_lm); *__lp = __nv; __nv };
    (*(panel)).max_lm = (0 as u32);
    mutex_unlock((((&raw mut (*(dp_display)).accounting_lock)) as *mut mutex));
}

// source line 1711
unsafe extern "C" fn dp_display_clear_dsc_resources(mut dp: *mut dp_display_private, mut panel: *mut dp_panel) {
    { let __lp = ((&raw mut (*(dp)).tot_dsc_blks_in_use)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((*(panel)).dsc_blks_in_use); *__lp = __nv; __nv };
    (*(panel)).dsc_blks_in_use = (0 as u32);
}

// source line 1718
unsafe extern "C" fn dp_display_get_mst_pbn_div(mut dp_display: *mut dp_display) -> i32 {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut link_rate: u32 = 0 as u32;
    let mut lane_count: u32 = 0 as u32;
    if (!(!(dp_display).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid params\n\0".as_ptr()) as *const u8), ((b"dp_display_get_mst_pbn_div\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return (0 as i32);
    }
    dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    link_rate = ((drm_dp_bw_code_to_link_rate(((((*((*(dp)).link)).link_params).bw_code) as u8))) as u32);
    lane_count = ((*((*(dp)).link)).link_params).lane_count;
    return (({ let __a: u32 = ((link_rate).wrapping_mul(lane_count)); let __b: u32 = (((54000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
}

// source line 1735
unsafe extern "C" fn dp_display_stream_pre_disable(mut dp: *mut dp_display_private, mut dp_panel: *mut dp_panel) -> i32 {
    if (!(((*(dp)).active_stream_cnt) != 0)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[w][%-4d]streams already disabled cnt=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp)).active_stream_cnt);
            }
            { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]streams already disabled cnt=%d\n\0".as_ptr()) as *const u8), ((b"dp_display_stream_pre_disable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp)).active_stream_cnt) };
        }
        return (0 as i32);
    }
    (((*((*(dp)).ctrl)).stream_pre_off).unwrap_unchecked())((*(dp)).ctrl, dp_panel);
    return (0 as i32);
}

// source line 1749
unsafe extern "C" fn dp_display_stream_disable(mut dp: *mut dp_display_private, mut dp_panel: *mut dp_panel) {
    if (!(((*(dp)).active_stream_cnt) != 0)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[w][%-4d]streams already disabled cnt=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp)).active_stream_cnt);
            }
            { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]streams already disabled cnt=%d\n\0".as_ptr()) as *const u8), ((b"dp_display_stream_disable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp)).active_stream_cnt) };
        }
        return;
    }
    if (((((*(dp_panel)).stream_id) == ((((2 as i32)) as u32)))) || ((!(!((*((((&raw mut (*(dp)).active_panels)) as *mut *mut dp_panel)).wrapping_offset(((*(dp_panel)).stream_id) as isize))).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]panel is already disabled\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]panel is already disabled\n\0".as_ptr()) as *const u8), ((b"dp_display_stream_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    dp_display_clear_dsc_resources(dp, dp_panel);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]stream_id=%d, active_stream_cnt=%d, tot_dsc_blks_in_use=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_panel)).stream_id, (*(dp)).active_stream_cnt, (*(dp)).tot_dsc_blks_in_use);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]stream_id=%d, active_stream_cnt=%d, tot_dsc_blks_in_use=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_panel)).stream_id, (*(dp)).active_stream_cnt, (*(dp)).tot_dsc_blks_in_use);
            } else {
                (0 as i32);
            }
        }
    }
    (((*((*(dp)).ctrl)).stream_off).unwrap_unchecked())((*(dp)).ctrl, dp_panel);
    (*((((&raw mut (*(dp)).active_panels)) as *mut *mut dp_panel)).wrapping_offset(((*(dp_panel)).stream_id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    { let __lp = ((&raw mut (*(dp)).active_stream_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
}

// source line 1775
unsafe extern "C" fn dp_display_clean(mut dp: *mut dp_display_private, mut skip_wait: bool) {
    let mut idx: i32 = 0 as i32;
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut status: *mut dp_link_hdcp_status = (((&raw mut (*((*(dp)).link)).hdcp_status)) as *mut dp_link_hdcp_status);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_clean\0".as_ptr()) as *const u8), (1781 as i32), (8 as i32), (4369 as i32), (*(dp)).state, (3235823343 as u32));
    if ((((*(dp)).state) & ((((2048 as i32)) as u32)))) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[w][%-4d]TUI is active\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]TUI is active\n\0".as_ptr()) as *const u8), ((b"dp_display_clean\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if (((((dp_display_is_hdcp_enabled(dp)) as i32)) != 0) && ((((*(status)).hdcp_state) != ((0 as i32))))) {
        cancel_delayed_work_sync((((&raw mut (*(dp)).hdcp_cb_work)) as *mut delayed_work));
        if ((*(((*(dp)).hdcp).ops)).off).is_some() {
            (((*(((*(dp)).hdcp).ops)).off).unwrap_unchecked())(((*(dp)).hdcp).data);
        }
        dp_display_update_hdcp_status(dp, ((1 as i32)) != 0);
    }
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(dp)).active_panels)) as *mut *mut dp_panel)).wrapping_offset((idx) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            dp_panel = (*((((&raw mut (*(dp)).active_panels)) as *mut *mut dp_panel)).wrapping_offset((idx) as isize));
            if (*(dp_panel)).audio_supported {
                (((*((*(dp_panel)).audio)).off).unwrap_unchecked())((*(dp_panel)).audio, skip_wait);
            }
            if (!(skip_wait)) {
                dp_display_stream_pre_disable(dp, dp_panel);
            }
            dp_display_stream_disable(dp, dp_panel);
            dp_display_clear_reservation((((&raw mut (*(dp)).dp_display)) as *mut dp_display), dp_panel);
            (((*(dp_panel)).deinit).unwrap_unchecked())(dp_panel, (0 as u32));
        }
    }
    {
        { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((72 as i32)))) as u32))); *__lp = __nv; __nv };
        {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_ENABLED | DP_STATE_CONNECTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_ENABLED | DP_STATE_CONNECTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    } else {
                        (0 as i32);
                    }
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_clean\0".as_ptr()) as *const u8), (1812 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
        }
    }
    (((*((*(dp)).ctrl)).off).unwrap_unchecked())((*(dp)).ctrl);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_clean\0".as_ptr()) as *const u8), (1815 as i32), (8 as i32), (8738 as i32), (*(dp)).state, (3235823343 as u32));
}

// source line 1818
unsafe extern "C" fn dp_display_handle_disconnect(mut dp: *mut dp_display_private, mut skip_wait: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_handle_disconnect\0".as_ptr()) as *const u8), (1822 as i32), (8 as i32), (4369 as i32), (*(dp)).state, (3235823343 as u32));
    rc = dp_display_process_hpd_low(dp, skip_wait);
    if (rc) != 0 {
        (((*((*(dp)).ctrl)).abort).unwrap_unchecked())((*(dp)).ctrl, ((1 as i32)) != 0);
        (((*((*(dp)).aux)).abort).unwrap_unchecked())((*(dp)).aux, ((1 as i32)) != 0);
    }
    mutex_lock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    if ((((*(dp)).state) & ((((64 as i32)) as u32)))) != 0 {
        dp_display_clean(dp, skip_wait);
    }
    dp_display_host_unready(dp);
    (*(dp)).tot_lm_blks_in_use = (0 as u32);
    (*(dp)).reconnect_times = (4 as i32);
    mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_handle_disconnect\0".as_ptr()) as *const u8), (1843 as i32), (8 as i32), (8738 as i32), (*(dp)).state, (3235823343 as u32));
    return rc;
}

// source line 1847
unsafe extern "C" fn dp_display_disconnect_sync(mut dp: *mut dp_display_private) {
    let mut disconnect_delay_ms: i32 = 0 as i32;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_disconnect_sync\0".as_ptr()) as *const u8), (1851 as i32), (8 as i32), (4369 as i32), (*(dp)).state, (3235823343 as u32));
    {
        { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u32))); *__lp = __nv; __nv };
        {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_ABORTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_ABORTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    } else {
                        (0 as i32);
                    }
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_disconnect_sync\0".as_ptr()) as *const u8), (1853 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
        }
    }
    (((*((*(dp)).ctrl)).abort).unwrap_unchecked())((*(dp)).ctrl, ((1 as i32)) != 0);
    (((*((*(dp)).aux)).abort).unwrap_unchecked())((*(dp)).aux, ((1 as i32)) != 0);
    cancel_work_sync((((&raw mut (*(dp)).connect_work)) as *mut work_struct));
    cancel_work_sync((((&raw mut (*(dp)).attention_work)) as *mut work_struct));
    cancel_work_sync((((&raw mut (*(dp)).disconnect_work)) as *mut work_struct));
    { let mut _wq: *mut workqueue_struct = (*(dp)).wq;
__flush_workqueue(_wq);
 };
    disconnect_delay_ms = (({ let mut __UNIQUE_ID_x__729: u32 = (*((*(dp)).debug)).disconnect_delay_ms;
let mut __UNIQUE_ID_y__730: u32 = (((10000 as i32)) as u32);
(if ((__UNIQUE_ID_x__729) < (__UNIQUE_ID_y__730)) { __UNIQUE_ID_x__729 } else { __UNIQUE_ID_y__730 }) }) as i32);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]disconnect delay = %d ms\n\0".as_ptr()) as *const u8), (*(get_current())).pid, disconnect_delay_ms);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]disconnect delay = %d ms\n\0".as_ptr()) as *const u8), (*(get_current())).pid, disconnect_delay_ms);
            } else {
                (0 as i32);
            }
        }
    }
    msleep(((disconnect_delay_ms) as u32));
    dp_display_handle_disconnect(dp, ((0 as i32)) != 0);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_disconnect_sync\0".as_ptr()) as *const u8), (1879 as i32), (8 as i32), (8738 as i32), (*(dp)).state, disconnect_delay_ms, (3235823343 as u32));
}

// source line 1882
unsafe extern "C" fn dp_display_usbpd_disconnect_cb(mut dev: *mut device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        if (!(!(dev).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid dev\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid dev\n\0".as_ptr()) as *const u8), ((b"dp_display_usbpd_disconnect_cb\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        dp = ((dev_get_drvdata(((dev) as *const device))) as *mut dp_display_private);
        if (!(!(dp).is_null())) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]no driver data found\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]no driver data found\n\0".as_ptr()) as *const u8), ((b"dp_display_usbpd_disconnect_cb\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_usbpd_disconnect_cb\0".as_ptr()) as *const u8), (1901 as i32), (8 as i32), (4369 as i32), (*(dp)).state, (((*((*(dp)).debug)).psm_enabled) as i32), (3235823343 as u32));
        if ((((((*(dp)).state) & ((((256 as i32)) as u32)))) != 0) && (((((*(dp)).state) & ((((4 as i32)) as u32)))) != 0)) {
            {
                {
                    ipc_logging_context__2 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]disconnect already in progress\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]disconnect already in progress\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_usbpd_disconnect_cb\0".as_ptr()) as *const u8), (1907 as i32), (8 as i32), (13107 as i32), (*(dp)).state, (3235823343 as u32));
            return (0 as i32);
        }
        if ((((((*((*(dp)).debug)).psm_enabled) as i32)) != 0) && (((((*(dp)).state) & ((((4 as i32)) as u32)))) != 0)) {
            (((*((*(dp)).link)).psm_config).unwrap_unchecked())((*(dp)).link, (((&raw mut (*((*(dp)).panel)).link_info)) as *mut drm_dp_link), ((1 as i32)) != 0);
        }
        (((*((*(dp)).ctrl)).abort).unwrap_unchecked())((*(dp)).ctrl, ((1 as i32)) != 0);
        (((*((*(dp)).aux)).abort).unwrap_unchecked())((*(dp)).aux, ((1 as i32)) != 0);
        if (((((((!((*((*(dp)).debug)).sim_mode))) && ((!((*(dp)).no_aux_switch))))) && ((!((*((*(dp)).parser)).gpio_aux_switch))))) && (((*((*(dp)).aux)).switch_configure).is_some())) {
            (((*((*(dp)).aux)).switch_configure).unwrap_unchecked())((*(dp)).aux, ((0 as i32)) != 0, (0 as i32));
        }
        dp_display_disconnect_sync(dp);
        mutex_lock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
        dp_display_host_deinit(dp);
        {
            { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u32))); *__lp = __nv; __nv };
            {
                {
                    {
                        ipc_logging_context__3 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__3, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_CONFIGURED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_CONFIGURED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        } else {
                            (0 as i32);
                        }
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_usbpd_disconnect_cb\0".as_ptr()) as *const u8), (1925 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
        }
        mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_usbpd_disconnect_cb\0".as_ptr()) as *const u8), (1928 as i32), (8 as i32), (8738 as i32), (*(dp)).state, (3235823343 as u32));
    } // label: end
    return rc;
    0 as i32
}

// source line 1933
unsafe extern "C" fn dp_display_stream_enable(mut dp: *mut dp_display_private, mut dp_panel: *mut dp_panel) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = (((*((*(dp)).ctrl)).stream_on).unwrap_unchecked())((*(dp)).ctrl, dp_panel);
    if ((*((*(dp)).debug)).tpg_pattern) != 0 {
        (((*(dp_panel)).tpg_config).unwrap_unchecked())(dp_panel, (*((*(dp)).debug)).tpg_pattern);
    }
    if (!((rc) != 0)) {
        (*((((&raw mut (*(dp)).active_panels)) as *mut *mut dp_panel)).wrapping_offset(((*(dp_panel)).stream_id) as isize)) = dp_panel;
        { let __lp = ((&raw mut (*(dp)).active_stream_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]dp active_stream_cnt:%d, tot_dsc_blks_in_use=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp)).active_stream_cnt, (*(dp)).tot_dsc_blks_in_use);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]dp active_stream_cnt:%d, tot_dsc_blks_in_use=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp)).active_stream_cnt, (*(dp)).tot_dsc_blks_in_use);
            } else {
                (0 as i32);
            }
        }
    }
    return rc;
}

// source line 1955
unsafe extern "C" fn dp_display_mst_attention(mut dp: *mut dp_display_private) {
    if (((((((*(dp)).mst).mst_active) as i32)) != 0) && (((((*(dp)).mst).cbs).hpd_irq).is_some())) {
        (((((*(dp)).mst).cbs).hpd_irq).unwrap_unchecked())((((((&raw mut (*(dp)).dp_display)) as *mut dp_display)) as *mut core::ffi::c_void));
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst_attention_work. mst_active:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((*(dp)).mst).mst_active) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst_attention_work. mst_active:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((((*(dp)).mst).mst_active) as i32));
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 1963
unsafe extern "C" fn dp_display_attention_work(mut work: *mut work_struct) {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut rc: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit: {
        '__lbl_mst_attention: {
            '__lbl_cp_irq: {
                dp = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1640 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
                rc = (0 as i32);
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_attention_work\0".as_ptr()) as *const u8), (1969 as i32), (8 as i32), (4369 as i32), (*(dp)).state, (3235823343 as u32));
                mutex_lock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_attention_work\0".as_ptr()) as *const u8), (1971 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
                if ((((*(dp)).state) & ((((256 as i32)) as u32)))) != 0 {
                    {
                        {
                            ipc_logging_context = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context, ((b"[i][%-4d]Hpd off, not handling any attention\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                        }
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]Hpd off, not handling any attention\n\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                            } else {
                                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]Hpd off, not handling any attention\n\0".as_ptr()) as *const u8), ((b"dp_display_attention_work\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                            }
                        }
                    }
                    mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
                    break '__lbl_exit;
                }
                if (!(((((*(dp)).state) & ((((4 as i32)) as u32)))) != 0)) {
                    mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
                    break '__lbl_mst_attention;
                }
                if ((((*((*(dp)).link)).process_request).unwrap_unchecked())((*(dp)).link)) != 0 {
                    mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
                    break '__lbl_cp_irq;
                }
                mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_attention_work\0".as_ptr()) as *const u8), (1990 as i32), (8 as i32), (*(dp)).state, (*((*(dp)).link)).sink_request, (3235823343 as u32));
                if ((((*((*(dp)).link)).sink_request) & ((((512 as i32)) as u32)))) != 0 {
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_attention_work\0".as_ptr()) as *const u8), (1993 as i32), (8 as i32), (*(dp)).state, (512 as i32), (3235823343 as u32));
                    if (!(((*(dp)).mst).mst_active)) {
                        if dp_display_is_sink_count_zero(dp) {
                            dp_display_handle_disconnect(dp, ((0 as i32)) != 0);
                        } else {
                            queue_work((*(dp)).wq, (((&raw mut (*(dp)).connect_work)) as *mut work_struct));
                        }
                    }
                    break '__lbl_mst_attention;
                }
                if ((((*((*(dp)).link)).sink_request) & ((((2 as i32)) as u32)))) != 0 {
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_attention_work\0".as_ptr()) as *const u8), (2010 as i32), (8 as i32), (*(dp)).state, (2 as i32), (3235823343 as u32));
                    dp_display_handle_disconnect(dp, ((0 as i32)) != 0);
                    (*((*(dp)).panel)).video_test = ((1 as i32)) != 0;
                    queue_work((*(dp)).wq, (((&raw mut (*(dp)).connect_work)) as *mut work_struct));
                    break '__lbl_mst_attention;
                }
                if ((((*((*(dp)).link)).sink_request) & ((((137 as i32)) as u32)))) != 0 {
                    mutex_lock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
                    dp_audio_enable(dp, ((0 as i32)) != 0);
                    if ((((*((*(dp)).link)).sink_request) & ((((8 as i32)) as u32)))) != 0 {
                        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_attention_work\0".as_ptr()) as *const u8), (2031 as i32), (8 as i32), (*(dp)).state, (8 as i32), (3235823343 as u32));
                        (((*((*(dp)).ctrl)).process_phy_test_request).unwrap_unchecked())((*(dp)).ctrl);
                    }
                    if ((((*((*(dp)).link)).sink_request) & ((((1 as i32)) as u32)))) != 0 {
                        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_attention_work\0".as_ptr()) as *const u8), (2036 as i32), (8 as i32), (*(dp)).state, (1 as i32), (3235823343 as u32));
                        (((*((*(dp)).link)).send_test_response).unwrap_unchecked())((*(dp)).link);
                        rc = (((*((*(dp)).ctrl)).link_maintenance).unwrap_unchecked())((*(dp)).ctrl);
                    }
                    if ((((*((*(dp)).link)).sink_request) & ((((128 as i32)) as u32)))) != 0 {
                        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_attention_work\0".as_ptr()) as *const u8), (2042 as i32), (8 as i32), (*(dp)).state, (128 as i32), (3235823343 as u32));
                        rc = (((*((*(dp)).ctrl)).link_maintenance).unwrap_unchecked())((*(dp)).ctrl);
                    }
                    if (!((rc) != 0)) {
                        dp_audio_enable(dp, ((1 as i32)) != 0);
                    }
                    mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
                    if (rc) != 0 {
                        break '__lbl_exit;
                    }
                    if ((((*((*(dp)).link)).sink_request) & ((((9 as i32)) as u32)))) != 0 {
                        break '__lbl_mst_attention;
                    }
                }
            } // label: cp_irq
            if (((((dp_display_is_hdcp_enabled(dp)) as i32)) != 0) && (((*(((*(dp)).hdcp).ops)).cp_irq).is_some())) {
                (((*(((*(dp)).hdcp).ops)).cp_irq).unwrap_unchecked())(((*(dp)).hdcp).data);
            }
            if (!(((*(dp)).mst).mst_active)) {
                if (!(((((*(dp)).state) & ((((256 as i32)) as u32)))) != 0)) {
                    dp_display_send_hpd_notification(dp, ((0 as i32)) != 0);
                }
            }
        } // label: mst_attention
        dp_display_mst_attention(dp);
    } // label: exit
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_attention_work\0".as_ptr()) as *const u8), (2078 as i32), (8 as i32), (8738 as i32), (*(dp)).state, (3235823343 as u32));
}

// source line 2081
unsafe extern "C" fn dp_display_usbpd_attention_cb(mut dev: *mut device) -> i32 {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    if (!(!(dev).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid dev\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid dev\n\0".as_ptr()) as *const u8), ((b"dp_display_usbpd_attention_cb\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    dp = ((dev_get_drvdata(((dev) as *const device))) as *mut dp_display_private);
    if (!(!(dp).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]no driver data found\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]no driver data found\n\0".as_ptr()) as *const u8), ((b"dp_display_usbpd_attention_cb\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((19 as i32)).wrapping_neg();
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]hpd_irq:%d, hpd_high:%d, power_on:%d, is_connected:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*((*(dp)).hpd)).hpd_irq) as i32), (((*((*(dp)).hpd)).hpd_high) as i32), (((!((!(((((*(dp)).state) & ((((64 as i32)) as u32)))) != 0))))) as i32), (((!((!(((((*(dp)).state) & ((((8 as i32)) as u32)))) != 0))))) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]hpd_irq:%d, hpd_high:%d, power_on:%d, is_connected:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*((*(dp)).hpd)).hpd_irq) as i32), (((*((*(dp)).hpd)).hpd_high) as i32), (((!((!(((((*(dp)).state) & ((((64 as i32)) as u32)))) != 0))))) as i32), (((!((!(((((*(dp)).state) & ((((8 as i32)) as u32)))) != 0))))) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_usbpd_attention_cb\0".as_ptr()) as *const u8), (2102 as i32), (8 as i32), (*(dp)).state, (((*((*(dp)).hpd)).hpd_irq) as i32), (((*((*(dp)).hpd)).hpd_high) as i32), (((!((!(((((*(dp)).state) & ((((64 as i32)) as u32)))) != 0))))) as i32), (((!((!(((((*(dp)).state) & ((((8 as i32)) as u32)))) != 0))))) as i32), (3235823343 as u32));
    if (!((*((*(dp)).hpd)).hpd_high)) {
        dp_display_disconnect_sync(dp);
        return (0 as i32);
    }
    if ((((*(dp)).state) & ((((2048 as i32)) as u32)))) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[w][%-4d]TUI is active\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]TUI is active\n\0".as_ptr()) as *const u8), ((b"dp_display_usbpd_attention_cb\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return (0 as i32);
    }
    if ((((((*((*(dp)).hpd)).hpd_irq) as i32)) != 0) && (((((*(dp)).state) & ((((4 as i32)) as u32)))) != 0)) {
        queue_work((*(dp)).wq, (((&raw mut (*(dp)).attention_work)) as *mut work_struct));
        complete_all((((&raw mut (*(dp)).attention_comp)) as *mut completion));
    } else {
        if ((((((*(dp)).process_hpd_connect) as i32)) != 0) || ((!(((((*(dp)).state) & ((((8 as i32)) as u32)))) != 0)))) {
            {
                { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((256 as i32)))) as u32))); *__lp = __nv; __nv };
                {
                    {
                        {
                            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_ABORTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        }
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_ABORTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                            } else {
                                (0 as i32);
                            }
                        }
                    }
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_usbpd_attention_cb\0".as_ptr()) as *const u8), (2128 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
                }
            }
            queue_work((*(dp)).wq, (((&raw mut (*(dp)).connect_work)) as *mut work_struct));
        } else {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]ignored\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]ignored\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2137
unsafe extern "C" fn dp_display_connect_work(mut work: *mut work_struct) {
    let mut rc: i32 = (0 as i32);
    let mut dp: *mut dp_display_private = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1608 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    if ((((*(dp)).state) & ((((2048 as i32)) as u32)))) != 0 {
        {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[TUI is active]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[TUI is active]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    } else {
                        (0 as i32);
                    }
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_connect_work\0".as_ptr()) as *const u8), (2144 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
        }
        return;
    }
    if ((((*(dp)).state) & ((((256 as i32)) as u32)))) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[w][%-4d]HPD off requested\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]HPD off requested\n\0".as_ptr()) as *const u8), ((b"dp_display_connect_work\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if (!((*((*(dp)).hpd)).hpd_high)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[w][%-4d]Sink disconnected\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]Sink disconnected\n\0".as_ptr()) as *const u8), ((b"dp_display_connect_work\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    rc = dp_display_process_hpd_high(dp);
    if (((!((rc) != 0))) && (((((*((*(dp)).panel)).video_test) as i32)) != 0)) {
        (((*((*(dp)).link)).send_test_response).unwrap_unchecked())((*(dp)).link);
    }
}

// source line 2164
unsafe extern "C" fn dp_display_disconnect_work(mut work: *mut work_struct) {
    let mut dp: *mut dp_display_private = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1672 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    if ((((((*((*(dp)).debug)).sim_mode) as i32)) != 0) && (((((*(dp)).state) & ((((256 as i32)) as u32)))) != 0)) {
        (((*((*(dp)).power)).park_clocks).unwrap_unchecked())((*(dp)).power);
    }
    dp_display_handle_disconnect(dp, ((0 as i32)) != 0);
    if ((((((*((*(dp)).debug)).sim_mode) as i32)) != 0) && (((((*(dp)).state) & ((((256 as i32)) as u32)))) != 0)) {
        dp_display_host_deinit(dp);
    }
    (((*((*(dp)).debug)).abort).unwrap_unchecked())((*(dp)).debug);
}

// source line 2188
unsafe extern "C" fn dp_display_usb_notifier(mut nb: *mut notifier_block, mut action: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut dp: *mut dp_display_private = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4136 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_usb_notifier\0".as_ptr()) as *const u8), (2194 as i32), (8 as i32), (*(dp)).state, (((*((*(dp)).debug)).sim_mode) as i32), action, (3235823343 as u32));
    if (((!((action) != 0))) && (((((*((*(dp)).debug)).sim_mode) as i32)) != 0)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[w][%-4d]usb disconnected during simulation\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]usb disconnected during simulation\n\0".as_ptr()) as *const u8), ((b"dp_display_usb_notifier\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        {
            { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u32))); *__lp = __nv; __nv };
            {
                {
                    {
                        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_ABORTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_ABORTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        } else {
                            (0 as i32);
                        }
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_usb_notifier\0".as_ptr()) as *const u8), (2197 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
        }
        (((*((*(dp)).ctrl)).abort).unwrap_unchecked())((*(dp)).ctrl, ((1 as i32)) != 0);
        (((*((*(dp)).aux)).abort).unwrap_unchecked())((*(dp)).aux, ((1 as i32)) != 0);
        queue_work((*(dp)).wq, (((&raw mut (*(dp)).disconnect_work)) as *mut work_struct));
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_usb_notifier\0".as_ptr()) as *const u8), (2204 as i32), (8 as i32), (8738 as i32), (*(dp)).state, (0 as i32), (3235823343 as u32));
    return (0 as i32);
}

// source line 2208
unsafe extern "C" fn dp_display_register_usb_notifier(mut dp: *mut dp_display_private) {
    let mut rc: i32 = (0 as i32);
    let mut phandle: *const u8 = ((b"usb-phy\0".as_ptr()) as *const u8);
    let mut usbphy: *mut usb_phy = devm_usb_get_phy_by_phandle((((&raw mut (*((*(dp)).pdev)).dev)) as *mut device), phandle, (0 as u8));
    if IS_ERR_OR_NULL(((usbphy) as *const core::ffi::c_void)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]unable to get usbphy\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]unable to get usbphy\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        return;
    }
    ((*(dp)).usb_nb).notifier_call = Some(dp_display_usb_notifier);
    ((*(dp)).usb_nb).priority = (2 as i32);
    rc = usb_register_notifier(usbphy, (((&raw mut (*(dp)).usb_nb)) as *mut notifier_block));
    if (rc) != 0 {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]failed to register for usb event: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]failed to register for usb event: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 2227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_display_mmrm_callback(mut notifier_data: *mut mmrm_client_notifier_data) -> i32 {
    let mut mmrm_cb_data: *mut dss_clk_mmrm_cb = (((*(notifier_data)).pvt_data) as *mut dss_clk_mmrm_cb);
    let mut dp_display: *mut dp_display = (((*(mmrm_cb_data)).phandle) as *mut dp_display);
    let mut dp: *mut dp_display_private = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    let mut ret: i32 = (0 as i32);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_mmrm_callback\0".as_ptr()) as *const u8), (2235 as i32), (8 as i32), (4369 as i32), (*(dp)).state, (*(notifier_data)).cb_type, (3235823343 as u32));
    if (((((((*(notifier_data)).cb_type) == ((((1 as i32)) as u32)))) && (((((*(dp)).state) & ((((64 as i32)) as u32)))) != 0))) && ((!(((((*(dp)).state) & ((((256 as i32)) as u32)))) != 0)))) {
        ret = dp_display_handle_disconnect(dp, ((0 as i32)) != 0);
        if (ret) != 0 {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]mmrm callback error reducing clk, ret:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ret);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]mmrm callback error reducing clk, ret:%d\n\0".as_ptr()) as *const u8), ((b"dp_display_mmrm_callback\0".as_ptr()) as *const u8), (*(get_current())).pid, ret) };
        }
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mmrm callback handled, state: 0x%x rc:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp)).state, ret);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mmrm callback handled, state: 0x%x rc:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp)).state, ret);
            } else {
                (0 as i32);
            }
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_mmrm_callback\0".as_ptr()) as *const u8), (2245 as i32), (8 as i32), (8738 as i32), (*(dp)).state, (*(notifier_data)).cb_type, (3235823343 as u32));
    return ret;
}

// source line 2249
unsafe extern "C" fn dp_display_deinit_sub_modules(mut dp: *mut dp_display_private) {
    dp_debug_put((*(dp)).debug);
    dp_hpd_put((*(dp)).hpd);
    if !((*(dp)).panel).is_null() {
        dp_audio_put((*((*(dp)).panel)).audio);
    }
    dp_ctrl_put((*(dp)).ctrl);
    dp_panel_put((*(dp)).panel);
    dp_link_put((*(dp)).link);
    dp_power_put((*(dp)).power);
    dp_pll_put((*(dp)).pll);
    dp_aux_put((*(dp)).aux);
    dp_catalog_put((*(dp)).catalog);
    dp_parser_put((*(dp)).parser);
    mutex_destroy((((&raw mut (*(dp)).session_lock)) as *mut mutex));
}

// source line 2266
unsafe extern "C" fn dp_init_sub_modules(mut dp: *mut dp_display_private) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dp_core_revision: u32 = 0 as u32;
    let mut hdcp_disabled: bool = false;
    let mut phandle: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut cb: *mut dp_hpd_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_hpd_cb);
    let mut ctrl_in: dp_ctrl_in = core::mem::zeroed::<dp_ctrl_in>();
    let mut panel_in: dp_panel_in = core::mem::zeroed::<dp_panel_in>();
    let mut debug_in: dp_debug_in = core::mem::zeroed::<dp_debug_in>();
    let mut pll_in: dp_pll_in = core::mem::zeroed::<dp_pll_in>();
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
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
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_error: {
        '__lbl_error_catalog: {
            '__lbl_error_aux: {
                '__lbl_error_pll: {
                    '__lbl_error_power: {
                        '__lbl_error_link: {
                            '__lbl_error_panel: {
                                '__lbl_error_ctrl: {
                                    '__lbl_error_audio: {
                                        '__lbl_error_hpd: {
                                            '__lbl_error_debug: {
                                                '__lbl_error_hpd_reg: {
                                                rc = (0 as i32);
                                                dp_core_revision = (0 as u32);
                                                phandle = ((b"qcom,dp-aux-switch\0".as_ptr()) as *const u8);
                                                dev = (((&raw mut (*((*(dp)).pdev)).dev)) as *mut device);
                                                cb = (((&raw mut (*(dp)).hpd_cb)) as *mut dp_hpd_cb);
                                                ctrl_in = { let mut __init: dp_ctrl_in = core::mem::zeroed();
__init.dev = dev;
__init };
                                                panel_in = { let mut __init: dp_panel_in = core::mem::zeroed();
__init.dev = dev;
__init };
                                                debug_in = { let mut __init: dp_debug_in = core::mem::zeroed();
__init.dev = dev;
__init };
                                                pll_in = { let mut __init: dp_pll_in = core::mem::zeroed();
__init.pdev = (*(dp)).pdev;
__init };
                                                {
                                                    __mutex_init((((&raw mut (*(dp)).session_lock)) as *mut mutex), ((b"&dp->session_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                                                }
                                                {
                                                    __mutex_init((((&raw mut (*(dp)).accounting_lock)) as *mut mutex), ((b"&dp->accounting_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
                                                }
                                                (*(dp)).parser = dp_parser_get((*(dp)).pdev);
                                                if __kforge_is_err((((*(dp)).parser) as *const core::ffi::c_void)) {
                                                    rc = ((__kforge_ptr_err((((*(dp)).parser) as *const core::ffi::c_void))) as i32);
                                                    {
                                                        {
                                                            ipc_logging_context = get_ipc_log_context();
                                                            ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to initialize parser, rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                                                        }
                                                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to initialize parser, rc = %d\n\0".as_ptr()) as *const u8), ((b"dp_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                                                    }
                                                    (*(dp)).parser = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_parser);
                                                    break '__lbl_error;
                                                }
                                                rc = (((*((*(dp)).parser)).parse).unwrap_unchecked())((*(dp)).parser);
                                                if (rc) != 0 {
                                                    {
                                                        {
                                                            ipc_logging_context__2 = get_ipc_log_context();
                                                            ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]device tree parsing failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                                                        }
                                                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]device tree parsing failed\n\0".as_ptr()) as *const u8), ((b"dp_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                                                    }
                                                    break '__lbl_error_catalog;
                                                }
                                                ((*(dp)).dp_display).is_mst_supported = (*((*(dp)).parser)).has_mst;
                                                ((*(dp)).dp_display).dsc_cont_pps = (*((*(dp)).parser)).dsc_continuous_pps;
                                                (*(dp)).catalog = dp_catalog_get(dev, (*(dp)).parser);
                                                if __kforge_is_err((((*(dp)).catalog) as *const core::ffi::c_void)) {
                                                    rc = ((__kforge_ptr_err((((*(dp)).catalog) as *const core::ffi::c_void))) as i32);
                                                    {
                                                        {
                                                            ipc_logging_context__3 = get_ipc_log_context();
                                                            ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]failed to initialize catalog, rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                                                        }
                                                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to initialize catalog, rc = %d\n\0".as_ptr()) as *const u8), ((b"dp_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                                                    }
                                                    (*(dp)).catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog);
                                                    break '__lbl_error_catalog;
                                                }
                                                ((((*((*(dp)).catalog)).hpd).set_edp_mode).unwrap_unchecked())((((&raw mut (*((*(dp)).catalog)).hpd)) as *mut dp_catalog_hpd), ((*(dp)).dp_display).is_edp);
                                                dp_core_revision = dp_catalog_get_dp_core_version((*(dp)).catalog);
                                                (*(dp)).aux_switch_node = of_parse_phandle(((((*((*(dp)).pdev)).dev).of_node) as *const device_node), phandle, (0 as i32));
                                                if (!(!((*(dp)).aux_switch_node).is_null())) {
                                                    {
                                                        {
                                                            ipc_logging_context__4 = get_ipc_log_context();
                                                            ipc_log_string(ipc_logging_context__4, ((b"[d][%-4d]cannot parse %s handle\n\0".as_ptr()) as *const u8), (*(get_current())).pid, phandle);
                                                        }
                                                        {
                                                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]cannot parse %s handle\n\0".as_ptr()) as *const u8), (*(get_current())).pid, phandle);
                                                            } else {
                                                                (0 as i32);
                                                            }
                                                        }
                                                    }
                                                    (*(dp)).no_aux_switch = ((1 as i32)) != 0;
                                                }
                                                if (!((strcmp((*((*(dp)).aux_switch_node)).name, ((b"fsa4480\0".as_ptr()) as *const u8))) != 0)) {
                                                    (*(dp)).switch_type = (((1 as i32)) as u32);
                                                } else {
                                                    if (!((strcmp((*((*(dp)).aux_switch_node)).name, ((b"wcd939x_i2c\0".as_ptr()) as *const u8))) != 0)) {
                                                        (*(dp)).switch_type = (((2 as i32)) as u32);
                                                    } else {
                                                        (*(dp)).switch_type = (0 as u32);
                                                    }
                                                }
                                                (*(dp)).aux = dp_aux_get(dev, (((&raw mut (*((*(dp)).catalog)).aux)) as *mut dp_catalog_aux), (*(dp)).parser, (*(dp)).aux_switch_node, (*(dp)).aux_bridge, ((*(dp)).dp_display).dp_aux_ipc_log, (*(dp)).switch_type);
                                                if __kforge_is_err((((*(dp)).aux) as *const core::ffi::c_void)) {
                                                    rc = ((__kforge_ptr_err((((*(dp)).aux) as *const core::ffi::c_void))) as i32);
                                                    {
                                                        {
                                                            ipc_logging_context__5 = get_ipc_log_context();
                                                            ipc_log_string(ipc_logging_context__5, ((b"[e][%-4d]failed to initialize aux, rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                                                        }
                                                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to initialize aux, rc = %d\n\0".as_ptr()) as *const u8), ((b"dp_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                                                    }
                                                    (*(dp)).aux = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_aux);
                                                    break '__lbl_error_aux;
                                                }
                                                rc = (((*((*(dp)).aux)).drm_aux_register).unwrap_unchecked())((*(dp)).aux, ((*(dp)).dp_display).drm_dev);
                                                if (rc) != 0 {
                                                    {
                                                        {
                                                            ipc_logging_context__6 = get_ipc_log_context();
                                                            ipc_log_string(ipc_logging_context__6, ((b"[e][%-4d]DRM DP AUX register failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                                                        }
                                                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]DRM DP AUX register failed\n\0".as_ptr()) as *const u8), ((b"dp_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                                                    }
                                                    break '__lbl_error_pll;
                                                }
                                                (pll_in).aux = (*(dp)).aux;
                                                (pll_in).parser = (*(dp)).parser;
                                                (pll_in).dp_core_revision = dp_core_revision;
                                                (*(dp)).pll = dp_pll_get((((&raw mut (pll_in))) as *mut dp_pll_in));
                                                if __kforge_is_err((((*(dp)).pll) as *const core::ffi::c_void)) {
                                                    rc = ((__kforge_ptr_err((((*(dp)).pll) as *const core::ffi::c_void))) as i32);
                                                    {
                                                        {
                                                            ipc_logging_context__7 = get_ipc_log_context();
                                                            ipc_log_string(ipc_logging_context__7, ((b"[e][%-4d]failed to initialize pll, rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                                                        }
                                                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to initialize pll, rc = %d\n\0".as_ptr()) as *const u8), ((b"dp_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                                                    }
                                                    (*(dp)).pll = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pll);
                                                    break '__lbl_error_pll;
                                                }
                                                (*(dp)).power = dp_power_get((*(dp)).parser, (*(dp)).pll);
                                                if __kforge_is_err((((*(dp)).power) as *const core::ffi::c_void)) {
                                                    rc = ((__kforge_ptr_err((((*(dp)).power) as *const core::ffi::c_void))) as i32);
                                                    {
                                                        {
                                                            ipc_logging_context__8 = get_ipc_log_context();
                                                            ipc_log_string(ipc_logging_context__8, ((b"[e][%-4d]failed to initialize power, rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                                                        }
                                                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to initialize power, rc = %d\n\0".as_ptr()) as *const u8), ((b"dp_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                                                    }
                                                    (*(dp)).power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_power);
                                                    break '__lbl_error_power;
                                                }
                                                rc = (((*((*(dp)).power)).power_client_init).unwrap_unchecked())((*(dp)).power, (((&raw mut (*((*(dp)).r#priv)).phandle)) as *mut sde_power_handle), ((*(dp)).dp_display).drm_dev);
                                                if (rc) != 0 {
                                                    {
                                                        {
                                                            ipc_logging_context__9 = get_ipc_log_context();
                                                            ipc_log_string(ipc_logging_context__9, ((b"[e][%-4d]Power client create failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                                                        }
                                                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Power client create failed\n\0".as_ptr()) as *const u8), ((b"dp_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                                                    }
                                                    break '__lbl_error_link;
                                                }
                                                rc = (((*((*(dp)).power)).power_mmrm_init).unwrap_unchecked())((*(dp)).power, (((&raw mut (*((*(dp)).r#priv)).phandle)) as *mut sde_power_handle), (((((&raw mut (*(dp)).dp_display)) as *mut dp_display)) as *mut core::ffi::c_void), Some(dp_display_mmrm_callback));
                                                if (rc) != 0 {
                                                    {
                                                        {
                                                            ipc_logging_context__10 = get_ipc_log_context();
                                                            ipc_log_string(ipc_logging_context__10, ((b"[e][%-4d]failed to initialize mmrm, rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                                                        }
                                                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to initialize mmrm, rc = %d\n\0".as_ptr()) as *const u8), ((b"dp_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                                                    }
                                                    break '__lbl_error_link;
                                                }
                                                (*(dp)).link = dp_link_get(dev, (*(dp)).aux, dp_core_revision);
                                                if __kforge_is_err((((*(dp)).link) as *const core::ffi::c_void)) {
                                                    rc = ((__kforge_ptr_err((((*(dp)).link) as *const core::ffi::c_void))) as i32);
                                                    {
                                                        {
                                                            ipc_logging_context__11 = get_ipc_log_context();
                                                            ipc_log_string(ipc_logging_context__11, ((b"[e][%-4d]failed to initialize link, rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                                                        }
                                                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to initialize link, rc = %d\n\0".as_ptr()) as *const u8), ((b"dp_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                                                    }
                                                    (*(dp)).link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_link);
                                                    break '__lbl_error_link;
                                                }
                                                (panel_in).aux = (*(dp)).aux;
                                                (panel_in).catalog = (((&raw mut (*((*(dp)).catalog)).panel)) as *mut dp_catalog_panel);
                                                (panel_in).link = (*(dp)).link;
                                                (panel_in).connector = ((*(dp)).dp_display).base_connector;
                                                (panel_in).base_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
                                                (panel_in).parser = (*(dp)).parser;
                                                (*(dp)).panel = dp_panel_get((((&raw mut (panel_in))) as *mut dp_panel_in));
                                                if __kforge_is_err((((*(dp)).panel) as *const core::ffi::c_void)) {
                                                    rc = ((__kforge_ptr_err((((*(dp)).panel) as *const core::ffi::c_void))) as i32);
                                                    {
                                                        {
                                                            ipc_logging_context__12 = get_ipc_log_context();
                                                            ipc_log_string(ipc_logging_context__12, ((b"[e][%-4d]failed to initialize panel, rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                                                        }
                                                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to initialize panel, rc = %d\n\0".as_ptr()) as *const u8), ((b"dp_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                                                    }
                                                    (*(dp)).panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
                                                    break '__lbl_error_panel;
                                                }
                                                (ctrl_in).link = (*(dp)).link;
                                                (ctrl_in).panel = (*(dp)).panel;
                                                (ctrl_in).aux = (*(dp)).aux;
                                                (ctrl_in).power = (*(dp)).power;
                                                (ctrl_in).catalog = (((&raw mut (*((*(dp)).catalog)).ctrl)) as *mut dp_catalog_ctrl);
                                                (ctrl_in).parser = (*(dp)).parser;
                                                (ctrl_in).pll = (*(dp)).pll;
                                                (*(dp)).ctrl = dp_ctrl_get((((&raw mut (ctrl_in))) as *mut dp_ctrl_in));
                                                if __kforge_is_err((((*(dp)).ctrl) as *const core::ffi::c_void)) {
                                                    rc = ((__kforge_ptr_err((((*(dp)).ctrl) as *const core::ffi::c_void))) as i32);
                                                    {
                                                        {
                                                            ipc_logging_context__13 = get_ipc_log_context();
                                                            ipc_log_string(ipc_logging_context__13, ((b"[e][%-4d]failed to initialize ctrl, rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                                                        }
                                                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to initialize ctrl, rc = %d\n\0".as_ptr()) as *const u8), ((b"dp_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                                                    }
                                                    (*(dp)).ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_ctrl);
                                                    break '__lbl_error_ctrl;
                                                }
                                                (*((*(dp)).panel)).audio = dp_audio_get((*(dp)).pdev, (*(dp)).panel, (((&raw mut (*((*(dp)).catalog)).audio)) as *mut dp_catalog_audio));
                                                if __kforge_is_err((((*((*(dp)).panel)).audio) as *const core::ffi::c_void)) {
                                                    rc = ((__kforge_ptr_err((((*((*(dp)).panel)).audio) as *const core::ffi::c_void))) as i32);
                                                    {
                                                        {
                                                            ipc_logging_context__14 = get_ipc_log_context();
                                                            ipc_log_string(ipc_logging_context__14, ((b"[e][%-4d]failed to initialize audio, rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                                                        }
                                                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to initialize audio, rc = %d\n\0".as_ptr()) as *const u8), ((b"dp_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                                                    }
                                                    (*((*(dp)).panel)).audio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_audio);
                                                    break '__lbl_error_audio;
                                                }
                                                memset((((((&raw mut (*(dp)).mst)) as *mut dp_mst)) as *mut core::ffi::c_void), (0 as i32), (48u64));
                                                (*(dp)).active_stream_cnt = (0 as u32);
                                                (*(cb)).configure = Some(dp_display_usbpd_configure_cb);
                                                (*(cb)).disconnect = Some(dp_display_usbpd_disconnect_cb);
                                                (*(cb)).attention = Some(dp_display_usbpd_attention_cb);
                                                (*(dp)).hpd = dp_hpd_get(dev, (*(dp)).parser, (((&raw mut (*((*(dp)).catalog)).hpd)) as *mut dp_catalog_hpd), (*(dp)).aux_bridge, cb);
                                                if __kforge_is_err((((*(dp)).hpd) as *const core::ffi::c_void)) {
                                                    rc = ((__kforge_ptr_err((((*(dp)).hpd) as *const core::ffi::c_void))) as i32);
                                                    {
                                                        {
                                                            ipc_logging_context__15 = get_ipc_log_context();
                                                            ipc_log_string(ipc_logging_context__15, ((b"[e][%-4d]failed to initialize hpd, rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                                                        }
                                                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to initialize hpd, rc = %d\n\0".as_ptr()) as *const u8), ((b"dp_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                                                    }
                                                    (*(dp)).hpd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_hpd);
                                                    break '__lbl_error_hpd;
                                                }
                                                hdcp_disabled = (!((!((dp_display_initialize_hdcp(dp)) != 0))));
                                                (debug_in).panel = (*(dp)).panel;
                                                (debug_in).hpd = (*(dp)).hpd;
                                                (debug_in).link = (*(dp)).link;
                                                (debug_in).aux = (*(dp)).aux;
                                                (debug_in).connector = (((&raw mut ((*(dp)).dp_display).base_connector)) as *mut *mut drm_connector);
                                                (debug_in).catalog = (*(dp)).catalog;
                                                (debug_in).parser = (*(dp)).parser;
                                                (debug_in).ctrl = (*(dp)).ctrl;
                                                (debug_in).pll = (*(dp)).pll;
                                                (debug_in).display = (((&raw mut (*(dp)).dp_display)) as *mut dp_display);
                                                (*(dp)).debug = dp_debug_get((((&raw mut (debug_in))) as *mut dp_debug_in));
                                                if __kforge_is_err((((*(dp)).debug) as *const core::ffi::c_void)) {
                                                    rc = ((__kforge_ptr_err((((*(dp)).debug) as *const core::ffi::c_void))) as i32);
                                                    {
                                                        {
                                                            ipc_logging_context__16 = get_ipc_log_context();
                                                            ipc_log_string(ipc_logging_context__16, ((b"[e][%-4d]failed to initialize debug, rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                                                        }
                                                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to initialize debug, rc = %d\n\0".as_ptr()) as *const u8), ((b"dp_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                                                    }
                                                    (*(dp)).debug = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug);
                                                    break '__lbl_error_debug;
                                                }
                                                (*(dp)).tot_dsc_blks_in_use = (0 as u32);
                                                (*(dp)).tot_lm_blks_in_use = (0 as u32);
                                                (*((*(dp)).debug)).hdcp_disabled = hdcp_disabled;
                                                dp_display_update_hdcp_status(dp, ((1 as i32)) != 0);
                                                dp_display_register_usb_notifier(dp);
                                                if ((*((*(dp)).hpd)).register_hpd).is_some() {
                                                    rc = (((*((*(dp)).hpd)).register_hpd).unwrap_unchecked())((*(dp)).hpd);
                                                    if (rc) != 0 {
                                                        {
                                                            {
                                                                ipc_logging_context__17 = get_ipc_log_context();
                                                                ipc_log_string(ipc_logging_context__17, ((b"[e][%-4d]failed register hpd\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                                                            }
                                                            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed register hpd\n\0".as_ptr()) as *const u8), ((b"dp_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                                                        }
                                                        break '__lbl_error_hpd_reg;
                                                    }
                                                }
                                                return rc;
                                                } // label: error_hpd_reg
                                                dp_debug_put((*(dp)).debug);
                                            } // label: error_debug
                                            dp_hpd_put((*(dp)).hpd);
                                        } // label: error_hpd
                                        dp_audio_put((*((*(dp)).panel)).audio);
                                    } // label: error_audio
                                    dp_ctrl_put((*(dp)).ctrl);
                                } // label: error_ctrl
                                dp_panel_put((*(dp)).panel);
                            } // label: error_panel
                            dp_link_put((*(dp)).link);
                        } // label: error_link
                        dp_power_put((*(dp)).power);
                    } // label: error_power
                    dp_pll_put((*(dp)).pll);
                } // label: error_pll
                dp_aux_put((*(dp)).aux);
            } // label: error_aux
            dp_catalog_put((*(dp)).catalog);
        } // label: error_catalog
        dp_parser_put((*(dp)).parser);
    } // label: error
    mutex_destroy((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 2510
unsafe extern "C" fn dp_display_post_init(mut dp_display: *mut dp_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        if (!(!(dp_display).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_post_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
        if IS_ERR_OR_NULL(((dp) as *const core::ffi::c_void)) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid params\n\0".as_ptr()) as *const u8), ((b"dp_display_post_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = dp_init_sub_modules(dp);
        if (rc) != 0 {
            break '__lbl_end;
        }
        (*(dp_display)).post_init = (Option::<unsafe extern "C" fn(*mut dp_display) -> i32>::None);
    } // label: end
    {
        {
            ipc_logging_context__2 = get_ipc_log_context();
            ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (rc) != 0 { ((b"failed\0".as_ptr()) as *mut u8) } else { ((b"success\0".as_ptr()) as *mut u8) }));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (rc) != 0 { ((b"failed\0".as_ptr()) as *mut u8) } else { ((b"success\0".as_ptr()) as *mut u8) }));
            } else {
                (0 as i32);
            }
        }
    }
    return rc;
    0 as i32
}

// source line 2538
unsafe extern "C" fn dp_display_set_mode(mut dp_display: *mut dp_display, mut panel: *mut core::ffi::c_void, mut mode: *mut dp_display_mode) -> i32 {
    let mut num_components: u32 = (((3 as i32)) as u32);
    let mut default_bpp: u32 = (((24 as i32)) as u32);
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut dsc_en: bool = ((if ((((((*(mode)).capabilities) as u64)) & ((1 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    if (((!(!(dp_display).is_null()))) || ((!(!(panel).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_set_mode\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    dp_panel = ((panel) as *mut dp_panel);
    if (!(!((*(dp_panel)).connector).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid connector input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid connector input\n\0".as_ptr()) as *const u8), ((b"dp_display_set_mode\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_set_mode\0".as_ptr()) as *const u8), (2560 as i32), (8 as i32), (4369 as i32), (*(dp)).state, ((*(mode)).timing).h_active, ((*(mode)).timing).v_active, ((*(mode)).timing).refresh_rate, (3235823343 as u32));
    mutex_lock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    ((*(mode)).timing).bpp = ((((*((*(dp_panel)).connector)).display_info).bpc).wrapping_mul(num_components));
    if (!((((*(mode)).timing).bpp) != 0)) {
        ((*(mode)).timing).bpp = default_bpp;
    }
    ((*(mode)).timing).bpp = (((*((*(dp)).panel)).get_mode_bpp).unwrap_unchecked())((*(dp)).panel, ((*(mode)).timing).bpp, ((*(mode)).timing).pixel_clk_khz, dsc_en);
    if ((*(dp)).mst).mst_active {
        (((((*(dp)).mst).cbs).set_mst_mode_params).unwrap_unchecked())((((((&raw mut (*(dp)).dp_display)) as *mut dp_display)) as *mut core::ffi::c_void), mode);
    }
    (*(dp_panel)).pinfo = (*(mode)).timing;
    mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_set_mode\0".as_ptr()) as *const u8), (2576 as i32), (8 as i32), (8738 as i32), (*(dp)).state, (3235823343 as u32));
    return (0 as i32);
}

// source line 2581
unsafe extern "C" fn dp_display_prepare(mut dp_display: *mut dp_display, mut panel: *mut core::ffi::c_void) -> i32 {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut rc: i32 = 0 as i32;
    let mut shallow_mode: bool = false;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__6: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        shallow_mode = ((1 as i32)) != 0;
        if (((!(!(dp_display).is_null()))) || ((!(!(panel).is_null())))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_prepare\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        dp_panel = ((panel) as *mut dp_panel);
        if (!(!((*(dp_panel)).connector).is_null())) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]invalid connector input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid connector input\n\0".as_ptr()) as *const u8), ((b"dp_display_prepare\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_prepare\0".as_ptr()) as *const u8), (2601 as i32), (8 as i32), (4369 as i32), (*(dp)).state, (3235823343 as u32));
        mutex_lock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
        if ((((((*(dp)).state) & ((((1024 as i32)) as u32)))) != 0) && (((((*(dp)).state) & ((((1 as i32)) as u32)))) != 0)) {
            rc = dp_display_host_init(dp);
            if (rc) != 0 {
                {
                    {
                        ipc_logging_context__2 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]Host init failed.\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Host init failed.\n\0".as_ptr()) as *const u8), ((b"dp_display_prepare\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                break '__lbl_end;
            }
            {
                { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1024 as i32)))) as u32))); *__lp = __nv; __nv };
                {
                    {
                        {
                            ipc_logging_context__3 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__3, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_SRC_PWRDN\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        }
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_SRC_PWRDN\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                            } else {
                                (0 as i32);
                            }
                        }
                    }
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_prepare\0".as_ptr()) as *const u8), (2631 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
                }
            }
        }
        if ((((*(dp)).state) & ((((256 as i32)) as u32)))) != 0 {
            {
                {
                    {
                        ipc_logging_context__4 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__4, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[aborted]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[aborted]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        } else {
                            (0 as i32);
                        }
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_prepare\0".as_ptr()) as *const u8), (2640 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
            break '__lbl_end;
        }
        if ((((*(dp)).state) & ((((64 as i32)) as u32)))) != 0 {
            {
                {
                    {
                        ipc_logging_context__5 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__5, ((b"[w][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[already enabled]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"dp_display_prepare\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[already enabled]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state)) };
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_prepare\0".as_ptr()) as *const u8), (2649 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
            break '__lbl_end;
        }
        if (!(dp_display_is_ready(dp))) {
            {
                {
                    {
                        ipc_logging_context__6 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__6, ((b"[e][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not ready]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"dp_display_prepare\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not ready]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state)) };
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_prepare\0".as_ptr()) as *const u8), (2654 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
            break '__lbl_end;
        }
        rc = dp_display_host_ready(dp);
        if (rc) != 0 {
            {
                {
                    {
                        ipc_logging_context__7 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__7, ((b"[e][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[ready failed]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"dp_display_prepare\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[ready failed]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state)) };
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_prepare\0".as_ptr()) as *const u8), (2661 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
            break '__lbl_end;
        }
        if (*((*(dp)).debug)).psm_enabled {
            (((*((*(dp)).link)).psm_config).unwrap_unchecked())((*(dp)).link, (((&raw mut (*((*(dp)).panel)).link_info)) as *mut drm_dp_link), ((0 as i32)) != 0);
            (*((*(dp)).debug)).psm_enabled = ((0 as i32)) != 0;
        }
        if (*(dp_display)).is_edp {
            shallow_mode = ((0 as i32)) != 0;
        }
        rc = (((*((*(dp)).ctrl)).on).unwrap_unchecked())((*(dp)).ctrl, ((*(dp)).mst).mst_active, (*(dp_panel)).fec_en, (*(dp_panel)).dsc_en, shallow_mode);
        if (rc) != 0 {
            break '__lbl_end;
        }
    } // label: end
    mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_prepare\0".as_ptr()) as *const u8), (2694 as i32), (8 as i32), (8738 as i32), (*(dp)).state, rc, (3235823343 as u32));
    return rc;
    0 as i32
}

// source line 2698
unsafe extern "C" fn dp_display_set_stream_info(mut dp_display: *mut dp_display, mut panel: *mut core::ffi::c_void, mut strm_id: u32, mut start_slot: u32, mut num_slots: u32, mut pbn: u32, mut vcpi: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut max_slots: i32 = (64 as i32);
    if (!(!(dp_display).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_set_stream_info\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((strm_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, strm_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream id:%d\n\0".as_ptr()) as *const u8), ((b"dp_display_set_stream_info\0".as_ptr()) as *const u8), (*(get_current())).pid, strm_id) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((start_slot).wrapping_add(num_slots))) > (((max_slots) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid channel info received. start:%d, slots:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, start_slot, num_slots);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid channel info received. start:%d, slots:%d\n\0".as_ptr()) as *const u8), ((b"dp_display_set_stream_info\0".as_ptr()) as *const u8), (*(get_current())).pid, start_slot, num_slots) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_set_stream_info\0".as_ptr()) as *const u8), (2725 as i32), (8 as i32), (4369 as i32), (*(dp)).state, strm_id, start_slot, num_slots, (3235823343 as u32));
    mutex_lock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    (((*((*(dp)).ctrl)).set_mst_channel_info).unwrap_unchecked())((*(dp)).ctrl, strm_id, start_slot, num_slots);
    if !(panel).is_null() {
        dp_panel = ((panel) as *mut dp_panel);
        (((*(dp_panel)).set_stream_info).unwrap_unchecked())(dp_panel, strm_id, start_slot, num_slots, pbn, vcpi);
    }
    mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_set_stream_info\0".as_ptr()) as *const u8), (2739 as i32), (8 as i32), (8738 as i32), (*(dp)).state, rc, (3235823343 as u32));
    return rc;
}

// source line 2744
unsafe extern "C" fn dp_display_enable(mut dp_display: *mut dp_display, mut panel: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        if (((!(!(dp_display).is_null()))) || ((!(!(panel).is_null())))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_enable\0".as_ptr()) as *const u8), (2756 as i32), (8 as i32), (4369 as i32), (*(dp)).state, (3235823343 as u32));
        mutex_lock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
        if (!(((((*(dp)).state) & ((((4 as i32)) as u32)))) != 0)) {
            {
                {
                    {
                        ipc_logging_context__1 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[host not ready]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"dp_display_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[host not ready]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state)) };
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_enable\0".as_ptr()) as *const u8), (2764 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
            break '__lbl_end;
        }
        if ((((*(dp)).state) & ((((256 as i32)) as u32)))) != 0 {
            {
                {
                    ipc_logging_context__2 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[aborted, but continue on]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[aborted, but continue on]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    } else {
                        (0 as i32);
                    }
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_enable\0".as_ptr()) as *const u8), (2777 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
        }
        rc = dp_display_stream_enable(dp, ((panel) as *mut dp_panel));
        if (rc) != 0 {
            break '__lbl_end;
        }
        if (*(dp_display)).is_edp {
            rc = (((*((*(dp)).power)).edp_panel_set_gpio).unwrap_unchecked())((*(dp)).power, (((4 as i32)) as u32), ((1 as i32)) != 0);
            if (rc) != 0 {
                {
                    {
                        ipc_logging_context__3 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]Cannot turn edp backlight power on\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Cannot turn edp backlight power on\0".as_ptr()) as *const u8), ((b"dp_display_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                break '__lbl_end;
            }
            usleep_range((((99000 as i32)) as u64), (((100000 as i32)) as u64));
            rc = (((*((*(dp)).power)).edp_panel_set_gpio).unwrap_unchecked())((*(dp)).power, (((5 as i32)) as u32), ((1 as i32)) != 0);
            if (rc) != 0 {
                {
                    {
                        ipc_logging_context__4 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__4, ((b"[e][%-4d]Cannot turn edp PWM on \0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Cannot turn edp PWM on \0".as_ptr()) as *const u8), ((b"dp_display_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                break '__lbl_end;
            }
        }
        {
            { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u32))); *__lp = __nv; __nv };
            {
                {
                    {
                        ipc_logging_context__5 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__5, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_ENABLED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_ENABLED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        } else {
                            (0 as i32);
                        }
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_enable\0".as_ptr()) as *const u8), (2800 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
        }
    } // label: end
    mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_enable\0".as_ptr()) as *const u8), (2803 as i32), (8 as i32), (8738 as i32), (*(dp)).state, rc, (3235823343 as u32));
    return rc;
    0 as i32
}

// source line 2807
unsafe extern "C" fn dp_display_stream_post_enable(mut dp: *mut dp_display_private, mut dp_panel: *mut dp_panel) {
    (((*(dp_panel)).spd_config).unwrap_unchecked())(dp_panel);
    (((*(dp_panel)).setup_hdr).unwrap_unchecked())(dp_panel, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ext_hdr_metadata), ((0 as i32)) != 0, (0 as u64), ((1 as i32)) != 0);
}

// source line 2814
unsafe extern "C" fn dp_display_post_enable(mut dp_display: *mut dp_display, mut panel: *mut core::ffi::c_void) -> i32 {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut rc: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        if (((!(!(dp_display).is_null()))) || ((!(!(panel).is_null())))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_post_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
        dp_panel = ((panel) as *mut dp_panel);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_post_enable\0".as_ptr()) as *const u8), (2828 as i32), (8 as i32), (4369 as i32), (*(dp)).state, (3235823343 as u32));
        mutex_lock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
        if (!(((((*(dp)).state) & ((((64 as i32)) as u32)))) != 0)) {
            {
                {
                    {
                        ipc_logging_context__1 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not enabled]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"dp_display_post_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not enabled]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state)) };
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_post_enable\0".as_ptr()) as *const u8), (2836 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
            break '__lbl_end;
        }
        if ((((*(dp)).state) & ((((256 as i32)) as u32)))) != 0 {
            {
                {
                    {
                        ipc_logging_context__2 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[aborted]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[aborted]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        } else {
                            (0 as i32);
                        }
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_post_enable\0".as_ptr()) as *const u8), (2846 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
            break '__lbl_end;
        }
        if (((!(dp_display_is_ready(dp)))) || ((!(((((*(dp)).state) & ((((4 as i32)) as u32)))) != 0)))) {
            {
                {
                    {
                        ipc_logging_context__3 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not ready]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"dp_display_post_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not ready]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state)) };
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_post_enable\0".as_ptr()) as *const u8), (2851 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
            break '__lbl_end;
        }
        dp_display_stream_post_enable(dp, dp_panel);
        if (*(dp_display)).is_edp {
            rc = (((*((*(dp)).power)).edp_panel_set_gpio).unwrap_unchecked())((*(dp)).power, (((6 as i32)) as u32), ((1 as i32)) != 0);
            if (rc) != 0 {
                {
                    ipc_logging_context__4 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__4, ((b"[e][%-4d]Cannot turn edp backlight power on\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Cannot turn edp backlight power on\0".as_ptr()) as *const u8), ((b"dp_display_post_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
        }
        cancel_delayed_work_sync((((&raw mut (*(dp)).hdcp_cb_work)) as *mut delayed_work));
        queue_delayed_work((*(dp)).wq, (((&raw mut (*(dp)).hdcp_cb_work)) as *mut delayed_work), (((300 as i32)) as u64));
        if (*(dp_panel)).audio_supported {
            (*((*(dp_panel)).audio)).bw_code = ((*((*(dp)).link)).link_params).bw_code;
            (*((*(dp_panel)).audio)).lane_count = ((*((*(dp)).link)).link_params).lane_count;
            (((*((*(dp_panel)).audio)).on).unwrap_unchecked())((*(dp_panel)).audio);
        }
        { let __lp = ((&raw mut (*((*(dp)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((256 as u64)))) as u32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*((*(dp)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((128 as u64)) as u32))); *__lp = __nv; __nv };
        complete_all((((&raw mut (*(dp)).notification_comp)) as *mut completion));
        {
            {
                ipc_logging_context__5 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__5, ((b"[d][%-4d]display post enable complete. state: 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp)).state);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]display post enable complete. state: 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp)).state);
                } else {
                    (0 as i32);
                }
            }
        }
    } // label: end
    mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_post_enable\0".as_ptr()) as *const u8), (2878 as i32), (8 as i32), (8738 as i32), (*(dp)).state, (3235823343 as u32));
    return (0 as i32);
    0 as i32
}

// source line 2882
unsafe extern "C" fn dp_display_clear_colorspaces(mut dp_display: *mut dp_display) {
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    connector = (*(dp_display)).base_connector;
    sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    (*(sde_conn)).color_enc_fmt = (0 as u32);
}

// source line 2892
unsafe extern "C" fn dp_display_pre_disable(mut dp_display: *mut dp_display, mut panel: *mut core::ffi::c_void) -> i32 {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut status: *mut dp_link_hdcp_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_link_hdcp_status);
    let mut rc: i32 = 0 as i32;
    let mut i: u64 = 0 as u64;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut off: bool = false;
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        '__lbl_clean: {
            dp_panel = ((panel) as *mut dp_panel);
            rc = (0 as i32);
            if (((!(!(dp_display).is_null()))) || ((!(!(panel).is_null())))) {
                {
                    {
                        ipc_logging_context = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_pre_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                return ((22 as i32)).wrapping_neg();
            }
            dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_pre_disable\0".as_ptr()) as *const u8), (2907 as i32), (8 as i32), (4369 as i32), (*(dp)).state, (3235823343 as u32));
            mutex_lock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
            status = (((&raw mut (*((*(dp)).link)).hdcp_status)) as *mut dp_link_hdcp_status);
            if (!(((((*(dp)).state) & ((((64 as i32)) as u32)))) != 0)) {
                {
                    {
                        {
                            ipc_logging_context__1 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not enabled]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        }
                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"dp_display_pre_disable\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not enabled]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state)) };
                    }
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_pre_disable\0".as_ptr()) as *const u8), (2913 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
                }
                break '__lbl_end;
            }
            if (*(dp_display)).is_edp {
                rc = (((*((*(dp)).power)).edp_panel_set_gpio).unwrap_unchecked())((*(dp)).power, (((6 as i32)) as u32), ((0 as i32)) != 0);
                if (rc) != 0 {
                    {
                        {
                            ipc_logging_context__2 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]Cannot turn edp backlight power off\0".as_ptr()) as *const u8), (*(get_current())).pid);
                        }
                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Cannot turn edp backlight power off\0".as_ptr()) as *const u8), ((b"dp_display_pre_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                    }
                    break '__lbl_end;
                }
            }
            {
                { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((512 as i32)) as u32))); *__lp = __nv; __nv };
                {
                    {
                        {
                            ipc_logging_context__3 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__3, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_HDCP_ABORTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        }
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_HDCP_ABORTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                            } else {
                                (0 as i32);
                            }
                        }
                    }
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_pre_disable\0".as_ptr()) as *const u8), (2925 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
                }
            }
            cancel_delayed_work_sync((((&raw mut (*(dp)).hdcp_cb_work)) as *mut delayed_work));
            if (((((dp_display_is_hdcp_enabled(dp)) as i32)) != 0) && ((((*(status)).hdcp_state) != ((0 as i32))))) {
                off = ((1 as i32)) != 0;
                if ((((*(dp)).state) & ((((128 as i32)) as u32)))) != 0 {
                    {
                        {
                            ipc_logging_context__4 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__4, ((b"[d][%-4d]Can't perform HDCP cleanup while suspended. Defer\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                        }
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Can't perform HDCP cleanup while suspended. Defer\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                            } else {
                                (0 as i32);
                            }
                        }
                    }
                    (*(dp)).hdcp_delayed_off = ((1 as i32)) != 0;
                    break '__lbl_clean;
                }
                flush_delayed_work((((&raw mut (*(dp)).hdcp_cb_work)) as *mut delayed_work));
                if ((*(dp)).mst).mst_active {
                    dp_display_hdcp_deregister_stream(dp, (*(dp_panel)).stream_id);
                    {
                        i = (0 as u64);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((((2 as i32)) as u64)))) { break '__kf_loop_1; }
                            if ((((i) != ((((*(dp_panel)).stream_id) as u64)))) && (!((*((((&raw mut (*(dp)).active_panels)) as *mut *mut dp_panel)).wrapping_offset((i) as isize))).is_null())) {
                                {
                                    {
                                        ipc_logging_context__5 = get_ipc_log_context();
                                        ipc_log_string(ipc_logging_context__5, ((b"[d][%-4d]Streams are still active. Skip disabling HDCP\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                                    }
                                    {
                                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Streams are still active. Skip disabling HDCP\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                                        } else {
                                            (0 as i32);
                                        }
                                    }
                                }
                                off = ((0 as i32)) != 0;
                            }
                        }
                    }
                }
                if off {
                    if ((*(((*(dp)).hdcp).ops)).off).is_some() {
                        (((*(((*(dp)).hdcp).ops)).off).unwrap_unchecked())(((*(dp)).hdcp).data);
                    }
                    dp_display_update_hdcp_status(dp, ((1 as i32)) != 0);
                }
            }
            dp_display_clear_colorspaces(dp_display);
        } // label: clean
        if (*(dp_panel)).audio_supported {
            (((*((*(dp_panel)).audio)).off).unwrap_unchecked())((*(dp_panel)).audio, ((0 as i32)) != 0);
        }
        rc = dp_display_stream_pre_disable(dp, dp_panel);
    } // label: end
    mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_pre_disable\0".as_ptr()) as *const u8), (2967 as i32), (8 as i32), (8738 as i32), (*(dp)).state, (3235823343 as u32));
    return (0 as i32);
    0 as i32
}

// source line 2971
unsafe extern "C" fn dp_display_disable(mut dp_display: *mut dp_display, mut panel: *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut status: *mut dp_link_hdcp_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_link_hdcp_status);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        dp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
        dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
        if (((!(!(dp_display).is_null()))) || ((!(!(panel).is_null())))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
        dp_panel = ((panel) as *mut dp_panel);
        status = (((&raw mut (*((*(dp)).link)).hdcp_status)) as *mut dp_link_hdcp_status);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_disable\0".as_ptr()) as *const u8), (2987 as i32), (8 as i32), (4369 as i32), (*(dp)).state, (3235823343 as u32));
        mutex_lock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
        if (!(((((*(dp)).state) & ((((64 as i32)) as u32)))) != 0)) {
            {
                {
                    {
                        ipc_logging_context__1 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not enabled]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"dp_display_disable\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not enabled]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state)) };
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_disable\0".as_ptr()) as *const u8), (2991 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
            break '__lbl_end;
        }
        if (!(((((*(dp)).state) & ((((4 as i32)) as u32)))) != 0)) {
            {
                {
                    {
                        ipc_logging_context__2 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not ready]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"dp_display_disable\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not ready]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state)) };
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_disable\0".as_ptr()) as *const u8), (2996 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
            break '__lbl_end;
        }
        if (*(dp_display)).is_edp {
            rc = (((*((*(dp)).power)).edp_panel_set_gpio).unwrap_unchecked())((*(dp)).power, (((4 as i32)) as u32), ((0 as i32)) != 0);
            if (rc) != 0 {
                {
                    ipc_logging_context__3 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]Cannot turn edp backlight power off\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Cannot turn edp backlight power off\n\0".as_ptr()) as *const u8), ((b"dp_display_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = (((*((*(dp)).power)).edp_panel_set_gpio).unwrap_unchecked())((*(dp)).power, (((5 as i32)) as u32), ((0 as i32)) != 0);
            if (rc) != 0 {
                {
                    ipc_logging_context__4 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__4, ((b"[e][%-4d]Cannot turn edp PWM off\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Cannot turn edp PWM off\n\0".as_ptr()) as *const u8), ((b"dp_display_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
        }
        dp_display_stream_disable(dp, dp_panel);
        {
            { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((512 as i32)))) as u32))); *__lp = __nv; __nv };
            {
                {
                    {
                        ipc_logging_context__5 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__5, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_HDCP_ABORTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_HDCP_ABORTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        } else {
                            (0 as i32);
                        }
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_disable\0".as_ptr()) as *const u8), (3012 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
                if !((*((((&raw mut (*(dp)).active_panels)) as *mut *mut dp_panel)).wrapping_offset((i) as isize))).is_null() {
                    if (((*(status)).hdcp_state) != ((2 as i32))) {
                        queue_delayed_work((*(dp)).wq, (((&raw mut (*(dp)).hdcp_cb_work)) as *mut delayed_work), (((75 as i32)) as u64));
                    }
                    break '__kf_loop_1;
                }
            }
        }
    } // label: end
    mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_disable\0".as_ptr()) as *const u8), (3023 as i32), (8 as i32), (8738 as i32), (*(dp)).state, (3235823343 as u32));
    return (0 as i32);
    0 as i32
}

// source line 3027
unsafe extern "C" fn dp_request_irq(mut dp_display: *mut dp_display) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    if (!(!(dp_display).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_request_irq\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    (*(dp)).irq = ((irq_of_parse_and_map(((*((*(dp)).pdev)).dev).of_node, (0 as i32))) as i32);
    if (((*(dp)).irq) < ((0 as i32))) {
        rc = (*(dp)).irq;
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to get irq: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to get irq: %d\n\0".as_ptr()) as *const u8), ((b"dp_request_irq\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
        }
        return rc;
    }
    rc = devm_request_irq((((&raw mut (*((*(dp)).pdev)).dev)) as *mut device), (((*(dp)).irq) as u32), Some(dp_display_irq), (((4 as i32)) as u64), ((b"dp_display_isr\0".as_ptr()) as *const u8), ((dp) as *mut core::ffi::c_void));
    if ((rc) < ((0 as i32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to request IRQ%u: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp)).irq, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to request IRQ%u: %d\n\0".as_ptr()) as *const u8), ((b"dp_request_irq\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp)).irq, rc) };
        }
        return rc;
    }
    disable_irq((((*(dp)).irq) as u32));
    return (0 as i32);
}

// source line 3058
unsafe extern "C" fn dp_get_debug(mut dp_display: *mut dp_display) -> *mut dp_debug {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    if (!(!(dp_display).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_get_debug\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dp_debug);
    }
    dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    return (*(dp)).debug;
}

// source line 3072
unsafe extern "C" fn dp_display_unprepare(mut dp_display: *mut dp_display, mut panel: *mut core::ffi::c_void) -> i32 {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut flags: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        dp_panel = ((panel) as *mut dp_panel);
        flags = (0 as u32);
        rc = (0 as i32);
        if (((!(!(dp_display).is_null()))) || ((!(!(panel).is_null())))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_unprepare\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_unprepare\0".as_ptr()) as *const u8), (3086 as i32), (8 as i32), (4369 as i32), (*(dp)).state, (3235823343 as u32));
        mutex_lock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
        if (((((dp_display_is_ready(dp)) as i32)) != 0) && (((((((*(dp)).state) & ((((128 as i32)) as u32)))) != 0) || ((!(((*(dp)).mst).mst_active)))))) {
            { let __old = flags; let __nv = (__old | ((((1 as u64)) as u32))); flags = __nv; __nv };
        }
        if ((*(dp)).active_stream_cnt) != 0 {
            break '__lbl_end;
        }
        if (((((flags) as u64)) & ((1 as u64)))) != 0 {
            (((*((*(dp)).link)).psm_config).unwrap_unchecked())((*(dp)).link, (((&raw mut (*((*(dp)).panel)).link_info)) as *mut drm_dp_link), ((1 as i32)) != 0);
            (*((*(dp)).debug)).psm_enabled = ((1 as i32)) != 0;
            (((*((*(dp)).ctrl)).off).unwrap_unchecked())((*(dp)).ctrl);
            dp_display_host_unready(dp);
            dp_display_host_deinit(dp);
            {
                { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1024 as i32)) as u32))); *__lp = __nv; __nv };
                {
                    {
                        {
                            ipc_logging_context__1 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_SRC_PWRDN\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        }
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_SRC_PWRDN\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                            } else {
                                (0 as i32);
                            }
                        }
                    }
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_unprepare\0".as_ptr()) as *const u8), (3112 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
                }
            }
        }
        if (*(dp_display)).is_edp {
            rc = (((*((*(dp)).power)).edp_panel_set_gpio).unwrap_unchecked())((*(dp)).power, (((3 as i32)) as u32), ((0 as i32)) != 0);
            if (rc) != 0 {
                {
                    ipc_logging_context__2 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]Cannot turn edp panel power off\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Cannot turn edp panel power off\n\0".as_ptr()) as *const u8), ((b"dp_display_unprepare\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
        }
        {
            { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((64 as i32)))) as u32))); *__lp = __nv; __nv };
            {
                {
                    {
                        ipc_logging_context__3 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__3, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_ENABLED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_ENABLED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        } else {
                            (0 as i32);
                        }
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_unprepare\0".as_ptr()) as *const u8), (3120 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
        }
        { let __lp = ((&raw mut (*((*(dp)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((128 as u64)))) as u32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*((*(dp)).aux)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((256 as u64)) as u32))); *__lp = __nv; __nv };
        complete_all((((&raw mut (*(dp)).notification_comp)) as *mut completion));
        {
            {
                ipc_logging_context__4 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__4, ((b"[i][%-4d][OK]\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d][OK]\n\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                } else {
                    { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d][OK]\n\0".as_ptr()) as *const u8), ((b"dp_display_unprepare\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
            }
        }
    } // label: end
    mutex_lock((((&raw mut (*(dp)).accounting_lock)) as *mut mutex));
    { let __lp = ((&raw mut (*(dp)).tot_lm_blks_in_use)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((*(dp_panel)).max_lm); *__lp = __nv; __nv };
    (*(dp_panel)).max_lm = (0 as u32);
    mutex_unlock((((&raw mut (*(dp)).accounting_lock)) as *mut mutex));
    (((*(dp_panel)).deinit).unwrap_unchecked())(dp_panel, flags);
    mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_unprepare\0".as_ptr()) as *const u8), (3136 as i32), (8 as i32), (8738 as i32), (*(dp)).state, (3235823343 as u32));
    return (0 as i32);
    0 as i32
}

// source line 3141
unsafe extern "C" fn dp_display_validate_link_clock(mut dp: *mut dp_display_private, mut mode: *mut drm_display_mode, mut dp_mode: dp_display_mode) -> i32 {
    let mut mode_rate_khz: u32 = (0 as u32);
    let mut supported_rate_khz: u32 = (0 as u32);
    let mut mode_bpp: u32 = (0 as u32);
    let mut lane_count: u32 = (0 as u32);
    let mut mode_bpc: u32 = (0 as u32);
    let mut tmds_clock: u32 = (0 as u32);
    let mut dsc_en: bool = false;
    let mut rate: i32 = (0 as i32);
    let mut c_info: *mut msm_compression_info = (((&raw mut ((dp_mode).timing).comp_info)) as *mut msm_compression_info);
    dsc_en = (*(c_info)).enabled;
    if dsc_en {
        mode_bpp = (((((((((*(c_info)).dsc_info).config).bits_per_pixel) as i32)) >> (((4 as i32)) as u32))) as u32);
        mode_bpc = (((((*(c_info)).dsc_info).config).bits_per_component) as u32);
    } else {
        mode_bpp = ((dp_mode).timing).bpp;
        mode_bpc = { let __a: u32 = mode_bpp; let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    }
    if ((*(dp)).dp_display).is_edp {
        rate = ((((*((*(dp)).panel)).link_info).rate) as i32);
        lane_count = ((*((*(dp)).panel)).link_info).num_lanes;
    } else {
        rate = drm_dp_bw_code_to_link_rate(((((*((*(dp)).link)).link_params).bw_code) as u8));
        lane_count = ((*((*(dp)).link)).link_params).lane_count;
    }
    mode_rate_khz = (((((*(mode)).clock) as u32)).wrapping_mul(mode_bpp));
    tmds_clock = { let __a: u32 = (((((*(mode)).clock) as u32)).wrapping_mul(mode_bpc)); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if (((((((((*(dp)).mst).mst_active) as i32)) != 0) && (((rate) <= ((540000 as i32)))))) && (((tmds_clock) > ((((340000 as i32)) as u32))))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Limit mode clock: %d kHz\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(mode)).clock);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Limit mode clock: %d kHz\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(mode)).clock);
                } else {
                    (0 as i32);
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    supported_rate_khz = ((((lane_count).wrapping_mul(((rate) as u32)))).wrapping_mul((((8 as i32)) as u32)));
    if ((mode_rate_khz) > (supported_rate_khz)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mode_rate: %d kHz, supported_rate: %d kHz\n\0".as_ptr()) as *const u8), (*(get_current())).pid, mode_rate_khz, supported_rate_khz);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mode_rate: %d kHz, supported_rate: %d kHz\n\0".as_ptr()) as *const u8), (*(get_current())).pid, mode_rate_khz, supported_rate_khz);
                } else {
                    (0 as i32);
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 3191
unsafe extern "C" fn dp_display_validate_pixel_clock(mut dp_mode: dp_display_mode, mut max_pclk_khz: u32, mut pclk_factor: u32) -> i32 {
    let mut pclk_khz: u32 = ((dp_mode).timing).pixel_clk_khz;
    pclk_khz = { let __a: u32 = pclk_khz; let __b: u32 = pclk_factor; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if ((pclk_khz) > (max_pclk_khz)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]clk: %d kHz, max: %d kHz\n\0".as_ptr()) as *const u8), (*(get_current())).pid, pclk_khz, max_pclk_khz);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]clk: %d kHz, max: %d kHz\n\0".as_ptr()) as *const u8), (*(get_current())).pid, pclk_khz, max_pclk_khz);
                } else {
                    (0 as i32);
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 3205
unsafe extern "C" fn dp_display_validate_topology(mut dp: *mut dp_display_private, mut dp_panel: *mut dp_panel, mut mode: *mut drm_display_mode, mut dp_mode: *mut dp_display_mode, mut avail_res: *const msm_resource_caps_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut dual: u32 = 0 as u32;
    let mut quad: u32 = 0 as u32;
    let mut num_lm: u32 = 0 as u32;
    let mut num_dsc: u32 = 0 as u32;
    let mut num_3dmux: u32 = 0 as u32;
    let mut dsc_capable: bool = false;
    let mut fps: u32 = 0 as u32;
    let mut avail_lm: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut __UNIQUE_ID_x__731: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__732: u32 = 0 as u32;
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        r#priv = (*(dp)).r#priv;
        dual = (((2 as i32)) as u32);
        quad = (((4 as i32)) as u32);
        num_lm = (0 as u32);
        num_dsc = (0 as u32);
        num_3dmux = (0 as u32);
        dsc_capable = ((((((*(dp_mode)).capabilities) as u64)) & ((1 as u64)))) != 0;
        fps = ((*(dp_mode)).timing).refresh_rate;
        avail_lm = (0 as i32);
        mutex_lock((((&raw mut (*(dp)).accounting_lock)) as *mut mutex));
        rc = msm_get_mixer_count(r#priv, ((mode) as *const drm_display_mode), avail_res, (((&raw mut (num_lm))) as *mut u32));
        if (rc) != 0 {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]error getting mixer count. rc:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]error getting mixer count. rc:%d\n\0".as_ptr()) as *const u8), ((b"dp_display_validate_topology\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            break '__lbl_end;
        }
        if ((((((*(dp_panel)).dsc_en) as i32)) != 0) && ((((dsc_capable) as i32)) != 0)) {
            rc = msm_get_dsc_count(r#priv, (((*(mode)).hdisplay) as u32), (((&raw mut (num_dsc))) as *mut u32));
            if (rc) != 0 {
                {
                    {
                        ipc_logging_context__1 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]error getting dsc count. rc:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]error getting dsc count. rc:%d\n\0".as_ptr()) as *const u8), ((b"dp_display_validate_topology\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                }
                break '__lbl_end;
            }
            num_dsc = { let mut __UNIQUE_ID_x__731: u32 = num_lm;
let mut __UNIQUE_ID_y__732: u32 = num_dsc;
{
    {
    }
}
(if ((__UNIQUE_ID_x__731) > (__UNIQUE_ID_y__732)) { __UNIQUE_ID_x__731 } else { __UNIQUE_ID_y__732 }) };
            if ((((num_dsc) > ((*(avail_res)).num_lm))) || (((num_dsc) > ((*(avail_res)).num_dsc)))) {
                {
                    {
                        ipc_logging_context__2 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]mode %sx%d: not enough resources for dsc %d dsc_a:%d lm_a:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (*(mode)).name)) as *mut u8), fps, num_dsc, (*(avail_res)).num_dsc, (*(avail_res)).num_lm);
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mode %sx%d: not enough resources for dsc %d dsc_a:%d lm_a:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (*(mode)).name)) as *mut u8), fps, num_dsc, (*(avail_res)).num_dsc, (*(avail_res)).num_lm);
                        } else {
                            (0 as i32);
                        }
                    }
                }
                { let __lp = ((&raw mut (*(dp_mode)).capabilities)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as u64)))) as u32))); *__lp = __nv; __nv };
                rc = ((11 as i32)).wrapping_neg();
                break '__lbl_end;
            } else {
                num_lm = num_dsc;
            }
        }
        if (((((!((num_dsc) != 0))) && (((num_lm) == ((((2 as i32)) as u32)))))) && (((*(avail_res)).num_3dmux) != 0)) {
            num_3dmux = (((1 as i32)) as u32);
        }
        avail_lm = (((((((((*(avail_res)).num_lm).wrapping_add((*(avail_res)).num_lm_in_use))).wrapping_sub((*(dp)).tot_lm_blks_in_use))).wrapping_add((*(dp_panel)).max_lm))) as i32);
        if ((num_lm) > (((avail_lm) as u32))) {
            {
                {
                    ipc_logging_context__3 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__3, ((b"[d][%-4d]mode %sx%d is invalid, not enough lm req:%d avail:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (*(mode)).name)) as *mut u8), fps, num_lm, avail_lm);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mode %sx%d is invalid, not enough lm req:%d avail:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (*(mode)).name)) as *mut u8), fps, num_lm, avail_lm);
                    } else {
                        (0 as i32);
                    }
                }
            }
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        } else {
            if (((!((num_dsc) != 0))) && (((((num_lm) == (dual))) && ((!((num_3dmux) != 0)))))) {
                {
                    {
                        ipc_logging_context__4 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__4, ((b"[d][%-4d]mode %sx%d is invalid, not enough 3dmux %d %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (*(mode)).name)) as *mut u8), fps, num_3dmux, (*(avail_res)).num_3dmux);
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mode %sx%d is invalid, not enough 3dmux %d %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (*(mode)).name)) as *mut u8), fps, num_3dmux, (*(avail_res)).num_3dmux);
                        } else {
                            (0 as i32);
                        }
                    }
                }
                rc = ((1 as i32)).wrapping_neg();
                break '__lbl_end;
            } else {
                if ((((num_lm) == (quad))) && (((num_dsc) != (quad)))) {
                    {
                        {
                            ipc_logging_context__5 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__5, ((b"[d][%-4d]mode %sx%d is invalid, unsupported DP topology lm:%d dsc:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (*(mode)).name)) as *mut u8), fps, num_lm, num_dsc);
                        }
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mode %sx%d is invalid, unsupported DP topology lm:%d dsc:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (*(mode)).name)) as *mut u8), fps, num_lm, num_dsc);
                            } else {
                                (0 as i32);
                            }
                        }
                    }
                    rc = ((1 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
            }
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mode %sx%d is valid, supported DP topology lm:%d dsc:%d 3dmux:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (*(mode)).name)) as *mut u8), fps, num_lm, num_dsc, num_3dmux);
            } else {
                (0 as i32);
            }
        }
        (*(dp_mode)).lm_count = num_lm;
        rc = (0 as i32);
    } // label: end
    mutex_unlock((((&raw mut (*(dp)).accounting_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 3284
unsafe extern "C" fn dp_display_validate_mode(mut dp_display: *mut dp_display, mut panel: *mut core::ffi::c_void, mut mode: *mut drm_display_mode, mut avail_res: *const msm_resource_caps_info) -> i32 {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut debug: *mut dp_debug = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug);
    let mut mode_status: i32 = 0 as i32;
    let mut dp_mode: dp_display_mode = core::mem::zeroed::<dp_display_mode>();
    let mut rc: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut __UNIQUE_ID_x__734: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__735: u32 = 0 as u32;
    '__lbl_end: {
        '__lbl_skip_validation: {
            mode_status = ((-2i128) as i32);
            rc = (0 as i32);
            if (((((((((!(!(dp_display).is_null()))) || ((!(!(mode).is_null()))))) || ((!(!(panel).is_null()))))) || ((!(!(avail_res).is_null()))))) || ((!(((*(avail_res)).max_mixer_width) != 0)))) {
                {
                    {
                        ipc_logging_context = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid params\n\0".as_ptr()) as *const u8), ((b"dp_display_validate_mode\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                return mode_status;
            }
            dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
            mutex_lock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
            dp_panel = ((panel) as *mut dp_panel);
            if (!(!((*(dp_panel)).connector).is_null())) {
                {
                    {
                        ipc_logging_context__1 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]invalid connector\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid connector\n\0".as_ptr()) as *const u8), ((b"dp_display_validate_mode\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                break '__lbl_end;
            }
            debug = (*(dp)).debug;
            if (!(!(debug).is_null())) {
                break '__lbl_end;
            }
            (((*(dp_display)).convert_to_dp_mode).unwrap_unchecked())(dp_display, panel, ((mode) as *const drm_display_mode), (((&raw mut (dp_mode))) as *mut dp_display_mode));
            if ((((((((dp_mode).timing).h_active) == ((((640 as i32)) as u32)))) && (((((dp_mode).timing).v_active) == ((((480 as i32)) as u32)))))) && (((((dp_mode).timing).pixel_clk_khz) == ((((25175 as i32)) as u32))))) {
                break '__lbl_skip_validation;
            }
            rc = dp_display_validate_topology(dp, dp_panel, mode, (((&raw mut (dp_mode))) as *mut dp_display_mode), avail_res);
            if ((rc) == (((11 as i32)).wrapping_neg())) {
                (((*(dp_panel)).convert_to_dp_mode).unwrap_unchecked())(dp_panel, ((mode) as *const drm_display_mode), (((&raw mut (dp_mode))) as *mut dp_display_mode));
                rc = dp_display_validate_topology(dp, dp_panel, mode, (((&raw mut (dp_mode))) as *mut dp_display_mode), avail_res);
            }
            if (rc) != 0 {
                break '__lbl_end;
            }
            rc = dp_display_validate_link_clock(dp, mode, dp_mode);
            if (rc) != 0 {
                break '__lbl_end;
            }
            rc = dp_display_validate_pixel_clock(dp_mode, (*(dp_display)).max_pclk_khz, (*(dp_panel)).pclk_factor);
            if (rc) != 0 {
                break '__lbl_end;
            }
        } // label: skip_validation
        mode_status = (0 as i32);
        if (!(((*(avail_res)).num_lm_in_use) != 0)) {
            mutex_lock((((&raw mut (*(dp)).accounting_lock)) as *mut mutex));
            { let __lp = ((&raw mut (*(dp)).tot_lm_blks_in_use)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((*(dp_panel)).max_lm); *__lp = __nv; __nv };
            (*(dp_panel)).max_lm = { let mut __UNIQUE_ID_x__734: u32 = (*(dp_panel)).max_lm;
let mut __UNIQUE_ID_y__735: u32 = (dp_mode).lm_count;
{
    {
    }
}
(if ((__UNIQUE_ID_x__734) > (__UNIQUE_ID_y__735)) { __UNIQUE_ID_x__734 } else { __UNIQUE_ID_y__735 }) };
            { let __lp = ((&raw mut (*(dp)).tot_lm_blks_in_use)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(dp_panel)).max_lm); *__lp = __nv; __nv };
            mutex_unlock((((&raw mut (*(dp)).accounting_lock)) as *mut mutex));
        }
    } // label: end
    mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d][%s clk:%d] mode is %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (*(mode)).name)) as *mut u8), (*(mode)).clock, (if ((mode_status) == ((0 as i32))) { ((b"valid\0".as_ptr()) as *mut u8) } else { ((b"invalid\0".as_ptr()) as *mut u8) }));
        } else {
            (0 as i32);
        }
    }
    return mode_status;
    0 as i32
}

// source line 3362
unsafe extern "C" fn dp_display_get_available_dp_resources(mut dp_display: *mut dp_display, mut avail_res: *const msm_resource_caps_info, mut max_dp_avail_res: *mut msm_resource_caps_info) -> i32 {
    if (((((!(!(dp_display).is_null()))) || ((!(!(avail_res).is_null()))))) || ((!(!(max_dp_avail_res).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid arguments\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid arguments\n\0".as_ptr()) as *const u8), ((b"dp_display_get_available_dp_resources\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    memcpy(((max_dp_avail_res) as *mut core::ffi::c_void), ((avail_res) as *const core::ffi::c_void), (40u64));
    (*(max_dp_avail_res)).num_lm = { let mut __UNIQUE_ID_x__737: u32 = (*(avail_res)).num_lm;
let mut __UNIQUE_ID_y__738: u32 = (*(dp_display)).max_mixer_count;
{
    {
    }
}
(if ((__UNIQUE_ID_x__737) < (__UNIQUE_ID_y__738)) { __UNIQUE_ID_x__737 } else { __UNIQUE_ID_y__738 }) };
    (*(max_dp_avail_res)).num_dsc = { let mut __UNIQUE_ID_x__740: u32 = (*(avail_res)).num_dsc;
let mut __UNIQUE_ID_y__741: u32 = (*(dp_display)).max_dsc_count;
{
    {
    }
}
(if ((__UNIQUE_ID_x__740) < (__UNIQUE_ID_y__741)) { __UNIQUE_ID_x__740 } else { __UNIQUE_ID_y__741 }) };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]max_lm:%d, avail_lm:%d, dp_avail_lm:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_display)).max_mixer_count, (*(avail_res)).num_lm, (*(max_dp_avail_res)).num_lm);
        } else {
            (0 as i32);
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]max_dsc:%d, avail_dsc:%d, dp_avail_dsc:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_display)).max_dsc_count, (*(avail_res)).num_dsc, (*(max_dp_avail_res)).num_dsc);
        } else {
            (0 as i32);
        }
    }
    return (0 as i32);
}

// source line 3390
unsafe extern "C" fn dp_display_get_modes(mut dp: *mut dp_display, mut panel: *mut core::ffi::c_void, mut dp_mode: *mut dp_display_mode) -> i32 {
    let mut dp_display: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut ret: i32 = (0 as i32);
    if (((!(!(dp).is_null()))) || ((!(!(panel).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid params\n\0".as_ptr()) as *const u8), ((b"dp_display_get_modes\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return (0 as i32);
    }
    dp_panel = ((panel) as *mut dp_panel);
    if (!(!((*(dp_panel)).connector).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid connector\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid connector\n\0".as_ptr()) as *const u8), ((b"dp_display_get_modes\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return (0 as i32);
    }
    dp_display = { {
}
(((((((dp) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    ret = (((*(dp_panel)).get_modes).unwrap_unchecked())(dp_panel, (*(dp_panel)).connector, dp_mode);
    if (((*(dp_mode)).timing).pixel_clk_khz) != 0 {
        (*(dp)).max_pclk_khz = ((*(dp_mode)).timing).pixel_clk_khz;
    }
    return ret;
}

// source line 3416
unsafe extern "C" fn dp_display_convert_to_dp_mode(mut dp_display: *mut dp_display, mut panel: *mut core::ffi::c_void, mut drm_mode: *const drm_display_mode, mut dp_mode: *mut dp_display_mode) {
    let mut rc: i32 = 0 as i32;
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut free_dsc_blks: u32 = (0 as u32);
    let mut required_dsc_blks: u32 = (0 as u32);
    let mut curr_dsc: u32 = (0 as u32);
    let mut new_dsc: u32 = (0 as u32);
    if (((((((!(!(dp_display).is_null()))) || ((!(!(drm_mode).is_null()))))) || ((!(!(dp_mode).is_null()))))) || ((!(!(panel).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_convert_to_dp_mode\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    dp_panel = ((panel) as *mut dp_panel);
    memset(((dp_mode) as *mut core::ffi::c_void), (0 as i32), (800u64));
    if (*(dp_panel)).dsc_en {
        free_dsc_blks = (((((*(dp_display)).max_dsc_count).wrapping_sub((*(dp)).tot_dsc_blks_in_use))).wrapping_add((*(dp_panel)).dsc_blks_in_use));
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Before: in_use:%d, max:%d, free:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp)).tot_dsc_blks_in_use, (*(dp_display)).max_dsc_count, free_dsc_blks);
            } else {
                (0 as i32);
            }
        }
        rc = msm_get_dsc_count((*(dp)).r#priv, (((*(drm_mode)).hdisplay) as u32), (((&raw mut (required_dsc_blks))) as *mut u32));
        if (rc) != 0 {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]error getting dsc count. rc:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]error getting dsc count. rc:%d\n\0".as_ptr()) as *const u8), ((b"dp_display_convert_to_dp_mode\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            return;
        }
        curr_dsc = (*(dp_panel)).dsc_blks_in_use;
        { let __lp = ((&raw mut (*(dp)).tot_dsc_blks_in_use)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((*(dp_panel)).dsc_blks_in_use); *__lp = __nv; __nv };
        (*(dp_panel)).dsc_blks_in_use = (0 as u32);
        if ((free_dsc_blks) >= (required_dsc_blks)) {
            { let __lp = ((&raw mut (*(dp_mode)).capabilities)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
            new_dsc = { let mut __UNIQUE_ID_x__743: u32 = curr_dsc;
let mut __UNIQUE_ID_y__744: u32 = required_dsc_blks;
{
    {
    }
}
(if ((__UNIQUE_ID_x__743) > (__UNIQUE_ID_y__744)) { __UNIQUE_ID_x__743 } else { __UNIQUE_ID_y__744 }) };
            (*(dp_panel)).dsc_blks_in_use = new_dsc;
            { let __lp = ((&raw mut (*(dp)).tot_dsc_blks_in_use)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(new_dsc); *__lp = __nv; __nv };
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]After: in_use:%d, max:%d, free:%d, req:%d, caps:0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp)).tot_dsc_blks_in_use, (*(dp_display)).max_dsc_count, free_dsc_blks, required_dsc_blks, (*(dp_mode)).capabilities);
            } else {
                (0 as i32);
            }
        }
    }
    rc = (((*(dp_panel)).convert_to_dp_mode).unwrap_unchecked())(dp_panel, drm_mode, dp_mode);
    if ((rc) == (((11 as i32)).wrapping_neg())) {
        (((*(dp_panel)).convert_to_dp_mode).unwrap_unchecked())(dp_panel, drm_mode, dp_mode);
    }
}

// source line 3475
unsafe extern "C" fn dp_display_config_hdr(mut dp_display: *mut dp_display, mut panel: *mut core::ffi::c_void, mut hdr: *mut drm_msm_ext_hdr_metadata, mut dhdr_update: bool) -> i32 {
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut core_clk_rate: u64 = 0 as u64;
    let mut flush_hdr: bool = false;
    if (((!(!(dp_display).is_null()))) || ((!(!(panel).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_config_hdr\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    dp_panel = ((panel) as *mut dp_panel);
    dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    sde_conn = { {
}
((((((((*(dp_panel)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if sde_cesta_is_enabled((((*((*((*(dp_display)).drm_dev)).primary)).index) as u32)) {
        core_clk_rate = sde_cesta_get_core_clk_rate((((*((*((*(dp_display)).drm_dev)).primary)).index) as u32));
    } else {
        core_clk_rate = (((*((*(dp)).power)).clk_get_rate).unwrap_unchecked())((*(dp)).power, ((b"core_clk\0".as_ptr()) as *mut u8));
    }
    if (!((core_clk_rate) != 0)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid rate for core_clk\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid rate for core_clk\n\0".as_ptr()) as *const u8), ((b"dp_display_config_hdr\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((*(dp)).state) & ((((64 as i32)) as u32)))) != 0)) {
        {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not enabled]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"dp_display_config_hdr\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not enabled]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state)) };
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_config_hdr\0".as_ptr()) as *const u8), (3503 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
        }
        return (0 as i32);
    }
    flush_hdr = (!((*(sde_conn)).colorspace_updated));
    if flush_hdr {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]flushing the HDR metadata\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]flushing the HDR metadata\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
    } else {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]piggy-backing with colorspace\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]piggy-backing with colorspace\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
    }
    return (((*(dp_panel)).setup_hdr).unwrap_unchecked())(dp_panel, hdr, dhdr_update, core_clk_rate, flush_hdr);
}

// source line 3523
unsafe extern "C" fn dp_display_setup_colospace(mut dp_display: *mut dp_display, mut panel: *mut core::ffi::c_void, mut colorspace: u32) -> i32 {
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    if (((!(!(dp_display).is_null()))) || ((!(!(panel).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_setup_colospace\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    if (!(((((*(dp)).state) & ((((64 as i32)) as u32)))) != 0)) {
        {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not enabled]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"dp_display_setup_colospace\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not enabled]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state)) };
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_setup_colospace\0".as_ptr()) as *const u8), (3538 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
        }
        return (0 as i32);
    }
    dp_panel = ((panel) as *mut dp_panel);
    return (((*(dp_panel)).set_colorspace).unwrap_unchecked())(dp_panel, colorspace);
}

// source line 3547
unsafe extern "C" fn dp_display_create_workqueue(mut dp: *mut dp_display_private) -> i32 {
    (*(dp)).wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"drm_dp\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"drm_dp\0".as_ptr()) as *mut u8));
}
_res } };
    if IS_ERR_OR_NULL((((*(dp)).wq) as *const core::ffi::c_void)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Error creating wq\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Error creating wq\n\0".as_ptr()) as *const u8), ((b"dp_display_create_workqueue\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((1 as i32)).wrapping_neg();
    }
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut (*(dp)).hdcp_cb_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut (*(dp)).hdcp_cb_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(dp)).hdcp_cb_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (*(dp)).hdcp_cb_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(dp_display_hdcp_cb_work);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut (*(dp)).hdcp_cb_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(dp)).connect_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(dp)).connect_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(dp)).connect_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(dp)).connect_work)) as *mut work_struct))).func = Some(dp_display_connect_work);
        }
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(dp)).attention_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(dp)).attention_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(dp)).attention_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(dp)).attention_work)) as *mut work_struct))).func = Some(dp_display_attention_work);
        }
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(dp)).disconnect_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(dp)).disconnect_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(dp)).disconnect_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(dp)).disconnect_work)) as *mut work_struct))).func = Some(dp_display_disconnect_work);
        }
    }
    return (0 as i32);
}

// source line 3563
unsafe extern "C" fn dp_display_bridge_internal_hpd(mut dev: *mut core::ffi::c_void, mut hpd: bool, mut hpd_irq: bool) -> i32 {
    let mut dp: *mut dp_display_private = ((dev) as *mut dp_display_private);
    let mut drm_dev: *mut drm_device = ((*(dp)).dp_display).drm_dev;
    if (((!(!(drm_dev).is_null()))) || ((!(((*(drm_dev)).mode_config).poll_enabled)))) {
        return ((16 as i32)).wrapping_neg();
    }
    if hpd_irq {
        dp_display_mst_attention(dp);
    } else {
        (((*((*(dp)).hpd)).simulate_connect).unwrap_unchecked())((*(dp)).hpd, hpd);
    }
    return (0 as i32);
}

// source line 3579
unsafe extern "C" fn dp_display_init_aux_bridge(mut dp: *mut dp_display_private) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut phandle: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut bridge_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        phandle = ((b"qcom,dp-aux-bridge\0".as_ptr()) as *const u8);
        if (!(!(((*((*(dp)).pdev)).dev).of_node).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]cannot find dev.of_node\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]cannot find dev.of_node\n\0".as_ptr()) as *const u8), ((b"dp_display_init_aux_bridge\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        bridge_node = of_parse_phandle(((((*((*(dp)).pdev)).dev).of_node) as *const device_node), phandle, (0 as i32));
        if (!(!(bridge_node).is_null())) {
            break '__lbl_end;
        }
        (*(dp)).aux_bridge = of_dp_aux_find_bridge(bridge_node);
        if (!(!((*(dp)).aux_bridge).is_null())) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]failed to find dp aux bridge\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to find dp aux bridge\n\0".as_ptr()) as *const u8), ((b"dp_display_init_aux_bridge\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((517 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((((*((*(dp)).aux_bridge)).register_hpd).is_some()) && ((!(((((*((*(dp)).aux_bridge)).flag) & ((((1 as i32)) as u32)))) != 0)))) {
            (((*((*(dp)).aux_bridge)).register_hpd).unwrap_unchecked())((*(dp)).aux_bridge, Some(dp_display_bridge_internal_hpd), ((dp) as *mut core::ffi::c_void));
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 3612
unsafe extern "C" fn dp_display_mst_install(mut dp_display: *mut dp_display, mut mst_install_info: *mut dp_mst_drm_install_info) -> i32 {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    if (((!(!(dp_display).is_null()))) || ((!(!(mst_install_info).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_mst_install\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_mst_install\0".as_ptr()) as *const u8), (3623 as i32), (8 as i32), (4369 as i32), (*(dp)).state, (3235823343 as u32));
    if (((!(((*((*(mst_install_info)).cbs)).hpd).is_some()))) || ((!(((*((*(mst_install_info)).cbs)).hpd_irq).is_some())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid mst cbs\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid mst cbs\n\0".as_ptr()) as *const u8), ((b"dp_display_mst_install\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(dp_display)).dp_mst_prv_info = (*(mst_install_info)).dp_mst_prv_info;
    if (!((*((*(dp)).parser)).has_mst)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst not enabled\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst not enabled\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    memcpy((((((&raw mut ((*(dp)).mst).cbs)) as *mut dp_mst_drm_cbs)) as *mut core::ffi::c_void), (((*(mst_install_info)).cbs) as *const core::ffi::c_void), (40u64));
    ((*(dp)).mst).drm_registered = ((1 as i32)) != 0;
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]dp mst drm installed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]dp mst drm installed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_mst_install\0".as_ptr()) as *const u8), (3641 as i32), (8 as i32), (8738 as i32), (*(dp)).state, (3235823343 as u32));
    return (0 as i32);
}

// source line 3646
unsafe extern "C" fn dp_display_mst_uninstall(mut dp_display: *mut dp_display) -> i32 {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    if (!(!(dp_display).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_mst_uninstall\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_mst_uninstall\0".as_ptr()) as *const u8), (3656 as i32), (8 as i32), (4369 as i32), (*(dp)).state, (3235823343 as u32));
    if (!(((*(dp)).mst).drm_registered)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]drm mst not registered\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]drm mst not registered\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    memset((((((&raw mut ((*(dp)).mst).cbs)) as *mut dp_mst_drm_cbs)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    ((*(dp)).mst).drm_registered = ((0 as i32)) != 0;
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]dp mst drm uninstalled\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]dp mst drm uninstalled\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_mst_uninstall\0".as_ptr()) as *const u8), (3669 as i32), (8 as i32), (8738 as i32), (*(dp)).state, (3235823343 as u32));
    return (0 as i32);
}

// source line 3674
unsafe extern "C" fn dp_display_mst_connector_install(mut dp_display: *mut dp_display, mut connector: *mut drm_connector) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut panel_in: dp_panel_in = core::mem::zeroed::<dp_panel_in>();
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        if (((!(!(dp_display).is_null()))) || ((!(!(connector).is_null())))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_mst_connector_install\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_mst_connector_install\0".as_ptr()) as *const u8), (3689 as i32), (8 as i32), (4369 as i32), (*(dp)).state, (3235823343 as u32));
        mutex_lock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
        if (!(((*(dp)).mst).drm_registered)) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]drm mst not registered\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]drm mst not registered\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (panel_in).dev = (((&raw mut (*((*(dp)).pdev)).dev)) as *mut device);
        (panel_in).aux = (*(dp)).aux;
        (panel_in).catalog = (((&raw mut (*((*(dp)).catalog)).panel)) as *mut dp_catalog_panel);
        (panel_in).link = (*(dp)).link;
        (panel_in).connector = connector;
        (panel_in).base_panel = (*(dp)).panel;
        (panel_in).parser = (*(dp)).parser;
        dp_panel = dp_panel_get((((&raw mut (panel_in))) as *mut dp_panel_in));
        if __kforge_is_err(((dp_panel) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err(((dp_panel) as *const core::ffi::c_void))) as i32);
            {
                {
                    ipc_logging_context__2 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]failed to initialize panel, rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to initialize panel, rc = %d\n\0".as_ptr()) as *const u8), ((b"dp_display_mst_connector_install\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            break '__lbl_end;
        }
        (*(dp_panel)).audio = dp_audio_get((*(dp)).pdev, dp_panel, (((&raw mut (*((*(dp)).catalog)).audio)) as *mut dp_catalog_audio));
        if __kforge_is_err((((*(dp_panel)).audio) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err((((*(dp_panel)).audio) as *const core::ffi::c_void))) as i32);
            {
                {
                    ipc_logging_context__3 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d][mst] failed to initialize audio, rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][mst] failed to initialize audio, rc = %d\n\0".as_ptr()) as *const u8), ((b"dp_display_mst_connector_install\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            (*(dp_panel)).audio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_audio);
            break '__lbl_end;
        }
        {
            {
                ipc_logging_context__4 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__4, ((b"[d][%-4d]dp mst connector installed. conn:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]dp mst connector installed. conn:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id);
                } else {
                    (0 as i32);
                }
            }
        }
    } // label: end
    mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_mst_connector_install\0".as_ptr()) as *const u8), (3726 as i32), (8 as i32), (8738 as i32), (*(dp)).state, rc, (3235823343 as u32));
    return rc;
    0 as i32
}

// source line 3731
unsafe extern "C" fn dp_display_mst_connector_uninstall(mut dp_display: *mut dp_display, mut connector: *mut drm_connector) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut audio: *mut dp_audio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_audio);
    if (((!(!(dp_display).is_null()))) || ((!(!(connector).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_mst_connector_uninstall\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_mst_connector_uninstall\0".as_ptr()) as *const u8), (3747 as i32), (8 as i32), (4369 as i32), (*(dp)).state, (3235823343 as u32));
    mutex_lock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    if (!(((*(dp)).mst).drm_registered)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]drm mst not registered\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]drm mst not registered\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
        return ((1 as i32)).wrapping_neg();
    }
    sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!(!((*(sde_conn)).drv_panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid panel for connector:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid panel for connector:%d\n\0".as_ptr()) as *const u8), ((b"dp_display_mst_connector_uninstall\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id) };
        }
        mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    dp_panel = (((*(sde_conn)).drv_panel) as *mut dp_panel);
    audio = (*(dp_panel)).audio;
    dp_panel_put(dp_panel);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]dp mst connector uninstalled. conn:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]dp mst connector uninstalled. conn:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id);
            } else {
                (0 as i32);
            }
        }
    }
    mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    dp_audio_put(audio);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_mst_connector_uninstall\0".as_ptr()) as *const u8), (3775 as i32), (8 as i32), (8738 as i32), (*(dp)).state, (3235823343 as u32));
    return rc;
}

// source line 3780
unsafe extern "C" fn dp_display_mst_connector_update_edid(mut dp_display: *mut dp_display, mut connector: *mut drm_connector, mut edid: *mut edid) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    if (((((!(!(dp_display).is_null()))) || ((!(!(connector).is_null()))))) || ((!(!(edid).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_mst_connector_update_edid\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    if (!(((*(dp)).mst).drm_registered)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]drm mst not registered\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]drm mst not registered\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!(!((*(sde_conn)).drv_panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid panel for connector:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid panel for connector:%d\n\0".as_ptr()) as *const u8), ((b"dp_display_mst_connector_update_edid\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    dp_panel = (((*(sde_conn)).drv_panel) as *mut dp_panel);
    rc = (((*(dp_panel)).update_edid).unwrap_unchecked())(dp_panel, edid);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]dp mst connector:%d edid updated. mode_cnt:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, rc);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]dp mst connector:%d edid updated. mode_cnt:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, rc);
            } else {
                (0 as i32);
            }
        }
    }
    return rc;
}

// source line 3816
unsafe extern "C" fn dp_display_update_pps(mut dp_display: *mut dp_display, mut connector: *mut drm_connector, mut pps_cmd: *mut u8) -> i32 {
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!(!((*(sde_conn)).drv_panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid panel for connector:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid panel for connector:%d\n\0".as_ptr()) as *const u8), ((b"dp_display_update_pps\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((*(dp)).state) & ((((64 as i32)) as u32)))) != 0)) {
        {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not enabled]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"dp_display_update_pps\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not enabled]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state)) };
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_update_pps\0".as_ptr()) as *const u8), (3832 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
        }
        return (0 as i32);
    }
    dp_panel = (((*(sde_conn)).drv_panel) as *mut dp_panel);
    (((*(dp_panel)).update_pps).unwrap_unchecked())(dp_panel, pps_cmd);
    return (0 as i32);
}

// source line 3841
unsafe extern "C" fn dp_display_mst_connector_update_link_info(mut dp_display: *mut dp_display, mut connector: *mut drm_connector) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    if (((!(!(dp_display).is_null()))) || ((!(!(connector).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_mst_connector_update_link_info\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    if (!(((*(dp)).mst).drm_registered)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]drm mst not registered\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]drm mst not registered\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!(!((*(sde_conn)).drv_panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid panel for connector:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid panel for connector:%d\n\0".as_ptr()) as *const u8), ((b"dp_display_mst_connector_update_link_info\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    dp_panel = (((*(sde_conn)).drv_panel) as *mut dp_panel);
    memcpy((((((&raw mut (*(dp_panel)).dpcd)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*((*(dp)).panel)).dpcd)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u64));
    memcpy((((((&raw mut (*(dp_panel)).dsc_dpcd)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*((*(dp)).panel)).dsc_dpcd)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u64));
    memcpy((((((&raw mut (*(dp_panel)).link_info)) as *mut drm_dp_link)) as *mut core::ffi::c_void), (((((&raw mut (*((*(dp)).panel)).link_info)) as *mut drm_dp_link)) as *const core::ffi::c_void), (24u64));
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]dp mst connector:%d link info updated\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]dp mst connector:%d link info updated\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id);
            } else {
                (0 as i32);
            }
        }
    }
    return rc;
}

// source line 3883
unsafe extern "C" fn dp_display_mst_get_fixed_topology_port(mut dp_display: *mut dp_display, mut strm_id: u32, mut port_num: *mut u32) -> i32 {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut port: u32 = 0 as u32;
    if (!(!(dp_display).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_mst_get_fixed_topology_port\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((strm_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, strm_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream id:%d\n\0".as_ptr()) as *const u8), ((b"dp_display_mst_get_fixed_topology_port\0".as_ptr()) as *const u8), (*(get_current())).pid, strm_id) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    port = (*((((&raw mut (*((*(dp)).parser)).mst_fixed_port)) as *mut u32)).wrapping_offset((strm_id) as isize));
    if (((!((port) != 0))) || (((port) > ((((255 as i32)) as u32))))) {
        return ((2 as i32)).wrapping_neg();
    }
    if !(port_num).is_null() {
        (*(port_num)) = port;
    }
    return (0 as i32);
}

// source line 3913
unsafe extern "C" fn dp_display_get_mst_caps(mut dp_display: *mut dp_display, mut mst_caps: *mut dp_mst_caps) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    if (((!(!(dp_display).is_null()))) || ((!(!(mst_caps).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_get_mst_caps\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    (*(mst_caps)).has_mst = (*((*(dp)).parser)).has_mst;
    (*(mst_caps)).max_streams_supported = (((if ((((*(mst_caps)).has_mst) as i32)) != 0 { (2 as i32) } else { (0 as i32) })) as u32);
    (*(mst_caps)).max_dpcd_transaction_bytes = (((if ((((*(mst_caps)).has_mst) as i32)) != 0 { (16 as i32) } else { (0 as i32) })) as u32);
    (*(mst_caps)).drm_aux = (*((*(dp)).aux)).drm_aux;
    return rc;
}

// source line 3934
unsafe extern "C" fn dp_display_wakeup_phy_layer(mut dp_display: *mut dp_display, mut wakeup: bool) {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut hpd: *mut dp_hpd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_hpd);
    if (!(!(dp_display).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_wakeup_phy_layer\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    if (!(((*(dp)).mst).drm_registered)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]drm mst not registered\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]drm mst not registered\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        return;
    }
    hpd = (*(dp)).hpd;
    if ((!(hpd).is_null()) && (((*(hpd)).wakeup_phy).is_some())) {
        (((*(hpd)).wakeup_phy).unwrap_unchecked())(hpd, wakeup);
    }
}

// source line 3956
unsafe extern "C" fn dp_display_get_display_type(mut dp_display: *mut dp_display, mut display_type: *mut *const u8) -> i32 {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    if (((!(!(dp_display).is_null()))) || ((!(!(display_type).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_get_display_type\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    (*(display_type)) = (*((*(dp)).parser)).display_type;
    return (0 as i32);
}

// source line 3973
unsafe extern "C" fn dp_display_mst_get_fixed_topology_display_type(mut dp_display: *mut dp_display, mut strm_id: u32, mut display_type: *mut *const u8) -> i32 {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    if (((!(!(dp_display).is_null()))) || ((!(!(display_type).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_display_mst_get_fixed_topology_display_type\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((strm_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, strm_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream id:%d\n\0".as_ptr()) as *const u8), ((b"dp_display_mst_get_fixed_topology_display_type\0".as_ptr()) as *const u8), (*(get_current())).pid, strm_id) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    (*(display_type)) = (*((((&raw mut (*((*(dp)).parser)).mst_fixed_display_type)) as *mut *const u8)).wrapping_offset((strm_id) as isize));
    return (0 as i32);
}

// source line 3996
unsafe extern "C" fn dp_display_edp_detect(mut dp_display: *mut dp_display) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut rc: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut __UNIQUE_ID_x__746: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__747: u32 = 0 as u32;
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__6: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        dp = { {
}
(((((((dp_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
        dev = (((&raw mut (*((*(dp)).pdev)).dev)) as *mut device);
        if ((*(dp)).dp_display).is_sst_connected {
            return rc;
        }
        mutex_lock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
        rc = dp_display_host_init(dp);
        if (rc) != 0 {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Host init Failed\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Host init Failed\0".as_ptr()) as *const u8), ((b"dp_display_edp_detect\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_end;
        }
        ((*(dp)).dp_display).is_sst_connected = ((1 as i32)) != 0;
        (*((*(dp)).hpd)).hpd_high = ((1 as i32)) != 0;
        (*((*(dp)).hpd)).alt_mode_cfg_done = ((1 as i32)) != 0;
        ((*(dp)).dp_display).max_pclk_khz = { let mut __UNIQUE_ID_x__746: u32 = (*((*(dp)).parser)).max_pclk_khz;
let mut __UNIQUE_ID_y__747: u32 = (*((*(dp)).debug)).max_pclk_khz;
{
    {
    }
}
(if ((__UNIQUE_ID_x__746) < (__UNIQUE_ID_y__747)) { __UNIQUE_ID_x__746 } else { __UNIQUE_ID_y__747 }) };
        rc = dp_display_host_ready(dp);
        if (rc) != 0 {
            {
                {
                    {
                        ipc_logging_context__1 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[ready failed]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"dp_display_edp_detect\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[ready failed]\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state)) };
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_edp_detect\0".as_ptr()) as *const u8), (4025 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
            dp_display_host_deinit(dp);
            break '__lbl_end;
        }
        (((*((*(dp)).link)).psm_config).unwrap_unchecked())((*(dp)).link, (((&raw mut (*((*(dp)).panel)).link_info)) as *mut drm_dp_link), ((0 as i32)) != 0);
        (*((*(dp)).debug)).psm_enabled = ((0 as i32)) != 0;
        rc = (((*((*(dp)).panel)).read_sink_caps).unwrap_unchecked())((*(dp)).panel, ((*(dp)).dp_display).base_connector, (*((*(dp)).hpd)).multi_func);
        if ((((rc) == (((110 as i32)).wrapping_neg()))) || (((rc) == (((107 as i32)).wrapping_neg())))) {
            break '__lbl_end;
        }
        {
            { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((256 as i32)))) as u32))); *__lp = __nv; __nv };
            {
                {
                    {
                        ipc_logging_context__2 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_ABORTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_ABORTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        } else {
                            (0 as i32);
                        }
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_edp_detect\0".as_ptr()) as *const u8), (4039 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
        }
        {
            { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
            {
                {
                    {
                        ipc_logging_context__3 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__3, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_CONFIGURED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_CONFIGURED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        } else {
                            (0 as i32);
                        }
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_edp_detect\0".as_ptr()) as *const u8), (4040 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
        }
        {
            { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
            {
                {
                    {
                        ipc_logging_context__4 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__4, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_CONNECTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_CONNECTED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        } else {
                            (0 as i32);
                        }
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_edp_detect\0".as_ptr()) as *const u8), (4041 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
        }
        (((*((*(dp)).link)).process_request).unwrap_unchecked())((*(dp)).link);
        (((*((*(dp)).panel)).handle_sink_request).unwrap_unchecked())((*(dp)).panel);
        {
            { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
            {
                {
                    {
                        ipc_logging_context__5 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__5, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_CONNECT_NOTIFIED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_CONNECT_NOTIFIED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        } else {
                            (0 as i32);
                        }
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_edp_detect\0".as_ptr()) as *const u8), (4046 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
        }
        {
            { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((32 as i32)))) as u32))); *__lp = __nv; __nv };
            {
                {
                    {
                        ipc_logging_context__6 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__6, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_DISCONNECT_NOTIFIED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_DISCONNECT_NOTIFIED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                        } else {
                            (0 as i32);
                        }
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_edp_detect\0".as_ptr()) as *const u8), (4047 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
            }
        }
        (((*((*(dp)).power)).edp_panel_set_gpio).unwrap_unchecked())((*(dp)).power, (((3 as i32)) as u32), ((0 as i32)) != 0);
    } // label: end
    mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 4055
unsafe extern "C" fn dp_display_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut dp_display: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut id: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    let mut info: *const dp_display_type_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const dp_display_type_info);
    let mut index: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_bail: {
        '__lbl_error: {
            rc = (0 as i32);
            if (((!(!(pdev).is_null()))) || ((!(!(((*(pdev)).dev).of_node).is_null())))) {
                {
                    {
                        ipc_logging_context = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[e][%-4d]pdev not found\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]pdev not found\n\0".as_ptr()) as *const u8), ((b"dp_display_probe\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                rc = ((19 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
            id = of_match_node((((&raw const (dp_dt_match))) as *const of_device_id), ((((*(pdev)).dev).of_node) as *const device_node));
            if (!(!(id).is_null())) {
                return ((19 as i32)).wrapping_neg();
            }
            info = (((*(id)).data) as *const dp_display_type_info);
            index = dp_display_get_num_of_displays((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device));
            if ((index) >= ((8 as i32))) {
                {
                    {
                        ipc_logging_context__1 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]exceeds max dp count\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]exceeds max dp count\n\0".as_ptr()) as *const u8), ((b"dp_display_probe\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
            dp = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (4184u64), (3264 as u32))) as *mut dp_display_private);
            if (!(!(dp).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
            init_completion((((&raw mut (*(dp)).notification_comp)) as *mut completion));
            init_completion((((&raw mut (*(dp)).attention_comp)) as *mut completion));
            (*(dp)).pdev = pdev;
            (*(dp)).name = ((b"drm_dp\0".as_ptr()) as *mut u8);
            memset((((((&raw mut (*(dp)).mst)) as *mut dp_mst)) as *mut core::ffi::c_void), (0 as i32), (48u64));
            rc = dp_display_get_cell_info(dp);
            if (rc) != 0 {
                break '__lbl_error;
            }
            rc = dp_display_init_aux_bridge(dp);
            if (rc) != 0 {
                break '__lbl_error;
            }
            rc = dp_display_create_workqueue(dp);
            if (rc) != 0 {
                {
                    {
                        ipc_logging_context__2 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]Failed to create workqueue\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Failed to create workqueue\n\0".as_ptr()) as *const u8), ((b"dp_display_probe\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                break '__lbl_error;
            }
            platform_set_drvdata(pdev, ((dp) as *mut core::ffi::c_void));
            dp_display = (((&raw mut (*(dp)).dp_display)) as *mut dp_display);
            (*((((&raw mut (g_dp_display))) as *mut *mut dp_display)).wrapping_offset((index) as isize)) = dp_display;
            (*(dp_display)).dp_ipc_log = ipc_log_context_create((10 as i32), ((b"drm_dp\0".as_ptr()) as *const u8), (0 as u32));
            if (!(!((*(dp_display)).dp_ipc_log).is_null())) {
                {
                    ipc_logging_context__3 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__3, ((b"[w][%-4d]Error in creating ipc_log_context for drm_dp\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]Error in creating ipc_log_context for drm_dp\n\0".as_ptr()) as *const u8), ((b"dp_display_probe\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            (*(dp_display)).dp_aux_ipc_log = ipc_log_context_create((10 as i32), ((b"drm_dp_aux\0".as_ptr()) as *const u8), (0 as u32));
            if (!(!((*(dp_display)).dp_aux_ipc_log).is_null())) {
                {
                    ipc_logging_context__4 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__4, ((b"[w][%-4d]Error in creating ipc_log_context for drm_dp_aux\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]Error in creating ipc_log_context for drm_dp_aux\n\0".as_ptr()) as *const u8), ((b"dp_display_probe\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            (*(dp_display)).enable = Some(dp_display_enable);
            (*(dp_display)).post_enable = Some(dp_display_post_enable);
            (*(dp_display)).pre_disable = Some(dp_display_pre_disable);
            (*(dp_display)).disable = Some(dp_display_disable);
            (*(dp_display)).set_mode = Some(dp_display_set_mode);
            (*(dp_display)).validate_mode = Some(dp_display_validate_mode);
            (*(dp_display)).get_modes = Some(dp_display_get_modes);
            (*(dp_display)).prepare = Some(dp_display_prepare);
            (*(dp_display)).unprepare = Some(dp_display_unprepare);
            (*(dp_display)).request_irq = Some(dp_request_irq);
            (*(dp_display)).get_debug = Some(dp_get_debug);
            (*(dp_display)).post_open = (Option::<unsafe extern "C" fn(*mut dp_display)>::None);
            (*(dp_display)).post_init = Some(dp_display_post_init);
            (*(dp_display)).config_hdr = Some(dp_display_config_hdr);
            (*(dp_display)).mst_install = Some(dp_display_mst_install);
            (*(dp_display)).mst_uninstall = Some(dp_display_mst_uninstall);
            (*(dp_display)).mst_connector_install = Some(dp_display_mst_connector_install);
            (*(dp_display)).mst_connector_uninstall = Some(dp_display_mst_connector_uninstall);
            (*(dp_display)).mst_connector_update_edid = Some(dp_display_mst_connector_update_edid);
            (*(dp_display)).mst_connector_update_link_info = Some(dp_display_mst_connector_update_link_info);
            (*(dp_display)).get_mst_caps = Some(dp_display_get_mst_caps);
            (*(dp_display)).set_stream_info = Some(dp_display_set_stream_info);
            (*(dp_display)).update_pps = Some(dp_display_update_pps);
            (*(dp_display)).convert_to_dp_mode = Some(dp_display_convert_to_dp_mode);
            (*(dp_display)).mst_get_fixed_topology_port = Some(dp_display_mst_get_fixed_topology_port);
            (*(dp_display)).wakeup_phy_layer = Some(dp_display_wakeup_phy_layer);
            (*(dp_display)).set_colorspace = Some(dp_display_setup_colospace);
            (*(dp_display)).get_available_dp_resources = Some(dp_display_get_available_dp_resources);
            (*(dp_display)).clear_reservation = Some(dp_display_clear_reservation);
            (*(dp_display)).get_mst_pbn_div = Some(dp_display_get_mst_pbn_div);
            (*(dp_display)).get_display_type = Some(dp_display_get_display_type);
            (*(dp_display)).mst_get_fixed_topology_display_type = Some(dp_display_mst_get_fixed_topology_display_type);
            (*(dp_display)).is_edp = ((if (((*(info)).display_type) == ((14 as i32))) { (1 as i32) } else { (0 as i32) })) != 0;
            (*(dp_display)).edp_detect = Some(dp_display_edp_detect);
            rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (dp_display_comp_ops))) as *const component_ops));
            if (rc) != 0 {
                {
                    {
                        ipc_logging_context__5 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__5, ((b"[e][%-4d]component add failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]component add failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_display_probe\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                }
                break '__lbl_error;
            }
            return (0 as i32);
        } // label: error
        devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((dp) as *const core::ffi::c_void));
    } // label: bail
    return rc;
    0 as i32
}

// source line 4180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_display_get_displays(mut dev: *mut drm_device, mut displays: *mut *mut core::ffi::c_void, mut count: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    if (!(!(displays).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid data\n\0".as_ptr()) as *const u8), ((b"dp_display_get_displays\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) < ((8 as i32)))) && (((j) < (count))))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (g_dp_display))) as *mut *mut dp_display)).wrapping_offset((i) as isize))).is_null())) {
                break '__kf_loop_1;
            }
            if (((*((*((((&raw mut (g_dp_display))) as *mut *mut dp_display)).wrapping_offset((i) as isize)))).drm_dev) == (dev)) {
                (*(displays).wrapping_offset((j) as isize)) = (((*((((&raw mut (g_dp_display))) as *mut *mut dp_display)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void);
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
            }
        }
    }
    return j;
}

// source line 4202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_display_get_num_of_displays(mut dev: *mut drm_device) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (g_dp_display))) as *mut *mut dp_display)).wrapping_offset((i) as isize))).is_null())) {
                break '__kf_loop_1;
            }
            if (((!(!(dev).is_null()))) || ((((*((*((((&raw mut (g_dp_display))) as *mut *mut dp_display)).wrapping_offset((i) as isize)))).drm_dev) == (dev)))) {
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
            }
        }
    }
    return j;
}

// source line 4217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_display_get_num_of_streams(mut dev: *mut drm_device) -> i32 {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut i: i32 = 0 as i32;
    let mut count: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (g_dp_display))) as *mut *mut dp_display)).wrapping_offset((i) as isize))).is_null())) {
                break '__kf_loop_1;
            }
            if (((*((*((((&raw mut (g_dp_display))) as *mut *mut dp_display)).wrapping_offset((i) as isize)))).drm_dev) != (dev)) {
                continue '__kf_loop_1;
            }
            dp = { {
}
((((((((*((((&raw mut (g_dp_display))) as *mut *mut dp_display)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
            { let __old = count; let __nv = __old.wrapping_add((((*(dp)).stream_cnt) as i32)); count = __nv; __nv };
        }
    }
    return count;
}

// source line 4237
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_display_get_info(mut dp_display: *mut core::ffi::c_void, mut __loc_dp_info: *mut dp_display_info) -> i32 {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    let mut i: i32 = 0 as i32;
    if (!(!(dp_display).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]dp display not initialized\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]dp display not initialized\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    dp = { {
}
(((((dp_display) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    (*(__loc_dp_info)).cell_idx = (*(dp)).cell_idx;
    (*((((&raw mut (*(__loc_dp_info)).intf_idx)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(dp)).intf_idx)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(dp)).stream_cnt))) { break '__kf_loop_1; }
            (*((((&raw mut (*(__loc_dp_info)).intf_idx)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(dp)).intf_idx)) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    (*(__loc_dp_info)).phy_idx = (*(dp)).phy_idx;
    (*(__loc_dp_info)).stream_cnt = (*(dp)).stream_cnt;
    return (0 as i32);
}

// source line 4259
unsafe extern "C" fn dp_display_set_mst_state(mut dp_display: *mut core::ffi::c_void, mut mst_state: u32) {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    dp = { {
}
(((((dp_display) as *mut u8).wrapping_offset((((1168 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_display_private) };
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_display_set_mst_state\0".as_ptr()) as *const u8), (4265 as i32), (8 as i32), mst_state, ((((*(dp)).mst).mst_active) as i32), (3235823343 as u32));
    if (((((((*(dp)).mst).mst_active) as i32)) != 0) && (((((*(dp)).mst).cbs).set_drv_state).is_some())) {
        (((((*(dp)).mst).cbs).set_drv_state).unwrap_unchecked())(dp_display, mst_state);
    }
}

// source line 4271
unsafe extern "C" fn dp_display_remove(mut pdev: *mut platform_device) {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    if (!(!(pdev).is_null())) {
        return;
    }
    dp = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut dp_display_private);
    dp_display_deinit_sub_modules(dp);
    if !((*(dp)).wq).is_null() {
        destroy_workqueue((*(dp)).wq);
    }
    platform_set_drvdata(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((dp) as *const core::ffi::c_void));
    if !(((*(dp)).dp_display).dp_ipc_log).is_null() {
        ipc_log_context_destroy(((*(dp)).dp_display).dp_ipc_log);
        ((*(dp)).dp_display).dp_ipc_log = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if !(((*(dp)).dp_display).dp_aux_ipc_log).is_null() {
        ipc_log_context_destroy(((*(dp)).dp_display).dp_aux_ipc_log);
        ((*(dp)).dp_display).dp_aux_ipc_log = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
}

// source line 4300
unsafe extern "C" fn dp_pm_prepare(mut dev: *mut device) -> i32 {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    if (!(!(dev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    dp = ((dev_get_drvdata(((dev) as *const device))) as *mut dp_display_private);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_pm_prepare\0".as_ptr()) as *const u8), (4309 as i32), (8 as i32), (4369 as i32), (3235823343 as u32));
    mutex_lock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    dp_display_set_mst_state((((((&raw mut (*(dp)).dp_display)) as *mut dp_display)) as *mut core::ffi::c_void), (((1 as i32)) as u32));
    if ((((((*(dp)).state) & ((((8 as i32)) as u32)))) != 0) && ((!(((((*(dp)).state) & ((((64 as i32)) as u32)))) != 0)))) {
        (((*((*(dp)).aux)).abort).unwrap_unchecked())((*(dp)).aux, ((1 as i32)) != 0);
        (((*((*(dp)).ctrl)).abort).unwrap_unchecked())((*(dp)).ctrl, ((1 as i32)) != 0);
    }
    {
        { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u32))); *__lp = __nv; __nv };
        {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_SUSPENDED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add DP_STATE_SUSPENDED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    } else {
                        (0 as i32);
                    }
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_pm_prepare\0".as_ptr()) as *const u8), (4327 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
        }
    }
    mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_pm_prepare\0".as_ptr()) as *const u8), (4329 as i32), (8 as i32), (8738 as i32), (*(dp)).state, (3235823343 as u32));
    return (0 as i32);
}

// source line 4334
unsafe extern "C" fn dp_pm_complete(mut dev: *mut device) {
    let mut dp: *mut dp_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_private);
    if (!(!(dev).is_null())) {
        return;
    }
    dp = ((dev_get_drvdata(((dev) as *const device))) as *mut dp_display_private);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_pm_complete\0".as_ptr()) as *const u8), (4343 as i32), (8 as i32), (4369 as i32), (3235823343 as u32));
    mutex_lock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    dp_display_set_mst_state((((((&raw mut (*(dp)).dp_display)) as *mut dp_display)) as *mut core::ffi::c_void), (0 as u32));
    if ((((((*(dp)).state) & ((((8 as i32)) as u32)))) != 0) && ((!(((((*(dp)).state) & ((((64 as i32)) as u32)))) != 0)))) {
        (((*((*(dp)).aux)).abort).unwrap_unchecked())((*(dp)).aux, ((0 as i32)) != 0);
        (((*((*(dp)).ctrl)).abort).unwrap_unchecked())((*(dp)).ctrl, ((0 as i32)) != 0);
    }
    {
        { let __lp = ((&raw mut (*(dp)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((128 as i32)))) as u32))); *__lp = __nv; __nv };
        {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_SUSPENDED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove DP_STATE_SUSPENDED\0".as_ptr()) as *mut u8), (*(dp)).state, dp_display_state_name((*(dp)).state));
                    } else {
                        (0 as i32);
                    }
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_pm_complete\0".as_ptr()) as *const u8), (4361 as i32), (8 as i32), (*(dp)).state, (3235823343 as u32));
        }
    }
    mutex_unlock((((&raw mut (*(dp)).session_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_pm_complete\0".as_ptr()) as *const u8), (4363 as i32), (8 as i32), (8738 as i32), (*(dp)).state, (3235823343 as u32));
}

// source line 4366
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_ipc_log_context() -> *mut core::ffi::c_void {
    if ((!((*((((&raw mut (g_dp_display))) as *mut *mut dp_display)).wrapping_offset(((0 as i32)) as isize))).is_null()) && (!((*((*((((&raw mut (g_dp_display))) as *mut *mut dp_display)).wrapping_offset(((0 as i32)) as isize)))).dp_ipc_log).is_null())) {
        return (*((*((((&raw mut (g_dp_display))) as *mut *mut dp_display)).wrapping_offset(((0 as i32)) as isize)))).dp_ipc_log;
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 4389
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
pub unsafe extern "C" fn dp_display_register() {
    dp_pll_drv_register();
    __platform_driver_register((((&raw mut (dp_display_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"msm_drm\0".as_ptr()) as *const u8));
}

// source line 4395
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
pub unsafe extern "C" fn dp_display_unregister() {
    platform_driver_unregister((((&raw mut (dp_display_driver))) as *mut platform_driver));
    dp_pll_drv_unregister();
}

