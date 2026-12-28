// ===========================================================================
// LAYER 1: Module Core Logic — reg_utils
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_utils.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_chan_has_dfs_attribute_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    let mut ch_idx: u32 = 0 as u32;
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    ch_idx = reg_get_chan_enum_for_freq(freq);
    if reg_is_chan_enum_invalid(ch_idx) {
        return ((0 as i32)) != 0;
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg obj is NULL\0".as_ptr()) as *const u8), ((b"reg_chan_has_dfs_attribute_for_freq\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((((((*((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel)).wrapping_offset((ch_idx) as isize))).chan_flags) as u64)) & ((8 as u64)))) != 0 {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 78
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_world_ctry_code(mut ctry_code: u16) -> bool {
    if ((((((ctry_code) as i32)) & ((65520 as i32)))) == ((96 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 86
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_read_current_country(mut psoc: *mut wlan_objmgr_psoc, mut country_code: *mut u8) -> u32 {
    let mut psoc_reg: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    if (!(!(country_code).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: country_code is NULL\0".as_ptr()) as *const u8), ((b"reg_read_current_country\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc_reg = reg_get_psoc_obj(psoc);
    if (!(!(psoc_reg).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_read_current_country\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_mem_copy(((country_code) as *mut core::ffi::c_void), (((((&raw mut (*(psoc_reg)).cur_country)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
    return (0 as u32);
}

// source line 107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_default_country(mut psoc: *mut wlan_objmgr_psoc, mut country: *mut u8) -> u32 {
    let mut psoc_reg: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    if (!(!(country).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: country is NULL\0".as_ptr()) as *const u8), ((b"reg_set_default_country\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc_reg = reg_get_psoc_obj(psoc);
    if (!(!(psoc_reg).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_set_default_country\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_trace_msg((((81 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: set default_country: %s\0".as_ptr()) as *const u8), ((b"reg_set_default_country\0".as_ptr()) as *const u8), country);
    qdf_mem_copy((((((&raw mut (*(psoc_reg)).def_country)) as *mut u8)) as *mut core::ffi::c_void), ((country) as *const core::ffi::c_void), (((3 as i32)) as u32));
    return (0 as u32);
}

// source line 130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_world_alpha2(mut alpha2: *mut u8) -> bool {
    if (((((((*(alpha2).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((48 as i32)))) && ((((((*(alpha2).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((48 as i32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_us_alpha2(mut alpha2: *mut u8) -> bool {
    if (((((((*(alpha2).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((85 as i32)))) && ((((((*(alpha2).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((83 as i32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_etsi_alpha2(mut alpha2: *mut u8) -> bool {
    if (((((((*(alpha2).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((71 as i32)))) && ((((((*(alpha2).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((66 as i32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 154
unsafe extern "C" fn reg_set_non_offload_country(mut pdev: *mut wlan_objmgr_pdev, mut cc: *mut set_country) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut psoc_reg: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut rd: cc_regdmn_s = core::mem::zeroed::<cc_regdmn_s>();
    let mut pdev_id: u8 = 0 as u8;
    let mut phy_id: u8 = 0 as u8;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"reg_set_non_offload_country\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = reg_get_psoc_tx_ops(psoc);
    if ((*(tx_ops)).get_phy_id_from_pdev_id).is_some() {
        (((*(tx_ops)).get_phy_id_from_pdev_id).unwrap_unchecked())(psoc, pdev_id, (((&raw mut (phy_id))) as *mut u8));
    } else {
        phy_id = pdev_id;
    }
    psoc_reg = reg_get_psoc_obj(psoc);
    if (!(!(psoc_reg).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_set_non_offload_country\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if reg_is_world_alpha2((((&raw mut (*(cc)).country)) as *mut u8)) {
        pdev_priv_obj = reg_get_pdev_obj(pdev);
        if (!(!(pdev_priv_obj).is_null())) {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg component pdev priv is NULL\0".as_ptr()) as *const u8), ((b"reg_set_non_offload_country\0".as_ptr()) as *const u8));
            (*((((&raw mut (*(psoc_reg)).world_country_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) = ((0 as i32)) != 0;
            return (((4 as i32)) as u32);
        }
        if reg_is_world_ctry_code((*(pdev_priv_obj)).def_region_domain) {
            (((rd).cc).regdmn).reg_2g_5g_pair_id = (*(pdev_priv_obj)).def_region_domain;
        } else {
            (((rd).cc).regdmn).reg_2g_5g_pair_id = (((96 as i32)) as u16);
        }
        (rd).flags = (((2 as i32)) as u8);
    } else {
        qdf_mem_copy((((((&raw mut ((rd).cc).alpha)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(cc)).country)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
        (rd).flags = (((3 as i32)) as u8);
    }
    reg_program_chan_list(pdev, (((&raw mut (rd))) as *mut cc_regdmn_s));
    return (0 as u32);
}

// source line 215
unsafe extern "C" fn reg_restore_def_country_for_po(mut offload_enabled: bool, mut country: *mut u8, mut cc_country: *mut u8) {
    if (((!(offload_enabled))) && ((!(reg_is_world_alpha2(country))))) {
        let mut status: u32 = reg_is_country_code_valid(country);
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to set country code: %s\n\0".as_ptr()) as *const u8), ((b"reg_restore_def_country_for_po\0".as_ptr()) as *const u8), country);
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Restoring to world domain\0".as_ptr()) as *const u8), ((b"reg_restore_def_country_for_po\0".as_ptr()) as *const u8));
            qdf_mem_copy(((cc_country) as *mut core::ffi::c_void), ((b"00\0".as_ptr()) as *const core::ffi::c_void), (((3 as i32)) as u32));
        }
    }
}

// source line 237
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_country(mut pdev: *mut wlan_objmgr_pdev, mut country: *mut u8) -> u32 {
    let mut psoc_reg: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut cc: set_country = core::mem::zeroed::<set_country>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev_id: u8 = 0 as u8;
    let mut phy_id: u8 = 0 as u8;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"reg_set_country\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(country).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: country code is NULL\0".as_ptr()) as *const u8), ((b"reg_set_country\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = reg_get_psoc_tx_ops(psoc);
    if ((*(tx_ops)).get_phy_id_from_pdev_id).is_some() {
        (((*(tx_ops)).get_phy_id_from_pdev_id).unwrap_unchecked())(psoc, pdev_id, (((&raw mut (phy_id))) as *mut u8));
    } else {
        phy_id = pdev_id;
    }
    psoc_reg = reg_get_psoc_obj(psoc);
    if (!(!(psoc_reg).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_set_country\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!((qdf_mem_cmp((((((&raw mut (*(psoc_reg)).cur_country)) as *mut u8)) as *const core::ffi::c_void), ((country) as *const core::ffi::c_void), (((2 as i32)) as u64))) != 0)) {
        if (((((*(psoc_reg)).cc_src) == ((((4 as i32)) as u32)))) || ((((*(psoc_reg)).cc_src) == ((((2 as i32)) as u32))))) {
            __qdf_trace_noop((((81 as i32)) as u32), ((b"country is not different\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
    }
    __qdf_trace_noop((((81 as i32)) as u32), ((b"programming new country: %s to firmware\0".as_ptr()) as *const u8), country);
    qdf_mem_copy((((((&raw mut (cc).country)) as *mut u8)) as *mut core::ffi::c_void), ((country) as *const core::ffi::c_void), (((3 as i32)) as u32));
    (cc).pdev_id = (((255 as i32)) as u8);
    reg_restore_def_country_for_po((*(psoc_reg)).offload_enabled, country, (((&raw mut (cc).country)) as *mut u8));
    if reg_is_world_alpha2((((&raw mut (cc).country)) as *mut u8)) {
        (*((((&raw mut (*(psoc_reg)).world_country_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) = ((1 as i32)) != 0;
    } else {
        (*((((&raw mut (*(psoc_reg)).new_user_ctry_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) = ((1 as i32)) != 0;
    }
    if (*(psoc_reg)).offload_enabled {
        tx_ops = reg_get_psoc_tx_ops(psoc);
        if ((*(tx_ops)).set_country_code).is_some() {
            (((*(tx_ops)).set_country_code).unwrap_unchecked())(psoc, (((((&raw mut (cc))) as *mut set_country)) as *mut core::ffi::c_void));
        } else {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: country set fw handler not present\0".as_ptr()) as *const u8), ((b"reg_set_country\0".as_ptr()) as *const u8));
            (*((((&raw mut (*(psoc_reg)).new_user_ctry_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) = ((0 as i32)) != 0;
            return (((5 as i32)) as u32);
        }
    } else {
        return reg_set_non_offload_country(pdev, (((&raw mut (cc))) as *mut set_country));
    }
    return (0 as u32);
}

// source line 315
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_reset_country(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut psoc_reg: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_reg).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_reset_country\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut (*(psoc_reg)).cur_country)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(psoc_reg)).def_country)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
    __qdf_trace_noop((((81 as i32)) as u32), ((b"set cur_country %.2s\0".as_ptr()) as *const u8), (((&raw mut (*(psoc_reg)).cur_country)) as *mut u8));
    return (0 as u32);
}

// source line 333
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_domain_from_country_code(mut reg_domain_ptr: *mut u32, mut country_alpha2: *const u8, mut source: u32) -> u32 {
    if (!(!(reg_domain_ptr).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid reg domain pointer\0".as_ptr()) as *const u8), ((b"reg_get_domain_from_country_code\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (*(reg_domain_ptr)) = (0 as u32);
    if (!(!(country_alpha2).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Country code is NULL\0".as_ptr()) as *const u8), ((b"reg_get_domain_from_country_code\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 354
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_6ghz_cli_pwr_type_per_ap_pwr_type(mut pdev: *mut wlan_objmgr_pdev, mut ap_pwr_type: u32, mut cli_pwr_type: *mut i32) -> u32 {
    let mut client_type: u32 = 0 as u32;
    reg_get_cur_6g_client_type(pdev, (((&raw mut (client_type))) as *mut u32));
    if ((client_type) == ((0 as u32))) {
        if ((ap_pwr_type) == ((0 as u32))) {
            (*(cli_pwr_type)) = (4 as i32);
        } else {
            if ((ap_pwr_type) == ((((2 as i32)) as u32))) {
                (*(cli_pwr_type)) = (6 as i32);
            } else {
                if ((ap_pwr_type) == ((((1 as i32)) as u32))) {
                    (*(cli_pwr_type)) = (5 as i32);
                } else {
                    if ((ap_pwr_type) == ((((3 as i32)) as u32))) {
                        (*(cli_pwr_type)) = (11 as i32);
                    } else {
                        return (((16 as i32)) as u32);
                    }
                }
            }
        }
    } else {
        if ((client_type) == ((((1 as i32)) as u32))) {
            if ((ap_pwr_type) == ((0 as u32))) {
                (*(cli_pwr_type)) = (7 as i32);
            } else {
                if ((ap_pwr_type) == ((((2 as i32)) as u32))) {
                    (*(cli_pwr_type)) = (9 as i32);
                } else {
                    if ((ap_pwr_type) == ((((1 as i32)) as u32))) {
                        (*(cli_pwr_type)) = (8 as i32);
                    } else {
                        if ((ap_pwr_type) == ((((1 as i32)) as u32))) {
                            (*(cli_pwr_type)) = (12 as i32);
                        } else {
                            return (((16 as i32)) as u32);
                        }
                    }
                }
            }
        } else {
            return (((16 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 395
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_check_if_6g_pwr_type_supp_for_chan(mut pdev: *mut wlan_objmgr_pdev, mut pwr_type: u32, mut chan_idx: u32) -> u32 {
    let mut super_chan_list: *mut super_chan_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut super_chan_info);
    let mut chan_state_arr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut chan_flags_arr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut cli_pwr_type: i32 = 0 as i32;
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut sup_idx: u16 = 0 as u16;
    '__lbl_no_support: {
        pdev_priv_obj = reg_get_pdev_obj(pdev);
        if (!(!(pdev_priv_obj).is_null())) {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev priv obj null\0".as_ptr()) as *const u8), ((b"reg_check_if_6g_pwr_type_supp_for_chan\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        sup_idx = reg_convert_enum_to_6g_idx(chan_idx);
        if ((((sup_idx) as i32)) >= ((60 as i32))) {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sup_idx: %d, chan idx: %d, Invalid channel\0".as_ptr()) as *const u8), ((b"reg_check_if_6g_pwr_type_supp_for_chan\0".as_ptr()) as *const u8), ((sup_idx) as i32), chan_idx);
            return (((11 as i32)) as u32);
        }
        if (((0 as u32)) != (reg_get_6ghz_cli_pwr_type_per_ap_pwr_type(pdev, pwr_type, (((&raw mut (cli_pwr_type))) as *mut i32)))) {
            break '__lbl_no_support;
        }
        super_chan_list = (((&raw mut (*(pdev_priv_obj)).super_chan_list)) as *mut super_chan_info);
        chan_state_arr = (((&raw mut ((*(super_chan_list).wrapping_offset((sup_idx) as isize))).state_arr)) as *mut u32);
        chan_flags_arr = (((&raw mut ((*(super_chan_list).wrapping_offset((sup_idx) as isize))).chan_flags_arr)) as *mut u32);
        __qdf_trace_noop((((81 as i32)) as u32), ((b"6G channel state: %d, channel flags: %d\0".as_ptr()) as *const u8), (*(chan_state_arr).wrapping_offset((cli_pwr_type) as isize)), (*(chan_flags_arr).wrapping_offset((cli_pwr_type) as isize)));
        if (((((reg_is_state_allowed((*(chan_state_arr).wrapping_offset((cli_pwr_type) as isize)))) as i32)) != 0) && ((!(((((((*(chan_flags_arr).wrapping_offset((cli_pwr_type) as isize))) as u64)) & ((1 as u64)))) != 0)))) {
            return (0 as u32);
        }
    } // label: no_support
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: 6 GHz power type = %d not supported for 6 GHz channel idx = %d\0".as_ptr()) as *const u8), ((b"reg_check_if_6g_pwr_type_supp_for_chan\0".as_ptr()) as *const u8), cli_pwr_type, ((sup_idx) as i32));
    return (((11 as i32)) as u32);
    0 as u32
}

// source line 460
unsafe extern "C" fn reg_get_best_6g_power_type_for_rf_test(mut pdev: *mut wlan_objmgr_pdev, mut pwr_type_6g: *mut u32, mut chan_idx: u32, mut rf_mode_force_pwr_type: i8) -> u32 {
    let mut force_reg_pwr_type: u32 = 0 as u32;
    if ((((rf_mode_force_pwr_type) as i32)) == ((0 as i32))) {
        force_reg_pwr_type = (0 as u32);
    } else {
        if ((((rf_mode_force_pwr_type) as i32)) == ((1 as i32))) {
            force_reg_pwr_type = (((1 as i32)) as u32);
        } else {
            if ((((rf_mode_force_pwr_type) as i32)) == ((2 as i32))) {
                force_reg_pwr_type = (((2 as i32)) as u32);
            } else {
                return (((11 as i32)) as u32);
            }
        }
    }
    if (((0 as u32)) == (reg_check_if_6g_pwr_type_supp_for_chan(pdev, force_reg_pwr_type, chan_idx))) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"RF test mode force power type: %d, selected power type: %d\0".as_ptr()) as *const u8), ((rf_mode_force_pwr_type) as i32), force_reg_pwr_type);
        (*(pwr_type_6g)) = force_reg_pwr_type;
        return (0 as u32);
    } else {
        if (((((rf_mode_force_pwr_type) as i32)) != 0) && ((((0 as u32)) == (reg_check_if_6g_pwr_type_supp_for_chan(pdev, (0 as u32), chan_idx))))) {
            qdf_trace_msg((((81 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: RF test mode force power type: %d, selected power type: %d\0".as_ptr()) as *const u8), ((b"reg_get_best_6g_power_type_for_rf_test\0".as_ptr()) as *const u8), ((rf_mode_force_pwr_type) as i32), (0 as i32));
            (*(pwr_type_6g)) = (0 as u32);
            return (0 as u32);
        }
    }
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: For RF test mode force power type : %d, no suitable power mode present.\0".as_ptr()) as *const u8), ((b"reg_get_best_6g_power_type_for_rf_test\0".as_ptr()) as *const u8), ((rf_mode_force_pwr_type) as i32));
    return (((11 as i32)) as u32);
}

// source line 498
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_update_max_bw_6ghz_chan(mut pdev: *mut wlan_objmgr_pdev, mut chan_list: *mut regulatory_channel) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut chan_num: u32 = 0 as u32;
    let mut chan_idx: u16 = 0 as u16;
    let mut i: u16 = 0 as u16;
    let mut max_bw: u16 = (0 as u16);
    let mut mas_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut band_bitmap: u32 = 0 as u32;
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev priv obj null\0".as_ptr()) as *const u8), ((b"reg_update_max_bw_6ghz_chan\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((0 as u32)) != (reg_get_band(pdev, (((&raw mut (band_bitmap))) as *mut u32)))) {
        return (((16 as i32)) as u32);
    }
    if (!((((((band_bitmap) as u64)) & ((4 as u64)))) != 0)) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: 6GHz band disabled\0".as_ptr()) as *const u8), ((b"reg_update_max_bw_6ghz_chan\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    {
        chan_num = (((42 as i32)) as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chan_num; let __nv = (__old).wrapping_add(1); chan_num = __nv; __old }; }
            if !(((chan_num) <= ((((101 as i32)) as u32)))) { break '__kf_loop_1; }
            chan_idx = reg_convert_enum_to_6g_idx(chan_num);
            max_bw = (0 as u16);
            {
                i = (0 as u16);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_2; }
                    mas_chan_list = (((((((((((&raw mut (*(pdev_priv_obj)).mas_chan_list_6g_client)) as *mut [[regulatory_channel; 60]; 2])).wrapping_offset((i) as isize))) as *mut [regulatory_channel; 60])).wrapping_offset(((0 as i32)) as isize))) as *mut regulatory_channel);
                    if (((*(mas_chan_list).wrapping_offset((chan_idx) as isize))).max_bw) != 0 {
                        max_bw = (((if ((((max_bw) as i32)) > (((((*(mas_chan_list).wrapping_offset((chan_idx) as isize))).max_bw) as i32))) { ((max_bw) as i32) } else { ((((*(mas_chan_list).wrapping_offset((chan_idx) as isize))).max_bw) as i32) })) as u16);
                    }
                }
            }
            ((*(chan_list).wrapping_offset((chan_num) as isize))).max_bw = max_bw;
        }
    }
    return (0 as u32);
}

// source line 536
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_best_6g_power_type(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut pwr_type_6g: *mut u32, mut ap_pwr_type: u32, mut chan_freq: u32, mut rf_mode_force_pwr_type: i8) -> u32 {
    let mut chan_idx: u32 = 0 as u32;
    '__lbl_vlp_support_check: {
        chan_idx = reg_get_chan_enum_for_freq(chan_freq);
        if ((((rf_mode_force_pwr_type) as i32)) > (((1 as i32)).wrapping_neg())) {
            return reg_get_best_6g_power_type_for_rf_test(pdev, pwr_type_6g, chan_idx, rf_mode_force_pwr_type);
        }
        (*(pwr_type_6g)) = ap_pwr_type;
        if ((((((ap_pwr_type) < ((0 as u32)))) || (((ap_pwr_type) >= ((((4 as i32)) as u32)))))) && (((ap_pwr_type) != ((((8 as i32)) as u32))))) {
            if (((0 as u32)) == (reg_check_if_6g_pwr_type_supp_for_chan(pdev, (((2 as i32)) as u32), chan_idx))) {
                __qdf_trace_noop((((81 as i32)) as u32), ((b"Invalid AP power type: %d , selected power type: %d\0".as_ptr()) as *const u8), ap_pwr_type, (2 as i32));
                (*(pwr_type_6g)) = (((2 as i32)) as u32);
                return (0 as u32);
            } else {
                if (((((wlan_cm_get_relaxed_lpi_conn_policy(psoc)) as i32)) != 0) && ((((0 as u32)) == (reg_check_if_6g_pwr_type_supp_for_chan(pdev, (0 as u32), chan_idx))))) {
                    __qdf_trace_noop((((81 as i32)) as u32), ((b"Invalid AP power type: %d , selected power type: %d\0".as_ptr()) as *const u8), ap_pwr_type, (0 as i32));
                    (*(pwr_type_6g)) = (0 as u32);
                    return (0 as u32);
                } else {
                    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid AP power type: %d, couldn't find suitable power type\0".as_ptr()) as *const u8), ((b"reg_get_best_6g_power_type\0".as_ptr()) as *const u8), ap_pwr_type);
                    return (((11 as i32)) as u32);
                }
            }
        } else {
            if ((ap_pwr_type) == ((((8 as i32)) as u32))) {
                if (((0 as u32)) == (reg_check_if_6g_pwr_type_supp_for_chan(pdev, (((1 as i32)) as u32), chan_idx))) {
                    (*(pwr_type_6g)) = (((1 as i32)) as u32);
                } else {
                    if (((0 as u32)) == (reg_check_if_6g_pwr_type_supp_for_chan(pdev, (0 as u32), chan_idx))) {
                        (*(pwr_type_6g)) = (0 as u32);
                    } else {
                        break '__lbl_vlp_support_check;
                    }
                }
                __qdf_trace_noop((((81 as i32)) as u32), ((b"AP power type: %d , is supported by client of power type %d\0".as_ptr()) as *const u8), ap_pwr_type, (*(pwr_type_6g)));
                return (0 as u32);
            }
        }
        if (((0 as u32)) == (reg_check_if_6g_pwr_type_supp_for_chan(pdev, ap_pwr_type, chan_idx))) {
            __qdf_trace_noop((((81 as i32)) as u32), ((b"AP power type: %d , is supported by client\0".as_ptr()) as *const u8), ap_pwr_type);
            return (0 as u32);
        }
    } // label: vlp_support_check
    if (((0 as u32)) == (reg_check_if_6g_pwr_type_supp_for_chan(pdev, (((2 as i32)) as u32), chan_idx))) {
        (*(pwr_type_6g)) = (((2 as i32)) as u32);
        __qdf_trace_noop((((81 as i32)) as u32), ((b"AP power type = %d, selected power type = %d\0".as_ptr()) as *const u8), ap_pwr_type, (*(pwr_type_6g)));
        return (0 as u32);
    }
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AP power type = %d, not supported\0".as_ptr()) as *const u8), ((b"reg_get_best_6g_power_type\0".as_ptr()) as *const u8), ap_pwr_type);
    return (((11 as i32)) as u32);
    0 as u32
}

// source line 636
#[inline(always)]
unsafe extern "C" fn reg_get_coex_unsafe_chan_nb_user_prefer(mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj, mut config_vars: reg_config_vars) {
    (*(psoc_priv_obj)).coex_unsafe_chan_nb_user_prefer = (config_vars).coex_unsafe_chan_nb_user_prefer;
}

// source line 646
#[inline(always)]
unsafe extern "C" fn reg_get_coex_unsafe_chan_reg_disable(mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj, mut config_vars: reg_config_vars) {
    (*(psoc_priv_obj)).coex_unsafe_chan_reg_disable = (config_vars).coex_unsafe_chan_reg_disable;
}

// source line 671
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_passive_or_disable_for_pwrmode(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut in_6g_pwr_mode: i32) -> bool {
    let mut chan_state: u32 = reg_get_channel_state_for_pwrmode(pdev, freq, in_6g_pwr_mode);
    return ((((chan_state) == ((((2 as i32)) as u32)))) || (((chan_state) == ((0 as u32)))));
}

// source line 700
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_etsi_regdmn(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut cur_reg_dmn: cur_regdmn_info = core::mem::zeroed::<cur_regdmn_info>();
    let mut status: u32 = reg_get_curr_regdomain(pdev, (((&raw mut (cur_reg_dmn))) as *mut cur_regdmn_info));
    if ((status) != ((0 as u32))) {
        __qdf_trace_noop_ret((((81 as i32)) as u32), ((b"Failed to get reg domain\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return reg_etsi_regdmn((((cur_reg_dmn).dmn_id_5g) as u8));
}

// source line 715
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_etsi_srd_chan_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u16) -> bool {
    if (!(((((((freq) as u32)) >= (((*(channel_map).wrapping_offset(((14 as i32)) as isize))).center_freq))) && (((((freq) as u32)) <= (((*(channel_map).wrapping_offset(((41 as i32)) as isize))).center_freq)))))) {
        return ((0 as i32)) != 0;
    }
    if (!(((((((freq) as i32)) >= ((5745 as i32)))) && (((((freq) as i32)) <= ((5865 as i32))))))) {
        return ((0 as i32)) != 0;
    }
    return reg_is_etsi_regdmn(pdev);
}

// source line 729
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_etsi_srd_chan_allowed_master_mode(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"reg_is_etsi_srd_chan_allowed_master_mode\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_is_etsi_srd_chan_allowed_master_mode\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    return ((((((*(psoc_priv_obj)).enable_srd_chan_in_master_mode) as i32)) != 0) && ((((reg_is_etsi_regdmn(pdev)) as i32)) != 0));
}

// source line 751
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_band(mut pdev: *mut wlan_objmgr_pdev, mut band_bitmap: u32) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_set_band\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((((*(pdev_priv_obj)).band_capability) == (band_bitmap))) && ((!(reg_get_keep_6ghz_sta_cli_connection(pdev))))) {
        qdf_trace_msg((((81 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: same band %d\0".as_ptr()) as *const u8), ((b"reg_set_band\0".as_ptr()) as *const u8), band_bitmap);
        return (0 as u32);
    }
    if (!(reg_is_6ghz_band_set(pdev))) {
        status = reg_set_keep_6ghz_sta_cli_connection(pdev, ((0 as i32)) != 0);
        if (((0 as u32)) != (status)) {
            return status;
        }
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"reg_set_band\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_set_band\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_trace_msg((((81 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: set band bitmap: %d\0".as_ptr()) as *const u8), ((b"reg_set_band\0".as_ptr()) as *const u8), band_bitmap);
    (*(pdev_priv_obj)).band_capability = band_bitmap;
    (*(psoc_priv_obj)).band_capability = band_bitmap;
    reg_compute_pdev_current_chan_list(pdev_priv_obj);
    status = reg_send_scheduler_msg_sb(psoc, pdev);
    return status;
}

// source line 812
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_band(mut pdev: *mut wlan_objmgr_pdev, mut band_bitmap: *mut u32) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_get_band\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((81 as i32)) as u32), ((b"get band bitmap: %d\0".as_ptr()) as *const u8), (*(pdev_priv_obj)).band_capability);
    (*(band_bitmap)) = (*(pdev_priv_obj)).band_capability;
    return (0 as u32);
}

// source line 831
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_restore_cached_channels(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_restore_cached_channels\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"reg_restore_cached_channels\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(pdev_priv_obj)).disable_cached_channels = ((0 as i32)) != 0;
    reg_compute_pdev_current_chan_list(pdev_priv_obj);
    status = reg_send_scheduler_msg_sb(psoc, pdev);
    return status;
}

// source line 855
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_disable_cached_channels(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_disable_cached_channels\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"reg_disable_cached_channels\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(pdev_priv_obj)).disable_cached_channels = ((1 as i32)) != 0;
    reg_compute_pdev_current_chan_list(pdev_priv_obj);
    status = reg_send_scheduler_msg_sb(psoc, pdev);
    return status;
}

// source line 880
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_cache_channel_freq_state(mut pdev: *mut wlan_objmgr_pdev, mut channel_list: *mut u32, mut num_channels: u32) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut i: u16 = 0 as u16;
    let mut j: u16 = 0 as u16;
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_cache_channel_freq_state\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"reg_cache_channel_freq_state\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_cache_channel_freq_state\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(pdev_priv_obj)).num_cache_channels) > ((0 as u32))) {
        (*(pdev_priv_obj)).num_cache_channels = (0 as u32);
        qdf_mem_zero((((((&raw mut (*(pdev_priv_obj)).cache_disable_chan_list)) as *mut [regulatory_channel; 102])) as *mut core::ffi::c_void), (((3672u64)) as u32));
    }
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_channels))) { break '__kf_loop_1; }
            {
                j = (0 as u16);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < ((102 as i32)))) { break '__kf_loop_2; }
                    if (((*(channel_list).wrapping_offset((i) as isize))) == (((*((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel)).wrapping_offset((j) as isize))).center_freq)) {
                        ((*((((&raw mut (*(pdev_priv_obj)).cache_disable_chan_list)) as *mut regulatory_channel)).wrapping_offset((i) as isize))).center_freq = (*(channel_list).wrapping_offset((i) as isize));
                        ((*((((&raw mut (*(pdev_priv_obj)).cache_disable_chan_list)) as *mut regulatory_channel)).wrapping_offset((i) as isize))).state = ((*((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel)).wrapping_offset((j) as isize))).state;
                        ((*((((&raw mut (*(pdev_priv_obj)).cache_disable_chan_list)) as *mut regulatory_channel)).wrapping_offset((i) as isize))).chan_flags = ((*((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel)).wrapping_offset((j) as isize))).chan_flags;
                    }
                }
            }
        }
    }
    (*(pdev_priv_obj)).num_cache_channels = num_channels;
    return (0 as u32);
}

// source line 938
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_keep_6ghz_sta_cli_connection(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_get_keep_6ghz_sta_cli_connection\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(pdev_priv_obj)).keep_6ghz_sta_cli_connection;
}

// source line 951
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_keep_6ghz_sta_cli_connection(mut pdev: *mut wlan_objmgr_pdev, mut keep_6ghz_sta_cli_connection: bool) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_set_keep_6ghz_sta_cli_connection\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(pdev_priv_obj)).keep_6ghz_sta_cli_connection = keep_6ghz_sta_cli_connection;
    __qdf_trace_noop((((81 as i32)) as u32), ((b"set keep_6ghz_sta_cli_connection = %d\0".as_ptr()) as *const u8), ((keep_6ghz_sta_cli_connection) as i32));
    return (0 as u32);
}

// source line 970
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_fcc_constraint(mut pdev: *mut wlan_objmgr_pdev, mut fcc_constraint: bool) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_set_fcc_constraint\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((((*(pdev_priv_obj)).set_fcc_channel) as i32)) == (((fcc_constraint) as i32))) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"same fcc_constraint %d\0".as_ptr()) as *const u8), ((fcc_constraint) as i32));
        return (0 as u32);
    }
    __qdf_trace_noop((((81 as i32)) as u32), ((b"set fcc_constraint: %d\0".as_ptr()) as *const u8), ((fcc_constraint) as i32));
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"reg_set_fcc_constraint\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_set_fcc_constraint\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(psoc_priv_obj)).set_fcc_channel = fcc_constraint;
    (*(pdev_priv_obj)).set_fcc_channel = fcc_constraint;
    return (0 as u32);
}

// source line 1008
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_6ghz_band_set(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_is_6ghz_band_set\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!(((((((*(pdev_priv_obj)).band_capability) as u64)) & ((4 as u64)))) != 0)) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1024
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_fcc_constraint(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_get_fcc_constraint\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((((freq) != ((((2467 as i32)) as u32)))) && (((freq) != ((((2472 as i32)) as u32))))) {
        return ((0 as i32)) != 0;
    }
    if (!((*(pdev_priv_obj)).set_fcc_channel)) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1043
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_country_max_allowed_bw(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"reg_get_country_max_allowed_bw\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_get_country_max_allowed_bw\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return (*(psoc_priv_obj)).country_max_allowed_bw;
}

// source line 1063
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_user_country_set_allowed(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_reg: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_reg).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_is_user_country_set_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((!((*(psoc_reg)).user_ctry_priority))) && (((((*(psoc_reg)).enable_11d_supp_original) as i32)) != 0)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: country set from userspace is not allowed\0".as_ptr()) as *const u8), ((b"reg_is_user_country_set_allowed\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1082
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_fcc_constraint_set(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_is_fcc_constraint_set\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!((*(pdev_priv_obj)).set_fcc_channel)) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1105
unsafe extern "C" fn reg_change_pdev_for_config(mut psoc: *mut wlan_objmgr_psoc, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut pdev: *mut wlan_objmgr_pdev = ((object) as *mut wlan_objmgr_pdev);
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_change_pdev_for_config\0".as_ptr()) as *const u8));
        return;
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_change_pdev_for_config\0".as_ptr()) as *const u8));
        return;
    }
    (*(pdev_priv_obj)).dfs_enabled = (*(psoc_priv_obj)).dfs_enabled;
    (*(pdev_priv_obj)).indoor_chan_enabled = (*(psoc_priv_obj)).indoor_chan_enabled;
    (*(pdev_priv_obj)).force_ssc_disable_indoor_channel = (*(psoc_priv_obj)).force_ssc_disable_indoor_channel;
    (*(pdev_priv_obj)).band_capability = (*(psoc_priv_obj)).band_capability;
    (*(pdev_priv_obj)).sta_sap_scc_on_indoor_channel = (*(psoc_priv_obj)).sta_sap_scc_on_indoor_channel;
    (*(pdev_priv_obj)).p2p_indoor_ch_support = (*(psoc_priv_obj)).p2p_indoor_ch_support;
    reg_compute_pdev_current_chan_list(pdev_priv_obj);
    reg_send_scheduler_msg_sb(psoc, pdev);
}

// source line 1156
#[inline(always)]
unsafe extern "C" fn reg_set_afc_vars(mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj, mut config_vars: *mut reg_config_vars) {
}

// source line 1162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_config_vars(mut psoc: *mut wlan_objmgr_psoc, mut config_vars: reg_config_vars) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_set_config_vars\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(psoc_priv_obj)).enable_11d_supp_original = ((config_vars).enable_11d_support) != 0;
    (*(psoc_priv_obj)).scan_11d_interval = (config_vars).scan_11d_interval;
    (*(psoc_priv_obj)).user_ctry_priority = ((config_vars).userspace_ctry_priority) != 0;
    (*(psoc_priv_obj)).dfs_enabled = ((config_vars).dfs_enabled) != 0;
    (*(psoc_priv_obj)).indoor_chan_enabled = ((config_vars).indoor_chan_enabled) != 0;
    (*(psoc_priv_obj)).force_ssc_disable_indoor_channel = ((config_vars).force_ssc_disable_indoor_channel) != 0;
    { let __lp = ((&raw mut (*(psoc_priv_obj)).band_capability)) as *mut u32; let __old = *__lp; let __nv = (__old & ((config_vars).band_capability)); *__lp = __nv; __nv };
    (*(psoc_priv_obj)).restart_beaconing = (config_vars).restart_beaconing;
    (*(psoc_priv_obj)).enable_srd_chan_in_master_mode = (config_vars).enable_srd_chan_in_master_mode;
    (*(psoc_priv_obj)).enable_11d_in_world_mode = (config_vars).enable_11d_in_world_mode;
    (*(psoc_priv_obj)).enable_5dot9_ghz_chan_in_master_mode = (config_vars).enable_5dot9_ghz_chan_in_master_mode;
    (*(psoc_priv_obj)).retain_nol_across_regdmn_update = (config_vars).retain_nol_across_regdmn_update;
    reg_get_coex_unsafe_chan_nb_user_prefer(psoc_priv_obj, config_vars);
    reg_get_coex_unsafe_chan_reg_disable(psoc_priv_obj, config_vars);
    (*(psoc_priv_obj)).sta_sap_scc_on_indoor_channel = (config_vars).sta_sap_scc_on_indoor_channel;
    (*(psoc_priv_obj)).p2p_indoor_ch_support = (config_vars).p2p_indoor_ch_support;
    reg_set_afc_vars(psoc_priv_obj, (((&raw mut (config_vars))) as *mut reg_config_vars));
    status = wlan_objmgr_psoc_try_get_ref(psoc, (((21 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: error taking psoc ref cnt\0".as_ptr()) as *const u8), ((b"reg_set_config_vars\0".as_ptr()) as *const u8));
        return status;
    }
    status = wlan_objmgr_iterate_obj_list(psoc, (((1 as i32)) as u32), Some(reg_change_pdev_for_config), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((1 as i32)) as u8), (((21 as i32)) as u32));
    wlan_objmgr_psoc_release_ref(psoc, (((21 as i32)) as u32));
    return status;
}

// source line 1214
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_program_mas_chan_list(mut psoc: *mut wlan_objmgr_psoc, mut reg_channels: *mut regulatory_channel, mut alpha2: *mut u8, mut dfs_region: u32) {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    let mut dir: u32 = 0 as u32;
    let mut phy_cnt: u32 = 0 as u32;
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_program_mas_chan_list\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_copy((((((&raw mut (*(psoc_priv_obj)).cur_country)) as *mut u8)) as *mut core::ffi::c_void), ((alpha2) as *const core::ffi::c_void), (((2 as i32)) as u32));
    __qdf_trace_noop((((81 as i32)) as u32), ((b"set cur_country %.2s\0".as_ptr()) as *const u8), (((&raw mut (*(psoc_priv_obj)).cur_country)) as *mut u8));
    {
        count = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
            if !(((count) < ((((102 as i32)) as u32)))) { break '__kf_loop_1; }
            ((*(reg_channels).wrapping_offset((count) as isize))).chan_num = ((*(channel_map).wrapping_offset((count) as isize))).chan_num;
            ((*(reg_channels).wrapping_offset((count) as isize))).center_freq = ((*(channel_map).wrapping_offset((count) as isize))).center_freq;
            ((*(reg_channels).wrapping_offset((count) as isize))).nol_chan = ((0 as i32)) != 0;
        }
    }
    {
        phy_cnt = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = phy_cnt; let __nv = (__old).wrapping_add(1); phy_cnt = __nv; __old }; }
            if !(((phy_cnt) < ((((3 as i32)) as u32)))) { break '__kf_loop_2; }
            qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(psoc_priv_obj)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_cnt) as isize))).mas_chan_list)) as *mut regulatory_channel)) as *mut core::ffi::c_void), ((reg_channels) as *const core::ffi::c_void), (((3672 as u64)) as u32));
            ((*((((&raw mut (*(psoc_priv_obj)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_cnt) as isize))).dfs_region = dfs_region;
        }
    }
    dir = (((1 as i32)) as u32);
    status = wlan_objmgr_psoc_try_get_ref(psoc, (((21 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: error taking psoc ref cnt\0".as_ptr()) as *const u8), ((b"reg_program_mas_chan_list\0".as_ptr()) as *const u8));
        return;
    }
    status = wlan_objmgr_iterate_obj_list(psoc, (((1 as i32)) as u32), Some(reg_propagate_mas_chan_list_to_pdev), (((((&raw mut (dir))) as *mut u32)) as *mut core::ffi::c_void), (((1 as i32)) as u8), (((21 as i32)) as u32));
    wlan_objmgr_psoc_release_ref(psoc, (((21 as i32)) as u32));
}

// source line 1262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_cc_and_src(mut psoc: *mut wlan_objmgr_psoc, mut alpha2: *mut u8) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_cc_and_src\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    qdf_mem_copy(((alpha2) as *mut core::ffi::c_void), (((((&raw mut (*(psoc_priv_obj)).cur_country)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
    return (*(psoc_priv_obj)).cc_src;
}

// source line 1278
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_reset_ctry_pending_hints(mut soc_reg: *mut wlan_regulatory_psoc_priv_obj) {
    let mut ctr: u8 = 0 as u8;
    if (!((*(soc_reg)).offload_enabled)) {
        return;
    }
    {
        ctr = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ctr; let __nv = (__old).wrapping_add(1); ctr = __nv; __old }; }
            if !(((((ctr) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(soc_reg)).new_user_ctry_pending)) as *mut bool)).wrapping_offset((ctr) as isize)) = ((0 as i32)) != 0;
            (*((((&raw mut (*(soc_reg)).new_init_ctry_pending)) as *mut bool)).wrapping_offset((ctr) as isize)) = ((0 as i32)) != 0;
            (*((((&raw mut (*(soc_reg)).new_11d_ctry_pending)) as *mut bool)).wrapping_offset((ctr) as isize)) = ((0 as i32)) != 0;
            (*((((&raw mut (*(soc_reg)).world_country_pending)) as *mut bool)).wrapping_offset((ctr) as isize)) = ((0 as i32)) != 0;
        }
    }
}

// source line 1294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_curr_country(mut soc_reg: *mut wlan_regulatory_psoc_priv_obj, mut regulat_info: *mut cur_regulatory_info, mut tx_ops: *mut wlan_lmac_if_reg_tx_ops) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut pdev_id: u8 = 0 as u8;
    let mut phy_id: u8 = 0 as u8;
    let mut phy_num: u8 = 0 as u8;
    let mut country_code: set_country = core::mem::zeroed::<set_country>();
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        psoc = (*(regulat_info)).psoc;
        if (((((*(regulat_info)).num_phy) as i32)) > ((3 as i32))) {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc %u: num_phy %u exceeds PSOC_MAX_PHY_REG_CAP\0".as_ptr()) as *const u8), ((b"reg_set_curr_country\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(psoc)) as i32), (((*(regulat_info)).num_phy) as i32));
            return (((4 as i32)) as u32);
        }
        if (((((((*(regulat_info)).num_phy) as i32)) != ((((((*(regulat_info)).phy_id) as i32)).wrapping_add((1 as i32)))))) || ((!((qdf_mem_cmp((((((&raw mut (*(soc_reg)).cur_country)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*(regulat_info)).alpha2)) as *mut u8)) as *const core::ffi::c_void), (((2 as i32)) as u64))) != 0)))) {
            return (0 as u32);
        }
        pdev_id = (((255 as i32)) as u8);
        {
            phy_num = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = phy_num; let __nv = (__old).wrapping_add(1); phy_num = __nv; __old }; }
                if !(((((phy_num) as i32)) < ((((*(regulat_info)).num_phy) as i32)))) { break '__kf_loop_1; }
                if (((*(soc_reg)).cc_src) == ((((4 as i32)) as u32))) {
                    (*((((&raw mut (*(soc_reg)).new_user_ctry_pending)) as *mut bool)).wrapping_offset((phy_num) as isize)) = ((1 as i32)) != 0;
                } else {
                    if (((*(soc_reg)).cc_src) == ((((5 as i32)) as u32))) {
                        (*((((&raw mut (*(soc_reg)).new_11d_ctry_pending)) as *mut bool)).wrapping_offset((phy_num) as isize)) = ((1 as i32)) != 0;
                    } else {
                        (*((((&raw mut (*(soc_reg)).world_country_pending)) as *mut bool)).wrapping_offset((phy_num) as isize)) = ((1 as i32)) != 0;
                    }
                }
            }
        }
        qdf_mem_zero((((((&raw mut (country_code))) as *mut set_country)) as *mut core::ffi::c_void), (((4u64)) as u32));
        qdf_mem_copy((((((&raw mut (country_code).country)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(soc_reg)).cur_country)) as *mut u8)) as *const core::ffi::c_void), (((3u64)) as u32));
        (country_code).pdev_id = pdev_id;
        if (*(soc_reg)).offload_enabled {
            if (((!(!(tx_ops).is_null()))) || ((!(((*(tx_ops)).set_country_code).is_some())))) {
                qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No regulatory tx_ops\0".as_ptr()) as *const u8), ((b"reg_set_curr_country\0".as_ptr()) as *const u8));
                status = (((5 as i32)) as u32);
                break '__lbl_error;
            }
            status = (((*(tx_ops)).set_country_code).unwrap_unchecked())(psoc, (((((&raw mut (country_code))) as *mut set_country)) as *mut core::ffi::c_void));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send country code to fw\0".as_ptr()) as *const u8), ((b"reg_set_curr_country\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
        } else {
            phy_id = (*(regulat_info)).phy_id;
            if ((*(tx_ops)).get_pdev_id_from_phy_id).is_some() {
                (((*(tx_ops)).get_pdev_id_from_phy_id).unwrap_unchecked())(psoc, phy_id, (((&raw mut (pdev_id))) as *mut u8));
            } else {
                pdev_id = phy_id;
            }
            pdev = wlan_objmgr_get_pdev_by_id(psoc, pdev_id, (((22 as i32)) as u32));
            status = reg_set_non_offload_country(pdev, (((&raw mut (country_code))) as *mut set_country));
            wlan_objmgr_pdev_release_ref(pdev, (((22 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set country code\0".as_ptr()) as *const u8), ((b"reg_set_curr_country\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
        }
        __qdf_trace_noop((((81 as i32)) as u32), ((b"Target CC: %.2s, Restore to Previous CC: %.2s\0".as_ptr()) as *const u8), (((&raw mut (*(regulat_info)).alpha2)) as *mut u8), (((&raw mut (*(soc_reg)).cur_country)) as *mut u8));
        return status;
    } // label: error
    reg_reset_ctry_pending_hints(soc_reg);
    return status;
    0 as u32
}

// source line 1382
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_ignore_default_country(mut soc_reg: *mut wlan_regulatory_psoc_priv_obj, mut regulat_info: *mut cur_regulatory_info) -> bool {
    let mut phy_num: u8 = 0 as u8;
    if (((*(soc_reg)).cc_src) == ((0 as u32))) {
        return ((0 as i32)) != 0;
    }
    phy_num = (*(regulat_info)).phy_id;
    if ((((((((((*((((&raw mut (*(soc_reg)).new_user_ctry_pending)) as *mut bool)).wrapping_offset((phy_num) as isize))) as i32)) != 0) || (((((*((((&raw mut (*(soc_reg)).new_init_ctry_pending)) as *mut bool)).wrapping_offset((phy_num) as isize))) as i32)) != 0))) || (((((*((((&raw mut (*(soc_reg)).new_11d_ctry_pending)) as *mut bool)).wrapping_offset((phy_num) as isize))) as i32)) != 0))) || (((((*((((&raw mut (*(soc_reg)).world_country_pending)) as *mut bool)).wrapping_offset((phy_num) as isize))) as i32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1401
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_vlp_depriority_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    let mut vlp_cutoff_freq: u32 = wlan_reg_get_thresh_priority_freq(pdev);
    if (((((wlan_reg_is_6ghz_chan_freq(((freq) as u16))) as i32)) != 0) && (((freq) <= (vlp_cutoff_freq)))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1414
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_ap_power_type_c2c(mut ap_pwr_type: u32) -> bool {
    if ((ap_pwr_type) == ((((3 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

