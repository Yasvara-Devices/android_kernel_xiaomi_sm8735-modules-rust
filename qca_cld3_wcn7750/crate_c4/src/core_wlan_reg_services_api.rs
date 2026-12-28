// ===========================================================================
// LAYER 1: Module Core Logic — wlan_reg_services_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/dispatcher/src/wlan_reg_services_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_get_pwrmode_chan_list: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_get_pwrmode_chan_list ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_get_current_chan_list: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_get_current_chan_list ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_get_bw_value: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_get_bw_value ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_get_6g_ap_master_chan_list: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_get_6g_ap_master_chan_list ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_freq_to_chan: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_freq_to_chan ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_legacy_chan_to_freq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_legacy_chan_to_freq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_get_freq_range: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_get_freq_range ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_get_tx_ops: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_get_tx_ops ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_is_range_overlap_2g: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_is_range_overlap_2g ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_chan_band_to_freq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_chan_band_to_freq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_get_5g_bonded_channel_state_for_pwrmode: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_get_5g_bonded_channel_state_for_pwrmode ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_set_channel_params_for_pwrmode: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_set_channel_params_for_pwrmode ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_freq_to_band: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_freq_to_band ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_freq_width_to_chan_op_class: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_freq_width_to_chan_op_class ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_freq_width_to_chan_op_class_auto: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_freq_width_to_chan_op_class_auto ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_get_5g_bonded_channel_and_state_for_pwrmode: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_get_5g_bonded_channel_and_state_for_pwrmode ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_get_bonded_channel_state_for_pwrmode: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_get_bonded_channel_state_for_pwrmode ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_is_2ghz_op_class: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_is_2ghz_op_class ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_is_6ghz_op_class: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_is_6ghz_op_class ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_is_5dot9_ghz_supported: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_is_5dot9_ghz_supported ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_get_cur_6g_ap_pwr_type: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_get_cur_6g_ap_pwr_type ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_get_cur_6g_client_type: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_get_cur_6g_client_type ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_get_6g_chan_ap_power: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_get_6g_chan_ap_power ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_set_ap_pwr_and_update_chan_list: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_set_ap_pwr_and_update_chan_list ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_get_num_rules_of_ap_pwr_type: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_get_num_rules_of_ap_pwr_type ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_is_chwidth_supported: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_is_chwidth_supported ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_psd_2_eirp: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_psd_2_eirp ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_get_best_pwr_mode: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_get_best_pwr_mode ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_reg_get_eirp_pwr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_reg_get_eirp_pwr ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_is_sup_chan_entry_afc_done: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_is_sup_chan_entry_afc_done ; .previous");

// source line 46
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_read_default_country(mut psoc: *mut wlan_objmgr_psoc, mut country: *mut u8) -> u32 {
    return reg_read_default_country(psoc, country);
}

// source line 55
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_next_lower_bandwidth(mut ch_width: u32) -> u32 {
    return get_next_lower_bandwidth(ch_width);
}

// source line 60
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_read_current_country(mut psoc: *mut wlan_objmgr_psoc, mut country: *mut u8) -> u32 {
    return reg_read_current_country(psoc, country);
}

// source line 69
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_max_5g_bw_from_country_code(mut pdev: *mut wlan_objmgr_pdev, mut cc: u16, mut max_bw_5g: *mut u16) -> u32 {
    return reg_get_max_5g_bw_from_country_code(pdev, cc, max_bw_5g);
}

// source line 80
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_max_5g_bw_from_regdomain(mut pdev: *mut wlan_objmgr_pdev, mut regdmn: u16, mut max_bw_5g: *mut u16) -> u32 {
    return reg_get_max_5g_bw_from_regdomain(pdev, regdmn, max_bw_5g);
}

// source line 91
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_max_bw_5G_for_fo(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return ((reg_get_max_bw_5G_for_fo(pdev)) as u32);
}

// source line 96
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_regdb_offloaded(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return reg_is_regdb_offloaded(psoc);
}

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_pwrmode_chan_list(mut pdev: *mut wlan_objmgr_pdev, mut chan_list: *mut regulatory_channel, mut in_6g_pwr_mode: i32) -> u32 {
    return reg_get_pwrmode_chan_list(pdev, chan_list, in_6g_pwr_mode);
}

// source line 113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_check_if_6g_pwr_type_supp_for_chan(mut pdev: *mut wlan_objmgr_pdev, mut ap_pwr_type: u32, mut chan_idx: u32) -> u32 {
    return reg_check_if_6g_pwr_type_supp_for_chan(pdev, ap_pwr_type, chan_idx);
}

// source line 124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_best_6g_power_type(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut pwr_type_6g: *mut u32, mut ap_pwr_type: u32, mut chan_freq: u32, mut rf_mode_force_pwr_type: i8) -> u32 {
    return reg_get_best_6g_power_type(psoc, pdev, pwr_type_6g, ap_pwr_type, chan_freq, rf_mode_force_pwr_type);
}

// source line 137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_dfs_region(mut pdev: *mut wlan_objmgr_pdev, mut dfs_reg: *mut u32) -> u32 {
    reg_get_current_dfs_region(pdev, dfs_reg);
    return (0 as u32);
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_chan_disabled_and_not_nol(mut chan: *mut regulatory_channel) -> bool {
    return reg_is_chan_disabled_and_not_nol(chan);
}

// source line 153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_current_chan_list(mut pdev: *mut wlan_objmgr_pdev, mut chan_list: *mut regulatory_channel) -> u32 {
    return reg_get_current_chan_list(pdev, chan_list);
}

// source line 161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_freq_enabled(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut in_6g_pwr_mode: i32) -> bool {
    return reg_is_freq_enabled(pdev, freq, in_6g_pwr_mode);
}

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_freq_idx_enabled(mut pdev: *mut wlan_objmgr_pdev, mut freq_idx: u32, mut in_6g_pwr_mode: i32) -> bool {
    return reg_is_freq_idx_enabled(pdev, freq_idx, in_6g_pwr_mode);
}

// source line 176
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_secondary_current_chan_list(mut pdev: *mut wlan_objmgr_pdev, mut chan_list: *mut regulatory_channel) -> u32 {
    return reg_get_secondary_current_chan_list(pdev, chan_list);
}

// source line 203
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_bw_value(mut bw: u32) -> u16 {
    return reg_get_bw_value(bw);
}

// source line 210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_set_dfs_region(mut pdev: *mut wlan_objmgr_pdev, mut dfs_reg: u32) {
    reg_set_dfs_region(pdev, dfs_reg);
}

// source line 216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_domain_from_country_code(mut reg_domain_ptr: *mut u32, mut country_alpha2: *const u8, mut source: u32) -> u32 {
    return reg_get_domain_from_country_code(reg_domain_ptr, country_alpha2, source);
}

// source line 225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_dmn_get_opclass_from_channel(mut country: *mut u8, mut channel: u8, mut offset: u8) -> u16 {
    return reg_dmn_get_opclass_from_channel(country, channel, offset);
}

// source line 233
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_band_cap_from_op_class(mut country: *const u8, mut num_of_opclass: u8, mut opclass: *const u8) -> u8 {
    return reg_get_band_cap_from_op_class(country, num_of_opclass, opclass);
}

// source line 241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_opclass_from_freq_width(mut country: *mut u8, mut freq: u32, mut ch_width: u16, mut behav_limit: u16) -> u8 {
    return reg_dmn_get_opclass_from_freq_width(country, freq, ch_width, behav_limit);
}

// source line 250
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_dmn_print_channels_in_opclass(mut country: *mut u8, mut opclass: u8) {
    reg_dmn_print_channels_in_opclass(country, opclass);
}

// source line 256
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_dmn_get_chanwidth_from_opclass(mut country: *mut u8, mut channel: u8, mut opclass: u8) -> u16 {
    return reg_dmn_get_chanwidth_from_opclass(country, channel, opclass);
}

// source line 264
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_dmn_get_chanwidth_from_opclass_auto(mut country: *mut u8, mut channel: u8, mut opclass: u8) -> u16 {
    return reg_dmn_get_chanwidth_from_opclass_auto(country, channel, opclass);
}

// source line 272
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_dmn_set_curr_opclasses(mut num_classes: u8, mut class: *mut u8) -> u16 {
    return reg_dmn_set_curr_opclasses(num_classes, class);
}

// source line 278
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_dmn_get_curr_opclasses(mut num_classes: *mut u8, mut class: *mut u8) -> u16 {
    return reg_dmn_get_curr_opclasses(num_classes, class);
}

// source line 285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_opclass_details(mut pdev: *mut wlan_objmgr_pdev, mut reg_ap_cap: *mut regdmn_ap_cap_opclass_t, mut n_opclasses: *mut u8, mut max_supp_op_class: u8, mut global_tbl_lookup: bool, mut in_6g_pwr_mode: i32) -> u32 {
    return reg_get_opclass_details(pdev, reg_ap_cap, n_opclasses, max_supp_op_class, global_tbl_lookup, in_6g_pwr_mode);
}

// source line 299
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_opclass_for_cur_hwmode(mut pdev: *mut wlan_objmgr_pdev, mut reg_ap_cap: *mut regdmn_ap_cap_opclass_t, mut n_opclasses: *mut u8, mut max_supp_op_class: u8, mut global_tbl_lookup: bool, mut max_chwidth: u32, mut is_80p80_supp: bool, mut in_6g_pwr_mode: i32) -> u32 {
    return reg_get_opclass_for_cur_hwmode(pdev, reg_ap_cap, n_opclasses, max_supp_op_class, global_tbl_lookup, max_chwidth, is_80p80_supp, in_6g_pwr_mode);
}

// source line 316
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_cc_and_src(mut psoc: *mut wlan_objmgr_psoc, mut alpha: *mut u8) -> u32 {
    return reg_get_cc_and_src(psoc, alpha);
}

// source line 322
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_regulatory_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_unreg_psoc_create: {
        '__lbl_unreg_psoc_destroy: {
            '__lbl_unreg_pdev_create: {
                status = wlan_objmgr_register_psoc_create_handler((((13 as i32)) as u32), Some(wlan_regulatory_psoc_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if ((status) != ((0 as u32))) {
                    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to register reg psoc obj create handler\0".as_ptr()) as *const u8), ((b"wlan_regulatory_init\0".as_ptr()) as *const u8));
                    return status;
                }
                status = wlan_objmgr_register_psoc_destroy_handler((((13 as i32)) as u32), Some(wlan_regulatory_psoc_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if ((status) != ((0 as u32))) {
                    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to register reg psoc obj create handler\0".as_ptr()) as *const u8), ((b"wlan_regulatory_init\0".as_ptr()) as *const u8));
                    break '__lbl_unreg_psoc_create;
                }
                status = wlan_objmgr_register_pdev_create_handler((((13 as i32)) as u32), Some(wlan_regulatory_pdev_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if ((status) != ((0 as u32))) {
                    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to register reg psoc obj create handler\0".as_ptr()) as *const u8), ((b"wlan_regulatory_init\0".as_ptr()) as *const u8));
                    break '__lbl_unreg_psoc_destroy;
                }
                status = wlan_objmgr_register_pdev_destroy_handler((((13 as i32)) as u32), Some(wlan_regulatory_pdev_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if ((status) != ((0 as u32))) {
                    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to register reg psoc obj create handler\0".as_ptr()) as *const u8), ((b"wlan_regulatory_init\0".as_ptr()) as *const u8));
                    break '__lbl_unreg_pdev_create;
                }
                channel_map = (((&raw const (channel_map_global))) as *const chan_map);
                __qdf_trace_noop((((81 as i32)) as u32), ((b"regulatory handlers registered with obj mgr\0".as_ptr()) as *const u8));
                return status;
            } // label: unreg_pdev_create
            status = wlan_objmgr_unregister_pdev_create_handler((((13 as i32)) as u32), Some(wlan_regulatory_pdev_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        } // label: unreg_psoc_destroy
        status = wlan_objmgr_unregister_psoc_destroy_handler((((13 as i32)) as u32), Some(wlan_regulatory_psoc_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: unreg_psoc_create
    status = wlan_objmgr_unregister_psoc_create_handler((((13 as i32)) as u32), Some(wlan_regulatory_psoc_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 383
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_regulatory_deinit() -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ret_status: u32 = (0 as u32);
    status = wlan_objmgr_unregister_pdev_destroy_handler((((13 as i32)) as u32), Some(wlan_regulatory_pdev_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to unregister reg pdev obj destroy handler\0".as_ptr()) as *const u8), ((b"wlan_regulatory_deinit\0".as_ptr()) as *const u8));
        ret_status = status;
    }
    status = wlan_objmgr_unregister_pdev_create_handler((((13 as i32)) as u32), Some(wlan_regulatory_pdev_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to unregister reg pdev obj create handler\0".as_ptr()) as *const u8), ((b"wlan_regulatory_deinit\0".as_ptr()) as *const u8));
        ret_status = status;
    }
    status = wlan_objmgr_unregister_psoc_destroy_handler((((13 as i32)) as u32), Some(wlan_regulatory_psoc_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to unregister reg psoc obj destroy handler\0".as_ptr()) as *const u8), ((b"wlan_regulatory_deinit\0".as_ptr()) as *const u8));
        ret_status = status;
    }
    status = wlan_objmgr_unregister_psoc_create_handler((((13 as i32)) as u32), Some(wlan_regulatory_psoc_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to unregister reg psoc obj create handler\0".as_ptr()) as *const u8), ((b"wlan_regulatory_deinit\0".as_ptr()) as *const u8));
        ret_status = status;
    }
    __qdf_trace_noop((((81 as i32)) as u32), ((b"deregistered callbacks with obj mgr\0".as_ptr()) as *const u8));
    return ret_status;
}

// source line 426
unsafe extern "C" fn regulatory_assign_register_master_ext_handler(mut psoc: *mut wlan_objmgr_psoc, mut tx_ops: *mut wlan_lmac_if_reg_tx_ops) {
    if ((*(tx_ops)).register_master_ext_handler).is_some() {
        (((*(tx_ops)).register_master_ext_handler).unwrap_unchecked())(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
}

// source line 434
unsafe extern "C" fn regulatory_assign_unregister_master_ext_handler(mut psoc: *mut wlan_objmgr_psoc, mut tx_ops: *mut wlan_lmac_if_reg_tx_ops) {
    if ((*(tx_ops)).unregister_master_ext_handler).is_some() {
        (((*(tx_ops)).unregister_master_ext_handler).unwrap_unchecked())(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
}

// source line 441
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_6g_ap_master_chan_list(mut pdev: *mut wlan_objmgr_pdev, mut ap_pwr_type: u32, mut chan_list: *mut regulatory_channel) -> u32 {
    return reg_get_6g_ap_master_chan_list(pdev, ap_pwr_type, chan_list);
}

// source line 450
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_power_string(mut power_type: u32) -> *const u8 {
    return reg_get_power_string(power_type);
}

// source line 475
unsafe extern "C" fn regulatory_assign_register_afc_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut tx_ops: *mut wlan_lmac_if_reg_tx_ops) {
}

// source line 481
unsafe extern "C" fn regulatory_assign_unregister_afc_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut tx_ops: *mut wlan_lmac_if_reg_tx_ops) {
}

// source line 513
#[unsafe(no_mangle)]
pub unsafe extern "C" fn regulatory_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_reg_tx_ops = reg_get_psoc_tx_ops(psoc);
    if ((*(tx_ops)).register_master_handler).is_some() {
        (((*(tx_ops)).register_master_handler).unwrap_unchecked())(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    regulatory_assign_register_master_ext_handler(psoc, tx_ops);
    regulatory_assign_register_afc_event_handler(psoc, tx_ops);
    if ((*(tx_ops)).register_11d_new_cc_handler).is_some() {
        (((*(tx_ops)).register_11d_new_cc_handler).unwrap_unchecked())(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    if ((*(tx_ops)).register_ch_avoid_event_handler).is_some() {
        (((*(tx_ops)).register_ch_avoid_event_handler).unwrap_unchecked())(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    if ((*(tx_ops)).register_rate2power_table_update_event_handler).is_some() {
        (((*(tx_ops)).register_rate2power_table_update_event_handler).unwrap_unchecked())(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    return (0 as u32);
}

// source line 533
#[unsafe(no_mangle)]
pub unsafe extern "C" fn regulatory_psoc_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_reg_tx_ops = reg_get_psoc_tx_ops(psoc);
    if ((*(tx_ops)).unregister_11d_new_cc_handler).is_some() {
        (((*(tx_ops)).unregister_11d_new_cc_handler).unwrap_unchecked())(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    if ((*(tx_ops)).unregister_master_handler).is_some() {
        (((*(tx_ops)).unregister_master_handler).unwrap_unchecked())(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    regulatory_assign_unregister_master_ext_handler(psoc, tx_ops);
    regulatory_assign_unregister_afc_event_handler(psoc, tx_ops);
    if ((*(tx_ops)).unregister_ch_avoid_event_handler).is_some() {
        (((*(tx_ops)).unregister_ch_avoid_event_handler).unwrap_unchecked())(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    if ((*(tx_ops)).unregister_rate2power_table_update_event_handler).is_some() {
        (((*(tx_ops)).unregister_rate2power_table_update_event_handler).unwrap_unchecked())(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    return (0 as u32);
}

// source line 559
unsafe extern "C" fn reg_is_cntry_set_pending(mut pdev: *mut wlan_objmgr_pdev, mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut soc_reg: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut phy_id: u8 = 0 as u8;
    soc_reg = reg_get_psoc_obj(psoc);
    if (!(!(soc_reg).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_is_cntry_set_pending\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    tx_ops = reg_get_psoc_tx_ops(psoc);
    if ((*(tx_ops)).get_phy_id_from_pdev_id).is_some() {
        (((*(tx_ops)).get_phy_id_from_pdev_id).unwrap_unchecked())(psoc, wlan_objmgr_pdev_get_pdev_id(pdev), (((&raw mut (phy_id))) as *mut u8));
    } else {
        phy_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    }
    return ((((((((((*((((&raw mut (*(soc_reg)).new_user_ctry_pending)) as *mut bool)).wrapping_offset((phy_id) as isize))) as i32)) != 0) || (((((*((((&raw mut (*(soc_reg)).new_init_ctry_pending)) as *mut bool)).wrapping_offset((phy_id) as isize))) as i32)) != 0))) || (((((*((((&raw mut (*(soc_reg)).new_11d_ctry_pending)) as *mut bool)).wrapping_offset((phy_id) as isize))) as i32)) != 0))) || (((((*((((&raw mut (*(soc_reg)).world_country_pending)) as *mut bool)).wrapping_offset((phy_id) as isize))) as i32)) != 0));
}

// source line 596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn regulatory_pdev_open(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut parent_psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut soc_reg_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev private obj is NULL\0".as_ptr()) as *const u8), ((b"regulatory_pdev_open\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(pdev_priv_obj)).pdev_opened = ((1 as i32)) != 0;
    parent_psoc = wlan_pdev_get_psoc(pdev);
    soc_reg_obj = reg_get_psoc_obj(parent_psoc);
    if (!(!(soc_reg_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"regulatory_pdev_open\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((*(soc_reg_obj)).ch_avoid_ind) != 0 {
        wlan_objmgr_iterate_obj_list(parent_psoc, (((1 as i32)) as u32), Some(reg_update_unsafe_ch), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((1 as i32)) as u8), (((22 as i32)) as u32));
    }
    if reg_is_cntry_set_pending(pdev, parent_psoc) {
        return (0 as u32);
    }
    reg_send_scheduler_msg_nb(parent_psoc, pdev);
    return (0 as u32);
}

// source line 632
#[unsafe(no_mangle)]
pub unsafe extern "C" fn regulatory_pdev_close(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut soc_reg: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev private obj is NULL\0".as_ptr()) as *const u8), ((b"regulatory_pdev_close\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(pdev_priv_obj)).pdev_opened = ((0 as i32)) != 0;
    psoc = wlan_pdev_get_psoc(pdev);
    soc_reg = reg_get_psoc_obj(psoc);
    if (!(!(soc_reg).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"regulatory_pdev_close\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    reg_reset_ctry_pending_hints(soc_reg);
    return (0 as u32);
}

// source line 658
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_freq_to_chan(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> u8 {
    return reg_freq_to_chan(pdev, freq);
}

// source line 666
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_legacy_chan_to_freq(mut pdev: *mut wlan_objmgr_pdev, mut chan_num: u8) -> u32 {
    return ((reg_legacy_chan_to_freq(pdev, chan_num)) as u32);
}

// source line 674
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_set_country(mut pdev: *mut wlan_objmgr_pdev, mut country: *mut u8) -> u32 {
    return reg_set_country(pdev, country);
}

// source line 680
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_set_11d_country(mut pdev: *mut wlan_objmgr_pdev, mut country: *mut u8) -> u32 {
    return reg_set_11d_country(pdev, country);
}

// source line 686
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_world(mut country: *mut u8) -> bool {
    return reg_is_world_alpha2(country);
}

// source line 691
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_us(mut country: *mut u8) -> bool {
    return reg_is_us_alpha2(country);
}

// source line 696
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_etsi(mut country: *mut u8) -> bool {
    return reg_is_etsi_alpha2(country);
}

// source line 701
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_register_chan_change_callback(mut psoc: *mut wlan_objmgr_psoc, mut cbk: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    reg_register_chan_change_callback(psoc, core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_objmgr_pdev, *mut regulatory_channel, *mut avoid_freq_ind_data, *mut core::ffi::c_void)>>((cbk) as *const ()), arg);
}

// source line 709
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_unregister_chan_change_callback(mut psoc: *mut wlan_objmgr_psoc, mut cbk: *mut core::ffi::c_void) {
    reg_unregister_chan_change_callback(psoc, core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_objmgr_pdev, *mut regulatory_channel, *mut avoid_freq_ind_data, *mut core::ffi::c_void)>>((cbk) as *const ()));
}

// source line 716
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_register_ctry_change_callback(mut psoc: *mut wlan_objmgr_psoc, mut cbk: *mut core::ffi::c_void) {
    reg_register_ctry_change_callback(psoc, core::mem::transmute::<*const (), Option<unsafe extern "C" fn(u8)>>((cbk) as *const ()));
}

// source line 722
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_unregister_ctry_change_callback(mut psoc: *mut wlan_objmgr_psoc, mut cbk: *mut core::ffi::c_void) {
    reg_unregister_ctry_change_callback(psoc, core::mem::transmute::<*const (), Option<unsafe extern "C" fn(u8)>>((cbk) as *const ()));
}

// source line 729
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_11d_offloaded(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return reg_is_11d_offloaded(psoc);
}

// source line 734
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_11d_enabled_on_host(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return reg_11d_enabled_on_host(psoc);
}

// source line 739
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_etsi_regdmn(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    return reg_is_etsi_regdmn(pdev);
}

// source line 744
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_etsi_srd_chan_allowed_master_mode(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    return reg_is_etsi_srd_chan_allowed_master_mode(pdev);
}

// source line 750
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_6ghz_band_set(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    return reg_is_6ghz_band_set(pdev);
}

// source line 755
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_keep_6ghz_sta_cli_connection(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    return reg_get_keep_6ghz_sta_cli_connection(pdev);
}

// source line 759
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_fcc_constraint(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    return reg_get_fcc_constraint(pdev, freq);
}

// source line 764
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_country_max_allowed_bw(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return reg_get_country_max_allowed_bw(pdev);
}

// source line 769
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_chip_mode(mut pdev: *mut wlan_objmgr_pdev, mut chip_mode: *mut u64) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((13 as i32)) as u32))) as *mut wlan_regulatory_pdev_priv_obj);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev private obj is NULL\0".as_ptr()) as *const u8), ((b"wlan_reg_get_chip_mode\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (*(chip_mode)) = (*(pdev_priv_obj)).wireless_modes;
    return (0 as u32);
}

// source line 787
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_phybitmap(mut pdev: *mut wlan_objmgr_pdev, mut phybitmap: *mut u16) -> u32 {
    return reg_get_phybitmap(pdev, phybitmap);
}

// source line 794
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_phybitmap_support_11be(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut cur_max_phymode: u32 = reg_get_max_phymode(pdev, (((7 as i32)) as u32), (0 as u32));
    return ((cur_max_phymode) == ((((7 as i32)) as u32)));
}

// source line 803
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_11d_scan_inprogress(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return reg_is_11d_scan_inprogress(psoc);
}

// source line 808
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_freq_range(mut pdev: *mut wlan_objmgr_pdev, mut low_2g: *mut u32, mut high_2g: *mut u32, mut low_5g: *mut u32, mut high_5g: *mut u32) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((13 as i32)) as u32))) as *mut wlan_regulatory_pdev_priv_obj);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev private obj is NULL\0".as_ptr()) as *const u8), ((b"wlan_reg_get_freq_range\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    if !(low_2g).is_null() {
        (*(low_2g)) = (*(pdev_priv_obj)).range_2g_low;
    }
    if !(high_2g).is_null() {
        (*(high_2g)) = (*(pdev_priv_obj)).range_2g_high;
    }
    if !(low_5g).is_null() {
        (*(low_5g)) = (*(pdev_priv_obj)).range_5g_low;
    }
    if !(high_5g).is_null() {
        (*(high_5g)) = (*(pdev_priv_obj)).range_5g_high;
    }
    return (0 as u32);
}

// source line 842
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_tx_ops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_reg_tx_ops {
    return reg_get_psoc_tx_ops(psoc);
}

// source line 849
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_curr_regdomain(mut pdev: *mut wlan_objmgr_pdev, mut cur_regdmn: *mut cur_regdmn_info) -> u32 {
    return reg_get_curr_regdomain(pdev, cur_regdmn);
}

// source line 855
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_max_5ghz_ch_num() -> u8 {
    return reg_max_5ghz_ch_num();
}

// source line 861
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_min_24ghz_chan_freq() -> u32 {
    return reg_min_24ghz_chan_freq();
}

// source line 866
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_max_24ghz_chan_freq() -> u32 {
    return reg_max_24ghz_chan_freq();
}

// source line 871
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_min_5ghz_chan_freq() -> u32 {
    return reg_min_5ghz_chan_freq();
}

// source line 876
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_max_5ghz_chan_freq() -> u32 {
    return reg_max_5ghz_chan_freq();
}

// source line 882
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_24ghz_ch_freq(mut freq: u32) -> bool {
    return reg_is_24ghz_ch_freq(freq);
}

// source line 887
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_5ghz_ch_freq(mut freq: u32) -> bool {
    return reg_is_5ghz_ch_freq(freq);
}

// source line 892
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_5ghz_unii3_chan_freq(mut freq: u32) -> bool {
    return reg_is_5ghz_unii3_chan_freq(freq);
}

// source line 897
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_range_overlap_2g(mut low_freq: u32, mut high_freq: u32) -> bool {
    return reg_is_range_overlap_2g(low_freq, high_freq);
}

// source line 904
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_range_overlap_5g(mut low_freq: u32, mut high_freq: u32) -> bool {
    return reg_is_range_overlap_5g(low_freq, high_freq);
}

// source line 909
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_freq_indoor(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    return reg_is_freq_indoor(pdev, freq);
}

// source line 914
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_min_chwidth(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> u16 {
    return reg_get_min_chwidth(pdev, freq);
}

// source line 920
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_max_chwidth(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> u16 {
    return reg_get_max_chwidth(pdev, freq);
}

// source line 927
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_next_lower_bandwidth(mut ch_width: u32) -> u32 {
    return get_next_lower_bandwidth(ch_width);
}

// source line 933
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_next_higher_bandwidth(mut ch_width: u32) -> u32 {
    return reg_get_next_higher_bandwidth(ch_width);
}

// source line 939
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_freq_indoor_in_secondary_list(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    return reg_is_freq_indoor_in_secondary_list(pdev, freq);
}

// source line 947
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_6ghz_chan_freq(mut freq: u16) -> bool {
    return reg_is_6ghz_chan_freq(freq);
}

// source line 952
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_6g_ap_type_invalid(mut ap_6g_pwr_type: u32) -> bool {
    return reg_is_6g_ap_type_invalid(ap_6g_pwr_type);
}

// source line 971
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_min_6ghz_chan_freq() -> u16 {
    return reg_min_6ghz_chan_freq();
}

// source line 976
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_max_6ghz_chan_freq() -> u16 {
    return reg_max_6ghz_chan_freq();
}

// source line 981
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_6ghz_psc_chan_freq(mut freq: u16) -> bool {
    return reg_is_6ghz_psc_chan_freq(freq);
}

// source line 986
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_6g_freq_indoor(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    return reg_is_6g_freq_indoor(pdev, freq);
}

// source line 992
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_max_txpower_for_6g_tpe(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut bw: u8, mut reg_ap: u32, mut reg_client: u32, mut is_psd: bool, mut tx_power: *mut u8) -> u32 {
    return reg_get_max_txpower_for_6g_tpe(pdev, freq, bw, reg_ap, reg_client, is_psd, tx_power);
}

// source line 1005
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_6ghz_unii5_chan_freq(mut freq: u32) -> bool {
    return reg_is_6ghz_unii5_chan_freq(freq);
}

// source line 1012
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_band_channel_list(mut pdev: *mut wlan_objmgr_pdev, mut band_mask: u8, mut channel_list: *mut regulatory_channel) -> u16 {
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_reg_get_band_channel_list\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    return reg_get_band_channel_list(pdev, band_mask, channel_list);
}

// source line 1026
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_band_channel_list_for_pwrmode(mut pdev: *mut wlan_objmgr_pdev, mut band_mask: u8, mut channel_list: *mut regulatory_channel, mut in_6g_pwr_type: i32, mut treat_nol_as_enabled: bool) -> u16 {
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_reg_get_band_channel_list_for_pwrmode\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    return reg_get_band_channel_list_for_pwrmode(pdev, band_mask, channel_list, in_6g_pwr_type, treat_nol_as_enabled);
}

// source line 1048
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_secondary_band_channel_list(mut pdev: *mut wlan_objmgr_pdev, mut band_mask: u8, mut channel_list: *mut regulatory_channel) -> u16 {
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_reg_get_secondary_band_channel_list\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    return reg_get_secondary_band_channel_list(pdev, band_mask, channel_list);
}

// source line 1063
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_chan_band_to_freq(mut pdev: *mut wlan_objmgr_pdev, mut chan: u8, mut band_mask: u8) -> u32 {
    return reg_chan_band_to_freq(pdev, chan, band_mask);
}

// source line 1078
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_ch_num(mut ch_enum: u32) -> u8 {
    return ((reg_ch_num(ch_enum)) as u8);
}

// source line 1083
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_ch_to_freq(mut ch_enum: u32) -> u32 {
    return reg_ch_to_freq(ch_enum);
}

// source line 1089
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_regdmn_en302502_applicable(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    return reg_is_regdmn_en302502_applicable(pdev);
}

// source line 1095
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_modify_pdev_chan_range(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return reg_modify_pdev_chan_range(pdev);
}

// source line 1100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_update_pdev_wireless_modes(mut pdev: *mut wlan_objmgr_pdev, mut wireless_modes: u64) -> u32 {
    return reg_update_pdev_wireless_modes(pdev, wireless_modes);
}

// source line 1114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_same_band_freqs(mut freq1: u32, mut freq2: u32) -> bool {
    return reg_is_same_band_freqs(freq1, freq2);
}

// source line 1119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_chan_enum_for_freq(mut freq: u32) -> u32 {
    return reg_get_chan_enum_for_freq(freq);
}

// source line 1125
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_min_max_bw_for_chan_index(mut pdev: *mut wlan_objmgr_pdev, mut chan_idx: u32, mut min_bw: *mut u16, mut max_bw: *mut u16) -> u32 {
    return reg_get_min_max_bw_on_cur_chan_list(pdev, chan_idx, min_bw, max_bw);
}

// source line 1133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_freq_present_in_cur_chan_list(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    return reg_is_freq_present_in_cur_chan_list(pdev, freq);
}

// source line 1139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_etsi_srd_chan_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    return reg_is_etsi_srd_chan_for_freq(pdev, ((freq) as u16));
}

// source line 1145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_dsrc_freq(mut freq: u32) -> bool {
    return reg_is_dsrc_freq(freq);
}

// source line 1150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_update_nol_ch_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut chan_freq_list: *mut u16, mut num_ch: u8, mut nol_ch: bool) {
    reg_update_nol_ch_for_freq(pdev, chan_freq_list, num_ch, nol_ch);
}

// source line 1158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_update_nol_history_ch_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut ch_list: *mut u16, mut num_ch: u8, mut nol_history_ch: bool) {
    reg_update_nol_history_ch_for_freq(pdev, ch_list, num_ch, nol_history_ch);
}

// source line 1169
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_dfs_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    return reg_is_dfs_for_freq(pdev, freq);
}

// source line 1174
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_passive_or_disable_for_pwrmode(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut in_6g_pwr_mode: i32) -> bool {
    return reg_is_passive_or_disable_for_pwrmode(pdev, freq, in_6g_pwr_mode);
}

// source line 1184
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_disable_for_pwrmode(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut in_6g_pwr_mode: i32) -> bool {
    return reg_is_disable_for_pwrmode(pdev, freq, in_6g_pwr_mode);
}

// source line 1193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_disable_in_secondary_list_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    return reg_is_disable_in_secondary_list_for_freq(pdev, freq);
}

// source line 1200
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_enable_in_secondary_list_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    return reg_is_enable_in_secondary_list_for_freq(pdev, freq);
}

// source line 1207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_dfs_in_secondary_list_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    return reg_is_dfs_in_secondary_list_for_freq(pdev, freq);
}

// source line 1214
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_chan_pwr_attr_from_secondary_list_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut is_psd: *mut bool, mut tx_power: *mut u16, mut psd_eirp: *mut u16, mut flags: *mut u32) -> u32 {
    return reg_get_channel_power_attr_from_secondary_list_for_freq(pdev, freq, is_psd, tx_power, psd_eirp, flags);
}

// source line 1224
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_decide_6ghz_power_within_bw_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut bw: u32, mut is_psd: *mut bool, mut min_tx_power: *mut u16, mut min_psd_eirp: *mut i16, mut power_type: *mut u32, mut pwr_mode: i32, mut input_punc_bitmap: u16) -> u32 {
    return reg_decide_6ghz_power_within_bw_for_freq(pdev, freq, bw, is_psd, min_tx_power, min_psd_eirp, power_type, pwr_mode, input_punc_bitmap);
}

// source line 1246
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_passive_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    return reg_is_passive_for_freq(pdev, freq);
}

// source line 1253
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_channel_list_with_power_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut ch_list: *mut channel_power, mut num_chan: *mut u8) -> u32 {
    return reg_get_channel_list_with_power_for_freq(pdev, ch_list, num_chan);
}

// source line 1263
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_chan_has_dfs_attribute_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    return reg_chan_has_dfs_attribute_for_freq(pdev, freq);
}

// source line 1270
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_5g_bonded_channel_state_for_pwrmode(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut ch_params: *mut ch_params, mut in_6g_pwr_type: i32) -> u32 {
    let mut bw: u32 = 0 as u32;
    if (!(!(ch_params).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ch_params\0".as_ptr()) as *const u8), ((b"wlan_reg_get_5g_bonded_channel_state_for_pwrmode\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    bw = (*(ch_params)).ch_width;
    if reg_is_ch_width_320(bw) {
        let mut bonded_ch_ptr_ptr: *const bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
        let mut in_punc_bitmap: u16 = reg_fetch_punc_bitmap(ch_params);
        return reg_get_5g_bonded_channel_for_pwrmode(pdev, ((freq) as u16), bw, (((&raw mut (bonded_ch_ptr_ptr))) as *mut *const bonded_channel_freq), in_6g_pwr_type, in_punc_bitmap);
    }
    return reg_get_5g_bonded_channel_state_for_pwrmode(pdev, freq, ch_params, in_6g_pwr_type);
}

// source line 1302
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_2g_bonded_channel_state_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut sec_ch_freq: u32, mut bw: u32) -> u32 {
    return reg_get_2g_bonded_channel_state_for_freq(pdev, freq, sec_ch_freq, bw);
}

// source line 1314
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_set_channel_params_for_pwrmode(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut sec_ch_2g_freq: u32, mut ch_params: *mut ch_params, mut in_6g_pwr_mode: i32) {
    reg_set_channel_params_for_pwrmode(pdev, freq, sec_ch_2g_freq, ch_params, in_6g_pwr_mode, ((1 as i32)) != 0);
}

// source line 1330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_bonded_chan_entry(mut freq: u32, mut chwidth: u32, mut cen320_freq: u32) -> *const bonded_channel_freq {
    return reg_get_bonded_chan_entry(freq, chwidth, cen320_freq);
}

// source line 1337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_reg_punc_bitmap(mut ch_params: *mut ch_params) -> u16 {
    return reg_get_reg_punc_bitmap(ch_params);
}

// source line 1342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_input_punc_bitmap(mut ch_params: *mut ch_params) -> u16 {
    return reg_get_input_punc_bitmap(ch_params);
}

// source line 1347
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_set_input_punc_bitmap(mut ch_params: *mut ch_params, mut punc_bitmap: u16) {
    reg_set_input_punc_bitmap(ch_params, punc_bitmap);
    return;
}

// source line 1353
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_set_non_eht_ch_params(mut ch_params: *mut ch_params, mut val: bool) {
    reg_set_non_eht_ch_params(ch_params, val);
    return;
}

// source line 1362
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_fill_channel_list_for_pwrmode(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut sec_ch_2g_freq: u32, mut ch_width: u32, mut band_center_320: u32, mut chan_list: *mut reg_channel_list, mut in_6g_pwr_type: i32, mut treat_nol_chan_as_disabled: bool) {
    reg_fill_channel_list_for_pwrmode(pdev, freq, sec_ch_2g_freq, ch_width, band_center_320, chan_list, in_6g_pwr_type, treat_nol_chan_as_disabled);
}

// source line 1379
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_punc_bitmap_valid(mut bw: u32, mut puncture_bitmap: u16) -> bool {
    return reg_is_punc_bitmap_valid(bw, puncture_bitmap);
}

// source line 1385
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_find_nearest_puncture_pattern(mut bw: u32, mut proposed_bitmap: u16) -> u16 {
    return reg_find_nearest_puncture_pattern(bw, proposed_bitmap);
}

// source line 1391
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_extract_puncture_by_bw(mut ori_bw: u32, mut ori_puncture_bitmap: u16, mut freq: u32, mut cen320_freq: u32, mut new_bw: u32, mut new_puncture_bitmap: *mut u16) -> u32 {
    return reg_extract_puncture_by_bw(ori_bw, ori_puncture_bitmap, freq, cen320_freq, new_bw, new_puncture_bitmap);
}

// source line 1403
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_set_create_punc_bitmap(mut ch_params: *mut ch_params, mut is_create_punc_bitmap: bool) {
    reg_set_create_punc_bitmap(ch_params, is_create_punc_bitmap);
}

// source line 1410
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_apply_puncture(mut pdev: *mut wlan_objmgr_pdev, mut puncture_bitmap: u16, mut freq: u32, mut bw: u32, mut cen320_freq: u32) -> u32 {
    return reg_apply_puncture(pdev, puncture_bitmap, freq, bw, cen320_freq);
}

// source line 1420
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_remove_puncture(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return reg_remove_puncture(pdev);
}

// source line 1429
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_channel_state_for_pwrmode(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut in_6g_pwr_type: i32) -> u32 {
    return reg_get_channel_state_for_pwrmode(pdev, freq, in_6g_pwr_type);
}

// source line 1439
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_channel_state_from_secondary_list_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> u32 {
    return reg_get_channel_state_from_secondary_list_for_freq(pdev, freq);
}

// source line 1447
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_channel_list_with_power(mut pdev: *mut wlan_objmgr_pdev, mut ch_list: *mut channel_power, mut num_chan: *mut u8, mut in_6g_pwr_type: i32) -> u32 {
    return reg_get_channel_list_with_power(pdev, ch_list, num_chan, in_6g_pwr_type);
}

// source line 1457
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_channel_reg_power_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> u8 {
    return reg_get_channel_reg_power_for_freq(pdev, freq);
}

// source line 1463
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_freq_to_band(mut freq: u32) -> u32 {
    return reg_freq_to_band(freq);
}

// source line 1469
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_min_chan_freq() -> u32 {
    return reg_min_chan_freq();
}

// source line 1474
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_max_chan_freq() -> u32 {
    return reg_max_chan_freq();
}

// source line 1479
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_freq_width_to_chan_op_class(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut chan_width: u16, mut global_tbl_lookup: bool, mut behav_limit: u16, mut op_class: *mut u8, mut chan_num: *mut u8) {
    reg_freq_width_to_chan_op_class(pdev, freq, chan_width, global_tbl_lookup, behav_limit, op_class, chan_num);
    return;
}

// source line 1496
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_freq_width_to_chan_op_class_auto(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut chan_width: u16, mut global_tbl_lookup: bool, mut behav_limit: u16, mut op_class: *mut u8, mut chan_num: *mut u8) {
    reg_freq_width_to_chan_op_class_auto(pdev, freq, chan_width, global_tbl_lookup, behav_limit, op_class, chan_num);
}

// source line 1513
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_freq_to_chan_op_class(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut global_tbl_lookup: bool, mut behav_limit: u16, mut op_class: *mut u8, mut chan_num: *mut u8) {
    reg_freq_to_chan_op_class(pdev, freq, global_tbl_lookup, behav_limit, op_class, chan_num);
    return;
}

// source line 1527
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_freq_in_country_opclass(mut pdev: *mut wlan_objmgr_pdev, mut country: *mut u8, mut op_class: u8, mut chan_freq: u32) -> bool {
    return reg_is_freq_in_country_opclass(pdev, country, op_class, chan_freq);
}

// source line 1537
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_5g_bonded_channel_and_state_for_pwrmode(mut pdev: *mut wlan_objmgr_pdev, mut freq: u16, mut bw: u32, mut bonded_chan_ptr_ptr: *mut *const bonded_channel_freq, mut in_6g_pwr_mode: i32, mut input_puncture_bitmap: u16) -> u32 {
    return reg_get_5g_bonded_channel_for_pwrmode(pdev, freq, bw, bonded_chan_ptr_ptr, in_6g_pwr_mode, input_puncture_bitmap);
}

// source line 1561
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_bonded_channel_state_for_pwrmode(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut bw: u32, mut sec_freq: u32, mut in_6g_pwr_mode: i32) -> u32 {
    if wlan_reg_is_24ghz_ch_freq(freq) {
        return reg_get_2g_bonded_channel_state_for_freq(pdev, freq, sec_freq, bw);
    }
    if ((bw) == ((((7 as i32)) as u32))) {
        let mut bonded_chan_ptr_ptr: *const bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
        return reg_get_chan_state_for_320(pdev, ((freq) as u16), (0 as u32), bw, (((&raw mut (bonded_chan_ptr_ptr))) as *mut *const bonded_channel_freq), in_6g_pwr_mode, ((1 as i32)) != 0, (0 as u16));
    } else {
        let mut params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
        (params).ch_width = bw;
        return reg_get_5g_bonded_channel_state_for_pwrmode(pdev, freq, (((&raw mut (params))) as *mut ch_params), in_6g_pwr_mode);
    }
    0 as u32
}

// source line 1594
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_op_class_width(mut pdev: *mut wlan_objmgr_pdev, mut op_class: u8, mut global_tbl_lookup: bool) -> u16 {
    return reg_get_op_class_width(pdev, op_class, global_tbl_lookup);
}

// source line 1602
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_5ghz_op_class(mut country: *const u8, mut op_class: u8) -> bool {
    return reg_is_5ghz_op_class(country, op_class);
}

// source line 1607
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_2ghz_op_class(mut country: *const u8, mut op_class: u8) -> bool {
    return reg_is_2ghz_op_class(country, op_class);
}

// source line 1614
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_6ghz_op_class(mut pdev: *mut wlan_objmgr_pdev, mut op_class: u8) -> bool {
    return reg_is_6ghz_op_class(pdev, op_class);
}

// source line 1622
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_5dot9_ghz_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return reg_is_5dot9_ghz_supported(psoc);
}

// source line 1630
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_6ghz_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return reg_is_6ghz_supported(psoc);
}

// source line 1638
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_country_chan_opclass_to_freq(mut pdev: *mut wlan_objmgr_pdev, mut country: *mut u8, mut chan: u8, mut op_class: u8, mut strict: bool) -> u32 {
    return reg_country_chan_opclass_to_freq(pdev, country, chan, op_class, strict);
}

// source line 1648
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_chan_opclass_to_freq_prefer_global(mut pdev: *mut wlan_objmgr_pdev, mut country: *const u8, mut chan_num: u8, mut opclass: u8) -> u32 {
    return reg_chan_opclass_to_freq_prefer_global(pdev, country, chan_num, opclass);
}

// source line 1657
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_chan_opclass_to_freq(mut chan: u8, mut op_class: u8, mut global_tbl_lookup: bool) -> u16 {
    if (((!((chan) != 0))) || ((!((op_class) != 0)))) {
        return (0 as u16);
    }
    return reg_chan_opclass_to_freq(chan, op_class, global_tbl_lookup);
}

// source line 1667
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_compute_6g_center_freq_from_cfi(mut ieee_6g_cfi: u8) -> u32 {
    if (!((ieee_6g_cfi) != 0)) {
        return (0 as u32);
    }
    return reg_compute_6g_center_freq_from_cfi(ieee_6g_cfi);
}

// source line 1675
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_chan_opclass_to_freq_auto(mut chan: u8, mut op_class: u8, mut global_tbl_lookup: bool) -> u32 {
    if (((!((chan) != 0))) || ((!((op_class) != 0)))) {
        return (0 as u32);
    }
    return reg_chan_opclass_to_freq_auto(chan, op_class, global_tbl_lookup);
}

// source line 1685
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_max_phymode(mut pdev: *mut wlan_objmgr_pdev, mut phy_in: u32, mut freq: u32) -> u32 {
    return reg_get_max_phymode(pdev, phy_in, freq);
}

// source line 1694
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_band_bitmap_to_band_info(mut band_bitmap: u32) -> u32 {
    return reg_band_bitmap_to_band_info(band_bitmap);
}

// source line 1700
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_update_tx_power_on_ctry_change(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) -> u32 {
    return reg_update_tx_power_on_ctry_change(pdev, vdev_id);
}

// source line 1708
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_rnr_tpe_usable(mut pdev: *mut wlan_objmgr_pdev, mut reg_rnr_tpe_usable: *mut bool) -> u32 {
    return reg_get_rnr_tpe_usable(pdev, reg_rnr_tpe_usable);
}

// source line 1714
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_unspecified_ap_usable(mut pdev: *mut wlan_objmgr_pdev, mut reg_unspecified_ap_usable: *mut bool) -> u32 {
    return reg_get_unspecified_ap_usable(pdev, reg_unspecified_ap_usable);
}

// source line 1721
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_cur_6g_ap_pwr_type(mut pdev: *mut wlan_objmgr_pdev, mut reg_cur_6g_ap_pwr_type: *mut u32) -> u32 {
    return reg_get_cur_6g_ap_pwr_type(pdev, reg_cur_6g_ap_pwr_type);
}

// source line 1730
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_cur_6g_client_type(mut pdev: *mut wlan_objmgr_pdev, mut reg_cur_6g_client_mobility_type: *mut u32) -> u32 {
    return reg_get_cur_6g_client_type(pdev, reg_cur_6g_client_mobility_type);
}

// source line 1741
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_set_cur_6ghz_client_type(mut pdev: *mut wlan_objmgr_pdev, mut in_6ghz_client_type: u32) -> u32 {
    return reg_set_cur_6ghz_client_type(pdev, in_6ghz_client_type);
}

// source line 1748
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_set_6ghz_client_type_from_target(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return reg_set_6ghz_client_type_from_target(pdev);
}

// source line 1753
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_6g_psd_power(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    return reg_is_6g_psd_power(pdev);
}

// source line 1758
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_6g_chan_ap_power(mut pdev: *mut wlan_objmgr_pdev, mut chan_freq: u32, mut is_psd: *mut bool, mut tx_power: *mut i16, mut eirp_psd_power: *mut i16) -> u32 {
    return reg_get_6g_chan_ap_power(pdev, chan_freq, is_psd, tx_power, eirp_psd_power);
}

// source line 1770
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_client_power_for_connecting_ap(mut pdev: *mut wlan_objmgr_pdev, mut ap_type: u32, mut chan_freq: u32, mut is_psd: bool, mut tx_power: *mut i16, mut eirp_psd_power: *mut i16) -> u32 {
    return reg_get_client_power_for_connecting_ap(pdev, ap_type, chan_freq, is_psd, tx_power, eirp_psd_power);
}

// source line 1782
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_client_power_for_6ghz_ap(mut pdev: *mut wlan_objmgr_pdev, mut client_type: u32, mut chan_freq: u32, mut is_psd: *mut bool, mut tx_power: *mut i16, mut eirp_psd_power: *mut i16) -> u32 {
    return reg_get_client_power_for_6ghz_ap(pdev, client_type, chan_freq, is_psd, tx_power, eirp_psd_power);
}

// source line 1794
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_set_ap_pwr_and_update_chan_list(mut pdev: *mut wlan_objmgr_pdev, mut ap_pwr_type: u32) -> u32 {
    return reg_set_ap_pwr_and_update_chan_list(pdev, ap_pwr_type);
}

// source line 1803
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_num_rules_of_ap_pwr_type(mut pdev: *mut wlan_objmgr_pdev, mut ap_pwr_type: u32) -> u8 {
    return reg_get_num_rules_of_ap_pwr_type(pdev, ap_pwr_type);
}

// source line 1811
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_superchan_entry(mut pdev: *mut wlan_objmgr_pdev, mut chan_enum: u32, mut p_sup_chan_entry: *mut *const super_chan_info) -> u32 {
    return reg_get_superchan_entry(pdev, chan_enum, p_sup_chan_entry);
}

// source line 1820
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_conv_6g_ap_type_to_supported_6g_pwr_types(mut ap_pwr_type: u32) -> i32 {
    return reg_conv_6g_ap_type_to_supported_6g_pwr_types(ap_pwr_type);
}

// source line 1827
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_best_6g_pwr_type(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> i32 {
    return reg_get_best_6g_pwr_type(pdev, freq);
}

// source line 1833
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_conv_supported_6g_pwr_type_to_ap_pwr_type(mut in_6g_pwr_type: i32) -> u32 {
    return reg_convert_supported_6g_pwr_type_to_ap_pwr_type(in_6g_pwr_type);
}

// source line 1840
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_ext_tpc_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return reg_is_ext_tpc_supported(psoc);
}

// source line 1899
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_chwidth_supported(mut pdev: *mut wlan_objmgr_pdev, mut ch_width: u32, mut is_supported: *mut bool) -> u32 {
    return reg_is_chwidth_supported(pdev, ch_width, is_supported);
}

// source line 1909
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_thresh_priority_freq(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return reg_get_thresh_priority_freq(pdev);
}

// source line 1914
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_psd_2_eirp(mut pdev: *mut wlan_objmgr_pdev, mut psd: i16, mut ch_bw: u16, mut eirp: *mut i16) -> u32 {
    return reg_psd_2_eirp(pdev, psd, ch_bw, eirp);
}

// source line 1924
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_eirp_2_psd(mut pdev: *mut wlan_objmgr_pdev, mut ch_bw: u16, mut eirp: i16, mut psd: *mut i16) -> u32 {
    return reg_eirp_2_psd(pdev, ch_bw, eirp, psd);
}

// source line 1931
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_best_pwr_mode(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut cen320: u32, mut bw: u16, mut in_punc_pattern: u16) -> u32 {
    return reg_get_best_pwr_mode(pdev, freq, cen320, bw, in_punc_pattern);
}

// source line 1940
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_eirp_pwr(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut cen320: u32, mut bw: u16, mut ap_pwr_type: u32, mut in_punc_pattern: u16, mut is_client_list_lookup_needed: bool, mut client_type: u32, mut is_twice_power: bool) -> i16 {
    return reg_get_eirp_pwr(pdev, freq, cen320, bw, ap_pwr_type, in_punc_pattern, is_client_list_lookup_needed, client_type, is_twice_power);
}

// source line 1957
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_find_chwidth_from_bw(mut bw: u16) -> u32 {
    return reg_find_chwidth_from_bw(bw);
}

// source line 1964
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_chan_state_for_320(mut pdev: *mut wlan_objmgr_pdev, mut freq: u16, mut center_320: u32, mut ch_width: u32, mut bonded_chan_ptr_ptr: *mut *const bonded_channel_freq, mut in_6g_pwr_type: i32, mut treat_nol_chan_as_disabled: bool, mut input_puncture_bitmap: u16) -> u32 {
    return reg_get_chan_state_for_320(pdev, freq, center_320, ch_width, bonded_chan_ptr_ptr, in_6g_pwr_type, treat_nol_chan_as_disabled, input_puncture_bitmap);
}

// source line 1983
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_is_sup_chan_entry_afc_done(mut pdev: *mut wlan_objmgr_pdev, mut chan_idx: u32, mut in_6g_pwr_mode: i32) -> bool {
    return reg_is_sup_chan_entry_afc_done(pdev, chan_idx, in_6g_pwr_mode);
}

// source line 1993
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_display_super_chan_list(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return reg_display_super_chan_list(pdev);
}

// source line 2037
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_recompute_current_chan_list(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"wlan_reg_recompute_current_chan_list\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((81 as i32)) as u32), ((b"Recomputing the current channel list\0".as_ptr()) as *const u8));
    reg_compute_pdev_current_chan_list(pdev_priv_obj);
    return reg_send_scheduler_msg_nb(psoc, pdev);
}

// source line 2055
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_modify_indoor_concurrency(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut freq: u32, mut width: u32, mut add: bool) -> u32 {
    if add {
        return reg_add_indoor_concurrency(pdev, vdev_id, freq, width);
    } else {
        return reg_remove_indoor_concurrency(pdev, vdev_id, freq);
    }
    0 as u32
}

// source line 2068
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_320_bonded_chan_array(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut band_center_320: u32, mut bonded_chan_ptr: *mut *const bonded_channel_freq) -> u8 {
    return reg_get_bonded_chan_arr_for_320(pdev, freq, band_center_320, bonded_chan_ptr);
}

// source line 2080
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_register_is_chan_connected_callback(mut psoc: *mut wlan_objmgr_psoc, mut cbk: *mut core::ffi::c_void) {
    reg_register_is_chan_connected_callback(psoc, core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32, u32, u32) -> *mut wlan_channel>>((cbk) as *const ()));
}

// source line 2088
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_unregister_is_chan_connected_callback(mut psoc: *mut wlan_objmgr_psoc, mut cbk: *mut core::ffi::c_void) {
    reg_unregister_is_chan_connected_callback(psoc, core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32, u32, u32) -> *mut wlan_channel>>((cbk) as *const ()));
}

// source line 2096
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_endchan_cen_from_bandstart(mut band_start: u32, mut bw: u16) -> u32 {
    return reg_get_endchan_cen_from_bandstart(band_start, bw);
}

// source line 2103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_opclass_from_map(mut map: *mut *const reg_dmn_op_class_map_t, mut is_global_op_table_needed: bool) -> u32 {
    return reg_get_opclass_from_map(map, is_global_op_table_needed);
}

// source line 2111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_find_non_punctured_bw(mut bw: u16, mut in_punc_pattern: u16) -> u16 {
    return reg_find_non_punctured_bw(bw, in_punc_pattern);
}

// source line 2118
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_is_vlp_depriority_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    return reg_is_vlp_depriority_freq(pdev, freq);
}

