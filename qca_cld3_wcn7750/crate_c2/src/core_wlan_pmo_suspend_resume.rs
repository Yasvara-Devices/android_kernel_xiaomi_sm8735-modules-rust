// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_suspend_resume
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/core/src/wlan_pmo_suspend_resume.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 55
unsafe extern "C" fn pmo_core_get_vdev_dtim_period(mut vdev: *mut wlan_objmgr_vdev) -> u8 {
    let mut dtim_period: u8 = (0 as u8);
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut ret: u32 = (((16 as i32)) as u32);
    psoc = pmo_vdev_get_psoc(vdev);
    {
        psoc_ctx = pmo_psoc_get_priv(psoc);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
            if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
            if ((*(psoc_ctx)).get_dtim_period).is_some() {
                ret = (((*(psoc_ctx)).get_dtim_period).unwrap_unchecked())(pmo_vdev_get_id(vdev), (((&raw mut (dtim_period))) as *mut u8));
            }
        }
    }
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get to dtim period for vdevId %d\0".as_ptr()) as *const u8), ((b"pmo_core_get_vdev_dtim_period\0".as_ptr()) as *const u8), ((pmo_vdev_get_id(vdev)) as i32));
    }
    return dtim_period;
}

// source line 83
unsafe extern "C" fn pmo_core_get_vdev_beacon_interval(mut vdev: *mut wlan_objmgr_vdev) -> u16 {
    let mut beacon_interval: u16 = (0 as u16);
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut ret: u32 = (((16 as i32)) as u32);
    psoc = pmo_vdev_get_psoc(vdev);
    {
        psoc_ctx = pmo_psoc_get_priv(psoc);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
            if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
            if ((*(psoc_ctx)).get_beacon_interval).is_some() {
                ret = (((*(psoc_ctx)).get_beacon_interval).unwrap_unchecked())(pmo_vdev_get_id(vdev), (((&raw mut (beacon_interval))) as *mut u16));
            }
        }
    }
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get beacon interval for vdev id %d\0".as_ptr()) as *const u8), ((b"pmo_core_get_vdev_beacon_interval\0".as_ptr()) as *const u8), ((pmo_vdev_get_id(vdev)) as i32));
    }
    return beacon_interval;
}

// source line 114
unsafe extern "C" fn pmo_core_calculate_listen_interval(mut vdev: *mut wlan_objmgr_vdev, mut vdev_ctx: *mut pmo_vdev_priv_obj, mut listen_interval: *mut u32) -> u32 {
    let mut max_mod_dtim: u32 = 0 as u32;
    let mut max_dtim: u32 = (0 as u32);
    let mut beacon_interval_mod: u32 = 0 as u32;
    let mut psoc_cfg: *mut pmo_psoc_cfg = (((&raw mut (*((*(vdev_ctx)).pmo_psoc_ctx)).psoc_cfg)) as *mut pmo_psoc_cfg);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if ((*(psoc_cfg)).sta_dynamic_dtim) != 0 {
        (*(listen_interval)) = (((*(psoc_cfg)).sta_dynamic_dtim) as u32);
    } else {
        if ((*(psoc_cfg)).sta_teles_dtim) != 0 {
            (*(listen_interval)) = (((*(psoc_cfg)).sta_teles_dtim) as u32);
        } else {
            if ((((((*(psoc_cfg)).sta_mod_dtim) as i32)) != 0) && (((((*(psoc_cfg)).sta_max_li_mod_dtim) as i32)) != 0)) {
                beacon_interval_mod = (({ let __a: i32 = ((pmo_core_get_vdev_beacon_interval(vdev)) as i32); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                if ((beacon_interval_mod) == ((0 as u32))) {
                    beacon_interval_mod = (((1 as i32)) as u32);
                }
                max_dtim = ((((pmo_core_get_vdev_dtim_period(vdev)) as u32)).wrapping_mul(beacon_interval_mod));
                if (!((max_dtim) != 0)) {
                    qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid dtim period\0".as_ptr()) as *const u8), ((b"pmo_core_calculate_listen_interval\0".as_ptr()) as *const u8));
                    return (((4 as i32)) as u32);
                }
                max_mod_dtim = { let __a: u32 = (((*(psoc_cfg)).sta_max_li_mod_dtim) as u32); let __b: u32 = max_dtim; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                if ((max_mod_dtim) <= ((0 as u32))) {
                    max_mod_dtim = (((1 as i32)) as u32);
                }
                if ((max_mod_dtim) >= ((((*(psoc_cfg)).sta_mod_dtim) as u32))) {
                    (*(listen_interval)) = (((((((*(psoc_cfg)).sta_mod_dtim) as i32)).wrapping_mul(((pmo_core_get_vdev_dtim_period(vdev)) as i32)))) as u32);
                } else {
                    (*(listen_interval)) = ((max_mod_dtim).wrapping_mul(((pmo_core_get_vdev_dtim_period(vdev)) as u32)));
                }
            } else {
                if (((0 as u32)) != (ucfg_mlme_get_listen_interval(psoc, ((listen_interval) as *mut i32)))) {
                    qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get value for listen interval\0".as_ptr()) as *const u8), ((b"pmo_core_calculate_listen_interval\0".as_ptr()) as *const u8));
                    (*(listen_interval)) = (((1 as i32)) as u32);
                }
            }
        }
    }
    qdf_trace_msg((((77 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: sta dynamic dtim %d teles dtim %d sta mod dtim %d sta_max_li_mod_dtim %d max_dtim %d\0".as_ptr()) as *const u8), ((b"pmo_core_calculate_listen_interval\0".as_ptr()) as *const u8), (((*(psoc_cfg)).sta_dynamic_dtim) as i32), (((*(psoc_cfg)).sta_teles_dtim) as i32), (((*(psoc_cfg)).sta_mod_dtim) as i32), (((*(psoc_cfg)).sta_max_li_mod_dtim) as i32), max_dtim);
    return (0 as u32);
}

// source line 185
unsafe extern "C" fn pmo_configure_vdev_suspend_params(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut vdev_ctx: *mut pmo_vdev_priv_obj) {
    let mut ret: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut opmode: u32 = pmo_core_get_vdev_op_mode(vdev);
    let mut psoc_cfg: *mut pmo_psoc_cfg = (((&raw mut (*((*(vdev_ctx)).pmo_psoc_ctx)).psoc_cfg)) as *mut pmo_psoc_cfg);
    let mut ito_repeat_count_value: u8 = (0 as u8);
    let mut non_wow_inactivity_time: u32 = 0 as u32;
    let mut wow_inactivity_time: u32 = 0 as u32;
    vdev_id = pmo_vdev_get_id(vdev);
    if (!(((if ((((opmode) == ((0 as u32)))) || (((opmode) == ((((2 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0)) {
        return;
    }
    ret = pmo_tgt_send_vdev_sta_ps_param(vdev, (((3 as i32)) as u32), (((*(psoc_cfg)).wow_data_inactivity_timeout) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to Set wow inactivity timeout vdevId %d\0".as_ptr()) as *const u8), ((b"pmo_configure_vdev_suspend_params\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    ret = pmo_tgt_send_vdev_sta_ps_param(vdev, (((9 as i32)) as u32), (((*(psoc_cfg)).wow_spec_wake_interval) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to Set wow spec wake interval vdevId %d\0".as_ptr()) as *const u8), ((b"pmo_configure_vdev_suspend_params\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    non_wow_inactivity_time = (((200 as i32)) as u32);
    wow_inactivity_time = (((*(psoc_cfg)).wow_data_inactivity_timeout) as u32);
    ito_repeat_count_value = (((({ let __a: u32 = non_wow_inactivity_time; let __b: u32 = wow_inactivity_time; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((*(psoc_cfg)).ito_repeat_count) as u32)))) as u8);
    if (ito_repeat_count_value) != 0 {
        ret = pmo_tgt_send_vdev_sta_ps_param(vdev, (((8 as i32)) as u32), (((*(psoc_cfg)).wow_data_inactivity_timeout) as u32));
    }
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to Set ito repeat count vdevId %d\0".as_ptr()) as *const u8), ((b"pmo_configure_vdev_suspend_params\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 236
unsafe extern "C" fn pmo_configure_vdev_resume_params(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut vdev_ctx: *mut pmo_vdev_priv_obj) {
    let mut ret: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut opmode: u32 = pmo_core_get_vdev_op_mode(vdev);
    __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    vdev_id = pmo_vdev_get_id(vdev);
    if (!(((if ((((opmode) == ((0 as u32)))) || (((opmode) == ((((2 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0)) {
        return;
    }
    ret = pmo_tgt_send_vdev_sta_ps_param(vdev, (((3 as i32)) as u32), ((((*(vdev_ctx)).ps_params).ps_ito) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to Set inactivity timeout vdevId %d\0".as_ptr()) as *const u8), ((b"pmo_configure_vdev_resume_params\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    ret = pmo_tgt_send_vdev_sta_ps_param(vdev, (((9 as i32)) as u32), ((((*(vdev_ctx)).ps_params).spec_wake) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to Set wow spec wake interval vdevId %d\0".as_ptr()) as *const u8), ((b"pmo_configure_vdev_resume_params\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
}

// source line 274
unsafe extern "C" fn pmo_core_set_vdev_suspend_dtim(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut vdev_ctx: *mut pmo_vdev_priv_obj) {
    let mut ret: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut opmode: u32 = pmo_core_get_vdev_op_mode(vdev);
    let mut listen_interval: u32 = (((1 as i32)) as u32);
    vdev_id = pmo_vdev_get_id(vdev);
    if ((((if ((((opmode) == ((0 as u32)))) || (((opmode) == ((((2 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0) && (((((pmo_core_get_vdev_dtim_period(vdev)) as i32)) != ((0 as i32))))) {
        ret = pmo_core_calculate_listen_interval(vdev, vdev_ctx, (((&raw mut (listen_interval))) as *mut u32));
        if ((ret) != ((0 as u32))) {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"Fail to calculate listen interval\0".as_ptr()) as *const u8));
        }
        ret = pmo_tgt_vdev_update_param_req(vdev, (0 as u32), listen_interval);
        if (((0 as u32)) != (ret)) {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"Failed to Set Listen Interval vdevId %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        }
        __qdf_trace_noop((((77 as i32)) as u32), ((b"Set Listen Interval vdevId %d Listen Intv %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), listen_interval);
        pmo_core_vdev_set_restore_dtim(vdev, ((1 as i32)) != 0);
    }
}

// source line 316
#[inline(always)]
unsafe extern "C" fn pmo_is_listen_interval_user_set(mut vdev_ctx: *mut pmo_vdev_priv_obj) -> bool {
    let mut retval: bool = false;
    qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_is_listen_interval_user_set\0".as_ptr()) as *const u8));
    retval = ((((((*(vdev_ctx)).dyn_modulated_dtim_enabled) as i32)) != 0) || (((*(vdev_ctx)).dyn_listen_interval) != 0));
    qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
    return retval;
}

// source line 334
unsafe extern "C" fn pmo_core_set_suspend_dtim(mut psoc: *mut wlan_objmgr_psoc) {
    let mut vdev_id: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut li_offload_support: bool = ((0 as i32)) != 0;
    {
        psoc_ctx = pmo_psoc_get_priv(psoc);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
            if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
            li_offload_support = ((*(psoc_ctx)).caps).li_offload;
        }
    }
    if li_offload_support {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"listen interval offload support is enabled\0".as_ptr()) as *const u8));
    }
    {
        vdev_id = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = vdev_id; let __nv = (__old).wrapping_add(1); vdev_id = __nv; __old }; }
            if !(((((vdev_id) as i32)) < ((6 as i32)))) { break '__kf_loop_2; }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((10 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                continue '__kf_loop_2;
            } else {
                if (((0 as u32)) != (wlan_vdev_is_up(vdev))) {
                    wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
                    continue '__kf_loop_2;
                }
            }
            vdev_ctx = pmo_vdev_get_priv(vdev);
            if (((!(pmo_is_listen_interval_user_set(vdev_ctx)))) && ((!(li_offload_support)))) {
                pmo_core_set_vdev_suspend_dtim(psoc, vdev, vdev_ctx);
            }
            pmo_configure_vdev_suspend_params(psoc, vdev, vdev_ctx);
            wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
        }
    }
}

// source line 377
#[inline(always)]
unsafe extern "C" fn pmo_core_update_wow_bus_suspend(mut psoc: *mut wlan_objmgr_psoc, mut psoc_ctx: *mut pmo_psoc_priv_obj, mut val: i32) {
    qdf_spin_lock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock), ((b"pmo_core_update_wow_bus_suspend\0".as_ptr()) as *const u8));
    ((*(psoc_ctx)).wow).is_wow_bus_suspended = (val) != 0;
    qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock));
    pmo_tgt_psoc_update_wow_bus_suspend_state(psoc, ((val) as u8));
}

// source line 391
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_configure_dynamic_wake_events(mut psoc: *mut wlan_objmgr_psoc) {
    let mut vdev_id: i32 = 0 as i32;
    let mut adapter_type: u32 = 0 as u32;
    let mut enable_mask: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut disable_mask: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut enable_configured: bool = false;
    let mut disable_configured: bool = false;
    {
        vdev_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = vdev_id; let __nv = (__old).wrapping_add(1); vdev_id = __nv; __old }; }
            if !(((vdev_id) < ((6 as i32)))) { break '__kf_loop_1; }
            enable_configured = ((0 as i32)) != 0;
            disable_configured = ((0 as i32)) != 0;
            qdf_mem_zero((((((&raw mut (enable_mask))) as *mut u32)) as *mut core::ffi::c_void), (((16 as u64)) as u32));
            qdf_mem_zero((((((&raw mut (disable_mask))) as *mut u32)) as *mut core::ffi::c_void), (((16 as u64)) as u32));
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((vdev_id) as u8), (((10 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                continue '__kf_loop_1;
            }
            if ucfg_scan_get_pno_in_progress(vdev) {
                if ucfg_scan_get_pno_match(vdev) {
                    pmo_set_wow_event_bitmap((((28 as i32)) as u32), (((4 as i32)) as u32), (((&raw mut (enable_mask))) as *mut u32));
                    enable_configured = ((1 as i32)) != 0;
                } else {
                    pmo_set_wow_event_bitmap((((28 as i32)) as u32), (((4 as i32)) as u32), (((&raw mut (disable_mask))) as *mut u32));
                    disable_configured = ((1 as i32)) != 0;
                }
            }
            adapter_type = pmo_get_vdev_opmode(vdev);
            psoc_ctx = pmo_psoc_get_priv(psoc);
            if ((((((*(psoc_ctx)).psoc_cfg).auto_power_save_fail_mode) == ((((1 as i32)) as u32)))) && (((((adapter_type) == ((0 as u32)))) || (((adapter_type) == ((((2 as i32)) as u32))))))) {
                if ((((*(psoc_ctx)).is_device_in_low_pwr_mode).is_some()) && (((((((*(psoc_ctx)).is_device_in_low_pwr_mode).unwrap_unchecked())(((vdev_id) as u8))) as i32)) != 0)) {
                    pmo_set_wow_event_bitmap((((33 as i32)) as u32), (((4 as i32)) as u32), (((&raw mut (enable_mask))) as *mut u32));
                    enable_configured = ((1 as i32)) != 0;
                }
            }
            if enable_configured {
                pmo_tgt_enable_wow_wakeup_event(vdev, (((&raw mut (enable_mask))) as *mut u32));
            }
            if disable_configured {
                pmo_tgt_disable_wow_wakeup_event(vdev, (((&raw mut (disable_mask))) as *mut u32));
            }
            wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
        }
    }
}

// source line 457
unsafe extern "C" fn pmo_core_enable_runtime_pm_offloads(mut psoc: *mut wlan_objmgr_psoc) {
    let mut vdev_id: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    {
        vdev_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = vdev_id; let __nv = (__old).wrapping_add(1); vdev_id = __nv; __old }; }
            if !(((((vdev_id) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((10 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                continue '__kf_loop_1;
            }
            pmo_register_action_frame_patterns(vdev, (((1 as i32)) as u32));
            wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
        }
    }
}

// source line 474
unsafe extern "C" fn pmo_core_disable_runtime_pm_offloads(mut psoc: *mut wlan_objmgr_psoc) {
    let mut vdev_id: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    {
        vdev_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = vdev_id; let __nv = (__old).wrapping_add(1); vdev_id = __nv; __old }; }
            if !(((((vdev_id) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((10 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                continue '__kf_loop_1;
            }
            pmo_clear_action_frame_patterns(vdev);
            wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
        }
    }
}

// source line 500
unsafe extern "C" fn pmo_core_psoc_configure_suspend(mut psoc: *mut wlan_objmgr_psoc, mut is_runtime_pm: bool) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut tgt_info: *mut hif_target_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_target_info);
    let mut hif_ctx: *mut hif_opaque_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_opaque_softc);
    psoc_ctx = pmo_psoc_get_priv(psoc);
    if is_runtime_pm {
        pmo_core_enable_runtime_pm_offloads(psoc);
    }
    hif_ctx = ((pmo_core_psoc_get_hif_handle(psoc)) as *mut hif_opaque_softc);
    if (!(!(hif_ctx).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid hif ctx\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_configure_suspend\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    tgt_info = hif_get_target_info_handle(hif_ctx);
    if (((((is_runtime_pm) as i32)) != 0) || (((((((*(psoc_ctx)).psoc_cfg).suspend_mode) == ((((2 as i32)) as u32)))) && ((((((*(tgt_info)).target_type) == ((((27 as i32)) as u32)))) || ((((pmo_core_is_wow_applicable(psoc)) as i32)) != 0)))))) {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"WOW Suspend\0".as_ptr()) as *const u8));
        pmo_core_apply_lphb(psoc);
        if (!(is_runtime_pm)) {
            pmo_core_configure_dynamic_wake_events(psoc);
        }
        pmo_core_update_wow_enable(psoc_ctx, ((1 as i32)) != 0);
        pmo_core_update_wow_enable_cmd_sent(psoc_ctx, ((0 as i32)) != 0);
    } else {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"Non WOW PDEV Suspend\0".as_ptr()) as *const u8));
        pmo_core_update_wow_enable(psoc_ctx, ((0 as i32)) != 0);
    }
    if (!(is_runtime_pm)) {
        pmo_core_set_suspend_dtim(psoc);
    }
    pmo_core_update_wow_bus_suspend(psoc, psoc_ctx, (1 as i32));
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 560
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_psoc_user_space_suspend_req(mut psoc: *mut wlan_objmgr_psoc, mut r#type: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        status = wlan_objmgr_psoc_try_get_ref(psoc, (((10 as i32)) as u32));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo cannot get the reference out of psoc\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_user_space_suspend_req\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        status = pmo_core_psoc_configure_suspend(psoc, ((0 as i32)) != 0);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to configure suspend\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_user_space_suspend_req\0".as_ptr()) as *const u8));
        }
        wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
    } // label: out
    return status;
    0 as u32
}

// source line 590
unsafe extern "C" fn pmo_core_set_vdev_resume_dtim(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut vdev_ctx: *mut pmo_vdev_priv_obj) {
    let mut ret: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut opmode: u32 = pmo_core_get_vdev_op_mode(vdev);
    let mut cfg_data_val: i32 = (0 as i32);
    vdev_id = pmo_vdev_get_id(vdev);
    if ((((if ((((opmode) == ((0 as u32)))) || (((opmode) == ((((2 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0) && ((((pmo_core_vdev_get_restore_dtim(vdev)) as i32)) != 0)) {
        if (((0 as u32)) != (ucfg_mlme_get_listen_interval(psoc, (((&raw mut (cfg_data_val))) as *mut i32)))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get value for listen interval\0".as_ptr()) as *const u8), ((b"pmo_core_set_vdev_resume_dtim\0".as_ptr()) as *const u8));
            cfg_data_val = (1 as i32);
        }
        ret = pmo_tgt_vdev_update_param_req(vdev, (0 as u32), ((cfg_data_val) as u32));
        if (((0 as u32)) != (ret)) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to Set Listen Interval vdevId %d\0".as_ptr()) as *const u8), ((b"pmo_core_set_vdev_resume_dtim\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        }
        __qdf_trace_noop((((77 as i32)) as u32), ((b"Set Listen Interval vdevId %d Listen Intv %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), cfg_data_val);
        pmo_core_vdev_set_restore_dtim(vdev, ((0 as i32)) != 0);
    }
}

// source line 628
unsafe extern "C" fn pmo_core_set_resume_dtim(mut psoc: *mut wlan_objmgr_psoc) {
    let mut vdev_id: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut li_offload_support: bool = ((0 as i32)) != 0;
    {
        psoc_ctx = pmo_psoc_get_priv(psoc);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
            if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
            li_offload_support = ((*(psoc_ctx)).caps).li_offload;
        }
    }
    if li_offload_support {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"listen interval offload support is enabled\0".as_ptr()) as *const u8));
    }
    {
        vdev_id = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = vdev_id; let __nv = (__old).wrapping_add(1); vdev_id = __nv; __old }; }
            if !(((((vdev_id) as i32)) < ((6 as i32)))) { break '__kf_loop_2; }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((10 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                continue '__kf_loop_2;
            }
            vdev_ctx = pmo_vdev_get_priv(vdev);
            if (((!(pmo_is_listen_interval_user_set(vdev_ctx)))) && ((!(li_offload_support)))) {
                pmo_core_set_vdev_resume_dtim(psoc, vdev, vdev_ctx);
            }
            pmo_configure_vdev_resume_params(psoc, vdev, vdev_ctx);
            wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
        }
    }
}

// source line 669
unsafe extern "C" fn pmo_unpause_all_vdev(mut psoc: *mut wlan_objmgr_psoc, mut psoc_ctx: *mut pmo_psoc_priv_obj) {
    let mut vdev_id: u8 = 0 as u8;
    {
        vdev_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = vdev_id; let __nv = (__old).wrapping_add(1); vdev_id = __nv; __old }; }
            if !(((((vdev_id) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
            if (pmo_core_vdev_get_pause_bitmap(psoc_ctx, vdev_id)) != 0 {
                cdp_fc_vdev_unpause(((pmo_core_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t), vdev_id, (4294967295 as u32), (0 as u32));
                if ((*(psoc_ctx)).pause_bitmap_notifier).is_some() {
                    (((*(psoc_ctx)).pause_bitmap_notifier).unwrap_unchecked())(vdev_id, (0 as u16));
                }
            }
        }
    }
}

// source line 702
unsafe extern "C" fn pmo_core_psoc_configure_resume(mut psoc: *mut wlan_objmgr_psoc, mut is_runtime_pm: bool) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    if is_runtime_pm {
        pmo_core_disable_runtime_pm_offloads(psoc);
    }
    if (!(is_runtime_pm)) {
        pmo_core_set_resume_dtim(psoc);
    }
    pmo_core_update_wow_bus_suspend(psoc, psoc_ctx, (0 as i32));
    pmo_unpause_all_vdev(psoc, psoc_ctx);
    return (0 as u32);
}

// source line 724
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_psoc_user_space_resume_req(mut psoc: *mut wlan_objmgr_psoc, mut r#type: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        status = (0 as u32);
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        status = wlan_objmgr_psoc_try_get_ref(psoc, (((10 as i32)) as u32));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo cannot get the reference out of psoc\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_user_space_resume_req\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        status = pmo_core_psoc_configure_resume(psoc, ((0 as i32)) != 0);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to configure resume\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_user_space_resume_req\0".as_ptr()) as *const u8));
        }
        wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 758
unsafe extern "C" fn pmo_core_enable_wow_in_fw(mut psoc: *mut wlan_objmgr_psoc, mut psoc_ctx: *mut pmo_psoc_priv_obj, mut wow_params: *mut pmo_wow_enable_params, mut r#type: u32) -> u32 {
    let mut host_credits: i32 = 0 as i32;
    let mut wmi_pending_cmds: i32 = 0 as i32;
    let mut param: pmo_wow_cmd_params = core::mem::zeroed::<pmo_wow_cmd_params>();
    let mut psoc_cfg: *mut pmo_psoc_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_cfg);
    let mut status: u32 = 0 as u32;
    let mut hif_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut reason_code: u16 = 0 as u16;
    '__lbl_out: {
        param = { let mut __init: pmo_wow_cmd_params = core::mem::zeroed();
__init.enable = ((0 as i32)) != 0;
__init };
        psoc_cfg = (((&raw mut (*(psoc_ctx)).psoc_cfg)) as *mut pmo_psoc_cfg);
        hif_ctx = pmo_core_psoc_get_hif_handle(psoc);
        qdf_event_reset((((&raw mut ((*(psoc_ctx)).wow).target_suspend)) as *mut qdf_evt));
        pmo_core_set_wow_nack(psoc_ctx, ((0 as i32)) != 0, (0 as u16));
        host_credits = pmo_tgt_psoc_get_host_credits(psoc);
        wmi_pending_cmds = pmo_tgt_psoc_get_pending_cmnds(psoc);
        __qdf_trace_noop((((77 as i32)) as u32), ((b"Credits:%d; Pending_Cmds: %d\0".as_ptr()) as *const u8), host_credits, wmi_pending_cmds);
        (param).enable = ((1 as i32)) != 0;
        if (*(wow_params)).is_unit_test {
            (param).flags = (((4 as i32)) as u32);
        }
        let __kf_sw_s_1: usize = match (((*(wow_params)).interface_pause) as i128) {
            0 => 1,
            1 => 2,
            2 => 3,
            _ => 0,
        };
        '__kf_sw_1: {
            if __kf_sw_s_1 <= 0 {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid interface pause setting: %d\0".as_ptr()) as *const u8), ((b"pmo_core_enable_wow_in_fw\0".as_ptr()) as *const u8), (*(wow_params)).interface_pause);
            }
            if __kf_sw_s_1 <= 1 {
                (param).can_suspend_link = htc_can_suspend_link(((pmo_core_psoc_get_htc_handle(psoc)) as *mut opaque_htc_handle));
                break '__kf_sw_1;
            }
            if __kf_sw_s_1 <= 2 {
                (param).can_suspend_link = ((1 as i32)) != 0;
                break '__kf_sw_1;
            }
            if __kf_sw_s_1 <= 3 {
                (param).can_suspend_link = ((0 as i32)) != 0;
                break '__kf_sw_1;
            }
        }
        let __kf_sw_s_2: usize = match (((*(wow_params)).resume_trigger) as i128) {
            0 => 1,
            2 => 2,
            1 => 3,
            _ => 0,
        };
        '__kf_sw_2: {
            if __kf_sw_s_2 <= 0 {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid resume trigger setting: %d\0".as_ptr()) as *const u8), ((b"pmo_core_enable_wow_in_fw\0".as_ptr()) as *const u8), (*(wow_params)).resume_trigger);
            }
            if __kf_sw_s_2 <= 2 {
                break '__kf_sw_2;
            }
            if __kf_sw_s_2 <= 3 {
                { let __lp = ((&raw mut (param).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
                break '__kf_sw_2;
            }
        }
        if (((((((((*(psoc_ctx)).psoc_cfg).d0_wow_supported) as i32)) != 0) && ((!(((*(psoc_ctx)).caps).unified_wow))))) && ((!((param).can_suspend_link)))) {
            ((*(psoc_ctx)).wow).wow_state = (((1 as i32)) as u32);
        } else {
            if (param).can_suspend_link {
                ((*(psoc_ctx)).wow).wow_state = (((3 as i32)) as u32);
            } else {
                ((*(psoc_ctx)).wow).wow_state = (((2 as i32)) as u32);
            }
        }
        if htc_can_suspend_link(((pmo_core_psoc_get_htc_handle(psoc)) as *mut opaque_htc_handle)) {
            if qdf_is_drv_connected() {
                qdf_trace_msg((((77 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: drv wow is enabled\0".as_ptr()) as *const u8), ((b"pmo_core_enable_wow_in_fw\0".as_ptr()) as *const u8));
                { let __lp = ((&raw mut (param).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
            } else {
                __qdf_trace_noop((((77 as i32)) as u32), ((b"non-drv wow is enabled\0".as_ptr()) as *const u8));
            }
        } else {
            qdf_trace_msg((((77 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Prevent link down, non-drv wow is enabled\0".as_ptr()) as *const u8), ((b"pmo_core_enable_wow_in_fw\0".as_ptr()) as *const u8));
            if !(hif_ctx).is_null() {
                hif_rtpm_print_prevent_list();
                htc_log_link_user_votes();
            }
        }
        if (*(wow_params)).is_unit_test {
            qdf_trace_msg((((77 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Unit test WoW, force DRV mode\0".as_ptr()) as *const u8), ((b"pmo_core_enable_wow_in_fw\0".as_ptr()) as *const u8));
            { let __lp = ((&raw mut (param).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
        }
        pmo_set_wow_suspend_type(psoc, r#type);
        if ((r#type) == ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: system suspend wow\0".as_ptr()) as *const u8), ((b"pmo_core_enable_wow_in_fw\0".as_ptr()) as *const u8));
            { let __lp = ((&raw mut (param).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u32))); *__lp = __nv; __nv };
        } else {
            if ((r#type) == ((((2 as i32)) as u32))) {
                qdf_trace_msg((((77 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: unit test wow suspend\0".as_ptr()) as *const u8), ((b"pmo_core_enable_wow_in_fw\0".as_ptr()) as *const u8));
            } else {
                __qdf_trace_noop((((77 as i32)) as u32), ((b"RTPM wow\0".as_ptr()) as *const u8));
            }
        }
        if (*(psoc_cfg)).is_mod_dtim_on_sys_suspend_enabled {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"mod DTIM enabled\0".as_ptr()) as *const u8));
            { let __lp = ((&raw mut (param).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u32))); *__lp = __nv; __nv };
        }
        if (*(psoc_cfg)).is_teles_dtim_only_on_sys_suspend_enabled {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"teles DTIM enabled\0".as_ptr()) as *const u8));
            { let __lp = ((&raw mut (param).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((512 as i32)) as u32))); *__lp = __nv; __nv };
        }
        if (*(psoc_cfg)).sta_forced_dtim {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"forced DTIM enabled\0".as_ptr()) as *const u8));
            { let __lp = ((&raw mut (param).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u32))); *__lp = __nv; __nv };
        }
        status = pmo_tgt_psoc_send_wow_enable_req(psoc, (((&raw mut (param))) as *mut pmo_wow_cmd_params));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to enable wow in fw\0".as_ptr()) as *const u8), ((b"pmo_core_enable_wow_in_fw\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        pmo_tgt_update_target_suspend_flag(psoc, (((1 as i32)) as u8));
        status = qdf_wait_for_event_completion((((&raw mut ((*(psoc_ctx)).wow).target_suspend)) as *mut qdf_evt), (((4000 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            if !(hif_ctx).is_null() {
                hif_display_ctrl_traffic_pipes_state(((hif_ctx) as *mut hif_opaque_softc));
                hif_display_latest_desc_hist(((hif_ctx) as *mut hif_opaque_softc));
            }
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to receive WoW Enable Ack from FW\0".as_ptr()) as *const u8), ((b"pmo_core_enable_wow_in_fw\0".as_ptr()) as *const u8));
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Credits:%d; Pending_Cmds: %d\0".as_ptr()) as *const u8), ((b"pmo_core_enable_wow_in_fw\0".as_ptr()) as *const u8), pmo_tgt_psoc_get_host_credits(psoc), pmo_tgt_psoc_get_pending_cmnds(psoc));
            if (!((((*(psoc_ctx)).wow).target_suspend).force_set)) {
                pmo_tgt_psoc_set_wow_enable_ack_failed(psoc);
                __qdf_trigger_self_recovery(((psoc) as *mut core::ffi::c_void), (((8 as i32)) as u32), ((b"pmo_core_enable_wow_in_fw\0".as_ptr()) as *const u8), (((893 as i32)) as u32));
            }
            pmo_tgt_update_target_suspend_flag(psoc, (0 as u8));
            break '__lbl_out;
        }
        if pmo_core_get_wow_nack(psoc_ctx) {
            reason_code = pmo_core_get_wow_reason_code(psoc_ctx);
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FW not ready to WOW reason code: %d\0".as_ptr()) as *const u8), ((b"pmo_core_enable_wow_in_fw\0".as_ptr()) as *const u8), ((reason_code) as i32));
            pmo_tgt_update_target_suspend_flag(psoc, (0 as u8));
            status = (((3 as i32)) as u32);
            break '__lbl_out;
        }
        pmo_tgt_update_target_suspend_acked_flag(psoc, (((1 as i32)) as u8));
        host_credits = pmo_tgt_psoc_get_host_credits(psoc);
        wmi_pending_cmds = pmo_tgt_psoc_get_pending_cmnds(psoc);
        if ((host_credits) < ((1 as i32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No Credits after HTC ACK:%d, pending_cmds:%d,cannot resume back\0".as_ptr()) as *const u8), ((b"pmo_core_enable_wow_in_fw\0".as_ptr()) as *const u8), host_credits, wmi_pending_cmds);
            htc_dump_counter_info(((pmo_core_psoc_get_htc_handle(psoc)) as *mut opaque_htc_handle));
            __qdf_trigger_self_recovery(((psoc) as *mut core::ffi::c_void), (((22 as i32)) as u32), ((b"pmo_core_enable_wow_in_fw\0".as_ptr()) as *const u8), (((916 as i32)) as u32));
        }
        __qdf_trace_noop((((77 as i32)) as u32), ((b"WOW enabled successfully in fw: credits:%d pending_cmds: %d\0".as_ptr()) as *const u8), host_credits, wmi_pending_cmds);
        pmo_set_wow_suspend_type(psoc, (((3 as i32)) as u32));
        hif_latency_detect_timer_stop(((pmo_core_psoc_get_hif_handle(psoc)) as *mut hif_opaque_softc));
        if ((hif_rtpm_get_autosuspend_delay()) == ((1200 as i32))) {
            hif_rtpm_restore_autosuspend_delay();
        }
        pmo_core_update_wow_enable_cmd_sent(psoc_ctx, ((1 as i32)) != 0);
    } // label: out
    return status;
    0 as u32
}

// source line 934
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_psoc_suspend_target(mut psoc: *mut wlan_objmgr_psoc, mut disable_target_intr: i32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut param: pmo_suspend_params = core::mem::zeroed::<pmo_suspend_params>();
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut dp_soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_out: {
        dp_soc = pmo_core_psoc_get_dp_handle(psoc);
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        psoc_ctx = pmo_psoc_get_priv(psoc);
        cdp_process_target_suspend_req(((dp_soc) as *mut cdp_soc_t), (0 as u8));
        qdf_event_reset((((&raw mut ((*(psoc_ctx)).wow).target_suspend)) as *mut qdf_evt));
        (param).disable_target_intr = ((disable_target_intr) as u8);
        status = pmo_tgt_psoc_send_supend_req(psoc, (((&raw mut (param))) as *mut pmo_suspend_params));
        if ((status) != ((0 as u32))) {
            break '__lbl_out;
        }
        pmo_tgt_update_target_suspend_flag(psoc, (((1 as i32)) as u8));
        status = qdf_wait_for_event_completion((((&raw mut ((*(psoc_ctx)).wow).target_suspend)) as *mut qdf_evt), (((4000 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get ACK from firmware for pdev suspend\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_suspend_target\0".as_ptr()) as *const u8));
            pmo_tgt_update_target_suspend_flag(psoc, (0 as u8));
            if (!((((*(psoc_ctx)).wow).target_suspend).force_set)) {
                __qdf_trigger_self_recovery(((psoc) as *mut core::ffi::c_void), (((8 as i32)) as u32), ((b"pmo_core_psoc_suspend_target\0".as_ptr()) as *const u8), (((961 as i32)) as u32));
            }
        } else {
            pmo_tgt_update_target_suspend_acked_flag(psoc, (((1 as i32)) as u8));
        }
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 972
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_psoc_bus_suspend_req(mut psoc: *mut wlan_objmgr_psoc, mut r#type: u32, mut wow_params: *mut pmo_wow_enable_params) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut wow_mode_selected: bool = false;
    let mut begin: u64 = 0 as u64;
    let mut end: u64 = 0 as u64;
    '__lbl_out: {
        wow_mode_selected = ((0 as i32)) != 0;
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_bus_suspend_req\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        if (!(!(wow_params).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wow_params is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_bus_suspend_req\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        status = wlan_objmgr_psoc_try_get_ref(psoc, (((10 as i32)) as u32));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo cannot get the reference out of psoc\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_bus_suspend_req\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        psoc_ctx = pmo_psoc_get_priv(psoc);
        wow_mode_selected = pmo_core_is_wow_enabled(psoc_ctx);
        begin = qdf_get_log_timestamp_usecs();
        if wow_mode_selected {
            status = pmo_core_enable_wow_in_fw(psoc, psoc_ctx, wow_params, r#type);
        } else {
            status = pmo_core_psoc_suspend_target(psoc, (0 as i32));
        }
        end = qdf_get_log_timestamp_usecs();
        __qdf_trace_noop((((77 as i32)) as u32), ((b"fw took total time %lu microseconds to enable wow\0".as_ptr()) as *const u8), ((end).wrapping_sub(begin)));
        wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
    } // label: out
    return status;
    0 as u32
}

// source line 1019
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_txrx_suspend(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pmo_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut hif_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut dp_soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        status = wlan_objmgr_psoc_try_get_ref(psoc, (((10 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo cannot get the reference out of psoc\0".as_ptr()) as *const u8), ((b"pmo_core_txrx_suspend\0".as_ptr()) as *const u8));
            return status;
        }
        pmo_ctx = pmo_psoc_get_priv(psoc);
        if ((pmo_core_get_wow_state(pmo_ctx)) != ((((3 as i32)) as u32))) {
            break '__lbl_out;
        }
        hif_ctx = pmo_core_psoc_get_hif_handle(psoc);
        dp_soc = pmo_core_psoc_get_dp_handle(psoc);
        if (((!(!(hif_ctx).is_null()))) || ((!(!(dp_soc).is_null())))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ctx hif: %pK, dp: %pK\0".as_ptr()) as *const u8), ((b"pmo_core_txrx_suspend\0".as_ptr()) as *const u8), hif_ctx, dp_soc);
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        ret = hif_disable_grp_irqs(((hif_ctx) as *mut hif_opaque_softc));
        if (((ret) != 0) && (((ret) != (((95 as i32)).wrapping_neg())))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Prevent suspend, failed to disable grp irqs: %d\0".as_ptr()) as *const u8), ((b"pmo_core_txrx_suspend\0".as_ptr()) as *const u8), ret);
            status = qdf_status_from_os_return(ret);
            break '__lbl_out;
        }
        if ((ret) == (((95 as i32)).wrapping_neg())) {
            if (!(cdp_display_txrx_hw_info(((dp_soc) as *mut cdp_soc_t)))) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Prevent suspend, ring not empty\0".as_ptr()) as *const u8), ((b"pmo_core_txrx_suspend\0".as_ptr()) as *const u8));
                status = (((3 as i32)) as u32);
            }
            break '__lbl_out;
        }
        status = cdp_drain_txrx(((dp_soc) as *mut cdp_soc_t), (0 as u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Prevent suspend unable to drain txrx status:%u\0".as_ptr()) as *const u8), ((b"pmo_core_txrx_suspend\0".as_ptr()) as *const u8), status);
            ret = hif_enable_grp_irqs(((hif_ctx) as *mut hif_opaque_softc));
            if (((ret) != 0) && (((ret) != (((95 as i32)).wrapping_neg())))) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to enable grp irqs: %d\0".as_ptr()) as *const u8), ((b"pmo_core_txrx_suspend\0".as_ptr()) as *const u8), ret);
                __qdf_trigger_self_recovery(((psoc) as *mut core::ffi::c_void), (((43 as i32)) as u32), ((b"pmo_core_txrx_suspend\0".as_ptr()) as *const u8), (((1072 as i32)) as u32));
            }
            break '__lbl_out;
        }
        ((*(pmo_ctx)).wow).txrx_suspended = ((1 as i32)) != 0;
    } // label: out
    wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
    return status;
    0 as u32
}

// source line 1083
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_txrx_resume(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pmo_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut hif_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        status = wlan_objmgr_psoc_try_get_ref(psoc, (((10 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo cannot get the reference out of psoc\0".as_ptr()) as *const u8), ((b"pmo_core_txrx_resume\0".as_ptr()) as *const u8));
            return status;
        }
        pmo_ctx = pmo_psoc_get_priv(psoc);
        if (!(((*(pmo_ctx)).wow).txrx_suspended)) {
            break '__lbl_out;
        }
        hif_ctx = pmo_core_psoc_get_hif_handle(psoc);
        if (!(!(hif_ctx).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid hif ctx\0".as_ptr()) as *const u8), ((b"pmo_core_txrx_resume\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        ret = hif_enable_grp_irqs(((hif_ctx) as *mut hif_opaque_softc));
        if (((ret) != 0) && (((ret) != (((95 as i32)).wrapping_neg())))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to enable grp irqs: %d\0".as_ptr()) as *const u8), ((b"pmo_core_txrx_resume\0".as_ptr()) as *const u8), ret);
            status = qdf_status_from_os_return(ret);
            break '__lbl_out;
        }
        ((*(pmo_ctx)).wow).txrx_suspended = ((0 as i32)) != 0;
    } // label: out
    wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
    return status;
    0 as u32
}

// source line 1127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_psoc_bus_runtime_suspend(mut psoc: *mut wlan_objmgr_psoc, mut pld_cb: Option<unsafe extern "C" fn() -> i32>) -> u32 {
    let mut hif_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut dp_soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut pdev_id: u8 = 0 as u8;
    let mut htc_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut wow_params: pmo_wow_enable_params = core::mem::zeroed::<pmo_wow_enable_params>();
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut begin: u64 = 0 as u64;
    let mut end: u64 = 0 as u64;
    let mut pending: i32 = 0 as i32;
    let mut condition: i32 = 0 as i32;
    let mut condition__1: i32 = 0 as i32;
    let mut condition__2: i32 = 0 as i32;
    let mut condition__3: i32 = 0 as i32;
    let mut condition__4: i32 = 0 as i32;
    let mut condition__5: i32 = 0 as i32;
    let mut condition__6: i32 = 0 as i32;
    '__lbl_out: {
        '__lbl_dec_psoc_ref: {
            '__lbl_runtime_failure: {
                '__lbl_dp_runtime_resume: {
                    '__lbl_resume_htc: {
                        '__lbl_pmo_resume_configure: {
                            '__lbl_pmo_bus_resume: {
                                '__lbl_resume_hif: {
                                    '__lbl_resume_txrx: {
                                        wow_params = { let mut __init: pmo_wow_enable_params = core::mem::zeroed();
__init.is_unit_test = ((0 as i32)) != 0;
__init };
                                        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
                                        if (!(!(psoc).is_null())) {
                                            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_bus_runtime_suspend\0".as_ptr()) as *const u8));
                                            status = (((4 as i32)) as u32);
                                            break '__lbl_out;
                                        }
                                        status = wlan_objmgr_psoc_try_get_ref(psoc, (((10 as i32)) as u32));
                                        if ((status) != ((0 as u32))) {
                                            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo cannot get the reference out of psoc\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_bus_runtime_suspend\0".as_ptr()) as *const u8));
                                            break '__lbl_out;
                                        }
                                        hif_ctx = pmo_core_psoc_get_hif_handle(psoc);
                                        dp_soc = pmo_core_psoc_get_dp_handle(psoc);
                                        pdev_id = pmo_core_psoc_get_txrx_handle(psoc);
                                        htc_ctx = pmo_core_psoc_get_htc_handle(psoc);
                                        if (((((((!(!(hif_ctx).is_null()))) || ((!(!(dp_soc).is_null()))))) || ((!(!(htc_ctx).is_null()))))) || (((((pdev_id) as i32)) == ((255 as i32))))) {
                                            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid hif: %pK, dp: %pK, pdev_id: %d, htc: %pK\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_bus_runtime_suspend\0".as_ptr()) as *const u8), hif_ctx, dp_soc, ((pdev_id) as i32), htc_ctx);
                                            status = (((4 as i32)) as u32);
                                            break '__lbl_dec_psoc_ref;
                                        }
                                        (wow_params).interface_pause = (((1 as i32)) as u32);
                                        (wow_params).resume_trigger = (((2 as i32)) as u32);
                                        ret = hif_pre_runtime_suspend(((hif_ctx) as *mut hif_opaque_softc));
                                        if (ret) != 0 {
                                            status = qdf_status_from_os_return(ret);
                                            break '__lbl_runtime_failure;
                                        }
                                        status = wlan_dp_runtime_suspend(((dp_soc) as *mut cdp_soc_t), pdev_id);
                                        if ((status) != ((0 as u32))) {
                                            break '__lbl_runtime_failure;
                                        }
                                        ret = htc_runtime_suspend(((htc_ctx) as *mut opaque_htc_handle));
                                        if (ret) != 0 {
                                            status = qdf_status_from_os_return(ret);
                                            break '__lbl_dp_runtime_resume;
                                        }
                                        status = pmo_tgt_psoc_set_runtime_pm_inprogress(psoc, ((1 as i32)) != 0);
                                        if ((status) != ((0 as u32))) {
                                            break '__lbl_resume_htc;
                                        }
                                        status = pmo_core_psoc_configure_suspend(psoc, ((1 as i32)) != 0);
                                        if ((status) != ((0 as u32))) {
                                            break '__lbl_resume_htc;
                                        }
                                        status = pmo_core_psoc_bus_suspend_req(psoc, (((1 as i32)) as u32), (((&raw mut (wow_params))) as *mut pmo_wow_enable_params));
                                        if ((status) != ((0 as u32))) {
                                            break '__lbl_pmo_resume_configure;
                                        }
                                        ret = hif_runtime_suspend(((hif_ctx) as *mut hif_opaque_softc));
                                        if (ret) != 0 {
                                            status = qdf_status_from_os_return(ret);
                                            break '__lbl_pmo_bus_resume;
                                        }
                                        status = pmo_core_txrx_suspend(psoc);
                                        if (((0 as u32)) != (status)) {
                                            break '__lbl_resume_hif;
                                        }
                                        pending = cdp_rx_get_pending(((__cds_get_context((((71 as i32)) as u32), ((b"pmo_core_psoc_bus_runtime_suspend\0".as_ptr()) as *const u8))) as *mut cdp_soc_t));
                                        if (pending) != 0 {
                                            __qdf_trace_noop((((77 as i32)) as u32), ((b"Prevent suspend, RX frame pending %d\0".as_ptr()) as *const u8), pending);
                                            status = (((8 as i32)) as u32);
                                            break '__lbl_resume_txrx;
                                        }
                                        if (pld_cb).is_some() {
                                            begin = qdf_get_log_timestamp_usecs();
                                            ret = ((pld_cb).unwrap_unchecked())();
                                            end = qdf_get_log_timestamp_usecs();
                                            __qdf_trace_noop((((77 as i32)) as u32), ((b"runtime pci bus suspend took total time %lu microseconds\0".as_ptr()) as *const u8), ((end).wrapping_sub(begin)));
                                            if (ret) != 0 {
                                                status = qdf_status_from_os_return(ret);
                                                break '__lbl_resume_txrx;
                                            }
                                        }
                                        if ((hif_pm_get_wake_irq_type(((hif_ctx) as *mut hif_opaque_softc))) == ((((2 as i32)) as u32))) {
                                            hif_rtpm_suspend_lock();
                                            psoc_ctx = pmo_psoc_get_priv(psoc);
                                            if (pmo_core_get_wow_initial_wake_up(psoc_ctx)) != 0 {
                                                hif_rtpm_suspend_unlock();
                                                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Target wake up received before suspend completion\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_bus_runtime_suspend\0".as_ptr()) as *const u8));
                                                status = (((8 as i32)) as u32);
                                                break '__lbl_resume_txrx;
                                            }
                                            hif_process_runtime_suspend_success();
                                            hif_rtpm_suspend_unlock();
                                        } else {
                                            hif_process_runtime_suspend_success();
                                        }
                                        if (hif_try_prevent_ep_vote_access(((hif_ctx) as *mut hif_opaque_softc))) != 0 {
                                            __qdf_trace_noop((((77 as i32)) as u32), ((b"Prevent suspend, ep work pending\0".as_ptr()) as *const u8));
                                            status = (((8 as i32)) as u32);
                                            break '__lbl_resume_txrx;
                                        }
                                        break '__lbl_dec_psoc_ref;
                                    } // label: resume_txrx
                                    { let mut condition: i32 = (((((0 as u32)) != (pmo_core_txrx_resume(psoc)))) as i32);
if (((condition) != 0) && ((!(qdf_is_fw_down())))) {
    {
    }
}
 };
                                } // label: resume_hif
                                { let mut condition__1: i32 = hif_runtime_resume(((hif_ctx) as *mut hif_opaque_softc));
if (((condition__1) != 0) && ((!(qdf_is_fw_down())))) {
    {
    }
}
 };
                            } // label: pmo_bus_resume
                            { let mut condition__2: i32 = (((((0 as u32)) != (pmo_core_psoc_bus_resume_req(psoc, (((1 as i32)) as u32))))) as i32);
if (((condition__2) != 0) && ((!(qdf_is_fw_down())))) {
    {
    }
}
 };
                        } // label: pmo_resume_configure
                        { let mut condition__3: i32 = (((((0 as u32)) != (pmo_core_psoc_configure_resume(psoc, ((1 as i32)) != 0)))) as i32);
if (((condition__3) != 0) && ((!(qdf_is_fw_down())))) {
    {
    }
}
 };
                    } // label: resume_htc
                    { let mut condition__4: i32 = (((((0 as u32)) != (pmo_tgt_psoc_set_runtime_pm_inprogress(psoc, ((0 as i32)) != 0)))) as i32);
if (((condition__4) != 0) && ((!(qdf_is_fw_down())))) {
    {
    }
}
 };
                } // label: dp_runtime_resume
                { let mut condition__5: i32 = (((((0 as u32)) != (wlan_dp_runtime_resume(((dp_soc) as *mut cdp_soc_t), pdev_id)))) as i32);
if (((condition__5) != 0) && ((!(qdf_is_fw_down())))) {
    {
    }
}
 };
            } // label: runtime_failure
            hif_process_runtime_suspend_failure();
            { let mut condition__6: i32 = htc_runtime_resume(((htc_ctx) as *mut opaque_htc_handle));
if (((condition__6) != 0) && ((!(qdf_is_fw_down())))) {
    {
    }
}
 };
        } // label: dec_psoc_ref
        wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 1298
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_psoc_bus_runtime_resume(mut psoc: *mut wlan_objmgr_psoc, mut pld_cb: Option<unsafe extern "C" fn() -> i32>) -> u32 {
    let mut ret: i32 = 0 as i32;
    let mut hif_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut dp_soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut pdev_id: u8 = 0 as u8;
    let mut htc_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    let mut begin: u64 = 0 as u64;
    let mut end: u64 = 0 as u64;
    '__lbl_out: {
        '__lbl_dec_psoc_ref: {
            '__lbl_fail: {
                __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
                if (!(!(psoc).is_null())) {
                    qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_bus_runtime_resume\0".as_ptr()) as *const u8));
                    status = (((4 as i32)) as u32);
                    break '__lbl_out;
                }
                status = wlan_objmgr_psoc_try_get_ref(psoc, (((10 as i32)) as u32));
                if ((status) != ((0 as u32))) {
                    qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo cannot get the reference out of psoc\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_bus_runtime_resume\0".as_ptr()) as *const u8));
                    break '__lbl_out;
                }
                hif_ctx = pmo_core_psoc_get_hif_handle(psoc);
                dp_soc = pmo_core_psoc_get_dp_handle(psoc);
                pdev_id = pmo_core_psoc_get_txrx_handle(psoc);
                htc_ctx = pmo_core_psoc_get_htc_handle(psoc);
                if (((((((!(!(hif_ctx).is_null()))) || ((!(!(dp_soc).is_null()))))) || ((!(!(htc_ctx).is_null()))))) || (((((pdev_id) as i32)) == ((255 as i32))))) {
                    qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid hif: %pK, dp: %pK, pdev_id: %d, htc: %pK\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_bus_runtime_resume\0".as_ptr()) as *const u8), hif_ctx, dp_soc, ((pdev_id) as i32), htc_ctx);
                    status = (((4 as i32)) as u32);
                    break '__lbl_dec_psoc_ref;
                }
                hif_pre_runtime_resume();
                if (pld_cb).is_some() {
                    begin = qdf_get_log_timestamp_usecs();
                    ret = ((pld_cb).unwrap_unchecked())();
                    end = qdf_get_log_timestamp_usecs();
                    __qdf_trace_noop((((77 as i32)) as u32), ((b"pci bus resume took total time %lu microseconds\0".as_ptr()) as *const u8), ((end).wrapping_sub(begin)));
                    if (ret) != 0 {
                        status = (((16 as i32)) as u32);
                        break '__lbl_fail;
                    }
                }
                if (hif_runtime_resume(((hif_ctx) as *mut hif_opaque_softc))) != 0 {
                    status = (((16 as i32)) as u32);
                    break '__lbl_fail;
                }
                status = pmo_core_psoc_bus_resume_req(psoc, (((1 as i32)) as u32));
                if ((status) != ((0 as u32))) {
                    break '__lbl_fail;
                }
                status = pmo_core_txrx_resume(psoc);
                if (((0 as u32)) != (status)) {
                    break '__lbl_fail;
                }
                hif_process_runtime_resume_linkup();
                status = pmo_core_psoc_configure_resume(psoc, ((1 as i32)) != 0);
                if ((status) != ((0 as u32))) {
                    break '__lbl_fail;
                }
                status = pmo_tgt_psoc_set_runtime_pm_inprogress(psoc, ((0 as i32)) != 0);
                if ((status) != ((0 as u32))) {
                    break '__lbl_fail;
                }
                hif_process_runtime_resume_success();
                if (htc_runtime_resume(((htc_ctx) as *mut opaque_htc_handle))) != 0 {
                    status = (((16 as i32)) as u32);
                    break '__lbl_fail;
                }
                status = wlan_dp_runtime_resume(((dp_soc) as *mut cdp_soc_t), pdev_id);
                if ((status) != ((0 as u32))) {
                    break '__lbl_fail;
                }
            } // label: fail
            if ((status) != ((0 as u32))) {
                __qdf_trigger_self_recovery(((psoc) as *mut core::ffi::c_void), (((9 as i32)) as u32), ((b"pmo_core_psoc_bus_runtime_resume\0".as_ptr()) as *const u8), (((1384 as i32)) as u32));
            }
        } // label: dec_psoc_ref
        wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
    } // label: out
    return status;
    0 as u32
}

// source line 1405
unsafe extern "C" fn pmo_core_psoc_send_host_wakeup_ind_to_fw(mut psoc: *mut wlan_objmgr_psoc, mut psoc_ctx: *mut pmo_psoc_priv_obj) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut hif_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_out: {
        status = (0 as u32);
        hif_ctx = pmo_core_psoc_get_hif_handle(psoc);
        if (!(!(hif_ctx).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hif_ctx is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_send_host_wakeup_ind_to_fw\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        status = hif_set_ep_intermediate_vote_access(((hif_ctx) as *mut hif_opaque_softc));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to set EP intermediate access error:%u\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_send_host_wakeup_ind_to_fw\0".as_ptr()) as *const u8), status);
            __qdf_trigger_self_recovery(((psoc) as *mut core::ffi::c_void), (((9 as i32)) as u32), ((b"pmo_core_psoc_send_host_wakeup_ind_to_fw\0".as_ptr()) as *const u8), (((1424 as i32)) as u32));
            break '__lbl_out;
        }
        qdf_event_reset((((&raw mut ((*(psoc_ctx)).wow).target_resume)) as *mut qdf_evt));
        status = pmo_tgt_psoc_send_host_wakeup_ind(psoc);
        if (status) != 0 {
            hif_set_ep_vote_access(((hif_ctx) as *mut hif_opaque_softc), (((1 as i32)) as u8), (((2 as i32)) as u8));
            status = (((16 as i32)) as u32);
            break '__lbl_out;
        }
        qdf_trace_msg((((77 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Host wakeup indication sent to fw\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_send_host_wakeup_ind_to_fw\0".as_ptr()) as *const u8));
        status = qdf_wait_for_event_completion((((&raw mut ((*(psoc_ctx)).wow).target_resume)) as *mut qdf_evt), (((4000 as i32)) as u32));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Timeout waiting for resume event from FW\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_send_host_wakeup_ind_to_fw\0".as_ptr()) as *const u8));
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pending commands %d credits %d\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_send_host_wakeup_ind_to_fw\0".as_ptr()) as *const u8), pmo_tgt_psoc_get_pending_cmnds(psoc), pmo_tgt_psoc_get_host_credits(psoc));
            if (!((((*(psoc_ctx)).wow).target_resume).force_set)) {
                __qdf_trigger_self_recovery(((psoc) as *mut core::ffi::c_void), (((9 as i32)) as u32), ((b"pmo_core_psoc_send_host_wakeup_ind_to_fw\0".as_ptr()) as *const u8), (((1449 as i32)) as u32));
            }
        } else {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"Host wakeup received\0".as_ptr()) as *const u8));
            pmo_tgt_update_target_suspend_flag(psoc, (0 as u8));
            pmo_tgt_update_target_suspend_acked_flag(psoc, (0 as u8));
            hif_set_ep_vote_access(((hif_ctx) as *mut hif_opaque_softc), (((1 as i32)) as u8), (0 as u8));
            hif_set_ep_vote_access(((hif_ctx) as *mut hif_opaque_softc), (0 as u8), (0 as u8));
        }
    } // label: out
    return status;
    0 as u32
}

// source line 1473
unsafe extern "C" fn pmo_core_psoc_disable_wow_in_fw(mut psoc: *mut wlan_objmgr_psoc, mut psoc_ctx: *mut pmo_psoc_priv_obj) -> u32 {
    let mut ret: u32 = 0 as u32;
    '__lbl_out: {
        ret = pmo_core_psoc_send_host_wakeup_ind_to_fw(psoc, psoc_ctx);
        if ((ret) != ((0 as u32))) {
            break '__lbl_out;
        }
        pmo_core_update_wow_enable_cmd_sent(psoc_ctx, ((0 as i32)) != 0);
        pmo_core_update_wow_bus_suspend(psoc, psoc_ctx, (0 as i32));
        pmo_unpause_all_vdev(psoc, psoc_ctx);
    } // label: out
    return ret;
    0 as u32
}

// source line 1500
unsafe extern "C" fn pmo_core_psoc_resume_target(mut psoc: *mut wlan_objmgr_psoc, mut psoc_ctx: *mut pmo_psoc_priv_obj) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        status = (0 as u32);
        qdf_event_reset((((&raw mut ((*(psoc_ctx)).wow).target_resume)) as *mut qdf_evt));
        status = pmo_tgt_psoc_send_target_resume_req(psoc);
        if ((status) != ((0 as u32))) {
            status = (((16 as i32)) as u32);
            break '__lbl_out;
        }
        status = qdf_wait_single_event((((&raw mut ((*(psoc_ctx)).wow).target_resume)) as *mut qdf_evt), (((4000 as i32)) as u32));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Timeout waiting for resume event from FW\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_resume_target\0".as_ptr()) as *const u8));
            qdf_trace_msg((((77 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Pending commands %d credits %d\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_resume_target\0".as_ptr()) as *const u8), pmo_tgt_psoc_get_pending_cmnds(psoc), pmo_tgt_psoc_get_host_credits(psoc));
            if (!((((*(psoc_ctx)).wow).target_resume).force_set)) {
                __qdf_trigger_self_recovery(((psoc) as *mut core::ffi::c_void), (((9 as i32)) as u32), ((b"pmo_core_psoc_resume_target\0".as_ptr()) as *const u8), (((1521 as i32)) as u32));
            }
        } else {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"Host wakeup received\0".as_ptr()) as *const u8));
            pmo_tgt_update_target_suspend_flag(psoc, (0 as u8));
            pmo_tgt_update_target_suspend_acked_flag(psoc, (0 as u8));
        }
    } // label: out
    return status;
    0 as u32
}

// source line 1531
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_psoc_bus_resume_req(mut psoc: *mut wlan_objmgr_psoc, mut r#type: u32) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut wow_mode: bool = false;
    let mut status: u32 = 0 as u32;
    let mut begin: u64 = 0 as u64;
    let mut end: u64 = 0 as u64;
    '__lbl_out: {
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_bus_resume_req\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        status = wlan_objmgr_psoc_try_get_ref(psoc, (((10 as i32)) as u32));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo cannot get the reference out of psoc\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_bus_resume_req\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        hif_latency_detect_timer_start(((pmo_core_psoc_get_hif_handle(psoc)) as *mut hif_opaque_softc));
        psoc_ctx = pmo_psoc_get_priv(psoc);
        wow_mode = pmo_core_is_wow_enabled(psoc_ctx);
        __qdf_trace_noop((((77 as i32)) as u32), ((b"wow mode %d\0".as_ptr()) as *const u8), ((wow_mode) as i32));
        pmo_core_update_wow_initial_wake_up(psoc_ctx, (0 as i32));
        if (((((qdf_is_fw_down()) as i32)) != 0) || ((!(pmo_tgt_is_target_suspended(psoc))))) {
            wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
            status = (((3 as i32)) as u32);
            break '__lbl_out;
        }
        begin = qdf_get_log_timestamp_usecs();
        if wow_mode {
            status = pmo_core_psoc_disable_wow_in_fw(psoc, psoc_ctx);
        } else {
            status = pmo_core_psoc_resume_target(psoc, psoc_ctx);
        }
        end = qdf_get_log_timestamp_usecs();
        __qdf_trace_noop((((77 as i32)) as u32), ((b"fw took total time %lu microseconds to disable wow\0".as_ptr()) as *const u8), ((end).wrapping_sub(begin)));
        wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
    } // label: out
    return status;
    0 as u32
}

// source line 1581
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_psoc_target_suspend_acknowledge(mut context: *mut core::ffi::c_void, mut wow_nack: bool, mut reason_code: u16) {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dp_soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        psoc = ((context) as *mut wlan_objmgr_psoc);
        dp_soc = pmo_core_psoc_get_dp_handle(psoc);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_target_suspend_acknowledge\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        status = wlan_objmgr_psoc_try_get_ref(psoc, (((10 as i32)) as u32));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get psoc reference\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_target_suspend_acknowledge\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        psoc_ctx = pmo_psoc_get_priv(psoc);
        pmo_core_set_wow_nack(psoc_ctx, wow_nack, reason_code);
        qdf_event_set((((&raw mut ((*(psoc_ctx)).wow).target_suspend)) as *mut qdf_evt));
        if (!(pmo_tgt_psoc_get_runtime_pm_inprogress(psoc))) {
            if wow_nack {
                qdf_wake_lock_timeout_acquire((((&raw mut ((*(psoc_ctx)).wow).wow_wake_lock)) as *mut qdf_wake_lock), (((1000 as i32)) as u32));
            } else {
                cdp_process_wow_ack_rsp(((dp_soc) as *mut cdp_soc_t), (0 as u8));
            }
        }
        wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 1618
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_psoc_wakeup_host_event_received(mut psoc: *mut wlan_objmgr_psoc) {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_wakeup_host_event_received\0".as_ptr()) as *const u8));
        return;
    }
    psoc_ctx = pmo_psoc_get_priv(psoc);
    ((*(psoc_ctx)).wow).wow_state = (0 as u32);
    qdf_event_set((((&raw mut ((*(psoc_ctx)).wow).target_resume)) as *mut qdf_evt));
}

// source line 1632
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_psoc_is_target_wake_up_received(mut psoc: *mut wlan_objmgr_psoc) -> i32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        ret = (0 as i32);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_is_target_wake_up_received\0".as_ptr()) as *const u8));
            ret = ((11 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        status = wlan_objmgr_psoc_try_get_ref(psoc, (((10 as i32)) as u32));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get psoc reference\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_is_target_wake_up_received\0".as_ptr()) as *const u8));
            ret = ((11 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        psoc_ctx = pmo_psoc_get_priv(psoc);
        if (pmo_core_get_wow_initial_wake_up(psoc_ctx)) != 0 {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Target initial wake up received try again\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_is_target_wake_up_received\0".as_ptr()) as *const u8));
            ret = ((11 as i32)).wrapping_neg();
        }
        wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret;
    0 as i32
}

// source line 1665
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_psoc_clear_target_wake_up(mut psoc: *mut wlan_objmgr_psoc) -> i32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        ret = (0 as i32);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_clear_target_wake_up\0".as_ptr()) as *const u8));
            ret = ((11 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        status = wlan_objmgr_psoc_try_get_ref(psoc, (((10 as i32)) as u32));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get psoc reference\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_clear_target_wake_up\0".as_ptr()) as *const u8));
            ret = ((11 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        psoc_ctx = pmo_psoc_get_priv(psoc);
        pmo_core_update_wow_initial_wake_up(psoc_ctx, (0 as i32));
        wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
    } // label: out
    return ret;
    0 as i32
}

// source line 1692
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_psoc_handle_initial_wake_up(mut cb_ctx: *mut core::ffi::c_void) {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = ((cb_ctx) as *mut wlan_objmgr_psoc);
    let mut hif_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cb ctx/psoc is null\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_handle_initial_wake_up\0".as_ptr()) as *const u8));
        return;
    }
    psoc_ctx = pmo_psoc_get_priv(psoc);
    hif_ctx = (*(psoc_ctx)).hif_hdl;
    if (!(!(hif_ctx).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hif ctx is null, request resume not called\0".as_ptr()) as *const u8), ((b"pmo_core_psoc_handle_initial_wake_up\0".as_ptr()) as *const u8));
    } else {
        if ((hif_pm_get_wake_irq_type(((hif_ctx) as *mut hif_opaque_softc))) == ((((2 as i32)) as u32))) {
            hif_rtpm_check_and_request_resume(((1 as i32)) != 0);
        }
    }
    pmo_core_update_wow_initial_wake_up(psoc_ctx, (1 as i32));
}

// source line 1713
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_config_listen_interval(mut vdev: *mut wlan_objmgr_vdev, mut new_li: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut listen_interval: u32 = 0 as u32;
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    '__lbl_out: {
        '__lbl_dec_ref: {
            psoc = wlan_vdev_get_psoc(vdev);
            __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
            status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                break '__lbl_out;
            }
            vdev_ctx = pmo_vdev_get_priv(vdev);
            vdev_id = pmo_vdev_get_id(vdev);
            qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_config_listen_interval\0".as_ptr()) as *const u8));
            if (((*(vdev_ctx)).dyn_listen_interval) == (new_li)) {
                qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
                status = (0 as u32);
                __qdf_trace_noop((((77 as i32)) as u32), ((b"Listen Interval(%d) already set for vdev id %d\0".as_ptr()) as *const u8), new_li, ((vdev_id) as i32));
                break '__lbl_dec_ref;
            }
            (*(vdev_ctx)).dyn_listen_interval = new_li;
            qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
            listen_interval = (if (new_li) != 0 { new_li } else { (((1 as i32)) as u32) });
            if (!((new_li) != 0)) {
                {
                    psoc_ctx = pmo_psoc_get_priv(pmo_vdev_get_psoc(vdev));
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
                        if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
                        if (((0 as u32)) != (ucfg_mlme_get_listen_interval(psoc, (((((&raw mut (listen_interval))) as *mut u32)) as *mut i32)))) {
                            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get listen interval\0".as_ptr()) as *const u8), ((b"pmo_core_config_listen_interval\0".as_ptr()) as *const u8));
                            listen_interval = (((1 as i32)) as u32);
                        }
                    }
                }
            }
            __qdf_trace_noop((((77 as i32)) as u32), ((b"Set Listen Interval %d for vdevId %d\0".as_ptr()) as *const u8), listen_interval, ((vdev_id) as i32));
            ucfg_mlme_set_sap_listen_interval(psoc, ((listen_interval) as i32));
            status = pmo_tgt_vdev_update_param_req(vdev, (0 as u32), listen_interval);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to Set Listen Interval\0".as_ptr()) as *const u8), ((b"pmo_core_config_listen_interval\0".as_ptr()) as *const u8));
            }
            status = pmo_tgt_vdev_update_param_req(vdev, (((1 as i32)) as u32), (((2 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set Normal DTIM for vdev id %d\0".as_ptr()) as *const u8), ((b"pmo_core_config_listen_interval\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            } else {
                __qdf_trace_noop((((77 as i32)) as u32), ((b"Set DTIM Policy to Normal for vdev id %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                pmo_core_vdev_set_restore_dtim(vdev, ((1 as i32)) != 0);
            }
        } // label: dec_ref
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 1791
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_enable_igmp_offload(mut vdev: *mut wlan_objmgr_vdev, mut pmo_igmp_req: *mut pmo_igmp_offload_req) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut vdev_id: u8 = 0 as u8;
    let mut op_mode: u32 = 0 as u32;
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut version_support: u32 = 0 as u32;
    if ((wlan_vdev_is_up(vdev)) != ((0 as u32))) {
        return (((4 as i32)) as u32);
    }
    op_mode = pmo_get_vdev_opmode(vdev);
    if (((0 as u32)) != (op_mode)) {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"igmp offload supported in STA mode\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev_ctx = pmo_vdev_get_priv(vdev);
    qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_enable_igmp_offload\0".as_ptr()) as *const u8));
    if (!(((*((*(vdev_ctx)).pmo_psoc_ctx)).psoc_cfg).igmp_offload_enable)) {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"igmp offload not supported\0".as_ptr()) as *const u8));
        qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
        return (((11 as i32)) as u32);
    }
    version_support = ((*((*(vdev_ctx)).pmo_psoc_ctx)).psoc_cfg).igmp_version_support;
    qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
    vdev_id = pmo_vdev_get_id(vdev);
    (*(pmo_igmp_req)).vdev_id = ((vdev_id) as u32);
    (*(pmo_igmp_req)).version_support = version_support;
    status = pmo_tgt_send_igmp_offload_req(vdev, pmo_igmp_req);
    return status;
}

// source line 1828
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_config_forced_dtim(mut vdev: *mut wlan_objmgr_vdev, mut dynamic_dtim: u32) -> u32 {
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut vdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    vdev_id = pmo_vdev_get_id(vdev);
    vdev_ctx = pmo_vdev_get_priv(vdev);
    qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_config_forced_dtim\0".as_ptr()) as *const u8));
    (*(vdev_ctx)).dyn_modulated_dtim = dynamic_dtim;
    (*(vdev_ctx)).dyn_modulated_dtim_enabled = ((dynamic_dtim) >= ((((1 as i32)) as u32)));
    qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
    status = pmo_tgt_vdev_update_param_req(vdev, (((2 as i32)) as u32), dynamic_dtim);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set forced DTIM for vdev id %d\0".as_ptr()) as *const u8), ((b"pmo_core_config_forced_dtim\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    return status;
}

// source line 1857
unsafe extern "C" fn pmo_core_config_non_li_offload_modulated_dtim(mut vdev: *mut wlan_objmgr_vdev, mut mod_dtim: u32) -> u32 {
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut psoc_cfg: *mut pmo_psoc_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_cfg);
    let mut prev_dtim_enabled: bool = false;
    let mut listen_interval: u32 = 0 as u32;
    let mut beacon_interval_mod: u32 = 0 as u32;
    let mut max_mod_dtim: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut max_dtim: u32 = 0 as u32;
    '__lbl_out: {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
        if ((status) != ((0 as u32))) {
            break '__lbl_out;
        }
        vdev_id = pmo_vdev_get_id(vdev);
        vdev_ctx = pmo_vdev_get_priv(vdev);
        psoc_cfg = (((&raw mut (*((*(vdev_ctx)).pmo_psoc_ctx)).psoc_cfg)) as *mut pmo_psoc_cfg);
        if (*(psoc_cfg)).sta_forced_dtim {
            return pmo_core_config_forced_dtim(vdev, mod_dtim);
        }
        beacon_interval_mod = (({ let __a: i32 = ((pmo_core_get_vdev_beacon_interval(vdev)) as i32); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        if (!((beacon_interval_mod) != 0)) {
            beacon_interval_mod = (((1 as i32)) as u32);
        }
        max_dtim = ((((pmo_core_get_vdev_dtim_period(vdev)) as u32)).wrapping_mul(beacon_interval_mod));
        if (!((max_dtim) != 0)) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid dtim period\0".as_ptr()) as *const u8), ((b"pmo_core_config_non_li_offload_modulated_dtim\0".as_ptr()) as *const u8));
            wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
            return (((4 as i32)) as u32);
        }
        max_mod_dtim = { let __a: u32 = (((*(psoc_cfg)).sta_max_li_mod_dtim) as u32); let __b: u32 = max_dtim; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        if (!((max_mod_dtim) != 0)) {
            max_mod_dtim = (((1 as i32)) as u32);
        }
        qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_config_non_li_offload_modulated_dtim\0".as_ptr()) as *const u8));
        (*(vdev_ctx)).dyn_modulated_dtim = mod_dtim;
        prev_dtim_enabled = (*(vdev_ctx)).dyn_modulated_dtim_enabled;
        (*(vdev_ctx)).dyn_modulated_dtim_enabled = ((mod_dtim) != ((((1 as i32)) as u32)));
        if (((*(vdev_ctx)).dyn_modulated_dtim) > (max_mod_dtim)) {
            listen_interval = ((max_mod_dtim).wrapping_mul(((pmo_core_get_vdev_dtim_period(vdev)) as u32)));
        } else {
            listen_interval = (((*(vdev_ctx)).dyn_modulated_dtim).wrapping_mul(((pmo_core_get_vdev_dtim_period(vdev)) as u32)));
        }
        qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
        if (((((prev_dtim_enabled) as i32)) != 0) || (((mod_dtim) != ((((1 as i32)) as u32))))) {
            status = pmo_tgt_vdev_update_param_req(vdev, (0 as u32), listen_interval);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set Listen Interval for vdev id %d\0".as_ptr()) as *const u8), ((b"pmo_core_config_non_li_offload_modulated_dtim\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            } else {
                __qdf_trace_noop((((77 as i32)) as u32), ((b"Set Listen Interval %d for  vdev id %d\0".as_ptr()) as *const u8), listen_interval, ((vdev_id) as i32));
            }
            status = pmo_tgt_vdev_update_param_req(vdev, (((1 as i32)) as u32), (((2 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set Normal DTIM for vdev id %d\0".as_ptr()) as *const u8), ((b"pmo_core_config_non_li_offload_modulated_dtim\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            } else {
                __qdf_trace_noop((((77 as i32)) as u32), ((b"Set DTIM Policy to Normal for vdev id %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                pmo_core_vdev_set_restore_dtim(vdev, ((1 as i32)) != 0);
            }
        }
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 1950
unsafe extern "C" fn pmo_core_config_li_offload_modulated_dtim(mut vdev: *mut wlan_objmgr_vdev, mut mod_dtim: u32) -> u32 {
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut psoc_cfg: *mut pmo_psoc_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_cfg);
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    '__lbl_out: {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
        if ((status) != ((0 as u32))) {
            break '__lbl_out;
        }
        vdev_id = pmo_vdev_get_id(vdev);
        vdev_ctx = pmo_vdev_get_priv(vdev);
        psoc_cfg = (((&raw mut (*((*(vdev_ctx)).pmo_psoc_ctx)).psoc_cfg)) as *mut pmo_psoc_cfg);
        if ((mod_dtim) > ((((*(psoc_cfg)).sta_max_li_mod_dtim) as u32))) {
            mod_dtim = (((*(psoc_cfg)).sta_max_li_mod_dtim) as u32);
        }
        pmo_core_vdev_set_moddtim_user(vdev, mod_dtim);
        pmo_core_vdev_set_moddtim_user_enabled(vdev, ((1 as i32)) != 0);
        if (!(ucfg_pmo_is_vdev_connected(vdev))) {
            pmo_core_vdev_set_moddtim_user_active(vdev, ((0 as i32)) != 0);
            wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
            break '__lbl_out;
        }
        status = pmo_tgt_vdev_update_param_req(vdev, (((3 as i32)) as u32), mod_dtim);
        if (((0 as u32)) == (status)) {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"Set modulated dtim for vdev id %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            pmo_core_vdev_set_moddtim_user_active(vdev, ((1 as i32)) != 0);
        } else {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to Set modulated dtim for vdev id %d\0".as_ptr()) as *const u8), ((b"pmo_core_config_li_offload_modulated_dtim\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        }
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 1997
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_config_modulated_dtim(mut vdev: *mut wlan_objmgr_vdev, mut mod_dtim: u32) -> u32 {
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    vdev_ctx = pmo_vdev_get_priv(vdev);
    psoc_ctx = (*(vdev_ctx)).pmo_psoc_ctx;
    if ((*(psoc_ctx)).caps).li_offload {
        status = pmo_core_config_li_offload_modulated_dtim(vdev, mod_dtim);
    } else {
        status = pmo_core_config_non_li_offload_modulated_dtim(vdev, mod_dtim);
    }
    return status;
}

// source line 2018
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_system_resume(mut psoc: *mut wlan_objmgr_psoc) {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_system_resume\0".as_ptr()) as *const u8));
        return;
    }
    status = wlan_objmgr_psoc_try_get_ref(psoc, (((10 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo cannot get the reference out of psoc\0".as_ptr()) as *const u8), ((b"pmo_core_system_resume\0".as_ptr()) as *const u8));
        return;
    }
    psoc_ctx = pmo_psoc_get_priv(psoc);
    htc_system_resume((((*(psoc_ctx)).htc_hdl) as *mut opaque_htc_handle));
    wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
}

