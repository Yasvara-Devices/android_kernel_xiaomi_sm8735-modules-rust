// ===========================================================================
// LAYER 1: Module Core Logic — dp_mst_drm
// Source: qcom/opensource/display-drivers/msm/dp/dp_mst_drm.c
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
    pub static dp_mst_bridge_state_funcs: drm_private_state_funcs = unsafe { { let mut __init: drm_private_state_funcs = core::mem::zeroed();
__init.atomic_create_state = Some(dp_mst_create_bridge_state);
__init.atomic_duplicate_state = Some(dp_mst_duplicate_bridge_state);
__init.atomic_destroy_state = Some(dp_mst_destroy_bridge_state);
__init } };
    pub static drm_dp_mst_fw_helper_ops: dp_drm_mst_fw_helper_ops = unsafe { { let mut __init: dp_drm_mst_fw_helper_ops = core::mem::zeroed();
__init.calc_pbn_mode = Some(dp_mst_calc_pbn_mode);
__init.find_vcpi_slots = Some(dp_mst_find_vcpi_slots);
__init.atomic_find_time_slots = Some(drm_dp_atomic_find_time_slots);
__init.update_payload_part1 = Some(drm_dp_add_payload_part1);
__init.check_act_status = Some(drm_dp_check_act_status);
__init.update_payload_part2 = Some(drm_dp_add_payload_part2);
__init.detect_port_ctx = Some(dp_mst_detect_port);
__init.get_edid = Some(drm_dp_mst_get_edid);
__init.topology_mgr_set_mst = Some(drm_dp_mst_topology_mgr_set_mst);
__init.get_vcpi_info = Some(_dp_mst_get_vcpi_info);
__init.atomic_release_time_slots = Some(drm_dp_atomic_release_time_slots);
__init.reset_vcpi_slots = Some(drm_dp_remove_payload_part1);
__init } };
    pub static dp_mst_bridge_ops: drm_bridge_funcs = unsafe { { let mut __init: drm_bridge_funcs = core::mem::zeroed();
__init.attach = Some(dp_mst_bridge_attach);
__init.mode_fixup = Some(dp_mst_bridge_mode_fixup);
__init.atomic_pre_enable = Some(dp_mst_bridge_pre_enable);
__init.atomic_enable = Some(dp_mst_bridge_enable);
__init.atomic_disable = Some(dp_mst_bridge_disable);
__init.atomic_post_disable = Some(dp_mst_bridge_post_disable);
__init.atomic_create_state = Some(drm_atomic_helper_bridge_create_state);
__init.atomic_duplicate_state = Some(drm_atomic_helper_bridge_duplicate_state);
__init.atomic_destroy_state = Some(drm_atomic_helper_bridge_destroy_state);
__init.mode_set = Some(dp_mst_bridge_mode_set);
__init } };
    pub static dp_mst_display_cbs: dp_mst_drm_cbs = unsafe { { let mut __init: dp_mst_drm_cbs = core::mem::zeroed();
__init.hpd = Some(dp_mst_display_hpd);
__init.hpd_irq = Some(dp_mst_display_hpd_irq);
__init.set_drv_state = Some(dp_mst_set_state);
__init.set_mgr_state = Some(dp_mst_display_set_mgr_state);
__init.set_mst_mode_params = Some(dp_mst_display_set_mst_mode_params);
__init } };
    pub static dp_mst_drm_cbs: drm_dp_mst_topology_cbs = unsafe { { let mut __init: drm_dp_mst_topology_cbs = core::mem::zeroed();
__init.add_connector = Some(dp_mst_add_connector);
__init } };
    pub static dp_mst_fixed_drm_cbs: drm_dp_mst_topology_cbs = unsafe { { let mut __init: drm_dp_mst_topology_cbs = core::mem::zeroed();
__init.add_connector = Some(dp_mst_add_fixed_connector);
__init } };
}
use __globals::dp_mst_bridge_state_funcs;
use __globals::drm_dp_mst_fw_helper_ops;
use __globals::dp_mst_bridge_ops;
use __globals::dp_mst_display_cbs;
use __globals::dp_mst_drm_cbs;
use __globals::dp_mst_fixed_drm_cbs;

// source line 195
unsafe extern "C" fn dp_mst_duplicate_bridge_state(mut obj: *mut drm_private_obj) -> *mut drm_private_state {
    let mut state: *mut dp_mst_bridge_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_bridge_state);
    state = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmemdup_noprof((((*(obj)).state) as *const core::ffi::c_void), (40u64), (3264 as u32));
    {
    }
} else {
    _res = kmemdup_noprof((((*(obj)).state) as *const core::ffi::c_void), (40u64), (3264 as u32));
}
_res } }) as *mut dp_mst_bridge_state);
    if (!(!(state).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_private_state);
    }
    __drm_atomic_helper_private_obj_duplicate_state(obj, (((&raw mut (*(state)).base)) as *mut drm_private_state));
    return (((&raw mut (*(state)).base)) as *mut drm_private_state);
}

// source line 209
unsafe extern "C" fn dp_mst_destroy_bridge_state(mut obj: *mut drm_private_obj, mut state: *mut drm_private_state) {
    let mut priv_state: *mut dp_mst_bridge_state = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_mst_bridge_state) };
    kfree(((priv_state) as *const core::ffi::c_void));
}

// source line 219
unsafe extern "C" fn dp_mst_create_bridge_state(mut obj: *mut drm_private_obj) -> *mut drm_private_state {
    let mut state: *mut dp_mst_bridge_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_bridge_state);
    state = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dp_mst_bridge_state);
    if (!(!(state).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut drm_private_state);
    }
    __drm_atomic_helper_private_obj_create_state(obj, (((&raw mut (*(state)).base)) as *mut drm_private_state));
    return (((&raw mut (*(state)).base)) as *mut drm_private_state);
}

// source line 238
unsafe extern "C" fn dp_mst_get_bridge_atomic_state(mut state: *mut drm_atomic_commit, mut bridge: *mut dp_mst_bridge) -> *mut dp_mst_bridge_state {
    let mut dev: *mut drm_device = ((*(bridge)).base).dev;
    { let mut __ret_warn_on: i32 = (((!((!((!(drm_modeset_is_locked((((&raw mut ((*(dev)).mode_config).connection_mutex)) as *mut drm_modeset_lock))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c0_dp_mst_drm_1();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    return { {
}
(((((((drm_atomic_get_private_obj_state(state, (((&raw mut (*(bridge)).obj)) as *mut drm_private_obj))) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_mst_bridge_state) };
}

// source line 249
unsafe extern "C" fn dp_mst_detect_port(mut connector: *mut drm_connector, mut ctx: *mut drm_modeset_acquire_ctx, mut mgr: *mut drm_dp_mst_topology_mgr, mut port: *mut drm_dp_mst_port) -> i32 {
    let mut mst: *mut dp_mst_private = { {
}
(((((((mgr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_mst_private) };
    let mut status: i32 = (2 as i32);
    if (*(mst)).mst_session_state {
        status = drm_dp_mst_detect_port(connector, ctx, mgr, port);
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst port status: %d, session state: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, status, (((*(mst)).mst_session_state) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst port status: %d, session state: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, status, (((*(mst)).mst_session_state) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    return status;
}

// source line 267
unsafe extern "C" fn _dp_mst_get_vcpi_info(mut mgr: *mut drm_dp_mst_topology_mgr, mut vcpi: i32, mut start_slot: *mut i32, mut num_slots: *mut i32) {
    let mut state: *mut drm_dp_mst_topology_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_dp_mst_topology_state);
    let mut payload: *mut drm_dp_mst_atomic_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_dp_mst_atomic_payload);
    (*(start_slot)) = (0 as i32);
    (*(num_slots)) = (0 as i32);
    state = to_drm_dp_mst_topology_state(((*(mgr)).base).state);
    {
        payload = { {
}
((((((((*((((&raw mut (*(state)).payloads)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_dp_mst_atomic_payload) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_dp_mst_atomic_payload = { {
}
(((((((((*(payload)).next).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_dp_mst_atomic_payload) }; payload = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(payload)).next)) as *mut list_head)) as *const list_head), (((((&raw mut (*(state)).payloads)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(payload)).vcpi) as i32)) == (vcpi)) {
                (*(start_slot)) = (((*(payload)).vc_start_slot) as i32);
                (*(num_slots)) = (*(payload)).time_slots;
                break '__kf_loop_1;
            }
        }
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d]vcpi_info. vcpi:%d, start_slot:%d, num_slots:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, vcpi, (*(start_slot)), (*(num_slots)));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]vcpi_info. vcpi:%d, start_slot:%d, num_slots:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, vcpi, (*(start_slot)), (*(num_slots))) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]vcpi_info. vcpi:%d, start_slot:%d, num_slots:%d\n\0".as_ptr()) as *const u8), ((b"_dp_mst_get_vcpi_info\0".as_ptr()) as *const u8), (*(get_current())).pid, vcpi, (*(start_slot)), (*(num_slots))) };
            }
        }
    }
}

// source line 317
unsafe extern "C" fn dp_mst_find_vcpi_slots(mut mgr: *mut drm_dp_mst_topology_mgr, mut pbn: i32) -> i32 {
    let mut num_slots: i32 = 0 as i32;
    let mut state: *mut drm_dp_mst_topology_state = to_drm_dp_mst_topology_state(((*(mgr)).base).state);
    num_slots = (({ let __a: u32 = ((((((pbn) as u32)).wrapping_add(((((*(state)).pbn_div).full) >> (((12 as i32)) as u32))))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = ((((*(state)).pbn_div).full) >> (((12 as i32)) as u32)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
    if ((num_slots) > ((63 as i32))) {
        return ((28 as i32)).wrapping_neg();
    }
    return num_slots;
}

// source line 336
unsafe extern "C" fn dp_mst_calc_pbn_mode(mut dp_mode: *mut dp_display_mode) -> i32 {
    let mut pbn: i32 = 0 as i32;
    let mut bpp: i32 = 0 as i32;
    let mut dsc_en: bool = false;
    let mut pbn_fp: i64 = 0 as i64;
    let mut pinfo: *mut dp_panel_info = (((&raw mut (*(dp_mode)).timing)) as *mut dp_panel_info);
    dsc_en = ((*(pinfo)).comp_info).enabled;
    bpp = (((if (((dsc_en) as i32)) != 0 { ((((((((((*(pinfo)).comp_info).dsc_info).config).bits_per_pixel) as i32)) >> (((4 as i32)) as u32))) as u32) } else { (*(pinfo)).bpp })) as i32);
    pbn = drm_dp_calc_pbn_mode((((*(pinfo)).pixel_clk_khz) as i32), ((bpp) << (((4 as i32)) as u32)));
    pbn_fp = drm_fixp_from_fraction(((pbn) as i64), (((1 as i32)) as i64));
    (*(pinfo)).pbn_no_overhead = ((pbn) as u32);
    if dsc_en {
        pbn_fp = drm_fixp_mul(pbn_fp, (*(dp_mode)).dsc_overhead_fp);
    }
    if ((*(dp_mode)).fec_overhead_fp) != 0 {
        pbn_fp = drm_fixp_mul(pbn_fp, (*(dp_mode)).fec_overhead_fp);
    }
    pbn = drm_fixp2int(pbn_fp);
    (*(pinfo)).pbn = ((pbn) as u32);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]pbn before overhead:%d pbn final:%d, bpp:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(pinfo)).pbn_no_overhead, pbn, bpp);
        } else {
            (0 as i32);
        }
    }
    return pbn;
}

// source line 420
unsafe extern "C" fn dp_mst_bridge_attach(mut dp_bridge: *mut drm_bridge, mut encoder: *mut drm_encoder, mut flags: u32) -> i32 {
    let mut bridge: *mut dp_mst_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_bridge);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]enter\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_bridge_attach\0".as_ptr()) as *const u8), (427 as i32), (8 as i32), (4369 as i32), (3235823343 as u32));
    if (!(!(dp_bridge).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid params\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_attach\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    bridge = { {
}
(((((((dp_bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_mst_bridge) };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst bridge [%d] attached\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst bridge [%d] attached\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id);
            } else {
                (0 as i32);
            }
        }
    }
    return (0 as i32);
}

// source line 441
unsafe extern "C" fn dp_mst_bridge_mode_fixup(mut drm_bridge: *mut drm_bridge, mut mode: *const drm_display_mode, mut adjusted_mode: *mut drm_display_mode) -> bool {
    let mut ret: bool = false;
    let mut dp_mode: dp_display_mode = core::mem::zeroed::<dp_display_mode>();
    let mut bridge: *mut dp_mst_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_bridge);
    let mut dp: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut bridge_state: *mut dp_mst_bridge_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_bridge_state);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        ret = ((1 as i32)) != 0;
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]enter\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
        if (((((!(!(drm_bridge).is_null()))) || ((!(!(mode).is_null()))))) || ((!(!(adjusted_mode).is_null())))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid params\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_mode_fixup\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            ret = ((0 as i32)) != 0;
            break '__lbl_end;
        }
        bridge = { {
}
(((((((drm_bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_mst_bridge) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_bridge_mode_fixup\0".as_ptr()) as *const u8), (461 as i32), (8 as i32), (4369 as i32), (if !((*(bridge)).connector).is_null() { ((*((*(bridge)).connector)).base).id } else { (0 as u32) }), (3235823343 as u32));
        crtc_state = { {
}
(((((((mode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc_state) };
        bridge_state = dp_mst_get_bridge_atomic_state((*(crtc_state)).state, bridge);
        if __kforge_is_err(((bridge_state) as *const core::ffi::c_void)) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]invalid bridge state\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid bridge state\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_mode_fixup\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            ret = ((0 as i32)) != 0;
            break '__lbl_end;
        }
        if (!(!((*(bridge_state)).dp_panel).is_null())) {
            {
                {
                    ipc_logging_context__2 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]Invalid dp_panel\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid dp_panel\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_mode_fixup\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            ret = ((0 as i32)) != 0;
            break '__lbl_end;
        }
        dp = (*(bridge)).display;
        (((*(dp)).convert_to_dp_mode).unwrap_unchecked())(dp, (*(bridge_state)).dp_panel, mode, (((&raw mut (dp_mode))) as *mut dp_display_mode));
        (((*(dp)).clear_reservation).unwrap_unchecked())(dp, (((*(bridge_state)).dp_panel) as *mut dp_panel));
        convert_to_drm_mode((((((&raw mut (dp_mode))) as *mut dp_display_mode)) as *const dp_display_mode), adjusted_mode);
        {
            {
                ipc_logging_context__3 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__3, ((b"[d][%-4d]mst bridge [%d] mode:%s fixup\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, (((&raw const (*(mode)).name)) as *const u8));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst bridge [%d] mode:%s fixup\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, (((&raw const (*(mode)).name)) as *const u8));
                } else {
                    (0 as i32);
                }
            }
        }
    } // label: end
    return ret;
    false
}

// source line 489
unsafe extern "C" fn _dp_mst_compute_config(mut state: *mut drm_atomic_commit, mut mst: *mut dp_mst_private, mut connector: *mut drm_connector, mut mode: *mut dp_display_mode) -> i32 {
    let mut slots: i32 = 0 as i32;
    let mut pbn: i32 = 0 as i32;
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut rc: i32 = 0 as i32;
    let mut mst_state: *mut drm_dp_mst_topology_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_dp_mst_topology_state);
    let mut pbn_div: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        slots = (0 as i32);
        c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        rc = (0 as i32);
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]enter\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_dp_mst_compute_config\0".as_ptr()) as *const u8), (504 as i32), (8 as i32), (4369 as i32), ((*(connector)).base).id, (3235823343 as u32));
        pbn = (((*((*(mst)).mst_fw_cbs)).calc_pbn_mode).unwrap_unchecked())(mode);
        mst_state = to_drm_dp_mst_topology_state((((*(mst)).mst_mgr).base).state);
        if (!((((((*(mst_state)).pbn_div).full) >> (((12 as i32)) as u32))) != 0)) {
            pbn_div = (((*((*(mst)).dp_display)).get_mst_pbn_div).unwrap_unchecked())((*(mst)).dp_display);
            ((*(mst_state)).pbn_div).full = ((((pbn_div) << (((12 as i32)) as u32))) as u32);
        }
        rc = (((*((*(mst)).mst_fw_cbs)).atomic_find_time_slots).unwrap_unchecked())(state, (((&raw mut (*(mst)).mst_mgr)) as *mut drm_dp_mst_topology_mgr), (((*(c_conn)).mst_port) as *mut drm_dp_mst_port), pbn);
        if ((rc) < ((0 as i32))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]conn:%d failed to find vcpi slots. pbn:%d, rc:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, pbn, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]conn:%d failed to find vcpi slots. pbn:%d, rc:%d\n\0".as_ptr()) as *const u8), ((b"_dp_mst_compute_config\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, pbn, rc) };
            }
            break '__lbl_end;
        }
        slots = rc;
        rc = drm_dp_mst_atomic_check(state);
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]conn:%d mst atomic check failed: rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]conn:%d mst atomic check failed: rc=%d\n\0".as_ptr()) as *const u8), ((b"_dp_mst_compute_config\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, rc) };
            }
            slots = (0 as i32);
            break '__lbl_end;
        }
    } // label: end
    {
        {
            ipc_logging_context__2 = get_ipc_log_context();
            ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]conn:%d pbn:%d slots:%d rc:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, pbn, slots, rc);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]conn:%d pbn:%d slots:%d rc:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, pbn, slots, rc);
            } else {
                (0 as i32);
            }
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_dp_mst_compute_config\0".as_ptr()) as *const u8), (549 as i32), (8 as i32), (8738 as i32), ((*(connector)).base).id, pbn, slots, rc, (3235823343 as u32));
    return (if ((rc) < ((0 as i32))) { rc } else { slots });
    0 as i32
}

// source line 554
unsafe extern "C" fn _dp_mst_update_timeslots(mut mst: *mut dp_mst_private, mut mst_bridge: *mut dp_mst_bridge, mut port: *mut drm_dp_mst_port) {
    let mut i: i32 = 0 as i32;
    let mut dp_bridge: *mut dp_mst_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_bridge);
    let mut mst_state: *mut drm_dp_mst_topology_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_dp_mst_topology_state);
    let mut payload: *mut drm_dp_mst_atomic_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_dp_mst_atomic_payload);
    let mut prev_start: i32 = (0 as i32);
    let mut prev_slots: i32 = (0 as i32);
    mst_state = to_drm_dp_mst_topology_state((((*(mst)).mst_mgr).base).state);
    payload = drm_atomic_get_mst_payload_state(mst_state, port);
    if (!(!(payload).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]mst bridge [%d] update_timeslots failed, null payload\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(mst_bridge)).id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]mst bridge [%d] update_timeslots failed, null payload\n\0".as_ptr()) as *const u8), ((b"_dp_mst_update_timeslots\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(mst_bridge)).id) };
        }
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            dp_bridge = (((((((&raw mut (*(mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset((i) as isize))) as *mut dp_mst_bridge);
            if ((mst_bridge) == (dp_bridge)) {
                if (((((*(payload)).vc_start_slot) as i32)) < ((0 as i32))) {
                    prev_start = (*(dp_bridge)).start_slot;
                    prev_slots = (*(dp_bridge)).num_slots;
                    (*(dp_bridge)).pbn = (0 as i32);
                    (*(dp_bridge)).start_slot = (1 as i32);
                    (*(dp_bridge)).num_slots = (0 as i32);
                    (*(dp_bridge)).vcpi = (0 as i32);
                } else {
                    (*(dp_bridge)).pbn = (*(payload)).pbn;
                    (*(dp_bridge)).start_slot = (((*(payload)).vc_start_slot) as i32);
                    (*(dp_bridge)).num_slots = (*(payload)).time_slots;
                    (*(dp_bridge)).vcpi = (((*(payload)).vcpi) as i32);
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_2; }
            dp_bridge = (((((((&raw mut (*(mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset((i) as isize))) as *mut dp_mst_bridge);
            if (((((((*(payload)).vc_start_slot) as i32)) < ((0 as i32)))) && ((((*(dp_bridge)).start_slot) > (prev_start)))) {
                { let __lp = ((&raw mut (*(dp_bridge)).start_slot)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_sub(prev_slots); *__lp = __nv; __nv };
            }
            (((*((*(mst)).dp_display)).set_stream_info).unwrap_unchecked())((*(mst)).dp_display, (*(dp_bridge)).dp_panel, (*(dp_bridge)).id, (((*(dp_bridge)).start_slot) as u32), (((*(dp_bridge)).num_slots) as u32), (((*(dp_bridge)).pbn) as u32), (*(dp_bridge)).vcpi);
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[i][%-4d]conn:%d vcpi:%d start_slot:%d num_slots:%d, pbn:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if !((*(dp_bridge)).connector).is_null() { ((*((*(dp_bridge)).connector)).base).id } else { (0 as u32) }), (*(dp_bridge)).vcpi, (*(dp_bridge)).start_slot, (*(dp_bridge)).num_slots, (*(dp_bridge)).pbn);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]conn:%d vcpi:%d start_slot:%d num_slots:%d, pbn:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if !((*(dp_bridge)).connector).is_null() { ((*((*(dp_bridge)).connector)).base).id } else { (0 as u32) }), (*(dp_bridge)).vcpi, (*(dp_bridge)).start_slot, (*(dp_bridge)).num_slots, (*(dp_bridge)).pbn) };
                    } else {
                        { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]conn:%d vcpi:%d start_slot:%d num_slots:%d, pbn:%d\n\0".as_ptr()) as *const u8), ((b"_dp_mst_update_timeslots\0".as_ptr()) as *const u8), (*(get_current())).pid, (if !((*(dp_bridge)).connector).is_null() { ((*((*(dp_bridge)).connector)).base).id } else { (0 as u32) }), (*(dp_bridge)).vcpi, (*(dp_bridge)).start_slot, (*(dp_bridge)).num_slots, (*(dp_bridge)).pbn) };
                    }
                }
            }
        }
    }
}

// source line 648
unsafe extern "C" fn _dp_mst_update_single_timeslot(mut mst: *mut dp_mst_private, mut mst_bridge: *mut dp_mst_bridge) {
    let mut pbn: i32 = (0 as i32);
    let mut start_slot: i32 = (0 as i32);
    let mut num_slots: i32 = (0 as i32);
    if (((*(mst)).state) == ((((1 as i32)) as u32))) {
        if ((*(mst_bridge)).vcpi) != 0 {
            (((*((*(mst)).mst_fw_cbs)).get_vcpi_info).unwrap_unchecked())((((&raw mut (*(mst)).mst_mgr)) as *mut drm_dp_mst_topology_mgr), (*(mst_bridge)).vcpi, (((&raw mut (start_slot))) as *mut i32), (((&raw mut (num_slots))) as *mut i32));
            pbn = (*(mst_bridge)).pbn;
        }
        (*(mst_bridge)).num_slots = num_slots;
        (((*((*(mst)).dp_display)).set_stream_info).unwrap_unchecked())((*(mst)).dp_display, (*(mst_bridge)).dp_panel, (*(mst_bridge)).id, ((start_slot) as u32), ((num_slots) as u32), ((pbn) as u32), (*(mst_bridge)).vcpi);
    }
}

// source line 670
unsafe extern "C" fn _dp_mst_bridge_pre_enable_part1(mut dp_bridge: *mut dp_mst_bridge) -> i32 {
    let mut dp_display: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut mst: *mut dp_mst_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_private);
    let mut port: *mut drm_dp_mst_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_dp_mst_port);
    let mut mst_state: *mut drm_dp_mst_topology_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_dp_mst_topology_state);
    let mut payload: *mut drm_dp_mst_atomic_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_dp_mst_atomic_payload);
    let mut ret: bool = false;
    let mut pbn: i32 = 0 as i32;
    let mut slots: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        dp_display = (*(dp_bridge)).display;
        c_conn = { {
}
((((((((*(dp_bridge)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        mst = (((*(dp_display)).dp_mst_prv_info) as *mut dp_mst_private);
        port = (((*(c_conn)).mst_port) as *mut drm_dp_mst_port);
        rc = (0 as i32);
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]enter\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_dp_mst_bridge_pre_enable_part1\0".as_ptr()) as *const u8), (686 as i32), (8 as i32), (4369 as i32), (if !((*(dp_bridge)).connector).is_null() { ((*((*(dp_bridge)).connector)).base).id } else { (0 as u32) }), (3235823343 as u32));
        if (((*(mst)).state) == ((((1 as i32)) as u32))) {
            (((*(dp_display)).wakeup_phy_layer).unwrap_unchecked())(dp_display, ((1 as i32)) != 0);
            drm_dp_send_power_updown_phy((((&raw mut (*(mst)).mst_mgr)) as *mut drm_dp_mst_topology_mgr), port, ((1 as i32)) != 0);
            (((*(dp_display)).wakeup_phy_layer).unwrap_unchecked())(dp_display, ((0 as i32)) != 0);
            _dp_mst_update_single_timeslot(mst, dp_bridge);
            return rc;
        }
        pbn = (((*((*(mst)).mst_fw_cbs)).calc_pbn_mode).unwrap_unchecked())((((&raw mut (*(dp_bridge)).dp_mode)) as *mut dp_display_mode));
        slots = (((*((*(mst)).mst_fw_cbs)).find_vcpi_slots).unwrap_unchecked())((((&raw mut (*(mst)).mst_mgr)) as *mut drm_dp_mst_topology_mgr), pbn);
        {
            {
                ipc_logging_context = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[i][%-4d]conn:%d pbn:%d, slots:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if !((*(dp_bridge)).connector).is_null() { ((*((*(dp_bridge)).connector)).base).id } else { (0 as u32) }), pbn, slots);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]conn:%d pbn:%d, slots:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if !((*(dp_bridge)).connector).is_null() { ((*((*(dp_bridge)).connector)).base).id } else { (0 as u32) }), pbn, slots) };
                } else {
                    { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]conn:%d pbn:%d, slots:%d\n\0".as_ptr()) as *const u8), ((b"_dp_mst_bridge_pre_enable_part1\0".as_ptr()) as *const u8), (*(get_current())).pid, (if !((*(dp_bridge)).connector).is_null() { ((*((*(dp_bridge)).connector)).base).id } else { (0 as u32) }), pbn, slots) };
                }
            }
        }
        ret = ((0 as i32)) != 0;
        mst_state = to_drm_dp_mst_topology_state((((*(mst)).mst_mgr).base).state);
        payload = drm_atomic_get_mst_payload_state(mst_state, port);
        if (((!(!(payload).is_null()))) || ((((*(payload)).time_slots) <= ((0 as i32))))) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]time slots not allocated for conn:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if !((*(dp_bridge)).connector).is_null() { ((*((*(dp_bridge)).connector)).base).id } else { (0 as u32) }));
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]time slots not allocated for conn:%d\n\0".as_ptr()) as *const u8), ((b"_dp_mst_bridge_pre_enable_part1\0".as_ptr()) as *const u8), (*(get_current())).pid, (if !((*(dp_bridge)).connector).is_null() { ((*((*(dp_bridge)).connector)).base).id } else { (0 as u32) })) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        drm_dp_mst_update_slots(mst_state, (((1 as i32)) as u8));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
                rc = (((*((*(mst)).mst_fw_cbs)).update_payload_part1).unwrap_unchecked())((((&raw mut (*(mst)).mst_mgr)) as *mut drm_dp_mst_topology_mgr), mst_state, payload);
                if (((rc) != 0) && (((i) != ((2 as i32))))) {
                    {
                        {
                            ipc_logging_context__2 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__2, ((b"[w][%-4d]payload allocation failure for conn:%d, retries:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if !((*(dp_bridge)).connector).is_null() { ((*((*(dp_bridge)).connector)).base).id } else { (0 as u32) }), ((i).wrapping_add((1 as i32))));
                        }
                        { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]payload allocation failure for conn:%d, retries:%d\n\0".as_ptr()) as *const u8), ((b"_dp_mst_bridge_pre_enable_part1\0".as_ptr()) as *const u8), (*(get_current())).pid, (if !((*(dp_bridge)).connector).is_null() { ((*((*(dp_bridge)).connector)).base).id } else { (0 as u32) }), ((i).wrapping_add((1 as i32)))) };
                    }
                    msleep((((100 as i32)) as u32));
                } else {
                    break '__kf_loop_1;
                }
            }
        }
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__3 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]payload allocation failure for conn:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if !((*(dp_bridge)).connector).is_null() { ((*((*(dp_bridge)).connector)).base).id } else { (0 as u32) }));
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]payload allocation failure for conn:%d\n\0".as_ptr()) as *const u8), ((b"_dp_mst_bridge_pre_enable_part1\0".as_ptr()) as *const u8), (*(get_current())).pid, (if !((*(dp_bridge)).connector).is_null() { ((*((*(dp_bridge)).connector)).base).id } else { (0 as u32) })) };
            }
            break '__lbl_end;
        }
        _dp_mst_update_timeslots(mst, dp_bridge, port);
    } // label: end
    return rc;
    0 as i32
}

// source line 749
unsafe extern "C" fn _dp_mst_bridge_pre_enable_part2(mut dp_bridge: *mut dp_mst_bridge) {
    let mut dp_display: *mut dp_display = (*(dp_bridge)).display;
    let mut mst: *mut dp_mst_private = (((*(dp_display)).dp_mst_prv_info) as *mut dp_mst_private);
    let mut c_conn: *mut sde_connector = { {
}
((((((((*(dp_bridge)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    let mut port: *mut drm_dp_mst_port = (((*(c_conn)).mst_port) as *mut drm_dp_mst_port);
    let mut mst_state: *mut drm_dp_mst_topology_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_dp_mst_topology_state);
    let mut payload: *mut drm_dp_mst_atomic_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_dp_mst_atomic_payload);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]enter\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_dp_mst_bridge_pre_enable_part2\0".as_ptr()) as *const u8), (761 as i32), (8 as i32), (4369 as i32), (if !((*(dp_bridge)).connector).is_null() { ((*((*(dp_bridge)).connector)).base).id } else { (0 as u32) }), (3235823343 as u32));
    if (((*(mst)).state) == ((((1 as i32)) as u32))) {
        return;
    }
    (((*((*(mst)).mst_fw_cbs)).check_act_status).unwrap_unchecked())((((&raw mut (*(mst)).mst_mgr)) as *mut drm_dp_mst_topology_mgr));
    mst_state = to_drm_dp_mst_topology_state((((*(mst)).mst_mgr).base).state);
    payload = drm_atomic_get_mst_payload_state(mst_state, port);
    if (!(!(payload).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]mst bridge [%d] _pre enable part-2 failed, null payload\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_bridge)).id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]mst bridge [%d] _pre enable part-2 failed, null payload\n\0".as_ptr()) as *const u8), ((b"_dp_mst_bridge_pre_enable_part2\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_bridge)).id) };
        }
        return;
    }
    if (!(!((*(payload)).port).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]mst bridge [%d] _pre enable part-2 failed, null port\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_bridge)).id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]mst bridge [%d] _pre enable part-2 failed, null port\n\0".as_ptr()) as *const u8), ((b"_dp_mst_bridge_pre_enable_part2\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_bridge)).id) };
        }
        return;
    }
    if (!(!((*((*(payload)).port)).connector).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]mst bridge [%d] _pre enable part-2 failed, null connector\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_bridge)).id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]mst bridge [%d] _pre enable part-2 failed, null connector\n\0".as_ptr()) as *const u8), ((b"_dp_mst_bridge_pre_enable_part2\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_bridge)).id) };
        }
        return;
    }
    if (((((*(payload)).vc_start_slot) as i32)) == (((1 as i32)).wrapping_neg())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]mst bridge [%d] _pre enable part-2 failed, payload alloc part 1 failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_bridge)).id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]mst bridge [%d] _pre enable part-2 failed, payload alloc part 1 failed\n\0".as_ptr()) as *const u8), ((b"_dp_mst_bridge_pre_enable_part2\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_bridge)).id) };
        }
        return;
    }
    (((*((*(mst)).mst_fw_cbs)).update_payload_part2).unwrap_unchecked())((((&raw mut (*(mst)).mst_mgr)) as *mut drm_dp_mst_topology_mgr), payload);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst bridge [%d] _pre enable part-2 complete\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_bridge)).id);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst bridge [%d] _pre enable part-2 complete\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_bridge)).id);
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 807
unsafe extern "C" fn _dp_mst_bridge_pre_disable_part1(mut dp_bridge: *mut dp_mst_bridge) {
    let mut dp_display: *mut dp_display = (*(dp_bridge)).display;
    let mut c_conn: *mut sde_connector = { {
}
((((((((*(dp_bridge)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    let mut mst: *mut dp_mst_private = (((*(dp_display)).dp_mst_prv_info) as *mut dp_mst_private);
    let mut port: *mut drm_dp_mst_port = (((*(c_conn)).mst_port) as *mut drm_dp_mst_port);
    let mut mst_state: *mut drm_dp_mst_topology_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_dp_mst_topology_state);
    let mut payload: *mut drm_dp_mst_atomic_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_dp_mst_atomic_payload);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]enter\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_dp_mst_bridge_pre_disable_part1\0".as_ptr()) as *const u8), (819 as i32), (8 as i32), (4369 as i32), (if !((*(dp_bridge)).connector).is_null() { ((*((*(dp_bridge)).connector)).base).id } else { (0 as u32) }), (3235823343 as u32));
    if (((*(mst)).state) == ((((1 as i32)) as u32))) {
        _dp_mst_update_single_timeslot(mst, dp_bridge);
        return;
    }
    mst_state = to_drm_dp_mst_topology_state((((*(mst)).mst_mgr).base).state);
    payload = drm_atomic_get_mst_payload_state(mst_state, port);
    if (!(!(payload).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]mst bridge [%d] _pre disable part-1 failed, null payload\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_bridge)).id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]mst bridge [%d] _pre disable part-1 failed, null payload\n\0".as_ptr()) as *const u8), ((b"_dp_mst_bridge_pre_disable_part1\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_bridge)).id) };
        }
        return;
    }
    (((*((*(mst)).mst_fw_cbs)).reset_vcpi_slots).unwrap_unchecked())((((&raw mut (*(mst)).mst_mgr)) as *mut drm_dp_mst_topology_mgr), mst_state, payload);
    _dp_mst_update_timeslots(mst, dp_bridge, port);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst bridge [%d] _pre disable part-1 complete\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_bridge)).id);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst bridge [%d] _pre disable part-1 complete\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_bridge)).id);
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 853
unsafe extern "C" fn _dp_mst_bridge_pre_disable_part2(mut dp_bridge: *mut dp_mst_bridge) {
    let mut dp_display: *mut dp_display = (*(dp_bridge)).display;
    let mut mst: *mut dp_mst_private = (((*(dp_display)).dp_mst_prv_info) as *mut dp_mst_private);
    let mut c_conn: *mut sde_connector = { {
}
((((((((*(dp_bridge)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    let mut port: *mut drm_dp_mst_port = (((*(c_conn)).mst_port) as *mut drm_dp_mst_port);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]enter\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_dp_mst_bridge_pre_disable_part2\0".as_ptr()) as *const u8), (862 as i32), (8 as i32), (4369 as i32), (if !((*(dp_bridge)).connector).is_null() { ((*((*(dp_bridge)).connector)).base).id } else { (0 as u32) }), (3235823343 as u32));
    if (((*(mst)).state) == ((((1 as i32)) as u32))) {
        (((*(dp_display)).wakeup_phy_layer).unwrap_unchecked())(dp_display, ((1 as i32)) != 0);
        drm_dp_send_power_updown_phy((((&raw mut (*(mst)).mst_mgr)) as *mut drm_dp_mst_topology_mgr), port, ((0 as i32)) != 0);
        (((*(dp_display)).wakeup_phy_layer).unwrap_unchecked())(dp_display, ((0 as i32)) != 0);
        return;
    }
    (((*((*(mst)).mst_fw_cbs)).check_act_status).unwrap_unchecked())((((&raw mut (*(mst)).mst_mgr)) as *mut drm_dp_mst_topology_mgr));
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst bridge [%d] _pre disable part-2 complete\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_bridge)).id);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst bridge [%d] _pre disable part-2 complete\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_bridge)).id);
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 887
unsafe extern "C" fn dp_mst_bridge_pre_enable(mut drm_bridge: *mut drm_bridge, mut state: *mut drm_atomic_commit) {
    let mut rc: i32 = 0 as i32;
    let mut bridge: *mut dp_mst_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_bridge);
    let mut dp: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut mst: *mut dp_mst_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_private);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__6: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        if (!(!(drm_bridge).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid params\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_pre_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return;
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]enter\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
        bridge = { {
}
(((((((drm_bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_mst_bridge) };
        dp = (*(bridge)).display;
        if (!(!((*(bridge)).connector).is_null())) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_pre_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return;
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_bridge_pre_enable\0".as_ptr()) as *const u8), (910 as i32), (8 as i32), (4369 as i32), (if !((*(bridge)).connector).is_null() { ((*((*(bridge)).connector)).base).id } else { (0 as u32) }), (3235823343 as u32));
        mst = (((*(dp)).dp_mst_prv_info) as *mut dp_mst_private);
        mutex_lock((((&raw mut (*(mst)).mst_lock)) as *mut mutex));
        rc = (((*(dp)).set_mode).unwrap_unchecked())(dp, (*(bridge)).dp_panel, (((&raw mut (*(bridge)).dp_mode)) as *mut dp_display_mode));
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__2 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d][%d] failed to perform a mode set, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%d] failed to perform a mode set, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_pre_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc) };
            }
            break '__lbl_end;
        }
        rc = (((*(dp)).prepare).unwrap_unchecked())(dp, (*(bridge)).dp_panel);
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__3 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d][%d] DP display prepare failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%d] DP display prepare failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_pre_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc) };
            }
            break '__lbl_end;
        }
        rc = _dp_mst_bridge_pre_enable_part1(bridge);
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__4 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__4, ((b"[e][%-4d][%d] DP display pre-enable failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%d] DP display pre-enable failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_pre_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc) };
            }
            (((*(dp)).unprepare).unwrap_unchecked())(dp, (*(bridge)).dp_panel);
            break '__lbl_end;
        }
        rc = (((*(dp)).enable).unwrap_unchecked())(dp, (*(bridge)).dp_panel);
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__5 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__5, ((b"[e][%-4d][%d] DP display enable failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%d] DP display enable failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_pre_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc) };
            }
            (((*(dp)).unprepare).unwrap_unchecked())(dp, (*(bridge)).dp_panel);
            break '__lbl_end;
        } else {
            _dp_mst_bridge_pre_enable_part2(bridge);
        }
        {
            {
                ipc_logging_context__6 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__6, ((b"[i][%-4d]conn:%d mode:%s fps:%d dsc:%d vcpi:%d slots:%d to %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if !((*(bridge)).connector).is_null() { ((*((*(bridge)).connector)).base).id } else { (0 as u32) }), (((&raw mut ((*(bridge)).drm_mode).name)) as *mut u8), drm_mode_vrefresh((((((&raw mut (*(bridge)).drm_mode)) as *mut drm_display_mode)) as *const drm_display_mode)), ((((((*(bridge)).dp_mode).timing).comp_info).enabled) as i32), (*(bridge)).vcpi, (*(bridge)).start_slot, (((*(bridge)).start_slot).wrapping_add((*(bridge)).num_slots)));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]conn:%d mode:%s fps:%d dsc:%d vcpi:%d slots:%d to %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if !((*(bridge)).connector).is_null() { ((*((*(bridge)).connector)).base).id } else { (0 as u32) }), (((&raw mut ((*(bridge)).drm_mode).name)) as *mut u8), drm_mode_vrefresh((((((&raw mut (*(bridge)).drm_mode)) as *mut drm_display_mode)) as *const drm_display_mode)), ((((((*(bridge)).dp_mode).timing).comp_info).enabled) as i32), (*(bridge)).vcpi, (*(bridge)).start_slot, (((*(bridge)).start_slot).wrapping_add((*(bridge)).num_slots))) };
                } else {
                    { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]conn:%d mode:%s fps:%d dsc:%d vcpi:%d slots:%d to %d\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_pre_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, (if !((*(bridge)).connector).is_null() { ((*((*(bridge)).connector)).base).id } else { (0 as u32) }), (((&raw mut ((*(bridge)).drm_mode).name)) as *mut u8), drm_mode_vrefresh((((((&raw mut (*(bridge)).drm_mode)) as *mut drm_display_mode)) as *const drm_display_mode)), ((((((*(bridge)).dp_mode).timing).comp_info).enabled) as i32), (*(bridge)).vcpi, (*(bridge)).start_slot, (((*(bridge)).start_slot).wrapping_add((*(bridge)).num_slots))) };
                }
            }
        }
    } // label: end
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_bridge_pre_enable\0".as_ptr()) as *const u8), (954 as i32), (8 as i32), (8738 as i32), (if !((*(bridge)).connector).is_null() { ((*((*(bridge)).connector)).base).id } else { (0 as u32) }), (3235823343 as u32));
    mutex_unlock((((&raw mut (*(mst)).mst_lock)) as *mut mutex));
}

// source line 958
unsafe extern "C" fn dp_mst_bridge_enable(mut drm_bridge: *mut drm_bridge, mut state: *mut drm_atomic_commit) {
    let mut rc: i32 = (0 as i32);
    let mut bridge: *mut dp_mst_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_bridge);
    let mut dp: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    if (!(!(drm_bridge).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid params\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    bridge = { {
}
(((((((drm_bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_mst_bridge) };
    if (!(!((*(bridge)).connector).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]enter\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_bridge_enable\0".as_ptr()) as *const u8), (977 as i32), (8 as i32), (4369 as i32), (if !((*(bridge)).connector).is_null() { ((*((*(bridge)).connector)).base).id } else { (0 as u32) }), (3235823343 as u32));
    dp = (*(bridge)).display;
    rc = (((*(dp)).post_enable).unwrap_unchecked())(dp, (*(bridge)).dp_panel);
    if (rc) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]mst bridge [%d] post enable failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]mst bridge [%d] post enable failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc) };
        }
        return;
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d]mst bridge:%d conn:%d post enable complete\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, (if !((*(bridge)).connector).is_null() { ((*((*(bridge)).connector)).base).id } else { (0 as u32) }));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]mst bridge:%d conn:%d post enable complete\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, (if !((*(bridge)).connector).is_null() { ((*((*(bridge)).connector)).base).id } else { (0 as u32) })) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]mst bridge:%d conn:%d post enable complete\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, (if !((*(bridge)).connector).is_null() { ((*((*(bridge)).connector)).base).id } else { (0 as u32) })) };
            }
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_bridge_enable\0".as_ptr()) as *const u8), (990 as i32), (8 as i32), (8738 as i32), (if !((*(bridge)).connector).is_null() { ((*((*(bridge)).connector)).base).id } else { (0 as u32) }), (3235823343 as u32));
}

// source line 993
unsafe extern "C" fn dp_mst_bridge_disable(mut drm_bridge: *mut drm_bridge, mut state: *mut drm_atomic_commit) {
    let mut rc: i32 = (0 as i32);
    let mut bridge: *mut dp_mst_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_bridge);
    let mut dp: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut mst: *mut dp_mst_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_private);
    if (!(!(drm_bridge).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid params\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]enter\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
    bridge = { {
}
(((((((drm_bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_mst_bridge) };
    if (!(!((*(bridge)).connector).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_bridge_disable\0".as_ptr()) as *const u8), (1014 as i32), (8 as i32), (4369 as i32), (if !((*(bridge)).connector).is_null() { ((*((*(bridge)).connector)).base).id } else { (0 as u32) }), (3235823343 as u32));
    dp = (*(bridge)).display;
    mst = (((*(dp)).dp_mst_prv_info) as *mut dp_mst_private);
    sde_connector_helper_bridge_disable((*(bridge)).connector);
    mutex_lock((((&raw mut (*(mst)).mst_lock)) as *mut mutex));
    _dp_mst_bridge_pre_disable_part1(bridge);
    rc = (((*(dp)).pre_disable).unwrap_unchecked())(dp, (*(bridge)).dp_panel);
    if (rc) != 0 {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%d] DP display pre disable failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc);
        }
        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%d] DP display pre disable failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_disable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc) };
    }
    _dp_mst_bridge_pre_disable_part2(bridge);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d]mst bridge:%d conn:%d disable complete\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, (if !((*(bridge)).connector).is_null() { ((*((*(bridge)).connector)).base).id } else { (0 as u32) }));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]mst bridge:%d conn:%d disable complete\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, (if !((*(bridge)).connector).is_null() { ((*((*(bridge)).connector)).base).id } else { (0 as u32) })) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]mst bridge:%d conn:%d disable complete\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_disable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, (if !((*(bridge)).connector).is_null() { ((*((*(bridge)).connector)).base).id } else { (0 as u32) })) };
            }
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_bridge_disable\0".as_ptr()) as *const u8), (1034 as i32), (8 as i32), (8738 as i32), (if !((*(bridge)).connector).is_null() { ((*((*(bridge)).connector)).base).id } else { (0 as u32) }), (3235823343 as u32));
    mutex_unlock((((&raw mut (*(mst)).mst_lock)) as *mut mutex));
}

// source line 1038
unsafe extern "C" fn dp_mst_bridge_post_disable(mut drm_bridge: *mut drm_bridge, mut state: *mut drm_atomic_commit) {
    let mut rc: i32 = (0 as i32);
    let mut conn: i32 = (0 as i32);
    let mut bridge: *mut dp_mst_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_bridge);
    let mut dp: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut mst: *mut dp_mst_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_private);
    if (!(!(drm_bridge).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid params\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_post_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    bridge = { {
}
(((((((drm_bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_mst_bridge) };
    if (!(!((*(bridge)).connector).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_post_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    conn = (((if !((*(bridge)).connector).is_null() { ((*((*(bridge)).connector)).base).id } else { (0 as u32) })) as i32);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]enter\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_bridge_post_disable\0".as_ptr()) as *const u8), (1060 as i32), (8 as i32), (4369 as i32), conn, (3235823343 as u32));
    dp = (*(bridge)).display;
    mst = (((*(dp)).dp_mst_prv_info) as *mut dp_mst_private);
    rc = (((*(dp)).disable).unwrap_unchecked())(dp, (*(bridge)).dp_panel);
    if (rc) != 0 {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d]bridge:%d conn:%d display disable failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, conn, rc);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]bridge:%d conn:%d display disable failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, conn, rc) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]bridge:%d conn:%d display disable failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_post_disable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, conn, rc) };
            }
        }
    }
    rc = (((*(dp)).unprepare).unwrap_unchecked())(dp, (*(bridge)).dp_panel);
    if (rc) != 0 {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d]bridge:%d conn:%d display unprepare failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, conn, rc);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]bridge:%d conn:%d display unprepare failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, conn, rc) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]bridge:%d conn:%d display unprepare failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_post_disable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, conn, rc) };
            }
        }
    }
    (*(bridge)).connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    (*(bridge)).dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d]mst bridge:%d conn:%d post disable complete\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, conn);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]mst bridge:%d conn:%d post disable complete\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, conn) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]mst bridge:%d conn:%d post disable complete\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_post_disable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, conn) };
            }
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_bridge_post_disable\0".as_ptr()) as *const u8), (1080 as i32), (8 as i32), (8738 as i32), conn, (3235823343 as u32));
}

// source line 1083
unsafe extern "C" fn dp_mst_bridge_mode_set(mut drm_bridge: *mut drm_bridge, mut mode: *const drm_display_mode, mut adjusted_mode: *const drm_display_mode) {
    let mut bridge: *mut dp_mst_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_bridge);
    let mut dp_bridge_state: *mut dp_mst_bridge_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_bridge_state);
    let mut dp: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]enter\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
    if (((((!(!(drm_bridge).is_null()))) || ((!(!(mode).is_null()))))) || ((!(!(adjusted_mode).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Invalid params\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_mode_set\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    bridge = { {
}
(((((((drm_bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_mst_bridge) };
    dp_bridge_state = { {
}
(((((((((*(bridge)).obj).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_mst_bridge_state) };
    (*(bridge)).connector = (*(dp_bridge_state)).connector;
    (*(bridge)).dp_panel = (*(dp_bridge_state)).dp_panel;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_bridge_mode_set\0".as_ptr()) as *const u8), (1103 as i32), (8 as i32), (4369 as i32), (if !((*(bridge)).connector).is_null() { ((*((*(bridge)).connector)).base).id } else { (0 as u32) }), (3235823343 as u32));
    dp = (*(bridge)).display;
    memset((((((&raw mut (*(bridge)).dp_mode)) as *mut dp_display_mode)) as *mut core::ffi::c_void), (0 as i32), (800u64));
    memcpy((((((&raw mut (*(bridge)).drm_mode)) as *mut drm_display_mode)) as *mut core::ffi::c_void), ((adjusted_mode) as *const core::ffi::c_void), (120u64));
    (((*(dp)).convert_to_dp_mode).unwrap_unchecked())(dp, (*(bridge)).dp_panel, adjusted_mode, (((&raw mut (*(bridge)).dp_mode)) as *mut dp_display_mode));
    (((*(dp)).clear_reservation).unwrap_unchecked())(dp, (((*(dp_bridge_state)).dp_panel) as *mut dp_panel));
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d]mst bridge:%d conn:%d mode set complete %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, (if !((*(bridge)).connector).is_null() { ((*((*(bridge)).connector)).base).id } else { (0 as u32) }), (((&raw const (*(mode)).name)) as *const u8));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]mst bridge:%d conn:%d mode set complete %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, (if !((*(bridge)).connector).is_null() { ((*((*(bridge)).connector)).base).id } else { (0 as u32) }), (((&raw const (*(mode)).name)) as *const u8)) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]mst bridge:%d conn:%d mode set complete %s\n\0".as_ptr()) as *const u8), ((b"dp_mst_bridge_mode_set\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, (if !((*(bridge)).connector).is_null() { ((*((*(bridge)).connector)).base).id } else { (0 as u32) }), (((&raw const (*(mode)).name)) as *const u8)) };
            }
        }
    }
}

// source line 1136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mst_drm_bridge_init(mut data: *mut core::ffi::c_void, mut encoder: *mut drm_encoder) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut bridge: *mut dp_mst_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_bridge);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut display: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut mst: *mut dp_mst_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_private);
    let mut i: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_bridge);
        display = ((data) as *mut dp_display);
        r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
        mst = (((*(display)).dp_mst_prv_info) as *mut dp_mst_private);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
                if (!(((*((((&raw mut (*(mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset((i) as isize))).in_use)) {
                    bridge = (((((((&raw mut (*(mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset((i) as isize))) as *mut dp_mst_bridge);
                    (*(bridge)).encoder = encoder;
                    (*(bridge)).in_use = ((1 as i32)) != 0;
                    (*(bridge)).id = ((i) as u32);
                    break '__kf_loop_1;
                }
            }
        }
        if ((i) == ((2 as i32))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]mst supports only %d bridges\n\0".as_ptr()) as *const u8), (*(get_current())).pid, i);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]mst supports only %d bridges\n\0".as_ptr()) as *const u8), ((b"dp_mst_drm_bridge_init\0".as_ptr()) as *const u8), (*(get_current())).pid, i) };
            }
            rc = ((13 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        dev = (*(display)).drm_dev;
        (*(bridge)).display = display;
        INIT_LIST_HEAD((((&raw mut ((*(bridge)).base).list)) as *mut list_head));
        ((*(bridge)).base).container = ((bridge) as *mut core::ffi::c_void);
        kref_init((((&raw mut ((*(bridge)).base).refcount)) as *mut kref));
        ((*(bridge)).base).funcs = (((&raw const (dp_mst_bridge_ops))) as *const drm_bridge_funcs);
        ((*(bridge)).base).encoder = encoder;
        drm_bridge_add((((&raw mut (*(bridge)).base)) as *mut drm_bridge));
        r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
        rc = drm_bridge_attach(encoder, (((&raw mut (*(bridge)).base)) as *mut drm_bridge), (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_bridge), (0 as u32));
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]failed to attach bridge, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to attach bridge, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_mst_drm_bridge_init\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            drm_bridge_remove((((&raw mut (*(bridge)).base)) as *mut drm_bridge));
            break '__lbl_end;
        }
        (*((((&raw mut (*(r#priv)).bridges)) as *mut *mut drm_bridge)).wrapping_offset(({ let __lp = ((&raw mut (*(r#priv)).num_bridges)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (((&raw mut (*(bridge)).base)) as *mut drm_bridge);
        rc = drm_atomic_private_obj_init(dev, (((&raw mut (*(bridge)).obj)) as *mut drm_private_obj), (((&raw const (dp_mst_bridge_state_funcs))) as *const drm_private_state_funcs));
        if (rc) != 0 {
            break '__lbl_end;
        }
        {
            {
                ipc_logging_context__2 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]mst drm bridge init. bridge id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, i);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst drm bridge init. bridge id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, i);
                } else {
                    (0 as i32);
                }
            }
        }
        rc = (((*(display)).mst_get_fixed_topology_port).unwrap_unchecked())(display, (*(bridge)).id, (((&raw mut (*(bridge)).fixed_port_num)) as *mut u32));
        if (!((rc) != 0)) {
            (*(bridge)).fixed_connector = dp_mst_drm_fixed_connector_init(display, (*(bridge)).encoder);
            if (((*(bridge)).fixed_connector) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector))) {
                {
                    {
                        ipc_logging_context__3 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]failed to create fixed connector\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to create fixed connector\n\0".as_ptr()) as *const u8), ((b"dp_mst_drm_bridge_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_end;
            }
        }
        return (0 as i32);
    } // label: end
    return rc;
    0 as i32
}

// source line 1212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mst_drm_bridge_deinit(mut display: *mut core::ffi::c_void) {
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst bridge deinit\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst bridge deinit\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 1220
unsafe extern "C" fn dp_mst_connector_detect(mut connector: *mut drm_connector, mut ctx: *mut drm_modeset_acquire_ctx, mut force: bool, mut display: *mut core::ffi::c_void) -> i32 {
    let mut c_conn: *mut sde_connector = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    let mut dp_display: *mut dp_display = (((*(c_conn)).display) as *mut dp_display);
    let mut mst: *mut dp_mst_private = (((*(dp_display)).dp_mst_prv_info) as *mut dp_mst_private);
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut status: u32 = 0 as u32;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]enter:\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_connector_detect\0".as_ptr()) as *const u8), (1232 as i32), (8 as i32), (4369 as i32), (3235823343 as u32));
    dp_panel = (((*(c_conn)).drv_panel) as *mut dp_panel);
    if (*(dp_panel)).mst_hide {
        return (2 as i32);
    }
    status = (((((*((*(mst)).mst_fw_cbs)).detect_port_ctx).unwrap_unchecked())(connector, ctx, (((&raw mut (*(mst)).mst_mgr)) as *mut drm_dp_mst_topology_mgr), (((*(c_conn)).mst_port) as *mut drm_dp_mst_port))) as u32);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d]conn:%d status:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, status);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]conn:%d status:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, status) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]conn:%d status:%d\n\0".as_ptr()) as *const u8), ((b"dp_mst_connector_detect\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, status) };
            }
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_connector_detect\0".as_ptr()) as *const u8), (1243 as i32), (8 as i32), (8738 as i32), ((*(connector)).base).id, status, (3235823343 as u32));
    return ((status) as i32);
}

// source line 1248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mst_clear_edid_cache(mut dp_display: *mut core::ffi::c_void) {
    let mut dp: *mut dp_display = ((dp_display) as *mut dp_display);
    let mut mst: *mut dp_mst_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_private);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]enter:\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_clear_edid_cache\0".as_ptr()) as *const u8), (1256 as i32), (8 as i32), (4369 as i32), (3235823343 as u32));
    if (!(!(dp).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_mst_clear_edid_cache\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    mst = (((*(dp)).dp_mst_prv_info) as *mut dp_mst_private);
    drm_connector_list_iter_begin((*(dp)).drm_dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    '__kf_loop_1: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn = __v; __v }).is_null() {
        c_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        if (!(!((*(c_conn)).mst_port).is_null())) {
            continue '__kf_loop_1;
        }
        mutex_lock((((&raw mut (*(mst)).edid_lock)) as *mut mutex));
        kfree((((*(c_conn)).cached_edid) as *const core::ffi::c_void));
        (*(c_conn)).cached_edid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut edid);
        mutex_unlock((((&raw mut (*(mst)).edid_lock)) as *mut mutex));
    }
    drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]exit:\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_clear_edid_cache\0".as_ptr()) as *const u8), (1280 as i32), (8 as i32), (8738 as i32), (3235823343 as u32));
}

// source line 1283
unsafe extern "C" fn dp_mst_connector_get_modes(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void, mut avail_res: *const msm_resource_caps_info) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut dp_display: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut mst: *mut dp_mst_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_private);
    let mut dp_mode: *mut dp_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_mode);
    let mut rc: i32 = 0 as i32;
    let mut edid: *mut edid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut edid);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        '__lbl_duplicate_edid: {
            c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
            dp_display = ((display) as *mut dp_display);
            mst = (((*(dp_display)).dp_mst_prv_info) as *mut dp_mst_private);
            dp_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display_mode);
            rc = (0 as i32);
            edid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut edid);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]enter:\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_connector_get_modes\0".as_ptr()) as *const u8), (1294 as i32), (8 as i32), (4369 as i32), ((*(connector)).base).id, (3235823343 as u32));
            mutex_lock((((&raw mut (*(mst)).edid_lock)) as *mut mutex));
            if !((*(c_conn)).cached_edid).is_null() {
                break '__lbl_duplicate_edid;
            }
            mutex_unlock((((&raw mut (*(mst)).edid_lock)) as *mut mutex));
            edid = (((*((*(mst)).mst_fw_cbs)).get_edid).unwrap_unchecked())(connector, (((&raw mut (*(mst)).mst_mgr)) as *mut drm_dp_mst_topology_mgr), (((*(c_conn)).mst_port) as *mut drm_dp_mst_port));
            if (!(!(edid).is_null())) {
                {
                    {
                        ipc_logging_context = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[w][%-4d]get edid failed. id: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id);
                    }
                    { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]get edid failed. id: %d\n\0".as_ptr()) as *const u8), ((b"dp_mst_connector_get_modes\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id) };
                }
                break '__lbl_end;
            }
            mutex_lock((((&raw mut (*(mst)).edid_lock)) as *mut mutex));
            (*(c_conn)).cached_edid = edid;
        } // label: duplicate_edid
        edid = drm_edid_duplicate((((*(c_conn)).cached_edid) as *const edid));
        mutex_unlock((((&raw mut (*(mst)).edid_lock)) as *mut mutex));
        if __kforge_is_err(((edid) as *const core::ffi::c_void)) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]edid duplication failed. id: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]edid duplication failed. id: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id);
                    } else {
                        (0 as i32);
                    }
                }
            }
            break '__lbl_end;
        }
        rc = (((*(dp_display)).mst_connector_update_edid).unwrap_unchecked())(dp_display, connector, edid);
    } // label: end
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_connector_get_modes\0".as_ptr()) as *const u8), (1330 as i32), (8 as i32), (8738 as i32), ((*(connector)).base).id, rc, (3235823343 as u32));
    if ((rc) <= ((0 as i32))) {
        {
            {
                ipc_logging_context__2 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__2, ((b"[w][%-4d]conn:%d has no modes, adding failsafe. rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, rc);
            }
            { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]conn:%d has no modes, adding failsafe. rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_mst_connector_get_modes\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, rc) };
        }
        dp_mode = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((800u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((800u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dp_display_mode);
        if (!(!(dp_mode).is_null())) {
            return (0 as i32);
        }
        init_failsafe_mode(dp_mode);
        rc = dp_connector_add_custom_mode(connector, dp_mode);
    } else {
        {
            {
                ipc_logging_context__3 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__3, ((b"[i][%-4d]conn:%d has %d modes\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, rc);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]conn:%d has %d modes\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, rc) };
                } else {
                    { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]conn:%d has %d modes\n\0".as_ptr()) as *const u8), ((b"dp_mst_connector_get_modes\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, rc) };
                }
            }
        }
    }
    return rc;
    0 as i32
}

// source line 1346
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mst_connector_mode_valid(mut connector: *mut drm_connector, mut mode: *mut drm_display_mode, mut display: *mut core::ffi::c_void, mut avail_res: *const msm_resource_caps_info) -> i32 {
    let mut dp_display: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut mst: *mut dp_mst_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_private);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut mst_port: *mut drm_dp_mst_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_dp_mst_port);
    let mut dp_mode: dp_display_mode = core::mem::zeroed::<dp_display_mode>();
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut full_pbn: u16 = 0 as u16;
    let mut required_pbn: u16 = 0 as u16;
    let mut available_slots: i32 = 0 as i32;
    let mut required_slots: i32 = 0 as i32;
    let mut dp_bridge_state: *mut dp_mst_bridge_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_bridge_state);
    let mut i: i32 = 0 as i32;
    let mut vrefresh: i32 = 0 as i32;
    let mut slots_in_use: i32 = 0 as i32;
    let mut active_enc_cnt: i32 = 0 as i32;
    let mut tot_slots: u32 = 0 as u32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_validate_mode: {
        dp_display = ((display) as *mut dp_display);
        slots_in_use = (0 as i32);
        active_enc_cnt = (0 as i32);
        tot_slots = (((63 as i32)) as u32);
        if (((((!(!(connector).is_null()))) || ((!(!(mode).is_null()))))) || ((!(!(display).is_null())))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_mst_connector_mode_valid\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return (0 as i32);
        }
        mst = (((*(dp_display)).dp_mst_prv_info) as *mut dp_mst_private);
        c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        mst_port = (((*(c_conn)).mst_port) as *mut drm_dp_mst_port);
        dp_panel = (((*(c_conn)).drv_panel) as *mut dp_panel);
        if (((!(!(dp_panel).is_null()))) || ((!(!(mst_port).is_null())))) {
            return ((-1i128) as i32);
        }
        vrefresh = drm_mode_vrefresh(((mode) as *const drm_display_mode));
        if (((((((((*(mode)).hdisplay) as i32)) == ((640 as i32)))) && ((((((*(mode)).vdisplay) as i32)) == ((480 as i32)))))) && ((((*(mode)).clock) == ((25175 as i32))))) {
            break '__lbl_validate_mode;
        }
        if ((((((*(dp_panel)).mode_override) as i32)) != 0) && ((((((((((((*(mode)).hdisplay) as i32)) != ((*(dp_panel)).hdisplay))) || ((((((*(mode)).vdisplay) as i32)) != ((*(dp_panel)).vdisplay))))) || (((vrefresh) != ((*(dp_panel)).vrefresh))))) || ((((*(mode)).picture_aspect_ratio) != ((((*(dp_panel)).aspect_ratio) as u32))))))) {
            return ((-2i128) as i32);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
                dp_bridge_state = { {
}
(((((((((*((((((((&raw mut (*(mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset((i) as isize))) as *mut dp_mst_bridge))).obj).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_mst_bridge_state) };
                if ((!((*(dp_bridge_state)).connector).is_null()) && ((((*(dp_bridge_state)).connector) != (connector)))) {
                    { let __old = active_enc_cnt; let __nv = (__old).wrapping_add(1); active_enc_cnt = __nv; __old };
                    { let __old = slots_in_use; let __nv = __old.wrapping_add((*(dp_bridge_state)).num_slots); slots_in_use = __nv; __nv };
                }
            }
        }
        if ((active_enc_cnt) < ((2 as i32))) {
            full_pbn = (*(mst_port)).full_pbn;
            available_slots = ((((tot_slots).wrapping_sub(((slots_in_use) as u32)))) as i32);
        } else {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]all mst streams are active\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]all mst streams are active\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            return ((-2i128) as i32);
        }
        (((*(dp_display)).convert_to_dp_mode).unwrap_unchecked())(dp_display, (*(c_conn)).drv_panel, ((mode) as *const drm_display_mode), (((&raw mut (dp_mode))) as *mut dp_display_mode));
        required_pbn = (((((*((*(mst)).mst_fw_cbs)).calc_pbn_mode).unwrap_unchecked())((((&raw mut (dp_mode))) as *mut dp_display_mode))) as u16);
        required_slots = (((*((*(mst)).mst_fw_cbs)).find_vcpi_slots).unwrap_unchecked())((((&raw mut (*(mst)).mst_mgr)) as *mut drm_dp_mst_topology_mgr), ((required_pbn) as i32));
        if ((((((required_pbn) as i32)) > (((full_pbn) as i32)))) || (((required_slots) > (available_slots)))) {
            {
                {
                    ipc_logging_context__2 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]mode:%s not supported. pbn %d vs %d slots %d vs %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (*(mode)).name)) as *mut u8), ((required_pbn) as i32), ((full_pbn) as i32), required_slots, available_slots);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mode:%s not supported. pbn %d vs %d slots %d vs %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (*(mode)).name)) as *mut u8), ((required_pbn) as i32), ((full_pbn) as i32), required_slots, available_slots);
                    } else {
                        (0 as i32);
                    }
                }
            }
            return ((-2i128) as i32);
        }
    } // label: validate_mode
    return (((*(dp_display)).validate_mode).unwrap_unchecked())(dp_display, ((dp_panel) as *mut core::ffi::c_void), mode, avail_res);
    0 as i32
}

// source line 1424
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mst_connector_get_mode_info(mut connector: *mut drm_connector, mut drm_mode: *const drm_display_mode, mut sub_mode: *mut msm_sub_mode, mut mode_info: *mut msm_mode_info, mut display: *mut core::ffi::c_void, mut avail_res: *const msm_resource_caps_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]enter:\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_connector_get_mode_info\0".as_ptr()) as *const u8), (1434 as i32), (8 as i32), (4369 as i32), ((*(connector)).base).id, (3235823343 as u32));
    rc = dp_connector_get_mode_info(connector, drm_mode, (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_sub_mode), mode_info, display, avail_res);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst connector:%d get mode info. rc:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, rc);
        } else {
            (0 as i32);
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]exit:\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_connector_get_mode_info\0".as_ptr()) as *const u8), (1443 as i32), (8 as i32), (8738 as i32), ((*(connector)).base).id, (3235823343 as u32));
    return rc;
}

// source line 1449
unsafe extern "C" fn dp_mst_atomic_best_encoder(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void, mut state: *mut drm_connector_state) -> *mut drm_encoder {
    let mut dp_display: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut mst: *mut dp_mst_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_private);
    let mut conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut bridge_state: *mut dp_mst_bridge_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_bridge_state);
    let mut i: u32 = 0 as u32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        dp_display = ((display) as *mut dp_display);
        mst = (((*(dp_display)).dp_mst_prv_info) as *mut dp_mst_private);
        conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        enc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
        if !((*(state)).best_encoder).is_null() {
            return (*(state)).best_encoder;
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
                bridge_state = dp_mst_get_bridge_atomic_state((*(state)).state, (((((((&raw mut (*(mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset((i) as isize))) as *mut dp_mst_bridge));
                if __kforge_is_err(((bridge_state) as *const core::ffi::c_void)) {
                    break '__lbl_end;
                }
                if (((*(bridge_state)).connector) == (connector)) {
                    enc = ((*((((&raw mut (*(mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset((i) as isize))).encoder;
                    break '__lbl_end;
                }
            }
        }
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_2; }
                if !(((*((((&raw mut (*(mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset((i) as isize))).fixed_connector).is_null() {
                    continue '__kf_loop_2;
                }
                bridge_state = dp_mst_get_bridge_atomic_state((*(state)).state, (((((((&raw mut (*(mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset((i) as isize))) as *mut dp_mst_bridge));
                if (!(!((*(bridge_state)).connector).is_null())) {
                    (*(bridge_state)).connector = connector;
                    (*(bridge_state)).dp_panel = (*(conn)).drv_panel;
                    enc = ((*((((&raw mut (*(mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset((i) as isize))).encoder;
                    break '__kf_loop_2;
                }
            }
        }
    } // label: end
    if !(enc).is_null() {
        {
            ipc_logging_context = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst connector:%d atomic best encoder:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, i);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst connector:%d atomic best encoder:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, i);
            } else {
                (0 as i32);
            }
        }
    } else {
        {
            ipc_logging_context__1 = get_ipc_log_context();
            ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]mst connector:%d atomic best encoder failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst connector:%d atomic best encoder failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id);
            } else {
                (0 as i32);
            }
        }
    }
    return enc;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder)
}

// source line 1501
unsafe extern "C" fn dp_mst_connector_atomic_check(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void, mut state: *mut drm_atomic_commit) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut slots: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut vcpi_released: bool = false;
    let mut old_conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut new_conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut old_crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut bridge: *mut dp_mst_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_bridge);
    let mut bridge_state: *mut dp_mst_bridge_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_bridge_state);
    let mut drm_bridge: *mut drm_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_bridge);
    let mut dp_display: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut mst: *mut dp_mst_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_private);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut dp_mode: dp_display_mode = core::mem::zeroed::<dp_display_mode>();
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __ret_warn_on__1: i32 = 0 as i32;
    let mut __ret_warn_on__2: i32 = 0 as i32;
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut __ret_warn_on__5: i32 = 0 as i32;
    let mut __ret_warn_on__6: i32 = 0 as i32;
    let mut __ret_warn_on__7: i32 = 0 as i32;
    let mut ipc_logging_context__8: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut __ret_warn_on__9: i32 = 0 as i32;
    let mut ipc_logging_context__10: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        '__lbl_mode_set: {
            rc = (0 as i32);
            vcpi_released = ((0 as i32)) != 0;
            dp_display = ((display) as *mut dp_display);
            mst = (((*(dp_display)).dp_mst_prv_info) as *mut dp_mst_private);
            c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]enter:\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_connector_atomic_check\0".as_ptr()) as *const u8), (1519 as i32), (8 as i32), (4369 as i32), ((*(connector)).base).id, (3235823343 as u32));
            if (!(!(state).is_null())) {
                return rc;
            }
            new_conn_state = drm_atomic_get_new_connector_state(((state) as *const drm_atomic_commit), connector);
            if (!(!(new_conn_state).is_null())) {
                return rc;
            }
            old_conn_state = drm_atomic_get_old_connector_state(((state) as *const drm_atomic_commit), connector);
            if (!(!(old_conn_state).is_null())) {
                break '__lbl_mode_set;
            }
            old_crtc = (*(old_conn_state)).crtc;
            if (!(!(old_crtc).is_null())) {
                break '__lbl_mode_set;
            }
            crtc_state = drm_atomic_get_new_crtc_state(((state) as *const drm_atomic_commit), old_crtc);
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
                    bridge = (((((((&raw mut (*(mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset((i) as isize))) as *mut dp_mst_bridge);
                    {
                        {
                            ipc_logging_context = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]bridge id:%d, vcpi:%d, pbn:%d, slots:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, (*(bridge)).vcpi, (*(bridge)).pbn, (*(bridge)).num_slots);
                        }
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]bridge id:%d, vcpi:%d, pbn:%d, slots:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, (*(bridge)).vcpi, (*(bridge)).pbn, (*(bridge)).num_slots);
                            } else {
                                (0 as i32);
                            }
                        }
                    }
                }
            }
            if drm_atomic_crtc_needs_modeset(((crtc_state) as *const drm_crtc_state)) {
                if ({ let mut __ret_warn_on: i32 = (((!((!((!(!((*(old_conn_state)).best_encoder).is_null()))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c0_dp_mst_drm_2();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                drm_bridge = drm_bridge_chain_get_first_bridge((*(old_conn_state)).best_encoder);
                if ({ let mut __ret_warn_on__1: i32 = (((!((!((!(!(drm_bridge).is_null()))))))) as i32);
if core::hint::unlikely((__ret_warn_on__1) != 0) {
    __kabi_asm_msm_drm_c0_dp_mst_drm_3();
}
((core::hint::unlikely((__ret_warn_on__1) != 0)) as i64) }) != 0 {
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                bridge = { {
}
(((((((drm_bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_mst_bridge) };
                bridge_state = dp_mst_get_bridge_atomic_state(state, bridge);
                if __kforge_is_err(((bridge_state) as *const core::ffi::c_void)) {
                    rc = ((__kforge_ptr_err(((bridge_state) as *const core::ffi::c_void))) as i32);
                    break '__lbl_end;
                }
                if ({ let mut __ret_warn_on__2: i32 = (((!((!((((*(bridge_state)).connector) != (connector))))))) as i32);
if core::hint::unlikely((__ret_warn_on__2) != 0) {
    __kabi_asm_msm_drm_c0_dp_mst_drm_4();
}
((core::hint::unlikely((__ret_warn_on__2) != 0)) as i64) }) != 0 {
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                slots = (*(bridge_state)).num_slots;
                if ((slots) > ((0 as i32))) {
                    rc = (((*((*(mst)).mst_fw_cbs)).atomic_release_time_slots).unwrap_unchecked())(state, (((&raw mut (*(mst)).mst_mgr)) as *mut drm_dp_mst_topology_mgr), (((*(c_conn)).mst_port) as *mut drm_dp_mst_port));
                    if (rc) != 0 {
                        {
                            {
                                ipc_logging_context__3 = get_ipc_log_context();
                                ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]failed releasing %d vcpi slots %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, slots, rc);
                            }
                            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed releasing %d vcpi slots %d\n\0".as_ptr()) as *const u8), ((b"dp_mst_connector_atomic_check\0".as_ptr()) as *const u8), (*(get_current())).pid, slots, rc) };
                        }
                        break '__lbl_end;
                    }
                    vcpi_released = ((1 as i32)) != 0;
                }
                (*(bridge_state)).num_slots = (0 as i32);
                if (((!(!((*(new_conn_state)).crtc).is_null()))) && ((((*(mst)).state) != ((((1 as i32)) as u32))))) {
                    (*(bridge_state)).connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
                    (*(bridge_state)).dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                    {
                        {
                            ipc_logging_context__4 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__4, ((b"[d][%-4d]clear best encoder: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id);
                        }
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]clear best encoder: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id);
                            } else {
                                (0 as i32);
                            }
                        }
                    }
                }
            }
        } // label: mode_set
        if (!(!((*(new_conn_state)).crtc).is_null())) {
            break '__lbl_end;
        }
        crtc_state = drm_atomic_get_new_crtc_state(((state) as *const drm_atomic_commit), (*(new_conn_state)).crtc);
        if (((((drm_atomic_crtc_needs_modeset(((crtc_state) as *const drm_crtc_state))) as i32)) != 0) && (((((*(crtc_state)).active) as i32)) != 0)) {
            c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
            if ({ let mut __ret_warn_on__5: i32 = (((!((!((!(!((*(new_conn_state)).best_encoder).is_null()))))))) as i32);
if core::hint::unlikely((__ret_warn_on__5) != 0) {
    __kabi_asm_msm_drm_c0_dp_mst_drm_5();
}
((core::hint::unlikely((__ret_warn_on__5) != 0)) as i64) }) != 0 {
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            drm_bridge = drm_bridge_chain_get_first_bridge((*(new_conn_state)).best_encoder);
            if ({ let mut __ret_warn_on__6: i32 = (((!((!((!(!(drm_bridge).is_null()))))))) as i32);
if core::hint::unlikely((__ret_warn_on__6) != 0) {
    __kabi_asm_msm_drm_c0_dp_mst_drm_6();
}
((core::hint::unlikely((__ret_warn_on__6) != 0)) as i64) }) != 0 {
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            bridge = { {
}
(((((((drm_bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_mst_bridge) };
            bridge_state = dp_mst_get_bridge_atomic_state(state, bridge);
            if __kforge_is_err(((bridge_state) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((bridge_state) as *const core::ffi::c_void))) as i32);
                break '__lbl_end;
            }
            if ({ let mut __ret_warn_on__7: i32 = (((!((!((((*(bridge_state)).connector) != (connector))))))) as i32);
if core::hint::unlikely((__ret_warn_on__7) != 0) {
    __kabi_asm_msm_drm_c0_dp_mst_drm_7();
}
((core::hint::unlikely((__ret_warn_on__7) != 0)) as i64) }) != 0 {
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            if vcpi_released {
                {
                    {
                        ipc_logging_context__8 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__8, ((b"[w][%-4d]skipping allocation since vcpi was released in the same state\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]skipping allocation since vcpi was released in the same state\n\0".as_ptr()) as *const u8), ((b"dp_mst_connector_atomic_check\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                break '__lbl_end;
            }
            if ({ let mut __ret_warn_on__9: i32 = (((!((!(((*(bridge_state)).num_slots) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on__9) != 0) {
    __kabi_asm_msm_drm_c0_dp_mst_drm_8();
}
((core::hint::unlikely((__ret_warn_on__9) != 0)) as i64) }) != 0 {
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            (((*(dp_display)).convert_to_dp_mode).unwrap_unchecked())(dp_display, (*(c_conn)).drv_panel, (((((&raw mut (*(crtc_state)).mode)) as *mut drm_display_mode)) as *const drm_display_mode), (((&raw mut (dp_mode))) as *mut dp_display_mode));
            slots = _dp_mst_compute_config(state, mst, connector, (((&raw mut (dp_mode))) as *mut dp_display_mode));
            if ((slots) < ((0 as i32))) {
                rc = slots;
                break '__lbl_end;
            }
            (*(bridge_state)).num_slots = slots;
        }
    } // label: end
    {
        {
            ipc_logging_context__10 = get_ipc_log_context();
            ipc_log_string(ipc_logging_context__10, ((b"[d][%-4d]mst connector:%d atomic check ret %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, rc);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst connector:%d atomic check ret %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, rc);
            } else {
                (0 as i32);
            }
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_connector_atomic_check\0".as_ptr()) as *const u8), (1655 as i32), (8 as i32), (8738 as i32), ((*(connector)).base).id, rc, (3235823343 as u32));
    return rc;
    0 as i32
}

// source line 1659
unsafe extern "C" fn dp_mst_connector_config_hdr(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void, mut c_state: *mut sde_connector_state) -> i32 {
    let mut rc: i32 = 0 as i32;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]enter:\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_connector_config_hdr\0".as_ptr()) as *const u8), (1665 as i32), (8 as i32), (4369 as i32), ((*(connector)).base).id, (3235823343 as u32));
    rc = dp_connector_config_hdr(connector, display, c_state);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst connector:%d cfg hdr. rc:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, rc);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst connector:%d cfg hdr. rc:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, rc);
            } else {
                (0 as i32);
            }
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]exit:\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_connector_config_hdr\0".as_ptr()) as *const u8), (1673 as i32), (8 as i32), (8738 as i32), ((*(connector)).base).id, rc, (3235823343 as u32));
    return rc;
}

// source line 1678
unsafe extern "C" fn dp_mst_connector_pre_destroy(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void) {
    let mut dp_display: *mut dp_display = ((display) as *mut dp_display);
    let mut c_conn: *mut sde_connector = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    let mut conn_id: u32 = ((*(connector)).base).id;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]enter:\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_connector_pre_destroy\0".as_ptr()) as *const u8), (1686 as i32), (8 as i32), (4369 as i32), conn_id, (3235823343 as u32));
    kfree((((*(c_conn)).cached_edid) as *const core::ffi::c_void));
    (*(c_conn)).cached_edid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut edid);
    drm_dp_mst_put_port_malloc((((*(c_conn)).mst_port) as *mut drm_dp_mst_port));
    (((*(dp_display)).mst_connector_uninstall).unwrap_unchecked())(dp_display, connector);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]exit:\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_connector_pre_destroy\0".as_ptr()) as *const u8), (1695 as i32), (8 as i32), (8738 as i32), conn_id, (3235823343 as u32));
}

// source line 1698
unsafe extern "C" fn dp_mst_connector_post_init(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void) -> i32 {
    let mut dp_display: *mut dp_display = ((display) as *mut dp_display);
    let mut sde_conn: *mut sde_connector = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (((!(!(dp_display).is_null()))) || ((!(!(connector).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (*(dp_display)).dsc_cont_pps {
        ((*(sde_conn)).ops).update_pps = (Option::<unsafe extern "C" fn(*mut drm_connector, *mut u8, *mut core::ffi::c_void) -> i32>::None);
    }
    return (0 as i32);
}

// source line 1716
unsafe extern "C" fn dp_mst_add_connector(mut mgr: *mut drm_dp_mst_topology_mgr, mut port: *mut drm_dp_mst_port, mut pathprop: *const u8) -> *mut drm_connector {
    static dp_mst_connector_ops: sde_connector_ops = unsafe { { let mut __init: sde_connector_ops = core::mem::zeroed();
__init.post_init = Some(dp_mst_connector_post_init);
__init.detect_ctx = Some(dp_mst_connector_detect);
__init.get_modes = Some(dp_mst_connector_get_modes);
__init.mode_valid = Some(dp_mst_connector_mode_valid);
__init.get_info = Some(dp_connector_get_info);
__init.get_mode_info = Some(dp_mst_connector_get_mode_info);
__init.atomic_best_encoder = Some(dp_mst_atomic_best_encoder);
__init.atomic_check = Some(dp_mst_connector_atomic_check);
__init.config_hdr = Some(dp_mst_connector_config_hdr);
__init.pre_destroy = Some(dp_mst_connector_pre_destroy);
__init.update_pps = Some(dp_connector_update_pps);
__init.install_properties = Some(dp_connector_install_properties);
__init } };
    let mut dp_mst: *mut dp_mst_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_private);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut dp_display: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]enter\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_add_connector\0".as_ptr()) as *const u8), (1741 as i32), (8 as i32), (4369 as i32), (3235823343 as u32));
    dp_mst = { {
}
(((((((mgr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_mst_private) };
    dp_display = (*(dp_mst)).dp_display;
    dev = (*(dp_display)).drm_dev;
    drm_modeset_lock_all(dev);
    connector = sde_connector_init(dev, ((*((((&raw mut (*(dp_mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset(((0 as i32)) as isize))).encoder, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel), ((dp_display) as *mut core::ffi::c_void), (((&raw const (dp_mst_connector_ops))) as *const sde_connector_ops), (1 as i32), (10 as i32), ((0 as i32)) != 0);
    if IS_ERR_OR_NULL(((connector) as *const core::ffi::c_void)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]mst sde_connector_init failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]mst sde_connector_init failed\n\0".as_ptr()) as *const u8), ((b"dp_mst_add_connector\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        drm_modeset_unlock_all(dev);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    }
    rc = (((*(dp_display)).mst_connector_install).unwrap_unchecked())(dp_display, connector);
    if (rc) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]mst connector install failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]mst connector install failed\n\0".as_ptr()) as *const u8), ((b"dp_mst_add_connector\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        sde_connector_destroy(connector);
        drm_modeset_unlock_all(dev);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    (*(c_conn)).mst_port = ((port) as *mut core::ffi::c_void);
    drm_dp_mst_get_port_malloc((((*(c_conn)).mst_port) as *mut drm_dp_mst_port));
    if ((*((*(connector)).funcs)).reset).is_some() {
        (((*((*(connector)).funcs)).reset).unwrap_unchecked())(connector);
    }
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            drm_connector_attach_encoder(connector, ((*((((&raw mut (*(dp_mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset((i) as isize))).encoder);
        }
    }
    drm_object_attach_property((((&raw mut (*(connector)).base)) as *mut drm_mode_object), ((*(dev)).mode_config).path_property, (0 as u64));
    drm_object_attach_property((((&raw mut (*(connector)).base)) as *mut drm_mode_object), ((*(dev)).mode_config).tile_property, (0 as u64));
    drm_modeset_unlock_all(dev);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d]add mst connector id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]add mst connector id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]add mst connector id:%d\n\0".as_ptr()) as *const u8), ((b"dp_mst_add_connector\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id) };
            }
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_add_connector\0".as_ptr()) as *const u8), (1794 as i32), (8 as i32), (4369 as i32), ((*(connector)).base).id, (3235823343 as u32));
    return connector;
}

// source line 1800
unsafe extern "C" fn dp_mst_fixed_connector_detect(mut connector: *mut drm_connector, mut ctx: *mut drm_modeset_acquire_ctx, mut force: bool, mut display: *mut core::ffi::c_void) -> i32 {
    let mut dp_display: *mut dp_display = ((display) as *mut dp_display);
    let mut mst: *mut dp_mst_private = (((*(dp_display)).dp_mst_prv_info) as *mut dp_mst_private);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset((i) as isize))).fixed_connector) != (connector)) {
                continue '__kf_loop_1;
            }
            if (!(((*((((&raw mut (*(mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset((i) as isize))).fixed_port_added)) {
                break '__kf_loop_1;
            }
            return dp_mst_connector_detect(connector, ctx, force, display);
        }
    }
    return (2 as i32);
}

// source line 1823
unsafe extern "C" fn dp_mst_fixed_atomic_best_encoder(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void, mut state: *mut drm_connector_state) -> *mut drm_encoder {
    let mut dp_display: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut mst: *mut dp_mst_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_private);
    let mut conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut bridge_state: *mut dp_mst_bridge_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_bridge_state);
    let mut i: u32 = 0 as u32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        dp_display = ((display) as *mut dp_display);
        mst = (((*(dp_display)).dp_mst_prv_info) as *mut dp_mst_private);
        conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        enc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
        if !((*(state)).best_encoder).is_null() {
            return (*(state)).best_encoder;
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
                if ((((*((((&raw mut (*(mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset((i) as isize))).fixed_connector) == (connector)) {
                    bridge_state = dp_mst_get_bridge_atomic_state((*(state)).state, (((((((&raw mut (*(mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset((i) as isize))) as *mut dp_mst_bridge));
                    if __kforge_is_err(((bridge_state) as *const core::ffi::c_void)) {
                        break '__lbl_end;
                    }
                    (*(bridge_state)).connector = connector;
                    (*(bridge_state)).dp_panel = (*(conn)).drv_panel;
                    enc = ((*((((&raw mut (*(mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset((i) as isize))).encoder;
                    break '__kf_loop_1;
                }
            }
        }
    } // label: end
    if !(enc).is_null() {
        {
            ipc_logging_context = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst connector:%d atomic best encoder:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, i);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst connector:%d atomic best encoder:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id, i);
            } else {
                (0 as i32);
            }
        }
    } else {
        {
            ipc_logging_context__1 = get_ipc_log_context();
            ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]mst connector:%d atomic best encoder failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst connector:%d atomic best encoder failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id);
            } else {
                (0 as i32);
            }
        }
    }
    return enc;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder)
}

// source line 1861
unsafe extern "C" fn dp_mst_find_fixed_port_num(mut mstb: *mut drm_dp_mst_branch, mut target: *mut drm_dp_mst_port) -> u32 {
    let mut port: *mut drm_dp_mst_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_dp_mst_port);
    let mut port_num: u32 = (0 as u32);
    {
        port = { {
}
((((((((*((((&raw mut (*(mstb)).ports)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_dp_mst_port) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_dp_mst_port = { {
}
(((((((((*(port)).next).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_dp_mst_port) }; port = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(port)).next)) as *mut list_head)) as *const list_head), (((((&raw mut (*(mstb)).ports)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if !((*(port)).mstb).is_null() {
                { let __old = port_num; let __nv = __old.wrapping_add(dp_mst_find_fixed_port_num((*(port)).mstb, target)); port_num = __nv; __nv };
            } else {
                if (!((*(port)).input)) {
                    { let __old = port_num; let __nv = (__old).wrapping_add(1); port_num = __nv; __nv };
                    if ((port) == (target)) {
                        break '__kf_loop_1;
                    }
                }
            }
        }
    }
    return port_num;
}

// source line 1886
unsafe extern "C" fn dp_mst_find_fixed_connector(mut dp_mst: *mut dp_mst_private, mut port: *mut drm_dp_mst_port) -> *mut drm_connector {
    let mut dp_display: *mut dp_display = (*(dp_mst)).dp_display;
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut port_num: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    mutex_lock((((&raw mut (*((*(port)).mgr)).lock)) as *mut mutex));
    port_num = dp_mst_find_fixed_port_num((*((*(port)).mgr)).mst_primary, port);
    mutex_unlock((((&raw mut (*((*(port)).mgr)).lock)) as *mut mutex));
    if (!((port_num) != 0)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(dp_mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset((i) as isize))).fixed_port_num) == (port_num)) {
                connector = ((*((((&raw mut (*(dp_mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset((i) as isize))).fixed_connector;
                c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
                (*(c_conn)).mst_port = ((port) as *mut core::ffi::c_void);
                (((*(dp_display)).mst_connector_update_link_info).unwrap_unchecked())(dp_display, connector);
                ((*((((&raw mut (*(dp_mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset((i) as isize))).fixed_port_added = ((1 as i32)) != 0;
                {
                    {
                        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[d][%-4d]found fixed connector %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if !(connector).is_null() { ((*(connector)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]found fixed connector %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if !(connector).is_null() { ((*(connector)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                        } else {
                            (0 as i32);
                        }
                    }
                }
                break '__kf_loop_1;
            }
        }
    }
    return connector;
}

// source line 1920
unsafe extern "C" fn dp_mst_find_first_available_encoder_idx(mut dp_mst: *mut dp_mst_private) -> i32 {
    let mut enc_idx: i32 = (2 as i32);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(!(((*((((&raw mut (*(dp_mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset((i) as isize))).fixed_connector).is_null())) {
                enc_idx = i;
                break '__kf_loop_1;
            }
        }
    }
    return enc_idx;
}

// source line 1936
unsafe extern "C" fn dp_mst_add_fixed_connector(mut mgr: *mut drm_dp_mst_topology_mgr, mut port: *mut drm_dp_mst_port, mut pathprop: *const u8) -> *mut drm_connector {
    let mut dp_mst: *mut dp_mst_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_private);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut dp_display: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut i: i32 = 0 as i32;
    let mut enc_idx: i32 = 0 as i32;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]enter\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_add_fixed_connector\0".as_ptr()) as *const u8), (1946 as i32), (8 as i32), (4369 as i32), (3235823343 as u32));
    dp_mst = { {
}
(((((((mgr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_mst_private) };
    dp_display = (*(dp_mst)).dp_display;
    dev = (*(dp_display)).drm_dev;
    if ((((((*(port)).input) as i32)) != 0) || (!((*(port)).mstb).is_null())) {
        enc_idx = (2 as i32);
    } else {
        connector = dp_mst_find_fixed_connector(dp_mst, port);
        if ((connector) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector))) {
            return connector;
        }
        enc_idx = dp_mst_find_first_available_encoder_idx(dp_mst);
    }
    connector = dp_mst_add_connector(mgr, port, pathprop);
    if (!(!(connector).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]failed to add connector\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]failed to add connector\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    }
    drm_modeset_lock_all(dev);
    (*(connector)).possible_encoders = (0 as u32);
    {
        i = enc_idx;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            drm_connector_attach_encoder(connector, ((*((((&raw mut (*(dp_mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset((i) as isize))).encoder);
        }
    }
    drm_modeset_unlock_all(dev);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]add mst connector:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]add mst connector:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id);
            } else {
                (0 as i32);
            }
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_add_fixed_connector\0".as_ptr()) as *const u8), (1985 as i32), (8 as i32), (8738 as i32), ((*(connector)).base).id, (3235823343 as u32));
    return connector;
}

// source line 1990
unsafe extern "C" fn dp_mst_fixed_connector_set_info_blob(mut connector: *mut drm_connector, mut info: *mut core::ffi::c_void, mut display: *mut core::ffi::c_void, mut mode_info: *mut msm_mode_info) -> i32 {
    let mut c_conn: *mut sde_connector = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    let mut dp_display: *mut dp_display = ((display) as *mut dp_display);
    let mut mst: *mut dp_mst_private = (((*(dp_display)).dp_mst_prv_info) as *mut dp_mst_private);
    let mut display_type: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (*(mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset((i) as isize))).base).encoder) != ((*(c_conn)).encoder)) {
                continue '__kf_loop_1;
            }
            (((*(dp_display)).mst_get_fixed_topology_display_type).unwrap_unchecked())(dp_display, ((*((((&raw mut (*(mst)).mst_bridge)) as *mut dp_mst_bridge)).wrapping_offset((i) as isize))).id, (((&raw mut (display_type))) as *mut *const u8));
            sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"display type\0".as_ptr()) as *const u8), display_type);
            break '__kf_loop_1;
        }
    }
    return (0 as i32);
}

// source line 2015
unsafe extern "C" fn dp_mst_drm_fixed_connector_init(mut dp_display: *mut dp_display, mut encoder: *mut drm_encoder) -> *mut drm_connector {
    static dp_mst_connector_ops: sde_connector_ops = unsafe { { let mut __init: sde_connector_ops = core::mem::zeroed();
__init.set_info_blob = Some(dp_mst_fixed_connector_set_info_blob);
__init.post_init = Some(dp_mst_connector_post_init);
__init.detect_ctx = Some(dp_mst_fixed_connector_detect);
__init.get_modes = Some(dp_mst_connector_get_modes);
__init.mode_valid = Some(dp_mst_connector_mode_valid);
__init.get_info = Some(dp_connector_get_info);
__init.get_mode_info = Some(dp_mst_connector_get_mode_info);
__init.atomic_best_encoder = Some(dp_mst_fixed_atomic_best_encoder);
__init.atomic_check = Some(dp_mst_connector_atomic_check);
__init.config_hdr = Some(dp_mst_connector_config_hdr);
__init.pre_destroy = Some(dp_mst_connector_pre_destroy);
__init } };
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut rc: i32 = 0 as i32;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]enter\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_drm_fixed_connector_init\0".as_ptr()) as *const u8), (2036 as i32), (8 as i32), (4369 as i32), (3235823343 as u32));
    dev = (*(dp_display)).drm_dev;
    connector = sde_connector_init(dev, encoder, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel), ((dp_display) as *mut core::ffi::c_void), (((&raw const (dp_mst_connector_ops))) as *const sde_connector_ops), (1 as i32), (10 as i32), ((0 as i32)) != 0);
    if IS_ERR_OR_NULL(((connector) as *const core::ffi::c_void)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]mst sde_connector_init failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]mst sde_connector_init failed\n\0".as_ptr()) as *const u8), ((b"dp_mst_drm_fixed_connector_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    }
    rc = (((*(dp_display)).mst_connector_install).unwrap_unchecked())(dp_display, connector);
    if (rc) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]mst connector install failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]mst connector install failed\n\0".as_ptr()) as *const u8), ((b"dp_mst_drm_fixed_connector_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        sde_connector_destroy(connector);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    }
    drm_object_attach_property((((&raw mut (*(connector)).base)) as *mut drm_mode_object), ((*(dev)).mode_config).path_property, (0 as u64));
    drm_object_attach_property((((&raw mut (*(connector)).base)) as *mut drm_mode_object), ((*(dev)).mode_config).tile_property, (0 as u64));
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]add mst fixed connector:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]add mst fixed connector:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id);
            } else {
                (0 as i32);
            }
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_drm_fixed_connector_init\0".as_ptr()) as *const u8), (2066 as i32), (8 as i32), (8738 as i32), ((*(connector)).base).id, (3235823343 as u32));
    return connector;
}

// source line 2071
unsafe extern "C" fn dp_mst_hpd_event_notify(mut mst: *mut dp_mst_private, mut hpd_status: bool) {
    let mut dev: *mut drm_device = (*((*(mst)).dp_display)).drm_dev;
    let mut event_string: [u8; 10] = [72u8, 79u8, 84u8, 80u8, 76u8, 85u8, 71u8, 61u8, 49u8, 0u8];
    let mut status: [u8; 30] = core::mem::zeroed::<[u8; 30]>();
    let mut envp: [*mut u8; 3] = core::mem::zeroed::<[*mut u8; 3]>();
    if hpd_status {
        snprintf((((&raw mut (status))) as *mut u8), (((30 as i32)) as u64), ((b"status=connected\0".as_ptr()) as *const u8));
    } else {
        snprintf((((&raw mut (status))) as *mut u8), (((30 as i32)) as u64), ((b"status=disconnected\0".as_ptr()) as *const u8));
    }
    (*((((&raw mut (envp))) as *mut *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((&raw mut (event_string))) as *mut u8);
    (*((((&raw mut (envp))) as *mut *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((&raw mut (status))) as *mut u8);
    (*((((&raw mut (envp))) as *mut *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    kobject_uevent_env((((&raw mut (*((*((*(dev)).primary)).kdev)).kobj)) as *mut kobject), (((2 as i32)) as u32), (((&raw mut (envp))) as *mut *mut u8));
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d]%s finished. hpd_status:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"dp_mst_hpd_event_notify\0".as_ptr()) as *const u8), ((hpd_status) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]%s finished. hpd_status:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"dp_mst_hpd_event_notify\0".as_ptr()) as *const u8), ((hpd_status) as i32)) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]%s finished. hpd_status:%d\n\0".as_ptr()) as *const u8), ((b"dp_mst_hpd_event_notify\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"dp_mst_hpd_event_notify\0".as_ptr()) as *const u8), ((hpd_status) as i32)) };
            }
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_hpd_event_notify\0".as_ptr()) as *const u8), (2090 as i32), (8 as i32), (8738 as i32), ((hpd_status) as i32), (3235823343 as u32));
}

// source line 2095
unsafe extern "C" fn dp_mst_display_set_mgr_state(mut dp_display: *mut core::ffi::c_void, mut state: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dp: *mut dp_display = ((dp_display) as *mut dp_display);
    let mut mst: *mut dp_mst_private = (((*(dp)).dp_mst_prv_info) as *mut dp_mst_private);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_display_set_mgr_state\0".as_ptr()) as *const u8), (2101 as i32), (8 as i32), (4369 as i32), ((state) as i32), (3235823343 as u32));
    if state {
        (*(mst)).mst_session_state = state;
    }
    dp_mst_clear_edid_cache(((dp) as *mut core::ffi::c_void));
    (*(mst)).mst_fw_cbs = (((&raw const (drm_dp_mst_fw_helper_ops))) as *const dp_drm_mst_fw_helper_ops);
    rc = (((*((*(mst)).mst_fw_cbs)).topology_mgr_set_mst).unwrap_unchecked())((((&raw mut (*(mst)).mst_mgr)) as *mut drm_dp_mst_topology_mgr), state);
    if ((rc) < ((0 as i32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to set topology mgr state to %d. rc %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((state) as i32), rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to set topology mgr state to %d. rc %d\n\0".as_ptr()) as *const u8), ((b"dp_mst_display_set_mgr_state\0".as_ptr()) as *const u8), (*(get_current())).pid, ((state) as i32), rc) };
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_display_set_mgr_state\0".as_ptr()) as *const u8), (2120 as i32), (8 as i32), (8738 as i32), rc, (3235823343 as u32));
    return rc;
}

// source line 2125
unsafe extern "C" fn dp_mst_display_hpd(mut dp_display: *mut core::ffi::c_void, mut hpd_status: bool) {
    let mut dp: *mut dp_display = ((dp_display) as *mut dp_display);
    let mut mst: *mut dp_mst_private = (((*(dp)).dp_mst_prv_info) as *mut dp_mst_private);
    if (!(hpd_status)) {
        (*(mst)).mst_session_state = hpd_status;
    }
    dp_mst_hpd_event_notify(mst, hpd_status);
}

// source line 2143
unsafe extern "C" fn dp_mst_display_hpd_irq(mut dp_display: *mut core::ffi::c_void) {
    let mut rc: i32 = 0 as i32;
    let mut dp: *mut dp_display = ((dp_display) as *mut dp_display);
    let mut mst: *mut dp_mst_private = (((*(dp)).dp_mst_prv_info) as *mut dp_mst_private);
    let mut ack: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut esi: [u8; 14] = core::mem::zeroed::<[u8; 14]>();
    let mut esi_res: u32 = (((8195 as i32)) as u32);
    let mut handled: bool = false;
    if (!((*(mst)).mst_session_state)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]mst_hpd_irq received before mst session start\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]mst_hpd_irq received before mst session start\n\0".as_ptr()) as *const u8), ((b"dp_mst_display_hpd_irq\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    rc = ((drm_dp_dpcd_read(((*(mst)).caps).drm_aux, (((8194 as i32)) as u32), (((((&raw mut (esi))) as *mut u8)) as *mut core::ffi::c_void), (((14 as i32)) as u64))) as i32);
    if ((rc) != ((14 as i32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]dpcd sink status read failed, rlen=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]dpcd sink status read failed, rlen=%d\n\0".as_ptr()) as *const u8), ((b"dp_mst_display_hpd_irq\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
        }
        return;
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst irq: esi1[0x%x] esi2[0x%x] esi3[%x]\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*((((&raw mut (esi))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (esi))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (esi))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst irq: esi1[0x%x] esi2[0x%x] esi3[%x]\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*((((&raw mut (esi))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (esi))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (esi))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    rc = drm_dp_mst_hpd_irq_handle_event((((&raw mut (*(mst)).mst_mgr)) as *mut drm_dp_mst_topology_mgr), (((((&raw mut (esi))) as *mut u8)) as *const u8), (((&raw mut (ack))) as *mut u8), (((&raw mut (handled))) as *mut bool));
    if handled {
        rc = ((drm_dp_dpcd_writeb(((*(mst)).caps).drm_aux, esi_res, (*((((&raw mut (ack))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)))) as i32);
        if ((((((*((((&raw mut (ack))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((32 as i32)))) != 0 {
            dp_mst_clear_edid_cache(((dp) as *mut core::ffi::c_void));
        }
        if ((rc) != ((1 as i32))) {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]dpcd esi_res failed. rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]dpcd esi_res failed. rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_mst_display_hpd_irq\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
        }
        drm_dp_mst_hpd_irq_send_new_request((((&raw mut (*(mst)).mst_mgr)) as *mut drm_dp_mst_topology_mgr));
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst display hpd_irq handled:%d rc:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((handled) as i32), rc);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst display hpd_irq handled:%d rc:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((handled) as i32), rc);
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 2203
unsafe extern "C" fn dp_mst_set_state(mut dp_display: *mut core::ffi::c_void, mut mst_state: u32) {
    let mut dp: *mut dp_display = ((dp_display) as *mut dp_display);
    let mut mst: *mut dp_mst_private = (((*(dp)).dp_mst_prv_info) as *mut dp_mst_private);
    if (!(!(mst).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst not initialized\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst not initialized\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_mst_set_state\0".as_ptr()) as *const u8), (2213 as i32), (8 as i32), (4369 as i32), mst_state, (3235823343 as u32));
    (*(mst)).state = mst_state;
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d]mst power state:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, mst_state);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]mst power state:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, mst_state) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]mst power state:%d\n\0".as_ptr()) as *const u8), ((b"dp_mst_set_state\0".as_ptr()) as *const u8), (*(get_current())).pid, mst_state) };
            }
        }
    }
}

// source line 2218
unsafe extern "C" fn dp_mst_display_set_mst_mode_params(mut dp_display: *mut core::ffi::c_void, mut mode: *mut dp_display_mode) {
    dp_mst_calc_pbn_mode(mode);
}

// source line 2242
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mst_init(mut dp_display: *mut dp_display) -> i32 {
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut conn_base_id: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut install_info: dp_mst_drm_install_info = core::mem::zeroed::<dp_mst_drm_install_info>();
    let mut dp_mst: *mut dp_mst_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_private);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_error: {
        conn_base_id = (0 as i32);
        if (!(!(dp_display).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid params\n\0".as_ptr()) as *const u8), ((b"dp_mst_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return (0 as i32);
        }
        dev = (*(dp_display)).drm_dev;
        dp_mst = ((devm_kzalloc((*(dev)).dev, (4184u64), (3264 as u32))) as *mut dp_mst_private);
        if (!(!(dp_mst).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (install_info).dp_mst_prv_info = ((dp_mst) as *mut core::ffi::c_void);
        (install_info).cbs = (((&raw const (dp_mst_display_cbs))) as *const dp_mst_drm_cbs);
        (((*(dp_display)).mst_install).unwrap_unchecked())(dp_display, (((&raw mut (install_info))) as *mut dp_mst_drm_install_info));
        (((*(dp_display)).get_mst_caps).unwrap_unchecked())(dp_display, (((&raw mut (*(dp_mst)).caps)) as *mut dp_mst_caps));
        if (!(((*(dp_mst)).caps).has_mst)) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]mst not supported\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst not supported\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            return (0 as i32);
        }
        (*(dp_mst)).mst_fw_cbs = (((&raw const (drm_dp_mst_fw_helper_ops))) as *const dp_drm_mst_fw_helper_ops);
        memset((((((&raw mut (*(dp_mst)).mst_mgr)) as *mut drm_dp_mst_topology_mgr)) as *mut core::ffi::c_void), (0 as i32), (1168u64));
        ((*(dp_mst)).mst_mgr).cbs = (((&raw const (dp_mst_drm_cbs))) as *const drm_dp_mst_topology_cbs);
        conn_base_id = ((((*((*(dp_display)).base_connector)).base).id) as i32);
        (*(dp_mst)).dp_display = dp_display;
        {
            __mutex_init((((&raw mut (*(dp_mst)).mst_lock)) as *mut mutex), ((b"&dp_mst->mst_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        {
            __mutex_init((((&raw mut (*(dp_mst)).edid_lock)) as *mut mutex), ((b"&dp_mst->edid_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
        }
        ret = drm_dp_mst_topology_mgr_init((((&raw mut (*(dp_mst)).mst_mgr)) as *mut drm_dp_mst_topology_mgr), dev, ((*(dp_mst)).caps).drm_aux, ((((*(dp_mst)).caps).max_dpcd_transaction_bytes) as i32), ((((*(dp_mst)).caps).max_streams_supported) as i32), conn_base_id);
        if (ret) != 0 {
            {
                {
                    ipc_logging_context__3 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]dp drm mst topology manager init failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]dp drm mst topology manager init failed\n\0".as_ptr()) as *const u8), ((b"dp_mst_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_error;
        }
        (*(dp_mst)).mst_initialized = ((1 as i32)) != 0;
        if (!(((((*(dp_display)).mst_get_fixed_topology_port).unwrap_unchecked())(dp_display, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0)) {
            ((*(dp_mst)).mst_mgr).cbs = (((&raw const (dp_mst_fixed_drm_cbs))) as *const drm_dp_mst_topology_cbs);
        }
        {
            {
                ipc_logging_context__4 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__4, ((b"[i][%-4d]dp drm mst topology manager init completed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]dp drm mst topology manager init completed\n\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                } else {
                    { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]dp drm mst topology manager init completed\n\0".as_ptr()) as *const u8), ((b"dp_mst_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
            }
        }
        return ret;
    } // label: error
    mutex_destroy((((&raw mut (*(dp_mst)).mst_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(dp_mst)).edid_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 2322
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mst_deinit(mut dp_display: *mut dp_display) {
    let mut mst: *mut dp_mst_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_private);
    if (!(!(dp_display).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid params\n\0".as_ptr()) as *const u8), ((b"dp_mst_deinit\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    mst = (((*(dp_display)).dp_mst_prv_info) as *mut dp_mst_private);
    if (!((*(mst)).mst_initialized)) {
        return;
    }
    (((*(dp_display)).mst_uninstall).unwrap_unchecked())(dp_display);
    drm_dp_mst_topology_mgr_destroy((((&raw mut (*(mst)).mst_mgr)) as *mut drm_dp_mst_topology_mgr));
    (*(mst)).mst_initialized = ((0 as i32)) != 0;
    mutex_destroy((((&raw mut (*(mst)).mst_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(mst)).edid_lock)) as *mut mutex));
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d]dp drm mst topology manager deinit completed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]dp drm mst topology manager deinit completed\n\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]dp drm mst topology manager deinit completed\n\0".as_ptr()) as *const u8), ((b"dp_mst_deinit\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
        }
    }
}

