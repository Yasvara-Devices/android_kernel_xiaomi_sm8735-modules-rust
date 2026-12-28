// ===========================================================================
// LAYER 1: Module Core Logic — wlan_policy_mgr_core
// Source: qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/src/wlan_policy_mgr_core.c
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
    pub static sap_mand_5g_freq_list: [u16; 4] = unsafe { { let mut __init: [u16; 4] = core::mem::zeroed();
__init[0] = (((5745 as i32)) as u16);
__init[1] = (((5765 as i32)) as u16);
__init[2] = (((5785 as i32)) as u16);
__init[3] = (((5805 as i32)) as u16);
__init } };
    #[unsafe(no_mangle)]
    pub static mut pm_conc_connection_list: [policy_mgr_conc_connection_info; 4] = [unsafe { core::mem::zeroed() }; 4];
    #[unsafe(no_mangle)]
    pub static mut pm_disabled_ml_links: [policy_mgr_disabled_ml_link_info; 2] = [unsafe { core::mem::zeroed() }; 2];
}
use __globals::sap_mand_5g_freq_list;
pub use __globals::pm_conc_connection_list;
pub use __globals::pm_disabled_ml_links;

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_context(mut psoc: *mut wlan_objmgr_psoc) -> *mut policy_mgr_psoc_priv_obj {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((6 as i32)) as u32))) as *mut policy_mgr_psoc_priv_obj);
    return pm_ctx;
}

// source line 71
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_updated_scan_config(mut psoc: *mut wlan_objmgr_psoc, mut scan_config: *mut u32, mut dbs_scan: bool, mut dbs_plus_agile_scan: bool, mut single_mac_scan_with_dfs: bool) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut conc_scan_config_bits: u32 = (0 as u32);
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_updated_scan_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(scan_config)) = ((*(pm_ctx)).dual_mac_cfg).cur_scan_config;
    tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tgt_hdl NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_updated_scan_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    conc_scan_config_bits = ((target_if_get_conc_scan_config_bits(tgt_hdl)) as u32);
    {
        { let __lp = (scan_config) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2147483648 as u32))))); *__lp = __nv; __nv };
        { let __lp = (scan_config) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((dbs_scan) as u32)) & (((((conc_scan_config_bits) & ((2147483648 as u32)))) >> (((31 as i32)) as u32))))) & ((1 as u32)))) << (((31 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (scan_config) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1073741824 as u32))))); *__lp = __nv; __nv };
        { let __lp = (scan_config) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((dbs_plus_agile_scan) as u32)) & (((((conc_scan_config_bits) & ((1073741824 as u32)))) >> (((30 as i32)) as u32))))) & ((1 as u32)))) << (((30 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (scan_config) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((536870912 as u32))))); *__lp = __nv; __nv };
        { let __lp = (scan_config) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((single_mac_scan_with_dfs) as u32)) & (((((conc_scan_config_bits) & ((536870912 as u32)))) >> (((29 as i32)) as u32))))) & ((1 as u32)))) << (((29 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"scan_config:%x \0".as_ptr()) as *const u8), (*(scan_config)));
    return (0 as u32);
}

// source line 109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_updated_fw_mode_config(mut psoc: *mut wlan_objmgr_psoc, mut fw_mode_config: *mut u32, mut dbs: bool, mut agile_dfs: bool) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_updated_fw_mode_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(fw_mode_config)) = ((*(pm_ctx)).dual_mac_cfg).cur_fw_mode_config;
    {
        { let __lp = (fw_mode_config) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2147483648 as u32))))); *__lp = __nv; __nv };
        { let __lp = (fw_mode_config) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((dbs) as u32)) & ((1 as u32)))) << (((31 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (fw_mode_config) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1073741824 as u32))))); *__lp = __nv; __nv };
        { let __lp = (fw_mode_config) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((agile_dfs) as u32)) & ((1 as u32)))) << (((30 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"fw_mode_config:%x \0".as_ptr()) as *const u8), (*(fw_mode_config)));
    return (0 as u32);
}

// source line 131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_dual_mac_disabled_in_ini(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut is_disabled: bool = ((0 as i32)) != 0;
    let mut dbs_type: u8 = (((1 as i32)) as u8);
    policy_mgr_get_dual_mac_feature(psoc, (((&raw mut (dbs_type))) as *mut u8));
    match ((((dbs_type) as i32)) as i128) {
        1 | 2 | 3 => '__kf_sw_1: {
            is_disabled = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return is_disabled;
}

// source line 158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_mcc_to_scc_switch_mode(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_mcc_to_scc_switch_mode\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return ((((*(pm_ctx)).cfg).mcc_to_scc_switch) as u32);
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_same_mac_conc_sr_status(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_same_mac_conc_sr_status\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((*(pm_ctx)).cfg).sr_in_same_mac_conc;
}

// source line 187
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_dbs_config(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut fw_mode_config: u32 = 0 as u32;
    if policy_mgr_is_dual_mac_disabled_in_ini(psoc) {
        return ((0 as i32)) != 0;
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_dbs_config\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    fw_mode_config = ((*(pm_ctx)).dual_mac_cfg).cur_fw_mode_config;
    return (((((fw_mode_config) & ((2147483648 as u32)))) >> (((31 as i32)) as u32))) != 0;
}

// source line 207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_agile_dfs_config(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut fw_mode_config: u32 = 0 as u32;
    if policy_mgr_is_dual_mac_disabled_in_ini(psoc) {
        return ((0 as i32)) != 0;
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_agile_dfs_config\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    fw_mode_config = ((*(pm_ctx)).dual_mac_cfg).cur_fw_mode_config;
    return (((((fw_mode_config) & ((1073741824 as u32)))) >> (((30 as i32)) as u32))) != 0;
}

// source line 227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_dbs_scan_config(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut scan_config: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    if policy_mgr_is_dual_mac_disabled_in_ini(psoc) {
        return ((0 as i32)) != 0;
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_dbs_scan_config\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    scan_config = ((*(pm_ctx)).dual_mac_cfg).cur_scan_config;
    return (((((scan_config) & ((2147483648 as u32)))) >> (((31 as i32)) as u32))) != 0;
}

// source line 247
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_tx_rx_ss_from_config(mut mac_ss: u32, mut tx_ss: *mut u32, mut rx_ss: *mut u32) {
    match ((mac_ss) as i128) {
        0 => '__kf_sw_1: {
            (*(tx_ss)) = (0 as u32);
            (*(rx_ss)) = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(tx_ss)) = (((1 as i32)) as u32);
            (*(rx_ss)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(tx_ss)) = (((2 as i32)) as u32);
            (*(rx_ss)) = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(tx_ss)) = (((3 as i32)) as u32);
            (*(rx_ss)) = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(tx_ss)) = (((4 as i32)) as u32);
            (*(rx_ss)) = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(tx_ss)) = (0 as u32);
            (*(rx_ss)) = (0 as u32);
        },
    }
}

// source line 277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_matching_hw_mode_index(mut psoc: *mut wlan_objmgr_psoc, mut mac0_tx_ss: u32, mut mac0_rx_ss: u32, mut mac0_bw: u32, mut mac1_tx_ss: u32, mut mac1_rx_ss: u32, mut mac1_bw: u32, mut mac0_band_cap: u32, mut dbs: u32, mut dfs: u32, mut sbs: u32) -> i8 {
    let mut i: u32 = 0 as u32;
    let mut t_mac0_tx_ss: u32 = 0 as u32;
    let mut t_mac0_rx_ss: u32 = 0 as u32;
    let mut t_mac0_bw: u32 = 0 as u32;
    let mut t_mac1_tx_ss: u32 = 0 as u32;
    let mut t_mac1_rx_ss: u32 = 0 as u32;
    let mut t_mac1_bw: u32 = 0 as u32;
    let mut dbs_mode: u32 = 0 as u32;
    let mut agile_dfs_mode: u32 = 0 as u32;
    let mut sbs_mode: u32 = 0 as u32;
    let mut t_mac0_band_cap: u32 = 0 as u32;
    let mut found: i8 = ((((22 as i32)).wrapping_neg()) as i8);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_matching_hw_mode_index\0".as_ptr()) as *const u8));
        return found;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(pm_ctx)).num_dbs_hw_modes))) { break '__kf_loop_1; }
            t_mac0_tx_ss = (((((((*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize))) & (((((-268435456i128) as i32)) as u64)))) >> (((28 as i32)) as u32))) as u32);
            if ((t_mac0_tx_ss) < (mac0_tx_ss)) {
                continue '__kf_loop_1;
            }
            t_mac0_rx_ss = (((((((*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize))) & ((((251658240 as i32)) as u64)))) >> (((24 as i32)) as u32))) as u32);
            if ((t_mac0_rx_ss) < (mac0_rx_ss)) {
                continue '__kf_loop_1;
            }
            t_mac0_bw = (((((((*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize))) & ((((61440 as i32)) as u64)))) >> (((12 as i32)) as u32))) as u32);
            if ((t_mac0_bw) < (mac0_bw)) {
                continue '__kf_loop_1;
            }
            t_mac1_tx_ss = (((((((*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize))) & ((((15728640 as i32)) as u64)))) >> (((20 as i32)) as u32))) as u32);
            if ((t_mac1_tx_ss) < (mac1_tx_ss)) {
                continue '__kf_loop_1;
            }
            t_mac1_rx_ss = (((((((*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize))) & ((((983040 as i32)) as u64)))) >> (((16 as i32)) as u32))) as u32);
            if ((t_mac1_rx_ss) < (mac1_rx_ss)) {
                continue '__kf_loop_1;
            }
            t_mac1_bw = (((((((*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize))) & ((((3840 as i32)) as u64)))) >> (((8 as i32)) as u32))) as u32);
            if ((t_mac1_bw) < (mac1_bw)) {
                continue '__kf_loop_1;
            }
            dbs_mode = (((((((*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize))) & ((((128 as i32)) as u64)))) >> (((7 as i32)) as u32))) as u32);
            if ((dbs_mode) != (dbs)) {
                continue '__kf_loop_1;
            }
            agile_dfs_mode = (((((((*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize))) & ((((64 as i32)) as u64)))) >> (((6 as i32)) as u32))) as u32);
            if ((agile_dfs_mode) != (dfs)) {
                continue '__kf_loop_1;
            }
            sbs_mode = (((((((*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize))) & ((((32 as i32)) as u64)))) >> (((5 as i32)) as u32))) as u32);
            if ((sbs_mode) != (sbs)) {
                continue '__kf_loop_1;
            }
            t_mac0_band_cap = (((((((*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize))) & ((((24 as i32)) as u64)))) >> (((3 as i32)) as u32))) as u32);
            if (((mac0_band_cap) != 0) && (((t_mac0_band_cap) != (mac0_band_cap)))) {
                continue '__kf_loop_1;
            }
            found = (((((*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize))) & ((((7 as i32)) as u64)))) as i8);
            __qdf_trace_noop((((79 as i32)) as u32), ((b"hw_mode id %d found at %d\0".as_ptr()) as *const u8), ((found) as i32), i);
            break '__kf_loop_1;
        }
    }
    return found;
}

// source line 368
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_hw_mode_idx_from_dbs_hw_list(mut psoc: *mut wlan_objmgr_psoc, mut mac0_ss: u32, mut mac0_bw: u32, mut mac1_ss: u32, mut mac1_bw: u32, mut mac0_band_cap: u32, mut dbs: u32, mut dfs: u32, mut sbs: u32) -> i8 {
    let mut mac0_tx_ss: u32 = 0 as u32;
    let mut mac0_rx_ss: u32 = 0 as u32;
    let mut mac1_tx_ss: u32 = 0 as u32;
    let mut mac1_rx_ss: u32 = 0 as u32;
    policy_mgr_get_tx_rx_ss_from_config(mac0_ss, (((&raw mut (mac0_tx_ss))) as *mut u32), (((&raw mut (mac0_rx_ss))) as *mut u32));
    policy_mgr_get_tx_rx_ss_from_config(mac1_ss, (((&raw mut (mac1_tx_ss))) as *mut u32), (((&raw mut (mac1_rx_ss))) as *mut u32));
    __qdf_trace_noop((((79 as i32)) as u32), ((b"MAC0: TxSS=%d, RxSS=%d, BW=%d band=%d\0".as_ptr()) as *const u8), mac0_tx_ss, mac0_rx_ss, mac0_bw, mac0_band_cap);
    __qdf_trace_noop((((79 as i32)) as u32), ((b"MAC1: TxSS=%d, RxSS=%d, BW=%d\0".as_ptr()) as *const u8), mac1_tx_ss, mac1_rx_ss, mac1_bw);
    __qdf_trace_noop((((79 as i32)) as u32), ((b"DBS=%d, Agile DFS=%d, SBS=%d\0".as_ptr()) as *const u8), dbs, dfs, sbs);
    return policy_mgr_get_matching_hw_mode_index(psoc, mac0_tx_ss, mac0_rx_ss, mac0_bw, mac1_tx_ss, mac1_rx_ss, mac1_bw, mac0_band_cap, dbs, dfs, sbs);
}

// source line 401
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_hw_mode_from_idx(mut psoc: *mut wlan_objmgr_psoc, mut idx: u32, mut hw_mode: *mut policy_mgr_hw_mode_params) -> u32 {
    let mut param: u64 = 0 as u64;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut mac0_min_ss: u8 = 0 as u8;
    let mut mac1_min_ss: u8 = 0 as u8;
    let mut i: u32 = 0 as u32;
    let mut hw_mode_id: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_hw_mode_from_idx\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(((*(pm_ctx)).num_dbs_hw_modes) != 0)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No dbs hw modes available\0".as_ptr()) as *const u8), ((b"policy_mgr_get_hw_mode_from_idx\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(pm_ctx)).num_dbs_hw_modes))) { break '__kf_loop_1; }
            param = (*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize));
            hw_mode_id = ((((param) & ((((7 as i32)) as u64)))) as u32);
            (*(hw_mode)).emlsr_cap = ((((((param) >> (((32 as i32)) as u32))) & ((1 as u64)))) as u8);
            if ((((hw_mode_id) == (idx))) || (((((*(hw_mode)).emlsr_cap) as i32)) != 0)) {
                break '__kf_loop_1;
            }
        }
    }
    if ((i) >= ((*(pm_ctx)).num_dbs_hw_modes)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hw mode id %d not found\0".as_ptr()) as *const u8), ((b"policy_mgr_get_hw_mode_from_idx\0".as_ptr()) as *const u8), idx);
        return (((16 as i32)) as u32);
    }
    param = (*(((*(pm_ctx)).hw_mode).hw_mode_list).wrapping_offset((i) as isize));
    (*(hw_mode)).mac0_tx_ss = ((((((param) & (((((-268435456i128) as i32)) as u64)))) >> (((28 as i32)) as u32))) as u8);
    (*(hw_mode)).mac0_rx_ss = ((((((param) & ((((251658240 as i32)) as u64)))) >> (((24 as i32)) as u32))) as u8);
    (*(hw_mode)).mac0_bw = ((((((param) & ((((61440 as i32)) as u64)))) >> (((12 as i32)) as u32))) as u8);
    (*(hw_mode)).mac1_tx_ss = ((((((param) & ((((15728640 as i32)) as u64)))) >> (((20 as i32)) as u32))) as u8);
    (*(hw_mode)).mac1_rx_ss = ((((((param) & ((((983040 as i32)) as u64)))) >> (((16 as i32)) as u32))) as u8);
    (*(hw_mode)).mac1_bw = ((((((param) & ((((3840 as i32)) as u64)))) >> (((8 as i32)) as u32))) as u8);
    (*(hw_mode)).mac0_band_cap = ((((((param) & ((((24 as i32)) as u64)))) >> (((3 as i32)) as u32))) as u8);
    (*(hw_mode)).dbs_cap = ((((((param) & ((((128 as i32)) as u64)))) >> (((7 as i32)) as u32))) as u8);
    (*(hw_mode)).agile_dfs_cap = ((((((param) & ((((64 as i32)) as u64)))) >> (((6 as i32)) as u32))) as u8);
    (*(hw_mode)).sbs_cap = ((((((param) & ((((32 as i32)) as u64)))) >> (((5 as i32)) as u32))) as u8);
    if ((*(hw_mode)).dbs_cap) != 0 {
        mac0_min_ss = (((if (((((*(hw_mode)).mac0_tx_ss) as i32)) < ((((*(hw_mode)).mac0_rx_ss) as i32))) { (((*(hw_mode)).mac0_tx_ss) as i32) } else { (((*(hw_mode)).mac0_rx_ss) as i32) })) as u8);
        mac1_min_ss = (((if (((((*(hw_mode)).mac1_tx_ss) as i32)) < ((((*(hw_mode)).mac1_rx_ss) as i32))) { (((*(hw_mode)).mac1_tx_ss) as i32) } else { (((*(hw_mode)).mac1_rx_ss) as i32) })) as u8);
        if (((((((((((*(hw_mode)).mac0_band_cap) as i32)) == ((2 as i32)))) && ((((mac0_min_ss) as i32)) != 0))) && ((((mac1_min_ss) as i32)) != 0))) && (((((mac0_min_ss) as i32)) > (((mac1_min_ss) as i32))))) {
            (*(hw_mode)).action_type = (((10 as i32)) as u32);
        } else {
            if (((((((((((*(hw_mode)).mac0_band_cap) as i32)) == ((1 as i32)))) && ((((mac0_min_ss) as i32)) != 0))) && ((((mac1_min_ss) as i32)) != 0))) && (((((mac0_min_ss) as i32)) > (((mac1_min_ss) as i32))))) {
                (*(hw_mode)).action_type = (((12 as i32)) as u32);
            } else {
                (*(hw_mode)).action_type = (((1 as i32)) as u32);
            }
        }
    }
    return (0 as u32);
}

// source line 463
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_old_and_new_hw_index(mut psoc: *mut wlan_objmgr_psoc, mut old_hw_mode_index: *mut u32, mut new_hw_mode_index: *mut u32) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_old_and_new_hw_index\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(old_hw_mode_index)) = (*(pm_ctx)).old_hw_mode_index;
    (*(new_hw_mode_index)) = (*(pm_ctx)).new_hw_mode_index;
    return (0 as u32);
}

// source line 482
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_update_conc_list(mut psoc: *mut wlan_objmgr_psoc, mut conn_index: u32, mut mode: u32, mut ch_freq: u32, mut bw: u32, mut mac: u8, mut chain_mask: u32, mut original_nss: u32, mut vdev_id: u32, mut in_use: bool, mut update_conn: bool, mut ch_flagext: u16) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut mcc_mode: bool = false;
    let mut max_bw: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_update_conc_list\0".as_ptr()) as *const u8));
        return;
    }
    if ((conn_index) >= ((((4 as i32)) as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Number of connections exceeded conn_index: %d\0".as_ptr()) as *const u8), ((b"policy_mgr_update_conc_list\0".as_ptr()) as *const u8), conn_index);
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode = mode;
    ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq = ch_freq;
    ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).bw = bw;
    ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mac = mac;
    ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).chain_mask = chain_mask;
    ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).original_nss = original_nss;
    ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id = vdev_id;
    ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use = in_use;
    ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).ch_flagext = ch_flagext;
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if ((((*(pm_ctx)).mode_change_cb).is_some()) && ((((update_conn) as i32)) != 0)) {
        (((*(pm_ctx)).mode_change_cb).unwrap_unchecked())();
    }
    if (((*(pm_ctx)).cdp_cbacks).cdp_update_mac_id).is_some() {
        ((((*(pm_ctx)).cdp_cbacks).cdp_update_mac_id).unwrap_unchecked())(psoc, ((vdev_id) as u8), mac);
    }
    if ((((mode) == ((0 as u32)))) || ((((policy_mgr_is_sap_mode(mode)) as i32)) != 0)) {
        mcc_mode = policy_mgr_current_concurrency_is_mcc(psoc);
        if (((*(pm_ctx)).dp_cbacks).hdd_ipa_set_mcc_mode_cb).is_some() {
            ((((*(pm_ctx)).dp_cbacks).hdd_ipa_set_mcc_mode_cb).unwrap_unchecked())(mcc_mode);
        }
        if (((*(pm_ctx)).dp_cbacks).hdd_ipa_set_perf_level_bw).is_some() {
            max_bw = policy_mgr_get_connection_max_channel_width(psoc);
            __qdf_trace_noop((((79 as i32)) as u32), ((b"max channel width %d\0".as_ptr()) as *const u8), max_bw);
            ((((*(pm_ctx)).dp_cbacks).hdd_ipa_set_perf_level_bw).unwrap_unchecked())(max_bw);
        }
    }
    if (((*(pm_ctx)).conc_cbacks).connection_info_update).is_some() {
        ((((*(pm_ctx)).conc_cbacks).connection_info_update).unwrap_unchecked())();
    }
}

// source line 568
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_store_and_del_conn_info(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut all_matching_cxn_to_del: bool, mut info: *mut policy_mgr_conc_connection_info, mut num_cxn_del: *mut u8) {
    let mut conn_index: i32 = (0 as i32);
    let mut found_index: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    if (!(!(num_cxn_del).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num_cxn_del is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_store_and_del_conn_info\0".as_ptr()) as *const u8));
        return;
    }
    (*(num_cxn_del)) = (0 as u8);
    if (!(!(info).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid connection info\0".as_ptr()) as *const u8), ((b"policy_mgr_store_and_del_conn_info\0".as_ptr()) as *const u8));
        return;
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_store_and_del_conn_info\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    '__kf_loop_1: while (((((4 as i32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
        if ((mode) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode)) {
            (*(info).wrapping_offset((found_index) as isize)) = (*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize));
            policy_mgr_decr_connection_count(psoc, ((*(info).wrapping_offset((found_index) as isize))).vdev_id);
            __qdf_trace_noop((((79 as i32)) as u32), ((b"Stored %d (%d), deleted STA entry with vdev id %d, index %d\0".as_ptr()) as *const u8), ((*(info).wrapping_offset((found_index) as isize))).vdev_id, ((*(info).wrapping_offset((found_index) as isize))).mode, ((*(info).wrapping_offset((found_index) as isize))).vdev_id, conn_index);
            { let __lp = ((((((&raw mut (*(pm_ctx)).no_of_active_sessions)) as *mut u8)).wrapping_offset(((*(info)).mode) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            { let __old = found_index; let __nv = (__old).wrapping_add(1); found_index = __nv; __old };
            if all_matching_cxn_to_del {
                continue '__kf_loop_1;
            } else {
                break '__kf_loop_1;
            }
        }
        { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if (!((found_index) != 0)) {
        (*(num_cxn_del)) = (0 as u8);
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Mode:%d not available in the conn info\0".as_ptr()) as *const u8), mode);
    } else {
        (*(num_cxn_del)) = ((found_index) as u8);
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Mode:%d number of conn %d temp del\0".as_ptr()) as *const u8), mode, (((*(num_cxn_del))) as i32));
    }
}

// source line 633
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_store_and_del_conn_info_by_vdev_id(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut info: *mut policy_mgr_conc_connection_info, mut num_cxn_del: *mut u8) {
    let mut conn_index: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    if (((!(!(info).is_null()))) || ((!(!(num_cxn_del).is_null())))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid parameters\0".as_ptr()) as *const u8), ((b"policy_mgr_store_and_del_conn_info_by_vdev_id\0".as_ptr()) as *const u8));
        return;
    }
    (*(num_cxn_del)) = (0 as u8);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_store_and_del_conn_info_by_vdev_id\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id) == (vdev_id))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                (*(num_cxn_del)) = (((1 as i32)) as u8);
                break '__kf_loop_1;
            }
        }
    }
    if (((((*(num_cxn_del))) as i32)) == ((1 as i32))) {
        (*(info)) = (*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize));
        { let __lp = ((((((&raw mut (*(pm_ctx)).no_of_active_sessions)) as *mut u8)).wrapping_offset(((*(info)).mode) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        policy_mgr_decr_connection_count(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id);
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev id %d, num_cxn_del %d\0".as_ptr()) as *const u8), vdev_id, (((*(num_cxn_del))) as i32));
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
}

// source line 679
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_store_and_del_conn_info_by_chan_and_mode(mut psoc: *mut wlan_objmgr_psoc, mut ch_freq: u32, mut mode: u32, mut info: *mut policy_mgr_conc_connection_info, mut num_cxn_del: *mut u8) {
    let mut conn_index: u32 = (0 as u32);
    let mut found_index: u8 = (0 as u8);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    if (((!(!(info).is_null()))) || ((!(!(num_cxn_del).is_null())))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid parameters\0".as_ptr()) as *const u8), ((b"policy_mgr_store_and_del_conn_info_by_chan_and_mode\0".as_ptr()) as *const u8));
        return;
    }
    (*(num_cxn_del)) = (0 as u8);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_store_and_del_conn_info_by_chan_and_mode\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    '__kf_loop_1: while (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
        if ((((ch_freq) != (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq))) || (((mode) != (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode)))) {
            { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
            continue '__kf_loop_1;
        }
        (*(info).wrapping_offset((found_index) as isize)) = (*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize));
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Stored %d (%d), deleted STA entry with vdev id %d, index %d ch %d\0".as_ptr()) as *const u8), ((*(info).wrapping_offset((found_index) as isize))).vdev_id, ((*(info).wrapping_offset((found_index) as isize))).mode, ((*(info).wrapping_offset((found_index) as isize))).vdev_id, conn_index, ch_freq);
        { let __old = found_index; let __nv = (__old).wrapping_add(1); found_index = __nv; __old };
        { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
    }
    conn_index = (0 as u32);
    '__kf_loop_2: while ((conn_index) < (((found_index) as u32))) {
        policy_mgr_decr_connection_count(psoc, ((*(info).wrapping_offset((conn_index) as isize))).vdev_id);
        { let __lp = ((((((&raw mut (*(pm_ctx)).no_of_active_sessions)) as *mut u8)).wrapping_offset((((*(info).wrapping_offset((conn_index) as isize))).mode) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    (*(num_cxn_del)) = found_index;
}

// source line 740
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_restore_deleted_conn_info(mut psoc: *mut wlan_objmgr_psoc, mut info: *mut policy_mgr_conc_connection_info, mut num_cxn_del: u8) {
    let mut conn_index: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut i: i32 = 0 as i32;
    if (((((4 as i32)) < (((num_cxn_del) as i32)))) || ((((0 as i32)) == (((num_cxn_del) as i32))))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to restore %d/%d deleted information\0".as_ptr()) as *const u8), ((b"policy_mgr_restore_deleted_conn_info\0".as_ptr()) as *const u8), ((num_cxn_del) as i32), (4 as i32));
        return;
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_restore_deleted_conn_info\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    conn_index = policy_mgr_get_connection_count(psoc);
    if ((((conn_index).wrapping_add(((num_cxn_del) as u32)))) > ((((4 as i32)) as u32))) {
        qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to restore the deleted information %d/%d, as it exceed max %d\0".as_ptr()) as *const u8), ((b"policy_mgr_restore_deleted_conn_info\0".as_ptr()) as *const u8), conn_index, ((num_cxn_del) as i32), (4 as i32));
        return;
    }
    qdf_mem_copy((((((((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))) as *mut policy_mgr_conc_connection_info)) as *mut core::ffi::c_void), ((info) as *const core::ffi::c_void), ((((((num_cxn_del) as u64)).wrapping_mul((36u64)))) as u32));
    { let __lp = ((((((&raw mut (*(pm_ctx)).no_of_active_sessions)) as *mut u8)).wrapping_offset(((*(info)).mode) as isize))) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add(((((num_cxn_del) as i32)) as u8)); *__lp = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((num_cxn_del) as i32)))) { break '__kf_loop_1; }
            __qdf_trace_noop((((79 as i32)) as u32), ((b"Restored the deleleted conn info, vdev:%d, index:%d\0".as_ptr()) as *const u8), ((*(info).wrapping_offset((i) as isize))).vdev_id, { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old });
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
}

// source line 779
unsafe extern "C" fn policy_mgr_is_freq_range_5_6ghz(mut start_freq: u32, mut end_freq: u32) -> bool {
    if ((((start_freq) >= ((((4900 as i32)) as u32)))) && (((end_freq) >= ((((4900 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 793
unsafe extern "C" fn policy_mgr_is_freq_range_2ghz(mut start_freq: u32, mut end_freq: u32) -> bool {
    if ((((start_freq) < ((((4900 as i32)) as u32)))) && (((end_freq) < ((((4900 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 806
unsafe extern "C" fn policy_mgr_fill_curr_mac_2ghz_freq(mut mac_id: u32, mut freq: *mut policy_mgr_pdev_mac_freq_map, mut pm_ctx: *mut policy_mgr_psoc_priv_obj) {
    ((*((((&raw mut ((*(pm_ctx)).hw_mode).cur_mac_freq_range)) as *mut policy_mgr_freq_range)).wrapping_offset((mac_id) as isize))).low_2ghz_freq = (if (((*(freq)).start_freq) > (wlan_reg_min_24ghz_chan_freq())) { (*(freq)).start_freq } else { wlan_reg_min_24ghz_chan_freq() });
    ((*((((&raw mut ((*(pm_ctx)).hw_mode).cur_mac_freq_range)) as *mut policy_mgr_freq_range)).wrapping_offset((mac_id) as isize))).high_2ghz_freq = (if (((*(freq)).end_freq) < (wlan_reg_max_24ghz_chan_freq())) { (*(freq)).end_freq } else { wlan_reg_max_24ghz_chan_freq() });
}

// source line 819
unsafe extern "C" fn policy_mgr_fill_curr_mac_5ghz_freq(mut mac_id: u32, mut freq: *mut policy_mgr_pdev_mac_freq_map, mut pm_ctx: *mut policy_mgr_psoc_priv_obj) {
    let mut max_5g_freq: u32 = (if (((wlan_reg_max_6ghz_chan_freq()) as i32)) != 0 { ((wlan_reg_max_6ghz_chan_freq()) as u32) } else { wlan_reg_max_5ghz_chan_freq() });
    ((*((((&raw mut ((*(pm_ctx)).hw_mode).cur_mac_freq_range)) as *mut policy_mgr_freq_range)).wrapping_offset((mac_id) as isize))).low_5ghz_freq = (if (((*(freq)).start_freq) > (wlan_reg_min_5ghz_chan_freq())) { (*(freq)).start_freq } else { wlan_reg_min_5ghz_chan_freq() });
    ((*((((&raw mut ((*(pm_ctx)).hw_mode).cur_mac_freq_range)) as *mut policy_mgr_freq_range)).wrapping_offset((mac_id) as isize))).high_5ghz_freq = (if (((*(freq)).end_freq) < (max_5g_freq)) { (*(freq)).end_freq } else { max_5g_freq });
}

// source line 837
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_fill_curr_mac_freq_by_hwmode(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut mode_hw: u32) {
    let mut i: u8 = 0 as u8;
    let mut cur_mac_freq: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    let mut hwmode_freq: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    cur_mac_freq = (((&raw mut ((*(pm_ctx)).hw_mode).cur_mac_freq_range)) as *mut policy_mgr_freq_range);
    hwmode_freq = (((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset((mode_hw) as isize))) as *mut policy_mgr_freq_range);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            ((*(cur_mac_freq).wrapping_offset((i) as isize))).low_2ghz_freq = ((*(hwmode_freq).wrapping_offset((i) as isize))).low_2ghz_freq;
            ((*(cur_mac_freq).wrapping_offset((i) as isize))).high_2ghz_freq = ((*(hwmode_freq).wrapping_offset((i) as isize))).high_2ghz_freq;
            ((*(cur_mac_freq).wrapping_offset((i) as isize))).low_5ghz_freq = ((*(hwmode_freq).wrapping_offset((i) as isize))).low_5ghz_freq;
            ((*(cur_mac_freq).wrapping_offset((i) as isize))).high_5ghz_freq = ((*(hwmode_freq).wrapping_offset((i) as isize))).high_5ghz_freq;
        }
    }
}

// source line 855
unsafe extern "C" fn policy_mgr_fill_legacy_freq_range(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut hw_mode: policy_mgr_hw_mode_params) {
    let mut mode: u32 = (((if ((((hw_mode).dbs_cap) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    policy_mgr_fill_curr_mac_freq_by_hwmode(pm_ctx, mode);
}

// source line 865
unsafe extern "C" fn policy_mgr_fill_curr_freq_by_pdev_freq(mut num_mac_freq: i32, mut freq: *mut policy_mgr_pdev_mac_freq_map, mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut hw_mode: policy_mgr_hw_mode_params) -> u32 {
    let mut mac_id: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    qdf_mem_zero((((((&raw mut ((*(pm_ctx)).hw_mode).cur_mac_freq_range)) as *mut policy_mgr_freq_range)) as *mut core::ffi::c_void), (((32u64)) as u32));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((num_mac_freq) as u32)))) { break '__kf_loop_1; }
            mac_id = ((*(freq).wrapping_offset((i) as isize))).mac_id;
            if ((mac_id) >= ((((2 as i32)) as u32))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Invalid pdev id %d\0".as_ptr()) as *const u8), mac_id);
                return (((4 as i32)) as u32);
            }
            if policy_mgr_is_freq_range_2ghz(((*(freq).wrapping_offset((i) as isize))).start_freq, ((*(freq).wrapping_offset((i) as isize))).end_freq) {
                policy_mgr_fill_curr_mac_2ghz_freq(mac_id, ((((freq).wrapping_offset((i) as isize))) as *mut policy_mgr_pdev_mac_freq_map), pm_ctx);
            } else {
                if policy_mgr_is_freq_range_5_6ghz(((*(freq).wrapping_offset((i) as isize))).start_freq, ((*(freq).wrapping_offset((i) as isize))).end_freq) {
                    policy_mgr_fill_curr_mac_5ghz_freq(mac_id, ((((freq).wrapping_offset((i) as isize))) as *mut policy_mgr_pdev_mac_freq_map), pm_ctx);
                } else {
                    qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid different band freq range: mac_id %d start freq %d end_freq %d\0".as_ptr()) as *const u8), ((b"policy_mgr_fill_curr_freq_by_pdev_freq\0".as_ptr()) as *const u8), mac_id, ((*(freq).wrapping_offset((i) as isize))).start_freq, ((*(freq).wrapping_offset((i) as isize))).end_freq);
                    return (((4 as i32)) as u32);
                }
            }
        }
    }
    return (0 as u32);
}

// source line 904
unsafe extern "C" fn policy_mgr_update_curr_mac_freq(mut num_mac_freq: u32, mut freq: *mut policy_mgr_pdev_mac_freq_map, mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut hw_mode: policy_mgr_hw_mode_params) {
    let mut status: u32 = 0 as u32;
    if (((num_mac_freq) != 0) && (!(freq).is_null())) {
        status = policy_mgr_fill_curr_freq_by_pdev_freq(((num_mac_freq) as i32), freq, pm_ctx, hw_mode);
        if (((0 as u32)) == (status)) {
            return;
        }
    }
    policy_mgr_fill_legacy_freq_range(pm_ctx, hw_mode);
}

// source line 936
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_update_hw_mode_conn_info(mut psoc: *mut wlan_objmgr_psoc, mut num_vdev_mac_entries: u32, mut vdev_mac_map: *mut policy_mgr_vdev_mac_map, mut hw_mode: policy_mgr_hw_mode_params, mut num_mac_freq: u32, mut freq_info: *mut policy_mgr_pdev_mac_freq_map) {
    let mut i: u32 = 0 as u32;
    let mut conn_index: u32 = 0 as u32;
    let mut found: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_update_hw_mode_conn_info\0".as_ptr()) as *const u8));
        return;
    }
    policy_mgr_update_curr_mac_freq(num_mac_freq, freq_info, pm_ctx, hw_mode);
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_vdev_mac_entries))) { break '__kf_loop_1; }
            conn_index = (0 as u32);
            found = (0 as u32);
            '__kf_loop_2: while (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                if ((((*(vdev_mac_map).wrapping_offset((i) as isize))).vdev_id) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id)) {
                    found = (((1 as i32)) as u32);
                    break '__kf_loop_2;
                }
                { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
            }
            if (found) != 0 {
                ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mac = ((((*(vdev_mac_map).wrapping_offset((i) as isize))).mac_id) as u8);
                __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev:%d, mac:%d\0".as_ptr()) as *const u8), ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id, ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mac) as i32));
                if (((*(pm_ctx)).cdp_cbacks).cdp_update_mac_id).is_some() {
                    ((((*(pm_ctx)).cdp_cbacks).cdp_update_mac_id).unwrap_unchecked())(psoc, ((((*(vdev_mac_map).wrapping_offset((i) as isize))).vdev_id) as u8), ((((*(vdev_mac_map).wrapping_offset((i) as isize))).mac_id) as u8));
                }
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    policy_mgr_dump_connection_status_info(psoc);
}

// source line 985
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_pdev_set_hw_mode_cb(mut status: u32, mut cfgd_hw_mode_index: u32, mut num_vdev_mac_entries: u32, mut vdev_mac_map: *mut policy_mgr_vdev_mac_map, mut next_action: u8, mut reason: u32, mut session_id: u32, mut context: *mut core::ffi::c_void, mut request_id: u32) {
    let mut ret: u32 = 0 as u32;
    let mut hw_mode: policy_mgr_hw_mode_params = core::mem::zeroed::<policy_mgr_hw_mode_params>();
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    '__lbl_set_done_event: {
        '__lbl_next_action: {
            pm_ctx = policy_mgr_get_context(((context) as *mut wlan_objmgr_psoc));
            if (!(!(pm_ctx).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_pdev_set_hw_mode_cb\0".as_ptr()) as *const u8));
                break '__lbl_set_done_event;
            }
            policy_mgr_set_hw_mode_change_in_progress(((context) as *mut wlan_objmgr_psoc), (0 as u32));
            if ((((status) == ((0 as u32)))) || (((status) == ((((7 as i32)) as u32))))) {
                policy_mgr_set_connection_update(((context) as *mut wlan_objmgr_psoc));
            }
            if ((status) != ((0 as u32))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Set HW mode failed with status %d\0".as_ptr()) as *const u8), status);
                break '__lbl_next_action;
            }
            if ((((reason) != ((((11 as i32)) as u32)))) && ((!(!(vdev_mac_map).is_null())))) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_mac_map is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_pdev_set_hw_mode_cb\0".as_ptr()) as *const u8));
                break '__lbl_set_done_event;
            }
            ret = policy_mgr_get_hw_mode_from_idx(((context) as *mut wlan_objmgr_psoc), cfgd_hw_mode_index, (((&raw mut (hw_mode))) as *mut policy_mgr_hw_mode_params));
            if (((0 as u32)) != (ret)) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get HW mode for index %d reason: %d\0".as_ptr()) as *const u8), ((b"policy_mgr_pdev_set_hw_mode_cb\0".as_ptr()) as *const u8), cfgd_hw_mode_index, ret);
                break '__lbl_set_done_event;
            }
            __qdf_trace_noop((((79 as i32)) as u32), ((b"HW mode idx %d, DBS %d Agile %d SBS %d, MAC0:: SS:Tx %d Rx %d, BW %d band %d. MAC1:: SS:Tx %d Rx %d, BW %d\0".as_ptr()) as *const u8), cfgd_hw_mode_index, (((hw_mode).dbs_cap) as i32), (((hw_mode).agile_dfs_cap) as i32), (((hw_mode).sbs_cap) as i32), (((hw_mode).mac0_tx_ss) as i32), (((hw_mode).mac0_rx_ss) as i32), (((hw_mode).mac0_bw) as i32), (((hw_mode).mac0_band_cap) as i32), (((hw_mode).mac1_tx_ss) as i32), (((hw_mode).mac1_rx_ss) as i32), (((hw_mode).mac1_bw) as i32));
            policy_mgr_dump_freq_range_n_vdev_map(num_vdev_mac_entries, vdev_mac_map, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_pdev_mac_freq_map));
            policy_mgr_update_hw_mode_conn_info(((context) as *mut wlan_objmgr_psoc), num_vdev_mac_entries, vdev_mac_map, hw_mode, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_pdev_mac_freq_map));
            if ((*(pm_ctx)).mode_change_cb).is_some() {
                (((*(pm_ctx)).mode_change_cb).unwrap_unchecked())();
            }
            if (((*(pm_ctx)).tdls_cbacks).tdls_notify_decrement_session).is_some() {
                ((((*(pm_ctx)).tdls_cbacks).tdls_notify_decrement_session).unwrap_unchecked())((*(pm_ctx)).psoc);
            }
        } // label: next_action
        if (((((0 as i32)) != (((next_action) as i32)))) && (((((status) == ((((7 as i32)) as u32)))) || (((status) == ((0 as u32))))))) {
            policy_mgr_next_actions(((context) as *mut wlan_objmgr_psoc), session_id, ((next_action) as u32), reason, request_id);
        } else {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"No action needed right now\0".as_ptr()) as *const u8));
        }
    } // label: set_done_event
    ret = policy_mgr_set_opportunistic_update(((context) as *mut wlan_objmgr_psoc));
    if (!((((0 as u32)) == (ret)))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ERROR: set opportunistic_update event failed\0".as_ptr()) as *const u8), ((b"policy_mgr_pdev_set_hw_mode_cb\0".as_ptr()) as *const u8));
    }
}

// source line 1068
unsafe extern "C" fn ml_sta_prefix(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32) -> *mut u8 {
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((vdev_id) as u8), (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev for id %d\0".as_ptr()) as *const u8), ((b"ml_sta_prefix\0".as_ptr()) as *const u8), vdev_id);
        return ((b"STA\0".as_ptr()) as *mut u8);
    }
    if wlan_vdev_mlme_is_mlo_vdev(vdev) {
        wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
        return ((b"ML STA\0".as_ptr()) as *mut u8);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    return ((b"STA\0".as_ptr()) as *mut u8);
}

// source line 1091
unsafe extern "C" fn policy_mgr_dump_ml_sta_conc(mut psoc: *mut wlan_objmgr_psoc, mut num_mlo_sta: *mut u8) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    if (!(!(num_mlo_sta).is_null())) {
        return;
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_dump_ml_sta_conc\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if policy_mgr_is_mlo_in_mode_dbs(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), num_mlo_sta) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"ML STA %d links in DBS band\0".as_ptr()) as *const u8), (((*(num_mlo_sta))) as i32));
    } else {
        if policy_mgr_is_mlo_in_mode_sbs(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), num_mlo_sta) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"ML STA %d links in SBS band\0".as_ptr()) as *const u8), (((*(num_mlo_sta))) as i32));
        } else {
            if (((((*(num_mlo_sta))) as i32)) > ((1 as i32))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"ML STA %d links in same mac MLSR\0".as_ptr()) as *const u8), (((*(num_mlo_sta))) as i32));
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
}

// source line 1131
unsafe extern "C" fn policy_mgr_dump_current_concurrency_one_connection(mut psoc: *mut wlan_objmgr_psoc, mut cc_mode: *mut u8, mut length: u32) -> u32 {
    let mut count: u32 = (0 as u32);
    let mut mode: u32 = 0 as u32;
    let mut buf: [u8; 9] = { let mut __init: [u8; 9] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    mode = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode;
    scnprintf((((&raw mut (buf))) as *mut u8), (9u64), ((b"(vdev %d)\0".as_ptr()) as *const u8), ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).vdev_id);
    match ((mode) as i128) {
        0 => '__kf_sw_1: {
            count = ((strlcat(cc_mode, ((ml_sta_prefix(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).vdev_id)) as *const u8), ((length) as u64))) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            count = ((strlcat(cc_mode, ((b"SAP\0".as_ptr()) as *const u8), ((length) as u64))) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            count = ((strlcat(cc_mode, ((b"P2P CLI\0".as_ptr()) as *const u8), ((length) as u64))) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            count = ((strlcat(cc_mode, ((b"P2P GO\0".as_ptr()) as *const u8), ((length) as u64))) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            count = ((strlcat(cc_mode, ((b"NAN DISC\0".as_ptr()) as *const u8), ((length) as u64))) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            count = ((strlcat(cc_mode, ((b"NDI\0".as_ptr()) as *const u8), ((length) as u64))) as u32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            count = ((strlcat(cc_mode, ((b"LT_SAP\0".as_ptr()) as *const u8), ((length) as u64))) as u32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            count = ((strlcat(cc_mode, ((b"PASSTHRU\0".as_ptr()) as *const u8), ((length) as u64))) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected mode %d\0".as_ptr()) as *const u8), ((b"policy_mgr_dump_current_concurrency_one_connection\0".as_ptr()) as *const u8), mode);
            break '__kf_sw_1;
        },
    }
    { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, (((((&raw mut (buf))) as *mut u8)) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
    return count;
}

// source line 1194
unsafe extern "C" fn policy_mgr_dump_current_concurrency_two_connection(mut psoc: *mut wlan_objmgr_psoc, mut cc_mode: *mut u8, mut length: u32) -> u32 {
    let mut count: u32 = (0 as u32);
    let mut mode: u32 = 0 as u32;
    let mut buf: [u8; 9] = { let mut __init: [u8; 9] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    mode = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode;
    scnprintf((((&raw mut (buf))) as *mut u8), (9u64), ((b"(vdev %d)\0".as_ptr()) as *const u8), ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).vdev_id);
    match ((mode) as i128) {
        0 => '__kf_sw_1: {
            count = policy_mgr_dump_current_concurrency_one_connection(psoc, cc_mode, length);
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((b"+\0".as_ptr()) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((ml_sta_prefix(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).vdev_id)) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            count = policy_mgr_dump_current_concurrency_one_connection(psoc, cc_mode, length);
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((b"+SAP\0".as_ptr()) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            count = policy_mgr_dump_current_concurrency_one_connection(psoc, cc_mode, length);
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((b"+P2P CLI\0".as_ptr()) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            count = policy_mgr_dump_current_concurrency_one_connection(psoc, cc_mode, length);
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((b"+P2P GO\0".as_ptr()) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            count = policy_mgr_dump_current_concurrency_one_connection(psoc, cc_mode, length);
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((b"+NDI\0".as_ptr()) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            count = policy_mgr_dump_current_concurrency_one_connection(psoc, cc_mode, length);
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((b"+NAN Disc\0".as_ptr()) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            count = policy_mgr_dump_current_concurrency_one_connection(psoc, cc_mode, length);
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((b"+LT_SAP\0".as_ptr()) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            count = policy_mgr_dump_current_concurrency_one_connection(psoc, cc_mode, length);
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((b"+PASSTHRU\0".as_ptr()) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected mode %d\0".as_ptr()) as *const u8), ((b"policy_mgr_dump_current_concurrency_two_connection\0".as_ptr()) as *const u8), mode);
            break '__kf_sw_1;
        },
    }
    { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, (((((&raw mut (buf))) as *mut u8)) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
    return count;
}

// source line 1276
unsafe extern "C" fn policy_mgr_dump_current_concurrency_three_connection(mut psoc: *mut wlan_objmgr_psoc, mut cc_mode: *mut u8, mut length: u32) -> u32 {
    let mut count: u32 = (0 as u32);
    let mut mode: u32 = 0 as u32;
    let mut buf: [u8; 9] = { let mut __init: [u8; 9] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    mode = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((2 as i32)) as isize))).mode;
    scnprintf((((&raw mut (buf))) as *mut u8), (9u64), ((b"(vdev %d)\0".as_ptr()) as *const u8), ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((2 as i32)) as isize))).vdev_id);
    match ((mode) as i128) {
        0 => '__kf_sw_1: {
            count = policy_mgr_dump_current_concurrency_two_connection(psoc, cc_mode, length);
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((b"+\0".as_ptr()) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((ml_sta_prefix(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((2 as i32)) as isize))).vdev_id)) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            count = policy_mgr_dump_current_concurrency_two_connection(psoc, cc_mode, length);
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((b"+SAP\0".as_ptr()) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            count = policy_mgr_dump_current_concurrency_two_connection(psoc, cc_mode, length);
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((b"+P2P CLI\0".as_ptr()) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            count = policy_mgr_dump_current_concurrency_two_connection(psoc, cc_mode, length);
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((b"+P2P GO\0".as_ptr()) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            count = policy_mgr_dump_current_concurrency_two_connection(psoc, cc_mode, length);
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((b"+NAN Disc\0".as_ptr()) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            count = policy_mgr_dump_current_concurrency_two_connection(psoc, cc_mode, length);
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((b"+NDI\0".as_ptr()) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            count = policy_mgr_dump_current_concurrency_two_connection(psoc, cc_mode, length);
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((b"+LT_SAP\0".as_ptr()) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected mode %d\0".as_ptr()) as *const u8), ((b"policy_mgr_dump_current_concurrency_three_connection\0".as_ptr()) as *const u8), mode);
            break '__kf_sw_1;
        },
    }
    { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, (((((&raw mut (buf))) as *mut u8)) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
    return count;
}

// source line 1345
unsafe extern "C" fn policy_mgr_dump_dual_mac_concurrency(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut cc_mode: *mut u8, mut length: u32) {
    let mut buf: [u8; 26] = { let mut __init: [u8; 26] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut vdev_bit_mask: u32 = (0 as u32);
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use)) {
                continue '__kf_loop_1;
            }
            {
                j = ((((((i) as i32)).wrapping_add((1 as i32)))) as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < ((4 as i32)))) { break '__kf_loop_2; }
                    if (!(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((j) as isize))).in_use)) {
                        continue '__kf_loop_2;
                    }
                    if policy_mgr_are_2_freq_on_same_mac((*(pm_ctx)).psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((j) as isize))).freq) {
                        qdf_mem_zero((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), (((26u64)) as u32));
                        scnprintf((((&raw mut (buf))) as *mut u8), (26u64), ((b": vdev %d & %d %s on mac %d\0".as_ptr()) as *const u8), ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).vdev_id, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((j) as isize))).vdev_id, (if ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((j) as isize))).freq)) { ((b"SCC\0".as_ptr()) as *mut u8) } else { ((b"MCC\0".as_ptr()) as *mut u8) }), ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mac) as i32));
                        { let __old = vdev_bit_mask; let __nv = (__old | ((((((1 as i32)) << ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).vdev_id) as u32))) as u32))); vdev_bit_mask = __nv; __nv };
                        { let __old = vdev_bit_mask; let __nv = (__old | ((((((1 as i32)) << ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((j) as isize))).vdev_id) as u32))) as u32))); vdev_bit_mask = __nv; __nv };
                        strlcat(cc_mode, (((((&raw mut (buf))) as *mut u8)) as *const u8), ((length) as u64));
                    }
                }
            }
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_3; }
            if (((!(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use))) || ((((vdev_bit_mask) & ((((((1 as i32)) << ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).vdev_id) as u32))) as u32)))) != 0)) {
                continue '__kf_loop_3;
            }
            qdf_mem_zero((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), (((26u64)) as u32));
            scnprintf((((&raw mut (buf))) as *mut u8), (26u64), ((b": vdev %d alone on mac %d\0".as_ptr()) as *const u8), ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).vdev_id, ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mac) as i32));
            strlcat(cc_mode, (((((&raw mut (buf))) as *mut u8)) as *const u8), ((length) as u64));
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
}

// source line 1416
unsafe extern "C" fn policy_mgr_dump_dbs_concurrency(mut psoc: *mut wlan_objmgr_psoc, mut cc_mode: *mut u8, mut length: u32) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_dump_dbs_concurrency\0".as_ptr()) as *const u8));
        return;
    }
    strlcat(cc_mode, ((b" DBS\0".as_ptr()) as *const u8), ((length) as u64));
    policy_mgr_dump_dual_mac_concurrency(pm_ctx, cc_mode, length);
}

// source line 1442
unsafe extern "C" fn policy_mgr_dump_sbs_concurrency(mut psoc: *mut wlan_objmgr_psoc, mut cc_mode: *mut u8, mut length: u32) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_dump_sbs_concurrency\0".as_ptr()) as *const u8));
        return;
    }
    strlcat(cc_mode, ((b" SBS\0".as_ptr()) as *const u8), ((length) as u64));
    policy_mgr_dump_dual_mac_concurrency(pm_ctx, cc_mode, length);
}

// source line 1459
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_dump_disabled_ml_links(mut pm_ctx: *mut policy_mgr_psoc_priv_obj) {
    let mut buf: [u8; 230] = { let mut __init: [u8; 230] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut len: u32 = (0 as u32);
    let mut count: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).in_use {
                { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((230 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"vdev %d :Mode %d freq %d, \0".as_ptr()) as *const u8), ((((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).vdev_id) as i32), ((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).mode, ((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).freq)) as u32)); len = __nv; __nv };
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if (count) != 0 {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Disabled links(%d): %s\0".as_ptr()) as *const u8), count, (((&raw mut (buf))) as *mut u8));
    }
}

// source line 1494
unsafe extern "C" fn policy_mgr_dump_current_concurrency_4_connection(mut psoc: *mut wlan_objmgr_psoc, mut cc_mode: *mut u8, mut length: u32) -> u32 {
    let mut count: u32 = (0 as u32);
    let mut mode: u32 = 0 as u32;
    let mut buf: [u8; 9] = { let mut __init: [u8; 9] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    mode = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((3 as i32)) as isize))).mode;
    scnprintf((((&raw mut (buf))) as *mut u8), (9u64), ((b"(vdev %d)\0".as_ptr()) as *const u8), ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((3 as i32)) as isize))).vdev_id);
    match ((mode) as i128) {
        0 => '__kf_sw_1: {
            count = policy_mgr_dump_current_concurrency_three_connection(psoc, cc_mode, length);
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((b"+\0".as_ptr()) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((ml_sta_prefix(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((3 as i32)) as isize))).vdev_id)) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            count = policy_mgr_dump_current_concurrency_three_connection(psoc, cc_mode, length);
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((b"+SAP\0".as_ptr()) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            count = policy_mgr_dump_current_concurrency_three_connection(psoc, cc_mode, length);
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((b"+P2P CLI\0".as_ptr()) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            count = policy_mgr_dump_current_concurrency_three_connection(psoc, cc_mode, length);
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((b"+P2P GO\0".as_ptr()) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            count = policy_mgr_dump_current_concurrency_three_connection(psoc, cc_mode, length);
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((b"+NAN Disc\0".as_ptr()) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            count = policy_mgr_dump_current_concurrency_three_connection(psoc, cc_mode, length);
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((b"+NDI\0".as_ptr()) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            count = policy_mgr_dump_current_concurrency_three_connection(psoc, cc_mode, length);
            { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, ((b"+LT_SAP\0".as_ptr()) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected mode %d\0".as_ptr()) as *const u8), ((b"policy_mgr_dump_current_concurrency_4_connection\0".as_ptr()) as *const u8), mode);
            break '__kf_sw_1;
        },
    }
    { let __old = count; let __nv = __old.wrapping_add(((strlcat(cc_mode, (((((&raw mut (buf))) as *mut u8)) as *const u8), ((length) as u64))) as u32)); count = __nv; __nv };
    return count;
}

// source line 1562
unsafe extern "C" fn policy_mgr_handle_dump_4th_connection(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut num_connections: u32, mut cc_mode: *mut u8, mut len: u32) -> bool {
    let mut count: u32 = (0 as u32);
    if ((num_connections) != ((((4 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    count = policy_mgr_dump_current_concurrency_4_connection((*(pm_ctx)).psoc, cc_mode, len);
    if policy_mgr_is_current_hwmode_dbs((*(pm_ctx)).psoc) {
        policy_mgr_dump_dbs_concurrency((*(pm_ctx)).psoc, cc_mode, len);
    } else {
        if policy_mgr_is_current_hwmode_sbs((*(pm_ctx)).psoc) {
            policy_mgr_dump_sbs_concurrency((*(pm_ctx)).psoc, cc_mode, len);
        } else {
            strlcat(cc_mode, ((b" MCC\0".as_ptr()) as *const u8), ((len) as u64));
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return ((1 as i32)) != 0;
}

// source line 1698
unsafe extern "C" fn policy_mgr_handle_dump_5th_connection(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut num_connections: u32, mut cc_mode: *mut u8, mut len: u32) -> bool {
    return ((0 as i32)) != 0;
}

// source line 1706
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_dump_current_concurrency(mut psoc: *mut wlan_objmgr_psoc) {
    let mut num_connections: u32 = (0 as u32);
    let mut cc_mode: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut count: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut len: u32 = (((230 as i32)) as u32);
    let mut num_mlo_sta: u8 = (0 as u8);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_dump_current_concurrency\0".as_ptr()) as *const u8));
        return;
    }
    num_connections = policy_mgr_get_connection_count(psoc);
    if (!((num_connections) != 0)) {
        return;
    }
    cc_mode = ((__qdf_mem_malloc(((len) as u64), ((b"policy_mgr_dump_current_concurrency\0".as_ptr()) as *const u8), (((1725 as i32)) as u32))) as *mut u8);
    if (!(!(cc_mode).is_null())) {
        return;
    }
    policy_mgr_dump_connection_status_info(psoc);
    policy_mgr_dump_ml_sta_conc(psoc, (((&raw mut (num_mlo_sta))) as *mut u8));
    let __kf_sw_s_1: usize = match ((num_connections) as i128) {
        1 => 0,
        2 => 1,
        3 => 2,
        4 => 3,
        5 => 4,
        _ => 5,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            policy_mgr_dump_current_concurrency_one_connection(psoc, cc_mode, len);
            __qdf_trace_noop((((79 as i32)) as u32), ((b"%s Standalone\0".as_ptr()) as *const u8), cc_mode);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 1 {
            count = policy_mgr_dump_current_concurrency_two_connection(psoc, cc_mode, len);
            qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
            if ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq)) {
                strlcat(cc_mode, ((b" SCC\0".as_ptr()) as *const u8), ((len) as u64));
                if policy_mgr_is_current_hwmode_dbs(psoc) {
                    strlcat(cc_mode, ((b" (DBS)\0".as_ptr()) as *const u8), ((len) as u64));
                }
            } else {
                if policy_mgr_2_freq_always_on_same_mac(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq) {
                    strlcat(cc_mode, ((b" MCC\0".as_ptr()) as *const u8), ((len) as u64));
                    if policy_mgr_is_current_hwmode_dbs(psoc) {
                        strlcat(cc_mode, ((b" (DBS)\0".as_ptr()) as *const u8), ((len) as u64));
                    }
                } else {
                    if policy_mgr_is_current_hwmode_dbs(psoc) {
                        strlcat(cc_mode, ((b" DBS\0".as_ptr()) as *const u8), ((len) as u64));
                    } else {
                        if policy_mgr_is_current_hwmode_sbs(psoc) {
                            strlcat(cc_mode, ((b" SBS\0".as_ptr()) as *const u8), ((len) as u64));
                        } else {
                            if ((((num_mlo_sta) as i32)) < ((2 as i32))) {
                                strlcat(cc_mode, ((b" MCC\0".as_ptr()) as *const u8), ((len) as u64));
                            } else {
                                strlcat(cc_mode, ((b" SMM\0".as_ptr()) as *const u8), ((len) as u64));
                            }
                        }
                    }
                }
            }
            qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
            __qdf_trace_noop((((79 as i32)) as u32), ((b"%s\0".as_ptr()) as *const u8), cc_mode);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 2 {
            count = policy_mgr_dump_current_concurrency_three_connection(psoc, cc_mode, len);
            qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
            if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq))) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((2 as i32)) as isize))).freq)))) {
                qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                strlcat(cc_mode, ((b" SCC\0".as_ptr()) as *const u8), ((len) as u64));
            } else {
                if policy_mgr_are_3_freq_on_same_mac(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((2 as i32)) as isize))).freq) {
                    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                    if ((((num_mlo_sta) as i32)) < ((2 as i32))) {
                        strlcat(cc_mode, ((b" MCC on single MAC\0".as_ptr()) as *const u8), ((len) as u64));
                    } else {
                        strlcat(cc_mode, ((b" on single MAC\0".as_ptr()) as *const u8), ((len) as u64));
                    }
                } else {
                    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                    if policy_mgr_is_current_hwmode_dbs(psoc) {
                        policy_mgr_dump_dbs_concurrency(psoc, cc_mode, len);
                    } else {
                        if policy_mgr_is_current_hwmode_sbs(psoc) {
                            policy_mgr_dump_sbs_concurrency(psoc, cc_mode, len);
                        } else {
                            if ((((num_mlo_sta) as i32)) < ((2 as i32))) {
                                strlcat(cc_mode, ((b" MCC\0".as_ptr()) as *const u8), ((len) as u64));
                            } else {
                                strlcat(cc_mode, ((b" SMM\0".as_ptr()) as *const u8), ((len) as u64));
                            }
                        }
                    }
                }
            }
            __qdf_trace_noop((((79 as i32)) as u32), ((b"%s\0".as_ptr()) as *const u8), cc_mode);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 3 {
            if policy_mgr_handle_dump_4th_connection(pm_ctx, num_connections, cc_mode, len) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"%s\0".as_ptr()) as *const u8), cc_mode);
                break '__kf_sw_1;
            }
        }
        if __kf_sw_s_1 <= 4 {
            if policy_mgr_handle_dump_5th_connection(pm_ctx, num_connections, cc_mode, len) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"%s\0".as_ptr()) as *const u8), cc_mode);
                break '__kf_sw_1;
            }
        }
        if __kf_sw_s_1 <= 5 {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"unexpected num_connections value %d\0".as_ptr()) as *const u8), num_connections);
            break '__kf_sw_1;
        }
    }
    __qdf_mem_free(((cc_mode) as *mut core::ffi::c_void));
    policy_mgr_dump_disabled_ml_links(pm_ctx);
    return;
}

// source line 1841
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_pcl_for_existing_combo(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut vdev_id: u8) {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut pcl: policy_mgr_pcl_list = core::mem::zeroed::<policy_mgr_pcl_list>();
    status = policy_mgr_get_pcl_for_vdev_id(psoc, mode, (((&raw mut (pcl).pcl_list)) as *mut u32), (((&raw mut (pcl).pcl_len)) as *mut u32), (((&raw mut (pcl).weight_list)) as *mut u8), (((102 as u64)) as u32), vdev_id);
    if (((0 as u32)) == (status)) {
        status = policy_mgr_set_pcl(psoc, (((&raw mut (pcl))) as *mut policy_mgr_pcl_list), vdev_id, ((0 as i32)) != 0);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Send set PCL to policy mgr failed\0".as_ptr()) as *const u8), ((b"policy_mgr_set_pcl_for_existing_combo\0".as_ptr()) as *const u8));
        }
    }
}

// source line 1861
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_pcl_for_connected_vdev(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut clear_pcl: bool) {
    let mut msg: policy_mgr_pcl_list = { let mut __init: policy_mgr_pcl_list = core::mem::zeroed();
__init.pcl_list[0] = (0 as u32);
__init };
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut roam_enabled_vdev_id: u8 = 0 as u8;
    let mut sta_concurrency_is_with_different_mac: bool = false;
    let mut dual_sta_roam_enabled: bool = false;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_set_pcl_for_connected_vdev\0".as_ptr()) as *const u8));
        return;
    }
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
        wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
        return;
    }
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    roam_enabled_vdev_id = policy_mgr_get_roam_enabled_sta_session_id(psoc, vdev_id);
    if ((((roam_enabled_vdev_id) as i32)) == ((255 as i32))) {
        return;
    }
    sta_concurrency_is_with_different_mac = policy_mgr_concurrent_sta_on_different_mac(psoc);
    dual_sta_roam_enabled = wlan_mlme_get_dual_sta_roaming_enabled(psoc);
    __qdf_trace_noop((((79 as i32)) as u32), ((b"dual_sta_roam:%d, sta concurrency on different mac:%d, clear_pcl:%d\0".as_ptr()) as *const u8), ((dual_sta_roam_enabled) as i32), ((sta_concurrency_is_with_different_mac) as i32), ((clear_pcl) as i32));
    if dual_sta_roam_enabled {
        if clear_pcl {
            policy_mgr_set_pcl(psoc, (((&raw mut (msg))) as *mut policy_mgr_pcl_list), roam_enabled_vdev_id, ((1 as i32)) != 0);
            wlan_cm_roam_activate_pcl_per_vdev(psoc, roam_enabled_vdev_id, ((0 as i32)) != 0);
        } else {
            if sta_concurrency_is_with_different_mac {
                wlan_cm_roam_activate_pcl_per_vdev(psoc, roam_enabled_vdev_id, ((1 as i32)) != 0);
            }
        }
        policy_mgr_set_pcl_for_existing_combo(psoc, (0 as u32), roam_enabled_vdev_id);
    }
}

// source line 1925
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_connected_vdev_band_mask(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut band_mask: u32 = 0 as u32;
    let mut ml_vdev_list: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed::<[*mut wlan_objmgr_vdev; 2]>();
    let mut ml_vdev_cnt: u16 = 0 as u16;
    let mut t_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut i: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                band_mask = (0 as u32);
                ml_vdev_list = { let mut __init: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
                ml_vdev_cnt = (0 as u16);
                if (!(!(vdev).is_null())) {
                    qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_connected_vdev_band_mask\0".as_ptr()) as *const u8));
                    return band_mask;
                }
                if wlan_vdev_mlme_is_link_sta_vdev(vdev) {
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"skip mlo link sta\0".as_ptr()) as *const u8));
                    return band_mask;
                }
                if ((((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32)))) || ((!(wlan_vdev_mlme_is_mlo_vdev(vdev))))) {
                    chan = wlan_vdev_get_active_channel(vdev);
                    if (!(!(chan).is_null())) {
                        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no active channel\0".as_ptr()) as *const u8), ((b"policy_mgr_get_connected_vdev_band_mask\0".as_ptr()) as *const u8));
                        return band_mask;
                    }
                    { let __old = band_mask; let __nv = (__old | ((((((1 as u64)) << ((wlan_reg_freq_to_band((((*(chan)).ch_freq) as u32))) as u32))) as u32))); band_mask = __nv; __nv };
                    return band_mask;
                }
                mlo_get_ml_vdev_list(vdev, (((&raw mut (ml_vdev_cnt))) as *mut u16), (((&raw mut (ml_vdev_list))) as *mut *mut wlan_objmgr_vdev));
                i = (0 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((i) < (((ml_vdev_cnt) as i32))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                t_vdev = (*((((&raw mut (ml_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
                if (!(ucfg_cm_is_vdev_connected(t_vdev))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                chan = wlan_vdev_get_active_channel(t_vdev);
                if (!(!(chan).is_null())) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                { let __old = band_mask; let __nv = (__old | ((((((1 as u64)) << ((wlan_reg_freq_to_band((((*(chan)).ch_freq) as u32))) as u32))) as u32))); band_mask = __nv; __nv };
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: next
            2 => {
                mlo_release_vdev_ref(t_vdev);
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                return band_mask;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 2005
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_connected_roaming_vdev_band_mask(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut band_mask: u32 = (0 as u32);
    let mut roam_band_mask: u32 = 0 as u32;
    let mut band_mask_for_vdev: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut dual_sta_roam_active: bool = false;
    let mut is_pcl_per_vdev: bool = false;
    let mut is_sbs_capable: bool = ((0 as i32)) != 0;
    is_sbs_capable = policy_mgr_is_hw_sbs_capable(psoc);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_connected_roaming_vdev_band_mask\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    roam_band_mask = wlan_cm_get_roam_band_value(psoc, vdev);
    if is_sbs_capable {
        wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
        return roam_band_mask;
    }
    band_mask_for_vdev = policy_mgr_get_connected_vdev_band_mask(vdev);
    is_pcl_per_vdev = wlan_cm_roam_is_pcl_per_vdev_active(psoc, vdev_id);
    dual_sta_roam_active = wlan_mlme_get_dual_sta_roaming_enabled(psoc);
    __qdf_trace_noop((((79 as i32)) as u32), ((b"connected STA vdev_id:%d, pcl_per_vdev:%d, dual_sta_roam_active:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((is_pcl_per_vdev) as i32), ((dual_sta_roam_active) as i32));
    if (((((dual_sta_roam_active) as i32)) != 0) && ((((is_pcl_per_vdev) as i32)) != 0)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"connected vdev band mask:%d\0".as_ptr()) as *const u8), band_mask_for_vdev);
        wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
        return band_mask_for_vdev;
    }
    ucfg_reg_get_band(wlan_vdev_get_pdev(vdev), (((&raw mut (band_mask))) as *mut u32));
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    if ((roam_band_mask) != (band_mask)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"roam_band_mask:%d\0".as_ptr()) as *const u8), roam_band_mask);
        return roam_band_mask;
    }
    if (((!(is_pcl_per_vdev))) && ((((ucfg_mlme_is_roam_intra_band(psoc)) as i32)) != 0)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"connected STA band mask:%d\0".as_ptr()) as *const u8), band_mask_for_vdev);
        return band_mask_for_vdev;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"band_mask:%d\0".as_ptr()) as *const u8), band_mask);
    return band_mask;
}

// source line 2076
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_pcl(mut psoc: *mut wlan_objmgr_psoc, mut msg: *mut policy_mgr_pcl_list, mut vdev_id: u8, mut clear_vdev_pcl: bool) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut message: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut req_msg: *mut set_pcl_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut set_pcl_req);
    let mut i: u32 = 0 as u32;
    if (!(!(msg).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: msg is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_set_pcl\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(((mlme_get_roam_state(psoc, vdev_id)) >= ((((1 as i32)) as u32))))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Roam is not initialized on vdev:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    req_msg = ((__qdf_mem_malloc((1040u64), ((b"policy_mgr_set_pcl\0".as_ptr()) as *const u8), (((2096 as i32)) as u32))) as *mut set_pcl_req);
    if (!(!(req_msg).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(req_msg)).band_mask = policy_mgr_get_connected_roaming_vdev_band_mask(psoc, vdev_id);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(msg)).pcl_len))) { break '__kf_loop_1; }
            (*((((&raw mut ((*(req_msg)).chan_weights).pcl_list)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(msg)).pcl_list)) as *mut u32)).wrapping_offset((i) as isize));
            (*((((&raw mut ((*(req_msg)).chan_weights).weight_list)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(msg)).weight_list)) as *mut u8)).wrapping_offset((i) as isize));
        }
    }
    ((*(req_msg)).chan_weights).pcl_len = (*(msg)).pcl_len;
    (*(req_msg)).clear_vdev_pcl = clear_vdev_pcl;
    if (!(wlan_cm_roam_is_pcl_per_vdev_active(psoc, vdev_id))) {
        vdev_id = (((255 as i32)) as u8);
    }
    (*(req_msg)).vdev_id = vdev_id;
    (message).bodyptr = ((req_msg) as *mut core::ffi::c_void);
    (message).r#type = (((4289 as i32)) as u16);
    status = scheduler_post_message_debug((((79 as i32)) as u32), (((54 as i32)) as u32), (((54 as i32)) as u32), (((&raw mut (message))) as *mut scheduler_msg), (2124 as i32), ((b"policy_mgr_set_pcl\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scheduler_post_msg failed!(err=%d)\0".as_ptr()) as *const u8), ((b"policy_mgr_set_pcl\0".as_ptr()) as *const u8), status);
        __qdf_mem_free(((req_msg) as *mut core::ffi::c_void));
        status = (((16 as i32)) as u32);
    }
    return status;
}

// source line 2134
unsafe extern "C" fn pm_get_vdev_id_of_first_conn_idx(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut conn_index: u32 = (0 as u32);
    let mut vdev_id: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"pm_get_vdev_id_of_first_conn_idx\0".as_ptr()) as *const u8));
        return conn_index;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use {
                vdev_id = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id;
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Use vdev_id:%d for opportunistic upgrade\0".as_ptr()) as *const u8), vdev_id);
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if ((conn_index) == ((((4 as i32)) as u32))) {
        vdev = wlan_objmgr_pdev_get_first_vdev((*(pm_ctx)).pdev, (((24 as i32)) as u32));
        if !(vdev).is_null() {
            vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
            wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
        }
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Use default vdev_id:%d for opportunistic upgrade\0".as_ptr()) as *const u8), vdev_id);
    }
    return vdev_id;
}

// source line 2179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pm_dbs_opportunistic_timer_handler(mut data: *mut core::ffi::c_void) {
    let mut action: u32 = (0 as u32);
    let mut session_id: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = ((data) as *mut wlan_objmgr_psoc);
    let mut reason: u32 = (((4 as i32)) as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"pm_dbs_opportunistic_timer_handler\0".as_ptr()) as *const u8));
        return;
    }
    action = policy_mgr_need_opportunistic_upgrade(psoc, (((&raw mut (reason))) as *mut u32));
    __qdf_trace_noop((((79 as i32)) as u32), ((b"action:%d\0".as_ptr()) as *const u8), action);
    if (!((action) != 0)) {
        return;
    } else {
        if (((((*(pm_ctx)).hdd_cbacks).hdd_is_cac_in_progress).is_some()) && ((((((((*(pm_ctx)).hdd_cbacks).hdd_is_cac_in_progress).unwrap_unchecked())()) as i32)) != 0)) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"SAP is in CAC_IN_PROGRESS state, restarting\0".as_ptr()) as *const u8));
            policy_mgr_restart_opportunistic_timer(psoc, ((0 as i32)) != 0);
            return;
        }
    }
    session_id = pm_get_vdev_id_of_first_conn_idx(psoc);
    policy_mgr_next_actions(psoc, session_id, action, reason, (0 as u32));
}

// source line 2209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_connection_for_vdev_id(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32) -> u32 {
    let mut conn_index: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_connection_for_vdev_id\0".as_ptr()) as *const u8));
        return conn_index;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id) == (vdev_id))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return conn_index;
}

// source line 2241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_bw(mut chan_width: u32) -> u32 {
    let mut bw: u32 = (0 as u32);
    match ((chan_width) as i128) {
        0 => '__kf_sw_1: {
            bw = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            bw = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            bw = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            bw = (((7 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            bw = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            bw = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            bw = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            bw = (((8 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unknown channel BW type %d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_bw\0".as_ptr()) as *const u8), chan_width);
            break '__kf_sw_1;
        },
    }
    return bw;
}

// source line 2278
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_ch_width(mut bw: u32) -> u32 {
    let mut ch_width: u32 = (((8 as i32)) as u32);
    match ((bw) as i128) {
        3 => '__kf_sw_1: {
            ch_width = (0 as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ch_width = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            ch_width = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            ch_width = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ch_width = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ch_width = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ch_width = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            ch_width = (((7 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid phy_ch_width type %d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_ch_width\0".as_ptr()) as *const u8), ch_width);
            break '__kf_sw_1;
        },
    }
    return ch_width;
}

// source line 2316
unsafe extern "C" fn is_preset_in_chlist(mut chan_freq: u32, mut chlist: *const u32, mut chlist_len: u32) -> bool {
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (chlist_len))) { break '__kf_loop_1; }
            if (((*(chlist).wrapping_offset((i) as isize))) == (chan_freq)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 2329
unsafe extern "C" fn get_sbs_chlist(mut psoc: *mut wlan_objmgr_psoc, mut sbs_freqs: *mut u32, mut sbs_num: *mut u32, mut chan_freq: u32, mut chlist1: *const u32, mut chlist1_len: u32, mut chlist2: *const u32, mut chlist2_len: u32) {
    let mut size_of_sbs: u32 = (*(sbs_num));
    let mut i: u32 = 0 as u32;
    (*(sbs_num)) = (0 as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (chlist1_len))) { break '__kf_loop_1; }
            if (((*(sbs_num))) >= (size_of_sbs)) {
                return;
            }
            if policy_mgr_are_sbs_chan(psoc, chan_freq, (*(chlist1).wrapping_offset((i) as isize))) {
                (*(sbs_freqs).wrapping_offset(({ let __lp = (sbs_num) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(chlist1).wrapping_offset((i) as isize));
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (chlist2_len))) { break '__kf_loop_2; }
            if (((*(sbs_num))) >= (size_of_sbs)) {
                return;
            }
            if policy_mgr_are_sbs_chan(psoc, chan_freq, (*(chlist2).wrapping_offset((i) as isize))) {
                (*(sbs_freqs).wrapping_offset(({ let __lp = (sbs_num) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(chlist2).wrapping_offset((i) as isize));
            }
        }
    }
}

// source line 2353
unsafe extern "C" fn get_rest_chlist(mut rest_freqs: *mut u32, mut rest_num: *mut u32, mut scc_freqs: *mut u32, mut scc_num: u32, mut sbs_freqs: *mut u32, mut sbs_num: u32, mut chlist1: *const u32, mut chlist1_len: u32, mut chlist2: *const u32, mut chlist2_len: u32) {
    let mut size_of_rest: u32 = (*(rest_num));
    let mut i: u32 = 0 as u32;
    (*(rest_num)) = (0 as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (chlist1_len))) { break '__kf_loop_1; }
            if (((*(rest_num))) >= (size_of_rest)) {
                return;
            }
            if (((((is_preset_in_chlist((*(chlist1).wrapping_offset((i) as isize)), ((scc_freqs) as *const u32), scc_num)) as i32)) != 0) || ((((is_preset_in_chlist((*(chlist1).wrapping_offset((i) as isize)), ((sbs_freqs) as *const u32), sbs_num)) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            (*(rest_freqs).wrapping_offset(({ let __lp = (rest_num) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(chlist1).wrapping_offset((i) as isize));
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (chlist2_len))) { break '__kf_loop_2; }
            if (((*(rest_num))) >= (size_of_rest)) {
                return;
            }
            if (((((is_preset_in_chlist((*(chlist2).wrapping_offset((i) as isize)), ((scc_freqs) as *const u32), scc_num)) as i32)) != 0) || ((((is_preset_in_chlist((*(chlist2).wrapping_offset((i) as isize)), ((sbs_freqs) as *const u32), sbs_num)) as i32)) != 0)) {
                continue '__kf_loop_2;
            }
            (*(rest_freqs).wrapping_offset(({ let __lp = (rest_num) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(chlist2).wrapping_offset((i) as isize));
        }
    }
}

// source line 2382
unsafe extern "C" fn get_sub_channels(mut psoc: *mut wlan_objmgr_psoc, mut sbs_freqs: *mut u32, mut sbs_num: *mut u32, mut scc_freqs: *mut u32, mut scc_num: *mut u32, mut rest_freqs: *mut u32, mut rest_num: *mut u32, mut chlist_5g: *const u32, mut chlist_5g_len: u32, mut chlist_6g: *const u32, mut chlist_6g_len: u32) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut i: u32 = (0 as u32);
    let mut chlist1: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    let mut chlist1_len: u8 = 0 as u8;
    let mut chlist2: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    let mut chlist2_len: u8 = 0 as u8;
    let mut size_of_scc: u32 = (*(scc_num));
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"get_sub_channels\0".as_ptr()) as *const u8));
        (*(scc_num)) = (0 as u32);
        (*(sbs_num)) = (0 as u32);
        (*(rest_num)) = (0 as u32);
        return;
    }
    if ((((*(pm_ctx)).cfg).pcl_band_priority) == ((((1 as i32)) as u32))) {
        chlist1 = chlist_6g;
        chlist1_len = ((chlist_6g_len) as u8);
        chlist2 = chlist_5g;
        chlist2_len = ((chlist_5g_len) as u8);
    } else {
        chlist1 = chlist_5g;
        chlist1_len = ((chlist_5g_len) as u8);
        chlist2 = chlist_6g;
        chlist2_len = ((chlist_6g_len) as u8);
    }
    (*(scc_num)) = (0 as u32);
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    i = (0 as u32);
    '__kf_loop_1: while (((((((4 as i32)) as u32)) > (i))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0)) {
        if wlan_reg_is_6ghz_chan_freq(((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq) as u16)) {
            if (((((*(scc_num))) < (size_of_scc))) && ((!(is_preset_in_chlist(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq, ((scc_freqs) as *const u32), (*(scc_num))))))) {
                (*(scc_freqs).wrapping_offset(({ let __lp = (scc_num) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq;
            }
        }
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    i = (0 as u32);
    '__kf_loop_2: while (((((((4 as i32)) as u32)) > (i))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0)) {
        if wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq) {
            if (((((*(scc_num))) < (size_of_scc))) && ((!(is_preset_in_chlist(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq, ((scc_freqs) as *const u32), (*(scc_num))))))) {
                (*(scc_freqs).wrapping_offset(({ let __lp = (scc_num) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq;
            }
        }
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if (((((policy_mgr_is_hw_sbs_capable(psoc)) as i32)) != 0) && ((((((*(scc_num))) == ((((1 as i32)) as u32)))) || ((((((*(scc_num))) == ((((2 as i32)) as u32)))) && ((!(policy_mgr_are_sbs_chan(psoc, (*(scc_freqs).wrapping_offset(((0 as i32)) as isize)), (*(scc_freqs).wrapping_offset(((1 as i32)) as isize))))))))))) {
        get_sbs_chlist(psoc, sbs_freqs, sbs_num, (*(scc_freqs).wrapping_offset(((0 as i32)) as isize)), chlist1, ((chlist1_len) as u32), chlist2, ((chlist2_len) as u32));
    } else {
        (*(sbs_num)) = (0 as u32);
    }
    get_rest_chlist(rest_freqs, rest_num, scc_freqs, (*(scc_num)), sbs_freqs, (*(sbs_num)), chlist1, ((chlist1_len) as u32), chlist2, ((chlist2_len) as u32));
}

// source line 2504
unsafe extern "C" fn add_sbs_chlist_to_pcl(mut psoc: *mut wlan_objmgr_psoc, mut pcl_freqs: *mut u32, mut pcl_weights: *mut u8, mut pcl_sz: u32, mut index: *mut u32, mut skip_6gh_channel: bool, mut chlist_5: *const u32, mut chlist_len_5: u8, mut chlist_6: *const u32, mut chlist_len_6: u8, mut order: u32, mut high_5_band_scc_present: *mut bool, mut low_5_band_scc_present: *mut bool) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut sbs_cut_off_freq: u32 = 0 as u32;
    let mut scc_freq: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut conn_index: u32 = (0 as u32);
    let mut cl: *mut policy_mgr_conc_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_conc_connection_info);
    if (!(policy_mgr_is_hw_sbs_capable(psoc))) {
        return;
    }
    sbs_cut_off_freq = policy_mgr_get_sbs_cut_off_freq(psoc);
    if (!((sbs_cut_off_freq) != 0)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cut off freq\0".as_ptr()) as *const u8), ((b"add_sbs_chlist_to_pcl\0".as_ptr()) as *const u8));
        return;
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"add_sbs_chlist_to_pcl\0".as_ptr()) as *const u8));
        return;
    }
    if ((order) == ((((5 as i32)) as u32))) {
        qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        cl = (((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info);
        '__kf_loop_1: while (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
            if (((!(wlan_reg_is_24ghz_ch_freq(((*(cl).wrapping_offset((conn_index) as isize))).freq)))) && (((((*(cl).wrapping_offset((conn_index) as isize))).freq) < (sbs_cut_off_freq)))) {
                (*(pcl_freqs).wrapping_offset(((*(index))) as isize)) = ((*(cl).wrapping_offset((conn_index) as isize))).freq;
                scc_freq = ((*(cl).wrapping_offset((conn_index) as isize))).freq;
                (*(pcl_weights).wrapping_offset(((*(index))) as isize)) = (((255 as i32)) as u8);
                { let __lp = (index) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                (*(low_5_band_scc_present)) = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
            { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
        }
        qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) < (((chlist_len_5) as u32)))) && ((((*(index))) < (pcl_sz))))) { break '__kf_loop_2; }
                if (((*(chlist_5).wrapping_offset((i) as isize))) > (sbs_cut_off_freq)) {
                    return;
                }
                if ((scc_freq) == ((*(chlist_5).wrapping_offset((i) as isize)))) {
                    continue '__kf_loop_2;
                }
                (*(pcl_freqs).wrapping_offset(((*(index))) as isize)) = (*(chlist_5).wrapping_offset((i) as isize));
                (*(pcl_weights).wrapping_offset(((*(index))) as isize)) = (((235 as i32)) as u8);
                { let __lp = (index) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
        {
            i = (0 as u32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) < (((chlist_len_6) as u32)))) && ((((*(index))) < (pcl_sz))))) && ((!(skip_6gh_channel))))) { break '__kf_loop_3; }
                if (((*(chlist_6).wrapping_offset((i) as isize))) > (sbs_cut_off_freq)) {
                    return;
                }
                if ((scc_freq) == ((*(chlist_6).wrapping_offset((i) as isize)))) {
                    continue '__kf_loop_3;
                }
                (*(pcl_freqs).wrapping_offset(((*(index))) as isize)) = (*(chlist_6).wrapping_offset((i) as isize));
                (*(pcl_weights).wrapping_offset(((*(index))) as isize)) = (((235 as i32)) as u8);
                { let __lp = (index) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
    } else {
        if ((((order) == ((((6 as i32)) as u32)))) || (((order) == ((((7 as i32)) as u32))))) {
            qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
            cl = (((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info);
            '__kf_loop_4: while (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                if (((!(wlan_reg_is_24ghz_ch_freq(((*(cl).wrapping_offset((conn_index) as isize))).freq)))) && (((((*(cl).wrapping_offset((conn_index) as isize))).freq) > (sbs_cut_off_freq)))) {
                    (*(pcl_freqs).wrapping_offset(((*(index))) as isize)) = ((*(cl).wrapping_offset((conn_index) as isize))).freq;
                    scc_freq = ((*(cl).wrapping_offset((conn_index) as isize))).freq;
                    (*(pcl_weights).wrapping_offset(((*(index))) as isize)) = (((255 as i32)) as u8);
                    { let __lp = (index) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    (*(high_5_band_scc_present)) = ((1 as i32)) != 0;
                    break '__kf_loop_4;
                }
                { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
            }
            qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
            {
                i = (0 as u32);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) < (((chlist_len_5) as u32)))) && ((((*(index))) < (pcl_sz))))) { break '__kf_loop_5; }
                    if (((*(chlist_5).wrapping_offset((i) as isize))) < (sbs_cut_off_freq)) {
                        continue '__kf_loop_5;
                    }
                    if ((scc_freq) == ((*(chlist_5).wrapping_offset((i) as isize)))) {
                        continue '__kf_loop_5;
                    }
                    (*(pcl_freqs).wrapping_offset(((*(index))) as isize)) = (*(chlist_5).wrapping_offset((i) as isize));
                    (*(pcl_weights).wrapping_offset(((*(index))) as isize)) = (((235 as i32)) as u8);
                    { let __lp = (index) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
            }
            {
                i = (0 as u32);
                let mut __kf_first_6: bool = true;
                '__kf_loop_6: loop {
                    if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) < (((chlist_len_6) as u32)))) && ((((*(index))) < (pcl_sz))))) && ((!(skip_6gh_channel))))) { break '__kf_loop_6; }
                    if (((*(chlist_6).wrapping_offset((i) as isize))) < (sbs_cut_off_freq)) {
                        return;
                    }
                    if ((scc_freq) == ((*(chlist_6).wrapping_offset((i) as isize)))) {
                        continue '__kf_loop_6;
                    }
                    (*(pcl_freqs).wrapping_offset(((*(index))) as isize)) = (*(chlist_6).wrapping_offset((i) as isize));
                    (*(pcl_weights).wrapping_offset(((*(index))) as isize)) = (((235 as i32)) as u8);
                    { let __lp = (index) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
            }
            if ((order) == ((((7 as i32)) as u32))) {
                conn_index = (0 as u32);
                qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                cl = (((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info);
                '__kf_loop_7: while (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                    if (((!(wlan_reg_is_24ghz_ch_freq(((*(cl).wrapping_offset((conn_index) as isize))).freq)))) && (((((*(cl).wrapping_offset((conn_index) as isize))).freq) < (sbs_cut_off_freq)))) {
                        (*(pcl_freqs).wrapping_offset(((*(index))) as isize)) = ((*(cl).wrapping_offset((conn_index) as isize))).freq;
                        (*(pcl_weights).wrapping_offset(((*(index))) as isize)) = (((215 as i32)) as u8);
                        { let __lp = (index) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        break '__kf_loop_7;
                    }
                    { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
                }
                qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
            }
        } else {
            if ((order) == ((((8 as i32)) as u32))) {
                qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                cl = (((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info);
                '__kf_loop_8: while (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                    if (((!(wlan_reg_is_24ghz_ch_freq(((*(cl).wrapping_offset((conn_index) as isize))).freq)))) && (((((*(cl).wrapping_offset((conn_index) as isize))).freq) < (sbs_cut_off_freq)))) {
                        (*(pcl_freqs).wrapping_offset(((*(index))) as isize)) = ((*(cl).wrapping_offset((conn_index) as isize))).freq;
                        (*(pcl_weights).wrapping_offset(((*(index))) as isize)) = (((255 as i32)) as u8);
                        { let __lp = (index) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        (*(low_5_band_scc_present)) = ((1 as i32)) != 0;
                        break '__kf_loop_8;
                    }
                    { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
                }
                qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
            } else {
                if ((order) == ((((9 as i32)) as u32))) {
                    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                    cl = (((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info);
                    '__kf_loop_9: while (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                        if (((!(wlan_reg_is_24ghz_ch_freq(((*(cl).wrapping_offset((conn_index) as isize))).freq)))) && (((((*(cl).wrapping_offset((conn_index) as isize))).freq) > (sbs_cut_off_freq)))) {
                            (*(pcl_freqs).wrapping_offset(((*(index))) as isize)) = ((*(cl).wrapping_offset((conn_index) as isize))).freq;
                            (*(pcl_weights).wrapping_offset(((*(index))) as isize)) = (((255 as i32)) as u8);
                            { let __lp = (index) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            (*(high_5_band_scc_present)) = ((1 as i32)) != 0;
                            break '__kf_loop_9;
                        }
                        { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
                    }
                    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                } else {
                    if ((order) == ((((10 as i32)) as u32))) {
                        qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                        cl = (((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info);
                        '__kf_loop_10: while (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                            if (((!(wlan_reg_is_24ghz_ch_freq(((*(cl).wrapping_offset((conn_index) as isize))).freq)))) && (((((*(cl).wrapping_offset((conn_index) as isize))).freq) < (sbs_cut_off_freq)))) {
                                (*(pcl_freqs).wrapping_offset(((*(index))) as isize)) = ((*(cl).wrapping_offset((conn_index) as isize))).freq;
                                (*(pcl_weights).wrapping_offset(((*(index))) as isize)) = (((255 as i32)) as u8);
                                { let __lp = (index) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                (*(low_5_band_scc_present)) = ((1 as i32)) != 0;
                                break '__kf_loop_10;
                            }
                            { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
                        }
                        {
                            i = (0 as u32);
                            let mut __kf_first_11: bool = true;
                            '__kf_loop_11: loop {
                                if __kf_first_11 { __kf_first_11 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) < (((chlist_len_5) as u32)))) && ((((*(index))) < (pcl_sz))))) { break '__kf_loop_11; }
                                if (((*(chlist_5).wrapping_offset((i) as isize))) < (sbs_cut_off_freq)) {
                                    continue '__kf_loop_11;
                                }
                                conn_index = (0 as u32);
                                '__kf_loop_12: while (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                                    if ((((*(cl).wrapping_offset((conn_index) as isize))).freq) == ((*(chlist_5).wrapping_offset((i) as isize)))) {
                                        break '__kf_loop_12;
                                    }
                                    { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
                                }
                                if (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                                    continue '__kf_loop_11;
                                }
                                (*(pcl_freqs).wrapping_offset(((*(index))) as isize)) = (*(chlist_5).wrapping_offset((i) as isize));
                                (*(pcl_weights).wrapping_offset(((*(index))) as isize)) = (((235 as i32)) as u8);
                                { let __lp = (index) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            }
                        }
                        {
                            i = (0 as u32);
                            let mut __kf_first_13: bool = true;
                            '__kf_loop_13: loop {
                                if __kf_first_13 { __kf_first_13 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((((i) < (((chlist_len_6) as u32)))) && ((((*(index))) < (pcl_sz))))) && ((!(skip_6gh_channel))))) { break '__kf_loop_13; }
                                if (((*(chlist_6).wrapping_offset((i) as isize))) < (sbs_cut_off_freq)) {
                                    return;
                                }
                                conn_index = (0 as u32);
                                '__kf_loop_14: while (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                                    if ((((*(cl).wrapping_offset((conn_index) as isize))).freq) == ((*(chlist_6).wrapping_offset((i) as isize)))) {
                                        break '__kf_loop_14;
                                    }
                                    { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
                                }
                                if (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                                    continue '__kf_loop_13;
                                }
                                (*(pcl_freqs).wrapping_offset(((*(index))) as isize)) = (*(chlist_6).wrapping_offset((i) as isize));
                                (*(pcl_weights).wrapping_offset(((*(index))) as isize)) = (((235 as i32)) as u8);
                                { let __lp = (index) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            }
                        }
                        qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                    } else {
                        if ((order) == ((((11 as i32)) as u32))) {
                            qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                            cl = (((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info);
                            '__kf_loop_15: while (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                                if (((!(wlan_reg_is_24ghz_ch_freq(((*(cl).wrapping_offset((conn_index) as isize))).freq)))) && (((((*(cl).wrapping_offset((conn_index) as isize))).freq) > (sbs_cut_off_freq)))) {
                                    (*(pcl_freqs).wrapping_offset(((*(index))) as isize)) = ((*(cl).wrapping_offset((conn_index) as isize))).freq;
                                    (*(pcl_weights).wrapping_offset(((*(index))) as isize)) = (((255 as i32)) as u8);
                                    { let __lp = (index) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                    (*(high_5_band_scc_present)) = ((1 as i32)) != 0;
                                    break '__kf_loop_15;
                                }
                                { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
                            }
                            {
                                i = (0 as u32);
                                let mut __kf_first_16: bool = true;
                                '__kf_loop_16: loop {
                                    if __kf_first_16 { __kf_first_16 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((((i) < (((chlist_len_5) as u32)))) && ((((*(index))) < (pcl_sz))))) { break '__kf_loop_16; }
                                    if (((*(chlist_5).wrapping_offset((i) as isize))) > (sbs_cut_off_freq)) {
                                        continue '__kf_loop_16;
                                    }
                                    conn_index = (0 as u32);
                                    '__kf_loop_17: while (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                                        if ((((*(cl).wrapping_offset((conn_index) as isize))).freq) == ((*(chlist_5).wrapping_offset((i) as isize)))) {
                                            break '__kf_loop_17;
                                        }
                                        { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
                                    }
                                    if (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                                        continue '__kf_loop_16;
                                    }
                                    (*(pcl_freqs).wrapping_offset(((*(index))) as isize)) = (*(chlist_5).wrapping_offset((i) as isize));
                                    (*(pcl_weights).wrapping_offset(((*(index))) as isize)) = (((235 as i32)) as u8);
                                    { let __lp = (index) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                }
                            }
                            qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                        } else {
                            __qdf_trace_noop((((79 as i32)) as u32), ((b"invalid order %d\0".as_ptr()) as *const u8), order);
                            return;
                        }
                    }
                }
            }
        }
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"new pcl index %d\0".as_ptr()) as *const u8), (*(index)));
}

// source line 2789
unsafe extern "C" fn add_chlist_to_pcl(mut pdev: *mut wlan_objmgr_pdev, mut pcl_freqs: *mut u32, mut pcl_weights: *mut u8, mut pcl_sz: u32, mut index: *mut u32, mut weight: u32, mut chlist: *const u32, mut chlist_len: u8, mut skip_6gh_channel: bool) {
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) < (((chlist_len) as u32)))) && ((((*(index))) < (pcl_sz))))) { break '__kf_loop_1; }
            if (((((skip_6gh_channel) as i32)) != 0) && ((((wlan_reg_is_6ghz_chan_freq((((*(chlist).wrapping_offset((i) as isize))) as u16))) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            (*(pcl_freqs).wrapping_offset(((*(index))) as isize)) = (*(chlist).wrapping_offset((i) as isize));
            (*(pcl_weights).wrapping_offset(((*(index))) as isize)) = ((weight) as u8);
            { let __lp = (index) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"Add chlist len %d index %d\0".as_ptr()) as *const u8), ((chlist_len) as i32), (*(index)));
}

// source line 2830
unsafe extern "C" fn policy_mgr_get_connection_channels(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut order: u32, mut skip_dfs_channel: bool, mut group_id: u32, mut pcl_freqs: *mut u32, mut pcl_weights: *mut u8, mut pcl_sz: u32, mut index: *mut u32) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut conn_index: u32 = (0 as u32);
    let mut weight1: u32 = 0 as u32;
    let mut weight2: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut cl: *mut policy_mgr_conc_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_conc_connection_info);
    let mut add_6ghz: bool = ((1 as i32)) != 0;
    let mut idx: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_connection_channels\0".as_ptr()) as *const u8));
        return status;
    }
    if (((((((!(!(pcl_freqs).is_null()))) || ((!(!(pcl_weights).is_null()))))) || ((!(!(index).is_null()))))) || ((!((pcl_sz) != 0)))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: list or index is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_connection_channels\0".as_ptr()) as *const u8));
        status = (((4 as i32)) as u32);
        return status;
    }
    idx = (*(index));
    if ((group_id) == ((0 as u32))) {
        weight1 = (((255 as i32)) as u32);
        weight2 = (((235 as i32)) as u32);
    } else {
        if ((group_id) == ((((1 as i32)) as u32))) {
            weight1 = (((235 as i32)) as u32);
            weight2 = (((215 as i32)) as u32);
        } else {
            weight1 = (((215 as i32)) as u32);
            weight2 = (((195 as i32)) as u32);
        }
    }
    if (!(policy_mgr_is_6ghz_conc_mode_supported(psoc, mode))) {
        add_6ghz = ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    cl = (((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info);
    if (((0 as u32)) == (order)) {
        '__kf_loop_1: while (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
            let mut is_6ghz_ch: bool = wlan_reg_is_6ghz_chan_freq(((((*(cl).wrapping_offset((conn_index) as isize))).freq) as u16));
            if (((((skip_dfs_channel) as i32)) != 0) && ((((wlan_reg_is_dfs_for_freq((*(pm_ctx)).pdev, ((*(cl).wrapping_offset((conn_index) as isize))).freq)) as i32)) != 0)) {
                { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
            } else {
                if ((((idx) < (pcl_sz))) && ((((!(is_6ghz_ch))) || ((((add_6ghz) as i32)) != 0)))) {
                    (*(pcl_freqs).wrapping_offset((idx) as isize)) = ((*(cl).wrapping_offset(({ let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }) as isize))).freq;
                    (*(pcl_weights).wrapping_offset((idx) as isize)) = ((weight1) as u8);
                    { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
                } else {
                    { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
                }
            }
        }
    } else {
        if (((((1 as i32)) as u32)) == (order)) {
            '__kf_loop_2: while (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                if (((((wlan_reg_is_24ghz_ch_freq(((*(cl).wrapping_offset((conn_index) as isize))).freq)) as i32)) != 0) && (((idx) < (pcl_sz)))) {
                    (*(pcl_freqs).wrapping_offset((idx) as isize)) = ((*(cl).wrapping_offset(({ let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }) as isize))).freq;
                    (*(pcl_weights).wrapping_offset((idx) as isize)) = ((weight1) as u8);
                    { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
                } else {
                    { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
                }
            }
            conn_index = (0 as u32);
            '__kf_loop_3: while (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                if (((((skip_dfs_channel) as i32)) != 0) && ((((wlan_reg_is_dfs_for_freq((*(pm_ctx)).pdev, ((*(cl).wrapping_offset((conn_index) as isize))).freq)) as i32)) != 0)) {
                    { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
                } else {
                    if (((((wlan_reg_is_5ghz_ch_freq(((*(cl).wrapping_offset((conn_index) as isize))).freq)) as i32)) != 0) && (((idx) < (pcl_sz)))) {
                        (*(pcl_freqs).wrapping_offset((idx) as isize)) = ((*(cl).wrapping_offset(({ let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }) as isize))).freq;
                        (*(pcl_weights).wrapping_offset((idx) as isize)) = ((weight2) as u8);
                        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
                    } else {
                        { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
                    }
                }
            }
            conn_index = (0 as u32);
            '__kf_loop_4: while (((((add_6ghz) as i32)) != 0) && ((((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)))) {
                let mut is_6ghz_ch: bool = wlan_reg_is_6ghz_chan_freq(((((*(cl).wrapping_offset((conn_index) as isize))).freq) as u16));
                if (((((is_6ghz_ch) as i32)) != 0) && (((idx) < (pcl_sz)))) {
                    (*(pcl_freqs).wrapping_offset((idx) as isize)) = ((*(cl).wrapping_offset(({ let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }) as isize))).freq;
                    (*(pcl_weights).wrapping_offset((idx) as isize)) = ((weight2) as u8);
                    { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
                } else {
                    { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
                }
            }
        } else {
            if (((((2 as i32)) as u32)) == (order)) {
                '__kf_loop_5: while (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                    if (((((skip_dfs_channel) as i32)) != 0) && ((((wlan_reg_is_dfs_for_freq((*(pm_ctx)).pdev, ((*(cl).wrapping_offset((conn_index) as isize))).freq)) as i32)) != 0)) {
                        { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
                    } else {
                        if (((((wlan_reg_is_5ghz_ch_freq(((*(cl).wrapping_offset((conn_index) as isize))).freq)) as i32)) != 0) && (((idx) < (pcl_sz)))) {
                            (*(pcl_freqs).wrapping_offset((idx) as isize)) = ((*(cl).wrapping_offset(({ let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }) as isize))).freq;
                            (*(pcl_weights).wrapping_offset((idx) as isize)) = ((weight1) as u8);
                            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
                        } else {
                            { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
                        }
                    }
                }
                conn_index = (0 as u32);
                '__kf_loop_6: while (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                    if (((((wlan_reg_is_24ghz_ch_freq(((*(cl).wrapping_offset((conn_index) as isize))).freq)) as i32)) != 0) && (((idx) < (pcl_sz)))) {
                        (*(pcl_freqs).wrapping_offset((idx) as isize)) = ((*(cl).wrapping_offset(({ let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }) as isize))).freq;
                        (*(pcl_weights).wrapping_offset((idx) as isize)) = ((weight2) as u8);
                        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
                    } else {
                        { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
                    }
                }
                conn_index = (0 as u32);
                '__kf_loop_7: while (((((add_6ghz) as i32)) != 0) && ((((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)))) {
                    let mut is_6ghz_ch: bool = wlan_reg_is_6ghz_chan_freq(((((*(cl).wrapping_offset((conn_index) as isize))).freq) as u16));
                    if (((((is_6ghz_ch) as i32)) != 0) && (((idx) < (pcl_sz)))) {
                        (*(pcl_freqs).wrapping_offset((idx) as isize)) = ((*(cl).wrapping_offset(({ let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }) as isize))).freq;
                        (*(pcl_weights).wrapping_offset((idx) as isize)) = ((weight2) as u8);
                        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
                    } else {
                        { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
                    }
                }
            } else {
                if ((order) == ((((3 as i32)) as u32))) {
                    '__kf_loop_8: while (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                        if (((((wlan_reg_is_24ghz_ch_freq(((*(cl).wrapping_offset((conn_index) as isize))).freq)) as i32)) != 0) && (((idx) < (pcl_sz)))) {
                            (*(pcl_freqs).wrapping_offset((idx) as isize)) = ((*(cl).wrapping_offset(({ let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }) as isize))).freq;
                            (*(pcl_weights).wrapping_offset((idx) as isize)) = ((weight1) as u8);
                            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
                        } else {
                            { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
                        }
                    }
                } else {
                    if ((order) == ((((4 as i32)) as u32))) {
                        '__kf_loop_9: while (((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                            if (((((skip_dfs_channel) as i32)) != 0) && ((((wlan_reg_is_dfs_for_freq((*(pm_ctx)).pdev, ((*(cl).wrapping_offset((conn_index) as isize))).freq)) as i32)) != 0)) {
                                { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
                            } else {
                                if (((((wlan_reg_is_5ghz_ch_freq(((*(cl).wrapping_offset((conn_index) as isize))).freq)) as i32)) != 0) && (((idx) < (pcl_sz)))) {
                                    (*(pcl_freqs).wrapping_offset((idx) as isize)) = ((*(cl).wrapping_offset(({ let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }) as isize))).freq;
                                    (*(pcl_weights).wrapping_offset((idx) as isize)) = ((weight1) as u8);
                                    { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
                                } else {
                                    { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
                                }
                            }
                        }
                        conn_index = (0 as u32);
                        '__kf_loop_10: while (((((add_6ghz) as i32)) != 0) && ((((((((4 as i32)) as u32)) > (conn_index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)))) {
                            let mut is_6ghz_ch: bool = wlan_reg_is_6ghz_chan_freq(((((*(cl).wrapping_offset((conn_index) as isize))).freq) as u16));
                            if (((((is_6ghz_ch) as i32)) != 0) && (((idx) < (pcl_sz)))) {
                                (*(pcl_freqs).wrapping_offset((idx) as isize)) = ((*(cl).wrapping_offset(({ let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }) as isize))).freq;
                                (*(pcl_weights).wrapping_offset((idx) as isize)) = ((weight1) as u8);
                                { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
                            } else {
                                { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old };
                            }
                        }
                    } else {
                        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unknown order %d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_connection_channels\0".as_ptr()) as *const u8), order);
                        status = (((16 as i32)) as u32);
                    }
                }
            }
        }
    }
    (*(index)) = idx;
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return status;
}

// source line 3054
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_weight_of_disabled_inactive_channels_to_zero(mut psoc: *mut wlan_objmgr_psoc, mut pcl_channels: *mut u32, mut len: *mut u32, mut weight_list: *mut u8, mut weight_len: u32) {
    let mut i: u8 = 0 as u8;
    let mut orig_channel_count: u32 = (0 as u32);
    let mut channel_state: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_set_weight_of_disabled_inactive_channels_to_zero\0".as_ptr()) as *const u8));
        return;
    }
    if !(len).is_null() {
        orig_channel_count = (if (((*(len))) < ((((102 as i32)) as u32))) { (*(len)) } else { (((102 as i32)) as u32) });
    } else {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid number of channel length\0".as_ptr()) as *const u8), ((b"policy_mgr_set_weight_of_disabled_inactive_channels_to_zero\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"Set weight of disabled, inactive channels to 0\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (orig_channel_count))) { break '__kf_loop_1; }
            if (((((wlan_reg_is_6ghz_chan_freq((((*(pcl_channels).wrapping_offset((i) as isize))) as u16))) as i32)) != 0) && ((!(wlan_reg_is_6ghz_band_set((*(pm_ctx)).pdev))))) {
                (*(weight_list).wrapping_offset((i) as isize)) = (0 as u8);
            } else {
                channel_state = wlan_reg_get_channel_state_for_pwrmode((*(pm_ctx)).pdev, (*(pcl_channels).wrapping_offset((i) as isize)), (0 as i32));
                if ((((channel_state) == ((0 as u32)))) || (((channel_state) == ((((4 as i32)) as u32))))) {
                    (*(weight_list).wrapping_offset((i) as isize)) = (0 as u8);
                }
            }
        }
    }
    return;
}

// source line 3095
unsafe extern "C" fn is_freq_present_in_pcl(mut idx: u32, mut pcl_freqs: *mut u32, mut chanlist_freq: u32) -> bool {
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (idx))) { break '__kf_loop_1; }
            if (((*(pcl_freqs).wrapping_offset((i) as isize))) == (chanlist_freq)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 3125
unsafe extern "C" fn policy_mgr_add_5g_to_pcl(mut psoc: *mut wlan_objmgr_psoc, mut pcl_freqs: *mut u32, mut pcl_weights: *mut u8, mut pcl_sz: u32, mut index: *mut u32, mut group_id: u32, mut chlist_5g: *const u32, mut chlist_5g_len: u8, mut chlist_6g: *const u32, mut chlist_6g_len: u8) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut weight1: u32 = 0 as u32;
    let mut weight2: u32 = 0 as u32;
    let mut chlist1: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    let mut chlist1_len: u8 = 0 as u8;
    let mut list_len: u8 = (0 as u8);
    let mut chlist2: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    let mut chlist2_len: u8 = 0 as u8;
    let mut i: u32 = 0 as u32;
    let mut len: u32 = (0 as u32);
    let mut idx: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_add_5g_to_pcl\0".as_ptr()) as *const u8));
        return;
    }
    idx = (*(index));
    if ((group_id) == ((0 as u32))) {
        weight1 = (((255 as i32)) as u32);
        weight2 = (((235 as i32)) as u32);
    } else {
        if ((group_id) == ((((1 as i32)) as u32))) {
            weight1 = (((235 as i32)) as u32);
            weight2 = (((215 as i32)) as u32);
        } else {
            weight1 = (((215 as i32)) as u32);
            weight2 = (((195 as i32)) as u32);
        }
    }
    if ((((*(pm_ctx)).cfg).pcl_band_priority) == ((((1 as i32)) as u32))) {
        chlist1 = chlist_6g;
        chlist1_len = chlist_6g_len;
        chlist2 = chlist_5g;
        chlist2_len = chlist_5g_len;
    } else {
        chlist1 = chlist_5g;
        chlist1_len = chlist_5g_len;
        chlist2 = chlist_6g;
        chlist2_len = chlist_6g_len;
    }
    if ((((((chlist1_len) as u32)).wrapping_add(idx))) > (pcl_sz)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no enough weight len %d chlist1_len %d %d\0".as_ptr()) as *const u8), ((b"policy_mgr_add_5g_to_pcl\0".as_ptr()) as *const u8), pcl_sz, ((chlist1_len) as i32), idx);
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((chlist1_len) as u32)))) { break '__kf_loop_1; }
            if is_freq_present_in_pcl(idx, pcl_freqs, (*(chlist1).wrapping_offset((i) as isize))) {
                continue '__kf_loop_1;
            }
            (*(pcl_freqs).wrapping_offset((idx) as isize)) = (*(chlist1).wrapping_offset((i) as isize));
            (*(pcl_weights).wrapping_offset((idx) as isize)) = ((weight1) as u8);
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
            { let __old = list_len; let __nv = (__old).wrapping_add(1); list_len = __nv; __old };
        }
    }
    { let __old = len; let __nv = __old.wrapping_add(((list_len) as u32)); len = __nv; __nv };
    if ((((((chlist2_len) as u32)).wrapping_add(idx))) > (pcl_sz)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no enough weight len chlist2_len %d %d %d\0".as_ptr()) as *const u8), ((b"policy_mgr_add_5g_to_pcl\0".as_ptr()) as *const u8), pcl_sz, ((chlist2_len) as i32), idx);
        return;
    }
    list_len = (0 as u8);
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((chlist2_len) as u32)))) { break '__kf_loop_2; }
            if is_freq_present_in_pcl(idx, pcl_freqs, (*(chlist2).wrapping_offset((i) as isize))) {
                continue '__kf_loop_2;
            }
            (*(pcl_freqs).wrapping_offset((idx) as isize)) = (*(chlist2).wrapping_offset((i) as isize));
            (*(pcl_weights).wrapping_offset((idx) as isize)) = ((weight2) as u8);
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
            { let __old = list_len; let __nv = (__old).wrapping_add(1); list_len = __nv; __old };
        }
    }
    { let __old = len; let __nv = __old.wrapping_add(((list_len) as u32)); len = __nv; __nv };
    (*(index)) = idx;
    __qdf_trace_noop((((79 as i32)) as u32), ((b"Add 5g chlist len %d 6g chlist len %d len %d index %d order %d\0".as_ptr()) as *const u8), ((chlist_5g_len) as i32), ((chlist_6g_len) as i32), len, idx, ((*(pm_ctx)).cfg).pcl_band_priority);
}

// source line 3222
unsafe extern "C" fn policy_mgr_add_24g_to_pcl(mut pcl_freqs: *mut u32, mut pcl_weights: *mut u8, mut pcl_sz: u32, mut index: *mut u32, mut weight: u32, mut chlist_24g: *const u32, mut chlist_24g_len: u8) {
    let mut num_to_add: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    if (((((*(index))) >= ((((102 as i32)) as u32)))) || ((((*(index))) >= (pcl_sz)))) {
        return;
    }
    num_to_add = (((if (((((*(index))).wrapping_add(((chlist_24g_len) as u32)))) < (pcl_sz)) { (((*(index))).wrapping_add(((chlist_24g_len) as u32))) } else { pcl_sz })).wrapping_sub((*(index))));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_to_add))) { break '__kf_loop_1; }
            if ((((((i).wrapping_add((*(index))))) >= ((((102 as i32)) as u32)))) || (((((i).wrapping_add((*(index))))) >= (pcl_sz)))) {
                break '__kf_loop_1;
            }
            (*(pcl_weights).wrapping_offset((((i).wrapping_add((*(index))))) as isize)) = ((weight) as u8);
            (*(pcl_freqs).wrapping_offset((((i).wrapping_add((*(index))))) as isize)) = (*(chlist_24g).wrapping_offset((i) as isize));
        }
    }
    { let __lp = (index) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(i); *__lp = __nv; __nv };
    __qdf_trace_noop((((79 as i32)) as u32), ((b"Add 24g chlist len %d len %d index %d\0".as_ptr()) as *const u8), ((chlist_24g_len) as i32), num_to_add, (*(index)));
}

// source line 3244
unsafe extern "C" fn policy_mgr_2ghz_connection_present(mut pm_ctx: *mut policy_mgr_psoc_priv_obj) -> bool {
    let mut is_2ghz_present: bool = ((0 as i32)) != 0;
    let mut conn_index: u32 = 0 as u32;
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0) && ((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq)) as i32)) != 0)) {
                is_2ghz_present = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return is_2ghz_present;
}

// source line 3281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_channel_list(mut psoc: *mut wlan_objmgr_psoc, mut pcl: u32, mut mode: u32, mut pcl_channels: *mut u32, mut pcl_weights: *mut u8, mut pcl_sz: u32, mut len: *mut u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut num_channels: u32 = 0 as u32;
    let mut chan_index_24: u32 = 0 as u32;
    let mut chan_index_5: u32 = 0 as u32;
    let mut chan_index_6: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut skip_6ghz_channel: bool = false;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut channel_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut channel_list_24: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut channel_list_5: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut sbs_freqs: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut channel_list_6: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut scc_freqs: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut rest_freqs: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut sbs_num: u32 = 0 as u32;
    let mut scc_num: u32 = 0 as u32;
    let mut rest_num: u32 = 0 as u32;
    let mut high_5_band_scc_present: bool = false;
    let mut low_5_band_scc_present: bool = false;
    '__lbl_end: {
        status = (((16 as i32)) as u32);
        num_channels = (0 as u32);
        chan_index_24 = (0 as u32);
        chan_index_5 = (0 as u32);
        chan_index_6 = (0 as u32);
        i = (0 as u32);
        skip_6ghz_channel = ((0 as i32)) != 0;
        high_5_band_scc_present = ((0 as i32)) != 0;
        low_5_band_scc_present = ((0 as i32)) != 0;
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_channel_list\0".as_ptr()) as *const u8));
            return status;
        }
        if (((!(!(pcl_channels).is_null()))) || ((!(!(len).is_null())))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pcl_channels or len is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_channel_list\0".as_ptr()) as *const u8));
            return status;
        }
        (*(len)) = (0 as u32);
        if (((((51 as i32)) as u32)) == (pcl)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pcl is invalid\0".as_ptr()) as *const u8), ((b"policy_mgr_get_channel_list\0".as_ptr()) as *const u8));
            return status;
        }
        if (((0 as u32)) == (pcl)) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"pcl is 0\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        channel_list = ((__qdf_mem_malloc((408 as u64), ((b"policy_mgr_get_channel_list\0".as_ptr()) as *const u8), (((3324 as i32)) as u32))) as *mut u32);
        channel_list_24 = ((__qdf_mem_malloc((408 as u64), ((b"policy_mgr_get_channel_list\0".as_ptr()) as *const u8), (((3325 as i32)) as u32))) as *mut u32);
        channel_list_5 = ((__qdf_mem_malloc((408 as u64), ((b"policy_mgr_get_channel_list\0".as_ptr()) as *const u8), (((3326 as i32)) as u32))) as *mut u32);
        sbs_freqs = ((__qdf_mem_malloc((408 as u64), ((b"policy_mgr_get_channel_list\0".as_ptr()) as *const u8), (((3327 as i32)) as u32))) as *mut u32);
        channel_list_6 = ((__qdf_mem_malloc((408 as u64), ((b"policy_mgr_get_channel_list\0".as_ptr()) as *const u8), (((3328 as i32)) as u32))) as *mut u32);
        rest_freqs = ((__qdf_mem_malloc((408 as u64), ((b"policy_mgr_get_channel_list\0".as_ptr()) as *const u8), (((3329 as i32)) as u32))) as *mut u32);
        scc_freqs = ((__qdf_mem_malloc((16 as u64), ((b"policy_mgr_get_channel_list\0".as_ptr()) as *const u8), (((3331 as i32)) as u32))) as *mut u32);
        if (((((((((((((!(!(channel_list).is_null()))) || ((!(!(channel_list_24).is_null()))))) || ((!(!(channel_list_5).is_null()))))) || ((!(!(sbs_freqs).is_null()))))) || ((!(!(channel_list_6).is_null()))))) || ((!(!(rest_freqs).is_null()))))) || ((!(!(scc_freqs).is_null())))) {
            status = (((2 as i32)) as u32);
            break '__lbl_end;
        }
        status = policy_mgr_get_valid_chans(psoc, channel_list, (((&raw mut (num_channels))) as *mut u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error in getting valid channels\0".as_ptr()) as *const u8), ((b"policy_mgr_get_channel_list\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        num_channels = (if ((num_channels) < ((((102 as i32)) as u32))) { num_channels } else { (((102 as i32)) as u32) });
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_channels))) { break '__kf_loop_1; }
                if wlan_reg_is_24ghz_ch_freq((*(channel_list).wrapping_offset((i) as isize))) {
                    (*(channel_list_24).wrapping_offset(({ let __old = chan_index_24; let __nv = (__old).wrapping_add(1); chan_index_24 = __nv; __old }) as isize)) = (*(channel_list).wrapping_offset((i) as isize));
                } else {
                    if wlan_reg_is_5ghz_ch_freq((*(channel_list).wrapping_offset((i) as isize))) {
                        (*(channel_list_5).wrapping_offset(({ let __old = chan_index_5; let __nv = (__old).wrapping_add(1); chan_index_5 = __nv; __old }) as isize)) = (*(channel_list).wrapping_offset((i) as isize));
                    } else {
                        if wlan_reg_is_6ghz_chan_freq((((*(channel_list).wrapping_offset((i) as isize))) as u16)) {
                            (*(channel_list_6).wrapping_offset(({ let __old = chan_index_6; let __nv = (__old).wrapping_add(1); chan_index_6 = __nv; __old }) as isize)) = (*(channel_list).wrapping_offset((i) as isize));
                        }
                    }
                }
            }
        }
        if (!(policy_mgr_is_6ghz_conc_mode_supported(psoc, mode))) {
            chan_index_6 = (0 as u32);
            skip_6ghz_channel = ((1 as i32)) != 0;
        }
        sbs_num = (((102 as i32)) as u32);
        scc_num = (((4 as i32)) as u32);
        rest_num = (((102 as i32)) as u32);
        match ((pcl) as i128) {
            1 => '__kf_sw_2: {
                policy_mgr_add_24g_to_pcl(pcl_channels, pcl_weights, pcl_sz, len, (((255 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8));
                status = (0 as u32);
                break '__kf_sw_2;
            },
            2 => '__kf_sw_2: {
                policy_mgr_add_5g_to_pcl(psoc, pcl_channels, pcl_weights, pcl_sz, len, (0 as u32), ((channel_list_5) as *const u32), ((chan_index_5) as u8), ((channel_list_6) as *const u32), ((chan_index_6) as u8));
                status = (0 as u32);
                break '__kf_sw_2;
            },
            3 | 4 => '__kf_sw_2: {
                policy_mgr_get_connection_channels(psoc, mode, (0 as u32), ((0 as i32)) != 0, (0 as u32), pcl_channels, pcl_weights, pcl_sz, len);
                status = (0 as u32);
                break '__kf_sw_2;
            },
            6 | 22 => '__kf_sw_2: {
                policy_mgr_get_connection_channels(psoc, mode, (0 as u32), ((0 as i32)) != 0, (0 as u32), pcl_channels, pcl_weights, pcl_sz, len);
                policy_mgr_add_24g_to_pcl(pcl_channels, pcl_weights, pcl_sz, len, (((235 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8));
                status = (0 as u32);
                break '__kf_sw_2;
            },
            7 | 23 => '__kf_sw_2: {
                policy_mgr_get_connection_channels(psoc, mode, (0 as u32), ((0 as i32)) != 0, (0 as u32), pcl_channels, pcl_weights, pcl_sz, len);
                policy_mgr_add_5g_to_pcl(psoc, pcl_channels, pcl_weights, pcl_sz, len, (((1 as i32)) as u32), ((channel_list_5) as *const u32), ((chan_index_5) as u8), ((channel_list_6) as *const u32), ((chan_index_6) as u8));
                status = (0 as u32);
                break '__kf_sw_2;
            },
            8 | 24 => '__kf_sw_2: {
                policy_mgr_add_24g_to_pcl(pcl_channels, pcl_weights, pcl_sz, len, (((255 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8));
                policy_mgr_get_connection_channels(psoc, mode, (0 as u32), ((0 as i32)) != 0, (((1 as i32)) as u32), pcl_channels, pcl_weights, pcl_sz, len);
                status = (0 as u32);
                break '__kf_sw_2;
            },
            9 | 25 => '__kf_sw_2: {
                policy_mgr_add_5g_to_pcl(psoc, pcl_channels, pcl_weights, pcl_sz, len, (0 as u32), ((channel_list_5) as *const u32), ((chan_index_5) as u8), ((channel_list_6) as *const u32), ((chan_index_6) as u8));
                policy_mgr_get_connection_channels(psoc, mode, (0 as u32), ((0 as i32)) != 0, (((2 as i32)) as u32), pcl_channels, pcl_weights, pcl_sz, len);
                status = (0 as u32);
                break '__kf_sw_2;
            },
            21 => '__kf_sw_2: {
                policy_mgr_get_connection_channels(psoc, mode, (((1 as i32)) as u32), ((0 as i32)) != 0, (0 as u32), pcl_channels, pcl_weights, pcl_sz, len);
                status = (0 as u32);
                break '__kf_sw_2;
            },
            20 => '__kf_sw_2: {
                policy_mgr_get_connection_channels(psoc, mode, (((2 as i32)) as u32), ((0 as i32)) != 0, (0 as u32), pcl_channels, pcl_weights, pcl_sz, len);
                status = (0 as u32);
                break '__kf_sw_2;
            },
            17 => '__kf_sw_2: {
                policy_mgr_get_connection_channels(psoc, mode, (((1 as i32)) as u32), ((0 as i32)) != 0, (0 as u32), pcl_channels, pcl_weights, pcl_sz, len);
                policy_mgr_add_24g_to_pcl(pcl_channels, pcl_weights, pcl_sz, len, (((215 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8));
                status = (0 as u32);
                break '__kf_sw_2;
            },
            18 => '__kf_sw_2: {
                policy_mgr_get_connection_channels(psoc, mode, (((1 as i32)) as u32), ((0 as i32)) != 0, (0 as u32), pcl_channels, pcl_weights, pcl_sz, len);
                policy_mgr_add_5g_to_pcl(psoc, pcl_channels, pcl_weights, pcl_sz, len, (((2 as i32)) as u32), ((channel_list_5) as *const u32), ((chan_index_5) as u8), ((channel_list_6) as *const u32), ((chan_index_6) as u8));
                status = (0 as u32);
                break '__kf_sw_2;
            },
            19 => '__kf_sw_2: {
                policy_mgr_get_connection_channels(psoc, mode, (((3 as i32)) as u32), ((1 as i32)) != 0, (0 as u32), pcl_channels, pcl_weights, pcl_sz, len);
                policy_mgr_add_24g_to_pcl(pcl_channels, pcl_weights, pcl_sz, len, (((215 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8));
                status = (0 as u32);
                break '__kf_sw_2;
            },
            10 => '__kf_sw_2: {
                policy_mgr_get_connection_channels(psoc, mode, (((4 as i32)) as u32), ((0 as i32)) != 0, (0 as u32), pcl_channels, pcl_weights, pcl_sz, len);
                policy_mgr_add_5g_to_pcl(psoc, pcl_channels, pcl_weights, pcl_sz, len, (((1 as i32)) as u32), ((channel_list_5) as *const u32), ((chan_index_5) as u8), ((channel_list_6) as *const u32), ((chan_index_6) as u8));
                status = (0 as u32);
                break '__kf_sw_2;
            },
            11 => '__kf_sw_2: {
                policy_mgr_get_connection_channels(psoc, mode, (((2 as i32)) as u32), ((0 as i32)) != 0, (0 as u32), pcl_channels, pcl_weights, pcl_sz, len);
                policy_mgr_add_24g_to_pcl(pcl_channels, pcl_weights, pcl_sz, len, (((215 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8));
                status = (0 as u32);
                break '__kf_sw_2;
            },
            12 => '__kf_sw_2: {
                policy_mgr_get_connection_channels(psoc, mode, (((2 as i32)) as u32), ((0 as i32)) != 0, (0 as u32), pcl_channels, pcl_weights, pcl_sz, len);
                policy_mgr_add_5g_to_pcl(psoc, pcl_channels, pcl_weights, pcl_sz, len, (((2 as i32)) as u32), ((channel_list_5) as *const u32), ((chan_index_5) as u8), ((channel_list_6) as *const u32), ((chan_index_6) as u8));
                status = (0 as u32);
                break '__kf_sw_2;
            },
            13 => '__kf_sw_2: {
                policy_mgr_get_connection_channels(psoc, mode, (((2 as i32)) as u32), ((0 as i32)) != 0, (0 as u32), pcl_channels, pcl_weights, pcl_sz, len);
                policy_mgr_add_5g_to_pcl(psoc, pcl_channels, pcl_weights, pcl_sz, len, (((2 as i32)) as u32), ((channel_list_5) as *const u32), ((chan_index_5) as u8), ((channel_list_6) as *const u32), ((chan_index_6) as u8));
                policy_mgr_add_24g_to_pcl(pcl_channels, pcl_weights, pcl_sz, len, (((215 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8));
                status = (0 as u32);
                break '__kf_sw_2;
            },
            14 => '__kf_sw_2: {
                policy_mgr_get_connection_channels(psoc, mode, (((4 as i32)) as u32), ((0 as i32)) != 0, (0 as u32), pcl_channels, pcl_weights, pcl_sz, len);
                policy_mgr_add_5g_to_pcl(psoc, pcl_channels, pcl_weights, pcl_sz, len, (((1 as i32)) as u32), ((channel_list_5) as *const u32), ((chan_index_5) as u8), ((channel_list_6) as *const u32), ((chan_index_6) as u8));
                policy_mgr_add_24g_to_pcl(pcl_channels, pcl_weights, pcl_sz, len, (((215 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8));
                status = (0 as u32);
                break '__kf_sw_2;
            },
            15 => '__kf_sw_2: {
                policy_mgr_get_connection_channels(psoc, mode, (((4 as i32)) as u32), ((0 as i32)) != 0, (0 as u32), pcl_channels, pcl_weights, pcl_sz, len);
                policy_mgr_add_5g_to_pcl(psoc, pcl_channels, pcl_weights, pcl_sz, len, (((1 as i32)) as u32), ((channel_list_5) as *const u32), ((chan_index_5) as u8), ((channel_list_6) as *const u32), ((chan_index_6) as u8));
                policy_mgr_get_connection_channels(psoc, mode, (((3 as i32)) as u32), ((0 as i32)) != 0, (((2 as i32)) as u32), pcl_channels, pcl_weights, pcl_sz, len);
                status = (0 as u32);
                break '__kf_sw_2;
            },
            16 => '__kf_sw_2: {
                policy_mgr_get_connection_channels(psoc, mode, (((4 as i32)) as u32), ((0 as i32)) != 0, (0 as u32), pcl_channels, pcl_weights, pcl_sz, len);
                policy_mgr_add_5g_to_pcl(psoc, pcl_channels, pcl_weights, pcl_sz, len, (((1 as i32)) as u32), ((channel_list_5) as *const u32), ((chan_index_5) as u8), ((channel_list_6) as *const u32), ((chan_index_6) as u8));
                policy_mgr_get_connection_channels(psoc, mode, (((3 as i32)) as u32), ((0 as i32)) != 0, (((2 as i32)) as u32), pcl_channels, pcl_weights, pcl_sz, len);
                policy_mgr_add_24g_to_pcl(pcl_channels, pcl_weights, pcl_sz, len, (((215 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8));
                status = (0 as u32);
                break '__kf_sw_2;
            },
            27 => '__kf_sw_2: {
                get_sub_channels(psoc, sbs_freqs, (((&raw mut (sbs_num))) as *mut u32), scc_freqs, (((&raw mut (scc_num))) as *mut u32), rest_freqs, (((&raw mut (rest_num))) as *mut u32), ((channel_list_5) as *const u32), chan_index_5, ((channel_list_6) as *const u32), chan_index_6);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((255 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8), ((0 as i32)) != 0);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((235 as i32)) as u32), ((scc_freqs) as *const u32), ((scc_num) as u8), skip_6ghz_channel);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((215 as i32)) as u32), ((sbs_freqs) as *const u32), ((sbs_num) as u8), skip_6ghz_channel);
                status = (0 as u32);
                break '__kf_sw_2;
            },
            28 => '__kf_sw_2: {
                get_sub_channels(psoc, sbs_freqs, (((&raw mut (sbs_num))) as *mut u32), scc_freqs, (((&raw mut (scc_num))) as *mut u32), rest_freqs, (((&raw mut (rest_num))) as *mut u32), ((channel_list_5) as *const u32), chan_index_5, ((channel_list_6) as *const u32), chan_index_6);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((255 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8), ((0 as i32)) != 0);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((235 as i32)) as u32), ((scc_freqs) as *const u32), ((scc_num) as u8), skip_6ghz_channel);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((215 as i32)) as u32), ((sbs_freqs) as *const u32), ((sbs_num) as u8), skip_6ghz_channel);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((195 as i32)) as u32), ((rest_freqs) as *const u32), ((rest_num) as u8), skip_6ghz_channel);
                status = (0 as u32);
                break '__kf_sw_2;
            },
            29 => '__kf_sw_2: {
                get_sub_channels(psoc, sbs_freqs, (((&raw mut (sbs_num))) as *mut u32), scc_freqs, (((&raw mut (scc_num))) as *mut u32), rest_freqs, (((&raw mut (rest_num))) as *mut u32), ((channel_list_5) as *const u32), chan_index_5, ((channel_list_6) as *const u32), chan_index_6);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((255 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8), ((0 as i32)) != 0);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((235 as i32)) as u32), ((sbs_freqs) as *const u32), ((sbs_num) as u8), skip_6ghz_channel);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((215 as i32)) as u32), ((scc_freqs) as *const u32), ((scc_num) as u8), skip_6ghz_channel);
                status = (0 as u32);
                break '__kf_sw_2;
            },
            5 => '__kf_sw_2: {
                get_sub_channels(psoc, sbs_freqs, (((&raw mut (sbs_num))) as *mut u32), scc_freqs, (((&raw mut (scc_num))) as *mut u32), rest_freqs, (((&raw mut (rest_num))) as *mut u32), ((channel_list_5) as *const u32), chan_index_5, ((channel_list_6) as *const u32), chan_index_6);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((255 as i32)) as u32), ((sbs_freqs) as *const u32), ((sbs_num) as u8), skip_6ghz_channel);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((235 as i32)) as u32), ((scc_freqs) as *const u32), ((scc_num) as u8), skip_6ghz_channel);
                status = (0 as u32);
                break '__kf_sw_2;
            },
            26 => '__kf_sw_2: {
                get_sub_channels(psoc, sbs_freqs, (((&raw mut (sbs_num))) as *mut u32), scc_freqs, (((&raw mut (scc_num))) as *mut u32), rest_freqs, (((&raw mut (rest_num))) as *mut u32), ((channel_list_5) as *const u32), chan_index_5, ((channel_list_6) as *const u32), chan_index_6);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((255 as i32)) as u32), ((sbs_freqs) as *const u32), ((sbs_num) as u8), skip_6ghz_channel);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((235 as i32)) as u32), ((scc_freqs) as *const u32), ((scc_num) as u8), skip_6ghz_channel);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((215 as i32)) as u32), ((rest_freqs) as *const u32), ((rest_num) as u8), skip_6ghz_channel);
                status = (0 as u32);
                break '__kf_sw_2;
            },
            30 => '__kf_sw_2: {
                get_sub_channels(psoc, sbs_freqs, (((&raw mut (sbs_num))) as *mut u32), scc_freqs, (((&raw mut (scc_num))) as *mut u32), rest_freqs, (((&raw mut (rest_num))) as *mut u32), ((channel_list_5) as *const u32), chan_index_5, ((channel_list_6) as *const u32), chan_index_6);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((255 as i32)) as u32), ((sbs_freqs) as *const u32), ((sbs_num) as u8), skip_6ghz_channel);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((235 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8), ((0 as i32)) != 0);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((215 as i32)) as u32), ((scc_freqs) as *const u32), ((scc_num) as u8), skip_6ghz_channel);
                status = (0 as u32);
                break '__kf_sw_2;
            },
            31 => '__kf_sw_2: {
                get_sub_channels(psoc, sbs_freqs, (((&raw mut (sbs_num))) as *mut u32), scc_freqs, (((&raw mut (scc_num))) as *mut u32), rest_freqs, (((&raw mut (rest_num))) as *mut u32), ((channel_list_5) as *const u32), chan_index_5, ((channel_list_6) as *const u32), chan_index_6);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((255 as i32)) as u32), ((sbs_freqs) as *const u32), ((sbs_num) as u8), skip_6ghz_channel);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((235 as i32)) as u32), ((scc_freqs) as *const u32), ((scc_num) as u8), skip_6ghz_channel);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((215 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8), ((0 as i32)) != 0);
                status = (0 as u32);
                break '__kf_sw_2;
            },
            32 => '__kf_sw_2: {
                get_sub_channels(psoc, sbs_freqs, (((&raw mut (sbs_num))) as *mut u32), scc_freqs, (((&raw mut (scc_num))) as *mut u32), rest_freqs, (((&raw mut (rest_num))) as *mut u32), ((channel_list_5) as *const u32), chan_index_5, ((channel_list_6) as *const u32), chan_index_6);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((255 as i32)) as u32), ((scc_freqs) as *const u32), ((scc_num) as u8), skip_6ghz_channel);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((235 as i32)) as u32), ((sbs_freqs) as *const u32), ((sbs_num) as u8), skip_6ghz_channel);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((215 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8), ((0 as i32)) != 0);
                status = (0 as u32);
                break '__kf_sw_2;
            },
            33 => '__kf_sw_2: {
                get_sub_channels(psoc, sbs_freqs, (((&raw mut (sbs_num))) as *mut u32), scc_freqs, (((&raw mut (scc_num))) as *mut u32), rest_freqs, (((&raw mut (rest_num))) as *mut u32), ((channel_list_5) as *const u32), chan_index_5, ((channel_list_6) as *const u32), chan_index_6);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((255 as i32)) as u32), ((sbs_freqs) as *const u32), ((sbs_num) as u8), skip_6ghz_channel);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((235 as i32)) as u32), ((scc_freqs) as *const u32), ((scc_num) as u8), skip_6ghz_channel);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((215 as i32)) as u32), ((rest_freqs) as *const u32), ((rest_num) as u8), skip_6ghz_channel);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((195 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8), ((0 as i32)) != 0);
                status = (0 as u32);
                break '__kf_sw_2;
            },
            34 => '__kf_sw_2: {
                get_sub_channels(psoc, sbs_freqs, (((&raw mut (sbs_num))) as *mut u32), scc_freqs, (((&raw mut (scc_num))) as *mut u32), rest_freqs, (((&raw mut (rest_num))) as *mut u32), ((channel_list_5) as *const u32), chan_index_5, ((channel_list_6) as *const u32), chan_index_6);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((255 as i32)) as u32), ((scc_freqs) as *const u32), ((scc_num) as u8), skip_6ghz_channel);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((235 as i32)) as u32), ((rest_freqs) as *const u32), ((rest_num) as u8), skip_6ghz_channel);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((215 as i32)) as u32), ((sbs_freqs) as *const u32), ((sbs_num) as u8), skip_6ghz_channel);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((195 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8), ((0 as i32)) != 0);
                status = (0 as u32);
                break '__kf_sw_2;
            },
            35 => '__kf_sw_2: {
                get_sub_channels(psoc, sbs_freqs, (((&raw mut (sbs_num))) as *mut u32), scc_freqs, (((&raw mut (scc_num))) as *mut u32), rest_freqs, (((&raw mut (rest_num))) as *mut u32), ((channel_list_5) as *const u32), chan_index_5, ((channel_list_6) as *const u32), chan_index_6);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((255 as i32)) as u32), ((sbs_freqs) as *const u32), ((sbs_num) as u8), skip_6ghz_channel);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((235 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8), ((0 as i32)) != 0);
                status = (0 as u32);
                break '__kf_sw_2;
            },
            36 => '__kf_sw_2: {
                add_sbs_chlist_to_pcl(psoc, pcl_channels, pcl_weights, pcl_sz, len, skip_6ghz_channel, ((channel_list_5) as *const u32), ((chan_index_5) as u8), ((channel_list_6) as *const u32), ((chan_index_6) as u8), (((5 as i32)) as u32), (((&raw mut (high_5_band_scc_present))) as *mut bool), (((&raw mut (low_5_band_scc_present))) as *mut bool));
                if (((((!(policy_mgr_2ghz_connection_present(pm_ctx)))) || ((!(low_5_band_scc_present))))) && ((((policy_mgr_sbs_24_shared_with_low_5(pm_ctx)) as i32)) != 0)) {
                    add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((215 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8), ((0 as i32)) != 0);
                }
                status = (0 as u32);
                break '__kf_sw_2;
            },
            37 | 38 => '__kf_sw_2: {
                add_sbs_chlist_to_pcl(psoc, pcl_channels, pcl_weights, pcl_sz, len, skip_6ghz_channel, ((channel_list_5) as *const u32), ((chan_index_5) as u8), ((channel_list_6) as *const u32), ((chan_index_6) as u8), (((if ((pcl) == ((((37 as i32)) as u32))) { (6 as i32) } else { (7 as i32) })) as u32), (((&raw mut (high_5_band_scc_present))) as *mut bool), (((&raw mut (low_5_band_scc_present))) as *mut bool));
                if (((((!(policy_mgr_2ghz_connection_present(pm_ctx)))) || ((!(high_5_band_scc_present))))) && ((((policy_mgr_sbs_24_shared_with_high_5(pm_ctx)) as i32)) != 0)) {
                    add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((215 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8), ((0 as i32)) != 0);
                }
                status = (0 as u32);
                break '__kf_sw_2;
            },
            39 => '__kf_sw_2: {
                get_sub_channels(psoc, sbs_freqs, (((&raw mut (sbs_num))) as *mut u32), scc_freqs, (((&raw mut (scc_num))) as *mut u32), rest_freqs, (((&raw mut (rest_num))) as *mut u32), ((channel_list_5) as *const u32), chan_index_5, ((channel_list_6) as *const u32), chan_index_6);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((255 as i32)) as u32), ((sbs_freqs) as *const u32), ((sbs_num) as u8), skip_6ghz_channel);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((235 as i32)) as u32), ((rest_freqs) as *const u32), ((rest_num) as u8), ((0 as i32)) != 0);
                status = (0 as u32);
                break '__kf_sw_2;
            },
            40 => '__kf_sw_2: {
                get_sub_channels(psoc, sbs_freqs, (((&raw mut (sbs_num))) as *mut u32), scc_freqs, (((&raw mut (scc_num))) as *mut u32), rest_freqs, (((&raw mut (rest_num))) as *mut u32), ((channel_list_5) as *const u32), chan_index_5, ((channel_list_6) as *const u32), chan_index_6);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((255 as i32)) as u32), ((sbs_freqs) as *const u32), ((sbs_num) as u8), skip_6ghz_channel);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((235 as i32)) as u32), ((rest_freqs) as *const u32), ((rest_num) as u8), skip_6ghz_channel);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((215 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8), ((0 as i32)) != 0);
                status = (0 as u32);
                break '__kf_sw_2;
            },
            41 => '__kf_sw_2: {
                policy_mgr_get_connection_channels(psoc, mode, (((3 as i32)) as u32), ((1 as i32)) != 0, (0 as u32), pcl_channels, pcl_weights, pcl_sz, len);
                status = (0 as u32);
                break '__kf_sw_2;
            },
            42 | 49 => '__kf_sw_2: {
                add_sbs_chlist_to_pcl(psoc, pcl_channels, pcl_weights, pcl_sz, len, skip_6ghz_channel, ((channel_list_5) as *const u32), ((chan_index_5) as u8), ((channel_list_6) as *const u32), ((chan_index_6) as u8), (((8 as i32)) as u32), (((&raw mut (high_5_band_scc_present))) as *mut bool), (((&raw mut (low_5_band_scc_present))) as *mut bool));
                if ((pcl) == ((((49 as i32)) as u32))) {
                    add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((235 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8), ((0 as i32)) != 0);
                }
                status = (0 as u32);
                break '__kf_sw_2;
            },
            43 | 50 => '__kf_sw_2: {
                add_sbs_chlist_to_pcl(psoc, pcl_channels, pcl_weights, pcl_sz, len, skip_6ghz_channel, ((channel_list_5) as *const u32), ((chan_index_5) as u8), ((channel_list_6) as *const u32), ((chan_index_6) as u8), (((9 as i32)) as u32), (((&raw mut (high_5_band_scc_present))) as *mut bool), (((&raw mut (low_5_band_scc_present))) as *mut bool));
                if ((pcl) == ((((50 as i32)) as u32))) {
                    add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((235 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8), ((0 as i32)) != 0);
                }
                status = (0 as u32);
                break '__kf_sw_2;
            },
            44 => '__kf_sw_2: {
                get_sub_channels(psoc, sbs_freqs, (((&raw mut (sbs_num))) as *mut u32), scc_freqs, (((&raw mut (scc_num))) as *mut u32), rest_freqs, (((&raw mut (rest_num))) as *mut u32), ((channel_list_5) as *const u32), chan_index_5, ((channel_list_6) as *const u32), chan_index_6);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((255 as i32)) as u32), ((sbs_freqs) as *const u32), ((sbs_num) as u8), skip_6ghz_channel);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((235 as i32)) as u32), ((rest_freqs) as *const u32), ((rest_num) as u8), skip_6ghz_channel);
                policy_mgr_get_connection_channels(psoc, mode, (((3 as i32)) as u32), ((1 as i32)) != 0, (0 as u32), pcl_channels, pcl_weights, pcl_sz, len);
                policy_mgr_add_24g_to_pcl(pcl_channels, pcl_weights, pcl_sz, len, (((255 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8));
                status = (0 as u32);
                break '__kf_sw_2;
            },
            45 => '__kf_sw_2: {
                policy_mgr_add_5g_to_pcl(psoc, pcl_channels, pcl_weights, pcl_sz, len, (0 as u32), ((channel_list_5) as *const u32), ((chan_index_5) as u8), ((channel_list_6) as *const u32), ((chan_index_6) as u8));
                policy_mgr_add_24g_to_pcl(pcl_channels, pcl_weights, pcl_sz, len, (((255 as i32)) as u32), ((channel_list_24) as *const u32), ((chan_index_24) as u8));
                status = (0 as u32);
                break '__kf_sw_2;
            },
            46 => '__kf_sw_2: {
                get_sub_channels(psoc, sbs_freqs, (((&raw mut (sbs_num))) as *mut u32), scc_freqs, (((&raw mut (scc_num))) as *mut u32), rest_freqs, (((&raw mut (rest_num))) as *mut u32), ((channel_list_5) as *const u32), chan_index_5, ((channel_list_6) as *const u32), chan_index_6);
                add_chlist_to_pcl((*(pm_ctx)).pdev, pcl_channels, pcl_weights, pcl_sz, len, (((235 as i32)) as u32), ((rest_freqs) as *const u32), ((rest_num) as u8), skip_6ghz_channel);
                policy_mgr_get_connection_channels(psoc, mode, (((3 as i32)) as u32), ((1 as i32)) != 0, (0 as u32), pcl_channels, pcl_weights, pcl_sz, len);
                status = (0 as u32);
                break '__kf_sw_2;
            },
            47 => '__kf_sw_2: {
                add_sbs_chlist_to_pcl(psoc, pcl_channels, pcl_weights, pcl_sz, len, skip_6ghz_channel, ((channel_list_5) as *const u32), ((chan_index_5) as u8), ((channel_list_6) as *const u32), ((chan_index_6) as u8), (((10 as i32)) as u32), (((&raw mut (high_5_band_scc_present))) as *mut bool), (((&raw mut (low_5_band_scc_present))) as *mut bool));
                status = (0 as u32);
                break '__kf_sw_2;
            },
            48 => '__kf_sw_2: {
                add_sbs_chlist_to_pcl(psoc, pcl_channels, pcl_weights, pcl_sz, len, skip_6ghz_channel, ((channel_list_5) as *const u32), ((chan_index_5) as u8), ((channel_list_6) as *const u32), ((chan_index_6) as u8), (((10 as i32)) as u32), (((&raw mut (high_5_band_scc_present))) as *mut bool), (((&raw mut (low_5_band_scc_present))) as *mut bool));
                status = (0 as u32);
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unknown pcl value %d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_channel_list\0".as_ptr()) as *const u8), pcl);
                break '__kf_sw_2;
            },
        }
        __qdf_trace_noop((((79 as i32)) as u32), ((b"pcl %s: mode %s\0".as_ptr()) as *const u8), pcl_type_to_string(pcl), device_mode_to_string(mode));
        __qdf_trace_noop((((79 as i32)) as u32), ((b"pcl len %d and weight list sz %d\0".as_ptr()) as *const u8), (*(len)), pcl_sz);
        policy_mgr_set_weight_of_disabled_inactive_channels_to_zero(psoc, pcl_channels, len, pcl_weights, pcl_sz);
    } // label: end
    __qdf_mem_free(((channel_list) as *mut core::ffi::c_void));
    __qdf_mem_free(((channel_list_24) as *mut core::ffi::c_void));
    __qdf_mem_free(((channel_list_5) as *mut core::ffi::c_void));
    __qdf_mem_free(((sbs_freqs) as *mut core::ffi::c_void));
    __qdf_mem_free(((channel_list_6) as *mut core::ffi::c_void));
    __qdf_mem_free(((scc_freqs) as *mut core::ffi::c_void));
    __qdf_mem_free(((rest_freqs) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 4177
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_disallow_mcc(mut psoc: *mut wlan_objmgr_psoc, mut ch_freq: u32) -> bool {
    let mut index: u32 = (0 as u32);
    let mut r#match: bool = ((0 as i32)) != 0;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_disallow_mcc\0".as_ptr()) as *const u8));
        return r#match;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    '__kf_loop_1: while (((((((4 as i32)) as u32)) > (index))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((index) as isize))).in_use) as i32)) != 0)) {
        if ((((policy_mgr_is_hw_dbs_capable(psoc)) as i32)) == ((0 as i32))) {
            if ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((index) as isize))).freq) != (ch_freq)) {
                r#match = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        } else {
            if (!(wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((index) as isize))).freq))) {
                if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((index) as isize))).freq) != (ch_freq))) && ((!(policy_mgr_are_sbs_chan(psoc, ch_freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((index) as isize))).freq))))) {
                    r#match = ((1 as i32)) != 0;
                    break '__kf_loop_1;
                }
            }
        }
        { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return r#match;
}

// source line 4224
unsafe extern "C" fn policy_mgr_allow_same_mac_diff_freq(mut psoc: *mut wlan_objmgr_psoc, mut ch_freq: u32) -> bool {
    let mut allow: bool = ((1 as i32)) != 0;
    if ((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode) == ((((5 as i32)) as u32)))) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode) == ((((4 as i32)) as u32)))))) || (((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode) == ((((4 as i32)) as u32)))) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode) == ((((5 as i32)) as u32))))))) {
    } else {
        if (((!(policy_mgr_is_hw_dbs_capable(psoc)))) && ((((policy_mgr_is_interband_mcc_supported(psoc)) as i32)) != 0)) {
            if ((((ch_freq) != (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq))) && (((ch_freq) != (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq)))) {
                __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"don't allow 3rd home channel on same MAC\0".as_ptr()) as *const u8));
                allow = ((0 as i32)) != 0;
            }
        } else {
            if policy_mgr_3_freq_always_on_same_mac(psoc, ch_freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq) {
                __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"don't allow 3rd home channel on same MAC\0".as_ptr()) as *const u8));
                allow = ((0 as i32)) != 0;
            }
        }
    }
    return allow;
}

// source line 4269
unsafe extern "C" fn policy_mgr_allow_same_mac_same_freq(mut psoc: *mut wlan_objmgr_psoc, mut ch_freq: u32, mut mode: u32) -> bool {
    let mut allow: bool = ((1 as i32)) != 0;
    if (((!(policy_mgr_is_hw_dbs_capable(psoc)))) && ((((policy_mgr_is_interband_mcc_supported(psoc)) as i32)) != 0)) {
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"allow 2 intf SCC + new intf ch %d for legacy hw\0".as_ptr()) as *const u8), ch_freq);
    } else {
        if ((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode) == ((((5 as i32)) as u32)))) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode) == ((((4 as i32)) as u32)))))) || (((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode) == ((((4 as i32)) as u32)))) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode) == ((((5 as i32)) as u32))))))) {
        } else {
            if (((((policy_mgr_2_freq_always_on_same_mac(psoc, ch_freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq)) as i32)) != 0) && ((!(policy_mgr_is_3rd_conn_on_same_band_allowed(psoc, mode, ch_freq))))) {
                __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"don't allow 3rd home channel on same MAC for sta+multi-AP\0".as_ptr()) as *const u8));
                allow = ((0 as i32)) != 0;
            }
        }
    }
    return allow;
}

// source line 4300
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_allow_new_home_channel(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut ch_freq: u32, mut num_connections: u32, mut is_dfs_ch: bool, mut ext_flags: u32) -> bool {
    let mut status: bool = ((1 as i32)) != 0;
    let mut conn_index: u8 = 0 as u8;
    let mut count: u8 = (0 as u8);
    let mut nan_present: bool = false;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut on_same_mac: bool = ((0 as i32)) != 0;
    let mut force_switch_without_dis: bool = ((0 as i32)) != 0;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_allow_new_home_channel\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((((((wlan_nan_is_sta_sap_nan_allowed(psoc)) as i32)) != 0) || ((((wlan_nan_is_sta_p2p_ndp_supported(psoc)) as i32)) != 0))) && (((((mode) == ((((5 as i32)) as u32)))) || (((mode) == ((((4 as i32)) as u32))))))) {
        return ((1 as i32)) != 0;
    }
    force_switch_without_dis = ((policy_mgr_get_mcc_to_scc_switch_mode(psoc)) == ((((5 as i32)) as u32)));
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((((conn_index) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            if (((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) != ((((5 as i32)) as u32)))))) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) != ((((4 as i32)) as u32))))) {
                if wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq) {
                    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                }
            }
        }
    }
    nan_present = (policy_mgr_mode_specific_connection_count(psoc, (((5 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0;
    if ((((((((((count) as i32)) <= ((2 as i32)))) && ((((nan_present) as i32)) != 0))) && ((((wlan_reg_is_24ghz_ch_freq(ch_freq)) as i32)) != 0))) && ((((((wlan_nan_is_sta_sap_nan_allowed(psoc)) as i32)) != 0) || ((((wlan_nan_is_sta_p2p_ndp_supported(psoc)) as i32)) != 0)))) {
        qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        return ((1 as i32)) != 0;
    }
    if ((num_connections) == ((((3 as i32)) as u32))) {
        status = policy_mgr_allow_4th_new_freq(psoc, ch_freq, mode, ext_flags);
    } else {
        if ((num_connections) == ((((2 as i32)) as u32))) {
            on_same_mac = policy_mgr_2_freq_always_on_same_mac(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq);
            if (((((((force_switch_without_dis) as i32)) != 0) && ((((is_dfs_ch) as i32)) != 0))) && ((((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).ch_flagext) as i32)) & ((6 as i32)))) != 0) || ((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).ch_flagext) as i32)) & ((6 as i32)))) != 0)))) {
                __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"Existing DFS connection, new 3-port DFS connection is not allowed\0".as_ptr()) as *const u8));
                status = ((0 as i32)) != 0;
            } else {
                if ((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) != (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq))) || ((((force_switch_without_dis) as i32)) != 0))) && ((((on_same_mac) as i32)) != 0)) {
                    status = policy_mgr_allow_same_mac_diff_freq(psoc, ch_freq);
                } else {
                    if on_same_mac {
                        status = policy_mgr_allow_same_mac_same_freq(psoc, ch_freq, mode);
                    }
                }
            }
        } else {
            if ((((((((num_connections) == ((((1 as i32)) as u32)))) && ((((force_switch_without_dis) as i32)) != 0))) && ((((is_dfs_ch) as i32)) != 0))) && ((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).ch_flagext) as i32)) & ((6 as i32)))) != 0)) {
                __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"Existing DFS connection, new 2-port DFS connection is not allowed\0".as_ptr()) as *const u8));
                status = ((0 as i32)) != 0;
            } else {
                if ((((((num_connections) == ((((1 as i32)) as u32)))) && ((!(policy_mgr_is_hw_dbs_capable(psoc)))))) && ((!(policy_mgr_is_interband_mcc_supported(psoc))))) {
                    if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode) != ((((5 as i32)) as u32)))) && (((mode) != ((((5 as i32)) as u32))))) {
                        status = policy_mgr_2_freq_always_on_same_mac(psoc, ch_freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq);
                    }
                }
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return status;
}

// source line 4403
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_5g_channel_allowed(mut psoc: *mut wlan_objmgr_psoc, mut ch_freq: u32, mut list: *mut u32, mut mode: u32) -> bool {
    let mut index: u32 = (0 as u32);
    let mut count: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_5g_channel_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    count = policy_mgr_mode_specific_connection_count(psoc, mode, list);
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    '__kf_loop_1: while ((index) < (count)) {
        if (((((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*(list).wrapping_offset((index) as isize))) as isize))).ch_flagext) as i32)) & ((6 as i32)))) != 0) && ((((wlan_reg_is_5ghz_ch_freq(ch_freq)) as i32)) != 0))) && (((((ch_freq) != (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*(list).wrapping_offset((index) as isize))) as isize))).freq))) && ((!(policy_mgr_are_sbs_chan(psoc, ch_freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*(list).wrapping_offset((index) as isize))) as isize))).freq))))))) {
            qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
            __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"don't allow MCC if SAP/GO on DFS channel\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
        { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return ((1 as i32)) != 0;
}

// source line 4446
unsafe extern "C" fn policy_mgr_is_scc_with_existing_connection(mut pcl_freq: u32) -> bool {
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0) && (((pcl_freq) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq)))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 4460
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_if_freq_n_inactive_links_freq_same(mut psoc: *mut wlan_objmgr_psoc, mut freq: u32) -> bool {
    let mut sta_count: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut sta_vdev_id_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_same: bool = ((0 as i32)) != 0;
    sta_count = policy_mgr_get_mode_specific_conn_info(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (((&raw mut (sta_vdev_id_list))) as *mut u8), (0 as u32));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (sta_count))) { break '__kf_loop_1; }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*((((&raw mut (sta_vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize)), (((24 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d not found\0".as_ptr()) as *const u8), ((b"policy_mgr_if_freq_n_inactive_links_freq_same\0".as_ptr()) as *const u8), (((*((((&raw mut (sta_vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                continue '__kf_loop_1;
            }
            is_same = mlo_mgr_if_freq_n_inactive_links_freq_same(vdev, freq);
            wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
            if is_same {
                return is_same;
            }
        }
    }
    return is_same;
}

// source line 4503
unsafe extern "C" fn policy_mgr_update_band_info_for_p2p(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut sap_ch_freq: u32, mut vdev_id: u8, mut allow_6ghz: *mut bool, mut allow_2ghz_only: *mut bool) {
    let mut peer_band: u8 = (0 as u8);
    let mut user_freq: u32 = policy_mgr_get_user_config_sap_freq((*(pm_ctx)).psoc, vdev_id);
    if (!((user_freq) != 0)) {
        user_freq = sap_ch_freq;
    }
    if (((*(pm_ctx)).hdd_cbacks).hdd_get_sap_connected_sta_band).is_some() {
        peer_band = ((((*(pm_ctx)).hdd_cbacks).hdd_get_sap_connected_sta_band).unwrap_unchecked())((*(pm_ctx)).psoc, vdev_id);
    }
    if (!((peer_band) != 0)) {
        if wlan_reg_is_24ghz_ch_freq(user_freq) {
            (*(allow_2ghz_only)) = ((1 as i32)) != 0;
        } else {
            if wlan_reg_is_5ghz_ch_freq(user_freq) {
                (*(allow_6ghz)) = ((0 as i32)) != 0;
            }
        }
    }
    if (((((peer_band) as i32)) != 0) && ((!((((((peer_band) as u64)) & ((2 as u64)))) != 0)))) {
        (*(allow_2ghz_only)) = ((1 as i32)) != 0;
    }
    if (((((peer_band) as i32)) != 0) && ((!((((((peer_band) as u64)) & ((4 as u64)))) != 0)))) {
        (*(allow_6ghz)) = ((0 as i32)) != 0;
    }
}

// source line 4557
unsafe extern "C" fn policy_mgr_get_pref_force_scc_freq(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut intf_ch_freq: *mut u32, mut sap_ch_freq: u32, mut acs_band: u32, mut allow_6ghz: bool) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut mode: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut pcl: policy_mgr_pcl_list = core::mem::zeroed::<policy_mgr_pcl_list>();
    let mut allow_2ghz_only: bool = ((0 as i32)) != 0;
    let mut scc_ch_freq_on_same_mac: u32 = (0 as u32);
    let mut scc_ch_freq_on_diff_mac: u32 = (0 as u32);
    let mut scc_ch_freq_same_as_sap: u32 = (0 as u32);
    let mut non_scc_ch_freq_on_same_mac: u32 = (0 as u32);
    let mut non_scc_ch_freq_on_diff_mac: u32 = (0 as u32);
    let mut non_scc_ch_freq_same_as_sap: u32 = (0 as u32);
    let mut scc_ml_inactive_freq_same_lower_band: u32 = (0 as u32);
    let mut op_mode: u32 = 0 as u32;
    let mut pcl_freq: u32 = 0 as u32;
    let mut same_mac: bool = false;
    let mut sbs_ml_sta_present: bool = ((0 as i32)) != 0;
    let mut dbs_ml_sta_present: bool = ((0 as i32)) != 0;
    let mut ll_lt_sap_freq: u32 = 0 as u32;
    let mut is_dbs: bool = false;
    let mut ml_sta_present: bool = false;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_pref_force_scc_freq\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ml_sta_present = policy_mgr_is_mlo_sta_present(psoc);
    if (((((ml_sta_present) as i32)) != 0) && ((((policy_mgr_is_mlo_in_mode_dbs(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) as i32)) != 0)) {
        dbs_ml_sta_present = ((1 as i32)) != 0;
    } else {
        if (((((ml_sta_present) as i32)) != 0) && ((((policy_mgr_is_mlo_in_mode_sbs(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) as i32)) != 0)) {
            sbs_ml_sta_present = ((1 as i32)) != 0;
        }
    }
    op_mode = wlan_get_opmode_from_vdev_id((*(pm_ctx)).pdev, vdev_id);
    mode = policy_mgr_qdf_opmode_to_pm_con_mode(psoc, op_mode, vdev_id);
    qdf_mem_zero((((((&raw mut (pcl))) as *mut policy_mgr_pcl_list)) as *mut core::ffi::c_void), (((516u64)) as u32));
    status = policy_mgr_get_pcl(psoc, mode, (((&raw mut (pcl).pcl_list)) as *mut u32), (((&raw mut (pcl).pcl_len)) as *mut u32), (((&raw mut (pcl).weight_list)) as *mut u8), (((102 as u64)) as u32), vdev_id);
    if (((((0 as u32)) != (status))) || ((!(((pcl).pcl_len) != 0)))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get pcl failed for mode: %d, pcl len %d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_pref_force_scc_freq\0".as_ptr()) as *const u8), mode, (pcl).pcl_len);
        return (((4 as i32)) as u32);
    }
    if ((((((acs_band) == ((0 as u32)))) || (((acs_band) == ((((1 as i32)) as u32)))))) && ((((wlan_reg_is_24ghz_ch_freq(sap_ch_freq)) as i32)) != 0)) {
        allow_2ghz_only = ((1 as i32)) != 0;
    }
    ll_lt_sap_freq = policy_mgr_get_ll_sap_freq(psoc);
    is_dbs = policy_mgr_is_hw_dbs_capable(psoc);
    if (((!(is_dbs))) && (((op_mode) == ((((3 as i32)) as u32))))) {
        policy_mgr_update_band_info_for_p2p(pm_ctx, sap_ch_freq, vdev_id, (((&raw mut (allow_6ghz))) as *mut bool), (((&raw mut (allow_2ghz_only))) as *mut bool));
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((pcl).pcl_len))) { break '__kf_loop_1; }
            pcl_freq = (*((((&raw mut (pcl).pcl_list)) as *mut u32)).wrapping_offset((i) as isize));
            if (((!(allow_6ghz))) && ((((wlan_reg_is_6ghz_chan_freq(((pcl_freq) as u16))) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            if (((((allow_2ghz_only) as i32)) != 0) && ((!(wlan_reg_is_24ghz_ch_freq(pcl_freq))))) {
                continue '__kf_loop_1;
            }
            if (((!(is_dbs))) && ((((!(policy_mgr_is_sap_allowed_on_dfs_freq((*(pm_ctx)).pdev, vdev_id, pcl_freq)))) || ((!(policy_mgr_is_sap_go_interface_allowed_on_indoor((*(pm_ctx)).pdev, vdev_id, pcl_freq))))))) {
                continue '__kf_loop_1;
            }
            if (((ll_lt_sap_freq) != 0) && (((((ll_lt_sap_freq) == (pcl_freq))) || (((((op_mode) == ((((1 as i32)) as u32)))) && ((((policy_mgr_are_2_freq_on_same_mac(psoc, pcl_freq, ll_lt_sap_freq)) as i32)) != 0)))))) {
                continue '__kf_loop_1;
            }
            if dbs_ml_sta_present {
                same_mac = policy_mgr_2_freq_same_mac_in_dbs(psoc, sap_ch_freq, pcl_freq);
            } else {
                if sbs_ml_sta_present {
                    same_mac = policy_mgr_2_freq_same_mac_in_sbs(pm_ctx, sap_ch_freq, pcl_freq);
                } else {
                    same_mac = policy_mgr_2_freq_always_on_same_mac(psoc, sap_ch_freq, pcl_freq);
                }
            }
            if (((!(is_dbs))) && ((((ml_sta_present) as i32)) != 0)) {
                if policy_mgr_if_freq_n_inactive_links_freq_same(psoc, pcl_freq) {
                    if (((!((scc_ml_inactive_freq_same_lower_band) != 0))) || (((scc_ml_inactive_freq_same_lower_band) < (pcl_freq)))) {
                        scc_ml_inactive_freq_same_lower_band = pcl_freq;
                        continue '__kf_loop_1;
                    }
                }
            }
            if (!(policy_mgr_is_scc_with_existing_connection(pcl_freq))) {
                if ((sap_ch_freq) == (pcl_freq)) {
                    non_scc_ch_freq_same_as_sap = pcl_freq;
                } else {
                    if (((!((non_scc_ch_freq_on_same_mac) != 0))) && ((((same_mac) as i32)) != 0)) {
                        non_scc_ch_freq_on_same_mac = pcl_freq;
                    } else {
                        if (((!((non_scc_ch_freq_on_diff_mac) != 0))) && ((!(same_mac)))) {
                            non_scc_ch_freq_on_diff_mac = pcl_freq;
                        }
                    }
                }
                continue '__kf_loop_1;
            }
            if ((sap_ch_freq) == (pcl_freq)) {
                scc_ch_freq_same_as_sap = pcl_freq;
            } else {
                if (((!((scc_ch_freq_on_same_mac) != 0))) && ((((same_mac) as i32)) != 0)) {
                    scc_ch_freq_on_same_mac = pcl_freq;
                } else {
                    if (((!((scc_ch_freq_on_diff_mac) != 0))) && ((!(same_mac)))) {
                        scc_ch_freq_on_diff_mac = pcl_freq;
                    }
                }
            }
        }
    }
    if (scc_ch_freq_same_as_sap) != 0 {
        (*(intf_ch_freq)) = scc_ch_freq_same_as_sap;
    } else {
        if (scc_ch_freq_on_same_mac) != 0 {
            (*(intf_ch_freq)) = scc_ch_freq_on_same_mac;
        } else {
            if (scc_ml_inactive_freq_same_lower_band) != 0 {
                (*(intf_ch_freq)) = scc_ml_inactive_freq_same_lower_band;
            } else {
                if (non_scc_ch_freq_same_as_sap) != 0 {
                    (*(intf_ch_freq)) = non_scc_ch_freq_same_as_sap;
                } else {
                    if (scc_ch_freq_on_diff_mac) != 0 {
                        (*(intf_ch_freq)) = scc_ch_freq_on_diff_mac;
                    } else {
                        if (non_scc_ch_freq_on_same_mac) != 0 {
                            (*(intf_ch_freq)) = non_scc_ch_freq_on_same_mac;
                        } else {
                            if (non_scc_ch_freq_on_diff_mac) != 0 {
                                (*(intf_ch_freq)) = non_scc_ch_freq_on_diff_mac;
                            } else {
                                (*(intf_ch_freq)) = (0 as u32);
                            }
                        }
                    }
                }
            }
        }
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"2ghz_only %d allow_6ghz %d, ml sta SBS:%d DBS:%d, SCC: same_as_sap %d same_mac %d on_diff_mac %d inact ml %d, NON-SCC: same_as_sap %d same_mac %d on_diff_mac %d. intf_ch_freq %d ll_lt_sap_freq %d\0".as_ptr()) as *const u8), ((allow_2ghz_only) as i32), ((allow_6ghz) as i32), ((sbs_ml_sta_present) as i32), ((dbs_ml_sta_present) as i32), scc_ch_freq_same_as_sap, scc_ch_freq_on_same_mac, scc_ch_freq_on_diff_mac, scc_ml_inactive_freq_same_lower_band, non_scc_ch_freq_same_as_sap, non_scc_ch_freq_on_same_mac, non_scc_ch_freq_on_diff_mac, (*(intf_ch_freq)), ll_lt_sap_freq);
    return (0 as u32);
}

// source line 4767
unsafe extern "C" fn policy_mgr_handle_sta_sap_fav_channel(mut psoc: *mut wlan_objmgr_psoc, mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut vdev_id: u8, mut sap_ch_freq: u32, mut intf_ch_freq: *mut u32, mut acs_band: u32) -> u32 {
    let mut sta_sap_scc_on_indoor_channel_allowed: bool = false;
    let mut status: u32 = (((16 as i32)) as u32);
    let mut user_config_freq: u32 = 0 as u32;
    if ((((wlan_reg_is_24ghz_ch_freq((*(intf_ch_freq)))) as i32)) == (((wlan_reg_is_24ghz_ch_freq(sap_ch_freq)) as i32))) {
        return policy_mgr_get_sap_mandatory_channel(psoc, sap_ch_freq, intf_ch_freq, vdev_id);
    }
    sta_sap_scc_on_indoor_channel_allowed = policy_mgr_get_sta_sap_scc_allowed_on_indoor_chnl(psoc);
    if (((((sta_sap_scc_on_indoor_channel_allowed) as i32)) != 0) && ((((((((wlan_reg_is_freq_indoor((*(pm_ctx)).pdev, sap_ch_freq)) as i32)) != 0) && ((((wlan_reg_is_24ghz_ch_freq((*(intf_ch_freq)))) as i32)) != 0))) || ((((((((wlan_reg_is_freq_indoor((*(pm_ctx)).pdev, (*(intf_ch_freq)))) as i32)) != 0) && ((((wlan_reg_is_24ghz_ch_freq(sap_ch_freq)) as i32)) != 0))) && ((!(((((acs_band) == ((0 as u32)))) || (((acs_band) == ((((1 as i32)) as u32))))))))))))) {
        status = policy_mgr_get_sap_mandatory_channel(psoc, sap_ch_freq, intf_ch_freq, vdev_id);
        if (((0 as u32)) == (status)) {
            return status;
        }
    }
    user_config_freq = policy_mgr_get_user_config_sap_freq(psoc, vdev_id);
    if (((((((((wlan_reg_is_24ghz_ch_freq(sap_ch_freq)) as i32)) != 0) && ((user_config_freq) != 0))) && ((!(wlan_reg_is_24ghz_ch_freq(user_config_freq)))))) && (((wlan_reg_get_channel_state_for_pwrmode((*(pm_ctx)).pdev, (*(intf_ch_freq)), (0 as i32))) == ((((3 as i32)) as u32))))) {
        status = policy_mgr_get_sap_mandatory_channel(psoc, sap_ch_freq, intf_ch_freq, vdev_id);
        if (((0 as u32)) == (status)) {
            return status;
        }
    }
    return status;
}

// source line 4833
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_handle_go_sap_fav_channel(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut sap_ch_freq: u32, mut intf_ch_freq: *mut u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut go_count: u8 = 0 as u8;
    let mut op_ch_freq_list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut vdev_id_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut pcl: policy_mgr_pcl_list = core::mem::zeroed::<policy_mgr_pcl_list>();
    let mut i: u32 = 0 as u32;
    go_count = ((policy_mgr_get_mode_specific_conn_info(psoc, (((&raw mut (op_ch_freq_list))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), (((3 as i32)) as u32))) as u8);
    if (!((go_count) != 0)) {
        return (((16 as i32)) as u32);
    }
    if (((((wlan_reg_is_24ghz_ch_freq((*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) as i32)) != 0) || ((((wlan_reg_is_24ghz_ch_freq(sap_ch_freq)) as i32)) != 0)) {
        return (((16 as i32)) as u32);
    }
    qdf_mem_zero((((((&raw mut (pcl))) as *mut policy_mgr_pcl_list)) as *mut core::ffi::c_void), (((516u64)) as u32));
    status = policy_mgr_get_pcl_for_existing_conn(psoc, (((1 as i32)) as u32), (((&raw mut (pcl).pcl_list)) as *mut u32), (((&raw mut (pcl).pcl_len)) as *mut u32), (((&raw mut (pcl).weight_list)) as *mut u8), (((102 as u64)) as u32), ((0 as i32)) != 0, vdev_id);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get PCL for SAP\0".as_ptr()) as *const u8), ((b"policy_mgr_handle_go_sap_fav_channel\0".as_ptr()) as *const u8));
        return status;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((pcl).pcl_len))) { break '__kf_loop_1; }
            if wlan_reg_is_24ghz_ch_freq((*((((&raw mut (pcl).pcl_list)) as *mut u32)).wrapping_offset((i) as isize))) {
                (*(intf_ch_freq)) = (*((((&raw mut (pcl).pcl_list)) as *mut u32)).wrapping_offset((i) as isize));
                __qdf_trace_noop((((79 as i32)) as u32), ((b"sap move to %d because GO on %d\0".as_ptr()) as *const u8), (*(intf_ch_freq)), (*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
                return (0 as u32);
            }
        }
    }
    return (((16 as i32)) as u32);
}

// source line 4894
unsafe extern "C" fn policy_mgr_handle_sap_fav_channel(mut psoc: *mut wlan_objmgr_psoc, mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut vdev_id: u8, mut sap_ch_freq: u32, mut intf_ch_freq: *mut u32, mut acs_band: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut sta_count: u8 = 0 as u8;
    let mut go_count: u8 = 0 as u8;
    if wlan_nan_is_disc_active(psoc) {
        return (0 as u32);
    }
    go_count = ((policy_mgr_mode_specific_connection_count(psoc, (((3 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as u8);
    if (go_count) != 0 {
        status = policy_mgr_handle_go_sap_fav_channel(psoc, vdev_id, sap_ch_freq, intf_ch_freq);
        if (((((((0 as u32)) == (status))) && (((*(intf_ch_freq))) != 0))) && ((((*(intf_ch_freq))) != (sap_ch_freq)))) {
            return (0 as u32);
        }
    }
    sta_count = ((policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as u8);
    if (((((sta_count) as i32)) != 0) && (((((sta_count) as i32)) < ((2 as i32))))) {
        return policy_mgr_handle_sta_sap_fav_channel(psoc, pm_ctx, vdev_id, sap_ch_freq, intf_ch_freq, acs_band);
    }
    return (((16 as i32)) as u32);
}

// source line 4930
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_check_scc_channel(mut psoc: *mut wlan_objmgr_psoc, mut intf_ch_freq: *mut u32, mut sap_ch_freq: u32, mut vdev_id: u8, mut cc_mode: u8) {
    let mut num_connections: u32 = 0 as u32;
    let mut acs_band: u32 = (((4 as i32)) as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut info: [policy_mgr_conc_connection_info; 4] = { let mut __init: [policy_mgr_conc_connection_info; 4] = core::mem::zeroed();
__init[0].mode = (0 as u32);
__init };
    let mut info_sap: [policy_mgr_conc_connection_info; 4] = { let mut __init: [policy_mgr_conc_connection_info; 4] = core::mem::zeroed();
__init[0].mode = (0 as u32);
__init };
    let mut info_go: [policy_mgr_conc_connection_info; 4] = { let mut __init: [policy_mgr_conc_connection_info; 4] = core::mem::zeroed();
__init[0].mode = (0 as u32);
__init };
    let mut num_cxn_del: u8 = (0 as u8);
    let mut num_cxn_del_sap: u8 = (0 as u8);
    let mut num_cxn_del_go: u8 = (0 as u8);
    let mut allow_6ghz: bool = ((1 as i32)) != 0;
    let mut sta_count: u8 = 0 as u8;
    let mut is_dbs: bool = policy_mgr_is_hw_dbs_capable(psoc);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_check_scc_channel\0".as_ptr()) as *const u8));
        return;
    }
    sta_count = ((policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as u8);
    if (!(is_dbs)) {
        if (((!((sta_count) != 0))) && ((!((policy_mgr_get_ll_lt_sap_freq(psoc)) != 0)))) {
            return;
        }
    }
    if (((*(pm_ctx)).hdd_cbacks).wlan_get_sap_acs_band).is_some() {
        status = ((((*(pm_ctx)).hdd_cbacks).wlan_get_sap_acs_band).unwrap_unchecked())(psoc, vdev_id, (((&raw mut (acs_band))) as *mut u32));
        if (((0 as u32)) == (status)) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"acs_band: %d\0".as_ptr()) as *const u8), acs_band);
        }
    }
    if ((((((cc_mode) as i32)) == ((4 as i32)))) && ((((is_dbs) as i32)) != 0)) {
        status = policy_mgr_handle_sap_fav_channel(psoc, pm_ctx, vdev_id, sap_ch_freq, intf_ch_freq, acs_band);
        if (((0 as u32)) == (status)) {
            return;
        }
        __qdf_trace_noop((((79 as i32)) as u32), ((b"no mandatory channels (%d, %d)\0".as_ptr()) as *const u8), sap_ch_freq, (*(intf_ch_freq)));
    } else {
        if (((((sta_count) as i32)) != 0) && ((((is_dbs) as i32)) != 0)) {
            policy_mgr_sap_on_non_psc_channel(psoc, intf_ch_freq, vdev_id);
        }
    }
    if (((((sap_ch_freq) != 0) && ((!(wlan_reg_is_6ghz_chan_freq(((sap_ch_freq) as u16))))))) && ((!(policy_mgr_get_ap_6ghz_capable(psoc, vdev_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)))))) {
        allow_6ghz = ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    policy_mgr_store_and_del_conn_info_by_vdev_id(psoc, ((vdev_id) as u32), (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), (((&raw mut (num_cxn_del))) as *mut u8));
    if policy_mgr_is_3vifs_mcc_to_scc_enabled(psoc) {
        policy_mgr_store_and_del_conn_info_by_chan_and_mode(psoc, sap_ch_freq, (((1 as i32)) as u32), (((&raw mut (info_sap))) as *mut policy_mgr_conc_connection_info), (((&raw mut (num_cxn_del_sap))) as *mut u8));
        policy_mgr_store_and_del_conn_info_by_chan_and_mode(psoc, sap_ch_freq, (((3 as i32)) as u32), (((&raw mut (info_go))) as *mut policy_mgr_conc_connection_info), (((&raw mut (num_cxn_del_go))) as *mut u8));
    }
    num_connections = policy_mgr_get_connection_count(psoc);
    match ((num_connections) as i128) {
        0 => '__kf_sw_1: {
            (*(intf_ch_freq)) = (0 as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            if ((num_connections) > ((((3 as i32)) as u32))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"invalid num_connections: %d\0".as_ptr()) as *const u8), num_connections);
                break '__kf_sw_1;
            }
            policy_mgr_get_pref_force_scc_freq(psoc, vdev_id, intf_ch_freq, sap_ch_freq, acs_band, allow_6ghz);
            break '__kf_sw_1;
        },
    }
    if ((((num_cxn_del) as i32)) > ((0 as i32))) {
        policy_mgr_restore_deleted_conn_info(psoc, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), num_cxn_del);
    }
    if policy_mgr_is_3vifs_mcc_to_scc_enabled(psoc) {
        if ((((num_cxn_del_sap) as i32)) > ((0 as i32))) {
            policy_mgr_restore_deleted_conn_info(psoc, (((&raw mut (info_sap))) as *mut policy_mgr_conc_connection_info), num_cxn_del_sap);
        }
        if ((((num_cxn_del_go) as i32)) > ((0 as i32))) {
            policy_mgr_restore_deleted_conn_info(psoc, (((&raw mut (info_go))) as *mut policy_mgr_conc_connection_info), num_cxn_del_go);
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
}

// source line 5049
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_nss_update_cb(mut psoc: *mut wlan_objmgr_psoc, mut tx_status: u8, mut vdev_id: u8, mut next_action: u8, mut reason: u32, mut original_vdev_id: u32, mut request_id: u32) {
    let mut conn_index: u32 = (0 as u32);
    let mut ret: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_nss_update_cb\0".as_ptr()) as *const u8));
        return;
    }
    if (((0 as i32)) != (((tx_status) as i32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nss update failed(%d) for vdev %d\0".as_ptr()) as *const u8), ((b"policy_mgr_nss_update_cb\0".as_ptr()) as *const u8), ((tx_status) as i32), ((vdev_id) as i32));
    }
    conn_index = policy_mgr_get_connection_for_vdev_id(psoc, ((vdev_id) as u32));
    if (((((4 as i32)) as u32)) == (conn_index)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: connection not found for vdev %d\0".as_ptr()) as *const u8), ((b"policy_mgr_nss_update_cb\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"nss update successful for vdev:%d ori %d reason %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), original_vdev_id, reason);
    if (((0 as i32)) != (((next_action) as i32))) {
        if ((reason) == ((((6 as i32)) as u32))) {
            policy_mgr_next_actions(psoc, ((vdev_id) as u32), ((next_action) as u32), reason, request_id);
        } else {
            policy_mgr_next_actions(psoc, original_vdev_id, ((next_action) as u32), reason, request_id);
        }
    } else {
        if ((((reason) == ((((14 as i32)) as u32)))) || (((reason) == ((((13 as i32)) as u32))))) {
            __qdf_trace_noop((((52 as i32)) as u32), ((b"Continue connect/reassoc on vdev %d request_id %x reason %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), request_id, reason);
            wlan_connect_hw_mode_change_resp((*(pm_ctx)).pdev, vdev_id, request_id, (0 as u32));
        }
        __qdf_trace_noop((((79 as i32)) as u32), ((b"No action needed right now\0".as_ptr()) as *const u8));
        ret = policy_mgr_set_opportunistic_update(psoc);
        if (!((((0 as u32)) == (ret)))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ERROR: set opportunistic_update event failed\0".as_ptr()) as *const u8), ((b"policy_mgr_nss_update_cb\0".as_ptr()) as *const u8));
        }
    }
    return;
}

// source line 5108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_sap_ch_width_update(mut psoc: *mut wlan_objmgr_psoc, mut next_action: u32, mut reason: u32, mut conc_vdev_id: u8, mut request_id: u32) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut sap_vdev_id: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut target_bw: u32 = 0 as u32;
    let mut sap_cnt: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_sap_ch_width_update\0".as_ptr()) as *const u8));
        return status;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"action: %d reason: %d\0".as_ptr()) as *const u8), next_action, reason);
    sap_cnt = policy_mgr_get_mode_specific_conn_info(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (((&raw mut (sap_vdev_id))) as *mut u8), (((1 as i32)) as u32));
    if (!((sap_cnt) != 0)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sap count is 0!\0".as_ptr()) as *const u8), ((b"policy_mgr_sap_ch_width_update\0".as_ptr()) as *const u8));
        return status;
    }
    if ((next_action) == ((((16 as i32)) as u32))) {
        target_bw = (((3 as i32)) as u32);
    } else {
        target_bw = (((7 as i32)) as u32);
    }
    status = ((((*(pm_ctx)).sme_cbacks).sme_sap_update_ch_width).unwrap_unchecked())(psoc, (*((((&raw mut (sap_vdev_id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)), target_bw, reason, conc_vdev_id, request_id);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d failed to set BW to %d\0".as_ptr()) as *const u8), ((b"policy_mgr_sap_ch_width_update\0".as_ptr()) as *const u8), (((*((((&raw mut (sap_vdev_id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), target_bw);
    }
    return status;
}

// source line 5152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_nss_update(mut psoc: *mut wlan_objmgr_psoc, mut new_nss: u8, mut next_action: u8, mut band: u32, mut reason: u32, mut original_vdev_id: u32, mut request_id: u32) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut index: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    let mut list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut conn_index: u32 = (0 as u32);
    let mut vdev_id: u32 = 0 as u32;
    let mut original_nss: u32 = 0 as u32;
    let mut ch_freq: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut ch_width: u32 = (((9 as i32)) as u32);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_nss_update\0".as_ptr()) as *const u8));
        return status;
    }
    if ((((((next_action) as i32)) == ((12 as i32)))) && (((band) == ((((1 as i32)) as u32))))) {
        ch_width = (((1 as i32)) as u32);
    }
    count = policy_mgr_mode_specific_connection_count(psoc, (((3 as i32)) as u32), (((&raw mut (list))) as *mut u32));
    {
        index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) < (count))) { break '__kf_loop_1; }
            qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
            vdev_id = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list))) as *mut u32)).wrapping_offset((index) as isize))) as isize))).vdev_id;
            original_nss = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list))) as *mut u32)).wrapping_offset((index) as isize))) as isize))).original_nss;
            ch_freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list))) as *mut u32)).wrapping_offset((index) as isize))) as isize))).freq;
            qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
            conn_index = policy_mgr_get_connection_for_vdev_id(psoc, vdev_id);
            if (((((4 as i32)) as u32)) == (conn_index)) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: connection not found for vdev %d\0".as_ptr()) as *const u8), ((b"policy_mgr_nss_update\0".as_ptr()) as *const u8), vdev_id);
                continue '__kf_loop_1;
            }
            if ((((original_nss) == ((((2 as i32)) as u32)))) && (((((((band) == ((((2 as i32)) as u32)))) || (((((band) == ((0 as u32)))) && ((((wlan_reg_is_24ghz_ch_freq(ch_freq)) as i32)) != 0))))) || (((((band) == ((((1 as i32)) as u32)))) && ((((wlan_reg_is_5ghz_ch_freq(ch_freq)) as i32)) != 0)))))) {
                status = ((((*(pm_ctx)).sme_cbacks).sme_nss_update_request).unwrap_unchecked())(vdev_id, new_nss, ((ch_width) as u8), Some(policy_mgr_nss_update_cb), next_action, psoc, reason, original_vdev_id, request_id);
                if (!((((0 as u32)) == (status)))) {
                    qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sme_nss_update_request() failed for vdev %d\0".as_ptr()) as *const u8), ((b"policy_mgr_nss_update\0".as_ptr()) as *const u8), vdev_id);
                }
            }
        }
    }
    count = policy_mgr_get_sap_mode_count(psoc, (((&raw mut (list))) as *mut u32));
    {
        index = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) < (count))) { break '__kf_loop_2; }
            qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
            vdev_id = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list))) as *mut u32)).wrapping_offset((index) as isize))) as isize))).vdev_id;
            original_nss = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list))) as *mut u32)).wrapping_offset((index) as isize))) as isize))).original_nss;
            ch_freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list))) as *mut u32)).wrapping_offset((index) as isize))) as isize))).freq;
            qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
            conn_index = policy_mgr_get_connection_for_vdev_id(psoc, vdev_id);
            if (((((4 as i32)) as u32)) == (conn_index)) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: connection not found for vdev %d\0".as_ptr()) as *const u8), ((b"policy_mgr_nss_update\0".as_ptr()) as *const u8), vdev_id);
                continue '__kf_loop_2;
            }
            if ((((original_nss) == ((((2 as i32)) as u32)))) && (((((((band) == ((((2 as i32)) as u32)))) || (((((band) == ((0 as u32)))) && ((((wlan_reg_is_24ghz_ch_freq(ch_freq)) as i32)) != 0))))) || (((((band) == ((((1 as i32)) as u32)))) && ((((wlan_reg_is_5ghz_ch_freq(ch_freq)) as i32)) != 0)))))) {
                status = ((((*(pm_ctx)).sme_cbacks).sme_nss_update_request).unwrap_unchecked())(vdev_id, new_nss, ((ch_width) as u8), Some(policy_mgr_nss_update_cb), next_action, psoc, reason, original_vdev_id, request_id);
                if (!((((0 as u32)) == (status)))) {
                    qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sme_nss_update_request() failed for vdev %d\0".as_ptr()) as *const u8), ((b"policy_mgr_nss_update\0".as_ptr()) as *const u8), vdev_id);
                }
            }
        }
    }
    return status;
}

// source line 5247
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_complete_action(mut psoc: *mut wlan_objmgr_psoc, mut new_nss: u8, mut next_action: u8, mut reason: u32, mut session_id: u32, mut request_id: u32) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut downgrade_band: u32 = 0 as u32;
    if ((((policy_mgr_is_hw_dbs_capable(psoc)) as i32)) == ((0 as i32))) {
        __qdf_trace_noop_ret((((79 as i32)) as u32), ((b"driver isn't dbs capable, no further action needed\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    if ((((next_action) as i32)) == ((10 as i32))) {
        downgrade_band = (0 as u32);
    } else {
        if ((((next_action) as i32)) == ((12 as i32))) {
            downgrade_band = (((1 as i32)) as u32);
        } else {
            downgrade_band = (((2 as i32)) as u32);
        }
    }
    status = policy_mgr_nss_update(psoc, new_nss, next_action, downgrade_band, reason, session_id, request_id);
    if (!((((0 as u32)) == (status)))) {
        status = policy_mgr_next_actions(psoc, session_id, ((next_action) as u32), reason, request_id);
    }
    return status;
}

// source line 5283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_mode_by_vdev_id(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut mode: u32 = (((8 as i32)) as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut conn_index: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_mode_by_vdev_id\0".as_ptr()) as *const u8));
        return mode;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).vdev_id) == (((vdev_id) as u32)))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                mode = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode;
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return mode;
}

// source line 5318
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_init_connection_update(mut pm_ctx: *mut policy_mgr_psoc_priv_obj) -> u32 {
    let mut qdf_status: u32 = qdf_event_create((((&raw mut (*(pm_ctx)).connection_update_done_evt)) as *mut qdf_evt));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: init event failed\0".as_ptr()) as *const u8), ((b"policy_mgr_init_connection_update\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 5334
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_current_pref_hw_mode_dbs_2x2(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut num_connections: u32 = 0 as u32;
    let mut band1: u8 = 0 as u8;
    let mut band2: u8 = 0 as u8;
    let mut band3: u8 = 0 as u8;
    let mut hw_mode: policy_mgr_hw_mode_params = core::mem::zeroed::<policy_mgr_hw_mode_params>();
    let mut status: u32 = policy_mgr_get_current_hw_mode(psoc, (((&raw mut (hw_mode))) as *mut policy_mgr_hw_mode_params));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: policy_mgr_get_current_hw_mode failed\0".as_ptr()) as *const u8), ((b"policy_mgr_get_current_pref_hw_mode_dbs_2x2\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    num_connections = policy_mgr_get_connection_count(psoc);
    __qdf_trace_noop((((79 as i32)) as u32), ((b"chan[0]:%d chan[1]:%d chan[2]:%d num_connections:%d dbs:%d\0".as_ptr()) as *const u8), ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((2 as i32)) as isize))).freq, num_connections, (((hw_mode).dbs_cap) as i32));
    match ((num_connections) as i128) {
        1 => '__kf_sw_1: {
            band1 = ((wlan_reg_freq_to_band(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq)) as u8);
            if ((((band1) as i32)) == ((0 as i32))) {
                return (((1 as i32)) as u32);
            } else {
                return (0 as u32);
            }
        },
        2 => '__kf_sw_1: {
            band1 = ((wlan_reg_freq_to_band(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq)) as u8);
            band2 = ((wlan_reg_freq_to_band(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq)) as u8);
            if ((((((band1) as i32)) == ((0 as i32)))) || (((((band2) as i32)) == ((0 as i32))))) {
                if (!(((hw_mode).dbs_cap) != 0)) {
                    return (((1 as i32)) as u32);
                } else {
                    return (0 as u32);
                }
            } else {
                if ((((((band1) as i32)) == ((1 as i32)))) && (((((band2) as i32)) == ((1 as i32))))) {
                    if policy_mgr_are_sbs_chan(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq) {
                        if (!(((hw_mode).sbs_cap) != 0)) {
                            return (((6 as i32)) as u32);
                        } else {
                            return (0 as u32);
                        }
                    } else {
                        if ((((((hw_mode).sbs_cap) as i32)) != 0) || (((((hw_mode).dbs_cap) as i32)) != 0)) {
                            return (((4 as i32)) as u32);
                        } else {
                            return (0 as u32);
                        }
                    }
                } else {
                    return (0 as u32);
                }
            }
        },
        3 => '__kf_sw_1: {
            band1 = ((wlan_reg_freq_to_band(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq)) as u8);
            band2 = ((wlan_reg_freq_to_band(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq)) as u8);
            band3 = ((wlan_reg_freq_to_band(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((2 as i32)) as isize))).freq)) as u8);
            if ((((((((band1) as i32)) == ((0 as i32)))) || (((((band2) as i32)) == ((0 as i32)))))) || (((((band3) as i32)) == ((0 as i32))))) {
                if (!(((hw_mode).dbs_cap) != 0)) {
                    return (((1 as i32)) as u32);
                } else {
                    return (0 as u32);
                }
            } else {
                if ((((((((band1) as i32)) == ((1 as i32)))) && (((((band2) as i32)) == ((1 as i32)))))) && (((((band3) as i32)) == ((1 as i32))))) {
                    if (((((((policy_mgr_are_sbs_chan(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((2 as i32)) as isize))).freq)) as i32)) != 0) && ((((policy_mgr_are_sbs_chan(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((2 as i32)) as isize))).freq)) as i32)) != 0))) && ((((policy_mgr_are_sbs_chan(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq)) as i32)) != 0)) {
                        if (!(((hw_mode).sbs_cap) != 0)) {
                            return (((6 as i32)) as u32);
                        } else {
                            return (0 as u32);
                        }
                    } else {
                        if ((((((hw_mode).sbs_cap) as i32)) != 0) || (((((hw_mode).dbs_cap) as i32)) != 0)) {
                            return (((4 as i32)) as u32);
                        } else {
                            return (0 as u32);
                        }
                    }
                } else {
                    return (0 as u32);
                }
            }
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected num_connections value %d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_current_pref_hw_mode_dbs_2x2\0".as_ptr()) as *const u8), num_connections);
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 5431
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_current_pref_hw_mode_dbs_1x1(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut num_connections: u32 = 0 as u32;
    let mut band1: u8 = 0 as u8;
    let mut band2: u8 = 0 as u8;
    let mut band3: u8 = 0 as u8;
    let mut hw_mode: policy_mgr_hw_mode_params = core::mem::zeroed::<policy_mgr_hw_mode_params>();
    let mut status: u32 = 0 as u32;
    let mut next_action: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_current_pref_hw_mode_dbs_1x1\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    status = policy_mgr_get_current_hw_mode(psoc, (((&raw mut (hw_mode))) as *mut policy_mgr_hw_mode_params));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: policy_mgr_get_current_hw_mode failed\0".as_ptr()) as *const u8), ((b"policy_mgr_get_current_pref_hw_mode_dbs_1x1\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    num_connections = policy_mgr_get_connection_count(psoc);
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    __qdf_trace_noop((((79 as i32)) as u32), ((b"chan[0]:%d chan[1]:%d chan[2]:%d num_connections:%d dbs:%d\0".as_ptr()) as *const u8), ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((2 as i32)) as isize))).freq, num_connections, (((hw_mode).dbs_cap) as i32));
    match ((num_connections) as i128) {
        1 => '__kf_sw_1: {
            next_action = (0 as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            band1 = ((wlan_reg_freq_to_band(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq)) as u8);
            band2 = ((wlan_reg_freq_to_band(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq)) as u8);
            if ((((((band1) as i32)) == (((band2) as i32)))) && (((((hw_mode).dbs_cap) as i32)) != 0)) {
                next_action = (((5 as i32)) as u32);
            } else {
                if ((((((band1) as i32)) != (((band2) as i32)))) && ((!(((hw_mode).dbs_cap) != 0)))) {
                    next_action = (((2 as i32)) as u32);
                } else {
                    next_action = (0 as u32);
                }
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            band1 = ((wlan_reg_freq_to_band(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq)) as u8);
            band2 = ((wlan_reg_freq_to_band(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq)) as u8);
            band3 = ((wlan_reg_freq_to_band(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((2 as i32)) as isize))).freq)) as u8);
            if ((((((((band1) as i32)) == (((band2) as i32)))) && (((((band2) as i32)) == (((band3) as i32)))))) && (((((hw_mode).dbs_cap) as i32)) != 0)) {
                next_action = (((5 as i32)) as u32);
            } else {
                if ((((((((((band1) as i32)) != (((band2) as i32)))) || (((((band2) as i32)) != (((band3) as i32)))))) || (((((band1) as i32)) != (((band3) as i32)))))) && ((!(((hw_mode).dbs_cap) != 0)))) {
                    next_action = (((2 as i32)) as u32);
                } else {
                    next_action = (0 as u32);
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected num_connections value %d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_current_pref_hw_mode_dbs_1x1\0".as_ptr()) as *const u8), num_connections);
            next_action = (0 as u32);
            break '__kf_sw_1;
        },
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return next_action;
}

// source line 5510
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_current_pref_hw_mode_dual_dbs(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut next_action: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut preferred_dbs: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_current_pref_hw_mode_dual_dbs\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    next_action = policy_mgr_get_current_pref_hw_mode_dbs_1x1(psoc);
    qdf_trace_msg((((79 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: next_action %d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_current_pref_hw_mode_dual_dbs\0".as_ptr()) as *const u8), next_action);
    if ((next_action) != ((((2 as i32)) as u32))) {
        return next_action;
    }
    preferred_dbs = policy_mgr_get_preferred_dbs_action_table(psoc, (((255 as i32)) as u32), (0 as u32), (0 as u32));
    if ((preferred_dbs) == ((((10 as i32)) as u32))) {
        next_action = (((11 as i32)) as u32);
    } else {
        if ((preferred_dbs) == ((((12 as i32)) as u32))) {
            next_action = (((13 as i32)) as u32);
        } else {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DBS1 and DBS2 hw mode not supported\0".as_ptr()) as *const u8), ((b"policy_mgr_get_current_pref_hw_mode_dual_dbs\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
    }
    qdf_trace_msg((((79 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: preferred_dbs %d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_current_pref_hw_mode_dual_dbs\0".as_ptr()) as *const u8), next_action);
    return next_action;
}

// source line 5542
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_add_sap_mandatory_chan(mut psoc: *mut wlan_objmgr_psoc, mut ch_freq: u32) {
    let mut i: i32 = 0 as i32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_add_sap_mandatory_chan\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(pm_ctx)).sap_mandatory_channels_len))) { break '__kf_loop_1; }
            if ((ch_freq) == ((*((((&raw mut (*(pm_ctx)).sap_mandatory_channels)) as *mut u32)).wrapping_offset((i) as isize)))) {
                return;
            }
        }
    }
    if (((*(pm_ctx)).sap_mandatory_channels_len) >= ((((102 as i32)) as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mand list overflow (%u)\0".as_ptr()) as *const u8), ((b"policy_mgr_add_sap_mandatory_chan\0".as_ptr()) as *const u8), ch_freq);
        return;
    }
    (*((((&raw mut (*(pm_ctx)).sap_mandatory_channels)) as *mut u32)).wrapping_offset(({ let __lp = ((&raw mut (*(pm_ctx)).sap_mandatory_channels_len)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ch_freq;
}

// source line 5566
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_sap_mandatory_chan_list_len(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_sap_mandatory_chan_list_len\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return (*(pm_ctx)).sap_mandatory_channels_len;
}

// source line 5591
unsafe extern "C" fn policy_mgr_add_sap_mandatory_6ghz_chan(mut psoc: *mut wlan_objmgr_psoc) {
    let mut ch_freq_list: [u32; 102] = { let mut __init: [u32; 102] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut len: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut is_psd: bool = false;
    let mut tx_power: u16 = 0 as u16;
    let mut eirp_psd_power: u16 = 0 as u16;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_add_sap_mandatory_6ghz_chan\0".as_ptr()) as *const u8));
        return;
    }
    status = policy_mgr_get_valid_chans(psoc, (((&raw mut (ch_freq_list))) as *mut u32), (((&raw mut (len))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error in getting valid channels\0".as_ptr()) as *const u8), ((b"policy_mgr_add_sap_mandatory_6ghz_chan\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((((i) as u32)) < (len))) && (((i) < ((102 as i32)))))) && ((((*(pm_ctx)).sap_mandatory_channels_len) < ((((102 as i32)) as u32)))))) { break '__kf_loop_1; }
            if (!(wlan_reg_is_6ghz_chan_freq((((*((((&raw mut (ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize))) as u16)))) {
                continue '__kf_loop_1;
            }
            if wlan_reg_is_6ghz_psc_chan_freq((((*((((&raw mut (ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize))) as u16)) {
                status = wlan_reg_get_6g_chan_ap_power((*(pm_ctx)).pdev, (*((((&raw mut (ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize)), (((&raw mut (is_psd))) as *mut bool), (((((&raw mut (tx_power))) as *mut u16)) as *mut i16), (((((&raw mut (eirp_psd_power))) as *mut u16)) as *mut i16));
                if ((((status) != ((0 as u32)))) || ((!((tx_power) != 0)))) {
                    continue '__kf_loop_1;
                }
                (*((((&raw mut (*(pm_ctx)).sap_mandatory_channels)) as *mut u32)).wrapping_offset(({ let __lp = ((&raw mut (*(pm_ctx)).sap_mandatory_channels_len)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize));
            }
        }
    }
}

// source line 5638
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_dump_sap_mandatory(mut pm_ctx: *mut policy_mgr_psoc_priv_obj) {
    let mut chan_buff: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = (*(pm_ctx)).sap_mandatory_channels_len;
    let mut idx: u32 = 0 as u32;
    let mut num: u32 = (0 as u32);
    let mut buff_len: u32 = 0 as u32;
    if (!((len) != 0)) {
        return;
    }
    buff_len = (((((if ((len) < ((((102 as i32)) as u32))) { len } else { (((102 as i32)) as u32) })).wrapping_mul((((6 as i32)) as u32)))).wrapping_add((((1 as i32)) as u32)));
    chan_buff = ((__qdf_mem_malloc(((buff_len) as u64), ((b"policy_mgr_dump_sap_mandatory\0".as_ptr()) as *const u8), (((5647 as i32)) as u32))) as *mut u8);
    if (!(!(chan_buff).is_null())) {
        return;
    }
    {
        idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) < (len))) && (((idx) < ((((102 as i32)) as u32)))))) { break '__kf_loop_1; }
            { let __old = num; let __nv = __old.wrapping_add(((scnprintf((chan_buff).wrapping_offset((num) as isize), ((((buff_len).wrapping_sub(num))) as u64), ((b" %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(pm_ctx)).sap_mandatory_channels)) as *mut u32)).wrapping_offset((idx) as isize)))) as u32)); num = __nv; __nv };
        }
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"Mandatory SAP fav freq(%d):%s\0".as_ptr()) as *const u8), len, chan_buff);
    __qdf_mem_free(((chan_buff) as *mut core::ffi::c_void));
}

// source line 5670
unsafe extern "C" fn policy_mgr_init_sap_mandatory_chan_by_band(mut psoc: *mut wlan_objmgr_psoc, mut band_bitmap: u32) {
    let mut ch_freq_list: [u32; 102] = { let mut __init: [u32; 102] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut len: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_init_sap_mandatory_chan_by_band\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"band mask 0x%x\0".as_ptr()) as *const u8), band_bitmap);
    status = policy_mgr_get_valid_chans(psoc, (((&raw mut (ch_freq_list))) as *mut u32), (((&raw mut (len))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error in getting valid channels\0".as_ptr()) as *const u8), ((b"policy_mgr_init_sap_mandatory_chan_by_band\0".as_ptr()) as *const u8));
        return;
    }
    (*(pm_ctx)).sap_mandatory_channels_len = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < (len))) && (((i) < ((102 as i32)))))) { break '__kf_loop_1; }
            if wlan_reg_is_24ghz_ch_freq((*((((&raw mut (ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize))) {
                (*((((&raw mut (*(pm_ctx)).sap_mandatory_channels)) as *mut u32)).wrapping_offset(({ let __lp = ((&raw mut (*(pm_ctx)).sap_mandatory_channels_len)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (ch_freq_list))) as *mut u32)).wrapping_offset((i) as isize));
            }
        }
    }
    if (((((band_bitmap) as u64)) & ((2 as u64)))) != 0 {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_2; }
                policy_mgr_add_sap_mandatory_chan(psoc, (((*((((&raw const (sap_mand_5g_freq_list))) as *const u16)).wrapping_offset((i) as isize))) as u32));
            }
        }
    }
    if (((((band_bitmap) as u64)) & ((4 as u64)))) != 0 {
        policy_mgr_add_sap_mandatory_6ghz_chan(psoc);
    }
    policy_mgr_dump_sap_mandatory(pm_ctx);
}

// source line 5709
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_init_sap_mandatory_chan(mut psoc: *mut wlan_objmgr_psoc, mut org_ch_freq: u32) {
    if wlan_reg_is_5ghz_ch_freq(org_ch_freq) {
        policy_mgr_init_sap_mandatory_chan_by_band(psoc, (((3 as u64)) as u32));
        policy_mgr_add_sap_mandatory_chan(psoc, org_ch_freq);
    } else {
        if wlan_reg_is_6ghz_chan_freq(((org_ch_freq) as u16)) {
            policy_mgr_init_sap_mandatory_chan_by_band(psoc, (((7 as u64)) as u32));
        } else {
            policy_mgr_init_sap_mandatory_chan_by_band(psoc, (((1 as u64)) as u32));
        }
    }
}

// source line 5728
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_remove_sap_mandatory_chan(mut psoc: *mut wlan_objmgr_psoc, mut ch_freq: u32) {
    let mut ch_freq_list: [u32; 102] = { let mut __init: [u32; 102] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut num_chan: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_remove_sap_mandatory_chan\0".as_ptr()) as *const u8));
        return;
    }
    if (((*(pm_ctx)).sap_mandatory_channels_len) >= ((((102 as i32)) as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid channel len %d \0".as_ptr()) as *const u8), ((b"policy_mgr_remove_sap_mandatory_chan\0".as_ptr()) as *const u8), (*(pm_ctx)).sap_mandatory_channels_len);
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(pm_ctx)).sap_mandatory_channels_len))) { break '__kf_loop_1; }
            if ((ch_freq) == ((*((((&raw mut (*(pm_ctx)).sap_mandatory_channels)) as *mut u32)).wrapping_offset((i) as isize)))) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (ch_freq_list))) as *mut u32)).wrapping_offset(({ let __old = num_chan; let __nv = (__old).wrapping_add(1); num_chan = __nv; __old }) as isize)) = (*((((&raw mut (*(pm_ctx)).sap_mandatory_channels)) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    qdf_mem_zero((((((&raw mut (*(pm_ctx)).sap_mandatory_channels)) as *mut u32)) as *mut core::ffi::c_void), (((((((*(pm_ctx)).sap_mandatory_channels_len) as u64)).wrapping_mul((4u64)))) as u32));
    qdf_mem_copy((((((&raw mut (*(pm_ctx)).sap_mandatory_channels)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (ch_freq_list))) as *mut u32)) as *const core::ffi::c_void), ((((((num_chan) as u64)).wrapping_mul((4u64)))) as u32));
    (*(pm_ctx)).sap_mandatory_channels_len = num_chan;
}

