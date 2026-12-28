// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_main
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/core/src/wlan_pmo_main.c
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
    pub static mut gp_pmo_ctx: *mut wlan_pmo_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pmo_ctx);
}
use __globals::gp_pmo_ctx;

// source line 34
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_allocate_ctx() -> u32 {
    if !(gp_pmo_ctx).is_null() {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"already allocated pmo_ctx\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    gp_pmo_ctx = ((__qdf_mem_malloc((1744u64), ((b"pmo_allocate_ctx\0".as_ptr()) as *const u8), (((44 as i32)) as u32))) as *mut wlan_pmo_ctx);
    if (!(!(gp_pmo_ctx).is_null())) {
        return (((2 as i32)) as u32);
    }
    qdf_spinlock_create((((&raw mut (*(gp_pmo_ctx)).lock)) as *mut qdf_spinlock), ((b"pmo_allocate_ctx\0".as_ptr()) as *const u8), (48 as i32));
    return (0 as u32);
}

// source line 53
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_free_ctx() {
    if (!(!(gp_pmo_ctx).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo ctx is already freed\0".as_ptr()) as *const u8), ((b"pmo_free_ctx\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return;
    }
    qdf_spinlock_destroy((((&raw mut (*(gp_pmo_ctx)).lock)) as *mut qdf_spinlock));
    __qdf_mem_free(((gp_pmo_ctx) as *mut core::ffi::c_void));
    gp_pmo_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pmo_ctx);
}

// source line 65
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_get_context() -> *mut wlan_pmo_ctx {
    return gp_pmo_ctx;
}

// source line 98
unsafe extern "C" fn wlan_extwow_init_cfg(mut psoc: *mut wlan_objmgr_psoc, mut psoc_cfg: *mut pmo_psoc_cfg) {
}

// source line 121
unsafe extern "C" fn wlan_pmo_wow_pulse_init_cfg(mut psoc: *mut wlan_objmgr_psoc, mut psoc_cfg: *mut pmo_psoc_cfg) {
}

// source line 128
unsafe extern "C" fn wlan_pmo_pkt_filter_init_cfg(mut psoc: *mut wlan_objmgr_psoc, mut psoc_cfg: *mut pmo_psoc_cfg) {
    (*(psoc_cfg)).packet_filters_bitmap = (((*(cfg_psoc_get_values(psoc))).__CFG_PMO_PKT_FILTER_internal) as u8);
    (*(psoc_cfg)).packet_filter_enabled = (!((*(cfg_psoc_get_values(psoc))).__CFG_PMO_DISABLE_PKT_FILTER_internal));
}

// source line 145
unsafe extern "C" fn wlan_pmo_runtime_pm_init_cfg(mut psoc: *mut wlan_objmgr_psoc, mut psoc_cfg: *mut pmo_psoc_cfg) {
    (*(psoc_cfg)).runtime_pm_delay = (*(cfg_psoc_get_values(psoc))).__CFG_PMO_RUNTIME_PM_DELAY_internal;
}

// source line 158
unsafe extern "C" fn wlan_pmo_ra_filtering_init_cfg(mut psoc: *mut wlan_objmgr_psoc, mut psoc_cfg: *mut pmo_psoc_cfg) {
    let mut ra_enable: bool = false;
    if (((0 as u32)) == (ucfg_fwol_get_is_rate_limit_enabled(psoc, (((&raw mut (ra_enable))) as *mut bool)))) {
        (*(psoc_cfg)).ra_ratelimit_enable = ra_enable;
    }
    (*(psoc_cfg)).ra_ratelimit_interval = (((*(cfg_psoc_get_values(psoc))).__CFG_RA_RATE_LIMIT_INTERVAL_internal) as u16);
}

// source line 189
unsafe extern "C" fn wlan_pmo_gpio_wakeup_init_cfg(mut psoc: *mut wlan_objmgr_psoc, mut psoc_cfg: *mut pmo_psoc_cfg) {
}

// source line 197
unsafe extern "C" fn wlan_pmo_get_igmp_version_support_cfg(mut psoc: *mut wlan_objmgr_psoc, mut psoc_cfg: *mut pmo_psoc_cfg) {
    (*(psoc_cfg)).igmp_version_support = (*(cfg_psoc_get_values(psoc))).__CFG_IGMP_VERSION_SUPPORT_internal;
}

// source line 205
unsafe extern "C" fn wlan_pmo_get_igmp_offload_enable_cfg(mut psoc: *mut wlan_objmgr_psoc, mut psoc_cfg: *mut pmo_psoc_cfg) {
    (*(psoc_cfg)).igmp_offload_enable = (*(cfg_psoc_get_values(psoc))).__CFG_PMO_ENABLE_IGMP_OFFLOAD_internal;
}

// source line 225
unsafe extern "C" fn wlan_pmo_get_icmp_offload_enable_cfg(mut psoc: *mut wlan_objmgr_psoc, mut psoc_cfg: *mut pmo_psoc_cfg) {
    (*(psoc_cfg)).is_icmp_offload_enable = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_ICMP_OFFLOAD_internal;
}

// source line 238
unsafe extern "C" fn wlan_pmo_init_cfg(mut psoc: *mut wlan_objmgr_psoc, mut psoc_cfg: *mut pmo_psoc_cfg) {
    (*(psoc_cfg)).arp_offload_enable = (*(cfg_psoc_get_values(psoc))).__CFG_PMO_ENABLE_HOST_ARPOFFLOAD_internal;
    (*(psoc_cfg)).hw_filter_mode_bitmap = (*(cfg_psoc_get_values(psoc))).__CFG_PMO_HW_FILTER_MODE_internal;
    (*(psoc_cfg)).ssdp = (*(cfg_psoc_get_values(psoc))).__CFG_PMO_ENABLE_HOST_SSDP_internal;
    (*(psoc_cfg)).ns_offload_enable_static = (*(cfg_psoc_get_values(psoc))).__CFG_PMO_ENABLE_HOST_NSOFFLOAD_internal;
    (*(psoc_cfg)).ns_offload_enable_dynamic = (*(cfg_psoc_get_values(psoc))).__CFG_PMO_ENABLE_HOST_NSOFFLOAD_internal;
    (*(psoc_cfg)).sta_dynamic_dtim = (((*(cfg_psoc_get_values(psoc))).__CFG_PMO_ENABLE_DYNAMIC_DTIM_internal) as u8);
    wlan_pmo_get_igmp_version_support_cfg(psoc, psoc_cfg);
    (*(psoc_cfg)).sta_teles_dtim = (((*(cfg_psoc_get_values(psoc))).__CFG_PMO_ENABLE_TELESCOPIC_DTIM_internal) as u8);
    (*(psoc_cfg)).min_teles_dtim = (((*(cfg_psoc_get_values(psoc))).__CFG_PMO_MIN_TELESDTIM_LVL_internal) as u8);
    (*(psoc_cfg)).sta_mod_dtim = (((*(cfg_psoc_get_values(psoc))).__CFG_PMO_ENABLE_MODULATED_DTIM_internal) as u8);
    (*(psoc_cfg)).enable_mc_list = (*(cfg_psoc_get_values(psoc))).__CFG_PMO_MC_ADDR_LIST_ENABLE_internal;
    (*(psoc_cfg)).power_save_mode = (*(cfg_psoc_get_values(psoc))).__CFG_PMO_POWERSAVE_MODE_internal;
    (*(psoc_cfg)).sta_forced_dtim = (*(cfg_psoc_get_values(psoc))).__CFG_PMO_ENABLE_FORCED_DTIM_internal;
    (*(psoc_cfg)).is_teles_dtim_only_on_sys_suspend_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_PMO_TELES_DTIM_ONLY_ON_SYS_SUSPEND_internal;
    (*(psoc_cfg)).is_mod_dtim_on_sys_suspend_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_PMO_MOD_DTIM_ON_SYS_SUSPEND_internal;
    (*(psoc_cfg)).is_bus_suspend_enabled_in_sap_mode = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_BUS_SUSPEND_IN_SAP_MODE_internal;
    (*(psoc_cfg)).is_bus_suspend_enabled_in_go_mode = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_BUS_SUSPEND_IN_GO_MODE_internal;
    if (((((wlan_ipa_config_is_enabled()) as i32)) != 0) && ((!(wlan_ipa_config_is_opt_wifi_dp_enabled())))) {
        qdf_trace_msg((((77 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: ipa is enabled and hence disable sap/go d3 wow\0".as_ptr()) as *const u8), ((b"wlan_pmo_init_cfg\0".as_ptr()) as *const u8));
        (*(psoc_cfg)).is_bus_suspend_enabled_in_sap_mode = ((0 as i32)) != 0;
        (*(psoc_cfg)).is_bus_suspend_enabled_in_go_mode = ((0 as i32)) != 0;
    }
    (*(psoc_cfg)).default_power_save_mode = (*(psoc_cfg)).power_save_mode;
    (*(psoc_cfg)).max_ps_poll = (((*(cfg_psoc_get_values(psoc))).__CFG_PMO_MAX_PS_POLL_internal) as u8);
    (*(psoc_cfg)).wow_enable = (*(cfg_psoc_get_values(psoc))).__CFG_PMO_WOW_ENABLE_internal;
    (*(psoc_cfg)).suspend_mode = (*(cfg_psoc_get_values(psoc))).__CFG_PMO_SUSPEND_MODE_internal;
    wlan_extwow_init_cfg(psoc, psoc_cfg);
    (*(psoc_cfg)).apf_enable = (*(cfg_psoc_get_values(psoc))).__CFG_PMO_APF_ENABLE_internal;
    (*(psoc_cfg)).active_mode_offload = (*(cfg_psoc_get_values(psoc))).__CFG_PMO_ACTIVE_MODE_internal;
    wlan_pmo_wow_pulse_init_cfg(psoc, psoc_cfg);
    wlan_pmo_pkt_filter_init_cfg(psoc, psoc_cfg);
    wlan_pmo_runtime_pm_init_cfg(psoc, psoc_cfg);
    (*(psoc_cfg)).auto_power_save_fail_mode = (*(cfg_psoc_get_values(psoc))).__CFG_PMO_PWR_FAILURE_internal;
    (*(psoc_cfg)).enable_sap_suspend = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_SAP_SUSPEND_internal;
    (*(psoc_cfg)).wow_data_inactivity_timeout = (((*(cfg_psoc_get_values(psoc))).__CFG_PMO_WOW_DATA_INACTIVITY_TIMEOUT_internal) as u8);
    (*(psoc_cfg)).wow_spec_wake_interval = (((*(cfg_psoc_get_values(psoc))).__CFG_PMO_WOW_SPEC_WAKE_INTERVAL_internal) as u8);
    (*(psoc_cfg)).active_uc_apf_mode = (*(cfg_psoc_get_values(psoc))).__CFG_ACTIVE_UC_APF_MODE_internal;
    (*(psoc_cfg)).active_mc_bc_apf_mode = (*(cfg_psoc_get_values(psoc))).__CFG_ACTIVE_MC_BC_APF_MODE_internal;
    (*(psoc_cfg)).is_apf_configure_per_screen_state = (*(cfg_psoc_get_values(psoc))).__CFG_CONFIGURE_APF_PER_SCREEN_STATE_internal;
    (*(psoc_cfg)).ito_repeat_count = (((*(cfg_psoc_get_values(psoc))).__CFG_ITO_REPEAT_COUNT_internal) as u8);
    wlan_pmo_ra_filtering_init_cfg(psoc, psoc_cfg);
    wlan_pmo_gpio_wakeup_init_cfg(psoc, psoc_cfg);
    wlan_pmo_get_igmp_offload_enable_cfg(psoc, psoc_cfg);
    (*(psoc_cfg)).disconnect_sap_tdls_in_wow = (*(cfg_psoc_get_values(psoc))).__CFG_DISCONNECT_SAP_TDLS_IN_WOW_internal;
    wlan_pmo_get_icmp_offload_enable_cfg(psoc, psoc_cfg);
    (*(psoc_cfg)).host_pf_action = (*(cfg_psoc_get_values(psoc))).__CFG_HOST_ACTION_ON_PAGEFAULT_internal;
    (*(psoc_cfg)).min_pagefault_wakeups_for_action = (((*(cfg_psoc_get_values(psoc))).__CFG_MIN_PAGEFAULT_WAKEUPS_FOR_ACTION_internal) as u8);
    (*(psoc_cfg)).interval_for_pagefault_wakeup_counts = (*(cfg_psoc_get_values(psoc))).__CFG_INTERVAL_FOR_PAGEFAULT_WAKEUP_COUNT_internal;
    (*(psoc_cfg)).ssr_frequency_on_pagefault = (*(cfg_psoc_get_values(psoc))).__CFG_SSR_FREQUENCY_ON_PAGEFAULT_internal;
    (*(psoc_cfg)).ra_priority_enable = (*(cfg_psoc_get_values(psoc))).__CFG_RA_PRIORITY_internal;
}

// source line 316
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"pmo_psoc_open\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pmo_psoc_ctx = pmo_psoc_get_priv(psoc);
    wlan_pmo_init_cfg(psoc, (((&raw mut (*(pmo_psoc_ctx)).psoc_cfg)) as *mut pmo_psoc_cfg));
    return (0 as u32);
}

// source line 331
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_psoc_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (0 as u32);
}

// source line 336
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_is_vdev_in_beaconning_mode(mut vdev_opmode: u32) -> bool {
    match ((vdev_opmode) as i128) {
        1 | 3 | 5 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 348
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_get_vdev_bss_peer_mac_addr(mut vdev: *mut wlan_objmgr_vdev, mut bss_peer_mac_address: *mut qdf_mac_addr) -> u32 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"pmo_get_vdev_bss_peer_mac_addr\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((10 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"pmo_get_vdev_bss_peer_mac_addr\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wlan_peer_obj_lock(peer);
    qdf_mem_copy((((((&raw mut (*(bss_peer_mac_address)).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((wlan_peer_get_macaddr(peer)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    wlan_peer_obj_unlock(peer);
    wlan_objmgr_peer_release_ref(peer, (((10 as i32)) as u32));
    return (0 as u32);
}

// source line 373
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_is_ap_mode_supports_arp_ns(mut psoc: *mut wlan_objmgr_psoc, mut vdev_opmode: u32) -> bool {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    if ((((((vdev_opmode) == ((((1 as i32)) as u32)))) || (((vdev_opmode) == ((((3 as i32)) as u32)))))) && ((!(((*(psoc_ctx)).psoc_cfg).ap_arpns_support)))) {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"ARP/NS Offload is not supported in SAP/P2PGO mode\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_is_vdev_supports_offload(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut opmode: u32 = 0 as u32;
    let mut val: bool = false;
    opmode = pmo_get_vdev_opmode(vdev);
    __qdf_trace_noop((((77 as i32)) as u32), ((b"vdev opmode: %d\0".as_ptr()) as *const u8), opmode);
    match ((opmode) as i128) {
        0 | 2 | 11 => '__kf_sw_1: {
            val = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            val = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return val;
}

// source line 411
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_get_psoc_config(mut psoc: *mut wlan_objmgr_psoc, mut psoc_cfg: *mut pmo_psoc_cfg) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        status = (0 as u32);
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        if (((!(!(psoc).is_null()))) || ((!(!(psoc_cfg).is_null())))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s is null\0".as_ptr()) as *const u8), ((b"pmo_core_get_psoc_config\0".as_ptr()) as *const u8), (if (!(!(psoc).is_null())) { ((b"psoc\0".as_ptr()) as *mut u8) } else { ((b"psoc_cfg\0".as_ptr()) as *mut u8) }));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        {
            psoc_ctx = pmo_psoc_get_priv(psoc);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
                if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
                qdf_mem_copy(((psoc_cfg) as *mut core::ffi::c_void), (((((&raw mut (*(psoc_ctx)).psoc_cfg)) as *mut pmo_psoc_cfg)) as *const core::ffi::c_void), (((108u64)) as u32));
            }
        }
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 434
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_update_psoc_config(mut psoc: *mut wlan_objmgr_psoc, mut psoc_cfg: *mut pmo_psoc_cfg) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        status = (0 as u32);
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        if (((!(!(psoc).is_null()))) || ((!(!(psoc_cfg).is_null())))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s is null\0".as_ptr()) as *const u8), ((b"pmo_core_update_psoc_config\0".as_ptr()) as *const u8), (if (!(!(psoc).is_null())) { ((b"psoc\0".as_ptr()) as *mut u8) } else { ((b"psoc_cfg\0".as_ptr()) as *mut u8) }));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        {
            psoc_ctx = pmo_psoc_get_priv(psoc);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
                if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
                qdf_mem_copy((((((&raw mut (*(psoc_ctx)).psoc_cfg)) as *mut pmo_psoc_cfg)) as *mut core::ffi::c_void), ((psoc_cfg) as *const core::ffi::c_void), (((108u64)) as u32));
            }
        }
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 457
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_psoc_set_caps(mut psoc: *mut wlan_objmgr_psoc, mut caps: *mut pmo_device_caps) {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    {
        psoc_ctx = pmo_psoc_get_priv(psoc);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
            if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
            qdf_mem_copy((((((&raw mut (*(psoc_ctx)).caps)) as *mut pmo_device_caps)) as *mut core::ffi::c_void), ((caps) as *const core::ffi::c_void), (((5u64)) as u32));
        }
    }
}

// source line 467
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_psoc_set_hif_handle(mut psoc: *mut wlan_objmgr_psoc, mut hif_hdl: *mut core::ffi::c_void) {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    {
        psoc_ctx = pmo_psoc_get_priv(psoc);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
            if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
            (*(psoc_ctx)).hif_hdl = hif_hdl;
        }
    }
}

// source line 477
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_psoc_get_hif_handle(mut psoc: *mut wlan_objmgr_psoc) -> *mut core::ffi::c_void {
    let mut hif_hdl: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    {
        psoc_ctx = pmo_psoc_get_priv(psoc);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
            if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
            hif_hdl = (*(psoc_ctx)).hif_hdl;
        }
    }
    return hif_hdl;
}

// source line 489
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_psoc_set_txrx_pdev_id(mut psoc: *mut wlan_objmgr_psoc, mut txrx_pdev_id: u8) {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    {
        psoc_ctx = pmo_psoc_get_priv(psoc);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
            if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
            (*(psoc_ctx)).txrx_pdev_id = txrx_pdev_id;
        }
    }
}

// source line 499
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_psoc_get_txrx_handle(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    let mut txrx_pdev_id: u8 = (((255 as i32)) as u8);
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    {
        psoc_ctx = pmo_psoc_get_priv(psoc);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
            if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
            txrx_pdev_id = (*(psoc_ctx)).txrx_pdev_id;
        }
    }
    return txrx_pdev_id;
}

// source line 512
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_host_action_on_page_fault(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    if (!(!(pmo_psoc_ctx).is_null())) {
        return (0 as u32);
    }
    return ((*(pmo_psoc_ctx)).psoc_cfg).host_pf_action;
}

// source line 522
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_get_min_pagefault_wakeups_for_action(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    if (!(!(pmo_psoc_ctx).is_null())) {
        return (0 as u8);
    }
    return ((*(pmo_psoc_ctx)).psoc_cfg).min_pagefault_wakeups_for_action;
}

// source line 533
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_get_interval_for_pagefault_wakeup_counts(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    if (!(!(pmo_psoc_ctx).is_null())) {
        return (0 as u32);
    }
    return ((*(pmo_psoc_ctx)).psoc_cfg).interval_for_pagefault_wakeup_counts;
}

// source line 543
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_get_ssr_frequency_on_pagefault(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    if (!(!(pmo_psoc_ctx).is_null())) {
        return (0 as u32);
    }
    return ((*(pmo_psoc_ctx)).psoc_cfg).ssr_frequency_on_pagefault;
}

// source line 553
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_rate_limit_needed(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut rate_limit_needed: bool = ((0 as i32)) != 0;
    let mut pending_cmds: i32 = pmo_tgt_psoc_get_pending_cmnds(psoc);
    if ((pending_cmds) > ((512 as i32))) {
        rate_limit_needed = ((1 as i32)) != 0;
        __qdf_trace_noop_ret((((77 as i32)) as u32), ((b"pending_cmds %d max %d\0".as_ptr()) as *const u8), pending_cmds, (1024 as i32));
    }
    return rate_limit_needed;
}

// source line 567
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_get_vdev_bridge_addr(mut vdev: *mut wlan_objmgr_vdev, mut bridgeaddr: *mut qdf_mac_addr) -> u32 {
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"pmo_get_vdev_bridge_addr\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev_ctx = pmo_vdev_get_priv(vdev);
    qdf_mem_copy((((((&raw mut (*(bridgeaddr)).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(vdev_ctx)).bridgeaddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    return (0 as u32);
}

// source line 584
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_set_vdev_bridge_addr(mut vdev: *mut wlan_objmgr_vdev, mut bridgeaddr: *mut qdf_mac_addr) -> u32 {
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"pmo_set_vdev_bridge_addr\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev_ctx = pmo_vdev_get_priv(vdev);
    qdf_mem_copy((((((&raw mut (*(vdev_ctx)).bridgeaddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(bridgeaddr)).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    return (0 as u32);
}

// source line 600
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_get_listen_interval(mut vdev: *mut wlan_objmgr_vdev, mut listen_interval: *mut u32) -> u32 {
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    if (((!(!(vdev).is_null()))) || ((!(!(listen_interval).is_null())))) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev NULL or NULL ptr\0".as_ptr()) as *const u8), ((b"pmo_core_get_listen_interval\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    vdev_ctx = pmo_vdev_get_priv(vdev);
    qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_core_get_listen_interval\0".as_ptr()) as *const u8));
    (*(listen_interval)) = (*(vdev_ctx)).dyn_listen_interval;
    qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

