// ===========================================================================
// LAYER 1: Module Core Logic — target_if_reg
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/regulatory/src/target_if_reg.c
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
    pub static mut yasvara_id_regdb: bool = ((1 as i32)) != 0;
    pub static __param_str_yasvara_id_regdb: [u8; 17] = [121u8, 97u8, 115u8, 118u8, 97u8, 114u8, 97u8, 95u8, 105u8, 100u8, 95u8, 114u8, 101u8, 103u8, 100u8, 98u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_yasvara_id_regdb: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_yasvara_id_regdb))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_bool))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (yasvara_id_regdb))) as *mut bool)) as *mut core::ffi::c_void);
__init } };
    pub static mut yasvara_id_mapped: bool = false;
}
use __globals::yasvara_id_regdb;
use __globals::__param_str_yasvara_id_regdb;
use __globals::__param_yasvara_id_regdb;
use __globals::yasvara_id_mapped;

// source line 58
unsafe extern "C" fn tgt_if_regulatory_is_regdb_offloaded(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut reg_rx_ops: *mut wlan_lmac_if_reg_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_rx_ops);
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    reg_rx_ops = target_if_regulatory_get_rx_ops(psoc);
    if (!(!(reg_rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg_rx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_if_regulatory_is_regdb_offloaded\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!(!(wmi_handle).is_null())) {
        return ((0 as i32)) != 0;
    }
    if ((((*(reg_rx_ops)).reg_ignore_fw_reg_offload_ind).is_some()) && (((((((*(reg_rx_ops)).reg_ignore_fw_reg_offload_ind).unwrap_unchecked())(psoc)) as i32)) != 0)) {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"User disabled regulatory offload from ini\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((131 as i32)) as u32));
}

// source line 88
unsafe extern "C" fn tgt_if_regulatory_is_6ghz_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((190 as i32)) as u32));
}

// source line 105
unsafe extern "C" fn tgt_if_regulatory_is_5dot9_ghz_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((211 as i32)) as u32));
}

// source line 122
unsafe extern "C" fn tgt_if_regulatory_is_there_serv_ready_extn(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((92 as i32)) as u32));
}

// source line 140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_regulatory_get_rx_ops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_reg_rx_ops {
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = wlan_psoc_get_lmac_if_rxops(psoc);
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_regulatory_get_rx_ops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_rx_ops);
    }
    return (((&raw mut (*(rx_ops)).reg_rx_ops)) as *mut wlan_lmac_if_reg_rx_ops);
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_regulatory_get_tx_ops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_reg_tx_ops {
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_regulatory_get_tx_ops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    }
    return (((&raw mut (*(tx_ops)).reg_ops)) as *mut wlan_lmac_if_reg_tx_ops);
}

// source line 167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_reg_set_offloaded_info(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut reg_rx_ops: *mut wlan_lmac_if_reg_rx_ops = target_if_regulatory_get_rx_ops(psoc);
    if (!(!(reg_rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg_rx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_reg_set_offloaded_info\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((*(reg_rx_ops)).reg_set_regdb_offloaded).is_some() {
        (((*(reg_rx_ops)).reg_set_regdb_offloaded).unwrap_unchecked())(psoc, tgt_if_regulatory_is_regdb_offloaded(psoc));
    }
    if ((*(reg_rx_ops)).reg_set_11d_offloaded).is_some() {
        (((*(reg_rx_ops)).reg_set_11d_offloaded).unwrap_unchecked())(psoc, tgt_if_regulatory_is_11d_offloaded(psoc));
    }
    return (0 as u32);
}

// source line 189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_reg_set_6ghz_info(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut reg_rx_ops: *mut wlan_lmac_if_reg_rx_ops = target_if_regulatory_get_rx_ops(psoc);
    if (!(!(reg_rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg_rx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_reg_set_6ghz_info\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((*(reg_rx_ops)).reg_set_6ghz_supported).is_some() {
        (((*(reg_rx_ops)).reg_set_6ghz_supported).unwrap_unchecked())(psoc, tgt_if_regulatory_is_6ghz_supported(psoc));
    }
    return (0 as u32);
}

// source line 207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_reg_set_5dot9_ghz_info(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut reg_rx_ops: *mut wlan_lmac_if_reg_rx_ops = target_if_regulatory_get_rx_ops(psoc);
    if (!(!(reg_rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg_rx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_reg_set_5dot9_ghz_info\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((*(reg_rx_ops)).reg_set_5dot9_ghz_supported).is_some() {
        (((*(reg_rx_ops)).reg_set_5dot9_ghz_supported).unwrap_unchecked())(psoc, tgt_if_regulatory_is_5dot9_ghz_supported(psoc));
    }
    return (0 as u32);
}

// source line 226
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_reg_is_reg_cc_ext_event_host_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut reg_tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut reg_ext_cc_supp: bool = ((0 as i32)) != 0;
    reg_tx_ops = target_if_regulatory_get_tx_ops(psoc);
    if (!(!(reg_tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg_tx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_reg_is_reg_cc_ext_event_host_supported\0".as_ptr()) as *const u8));
        return reg_ext_cc_supp;
    }
    if ((*(reg_tx_ops)).register_master_ext_handler).is_some() {
        reg_ext_cc_supp = ((1 as i32)) != 0;
    }
    return reg_ext_cc_supp;
}

// source line 273
unsafe extern "C" fn yasvara_is_alpha2(mut a: *const u8, mut cc: *const u8) -> bool {
    return (((((((*(a).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((((*(cc).wrapping_offset(((0 as i32)) as isize))) as i32)))) && ((((((*(a).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((((*(cc).wrapping_offset(((1 as i32)) as isize))) as i32)))));
}

// source line 282
unsafe extern "C" fn yasvara_trim_rules(mut rules: *mut cur_reg_rule, mut n: u32, mut ranges: *mut [u16; 2], mut num_ranges: i32, mut max_dbm: u8, mut max_bw: u16) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut out: u32 = (0 as u32);
    let mut r: i32 = 0 as i32;
    if (!(!(rules).is_null())) {
        return (0 as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (n))) { break '__kf_loop_1; }
            let mut rule: cur_reg_rule = (*(rules).wrapping_offset((i) as isize));
            {
                r = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = r; let __nv = (__old).wrapping_add(1); r = __nv; __old }; }
                    if !(((r) < (num_ranges))) { break '__kf_loop_2; }
                    let mut start: u16 = (({ let mut __UNIQUE_ID_x__1182: u16 = (rule).start_freq;
let mut __UNIQUE_ID_y__1183: u16 = (*(((((ranges).wrapping_offset((r) as isize))) as *const u16)).wrapping_offset(((0 as i32)) as isize));
(if ((((__UNIQUE_ID_x__1182) as i32)) > (((__UNIQUE_ID_y__1183) as i32))) { ((__UNIQUE_ID_x__1182) as i32) } else { ((__UNIQUE_ID_y__1183) as i32) }) }) as u16);
                    let mut end: u16 = (({ let mut __UNIQUE_ID_x__1184: u16 = (rule).end_freq;
let mut __UNIQUE_ID_y__1185: u16 = (*(((((ranges).wrapping_offset((r) as isize))) as *const u16)).wrapping_offset(((1 as i32)) as isize));
(if ((((__UNIQUE_ID_x__1184) as i32)) < (((__UNIQUE_ID_y__1185) as i32))) { ((__UNIQUE_ID_x__1184) as i32) } else { ((__UNIQUE_ID_y__1185) as i32) }) }) as u16);
                    if ((((end) as i32)) < (((((start) as i32)).wrapping_add((20 as i32))))) {
                        continue '__kf_loop_2;
                    }
                    if ((out) >= (n)) {
                        break '__kf_loop_2;
                    }
                    (*(rules).wrapping_offset((out) as isize)) = rule;
                    ((*(rules).wrapping_offset((out) as isize))).start_freq = start;
                    ((*(rules).wrapping_offset((out) as isize))).end_freq = end;
                    ((*(rules).wrapping_offset((out) as isize))).reg_power = (({ let mut __UNIQUE_ID_x__1186: u8 = (rule).reg_power;
let mut __UNIQUE_ID_y__1187: u8 = max_dbm;
(if ((((__UNIQUE_ID_x__1186) as i32)) < (((__UNIQUE_ID_y__1187) as i32))) { ((__UNIQUE_ID_x__1186) as i32) } else { ((__UNIQUE_ID_y__1187) as i32) }) }) as u8);
                    ((*(rules).wrapping_offset((out) as isize))).max_bw = (({ let mut __UNIQUE_ID_x__1188: u16 = (rule).max_bw;
let mut __UNIQUE_ID_y__1189: u16 = max_bw;
(if ((((__UNIQUE_ID_x__1188) as i32)) < (((__UNIQUE_ID_y__1189) as i32))) { ((__UNIQUE_ID_x__1188) as i32) } else { ((__UNIQUE_ID_y__1189) as i32) }) }) as u16);
                    { let __old = out; let __nv = (__old).wrapping_add(1); out = __nv; __old };
                }
            }
        }
    }
    return out;
}

// source line 316
unsafe extern "C" fn yasvara_trim_5g(mut info: *mut cur_regulatory_info) {
    static low: [[u16; 2]; 1] = unsafe { { let mut __init: [[u16; 2]; 1] = core::mem::zeroed();
__init[0][0] = (((5150 as i32)) as u16);
__init[0][1] = (((5350 as i32)) as u16);
__init } };
    static high: [[u16; 2]; 1] = unsafe { { let mut __init: [[u16; 2]; 1] = core::mem::zeroed();
__init[0][0] = (((5725 as i32)) as u16);
__init[0][1] = (((5825 as i32)) as u16);
__init } };
    let mut rules: *mut cur_reg_rule = (*(info)).reg_rules_5g_ptr;
    let mut i: u32 = 0 as u32;
    let mut n: u32 = (*(info)).num_5g_reg_rules;
    let mut out: u32 = (0 as u32);
    if (!(!(rules).is_null())) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (n))) { break '__kf_loop_1; }
            let mut rule: cur_reg_rule = (*(rules).wrapping_offset((i) as isize));
            let mut got: u32 = yasvara_trim_rules((((&raw mut (rule))) as *mut cur_reg_rule), (((1 as i32)) as u32), (((&raw const (low))) as *mut [u16; 2]), (1 as i32), (((23 as i32)) as u8), (((80 as i32)) as u16));
            if (!((got) != 0)) {
                rule = (*(rules).wrapping_offset((i) as isize));
                got = yasvara_trim_rules((((&raw mut (rule))) as *mut cur_reg_rule), (((1 as i32)) as u32), (((&raw const (high))) as *mut [u16; 2]), (1 as i32), (((255 as i32)) as u8), (((80 as i32)) as u16));
            }
            if (got) != 0 {
                (*(rules).wrapping_offset(({ let __old = out; let __nv = (__old).wrapping_add(1); out = __nv; __old }) as isize)) = rule;
            }
        }
    }
    (*(info)).num_5g_reg_rules = out;
    (*(info)).max_bw_5g = { let mut __UNIQUE_ID_x__1190: u32 = (*(info)).max_bw_5g;
let mut __UNIQUE_ID_y__1191: u32 = (((80 as i32)) as u32);
(if ((__UNIQUE_ID_x__1190) < (__UNIQUE_ID_y__1191)) { __UNIQUE_ID_x__1190 } else { __UNIQUE_ID_y__1191 }) };
}

// source line 349
unsafe extern "C" fn yasvara_trim_6g(mut info: *mut cur_regulatory_info) {
    static band: [[u16; 2]; 1] = unsafe { { let mut __init: [[u16; 2]; 1] = core::mem::zeroed();
__init[0][0] = (((5925 as i32)) as u16);
__init[0][1] = (((6425 as i32)) as u16);
__init } };
    let mut ap: i32 = 0 as i32;
    let mut cl: i32 = 0 as i32;
    {
        ap = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ap; let __nv = (__old).wrapping_add(1); ap = __nv; __old }; }
            if !(((ap) < ((4 as i32)))) { break '__kf_loop_1; }
            let mut cap: u8 = 0 as u8;
            if ((ap) == ((1 as i32))) {
                cap = (0 as u8);
            } else {
                if ((ap) == ((2 as i32))) {
                    cap = (((14 as i32)) as u8);
                } else {
                    cap = (((23 as i32)) as u8);
                }
            }
            if (!((cap) != 0)) {
                (*((((&raw mut (*(info)).num_6g_reg_rules_ap)) as *mut u32)).wrapping_offset((ap) as isize)) = (0 as u32);
                {
                    cl = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cl; let __nv = (__old).wrapping_add(1); cl = __nv; __old }; }
                        if !(((cl) < ((2 as i32)))) { break '__kf_loop_2; }
                        (*((((((((&raw mut (*(info)).num_6g_reg_rules_client)) as *mut [u32; 2])).wrapping_offset((ap) as isize))) as *mut u32)).wrapping_offset((cl) as isize)) = (0 as u32);
                    }
                }
                continue '__kf_loop_1;
            }
            (*((((&raw mut (*(info)).num_6g_reg_rules_ap)) as *mut u32)).wrapping_offset((ap) as isize)) = yasvara_trim_rules((*((((&raw mut (*(info)).reg_rules_6g_ap_ptr)) as *mut *mut cur_reg_rule)).wrapping_offset((ap) as isize)), (*((((&raw mut (*(info)).num_6g_reg_rules_ap)) as *mut u32)).wrapping_offset((ap) as isize)), (((&raw const (band))) as *mut [u16; 2]), (1 as i32), cap, (((160 as i32)) as u16));
            (*((((&raw mut (*(info)).max_bw_6g_ap)) as *mut u32)).wrapping_offset((ap) as isize)) = { let mut __UNIQUE_ID_x__1192: u32 = (*((((&raw mut (*(info)).max_bw_6g_ap)) as *mut u32)).wrapping_offset((ap) as isize));
let mut __UNIQUE_ID_y__1193: u32 = (((160 as i32)) as u32);
(if ((__UNIQUE_ID_x__1192) < (__UNIQUE_ID_y__1193)) { __UNIQUE_ID_x__1192 } else { __UNIQUE_ID_y__1193 }) };
            {
                cl = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = cl; let __nv = (__old).wrapping_add(1); cl = __nv; __old }; }
                    if !(((cl) < ((2 as i32)))) { break '__kf_loop_3; }
                    (*((((((((&raw mut (*(info)).num_6g_reg_rules_client)) as *mut [u32; 2])).wrapping_offset((ap) as isize))) as *mut u32)).wrapping_offset((cl) as isize)) = yasvara_trim_rules((*((((((((&raw mut (*(info)).reg_rules_6g_client_ptr)) as *mut [*mut cur_reg_rule; 2])).wrapping_offset((ap) as isize))) as *mut *mut cur_reg_rule)).wrapping_offset((cl) as isize)), (*((((((((&raw mut (*(info)).num_6g_reg_rules_client)) as *mut [u32; 2])).wrapping_offset((ap) as isize))) as *mut u32)).wrapping_offset((cl) as isize)), (((&raw const (band))) as *mut [u16; 2]), (1 as i32), cap, (((160 as i32)) as u16));
                    (*((((((((&raw mut (*(info)).max_bw_6g_client)) as *mut [u32; 2])).wrapping_offset((ap) as isize))) as *mut u32)).wrapping_offset((cl) as isize)) = { let mut __UNIQUE_ID_x__1194: u32 = (*((((((((&raw mut (*(info)).max_bw_6g_client)) as *mut [u32; 2])).wrapping_offset((ap) as isize))) as *mut u32)).wrapping_offset((cl) as isize));
let mut __UNIQUE_ID_y__1195: u32 = (((160 as i32)) as u32);
(if ((__UNIQUE_ID_x__1194) < (__UNIQUE_ID_y__1195)) { __UNIQUE_ID_x__1194 } else { __UNIQUE_ID_y__1195 }) };
                }
            }
        }
    }
}

// source line 389
unsafe extern "C" fn yasvara_fixup_id(mut info: *mut cur_regulatory_info, mut ext: bool) {
    if (((!(yasvara_id_mapped))) || ((!(yasvara_is_alpha2((((((&raw mut (*(info)).alpha2)) as *mut u8)) as *const u8), ((b"SG\0".as_ptr()) as *const u8)))))) {
        return;
    }
    yasvara_trim_5g(info);
    if ext {
        yasvara_trim_6g(info);
    }
    (*((((&raw mut (*(info)).alpha2)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((73 as i32)) as u8);
    (*((((&raw mut (*(info)).alpha2)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((68 as i32)) as u8);
    (*(info)).ctry_code = (((360 as i32)) as u16);
    qdf_trace_msg((((73 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Yasvara: ID rules applied (%u 5 GHz rules)\0".as_ptr()) as *const u8), ((b"yasvara_fixup_id\0".as_ptr()) as *const u8), (*(info)).num_5g_reg_rules);
}

// source line 412
unsafe extern "C" fn tgt_reg_chan_list_update_handler(mut handle: *mut core::ffi::c_void, mut event_buf: *mut u8, mut len: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut reg_rx_ops: *mut wlan_lmac_if_reg_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_rx_ops);
    let mut reg_info: *mut cur_regulatory_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cur_regulatory_info);
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut ret_val: i32 = 0 as i32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_clean: {
        ret_val = (0 as i32);
        __qdf_trace_noop((((73 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        psoc = target_if_get_psoc_from_scn_hdl(handle);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc ptr is NULL\0".as_ptr()) as *const u8), ((b"tgt_reg_chan_list_update_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        reg_rx_ops = target_if_regulatory_get_rx_ops(psoc);
        if (!(!(reg_rx_ops).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg_rx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_reg_chan_list_update_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (!(((*(reg_rx_ops)).master_list_handler).is_some())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: master_list_handler is NULL\0".as_ptr()) as *const u8), ((b"tgt_reg_chan_list_update_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid wmi handle\0".as_ptr()) as *const u8), ((b"tgt_reg_chan_list_update_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        reg_info = ((__qdf_mem_malloc((376u64), ((b"tgt_reg_chan_list_update_handler\0".as_ptr()) as *const u8), (((447 as i32)) as u32))) as *mut cur_regulatory_info);
        if (!(!(reg_info).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        if ((wmi_extract_reg_chan_list_update_event(wmi_handle, event_buf, reg_info, len)) != ((0 as u32))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Extraction of channel list event failed\0".as_ptr()) as *const u8), ((b"tgt_reg_chan_list_update_handler\0".as_ptr()) as *const u8));
            ret_val = ((14 as i32)).wrapping_neg();
            break '__lbl_clean;
        }
        if (((((*(reg_info)).phy_id) as i32)) >= ((3 as i32))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: phy_id %d is out of bounds\0".as_ptr()) as *const u8), ((b"tgt_reg_chan_list_update_handler\0".as_ptr()) as *const u8), (((*(reg_info)).phy_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            ret_val = ((14 as i32)).wrapping_neg();
            break '__lbl_clean;
        }
        (*(reg_info)).psoc = psoc;
        yasvara_fixup_id(reg_info, ((0 as i32)) != 0);
        status = (((*(reg_rx_ops)).master_list_handler).unwrap_unchecked())(reg_info);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to process master channel list handler\0".as_ptr()) as *const u8), ((b"tgt_reg_chan_list_update_handler\0".as_ptr()) as *const u8));
            ret_val = ((14 as i32)).wrapping_neg();
        }
    } // label: clean
    __qdf_mem_free((((*(reg_info)).reg_rules_2g_ptr) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(reg_info)).reg_rules_5g_ptr) as *mut core::ffi::c_void));
    __qdf_mem_free(((reg_info) as *mut core::ffi::c_void));
    __qdf_trace_noop((((73 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret_val;
    0 as i32
}

// source line 493
unsafe extern "C" fn tgt_if_regulatory_register_master_list_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    return wmi_unified_register_event_handler(wmi_handle, (((146 as i32)) as u32), Some(tgt_reg_chan_list_update_handler), (0 as u8));
}

// source line 514
unsafe extern "C" fn tgt_if_regulatory_unregister_master_list_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    return wmi_unified_unregister_event_handler(wmi_handle, (((146 as i32)) as u32));
}

// source line 533
unsafe extern "C" fn tgt_reg_mem_free_fcc_rules(mut reg_info: *mut cur_regulatory_info) {
    __qdf_mem_free((((*(reg_info)).fcc_rules_ptr) as *mut core::ffi::c_void));
}

// source line 544
unsafe extern "C" fn tgt_reg_mem_free_addn_reg_rules_order(mut reg_info: *mut cur_regulatory_info) {
    if !((*(reg_info)).addn_reg_rule_order).is_null() {
        __qdf_mem_free((((*(reg_info)).addn_reg_rule_order) as *mut core::ffi::c_void));
    }
}

// source line 570
unsafe extern "C" fn tgt_reg_chan_list_ext_update_handler(mut handle: *mut core::ffi::c_void, mut event_buf: *mut u8, mut len: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut reg_rx_ops: *mut wlan_lmac_if_reg_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_rx_ops);
    let mut reg_info: *mut cur_regulatory_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cur_regulatory_info);
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut ret_val: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_clean: {
        ret_val = (0 as i32);
        __qdf_trace_noop((((73 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        psoc = target_if_get_psoc_from_scn_hdl(handle);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc ptr is NULL\0".as_ptr()) as *const u8), ((b"tgt_reg_chan_list_ext_update_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        reg_rx_ops = target_if_regulatory_get_rx_ops(psoc);
        if (!(!(reg_rx_ops).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg_rx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_reg_chan_list_ext_update_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (!(((*(reg_rx_ops)).master_list_ext_handler).is_some())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: master_list_ext_handler is NULL\0".as_ptr()) as *const u8), ((b"tgt_reg_chan_list_ext_update_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid wmi handle\0".as_ptr()) as *const u8), ((b"tgt_reg_chan_list_ext_update_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        reg_info = ((__qdf_mem_malloc((376u64), ((b"tgt_reg_chan_list_ext_update_handler\0".as_ptr()) as *const u8), (((607 as i32)) as u32))) as *mut cur_regulatory_info);
        if (!(!(reg_info).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        status = wmi_extract_reg_chan_list_ext_update_event(wmi_handle, event_buf, reg_info, len);
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Extraction of ext channel list event failed\0".as_ptr()) as *const u8), ((b"tgt_reg_chan_list_ext_update_handler\0".as_ptr()) as *const u8));
            ret_val = ((14 as i32)).wrapping_neg();
            break '__lbl_clean;
        }
        if (((((*(reg_info)).phy_id) as i32)) >= ((3 as i32))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: phy_id %d is out of bounds\0".as_ptr()) as *const u8), ((b"tgt_reg_chan_list_ext_update_handler\0".as_ptr()) as *const u8), (((*(reg_info)).phy_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            ret_val = ((14 as i32)).wrapping_neg();
            break '__lbl_clean;
        }
        (*(reg_info)).psoc = psoc;
        yasvara_fixup_id(reg_info, ((1 as i32)) != 0);
        status = (((*(reg_rx_ops)).master_list_ext_handler).unwrap_unchecked())(reg_info);
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to process master ext channel list handler\0".as_ptr()) as *const u8), ((b"tgt_reg_chan_list_ext_update_handler\0".as_ptr()) as *const u8));
            ret_val = ((14 as i32)).wrapping_neg();
        }
    } // label: clean
    __qdf_mem_free((((*(reg_info)).reg_rules_2g_ptr) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(reg_info)).reg_rules_5g_ptr) as *mut core::ffi::c_void));
    tgt_reg_mem_free_fcc_rules(reg_info);
    tgt_reg_mem_free_addn_reg_rules_order(reg_info);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            __qdf_mem_free((((*((((&raw mut (*(reg_info)).reg_rules_6g_ap_ptr)) as *mut *mut cur_reg_rule)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
            __qdf_mem_free((((*((((((((&raw mut (*(reg_info)).reg_rules_6g_client_ptr)) as *mut [*mut cur_reg_rule; 2])).wrapping_offset((i) as isize))) as *mut *mut cur_reg_rule)).wrapping_offset(((0 as i32)) as isize))) as *mut core::ffi::c_void));
            __qdf_mem_free((((*((((((((&raw mut (*(reg_info)).reg_rules_6g_client_ptr)) as *mut [*mut cur_reg_rule; 2])).wrapping_offset((i) as isize))) as *mut *mut cur_reg_rule)).wrapping_offset(((1 as i32)) as isize))) as *mut core::ffi::c_void));
        }
    }
    __qdf_mem_free(((reg_info) as *mut core::ffi::c_void));
    __qdf_trace_noop((((73 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret_val;
    0 as i32
}

// source line 665
unsafe extern "C" fn tgt_if_regulatory_register_master_list_ext_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    return wmi_unified_register_event_handler(wmi_handle, (((147 as i32)) as u32), Some(tgt_reg_chan_list_ext_update_handler), (0 as u8));
}

// source line 686
unsafe extern "C" fn tgt_if_regulatory_unregister_master_list_ext_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    return wmi_unified_unregister_event_handler(wmi_handle, (((147 as i32)) as u32));
}

// source line 827
unsafe extern "C" fn tgt_if_regulatory_set_country_code(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    let mut cc: *mut set_country = ((arg) as *mut set_country);
    let mut mapped: set_country = core::mem::zeroed::<set_country>();
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    yasvara_id_mapped = (((((((yasvara_id_regdb) as i32)) != 0) && (!(cc).is_null()))) && ((((yasvara_is_alpha2((((((&raw mut (*(cc)).country)) as *mut u8)) as *const u8), ((b"ID\0".as_ptr()) as *const u8))) as i32)) != 0));
    if yasvara_id_mapped {
        mapped = (*(cc));
        (*((((&raw mut (mapped).country)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((83 as i32)) as u8);
        (*((((&raw mut (mapped).country)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((71 as i32)) as u8);
        return wmi_unified_set_country_cmd_send(wmi_handle, (((&raw mut (mapped))) as *mut set_country));
    }
    return wmi_unified_set_country_cmd_send(wmi_handle, ((arg) as *mut set_country));
}

// source line 858
unsafe extern "C" fn tgt_if_regulatory_set_user_country_code(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8, mut rd: *mut cc_regdmn_s) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut status: u32 = 0 as u32;
    '__lbl_free_pdevref: {
        pdev = wlan_objmgr_get_pdev_by_id(psoc, pdev_id, (((22 as i32)) as u32));
        wmi_handle = get_wmi_unified_hdl_from_pdev(pdev);
        if (!(!(wmi_handle).is_null())) {
            status = (((16 as i32)) as u32);
            break '__lbl_free_pdevref;
        }
        status = wmi_unified_set_user_country_code_cmd_send(wmi_handle, pdev_id, rd);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set user country code failed,status %d\0".as_ptr()) as *const u8), ((b"tgt_if_regulatory_set_user_country_code\0".as_ptr()) as *const u8), status);
        }
    } // label: free_pdevref
    wlan_objmgr_pdev_release_ref(pdev, (((22 as i32)) as u32));
    return status;
    0 as u32
}

// source line 886
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_if_regulatory_modify_freq_range(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut reg_cap: *mut wlan_psoc_host_hal_reg_capabilities_ext = ucfg_reg_get_hal_reg_cap(psoc);
    if (!(!(reg_cap).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg cap is NULL\0".as_ptr()) as *const u8), ((b"tgt_if_regulatory_modify_freq_range\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(((((*(reg_cap)).wireless_modes) & ((1 as u64)))) != 0)) {
        (*(reg_cap)).low_5ghz_chan = (0 as u32);
        (*(reg_cap)).high_5ghz_chan = (0 as u32);
    }
    if (!(((((*(reg_cap)).wireless_modes) & ((12 as u64)))) != 0)) {
        (*(reg_cap)).low_2ghz_chan = (0 as u32);
        (*(reg_cap)).high_2ghz_chan = (0 as u32);
    }
    __qdf_trace_noop((((73 as i32)) as u32), ((b"phy_id = %d - low_2ghz_chan = %d high_2ghz_chan = %d low_5ghz_chan = %d high_5ghz_chan = %d\0".as_ptr()) as *const u8), (*(reg_cap)).phy_id, (*(reg_cap)).low_2ghz_chan, (*(reg_cap)).high_2ghz_chan, (*(reg_cap)).low_5ghz_chan, (*(reg_cap)).high_5ghz_chan);
    return (0 as u32);
}

// source line 926
unsafe extern "C" fn tgt_if_regulatory_send_ctl_info(mut psoc: *mut wlan_objmgr_psoc, mut params: *mut reg_ctl_params) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    return wmi_unified_send_regdomain_info_to_fw_cmd(wmi_handle, (*(params)).regd, (*(params)).regd_2g, (*(params)).regd_5g, (*(params)).ctl_2g, (*(params)).ctl_5g);
}

// source line 958
unsafe extern "C" fn tgt_if_regulatory_get_phy_id_from_pdev_id(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8, mut phy_id: *mut u8) -> u32 {
    let mut tgt_if_handle: *mut target_psoc_info = (*(psoc)).tgt_if_handle;
    let mut ret: u8 = 0 as u8;
    if ((((pdev_id) as i32)) >= ((1 as i32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev_id is greater than WLAN_UMAC_MAX_PDEVS\0".as_ptr()) as *const u8), ((b"tgt_if_regulatory_get_phy_id_from_pdev_id\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(phy_id)) = pdev_id;
    if (!(((!(tgt_if_handle).is_null()) && ((((((*(tgt_if_handle)).info).is_pdevid_to_phyid_map) as i32)) != 0)))) {
        return (0 as u32);
    }
    ret = (*((((&raw mut ((*(tgt_if_handle)).info).pdev_id_to_phy_id_map)) as *mut u8)).wrapping_offset((pdev_id) as isize));
    if ((((ret) as i32)) < ((3 as i32))) {
        (*(phy_id)) = ret;
    } else {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: phy_id is greater than PSOC_MAX_PHY_REG_CAP\0".as_ptr()) as *const u8), ((b"tgt_if_regulatory_get_phy_id_from_pdev_id\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 996
unsafe extern "C" fn tgt_if_regulatory_get_pdev_id_from_phy_id(mut psoc: *mut wlan_objmgr_psoc, mut phy_id: u8, mut pdev_id: *mut u8) -> u32 {
    let mut tgt_if_handle: *mut target_psoc_info = (*(psoc)).tgt_if_handle;
    let mut i: u8 = 0 as u8;
    if ((((phy_id) as i32)) >= ((3 as i32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: phy_id is greater than PSOC_MAX_PHY_REG_CAP\0".as_ptr()) as *const u8), ((b"tgt_if_regulatory_get_pdev_id_from_phy_id\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(pdev_id)) = phy_id;
    if (!(((!(tgt_if_handle).is_null()) && ((((((*(tgt_if_handle)).info).is_pdevid_to_phyid_map) as i32)) != 0)))) {
        return (0 as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((1 as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut ((*(tgt_if_handle)).info).pdev_id_to_phy_id_map)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == (((phy_id) as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) as i32)) < ((1 as i32))) {
        (*(pdev_id)) = i;
    } else {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev_id is greater than WLAN_UMAC_MAX_PDEVS\0".as_ptr()) as *const u8), ((b"tgt_if_regulatory_get_pdev_id_from_phy_id\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1030
unsafe extern "C" fn target_if_register_master_ext_handler(mut reg_ops: *mut wlan_lmac_if_reg_tx_ops) {
    (*(reg_ops)).register_master_ext_handler = Some(tgt_if_regulatory_register_master_list_ext_handler);
    (*(reg_ops)).unregister_master_ext_handler = Some(tgt_if_regulatory_unregister_master_list_ext_handler);
}

// source line 1065
unsafe extern "C" fn target_if_register_afc_event_handler(mut reg_ops: *mut wlan_lmac_if_reg_tx_ops) {
}

// source line 1070
unsafe extern "C" fn target_if_register_acs_trigger_for_afc(mut reg_ops: *mut wlan_lmac_if_reg_tx_ops) {
}

// source line 1093
unsafe extern "C" fn tgt_if_regulatory_set_tpc_power(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut param: *mut reg_tpc_power_info) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut pdev_id: u8 = 0 as u8;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = 0 as u32;
    '__lbl_free_pdevref: {
        pdev_id = ((wlan_get_pdev_id_from_vdev_id(psoc, vdev_id, (((22 as i32)) as u32))) as u8);
        pdev = wlan_objmgr_get_pdev_by_id(psoc, pdev_id, (((22 as i32)) as u32));
        wmi_handle = get_wmi_unified_hdl_from_pdev(pdev);
        if (!(!(wmi_handle).is_null())) {
            status = (((16 as i32)) as u32);
            break '__lbl_free_pdevref;
        }
        status = wmi_unified_send_set_tpc_power_cmd(wmi_handle, vdev_id, param);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send tpc power cmd failed, status: %d\0".as_ptr()) as *const u8), ((b"tgt_if_regulatory_set_tpc_power\0".as_ptr()) as *const u8), status);
        }
    } // label: free_pdevref
    wlan_objmgr_pdev_release_ref(pdev, (((22 as i32)) as u32));
    return status;
    0 as u32
}

// source line 1173
unsafe extern "C" fn tgt_if_register_afc_callback(mut reg_ops: *mut wlan_lmac_if_reg_tx_ops) {
}

// source line 1187
unsafe extern "C" fn tgt_if_regulatory_is_ext_tpc_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((232 as i32)) as u32));
}

// source line 1198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_regulatory_set_ext_tpc(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut reg_rx_ops: *mut wlan_lmac_if_reg_rx_ops = target_if_regulatory_get_rx_ops(psoc);
    if (!(!(reg_rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg_rx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_regulatory_set_ext_tpc\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((*(reg_rx_ops)).reg_set_ext_tpc_supported).is_some() {
        (((*(reg_rx_ops)).reg_set_ext_tpc_supported).unwrap_unchecked())(psoc, tgt_if_regulatory_is_ext_tpc_supported(psoc));
    }
    return (0 as u32);
}

// source line 1251
unsafe extern "C" fn tgt_if_regulatory_is_lower_6g_edge_ch_supp(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((237 as i32)) as u32));
}

// source line 1270
unsafe extern "C" fn tgt_if_regulatory_is_upper_6g_edge_ch_disabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((238 as i32)) as u32));
}

// source line 1282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_reg_set_lower_6g_edge_ch_info(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut reg_rx_ops: *mut wlan_lmac_if_reg_rx_ops = target_if_regulatory_get_rx_ops(psoc);
    if (!(!(reg_rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg_rx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_reg_set_lower_6g_edge_ch_info\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((*(reg_rx_ops)).reg_set_lower_6g_edge_ch_supp).is_some() {
        (((*(reg_rx_ops)).reg_set_lower_6g_edge_ch_supp).unwrap_unchecked())(psoc, tgt_if_regulatory_is_lower_6g_edge_ch_supp(psoc));
    }
    return (0 as u32);
}

// source line 1301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_reg_set_disable_upper_6g_edge_ch_info(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut reg_rx_ops: *mut wlan_lmac_if_reg_rx_ops = target_if_regulatory_get_rx_ops(psoc);
    if (!(!(reg_rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg_rx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_reg_set_disable_upper_6g_edge_ch_info\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((*(reg_rx_ops)).reg_set_disable_upper_6g_edge_ch_supp).is_some() {
        (((*(reg_rx_ops)).reg_set_disable_upper_6g_edge_ch_supp).unwrap_unchecked())(psoc, tgt_if_regulatory_is_upper_6g_edge_ch_disabled(psoc));
    }
    return (0 as u32);
}

// source line 1327
unsafe extern "C" fn tgt_if_regulatory_is_both_psd_eirp_support_for_sp(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((307 as i32)) as u32));
}

// source line 1339
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_set_regulatory_is_both_psd_eirp_support_for_sp(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut reg_rx_ops: *mut wlan_lmac_if_reg_rx_ops = target_if_regulatory_get_rx_ops(psoc);
    if (!(!(reg_rx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg_rx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_set_regulatory_is_both_psd_eirp_support_for_sp\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((*(reg_rx_ops)).reg_set_both_psd_eirp_support).is_some() {
        (((*(reg_rx_ops)).reg_set_both_psd_eirp_support).unwrap_unchecked())(psoc, tgt_if_regulatory_is_both_psd_eirp_support_for_sp(psoc));
    }
    return (0 as u32);
}

// source line 1469
unsafe extern "C" fn tgt_if_reg_is_chip_11be_cap(mut psoc: *mut wlan_objmgr_psoc, mut phy_id: u16) -> bool {
    let mut mac_phy_cap_arr: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut mac_phy_cap: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut pdev_id: u8 = 0 as u8;
    let mut reg_tx_ops: *mut wlan_lmac_if_reg_tx_ops = target_if_regulatory_get_tx_ops(psoc);
    if (!(!(reg_tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg_tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_if_reg_is_chip_11be_cap\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((*(reg_tx_ops)).get_pdev_id_from_phy_id).is_some() {
        (((*(reg_tx_ops)).get_pdev_id_from_phy_id).unwrap_unchecked())(psoc, ((phy_id) as u8), (((&raw mut (pdev_id))) as *mut u8));
    } else {
        pdev_id = ((phy_id) as u8);
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
    if !(tgt_hdl).is_null() {
        mac_phy_cap_arr = target_psoc_get_mac_phy_cap(tgt_hdl);
        if (!(!(mac_phy_cap_arr).is_null())) {
            return ((0 as i32)) != 0;
        }
        mac_phy_cap = ((((mac_phy_cap_arr).wrapping_offset((pdev_id) as isize))) as *mut wlan_psoc_host_mac_phy_caps);
        if ((!(mac_phy_cap).is_null()) && ((((wlan_psoc_host_mac_phy_caps::__bf_get_supports_11be(((mac_phy_cap) as *const wlan_psoc_host_mac_phy_caps))) as i32)) != 0)) {
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1509
unsafe extern "C" fn tgt_rate_to_power_complete_handler(mut handle: *mut core::ffi::c_void, mut event_buf: *mut u8, mut len: u32) -> i32 {
    let mut ret_val: i32 = 0 as i32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut reg_rx_ops: *mut wlan_lmac_if_reg_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_rx_ops);
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut update_status_obj: *mut r2p_table_update_status_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut r2p_table_update_status_obj);
    let mut pdev_id: u32 = 0 as u32;
    '__lbl_clean: {
        ret_val = (0 as i32);
        update_status_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut r2p_table_update_status_obj);
        __qdf_trace_noop((((73 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        psoc = target_if_get_psoc_from_scn_hdl(handle);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc ptr is NULL\0".as_ptr()) as *const u8), ((b"tgt_rate_to_power_complete_handler\0".as_ptr()) as *const u8));
            ret_val = ((22 as i32)).wrapping_neg();
            break '__lbl_clean;
        }
        reg_rx_ops = target_if_regulatory_get_rx_ops(psoc);
        if (!(!(reg_rx_ops).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg_rx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_rate_to_power_complete_handler\0".as_ptr()) as *const u8));
            ret_val = ((22 as i32)).wrapping_neg();
            break '__lbl_clean;
        }
        if (!(((*(reg_rx_ops)).reg_r2p_table_update_response_handler).is_some())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg_r2p_table_update_response_handler is NULL\0".as_ptr()) as *const u8), ((b"tgt_rate_to_power_complete_handler\0".as_ptr()) as *const u8));
            ret_val = ((22 as i32)).wrapping_neg();
            break '__lbl_clean;
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid wmi handle\0".as_ptr()) as *const u8), ((b"tgt_rate_to_power_complete_handler\0".as_ptr()) as *const u8));
            ret_val = ((22 as i32)).wrapping_neg();
            break '__lbl_clean;
        }
        update_status_obj = ((__qdf_mem_malloc((8u64), ((b"tgt_rate_to_power_complete_handler\0".as_ptr()) as *const u8), (((1549 as i32)) as u32))) as *mut r2p_table_update_status_obj);
        if (!(!(update_status_obj).is_null())) {
            ret_val = ((12 as i32)).wrapping_neg();
            break '__lbl_clean;
        }
        status = wmi_extract_tgtr2p_table_event(wmi_handle, event_buf, update_status_obj, len);
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Extraction of r2p update response event failed\0".as_ptr()) as *const u8), ((b"tgt_rate_to_power_complete_handler\0".as_ptr()) as *const u8));
            ret_val = ((14 as i32)).wrapping_neg();
            break '__lbl_clean;
        }
        pdev_id = (*(update_status_obj)).pdev_id;
        status = (((*(reg_rx_ops)).reg_r2p_table_update_response_handler).unwrap_unchecked())(psoc, pdev_id);
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to process r2p update response\0".as_ptr()) as *const u8), ((b"tgt_rate_to_power_complete_handler\0".as_ptr()) as *const u8));
            ret_val = ((14 as i32)).wrapping_neg();
            break '__lbl_clean;
        }
    } // label: clean
    __qdf_mem_free(((update_status_obj) as *mut core::ffi::c_void));
    __qdf_trace_noop((((73 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret_val;
    0 as i32
}

// source line 1587
unsafe extern "C" fn tgt_if_regulatory_register_rate2power_table_update_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    return wmi_unified_register_event_handler(wmi_handle, (((270 as i32)) as u32), Some(tgt_rate_to_power_complete_handler), (0 as u8));
}

// source line 1610
unsafe extern "C" fn tgt_if_regulatory_unregister_rate2power_table_update_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    return wmi_unified_unregister_event_handler(wmi_handle, (((270 as i32)) as u32));
}

// source line 1623
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_register_afc_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    let mut afc_ops: *mut wlan_lmac_if_afc_tx_ops = (((&raw mut (*(tx_ops)).afc_ops)) as *mut wlan_lmac_if_afc_tx_ops);
    (*(afc_ops)).extract_netdev = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> *mut net_device>::None);
    return (0 as u32);
}

// source line 1632
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_register_regulatory_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    let mut reg_ops: *mut wlan_lmac_if_reg_tx_ops = (((&raw mut (*(tx_ops)).reg_ops)) as *mut wlan_lmac_if_reg_tx_ops);
    (*(reg_ops)).register_master_handler = Some(tgt_if_regulatory_register_master_list_handler);
    (*(reg_ops)).unregister_master_handler = Some(tgt_if_regulatory_unregister_master_list_handler);
    target_if_register_master_ext_handler(reg_ops);
    target_if_register_afc_event_handler(reg_ops);
    (*(reg_ops)).set_country_code = Some(tgt_if_regulatory_set_country_code);
    (*(reg_ops)).fill_umac_legacy_chanlist = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut regulatory_channel) -> u32>::None);
    (*(reg_ops)).set_wait_for_init_cc_response_event = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u32)>::None);
    target_if_register_acs_trigger_for_afc(reg_ops);
    (*(reg_ops)).register_11d_new_cc_handler = Some(tgt_if_regulatory_register_11d_new_cc_handler);
    (*(reg_ops)).unregister_11d_new_cc_handler = Some(tgt_if_regulatory_unregister_11d_new_cc_handler);
    (*(reg_ops)).start_11d_scan = Some(tgt_if_regulatory_start_11d_scan);
    (*(reg_ops)).stop_11d_scan = Some(tgt_if_regulatory_stop_11d_scan);
    (*(reg_ops)).is_there_serv_ready_extn = Some(tgt_if_regulatory_is_there_serv_ready_extn);
    (*(reg_ops)).set_user_country_code = Some(tgt_if_regulatory_set_user_country_code);
    (*(reg_ops)).register_ch_avoid_event_handler = Some(tgt_if_regulatory_register_ch_avoid_event_handler);
    (*(reg_ops)).unregister_ch_avoid_event_handler = Some(tgt_if_regulatory_unregister_ch_avoid_event_handler);
    (*(reg_ops)).send_ctl_info = Some(tgt_if_regulatory_send_ctl_info);
    (*(reg_ops)).get_phy_id_from_pdev_id = Some(tgt_if_regulatory_get_phy_id_from_pdev_id);
    (*(reg_ops)).get_pdev_id_from_phy_id = Some(tgt_if_regulatory_get_pdev_id_from_phy_id);
    (*(reg_ops)).set_tpc_power = Some(tgt_if_regulatory_set_tpc_power);
    (*(reg_ops)).get_opclass_tbl_idx = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut u8) -> u32>::None);
    (*(reg_ops)).init_dfs_nol = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> u32>::None);
    tgt_if_register_afc_callback(reg_ops);
    (*(reg_ops)).is_chip_11be = Some(tgt_if_reg_is_chip_11be_cap);
    (*(reg_ops)).register_rate2power_table_update_event_handler = Some(tgt_if_regulatory_register_rate2power_table_update_handler);
    (*(reg_ops)).unregister_rate2power_table_update_event_handler = Some(tgt_if_regulatory_unregister_rate2power_table_update_handler);
    (*(reg_ops)).end_r2p_table_update_wait = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32) -> u32>::None);
    (*(reg_ops)).is_80p80_supported = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> bool>::None);
    (*(reg_ops)).is_freq_80p80_supported = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u32) -> bool>::None);
    return (0 as u32);
}

