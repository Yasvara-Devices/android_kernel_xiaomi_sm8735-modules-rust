// ===========================================================================
// LAYER 1: Module Core Logic — wlan_reg_tgt_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/dispatcher/src/wlan_reg_tgt_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_reg_process_master_chan_list(mut reg_info: *mut cur_regulatory_info) -> u32 {
    let mut soc_reg: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (*(reg_info)).psoc;
    soc_reg = reg_get_psoc_obj(psoc);
    if (!(!(soc_reg).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"tgt_reg_process_master_chan_list\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!((*(soc_reg)).offload_enabled)) {
        return (0 as u32);
    }
    return reg_process_master_chan_list(reg_info);
}

// source line 60
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_reg_process_master_chan_list_ext(mut reg_info: *mut cur_regulatory_info) -> u32 {
    let mut soc_reg: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (*(reg_info)).psoc;
    soc_reg = reg_get_psoc_obj(psoc);
    if (!(!(soc_reg).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"tgt_reg_process_master_chan_list_ext\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!((*(soc_reg)).offload_enabled)) {
        return (0 as u32);
    }
    return reg_process_master_chan_list_ext(reg_info);
}

// source line 81
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_reg_set_both_psd_eirp_preferred_support(mut psoc: *mut wlan_objmgr_psoc, mut reg_is_both_psd_eirp_support: bool) -> u32 {
    return reg_set_both_psd_eirp_preferred_support(psoc, reg_is_both_psd_eirp_support);
}

// source line 89
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_reg_get_both_psd_eirp_preferred_support(mut psoc: *mut wlan_objmgr_psoc, mut reg_is_both_psd_eirp_support: *mut bool) -> u32 {
    return reg_get_both_psd_eirp_preferred_support(psoc, reg_is_both_psd_eirp_support);
}

// source line 105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_reg_process_11d_new_country(mut psoc: *mut wlan_objmgr_psoc, mut reg_11d_new_cc: *mut reg_11d_new_country) -> u32 {
    return reg_save_new_11d_country(psoc, (((&raw mut (*(reg_11d_new_cc)).alpha2)) as *mut u8));
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_reg_set_regdb_offloaded(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    return reg_set_regdb_offloaded(psoc, val);
}

// source line 117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_reg_set_11d_offloaded(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    return reg_set_11d_offloaded(psoc, val);
}

// source line 123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_reg_process_ch_avoid_event(mut psoc: *mut wlan_objmgr_psoc, mut ch_avoid_evnt: *mut ch_avoid_ind_type) -> u32 {
    return reg_process_ch_avoid_event(psoc, ch_avoid_evnt);
}

// source line 129
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_reg_ignore_fw_reg_offload_ind(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return reg_get_ignore_fw_reg_offload_ind(psoc);
}

// source line 134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_reg_set_6ghz_supported(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    return reg_set_6ghz_supported(psoc, val);
}

// source line 140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_reg_set_5dot9_ghz_supported(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    return reg_set_5dot9_ghz_supported(psoc, val);
}

// source line 146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_reg_set_ext_tpc_supported(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    return reg_set_ext_tpc_supported(psoc, val);
}

// source line 153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_reg_set_lower_6g_edge_ch_supp(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    return reg_set_lower_6g_edge_ch_supp(psoc, val);
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_reg_set_disable_upper_6g_edge_ch_supp(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    return reg_set_disable_upper_6g_edge_ch_supp(psoc, val);
}

// source line 199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_reg_process_r2p_table_update_response(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u32) -> u32 {
    return reg_process_r2p_table_update_response(psoc, pdev_id);
}

