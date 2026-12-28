// ===========================================================================
// LAYER 1: Module Core Logic — wlan_reg_ucfg_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/dispatcher/src/wlan_reg_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_reg_get_current_chan_list: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_reg_get_current_chan_list ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_reg_update_hal_cap_wireless_modes: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_reg_update_hal_cap_wireless_modes ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_reg_get_hal_reg_cap: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_reg_get_hal_reg_cap ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_reg_set_hal_reg_cap: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_reg_set_hal_reg_cap ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_reg_update_hal_reg_range_caps: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_reg_update_hal_reg_range_caps ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_reg_get_cur_6g_ap_pwr_type: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_reg_get_cur_6g_ap_pwr_type ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_reg_is_vlp_depriority_freq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_reg_is_vlp_depriority_freq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_reg_get_num_rules_of_ap_pwr_type: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_reg_get_num_rules_of_ap_pwr_type ; .previous");

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_register_event_handler(mut vdev_id: u8, mut cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    return (0 as u32);
}

// source line 46
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_unregister_event_handler(mut vdev_id: u8, mut cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    return (0 as u32);
}

// source line 53
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_init_handler(mut pdev_id: u8) -> u32 {
    return (0 as u32);
}

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_get_current_chan_list(mut pdev: *mut wlan_objmgr_pdev, mut chan_list: *mut regulatory_channel) -> u32 {
    return reg_get_current_chan_list(pdev, chan_list);
}

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_modify_chan_144(mut pdev: *mut wlan_objmgr_pdev, mut enable_ch_144: bool) -> u32 {
    return reg_modify_chan_144(pdev, enable_ch_144);
}

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_get_en_chan_144(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    return reg_get_en_chan_144(pdev);
}

// source line 78
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_set_config_vars(mut psoc: *mut wlan_objmgr_psoc, mut config_vars: reg_config_vars) -> u32 {
    return reg_set_config_vars(psoc, config_vars);
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_is_regdb_offloaded(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return reg_is_regdb_offloaded(psoc);
}

// source line 89
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_program_mas_chan_list(mut psoc: *mut wlan_objmgr_psoc, mut reg_channels: *mut regulatory_channel, mut alpha2: *mut u8, mut dfs_region: u32) {
    reg_program_mas_chan_list(psoc, reg_channels, alpha2, dfs_region);
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_get_regd_rules(mut pdev: *mut wlan_objmgr_pdev, mut reg_rules: *mut reg_rule_info) -> u32 {
    return reg_get_regd_rules(pdev, reg_rules);
}

// source line 104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_program_default_cc(mut pdev: *mut wlan_objmgr_pdev, mut regdmn: u16) -> u32 {
    return reg_program_default_cc(pdev, regdmn);
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_program_cc(mut pdev: *mut wlan_objmgr_pdev, mut rd: *mut cc_regdmn_s) -> u32 {
    return reg_program_chan_list(pdev, rd);
}

// source line 117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_get_current_cc(mut pdev: *mut wlan_objmgr_pdev, mut rd: *mut cc_regdmn_s) -> u32 {
    return reg_get_current_cc(pdev, rd);
}

// source line 125
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_set_band(mut pdev: *mut wlan_objmgr_pdev, mut band_bitmap: u32) -> u32 {
    return reg_set_band(pdev, band_bitmap);
}

// source line 131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_get_band(mut pdev: *mut wlan_objmgr_pdev, mut band_bitmap: *mut u32) -> u32 {
    return reg_get_band(pdev, band_bitmap);
}

// source line 137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_notify_sap_event(mut pdev: *mut wlan_objmgr_pdev, mut sap_state: bool) -> u32 {
    return reg_notify_sap_event(pdev, sap_state);
}

// source line 143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_set_fcc_constraint(mut pdev: *mut wlan_objmgr_pdev, mut fcc_constraint: bool) -> u32 {
    return reg_set_fcc_constraint(pdev, fcc_constraint);
}

// source line 149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_get_current_country(mut psoc: *mut wlan_objmgr_psoc, mut country_code: *mut u8) -> u32 {
    return reg_read_current_country(psoc, country_code);
}

// source line 155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_set_default_country(mut psoc: *mut wlan_objmgr_psoc, mut country: *mut u8) -> u32 {
    return reg_set_default_country(psoc, country);
}

// source line 161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_get_keep_6ghz_sta_cli_connection(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    return reg_get_keep_6ghz_sta_cli_connection(pdev);
}

// source line 167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_set_keep_6ghz_sta_cli_connection(mut pdev: *mut wlan_objmgr_pdev, mut keep_6ghz_sta_cli_connection: bool) -> u32 {
    return reg_set_keep_6ghz_sta_cli_connection(pdev, keep_6ghz_sta_cli_connection);
}

// source line 175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_is_user_country_set_allowed(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return reg_is_user_country_set_allowed(psoc);
}

// source line 180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_is_fcc_constraint_set(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    return reg_is_fcc_constraint_set(pdev);
}

// source line 186
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_get_default_country(mut psoc: *mut wlan_objmgr_psoc, mut country_code: *mut u8) -> u32 {
    return reg_read_default_country(psoc, country_code);
}

// source line 192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_set_country(mut pdev: *mut wlan_objmgr_pdev, mut country: *mut u8) -> u32 {
    return reg_set_country(pdev, country);
}

// source line 198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_reset_country(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return reg_reset_country(psoc);
}

// source line 203
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_enable_dfs_channels(mut pdev: *mut wlan_objmgr_pdev, mut dfs_enable: bool) -> u32 {
    return reg_enable_dfs_channels(pdev, dfs_enable);
}

// source line 209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_register_chan_change_callback(mut psoc: *mut wlan_objmgr_psoc, mut cbk: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    reg_register_chan_change_callback(psoc, core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_objmgr_pdev, *mut regulatory_channel, *mut avoid_freq_ind_data, *mut core::ffi::c_void)>>((cbk) as *const ()), arg);
}

// source line 216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_unregister_chan_change_callback(mut psoc: *mut wlan_objmgr_psoc, mut cbk: *mut core::ffi::c_void) {
    reg_unregister_chan_change_callback(psoc, core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_objmgr_pdev, *mut regulatory_channel, *mut avoid_freq_ind_data, *mut core::ffi::c_void)>>((cbk) as *const ()));
}

// source line 295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_get_cc_and_src(mut psoc: *mut wlan_objmgr_psoc, mut alpha2: *mut u8) -> u32 {
    return reg_get_cc_and_src(psoc, alpha2);
}

// source line 301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_unit_simulate_ch_avoid(mut psoc: *mut wlan_objmgr_psoc, mut ch_avoid: *mut ch_avoid_ind_type) {
    reg_process_ch_avoid_event(psoc, ch_avoid);
}

// source line 307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_ch_avoid(mut psoc: *mut wlan_objmgr_psoc, mut ch_avoid: *mut ch_avoid_ind_type) {
    reg_process_ch_avoid_event(psoc, ch_avoid);
}

// source line 314
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_ch_avoid_ext(mut psoc: *mut wlan_objmgr_psoc, mut ch_avoid: *mut ch_avoid_ind_type) {
    reg_process_ch_avoid_ext_event(psoc, ch_avoid);
}

// source line 322
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_11d_vdev_delete_update(mut psoc: *mut wlan_objmgr_psoc, mut op_mode: u32, mut vdev_id: u32) -> u32 {
    return reg_11d_vdev_delete_update(psoc, op_mode, vdev_id);
}

// source line 329
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_11d_vdev_created_update(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return reg_11d_vdev_created_update(vdev);
}

// source line 335
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_update_hal_cap_wireless_modes(mut psoc: *mut wlan_objmgr_psoc, mut modes: u64, mut phy_id: u8) -> u32 {
    return reg_update_hal_cap_wireless_modes(psoc, modes, phy_id);
}

// source line 343
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_get_hal_reg_cap(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_psoc_host_hal_reg_capabilities_ext {
    return reg_get_hal_reg_cap(psoc);
}

// source line 350
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_set_hal_reg_cap(mut psoc: *mut wlan_objmgr_psoc, mut hal_reg_cap: *mut wlan_psoc_host_hal_reg_capabilities_ext, mut phy_cnt: u16) -> u32 {
    return reg_set_hal_reg_cap(psoc, hal_reg_cap, phy_cnt);
}

// source line 359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_update_hal_reg_range_caps(mut psoc: *mut wlan_objmgr_psoc, mut low_2g_chan: u32, mut high_2g_chan: u32, mut low_5g_chan: u32, mut high_5g_chan: u32, mut phy_id: u8) -> u32 {
    return reg_update_hal_reg_range_caps(psoc, low_2g_chan, high_2g_chan, low_5g_chan, high_5g_chan, phy_id);
}

// source line 375
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_cache_channel_freq_state(mut pdev: *mut wlan_objmgr_pdev, mut channel_list: *mut u32, mut num_channels: u32) {
    reg_cache_channel_freq_state(pdev, channel_list, num_channels);
}

// source line 383
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_restore_cached_channels(mut pdev: *mut wlan_objmgr_pdev) {
    reg_restore_cached_channels(pdev);
}

// source line 388
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_disable_cached_channels(mut pdev: *mut wlan_objmgr_pdev) {
    reg_disable_cached_channels(pdev);
}

// source line 395
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_set_ignore_fw_reg_offload_ind(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return reg_set_ignore_fw_reg_offload_ind(psoc);
}

// source line 410
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_set_cur_6g_ap_pwr_type(mut pdev: *mut wlan_objmgr_pdev, mut reg_cur_6g_ap_pwr_type: u32) -> u32 {
    return reg_set_cur_6g_ap_pwr_type(pdev, reg_cur_6g_ap_pwr_type);
}

// source line 417
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_get_cur_6g_ap_pwr_type(mut pdev: *mut wlan_objmgr_pdev, mut reg_cur_6g_ap_pwr_type: *mut u32) -> u32 {
    return reg_get_cur_6g_ap_pwr_type(pdev, reg_cur_6g_ap_pwr_type);
}

// source line 517
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_is_vlp_depriority_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    return reg_is_vlp_depriority_freq(pdev, freq);
}

// source line 526
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_reg_get_num_rules_of_ap_pwr_type(mut pdev: *mut wlan_objmgr_pdev, mut ap_pwr_type: u32) -> u8 {
    return reg_get_num_rules_of_ap_pwr_type(pdev, ap_pwr_type);
}

