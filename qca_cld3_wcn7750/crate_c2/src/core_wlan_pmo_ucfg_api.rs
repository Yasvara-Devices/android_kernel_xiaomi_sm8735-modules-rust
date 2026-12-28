// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/src/wlan_pmo_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 40
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return pmo_psoc_open(psoc);
}

// source line 45
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_psoc_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return pmo_psoc_close(psoc);
}

// source line 50
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_apf_instruction_size(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    {
        if (!(!(psoc).is_null())) {
        }
    }
    if (!(!(psoc).is_null())) {
        return (0 as u32);
    }
    return pmo_get_apf_instruction_size(psoc);
}

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_num_wow_filters(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    {
        if (!(!(psoc).is_null())) {
        }
    }
    if (!(!(psoc).is_null())) {
        return (0 as u8);
    }
    return pmo_get_num_wow_filters(psoc);
}

// source line 68
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_psoc_config(mut psoc: *mut wlan_objmgr_psoc, mut psoc_cfg: *mut pmo_psoc_cfg) -> u32 {
    return pmo_core_get_psoc_config(psoc, psoc_cfg);
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_update_psoc_config(mut psoc: *mut wlan_objmgr_psoc, mut psoc_cfg: *mut pmo_psoc_cfg) -> u32 {
    return pmo_core_update_psoc_config(psoc, psoc_cfg);
}

// source line 80
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_psoc_set_caps(mut psoc: *mut wlan_objmgr_psoc, mut caps: *mut pmo_device_caps) -> u32 {
    {
        if (!(!(psoc).is_null())) {
        }
    }
    if (!(!(psoc).is_null())) {
        return (((4 as i32)) as u32);
    }
    {
        if (!(!(caps).is_null())) {
        }
    }
    if (!(!(caps).is_null())) {
        return (((4 as i32)) as u32);
    }
    pmo_psoc_set_caps(psoc, caps);
    return (0 as u32);
}

// source line 96
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_is_ap_mode_supports_arp_ns(mut psoc: *mut wlan_objmgr_psoc, mut vdev_opmode: u32) -> bool {
    return pmo_core_is_ap_mode_supports_arp_ns(psoc, vdev_opmode);
}

// source line 102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_is_vdev_connected(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    if ((wlan_vdev_is_up(vdev)) == ((0 as u32))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_is_vdev_supports_offload(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return pmo_core_is_vdev_supports_offload(vdev);
}

// source line 115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_enable_wakeup_event(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut wow_event: u32) {
    pmo_core_enable_wakeup_event(psoc, vdev_id, wow_event);
}

// source line 122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_disable_wakeup_event(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut wow_event: u32) {
    pmo_core_disable_wakeup_event(psoc, vdev_id, wow_event);
}

// source line 129
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_cache_arp_offload_req(mut arp_req: *mut pmo_arp_req) -> u32 {
    return pmo_core_cache_arp_offload_req(arp_req);
}

// source line 134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_check_arp_offload(mut psoc: *mut wlan_objmgr_psoc, mut trigger: u32, mut vdev_id: u8) -> u32 {
    return pmo_core_arp_check_offload(psoc, trigger, vdev_id);
}

// source line 141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_flush_arp_offload_req(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return pmo_core_flush_arp_offload_req(vdev);
}

// source line 146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_enable_arp_offload_in_fwr(mut vdev: *mut wlan_objmgr_vdev, mut trigger: u32) -> u32 {
    return pmo_core_enable_arp_offload_in_fwr(vdev, trigger);
}

// source line 153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_disable_arp_offload_in_fwr(mut vdev: *mut wlan_objmgr_vdev, mut trigger: u32) -> u32 {
    return pmo_core_disable_arp_offload_in_fwr(vdev, trigger);
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_arp_offload_params(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut pmo_arp_offload_params) -> u32 {
    return pmo_core_get_arp_offload_params(vdev, params);
}

// source line 167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_cache_ns_offload_req(mut ns_req: *mut pmo_ns_req) -> u32 {
    return pmo_core_cache_ns_offload_req(ns_req);
}

// source line 172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_ns_offload_check(mut psoc: *mut wlan_objmgr_psoc, mut trigger: u32, mut vdev_id: u8) -> u32 {
    return pmo_core_ns_check_offload(psoc, trigger, vdev_id);
}

// source line 179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_flush_ns_offload_req(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return pmo_core_flush_ns_offload_req(vdev);
}

// source line 185
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_enable_ns_offload_in_fwr(mut vdev: *mut wlan_objmgr_vdev, mut trigger: u32) -> u32 {
    return pmo_core_enable_ns_offload_in_fwr(vdev, trigger);
}

// source line 192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_disable_ns_offload_in_fwr(mut vdev: *mut wlan_objmgr_vdev, mut trigger: u32) -> u32 {
    return pmo_core_disable_ns_offload_in_fwr(vdev, trigger);
}

// source line 200
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_tgt_psoc_get_runtime_pm_in_progress(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return pmo_tgt_psoc_get_runtime_pm_inprogress(psoc);
}

// source line 238
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_ns_offload_params(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut pmo_ns_offload_params) -> u32 {
    return pmo_core_get_ns_offload_params(vdev, params);
}

// source line 245
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_ns_addr_scope(mut ipv6_scope: u32) -> u32 {
    match ((ipv6_scope) as i128) {
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        14 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        _ => {}
    }
    return (0 as u32);
}

// source line 263
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_rate_limit_needed(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return pmo_rate_limit_needed(psoc);
}

// source line 268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_cache_mc_addr_list(mut mc_list_config: *mut pmo_mc_addr_list_params) -> u32 {
    return pmo_core_cache_mc_addr_list(mc_list_config);
}

// source line 274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_flush_mc_addr_list(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    return pmo_core_flush_mc_addr_list(psoc, vdev_id);
}

// source line 280
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_enable_mc_addr_filtering_in_fwr(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut trigger: u32) -> u32 {
    return pmo_core_enable_mc_addr_filtering_in_fwr(psoc, vdev_id, trigger);
}

// source line 289
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_disable_mc_addr_filtering_in_fwr(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut trigger: u32) -> u32 {
    return pmo_core_disable_mc_addr_filtering_in_fwr(psoc, vdev_id, trigger);
}

// source line 298
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_max_mc_addr_supported(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    return pmo_core_max_mc_addr_supported(psoc);
}

// source line 304
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_mc_addr_list(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut mc_list_req: *mut pmo_mc_addr_list) -> u32 {
    return pmo_core_get_mc_addr_list(psoc, vdev_id, mc_list_req);
}

// source line 312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_cache_gtk_offload_req(mut vdev: *mut wlan_objmgr_vdev, mut gtk_req: *mut pmo_gtk_req) -> u32 {
    return pmo_core_cache_gtk_offload_req(vdev, gtk_req);
}

// source line 318
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_flush_gtk_offload_req(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return pmo_core_flush_gtk_offload_req(vdev);
}

// source line 323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_enable_gtk_offload_in_fwr(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return pmo_core_enable_gtk_offload_in_fwr(vdev);
}

// source line 329
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_enable_igmp_offload(mut vdev: *mut wlan_objmgr_vdev, mut igmp_req: *mut pmo_igmp_offload_req) -> u32 {
    return pmo_core_enable_igmp_offload(vdev, igmp_req);
}

// source line 336
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_disable_gtk_offload_in_fwr(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return pmo_core_disable_gtk_offload_in_fwr(vdev);
}

// source line 342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_pkt_filter_bitmap(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).packet_filters_bitmap;
}

// source line 349
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_num_packet_filters(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    {
        if (!(!(psoc).is_null())) {
        }
    }
    if (!(!(psoc).is_null())) {
        return (0 as u32);
    }
    return pmo_get_num_packet_filters(psoc);
}

// source line 359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_set_pkt_filter(mut psoc: *mut wlan_objmgr_psoc, mut pmo_set_pkt_fltr_req: *mut pmo_rcv_pkt_fltr_cfg, mut vdev_id: u8) -> u32 {
    return pmo_core_set_pkt_filter(psoc, pmo_set_pkt_fltr_req, vdev_id);
}

// source line 366
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_clear_pkt_filter(mut psoc: *mut wlan_objmgr_psoc, mut pmo_clr_pkt_fltr_param: *mut pmo_rcv_pkt_fltr_clear_param, mut vdev_id: u8) -> u32 {
    return pmo_core_clear_pkt_filter(psoc, pmo_clr_pkt_fltr_param, vdev_id);
}

// source line 376
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_gtk_rsp(mut vdev: *mut wlan_objmgr_vdev, mut gtk_rsp_req: *mut pmo_gtk_rsp_req) -> u32 {
    return pmo_core_get_gtk_rsp(vdev, gtk_rsp_req);
}

// source line 382
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_update_extscan_in_progress(mut vdev: *mut wlan_objmgr_vdev, mut value: bool) {
    pmo_core_update_extscan_in_progress(vdev, value);
}

// source line 388
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_update_p2plo_in_progress(mut vdev: *mut wlan_objmgr_vdev, mut value: bool) {
    pmo_core_update_p2plo_in_progress(vdev, value);
}

// source line 394
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_lphb_config_req(mut psoc: *mut wlan_objmgr_psoc, mut lphb_req: *mut pmo_lphb_req, mut lphb_cb_ctx: *mut core::ffi::c_void, mut callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut pmo_lphb_rsp)>) -> u32 {
    return pmo_core_lphb_config_req(psoc, lphb_req, lphb_cb_ctx, callback);
}

// source line 402
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_psoc_update_power_save_mode(mut psoc: *mut wlan_objmgr_psoc, mut value: u8) {
    pmo_core_psoc_update_power_save_mode(psoc, value);
}

// source line 408
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_psoc_update_dp_handle(mut psoc: *mut wlan_objmgr_psoc, mut dp_handle: *mut core::ffi::c_void) {
    pmo_core_psoc_update_dp_handle(psoc, dp_handle);
}

// source line 414
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_psoc_update_htc_handle(mut psoc: *mut wlan_objmgr_psoc, mut htc_handle: *mut core::ffi::c_void) {
    pmo_core_psoc_update_htc_handle(psoc, htc_handle);
}

// source line 420
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_psoc_set_hif_handle(mut psoc: *mut wlan_objmgr_psoc, mut hif_handle: *mut core::ffi::c_void) {
    pmo_core_psoc_set_hif_handle(psoc, hif_handle);
}

// source line 426
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_psoc_set_txrx_pdev_id(mut psoc: *mut wlan_objmgr_psoc, mut txrx_pdev_id: u8) {
    pmo_core_psoc_set_txrx_pdev_id(psoc, txrx_pdev_id);
}

// source line 432
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_psoc_handle_initial_wake_up(mut cb_ctx: *mut core::ffi::c_void) {
    pmo_core_psoc_handle_initial_wake_up(cb_ctx);
    return;
}

// source line 438
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_psoc_user_space_suspend_req(mut psoc: *mut wlan_objmgr_psoc, mut r#type: u32) -> u32 {
    return pmo_core_psoc_user_space_suspend_req(psoc, r#type);
}

// source line 445
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_psoc_user_space_resume_req(mut psoc: *mut wlan_objmgr_psoc, mut r#type: u32) -> u32 {
    return pmo_core_psoc_user_space_resume_req(psoc, r#type);
}

// source line 451
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_suspend_all_components(mut psoc: *mut wlan_objmgr_psoc, mut r#type: u32) -> u32 {
    return pmo_suspend_all_components(psoc, r#type);
}

// source line 457
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_resume_all_components(mut psoc: *mut wlan_objmgr_psoc, mut r#type: u32) -> u32 {
    return pmo_resume_all_components(psoc, r#type);
}

// source line 464
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_psoc_bus_suspend_req(mut psoc: *mut wlan_objmgr_psoc, mut r#type: u32, mut wow_params: *mut pmo_wow_enable_params) -> u32 {
    return pmo_core_psoc_bus_suspend_req(psoc, r#type, wow_params);
}

// source line 472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_psoc_bus_runtime_suspend(mut psoc: *mut wlan_objmgr_psoc, mut pld_cb: Option<unsafe extern "C" fn() -> i32>) -> u32 {
    return pmo_core_psoc_bus_runtime_suspend(psoc, pld_cb);
}

// source line 478
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_psoc_bus_runtime_resume(mut psoc: *mut wlan_objmgr_psoc, mut pld_cb: Option<unsafe extern "C" fn() -> i32>) -> u32 {
    return pmo_core_psoc_bus_runtime_resume(psoc, pld_cb);
}

// source line 486
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_psoc_suspend_target(mut psoc: *mut wlan_objmgr_psoc, mut disable_target_intr: i32) -> u32 {
    return pmo_core_psoc_suspend_target(psoc, disable_target_intr);
}

// source line 493
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_add_wow_user_pattern(mut vdev: *mut wlan_objmgr_vdev, mut ptrn: *mut pmo_wow_add_pattern) -> u32 {
    return pmo_core_add_wow_user_pattern(vdev, ptrn);
}

// source line 499
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_register_wow_default_patterns(mut vdev: *mut wlan_objmgr_vdev) {
    pmo_register_wow_default_patterns(vdev);
}

// source line 505
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_del_wow_pattern(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return pmo_core_del_wow_pattern(vdev);
}

// source line 511
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_del_wow_user_pattern(mut vdev: *mut wlan_objmgr_vdev, mut pattern_id: u8) -> u32 {
    return pmo_core_del_wow_user_pattern(vdev, pattern_id);
}

// source line 518
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_psoc_bus_resume_req(mut psoc: *mut wlan_objmgr_psoc, mut r#type: u32) -> u32 {
    return pmo_core_psoc_bus_resume_req(psoc, r#type);
}

// source line 524
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_wow_bus_suspend(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return pmo_core_get_wow_bus_suspend(psoc);
}

// source line 529
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_psoc_is_target_wake_up_received(mut psoc: *mut wlan_objmgr_psoc) -> i32 {
    return pmo_core_psoc_is_target_wake_up_received(psoc);
}

// source line 534
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_psoc_clear_target_wake_up(mut psoc: *mut wlan_objmgr_psoc) -> i32 {
    return pmo_core_psoc_clear_target_wake_up(psoc);
}

// source line 539
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_psoc_target_suspend_acknowledge(mut context: *mut core::ffi::c_void, mut wow_nack: bool, mut reason_code: u16) {
    pmo_core_psoc_target_suspend_acknowledge(context, wow_nack, reason_code);
}

// source line 546
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_psoc_wakeup_host_event_received(mut psoc: *mut wlan_objmgr_psoc) {
    pmo_core_psoc_wakeup_host_event_received(psoc);
}

// source line 551
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_enable_hw_filter_in_fwr(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return pmo_core_enable_hw_filter_in_fwr(vdev);
}

// source line 557
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_enable_action_frame_patterns(mut vdev: *mut wlan_objmgr_vdev, mut suspend_type: u32) -> u32 {
    return pmo_register_action_frame_patterns(vdev, suspend_type);
}

// source line 563
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_disable_action_frame_patterns(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return pmo_clear_action_frame_patterns(vdev);
}

// source line 568
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_disable_hw_filter_in_fwr(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return pmo_core_disable_hw_filter_in_fwr(vdev);
}

// source line 573
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_config_listen_interval(mut vdev: *mut wlan_objmgr_vdev, mut listen_interval: u32) -> u32 {
    return pmo_core_config_listen_interval(vdev, listen_interval);
}

// source line 579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_listen_interval(mut vdev: *mut wlan_objmgr_vdev, mut listen_interval: *mut u32) -> u32 {
    return pmo_core_get_listen_interval(vdev, listen_interval);
}

// source line 585
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_config_modulated_dtim(mut vdev: *mut wlan_objmgr_vdev, mut mod_dtim: u32) -> u32 {
    return pmo_core_config_modulated_dtim(vdev, mod_dtim);
}

// source line 592
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_wow_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).wow_enable;
}

// source line 600
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_set_wow_enable(mut psoc: *mut wlan_objmgr_psoc, mut val: u32) {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    ((*(pmo_psoc_ctx)).psoc_cfg).wow_enable = val;
}

// source line 609
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_set_ps_params(mut vdev: *mut wlan_objmgr_vdev, mut ps_params: *mut pmo_ps_params) {
    pmo_core_vdev_set_ps_params(vdev, ps_params);
}

// source line 615
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_ps_params(mut vdev: *mut wlan_objmgr_vdev, mut ps_params: *mut pmo_ps_params) -> u32 {
    return pmo_core_vdev_get_ps_params(vdev, ps_params);
}

// source line 621
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_core_vdev_set_ps_opm_mode(mut vdev: *mut wlan_objmgr_vdev, mut opm_mode: u32) -> u32 {
    return pmo_vdev_set_ps_opm_mode(vdev, opm_mode);
}

// source line 627
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_core_vdev_get_ps_opm_mode(mut vdev: *mut wlan_objmgr_vdev, mut opm_mode: *mut u32) -> u32 {
    return pmo_vdev_get_ps_opm_mode(vdev, opm_mode);
}

// source line 634
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_is_arp_offload_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).arp_offload_enable;
}

// source line 643
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_is_igmp_offload_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).igmp_offload_enable;
}

// source line 652
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_set_arp_offload_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    ((*(pmo_psoc_ctx)).psoc_cfg).arp_offload_enable = val;
}

// source line 662
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_set_igmp_offload_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    ((*(pmo_psoc_ctx)).psoc_cfg).igmp_offload_enable = val;
}

// source line 672
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_auto_power_fail_mode(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).auto_power_save_fail_mode;
}

// source line 723
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_is_active_mode_offloaded(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).active_mode_offload;
}

// source line 731
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_is_apf_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return pmo_intersect_apf(pmo_psoc_ctx);
}

// source line 740
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_is_ssdp_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).ssdp;
}

// source line 749
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_runtime_pm_delay(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    if (!(!(pmo_psoc_ctx).is_null())) {
        return (0 as u32);
    }
    return ((*(pmo_psoc_ctx)).psoc_cfg).runtime_pm_delay;
}

// source line 761
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_is_ns_offloaded(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).ns_offload_enable_static;
}

// source line 769
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_sta_dynamic_dtim(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).sta_dynamic_dtim;
}

// source line 777
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_sta_teles_dtim(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).sta_teles_dtim;
}

// source line 785
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_set_sta_teles_dtim(mut psoc: *mut wlan_objmgr_psoc, mut val: u8) {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    ((*(pmo_psoc_ctx)).psoc_cfg).sta_teles_dtim = val;
}

// source line 794
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_sta_min_teles_dtim(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).min_teles_dtim;
}

// source line 802
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_set_sta_min_teles_dtim(mut psoc: *mut wlan_objmgr_psoc, mut val: u8) {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    ((*(pmo_psoc_ctx)).psoc_cfg).min_teles_dtim = val;
}

// source line 811
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_sta_mod_dtim(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).sta_mod_dtim;
}

// source line 819
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_set_sta_mod_dtim(mut psoc: *mut wlan_objmgr_psoc, mut val: u8) {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    ((*(pmo_psoc_ctx)).psoc_cfg).sta_mod_dtim = val;
}

// source line 828
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_is_mc_addr_list_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).enable_mc_list;
}

// source line 836
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_power_save_mode(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).power_save_mode;
}

// source line 844
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_default_power_save_mode(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).default_power_save_mode;
}

// source line 852
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_set_power_save_mode(mut psoc: *mut wlan_objmgr_psoc, mut val: u32) {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    ((*(pmo_psoc_ctx)).psoc_cfg).power_save_mode = val;
}

// source line 861
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_max_ps_poll(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).max_ps_poll;
}

// source line 869
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_power_save_offload_enabled(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    let mut powersave_offload_enabled: u8 = (((1 as i32)) as u8);
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    if (((!((((*(pmo_psoc_ctx)).psoc_cfg).max_ps_poll) != 0))) || ((!((((*(pmo_psoc_ctx)).psoc_cfg).power_save_mode) != 0)))) {
        powersave_offload_enabled = ((((*(pmo_psoc_ctx)).psoc_cfg).power_save_mode) as u8);
    }
    __qdf_trace_noop((((77 as i32)) as u32), ((b"powersave offload enabled type:%d\0".as_ptr()) as *const u8), ((powersave_offload_enabled) as i32));
    return powersave_offload_enabled;
}

// source line 886
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_tgt_psoc_send_idle_roam_suspend_mode(mut psoc: *mut wlan_objmgr_psoc, mut val: u8) -> u32 {
    return pmo_tgt_psoc_send_idle_roam_monitor(psoc, val);
}

// source line 983
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_enable_sap_suspend(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).enable_sap_suspend;
}

// source line 991
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_set_wow_data_inactivity_timeout(mut psoc: *mut wlan_objmgr_psoc, mut val: u8) {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    ((*(pmo_psoc_ctx)).psoc_cfg).wow_data_inactivity_timeout = val;
}

// source line 999
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_is_pkt_filter_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).packet_filter_enabled;
}

// source line 1007
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_active_uc_apf_mode(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).active_uc_apf_mode;
}

// source line 1015
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_active_mc_bc_apf_mode(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).active_mc_bc_apf_mode;
}

// source line 1022
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_is_configure_apf_per_screen_state(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return pmo_core_is_configure_apf_per_screen_state(psoc);
}

// source line 1052
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_sap_mode_bus_suspend(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).is_bus_suspend_enabled_in_sap_mode;
}

// source line 1060
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_go_mode_bus_suspend(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).is_bus_suspend_enabled_in_go_mode;
}

// source line 1068
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_suspend_mode(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).suspend_mode;
}

// source line 1075
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_core_txrx_suspend(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return pmo_core_txrx_suspend(psoc);
}

// source line 1080
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_core_txrx_resume(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return pmo_core_txrx_resume(psoc);
}

// source line 1086
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_notify_system_resume(mut psoc: *mut wlan_objmgr_psoc) {
    pmo_core_system_resume(psoc);
}

// source line 1092
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_moddtim_user_enable(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return pmo_core_vdev_get_moddtim_user_enabled(vdev);
}

// source line 1097
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_set_moddtim_user_enable(mut vdev: *mut wlan_objmgr_vdev, mut value: bool) {
    pmo_core_vdev_set_moddtim_user_enabled(vdev, value);
}

// source line 1103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_moddtim_user_active(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return pmo_core_vdev_get_moddtim_user_active(vdev);
}

// source line 1108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_moddtim_user(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return pmo_core_vdev_get_moddtim_user(vdev);
}

// source line 1114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_ssr_frequency_on_pagefault(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return pmo_get_ssr_frequency_on_pagefault(psoc);
}

// source line 1120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_disconnect_sap_tdls_in_wow(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).disconnect_sap_tdls_in_wow;
}

// source line 1128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_check_icmp_offload(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    return pmo_core_icmp_check_offload(psoc, vdev_id);
}

// source line 1135
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_is_icmp_offload_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    return ((*(pmo_psoc_ctx)).psoc_cfg).is_icmp_offload_enable;
}

// source line 1142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_config_icmp_offload(mut psoc: *mut wlan_objmgr_psoc, mut pmo_icmp_req: *mut pmo_icmp_offload) -> u32 {
    return pmo_tgt_config_icmp_offload_req(psoc, pmo_icmp_req);
}

// source line 1149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_set_vdev_bridge_addr(mut vdev: *mut wlan_objmgr_vdev, mut bridgeaddr: *mut qdf_mac_addr) -> u32 {
    return pmo_set_vdev_bridge_addr(vdev, bridgeaddr);
}

// source line 1155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_vdev_bridge_addr(mut vdev: *mut wlan_objmgr_vdev, mut bridgeaddr: *mut qdf_mac_addr) -> u32 {
    return pmo_get_vdev_bridge_addr(vdev, bridgeaddr);
}

// source line 1161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_is_fw_debug_enable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return ((*(cfg_psoc_get_values(psoc))).__CFG_PMO_FW_DEBUG_ENABLE_internal) != 0;
}

// source line 1167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_get_ns_offload_enable_dynamic(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return pmo_core_get_ns_offload_enable_dynamic(vdev);
}

// source line 1173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_pmo_set_ns_offload_enable_dynamic(mut vdev: *mut wlan_objmgr_vdev, mut trigger: u32, mut ns_offload_enable_dyn: bool) {
    pmo_core_set_ns_offload_enable_dynamic(vdev, trigger, ns_offload_enable_dyn);
    return;
}

