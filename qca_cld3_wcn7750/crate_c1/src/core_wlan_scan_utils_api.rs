// ===========================================================================
// LAYER 1: Module Core Logic — wlan_scan_utils_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/src/wlan_scan_utils_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_scan_get_ev_type_name(mut r#type: u32) -> *const u8 {
    static mut event_name: [*const u8; 19] = unsafe { { let mut __init: [*const u8; 19] = core::mem::zeroed();
__init[0] = ((b"STARTED\0".as_ptr()) as *const u8);
__init[1] = ((b"COMPLETED\0".as_ptr()) as *const u8);
__init[2] = ((b"HOME_CHANNEL\0".as_ptr()) as *const u8);
__init[3] = ((b"FOREIGN_CHANNEL\0".as_ptr()) as *const u8);
__init[4] = ((b"DEQUEUED\0".as_ptr()) as *const u8);
__init[5] = ((b"PREEMPTED\0".as_ptr()) as *const u8);
__init[6] = ((b"START_FAILED\0".as_ptr()) as *const u8);
__init[7] = ((b"RESTARTED\0".as_ptr()) as *const u8);
__init[8] = ((b"FOREIGN_CHANNEL_EXIT\0".as_ptr()) as *const u8);
__init[9] = ((b"SUSPENDED\0".as_ptr()) as *const u8);
__init[10] = ((b"RESUMED\0".as_ptr()) as *const u8);
__init[11] = ((b"NLO_COMPLETE\0".as_ptr()) as *const u8);
__init[12] = ((b"NLO_MATCH\0".as_ptr()) as *const u8);
__init[13] = ((b"INVALID\0".as_ptr()) as *const u8);
__init[14] = ((b"GPIO_TIMEOUT\0".as_ptr()) as *const u8);
__init[15] = ((b"RADIO_MEASUREMENT_START\0".as_ptr()) as *const u8);
__init[16] = ((b"RADIO_MEASUREMENT_END\0".as_ptr()) as *const u8);
__init[17] = ((b"BSSID_MATCH\0".as_ptr()) as *const u8);
__init[18] = ((b"FOREIGN_CHANNEL_GET_NF\0".as_ptr()) as *const u8);
__init } };
    if ((r#type) >= ((((19 as i32)) as u32))) {
        return ((b"UNKNOWN\0".as_ptr()) as *const u8);
    }
    return (*((((&raw mut (event_name))) as *const *const u8)).wrapping_offset((r#type) as isize));
}

// source line 87
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_scan_get_ev_reason_name(mut reason: u32) -> *const u8 {
    static mut reason_name: [*const u8; 11] = unsafe { { let mut __init: [*const u8; 11] = core::mem::zeroed();
__init[0] = ((b"NONE\0".as_ptr()) as *const u8);
__init[1] = ((b"COMPLETED\0".as_ptr()) as *const u8);
__init[2] = ((b"CANCELLED\0".as_ptr()) as *const u8);
__init[3] = ((b"PREEMPTED\0".as_ptr()) as *const u8);
__init[4] = ((b"TIMEDOUT\0".as_ptr()) as *const u8);
__init[5] = ((b"INTERNAL_FAILURE\0".as_ptr()) as *const u8);
__init[6] = ((b"SUSPENDED\0".as_ptr()) as *const u8);
__init[7] = ((b"RUN_FAILED\0".as_ptr()) as *const u8);
__init[8] = ((b"TERMINATION_FUNCTION\0".as_ptr()) as *const u8);
__init[9] = ((b"MAX_OFFCHAN_RETRIES\0".as_ptr()) as *const u8);
__init[10] = ((b"DFS_NOL_VIOLATION\0".as_ptr()) as *const u8);
__init } };
    if ((reason) >= ((((11 as i32)) as u32))) {
        return ((b"UNKNOWN\0".as_ptr()) as *const u8);
    }
    return (*((((&raw mut (reason_name))) as *const *const u8)).wrapping_offset((reason) as isize));
}

// source line 110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_get_last_scan_time(mut vdev: *mut wlan_objmgr_vdev) -> u64 {
    let mut pdev_id: u8 = 0 as u8;
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: null vdev\0".as_ptr()) as *const u8), ((b"util_get_last_scan_time\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (0 as u64);
    }
    pdev_id = wlan_scan_vdev_get_pdev_id(vdev);
    scan_obj = wlan_vdev_get_scan_obj(vdev);
    if !(scan_obj).is_null() {
        return ((*((((&raw mut (*(scan_obj)).pdev_info)) as *mut pdev_scan_info)).wrapping_offset((pdev_id) as isize))).last_scan_time;
    } else {
        return (0 as u64);
    }
    0 as u64
}

// source line 130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_scan_entry_t2lm_len(mut scan_entry: *mut scan_cache_entry) -> u32 {
    let mut i: i32 = (0 as i32);
    let mut len: u32 = (0 as u32);
    if (((!(!(scan_entry).is_null()))) || ((!(!((*((((&raw mut ((*(scan_entry)).ie_list).t2lm)) as *mut *mut u8)).wrapping_offset(((0 as i32)) as isize))).is_null())))) {
        return (0 as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if !((*((((&raw mut ((*(scan_entry)).ie_list).t2lm)) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null() {
                { let __old = len; let __nv = __old.wrapping_add((((((((*((*((((&raw mut ((*(scan_entry)).ie_list).t2lm)) as *mut *mut u8)).wrapping_offset((i) as isize))).wrapping_offset(((1 as i32)) as isize))) as u64)).wrapping_add((2u64)))) as u32)); len = __nv; __nv };
            }
        }
    }
    return len;
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_is_rsnxe_h2e_capable(mut rsnxe: *const u8) -> bool {
    let mut rsnxe_caps: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut cap_len: u8 = 0 as u8;
    if (!(!(rsnxe).is_null())) {
        return ((0 as i32)) != 0;
    }
    rsnxe_caps = wlan_crypto_parse_rsnxe_ie(rsnxe, (((&raw mut (cap_len))) as *mut u8));
    if (!(!(rsnxe_caps).is_null())) {
        return ((0 as i32)) != 0;
    }
    return ((((((*(rsnxe_caps))) as i32)) & ((32 as i32)))) != 0;
}

// source line 163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_scan_entry_sae_h2e_capable(mut scan_entry: *mut scan_cache_entry) -> bool {
    let mut rsnxe: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut rsn_sel: u8 = ((*(scan_entry)).neg_sec_info).rsn_gen_selected;
    if (!(!(util_scan_entry_rsn_by_gen(scan_entry, rsn_sel)).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (!((((((((((((*(scan_entry)).neg_sec_info).key_mgmt) & ((((1024 as i32)) as u32)))) != 0) || ((((((*(scan_entry)).neg_sec_info).key_mgmt) & ((((2048 as i32)) as u32)))) != 0))) || ((((((*(scan_entry)).neg_sec_info).key_mgmt) & ((((134217728 as i32)) as u32)))) != 0))) || ((((((*(scan_entry)).neg_sec_info).key_mgmt) & ((((268435456 as i32)) as u32)))) != 0)))) {
        return ((0 as i32)) != 0;
    }
    rsnxe = ((util_scan_entry_rsnxe_by_gen(scan_entry, rsn_sel)) as *const u8);
    return util_is_rsnxe_h2e_capable(rsnxe);
}

// source line 180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_scan_scm_freq_to_band(mut freq: u16) -> u32 {
    if wlan_reg_is_24ghz_ch_freq(((freq) as u32)) {
        return (((1 as i32)) as u32);
    }
    return (((2 as i32)) as u32);
}

// source line 188
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_is_scan_entry_match(mut entry1: *mut scan_cache_entry, mut entry2: *mut scan_cache_entry) -> bool {
    if ((((caps::__bf_get_ess(((wlan_capability::__fld_ptr_wlan_caps((((&raw mut (*(entry1)).cap_info)) as *mut wlan_capability))) as *const caps))) as i32)) != (((caps::__bf_get_ess(((wlan_capability::__fld_ptr_wlan_caps((((&raw mut (*(entry2)).cap_info)) as *mut wlan_capability))) as *const caps))) as i32))) {
        return ((0 as i32)) != 0;
    }
    if (((((caps::__bf_get_ess(((wlan_capability::__fld_ptr_wlan_caps((((&raw mut (*(entry1)).cap_info)) as *mut wlan_capability))) as *const caps))) as i32)) != 0) && ((!((qdf_mem_cmp((((((&raw mut ((*(entry1)).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut ((*(entry2)).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)))) {
        if (((((((util_is_ssid_match((((&raw mut (*(entry1)).ssid)) as *mut wlan_ssid), (((&raw mut (*(entry2)).ssid)) as *mut wlan_ssid))) as i32)) != 0) || ((((util_scan_is_null_ssid((((&raw mut (*(entry1)).ssid)) as *mut wlan_ssid))) as i32)) != 0))) || ((((util_scan_is_null_ssid((((&raw mut (*(entry2)).ssid)) as *mut wlan_ssid))) as i32)) != 0)) {
            return ((1 as i32)) != 0;
        }
    } else {
        if (((((caps::__bf_get_ibss(((wlan_capability::__fld_ptr_wlan_caps((((&raw mut (*(entry1)).cap_info)) as *mut wlan_capability))) as *const caps))) as i32)) != 0) && (((((*(entry1)).channel).chan_freq) == (((*(entry2)).channel).chan_freq)))) {
            if util_is_ssid_match((((&raw mut (*(entry1)).ssid)) as *mut wlan_ssid), (((&raw mut (*(entry2)).ssid)) as *mut wlan_ssid)) {
                return ((1 as i32)) != 0;
            }
        } else {
            if (((((!((caps::__bf_get_ibss(((wlan_capability::__fld_ptr_wlan_caps((((&raw mut (*(entry1)).cap_info)) as *mut wlan_capability))) as *const caps))) != 0))) && ((!((caps::__bf_get_ess(((wlan_capability::__fld_ptr_wlan_caps((((&raw mut (*(entry1)).cap_info)) as *mut wlan_capability))) as *const caps))) != 0))))) && ((!((qdf_mem_cmp((((((&raw mut ((*(entry1)).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut ((*(entry2)).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 226
unsafe extern "C" fn util_is_pureg_rate(mut rates: *mut u8, mut nrates: u8) -> bool {
    static g_rates: [u8; 8] = unsafe { { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (((12 as i32)) as u8);
__init[1] = (((18 as i32)) as u8);
__init[2] = (((24 as i32)) as u8);
__init[3] = (((36 as i32)) as u8);
__init[4] = (((48 as i32)) as u8);
__init[5] = (((72 as i32)) as u8);
__init[6] = (((96 as i32)) as u8);
__init[7] = (((108 as i32)) as u8);
__init } };
    let mut pureg: bool = ((0 as i32)) != 0;
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((nrates) as i32)))) { break '__kf_loop_1; }
            {
                j = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u64)) < ((8 as u64)))) { break '__kf_loop_2; }
                    if (((((((*(rates).wrapping_offset((i) as isize))) as i32)) & ((127 as i32)))) == ((((*((((&raw const (g_rates))) as *const u8)).wrapping_offset((j) as isize))) as i32))) {
                        pureg = ((1 as i32)) != 0;
                        break '__kf_loop_2;
                    }
                }
            }
            if pureg {
                break '__kf_loop_1;
            }
        }
    }
    return pureg;
}

// source line 248
unsafe extern "C" fn util_scan_get_phymode_11be(mut pdev: *mut wlan_objmgr_pdev, mut scan_params: *mut scan_cache_entry, mut phymode: u32, mut band_mask: u8) -> u32 {
    let mut eht_ops: *mut wlan_ie_ehtops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_ehtops);
    let mut width: u8 = 0 as u8;
    eht_ops = ((util_scan_entry_ehtop(scan_params)) as *mut wlan_ie_ehtops);
    if (((!(!(util_scan_entry_ehtcap(scan_params)).is_null()))) || ((!(!(eht_ops).is_null())))) {
        return phymode;
    }
    if (((((core::ptr::read_unaligned(((&raw mut (*(eht_ops)).ehtop_param)) as *const u8)) as i32)) & ((1 as i32)))) != 0 {
        if ((((core::ptr::read_unaligned(((&raw mut (*(eht_ops)).elem_len)) as *const u8)) as u64)) < ((9 as u64))) {
            qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid EHT OP IE length %d with EHT OP info\0".as_ptr()) as *const u8), ((b"util_scan_get_phymode_11be\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(eht_ops)).elem_len)) as *const u8)) as i32));
            return phymode;
        }
        width = ((((((core::ptr::read_unaligned(((&raw mut (*(eht_ops)).control)) as *const u8)) as i32)) & ((7 as i32)))) as u8);
        match ((((width) as i32)) as i128) {
            0 => '__kf_sw_1: {
                phymode = (((31 as i32)) as u32);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                phymode = (((33 as i32)) as u32);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                phymode = (((37 as i32)) as u32);
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                phymode = (((39 as i32)) as u32);
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                phymode = (((40 as i32)) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                __qdf_trace_noop((((21 as i32)) as u32), ((b"Invalid eht_ops width: %d\0".as_ptr()) as *const u8), ((width) as i32));
                phymode = (((31 as i32)) as u32);
                break '__kf_sw_1;
            },
        }
    } else {
        match ((phymode) as i128) {
            21 => '__kf_sw_2: {
                phymode = (((31 as i32)) as u32);
                break '__kf_sw_2;
            },
            22 => '__kf_sw_2: {
                phymode = (((32 as i32)) as u32);
                break '__kf_sw_2;
            },
            23 => '__kf_sw_2: {
                phymode = (((33 as i32)) as u32);
                break '__kf_sw_2;
            },
            26 => '__kf_sw_2: {
                phymode = (((36 as i32)) as u32);
                break '__kf_sw_2;
            },
            27 => '__kf_sw_2: {
                phymode = (((37 as i32)) as u32);
                break '__kf_sw_2;
            },
            29 => '__kf_sw_2: {
                phymode = (((39 as i32)) as u32);
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                break '__kf_sw_2;
            },
        }
    }
    if (((((core::ptr::read_unaligned(((&raw mut (*(eht_ops)).ehtop_param)) as *const u8)) as i32)) & ((1 as i32)))) != 0 {
        ((*(scan_params)).channel).cfreq0 = wlan_reg_chan_band_to_freq(pdev, core::ptr::read_unaligned(((&raw mut (*(eht_ops)).ccfs0)) as *const u8), band_mask);
        ((*(scan_params)).channel).cfreq1 = wlan_reg_chan_band_to_freq(pdev, core::ptr::read_unaligned(((&raw mut (*(eht_ops)).ccfs1)) as *const u8), band_mask);
    }
    if (((((((core::ptr::read_unaligned(((&raw mut (*(eht_ops)).ehtop_param)) as *const u8)) as i32)) >> (((1 as i32)) as u32))) & ((1 as i32)))) != 0 {
        if ((((core::ptr::read_unaligned(((&raw mut (*(eht_ops)).elem_len)) as *const u8)) as u64)) < ((11 as u64))) {
            qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid EHT OP IE len %d with dis_sc_bitmap\0".as_ptr()) as *const u8), ((b"util_scan_get_phymode_11be\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(eht_ops)).elem_len)) as *const u8)) as i32));
            return phymode;
        }
        ((*(scan_params)).channel).puncture_bitmap = (((((((*((((&raw mut (*(eht_ops)).disabled_sub_chan_bitmap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((255 as i32)))) as u16);
        { let __lp = ((&raw mut ((*(scan_params)).channel).puncture_bitmap)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((((((*((((&raw mut (*(eht_ops)).disabled_sub_chan_bitmap)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((255 as i32)))) << (((8 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
    } else {
        ((*(scan_params)).channel).puncture_bitmap = (0 as u16);
    }
    return phymode;
}

// source line 361
unsafe extern "C" fn util_scan_get_he_6g_params(mut he_ops: *mut u8) -> *mut he_oper_6g_param {
    let mut len: u8 = 0 as u8;
    let mut he_oper_params: u32 = 0 as u32;
    if (!(!(he_ops).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut he_oper_6g_param);
    }
    len = (*(he_ops).wrapping_offset(((1 as i32)) as isize));
    { let __old = he_ops; let __nv = __old.wrapping_offset(((2u64)) as isize); he_ops = __nv; __nv };
    if ((((len) as i32)) < ((7 as i32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut he_oper_6g_param);
    }
    { let __old = he_ops; let __nv = (__old).wrapping_offset(1); he_ops = __nv; __old };
    { let __old = len; let __nv = (__old).wrapping_sub(1); len = __nv; __old };
    he_oper_params = (((((((((((*(((he_ops) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(((he_ops) as *const u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*(((he_ops) as *const u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((he_ops) as *const u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
    if (!((((he_oper_params) & ((((131072 as i32)) as u32)))) != 0)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut he_oper_6g_param);
    }
    { let __old = he_ops; let __nv = __old.wrapping_offset(((6 as i32)) as isize); he_ops = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_sub((((6 as i32)) as u8)); len = __nv; __nv };
    if (!((len) != 0)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut he_oper_6g_param);
    }
    if (((he_oper_params) & ((((16384 as i32)) as u32)))) != 0 {
        if ((((len) as i32)) < ((3 as i32))) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut he_oper_6g_param);
        }
        { let __old = he_ops; let __nv = __old.wrapping_offset(((3 as i32)) as isize); he_ops = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_sub((((3 as i32)) as u8)); len = __nv; __nv };
    }
    if (!((len) != 0)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut he_oper_6g_param);
    }
    if (((he_oper_params) & ((((32768 as i32)) as u32)))) != 0 {
        { let __old = he_ops; let __nv = __old.wrapping_offset(((1 as i32)) as isize); he_ops = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_sub((((1 as i32)) as u8)); len = __nv; __nv };
    }
    if ((((len) as u64)) < ((5u64))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut he_oper_6g_param);
    }
    return ((he_ops) as *mut he_oper_6g_param);
}

// source line 433
unsafe extern "C" fn util_scan_is_out_of_band_leak_eht(mut pdev: *mut wlan_objmgr_pdev, mut scan_params: *mut scan_cache_entry, mut band_mask: u8, mut current_freq: u32) -> bool {
    let mut eht_ops: *mut wlan_ie_ehtops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_ehtops);
    let mut ch_width: u8 = 0 as u8;
    let mut bw: u32 = 0 as u32;
    let mut freq_diff: u32 = 0 as u32;
    let mut freq_seg0: u32 = 0 as u32;
    let mut freq_seg1: u32 = 0 as u32;
    eht_ops = ((util_scan_entry_ehtop(scan_params)) as *mut wlan_ie_ehtops);
    if (((!(!(util_scan_entry_ehtcap(scan_params)).is_null()))) || ((!(!(eht_ops).is_null())))) {
        return ((0 as i32)) != 0;
    }
    if (!((((((core::ptr::read_unaligned(((&raw mut (*(eht_ops)).ehtop_param)) as *const u8)) as i32)) & ((1 as i32)))) != 0)) {
        return ((0 as i32)) != 0;
    }
    if ((((core::ptr::read_unaligned(((&raw mut (*(eht_ops)).elem_len)) as *const u8)) as u64)) < ((9 as u64))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid EHT OP IE length %d with EHT OP info present\0".as_ptr()) as *const u8), ((b"util_scan_is_out_of_band_leak_eht\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(eht_ops)).elem_len)) as *const u8)) as i32));
        return ((0 as i32)) != 0;
    }
    ch_width = ((((((core::ptr::read_unaligned(((&raw mut (*(eht_ops)).control)) as *const u8)) as i32)) & ((7 as i32)))) as u8);
    freq_seg0 = wlan_reg_chan_band_to_freq(pdev, core::ptr::read_unaligned(((&raw mut (*(eht_ops)).ccfs0)) as *const u8), band_mask);
    freq_seg1 = wlan_reg_chan_band_to_freq(pdev, core::ptr::read_unaligned(((&raw mut (*(eht_ops)).ccfs1)) as *const u8), band_mask);
    if ((((ch_width) as i32)) == ((4 as i32))) {
        bw = (((320 as i32)) as u32);
    } else {
        if ((((ch_width) as i32)) == ((3 as i32))) {
            bw = (((160 as i32)) as u32);
        } else {
            if ((((ch_width) as i32)) == ((2 as i32))) {
                bw = (((80 as i32)) as u32);
            } else {
                if ((((ch_width) as i32)) == ((1 as i32))) {
                    bw = (((40 as i32)) as u32);
                } else {
                    if ((((ch_width) as i32)) == ((0 as i32))) {
                        bw = (((20 as i32)) as u32);
                    } else {
                        bw = (((20 as i32)) as u32);
                    }
                }
            }
        }
    }
    if ((bw) <= ((((80 as i32)) as u32))) {
        freq_diff = (({ let mut __x: i32 = ((((freq_seg0).wrapping_sub(current_freq))) as i32);
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) as u32);
    } else {
        freq_diff = (({ let mut __x: i32 = ((((freq_seg1).wrapping_sub(current_freq))) as i32);
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) as u32);
    }
    if ((freq_diff) <= ({ let __a: u32 = bw; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) {
        return ((0 as i32)) != 0;
    }
    __qdf_trace_noop((((21 as i32)) as u32), ((b"Leaked freq:%u ch width:%u freq0:%u freq1:%u\0".as_ptr()) as *const u8), current_freq, bw, freq_seg0, freq_seg1);
    return ((1 as i32)) != 0;
}

// source line 524
unsafe extern "C" fn util_scan_is_out_of_band_leak_he(mut pdev: *mut wlan_objmgr_pdev, mut he_6g_params: *mut he_oper_6g_param, mut band_mask: u8, mut current_freq: u32) -> bool {
    let mut ch_width: u8 = 0 as u8;
    let mut bw: u32 = 0 as u32;
    let mut freq_diff: u32 = 0 as u32;
    let mut freq_seg0: u32 = 0 as u32;
    let mut freq_seg1: u32 = 0 as u32;
    ch_width = he_oper_6g_param::__bf_get_width(((he_6g_params) as *const he_oper_6g_param));
    freq_seg0 = wlan_reg_chan_band_to_freq(pdev, core::ptr::read_unaligned(((&raw mut (*(he_6g_params)).chan_freq_seg0)) as *const u8), band_mask);
    freq_seg1 = wlan_reg_chan_band_to_freq(pdev, core::ptr::read_unaligned(((&raw mut (*(he_6g_params)).chan_freq_seg1)) as *const u8), band_mask);
    if ((((ch_width) as i32)) == ((3 as i32))) {
        bw = (((160 as i32)) as u32);
    } else {
        if ((((ch_width) as i32)) == ((2 as i32))) {
            bw = (((80 as i32)) as u32);
        } else {
            if ((((ch_width) as i32)) == ((1 as i32))) {
                bw = (((40 as i32)) as u32);
            } else {
                if ((((ch_width) as i32)) == ((0 as i32))) {
                    bw = (((20 as i32)) as u32);
                } else {
                    bw = (((20 as i32)) as u32);
                }
            }
        }
    }
    if ((bw) <= ((((80 as i32)) as u32))) {
        freq_diff = (({ let mut __x: i32 = ((((freq_seg0).wrapping_sub(current_freq))) as i32);
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) as u32);
        if ((freq_diff) <= ({ let __a: u32 = bw; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) {
            return ((0 as i32)) != 0;
        }
    } else {
        if ((((((((he_oper_6g_param::__bf_get_width(((he_6g_params) as *const he_oper_6g_param))) as i32)) == ((3 as i32)))) && (((((core::ptr::read_unaligned(((&raw mut (*(he_6g_params)).chan_freq_seg1)) as *const u8)) as i32)) != ((0 as i32)))))) && ((({ let mut __x: i32 = ((((core::ptr::read_unaligned(((&raw mut (*(he_6g_params)).chan_freq_seg1)) as *const u8)) as i32)).wrapping_sub(((core::ptr::read_unaligned(((&raw mut (*(he_6g_params)).chan_freq_seg0)) as *const u8)) as i32)));
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) == ((8 as i32))))) {
            freq_diff = (({ let mut __x: i32 = ((((freq_seg1).wrapping_sub(current_freq))) as i32);
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) as u32);
            if ((freq_diff) <= ({ let __a: u32 = bw; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) {
                return ((0 as i32)) != 0;
            }
        } else {
            if ((((((((he_oper_6g_param::__bf_get_width(((he_6g_params) as *const he_oper_6g_param))) as i32)) == ((3 as i32)))) && (((((core::ptr::read_unaligned(((&raw mut (*(he_6g_params)).chan_freq_seg1)) as *const u8)) as i32)) != ((0 as i32)))))) && ((({ let mut __x: i32 = ((((core::ptr::read_unaligned(((&raw mut (*(he_6g_params)).chan_freq_seg1)) as *const u8)) as i32)).wrapping_sub(((core::ptr::read_unaligned(((&raw mut (*(he_6g_params)).chan_freq_seg0)) as *const u8)) as i32)));
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) > ((8 as i32))))) {
                freq_diff = (({ let mut __x: i32 = ((((freq_seg0).wrapping_sub(current_freq))) as i32);
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) as u32);
                if ((freq_diff) <= ((((40 as i32)) as u32))) {
                    return ((0 as i32)) != 0;
                }
                freq_diff = (({ let mut __x: i32 = ((((freq_seg1).wrapping_sub(current_freq))) as i32);
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) as u32);
                if ((freq_diff) <= ((((40 as i32)) as u32))) {
                    return ((0 as i32)) != 0;
                }
            }
        }
    }
    __qdf_trace_noop((((21 as i32)) as u32), ((b"Leaked freq:%u ch width:%u freq0:%u freq1:%u\0".as_ptr()) as *const u8), current_freq, bw, freq_seg0, freq_seg1);
    return ((1 as i32)) != 0;
}

// source line 590
unsafe extern "C" fn util_scan_get_chan_from_he_6g_params(mut pdev: *mut wlan_objmgr_pdev, mut scan_params: *mut scan_cache_entry, mut chan_freq: *mut u32, mut is_6g_dup_bcon: *mut bool, mut band_mask: u8, mut current_freq: u32) -> u32 {
    let mut he_6g_params: *mut he_oper_6g_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut he_oper_6g_param);
    let mut he_ops: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut is_out_of_band_leak: bool = ((1 as i32)) != 0;
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"util_scan_get_chan_from_he_6g_params\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"util_scan_get_chan_from_he_6g_params\0".as_ptr()) as *const u8), (((608 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_obj is NULL\0".as_ptr()) as *const u8), ((b"util_scan_get_chan_from_he_6g_params\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(is_6g_dup_bcon)) = ((0 as i32)) != 0;
    he_ops = util_scan_entry_heop(scan_params);
    if (((!(!(util_scan_entry_hecap(scan_params)).is_null()))) || ((!(!(he_ops).is_null())))) {
        return (0 as u32);
    }
    he_6g_params = util_scan_get_he_6g_params(he_ops);
    if (!(!(he_6g_params).is_null())) {
        return (0 as u32);
    }
    (*(chan_freq)) = wlan_reg_chan_band_to_freq(pdev, core::ptr::read_unaligned(((&raw mut (*(he_6g_params)).primary_channel)) as *const u8), band_mask);
    if ((((((*(scan_obj)).drop_bcn_on_invalid_freq) as i32)) != 0) && ((!(wlan_reg_is_freq_enabled(pdev, (*(chan_freq)), ((-1i128) as i32)))))) {
        __qdf_trace_noop_ret((((21 as i32)) as u32), ((b"%pM: Drop as invalid channel %d freq %d in HE 6Ghz params\0".as_ptr()) as *const u8), (((&raw mut ((*(scan_params)).bssid).bytes)) as *mut u8), ((core::ptr::read_unaligned(((&raw mut (*(he_6g_params)).primary_channel)) as *const u8)) as i32), (*(chan_freq)));
        return (((4 as i32)) as u32);
    }
    if (!((he_oper_6g_param::__bf_get_duplicate_beacon(((he_6g_params) as *const he_oper_6g_param))) != 0)) {
        (*(is_6g_dup_bcon)) = ((0 as i32)) != 0;
        return (0 as u32);
    }
    is_out_of_band_leak = util_scan_is_out_of_band_leak_eht(pdev, scan_params, band_mask, current_freq);
    if is_out_of_band_leak {
        (*(is_6g_dup_bcon)) = ((0 as i32)) != 0;
        return (0 as u32);
    }
    is_out_of_band_leak = util_scan_is_out_of_band_leak_he(pdev, he_6g_params, band_mask, current_freq);
    if is_out_of_band_leak {
        (*(is_6g_dup_bcon)) = ((0 as i32)) != 0;
        return (0 as u32);
    }
    (*(is_6g_dup_bcon)) = ((1 as i32)) != 0;
    return (0 as u32);
}

// source line 660
unsafe extern "C" fn util_scan_get_phymode_6g(mut pdev: *mut wlan_objmgr_pdev, mut scan_params: *mut scan_cache_entry) -> u32 {
    let mut he_6g_params: *mut he_oper_6g_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut he_oper_6g_param);
    let mut phymode: u32 = (((21 as i32)) as u32);
    let mut he_ops: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut band_mask: u8 = (((4 as u64)) as u8);
    he_ops = util_scan_entry_heop(scan_params);
    if (((!(!(util_scan_entry_hecap(scan_params)).is_null()))) || ((!(!(he_ops).is_null())))) {
        return phymode;
    }
    he_6g_params = util_scan_get_he_6g_params(he_ops);
    if (!(!(he_6g_params).is_null())) {
        return phymode;
    }
    match ((((he_oper_6g_param::__bf_get_width(((he_6g_params) as *const he_oper_6g_param))) as i32)) as i128) {
        0 => '__kf_sw_1: {
            phymode = (((21 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            phymode = (((23 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            phymode = (((27 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if ((((((((he_oper_6g_param::__bf_get_width(((he_6g_params) as *const he_oper_6g_param))) as i32)) == ((3 as i32)))) && (((((core::ptr::read_unaligned(((&raw mut (*(he_6g_params)).chan_freq_seg1)) as *const u8)) as i32)) != ((0 as i32)))))) && ((({ let mut __x: i32 = ((((core::ptr::read_unaligned(((&raw mut (*(he_6g_params)).chan_freq_seg1)) as *const u8)) as i32)).wrapping_sub(((core::ptr::read_unaligned(((&raw mut (*(he_6g_params)).chan_freq_seg0)) as *const u8)) as i32)));
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) > ((8 as i32))))) {
                phymode = (((30 as i32)) as u32);
            } else {
                if ((((((((he_oper_6g_param::__bf_get_width(((he_6g_params) as *const he_oper_6g_param))) as i32)) == ((3 as i32)))) && (((((core::ptr::read_unaligned(((&raw mut (*(he_6g_params)).chan_freq_seg1)) as *const u8)) as i32)) != ((0 as i32)))))) && ((({ let mut __x: i32 = ((((core::ptr::read_unaligned(((&raw mut (*(he_6g_params)).chan_freq_seg1)) as *const u8)) as i32)).wrapping_sub(((core::ptr::read_unaligned(((&raw mut (*(he_6g_params)).chan_freq_seg0)) as *const u8)) as i32)));
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) == ((8 as i32))))) {
                    phymode = (((29 as i32)) as u32);
                } else {
                    phymode = (((27 as i32)) as u32);
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid he_6g_params width: %d\0".as_ptr()) as *const u8), ((b"util_scan_get_phymode_6g\0".as_ptr()) as *const u8), ((he_oper_6g_param::__bf_get_width(((he_6g_params) as *const he_oper_6g_param))) as i32));
            phymode = (((21 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    if (core::ptr::read_unaligned(((&raw mut (*(he_6g_params)).chan_freq_seg0)) as *const u8)) != 0 {
        ((*(scan_params)).channel).cfreq0 = wlan_reg_chan_band_to_freq(pdev, core::ptr::read_unaligned(((&raw mut (*(he_6g_params)).chan_freq_seg0)) as *const u8), band_mask);
    }
    if (core::ptr::read_unaligned(((&raw mut (*(he_6g_params)).chan_freq_seg1)) as *const u8)) != 0 {
        ((*(scan_params)).channel).cfreq1 = wlan_reg_chan_band_to_freq(pdev, core::ptr::read_unaligned(((&raw mut (*(he_6g_params)).chan_freq_seg1)) as *const u8), band_mask);
    }
    phymode = util_scan_get_phymode_11be(pdev, scan_params, phymode, band_mask);
    return phymode;
}

// source line 718
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_scan_get_6g_oper_channel(mut he_op_ie: *mut u8) -> u8 {
    let mut he_6g_params: *mut he_oper_6g_param = util_scan_get_he_6g_params(he_op_ie);
    if (!(!(he_6g_params).is_null())) {
        return (0 as u8);
    }
    return core::ptr::read_unaligned(((&raw mut (*(he_6g_params)).primary_channel)) as *const u8);
}

// source line 749
#[inline(always)]
unsafe extern "C" fn util_scan_ccfs0_from_htinfo(mut htinfo: *mut wlan_ie_htinfo_cmn, mut primary_chan_freq: u32) -> u32 {
    if ((((wlan_ie_htinfo_cmn::__bf_get_hi_extchoff(((htinfo) as *const wlan_ie_htinfo_cmn))) as i32)) == ((1 as i32))) {
        return ((primary_chan_freq).wrapping_add((((10 as i32)) as u32)));
    } else {
        if ((((wlan_ie_htinfo_cmn::__bf_get_hi_extchoff(((htinfo) as *const wlan_ie_htinfo_cmn))) as i32)) == ((3 as i32))) {
            return ((primary_chan_freq).wrapping_sub((((10 as i32)) as u32)));
        }
    }
    return (0 as u32);
}

// source line 761
unsafe extern "C" fn util_scan_get_phymode_5g(mut pdev: *mut wlan_objmgr_pdev, mut scan_params: *mut scan_cache_entry) -> u32 {
    let mut phymode: u32 = (0 as u32);
    let mut ht_cap: u16 = (0 as u16);
    let mut htcap: *mut htcap_cmn_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut htcap_cmn_ie);
    let mut htinfo: *mut wlan_ie_htinfo_cmn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_htinfo_cmn);
    let mut vhtop: *mut wlan_ie_vhtop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_vhtop);
    let mut band_mask: u8 = (((2 as u64)) as u8);
    htcap = ((util_scan_entry_htcap(scan_params)) as *mut htcap_cmn_ie);
    htinfo = ((util_scan_entry_htinfo(scan_params)) as *mut wlan_ie_htinfo_cmn);
    vhtop = ((util_scan_entry_vhtop(scan_params)) as *mut wlan_ie_vhtop);
    if (!(((!(htcap).is_null()) && (!(htinfo).is_null())))) {
        return (((1 as i32)) as u32);
    }
    if !(htcap).is_null() {
        ht_cap = core::ptr::read_unaligned(((&raw mut (*(htcap)).hc_cap)) as *const u16);
    }
    if (((((((ht_cap) as i32)) & ((2 as i32)))) != 0) && (((((((wlan_ie_htinfo_cmn::__bf_get_hi_extchoff(((htinfo) as *const wlan_ie_htinfo_cmn))) as i32)) == ((1 as i32)))) || (((((wlan_ie_htinfo_cmn::__bf_get_hi_extchoff(((htinfo) as *const wlan_ie_htinfo_cmn))) as i32)) == ((3 as i32))))))) {
        phymode = (((7 as i32)) as u32);
    } else {
        phymode = (((5 as i32)) as u32);
    }
    ((*(scan_params)).channel).cfreq0 = util_scan_ccfs0_from_htinfo(htinfo, ((*(scan_params)).channel).chan_freq);
    if ((!(util_scan_entry_vhtcap(scan_params)).is_null()) && (!(vhtop).is_null())) {
        match ((((core::ptr::read_unaligned(((&raw mut (*(vhtop)).vht_op_chwidth)) as *const u8)) as i32)) as i128) {
            0 => '__kf_sw_1: {
                if ((phymode) == ((((7 as i32)) as u32))) {
                    phymode = (((13 as i32)) as u32);
                } else {
                    phymode = (((11 as i32)) as u32);
                }
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                if ((((((((core::ptr::read_unaligned(((&raw mut (*(vhtop)).vht_op_chwidth)) as *const u8)) as i32)) == ((1 as i32)))) && (((((core::ptr::read_unaligned(((&raw mut (*(vhtop)).vht_op_ch_freq_seg2)) as *const u8)) as i32)) != ((0 as i32)))))) && ((({ let mut __x: i32 = ((((core::ptr::read_unaligned(((&raw mut (*(vhtop)).vht_op_ch_freq_seg2)) as *const u8)) as i32)).wrapping_sub(((core::ptr::read_unaligned(((&raw mut (*(vhtop)).vht_op_ch_freq_seg1)) as *const u8)) as i32)));
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) > ((8 as i32))))) {
                    phymode = (((20 as i32)) as u32);
                } else {
                    if ((((((((core::ptr::read_unaligned(((&raw mut (*(vhtop)).vht_op_chwidth)) as *const u8)) as i32)) == ((1 as i32)))) && (((((core::ptr::read_unaligned(((&raw mut (*(vhtop)).vht_op_ch_freq_seg2)) as *const u8)) as i32)) != ((0 as i32)))))) && ((({ let mut __x: i32 = ((((core::ptr::read_unaligned(((&raw mut (*(vhtop)).vht_op_ch_freq_seg2)) as *const u8)) as i32)).wrapping_sub(((core::ptr::read_unaligned(((&raw mut (*(vhtop)).vht_op_ch_freq_seg1)) as *const u8)) as i32)));
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) == ((8 as i32))))) {
                        phymode = (((19 as i32)) as u32);
                    } else {
                        phymode = (((17 as i32)) as u32);
                    }
                }
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                phymode = (((19 as i32)) as u32);
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                phymode = (((20 as i32)) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                __qdf_trace_noop((((21 as i32)) as u32), ((b"bad channel: %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(vhtop)).vht_op_chwidth)) as *const u8)) as i32));
                phymode = (((11 as i32)) as u32);
                break '__kf_sw_1;
            },
        }
        if (core::ptr::read_unaligned(((&raw mut (*(vhtop)).vht_op_ch_freq_seg1)) as *const u8)) != 0 {
            ((*(scan_params)).channel).cfreq0 = wlan_reg_chan_band_to_freq(pdev, core::ptr::read_unaligned(((&raw mut (*(vhtop)).vht_op_ch_freq_seg1)) as *const u8), band_mask);
        }
        if (core::ptr::read_unaligned(((&raw mut (*(vhtop)).vht_op_ch_freq_seg2)) as *const u8)) != 0 {
            ((*(scan_params)).channel).cfreq1 = wlan_reg_chan_band_to_freq(pdev, core::ptr::read_unaligned(((&raw mut (*(vhtop)).vht_op_ch_freq_seg2)) as *const u8), band_mask);
        }
    }
    if (!(!(util_scan_entry_hecap(scan_params)).is_null())) {
        return phymode;
    }
    if (!(({ let mut mode: u32 = phymode;
((((((((((((((((((((((mode) == ((((11 as i32)) as u32)))) || (((mode) == ((((12 as i32)) as u32)))))) || (((mode) == ((((13 as i32)) as u32)))))) || (((mode) == ((((14 as i32)) as u32)))))) || (((mode) == ((((15 as i32)) as u32)))))) || (((mode) == ((((16 as i32)) as u32)))))) || (((mode) == ((((17 as i32)) as u32)))))) || (((mode) == ((((18 as i32)) as u32)))))) || (((mode) == ((((19 as i32)) as u32)))))) || (((mode) == ((((20 as i32)) as u32)))))) as i32) }) != 0)) {
        return phymode;
    }
    match ((phymode) as i128) {
        11 => '__kf_sw_2: {
            phymode = (((21 as i32)) as u32);
            break '__kf_sw_2;
        },
        13 => '__kf_sw_2: {
            phymode = (((23 as i32)) as u32);
            break '__kf_sw_2;
        },
        17 => '__kf_sw_2: {
            phymode = (((27 as i32)) as u32);
            break '__kf_sw_2;
        },
        19 => '__kf_sw_2: {
            phymode = (((29 as i32)) as u32);
            break '__kf_sw_2;
        },
        20 => '__kf_sw_2: {
            phymode = (((30 as i32)) as u32);
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            phymode = (((21 as i32)) as u32);
            break '__kf_sw_2;
        },
    }
    phymode = util_scan_get_phymode_11be(pdev, scan_params, phymode, band_mask);
    return phymode;
}

// source line 871
unsafe extern "C" fn util_scan_get_phymode_2g_11be(mut scan_params: *mut scan_cache_entry, mut phymode: u32) -> u32 {
    if (!(!(util_scan_entry_ehtcap(scan_params)).is_null())) {
        return phymode;
    }
    if ((phymode) == ((((24 as i32)) as u32))) {
        phymode = (((34 as i32)) as u32);
    } else {
        if ((phymode) == ((((25 as i32)) as u32))) {
            phymode = (((35 as i32)) as u32);
        } else {
            phymode = (((32 as i32)) as u32);
        }
    }
    return phymode;
}

// source line 896
unsafe extern "C" fn util_scan_get_phymode_2g(mut scan_params: *mut scan_cache_entry) -> u32 {
    let mut phymode: u32 = (0 as u32);
    let mut ht_cap: u16 = (0 as u16);
    let mut htcap: *mut htcap_cmn_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut htcap_cmn_ie);
    let mut htinfo: *mut wlan_ie_htinfo_cmn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_htinfo_cmn);
    let mut vhtop: *mut wlan_ie_vhtop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_vhtop);
    htcap = ((util_scan_entry_htcap(scan_params)) as *mut htcap_cmn_ie);
    htinfo = ((util_scan_entry_htinfo(scan_params)) as *mut wlan_ie_htinfo_cmn);
    vhtop = ((util_scan_entry_vhtop(scan_params)) as *mut wlan_ie_vhtop);
    if !(htcap).is_null() {
        ht_cap = core::ptr::read_unaligned(((&raw mut (*(htcap)).hc_cap)) as *const u16);
    }
    if ((!(htcap).is_null()) && (!(htinfo).is_null())) {
        if (((((((ht_cap) as i32)) & ((2 as i32)))) != 0) && (((((wlan_ie_htinfo_cmn::__bf_get_hi_extchoff(((htinfo) as *const wlan_ie_htinfo_cmn))) as i32)) == ((1 as i32))))) {
            phymode = (((8 as i32)) as u32);
        } else {
            if (((((((ht_cap) as i32)) & ((2 as i32)))) != 0) && (((((wlan_ie_htinfo_cmn::__bf_get_hi_extchoff(((htinfo) as *const wlan_ie_htinfo_cmn))) as i32)) == ((3 as i32))))) {
                phymode = (((9 as i32)) as u32);
            } else {
                phymode = (((6 as i32)) as u32);
            }
        }
    } else {
        if !(util_scan_entry_xrates(scan_params)).is_null() {
            phymode = (((3 as i32)) as u32);
        } else {
            if !(util_scan_entry_rates(scan_params)).is_null() {
                if util_is_pureg_rate(((((((*(scan_params)).ie_list).rates).wrapping_offset(((2 as i32)) as isize))) as *mut u8), (*(((*(scan_params)).ie_list).rates).wrapping_offset(((1 as i32)) as isize))) {
                    phymode = (((3 as i32)) as u32);
                } else {
                    phymode = (((2 as i32)) as u32);
                }
            } else {
                phymode = (((2 as i32)) as u32);
            }
        }
    }
    if (!(({ let mut mode: u32 = phymode;
((((((((((((((mode) == ((((5 as i32)) as u32)))) || (((mode) == ((((6 as i32)) as u32)))))) || (((mode) == ((((7 as i32)) as u32)))))) || (((mode) == ((((8 as i32)) as u32)))))) || (((mode) == ((((9 as i32)) as u32)))))) || (((mode) == ((((10 as i32)) as u32)))))) as i32) }) != 0)) {
        return phymode;
    }
    ((*(scan_params)).channel).cfreq0 = util_scan_ccfs0_from_htinfo(htinfo, ((*(scan_params)).channel).chan_freq);
    if ((!(util_scan_entry_vhtcap(scan_params)).is_null()) && (!(vhtop).is_null())) {
        match ((((core::ptr::read_unaligned(((&raw mut (*(vhtop)).vht_op_chwidth)) as *const u8)) as i32)) as i128) {
            0 => '__kf_sw_1: {
                if ((phymode) == ((((8 as i32)) as u32))) {
                    phymode = (((14 as i32)) as u32);
                } else {
                    if ((phymode) == ((((9 as i32)) as u32))) {
                        phymode = (((15 as i32)) as u32);
                    } else {
                        phymode = (((12 as i32)) as u32);
                    }
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((21 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: bad vht_op_chwidth: %d\0".as_ptr()) as *const u8), ((b"util_scan_get_phymode_2g\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(vhtop)).vht_op_chwidth)) as *const u8)) as i32));
                phymode = (((12 as i32)) as u32);
                break '__kf_sw_1;
            },
        }
    }
    if (!(!(util_scan_entry_hecap(scan_params)).is_null())) {
        return phymode;
    }
    if ((((phymode) == ((((14 as i32)) as u32)))) || (((phymode) == ((((8 as i32)) as u32))))) {
        phymode = (((24 as i32)) as u32);
    } else {
        if ((((phymode) == ((((15 as i32)) as u32)))) || (((phymode) == ((((9 as i32)) as u32))))) {
            phymode = (((25 as i32)) as u32);
        } else {
            phymode = (((22 as i32)) as u32);
        }
    }
    phymode = util_scan_get_phymode_2g_11be(scan_params, phymode);
    return phymode;
}

// source line 984
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_scan_get_phymode(mut pdev: *mut wlan_objmgr_pdev, mut scan_params: *mut scan_cache_entry) -> u32 {
    if wlan_reg_is_24ghz_ch_freq(((*(scan_params)).channel).chan_freq) {
        return util_scan_get_phymode_2g(scan_params);
    } else {
        if wlan_reg_is_6ghz_chan_freq(((((*(scan_params)).channel).chan_freq) as u16)) {
            return util_scan_get_phymode_6g(pdev, scan_params);
        } else {
            return util_scan_get_phymode_5g(pdev, scan_params);
        }
    }
    0 as u32
}

// source line 996
unsafe extern "C" fn util_scan_parse_chan_switch_wrapper_ie(mut scan_params: *mut scan_cache_entry, mut sub_ie: *mut ie_header, mut sub_ie_len: u64) -> u32 {
    '__kf_loop_1: while ((sub_ie_len) >= ((2u64))) {
        { let __old = sub_ie_len; let __nv = __old.wrapping_sub((2u64)); sub_ie_len = __nv; __nv };
        if ((((core::ptr::read_unaligned(((&raw mut (*(sub_ie)).ie_len)) as *const u8)) as i32)) == ((0 as i32))) {
            { let __old = sub_ie; let __nv = __old.wrapping_offset(((1 as i32)) as isize); sub_ie = __nv; __nv };
            continue '__kf_loop_1;
        }
        if ((sub_ie_len) < (((core::ptr::read_unaligned(((&raw mut (*(sub_ie)).ie_len)) as *const u8)) as u64))) {
            __qdf_trace_noop_ret((((21 as i32)) as u32), ((b"%pM: Incomplete corrupted IE:%x\0".as_ptr()) as *const u8), (((&raw mut ((*(scan_params)).bssid).bytes)) as *mut u8), (196 as i32));
            return (((4 as i32)) as u32);
        }
        match ((((core::ptr::read_unaligned(((&raw mut (*(sub_ie)).ie_id)) as *const u8)) as i32)) as i128) {
            7 => '__kf_sw_2: {
                if ((((core::ptr::read_unaligned(((&raw mut (*(sub_ie)).ie_len)) as *const u8)) as i32)) < ((3 as i32))) {
                    return (((4 as i32)) as u32);
                }
                ((*(scan_params)).ie_list).country = ((sub_ie) as *mut u8);
                break '__kf_sw_2;
            },
            194 => '__kf_sw_2: {
                if ((((core::ptr::read_unaligned(((&raw mut (*(sub_ie)).ie_len)) as *const u8)) as i32)) < ((3 as i32))) {
                    return (((4 as i32)) as u32);
                }
                ((*(scan_params)).ie_list).widebw = ((sub_ie) as *mut u8);
                break '__kf_sw_2;
            },
            195 => '__kf_sw_2: {
                if ((((core::ptr::read_unaligned(((&raw mut (*(sub_ie)).ie_len)) as *const u8)) as i32)) < ((2 as i32))) {
                    return (((4 as i32)) as u32);
                }
                ((*(scan_params)).ie_list).txpwrenvlp = ((sub_ie) as *mut u8);
                break '__kf_sw_2;
            },
            135 => '__kf_sw_2: {
                if ((((core::ptr::read_unaligned(((&raw mut (*(sub_ie)).ie_len)) as *const u8)) as i32)) > ((9 as i32))) {
                    return (((4 as i32)) as u32);
                }
                ((*(scan_params)).ie_list).bw_ind = ((sub_ie) as *mut u8);
                break '__kf_sw_2;
            },
            _ => {}
        }
        { let __old = sub_ie_len; let __nv = __old.wrapping_sub(((core::ptr::read_unaligned(((&raw mut (*(sub_ie)).ie_len)) as *const u8)) as u64)); sub_ie_len = __nv; __nv };
        sub_ie = ((((((sub_ie) as *mut u8)).wrapping_offset(((2u64)) as isize)).wrapping_offset((((core::ptr::read_unaligned(((&raw mut (*(sub_ie)).ie_len)) as *const u8)) as i32)) as isize)) as *mut ie_header);
    }
    return (0 as u32);
}

// source line 1050
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_scan_is_hidden_ssid(mut ssid: *mut ie_ssid) -> bool {
    let mut i: u8 = 0 as u8;
    if (((!(!(ssid).is_null()))) || ((!((core::ptr::read_unaligned(((&raw mut (*(ssid)).ssid_len)) as *const u8)) != 0)))) {
        return ((1 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((core::ptr::read_unaligned(((&raw mut (*(ssid)).ssid_len)) as *const u8)) as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (*(ssid)).ssid)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) != ((0 as i32))) {
                return ((0 as i32)) != 0;
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 1070
unsafe extern "C" fn util_scan_update_rnr_mld(mut rnr: *mut rnr_bss_info, mut data: *mut u8, mut tbtt_info_length: u8) {
    let mut mld_info_present: bool = ((0 as i32)) != 0;
    match ((((tbtt_info_length) as i32)) as i128) {
        16 => '__kf_sw_1: {
            qdf_mem_copy((((((&raw mut (*(rnr)).mld_info)) as *mut rnr_mld_info)) as *mut core::ffi::c_void), ((((((data).wrapping_offset(((13 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((3u64)) as u32));
            mld_info_present = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => {}
    }
    (*(rnr)).mld_info_valid = mld_info_present;
}

// source line 1094
unsafe extern "C" fn util_scan_update_rnr(mut rnr: *mut rnr_bss_info, mut ap_info: *mut neighbor_ap_info_field, mut data: *mut u8) -> u32 {
    let mut tbtt_info_length: u8 = ((tbtt_information_header::__bf_get_tbtt_info_length((((&raw mut (*(ap_info)).tbtt_header)) as *const tbtt_information_header))) as u8);
    if ((((tbtt_info_length) as i32)) > ((16 as i32))) {
        tbtt_info_length = (((16 as i32)) as u8);
    }
    let __kf_sw_s_1: usize = match ((((tbtt_info_length) as i32)) as i128) {
        1 => 0,
        2 => 1,
        6 => 2,
        5 => 3,
        9 => 4,
        8 => 5,
        7 => 6,
        16 => 7,
        13 => 8,
        12 => 9,
        11 => 10,
        _ => 11,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 1 {
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 2 {
            (*(rnr)).bss_params = (*(data).wrapping_offset(((5 as i32)) as isize));
        }
        if __kf_sw_s_1 <= 3 {
            (*(rnr)).channel_number = (((*(ap_info)).channel_number) as u32);
            (*(rnr)).operating_class = (((*(ap_info)).operating_class) as u32);
            qdf_mem_copy((((((&raw mut (*(rnr)).short_ssid)) as *mut u32)) as *mut core::ffi::c_void), ((((((data).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 4 {
            (*(rnr)).psd_20mhz = (*(data).wrapping_offset(((8 as i32)) as isize));
        }
        if __kf_sw_s_1 <= 5 {
            (*(rnr)).bss_params = (*(data).wrapping_offset(((7 as i32)) as isize));
        }
        if __kf_sw_s_1 <= 6 {
            (*(rnr)).channel_number = (((*(ap_info)).channel_number) as u32);
            (*(rnr)).operating_class = (((*(ap_info)).operating_class) as u32);
            qdf_mem_copy((((((&raw mut (*(rnr)).bssid)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), ((((((data).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 7 {
            util_scan_update_rnr_mld(rnr, data, tbtt_info_length);
        }
        if __kf_sw_s_1 <= 8 {
            (*(rnr)).psd_20mhz = (*(data).wrapping_offset(((12 as i32)) as isize));
        }
        if __kf_sw_s_1 <= 9 {
            (*(rnr)).bss_params = (*(data).wrapping_offset(((11 as i32)) as isize));
        }
        if __kf_sw_s_1 <= 10 {
            (*(rnr)).channel_number = (((*(ap_info)).channel_number) as u32);
            (*(rnr)).operating_class = (((*(ap_info)).operating_class) as u32);
            qdf_mem_copy((((((&raw mut (*(rnr)).bssid)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), ((((((data).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            qdf_mem_copy((((((&raw mut (*(rnr)).short_ssid)) as *mut u32)) as *mut core::ffi::c_void), ((((((data).wrapping_offset(((7 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 11 {
            __qdf_trace_noop((((21 as i32)) as u32), ((b"Wrong fieldtype\0".as_ptr()) as *const u8));
        }
    }
    return (0 as u32);
}

// source line 1167
unsafe extern "C" fn util_scan_parse_rnr_ie(mut scan_entry: *mut scan_cache_entry, mut ie: *mut ie_header) -> u32 {
    let mut rnr_ie_len: u32 = 0 as u32;
    let mut tbtt_count: u16 = 0 as u16;
    let mut tbtt_length: u16 = 0 as u16;
    let mut i: u16 = 0 as u16;
    let mut fieldtype: u16 = 0 as u16;
    let mut idx: u16 = 0 as u16;
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut neighbor_ap_info: *mut neighbor_ap_info_field = (core::ptr::null_mut::<core::ffi::c_void>() as *mut neighbor_ap_info_field);
    rnr_ie_len = ((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as u32);
    data = (((ie) as *mut u8)).wrapping_offset(((2u64)) as isize);
    idx = ((((*(scan_entry)).rnr).count) as u16);
    '__kf_loop_1: while (((data).wrapping_offset(((4u64)) as isize)) <= (((((ie) as *mut u8)).wrapping_offset((rnr_ie_len) as isize)).wrapping_offset(((2 as i32)) as isize))) {
        neighbor_ap_info = ((data) as *mut neighbor_ap_info_field);
        tbtt_count = tbtt_information_header::__bf_get_tbtt_info_count((((&raw mut (*(neighbor_ap_info)).tbtt_header)) as *const tbtt_information_header));
        tbtt_length = tbtt_information_header::__bf_get_tbtt_info_length((((&raw mut (*(neighbor_ap_info)).tbtt_header)) as *const tbtt_information_header));
        fieldtype = tbtt_information_header::__bf_get_tbbt_info_fieldtype((((&raw mut (*(neighbor_ap_info)).tbtt_header)) as *const tbtt_information_header));
        __qdf_trace_noop((((21 as i32)) as u32), ((b"chan %d, opclass %d tbtt_cnt %d, tbtt_len %d, fieldtype %d\0".as_ptr()) as *const u8), (((*(neighbor_ap_info)).channel_number) as i32), (((*(neighbor_ap_info)).operating_class) as i32), ((tbtt_count) as i32), ((tbtt_length) as i32), ((fieldtype) as i32));
        { let __old = data; let __nv = __old.wrapping_offset(((4u64)) as isize); data = __nv; __nv };
        if ((((tbtt_count) as i32)) > ((16 as i32))) {
            break '__kf_loop_1;
        }
        {
            i = (0 as u16);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as i32)) < (((((tbtt_count) as i32)).wrapping_add((1 as i32)))))) && ((((data).wrapping_offset((((tbtt_length) as i32)) as isize)) <= (((((ie) as *mut u8)).wrapping_offset((rnr_ie_len) as isize)).wrapping_offset(((2 as i32)) as isize)))))) { break '__kf_loop_2; }
                if ((((((i) as i32)) < ((33 as i32)))) && (((((idx) as i32)) < ((33 as i32))))) {
                    util_scan_update_rnr((((((((&raw mut ((*(scan_entry)).rnr).bss_info)) as *mut rnr_bss_info)).wrapping_offset(({ let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }) as isize))) as *mut rnr_bss_info), neighbor_ap_info, data);
                }
                { let __old = data; let __nv = __old.wrapping_offset((((tbtt_length) as i32)) as isize); data = __nv; __nv };
            }
        }
    }
    ((*(scan_entry)).rnr).count = ((idx) as u8);
    return (0 as u32);
}

// source line 1213
unsafe extern "C" fn util_scan_parse_t2lm_ie(mut scan_params: *mut scan_cache_entry, mut extn_ie: *mut extn_ie_header) {
    let mut t2lm_idx: u8 = (0 as u8);
    if ((((core::ptr::read_unaligned(((&raw mut (*(extn_ie)).ie_extn_id)) as *const u8)) as i32)) == ((109 as i32))) {
        {
            t2lm_idx = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = t2lm_idx; let __nv = (__old).wrapping_add(1); t2lm_idx = __nv; __old }; }
                if !(((((t2lm_idx) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                if (!(!((*((((&raw mut ((*(scan_params)).ie_list).t2lm)) as *mut *mut u8)).wrapping_offset((t2lm_idx) as isize))).is_null())) {
                    (*((((&raw mut ((*(scan_params)).ie_list).t2lm)) as *mut *mut u8)).wrapping_offset((t2lm_idx) as isize)) = ((extn_ie) as *mut u8);
                    return;
                }
            }
        }
    }
}

// source line 1231
unsafe extern "C" fn util_scan_parse_ml_ie(mut scan_params: *mut scan_cache_entry, mut extn_ie: *mut extn_ie_header) {
    let mut ml_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ml_ie_len: u32 = 0 as u32;
    let mut ml_variant: u32 = 0 as u32;
    let mut ret: u32 = 0 as u32;
    if ((((core::ptr::read_unaligned(((&raw mut (*(extn_ie)).ie_extn_id)) as *const u8)) as i32)) != ((107 as i32))) {
        return;
    }
    ml_ie = ((extn_ie) as *mut u8);
    ml_ie_len = (((*(ml_ie).wrapping_offset(((1 as i32)) as isize))) as u32);
    { let __old = ml_ie_len; let __nv = __old.wrapping_add((((2u64)) as u32)); ml_ie_len = __nv; __nv };
    ret = util_get_mlie_variant(ml_ie, ((ml_ie_len) as u64), (((((&raw mut (ml_variant))) as *mut u32)) as *mut i32));
    if (ret) != 0 {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get ml variant\0".as_ptr()) as *const u8), ((b"util_scan_parse_ml_ie\0".as_ptr()) as *const u8));
        return;
    }
    match ((ml_variant) as i128) {
        0 => '__kf_sw_1: {
            ((*(scan_params)).ie_list).multi_link_bv = ((extn_ie) as *mut u8);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ((*(scan_params)).ie_list).multi_link_rv = ((extn_ie) as *mut u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 1270
unsafe extern "C" fn util_scan_parse_eht_ie(mut scan_params: *mut scan_cache_entry, mut extn_ie: *mut extn_ie_header) {
    match ((((core::ptr::read_unaligned(((&raw mut (*(extn_ie)).ie_extn_id)) as *const u8)) as i32)) as i128) {
        108 => '__kf_sw_1: {
            ((*(scan_params)).ie_list).ehtcap = ((extn_ie) as *mut u8);
            break '__kf_sw_1;
        },
        106 => '__kf_sw_1: {
            ((*(scan_params)).ie_list).ehtop = ((extn_ie) as *mut u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    util_scan_parse_ml_ie(scan_params, extn_ie);
    util_scan_parse_t2lm_ie(scan_params, extn_ie);
}

// source line 1295
unsafe extern "C" fn util_scan_parse_extn_ie(mut scan_params: *mut scan_cache_entry, mut ie: *mut ie_header) -> u32 {
    let mut extn_ie: *mut extn_ie_header = ((ie) as *mut extn_ie_header);
    match ((((core::ptr::read_unaligned(((&raw mut (*(extn_ie)).ie_extn_id)) as *const u8)) as i32)) as i128) {
        52 => '__kf_sw_1: {
            if ((((core::ptr::read_unaligned(((&raw mut (*(extn_ie)).ie_len)) as *const u8)) as i32)) != ((4 as i32))) {
                return (((4 as i32)) as u32);
            }
            ((*(scan_params)).ie_list).mcst = ((ie) as *mut u8);
            break '__kf_sw_1;
        },
        39 => '__kf_sw_1: {
            if ((((core::ptr::read_unaligned(((&raw mut (*(extn_ie)).ie_len)) as *const u8)) as i32)) > ((21 as i32))) {
                return (((4 as i32)) as u32);
            }
            ((*(scan_params)).ie_list).srp = ((ie) as *mut u8);
            break '__kf_sw_1;
        },
        35 => '__kf_sw_1: {
            if ((((((core::ptr::read_unaligned(((&raw mut (*(extn_ie)).ie_len)) as *const u8)) as i32)) < ((22 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(extn_ie)).ie_len)) as *const u8)) as i32)) > ((55 as i32))))) {
                return (((4 as i32)) as u32);
            }
            ((*(scan_params)).ie_list).hecap = ((ie) as *mut u8);
            break '__kf_sw_1;
        },
        36 => '__kf_sw_1: {
            if ((((core::ptr::read_unaligned(((&raw mut (*(extn_ie)).ie_len)) as *const u8)) as i32)) > ((16 as i32))) {
                return (((4 as i32)) as u32);
            }
            ((*(scan_params)).ie_list).heop = ((ie) as *mut u8);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            ((*(scan_params)).ie_list).esp = ((ie) as *mut u8);
            break '__kf_sw_1;
        },
        38 => '__kf_sw_1: {
            if ((((core::ptr::read_unaligned(((&raw mut (*(extn_ie)).ie_len)) as *const u8)) as i32)) > ((255 as i32))) {
                return (((4 as i32)) as u32);
            }
            ((*(scan_params)).ie_list).muedca = ((ie) as *mut u8);
            break '__kf_sw_1;
        },
        59 => '__kf_sw_1: {
            if ((((core::ptr::read_unaligned(((&raw mut (*(extn_ie)).ie_len)) as *const u8)) as i32)) > ((3 as i32))) {
                return (((4 as i32)) as u32);
            }
            ((*(scan_params)).ie_list).hecap_6g = ((ie) as *mut u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    util_scan_parse_eht_ie(scan_params, extn_ie);
    return (0 as u32);
}

// source line 1344
unsafe extern "C" fn util_scan_parse_vendor_ie(mut scan_params: *mut scan_cache_entry, mut ie: *mut ie_header) -> u32 {
    if (!(!(((*(scan_params)).ie_list).vendor).is_null())) {
        ((*(scan_params)).ie_list).vendor = ((ie) as *mut u8);
    }
    if is_wpa_oui(((ie) as *mut u8)) {
        ((*(scan_params)).ie_list).wpa = ((ie) as *mut u8);
    } else {
        if is_wps_oui(((((ie) as *mut u8)) as *const u8)) {
            ((*(scan_params)).ie_list).wps = ((ie) as *mut u8);
            if is_wcn_oui(((ie) as *mut u8)) {
                ((*(scan_params)).ie_list).wcn = ((ie) as *mut u8);
            }
        } else {
            if is_wme_param(((((ie) as *mut u8)) as *const u8)) {
                if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) > ((24 as i32))) {
                    return (((4 as i32)) as u32);
                }
                ((*(scan_params)).ie_list).wmeparam = ((ie) as *mut u8);
            } else {
                if is_wme_info(((((ie) as *mut u8)) as *const u8)) {
                    ((*(scan_params)).ie_list).wmeinfo = ((ie) as *mut u8);
                } else {
                    if is_atheros_oui(((((ie) as *mut u8)) as *const u8)) {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) > ((9 as i32))) {
                            return (((4 as i32)) as u32);
                        }
                        ((*(scan_params)).ie_list).athcaps = ((ie) as *mut u8);
                    } else {
                        if (is_atheros_extcap_oui(((ie) as *mut u8))) != 0 {
                            if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) > ((10 as i32))) {
                                return (((4 as i32)) as u32);
                            }
                            ((*(scan_params)).ie_list).athextcaps = ((ie) as *mut u8);
                        } else {
                            if is_sfa_oui(((ie) as *mut u8)) {
                                if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) > ((5 as i32))) {
                                    return (((4 as i32)) as u32);
                                }
                                ((*(scan_params)).ie_list).sfa = ((ie) as *mut u8);
                            } else {
                                if is_p2p_oui(((((ie) as *mut u8)) as *const u8)) {
                                    ((*(scan_params)).ie_list).p2p = ((ie) as *mut u8);
                                } else {
                                    if is_qca_son_oui(((ie) as *mut u8), (0 as u8)) {
                                        ((*(scan_params)).ie_list).sonadv = ((ie) as *mut u8);
                                    } else {
                                        if is_ht_cap(((ie) as *mut u8)) {
                                            if (!(!(((*(scan_params)).ie_list).htcap).is_null())) {
                                                if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as u64)) != ((30 as u64))) {
                                                    return (((4 as i32)) as u32);
                                                }
                                                ((*(scan_params)).ie_list).htcap = (((((&raw mut (*(((ie) as *mut wlan_vendor_ie_htcap))).ie)) as *mut htcap_cmn_ie)) as *mut u8);
                                            }
                                        } else {
                                            if is_ht_info(((ie) as *mut u8)) {
                                                if (!(!(((*(scan_params)).ie_list).htinfo).is_null())) {
                                                    if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as u64)) != ((26 as u64))) {
                                                        return (((4 as i32)) as u32);
                                                    }
                                                    ((*(scan_params)).ie_list).htinfo = (((((&raw mut (*(((ie) as *mut wlan_vendor_ie_htinfo))).hi_ie)) as *mut wlan_ie_htinfo_cmn)) as *mut u8);
                                                }
                                            } else {
                                                if (((((is_interop_vht(((ie) as *mut u8))) as i32)) != 0) && ((!(!(((*(scan_params)).ie_list).vhtcap).is_null())))) {
                                                    let mut vendor_ie: *mut u8 = ((ie) as *mut u8);
                                                    if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as u64)) < ((19 as u64))) {
                                                        return (((4 as i32)) as u32);
                                                    }
                                                    vendor_ie = (((ie) as *mut u8)).wrapping_offset(((7 as i32)) as isize);
                                                    if (((((*(vendor_ie).wrapping_offset(((1 as i32)) as isize))) as u64)) != ((12 as u64))) {
                                                        return (((4 as i32)) as u32);
                                                    }
                                                    ((*(scan_params)).ie_list).vhtcap = (((ie) as *mut u8)).wrapping_offset(((7 as i32)) as isize);
                                                    if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as u64)) > ((19 as u64))) {
                                                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as u64)) < ((26 as u64))) {
                                                            return (((4 as i32)) as u32);
                                                        }
                                                        vendor_ie = (((ie) as *mut u8)).wrapping_offset(((21 as i32)) as isize);
                                                        if (((((*(vendor_ie).wrapping_offset(((1 as i32)) as isize))) as u64)) != ((5 as u64))) {
                                                            return (((4 as i32)) as u32);
                                                        }
                                                        ((*(scan_params)).ie_list).vhtop = (((ie) as *mut u8)).wrapping_offset(((21 as i32)) as isize);
                                                    }
                                                } else {
                                                    if is_bwnss_oui(((ie) as *mut u8)) {
                                                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) > ((7 as i32))) {
                                                            ((*(scan_params)).ie_list).bwnss_map = (((ie) as *mut u8)).wrapping_offset(((8 as i32)) as isize);
                                                        }
                                                    } else {
                                                        if is_mbo_oce_oui(((((ie) as *mut u8)) as *const u8)) {
                                                            ((*(scan_params)).ie_list).mbo_oce = ((ie) as *mut u8);
                                                        } else {
                                                            if is_extender_oui(((ie) as *mut u8)) {
                                                                ((*(scan_params)).ie_list).extender = ((ie) as *mut u8);
                                                            } else {
                                                                if is_adaptive_11r_oui(((ie) as *mut u8)) {
                                                                    if ((((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) < ((4 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) > ((8 as i32))))) {
                                                                        return (((4 as i32)) as u32);
                                                                    }
                                                                    ((*(scan_params)).ie_list).adaptive_11r = (((ie) as *mut u8)).wrapping_offset(((2u64)) as isize);
                                                                } else {
                                                                    if is_sae_single_pmk_oui(((ie) as *mut u8)) {
                                                                        if ((((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) < ((4 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) > ((8 as i32))))) {
                                                                            __qdf_trace_noop((((21 as i32)) as u32), ((b"Invalid sae single pmk OUI\0".as_ptr()) as *const u8));
                                                                            return (((4 as i32)) as u32);
                                                                        }
                                                                        ((*(scan_params)).ie_list).single_pmk = (((ie) as *mut u8)).wrapping_offset(((2u64)) as isize);
                                                                    } else {
                                                                        if is_qcn_oui(((ie) as *mut u8)) {
                                                                            ((*(scan_params)).ie_list).qcn = ((ie) as *mut u8);
                                                                        } else {
                                                                            if is_vendor_wifi6_rsno_oui(((ie) as *mut u8)) {
                                                                                ((*(scan_params)).ie_list).wifi6_rsno = ((ie) as *mut u8);
                                                                            } else {
                                                                                if is_vendor_rsnxo_oui(((ie) as *mut u8)) {
                                                                                    ((*(scan_params)).ie_list).rsnxo = ((ie) as *mut u8);
                                                                                } else {
                                                                                    if is_vendor_wifi7_rsno_oui(((ie) as *mut u8)) {
                                                                                        ((*(scan_params)).ie_list).wifi7_rsno = ((ie) as *mut u8);
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return (0 as u32);
}

// source line 1474
unsafe extern "C" fn util_scan_override_rsnxo_ie(mut scan_params: *mut scan_cache_entry) {
    if (!(!(util_scan_entry_rsnxo(scan_params)).is_null())) {
        return;
    }
    if (((!(!(util_scan_entry_wifi6_rsno(scan_params)).is_null()))) && ((!(!(util_scan_entry_wifi7_rsno(scan_params)).is_null())))) {
        ((*(scan_params)).ie_list).rsnxo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
}

// source line 1486
unsafe extern "C" fn util_scan_populate_bcn_ie_list(mut pdev: *mut wlan_objmgr_pdev, mut scan_params: *mut scan_cache_entry, mut chan_freq: *mut u32, mut band_mask: u8) -> u32 {
    let mut ie: *mut ie_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ie_header);
    let mut sub_ie: *mut ie_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ie_header);
    let mut ie_len: u32 = 0 as u32;
    let mut sub_ie_len: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut chan_idx: u8 = 0 as u8;
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tpe_idx: u8 = 0 as u8;
    '__lbl_err_status: {
        '__lbl_err: {
            tpe_idx = (0 as u8);
            psoc = wlan_pdev_get_psoc(pdev);
            if (!(!(psoc).is_null())) {
                qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"util_scan_populate_bcn_ie_list\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"util_scan_populate_bcn_ie_list\0".as_ptr()) as *const u8), (((1504 as i32)) as u32));
            if (!(!(scan_obj).is_null())) {
                qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_obj is NULL\0".as_ptr()) as *const u8), ((b"util_scan_populate_bcn_ie_list\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            ie_len = ((util_scan_entry_ie_len(scan_params)) as u32);
            ie = ((util_scan_entry_ie_data(scan_params)) as *mut ie_header);
            '__kf_loop_1: while ((((ie_len) as u64)) >= ((2u64))) {
                { let __old = ie_len; let __nv = __old.wrapping_sub((((2u64)) as u32)); ie_len = __nv; __nv };
                if (!((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) != 0)) {
                    { let __old = ie; let __nv = __old.wrapping_offset(((1 as i32)) as isize); ie = __nv; __nv };
                    continue '__kf_loop_1;
                }
                if ((ie_len) < (((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as u32))) {
                    if (*(scan_obj)).allow_bss_with_incomplete_ie {
                        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: Scan allowed with incomplete corrupted IE:%x, ie_len: %d, ie->ie_len: %d, stop processing further\0".as_ptr()) as *const u8), (((&raw mut ((*(scan_params)).bssid).bytes)) as *mut u8), ((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_id)) as *const u8)) as i32), ie_len, ((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32));
                        break '__kf_loop_1;
                    }
                    __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: Scan not allowed with incomplete corrupted IE:%x, ie_len: %d, ie->ie_len: %d, stop processing further\0".as_ptr()) as *const u8), (((&raw mut ((*(scan_params)).bssid).bytes)) as *mut u8), ((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_id)) as *const u8)) as i32), ie_len, ((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32));
                    return (((4 as i32)) as u32);
                }
                match ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_id)) as *const u8)) as i32)) as i128) {
                    0 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as u64)) > ((32 as u64))) {
                            break '__lbl_err;
                        }
                        ((*(scan_params)).ie_list).ssid = ((ie) as *mut u8);
                        break '__kf_sw_2;
                    },
                    1 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) > ((12 as i32))) {
                            break '__lbl_err;
                        }
                        ((*(scan_params)).ie_list).rates = ((ie) as *mut u8);
                        break '__kf_sw_2;
                    },
                    3 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) != ((1 as i32))) {
                            return (((4 as i32)) as u32);
                        }
                        ((*(scan_params)).ie_list).ds_param = ((ie) as *mut u8);
                        chan_idx = core::ptr::read_unaligned(((&raw mut (*(((ie) as *mut ds_ie))).cur_chan)) as *const u8);
                        (*(chan_freq)) = wlan_reg_chan_band_to_freq(pdev, chan_idx, band_mask);
                        if ((((((*(scan_obj)).drop_bcn_on_invalid_freq) as i32)) != 0) && ((!(wlan_reg_is_freq_enabled(pdev, (*(chan_freq)), (0 as i32)))))) {
                            __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: Drop as invalid chan %d in DS IE, freq %d, band_mask %d\0".as_ptr()) as *const u8), (((&raw mut ((*(scan_params)).bssid).bytes)) as *mut u8), ((chan_idx) as i32), (*(chan_freq)), ((band_mask) as i32));
                            return (((4 as i32)) as u32);
                        }
                        break '__kf_sw_2;
                    },
                    5 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) < ((4 as i32))) {
                            break '__lbl_err;
                        }
                        ((*(scan_params)).ie_list).tim = ((ie) as *mut u8);
                        (*(scan_params)).dtim_period = core::ptr::read_unaligned(((&raw mut (*(((ie) as *mut wlan_tim_ie))).tim_period)) as *const u8);
                        break '__kf_sw_2;
                    },
                    7 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) < ((3 as i32))) {
                            break '__lbl_err;
                        }
                        ((*(scan_params)).ie_list).country = ((ie) as *mut u8);
                        break '__kf_sw_2;
                    },
                    11 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as u64)) != ((5 as u64))) {
                            break '__kf_sw_2;
                        }
                        ((*(scan_params)).ie_list).qbssload = ((ie) as *mut u8);
                        break '__kf_sw_2;
                    },
                    37 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) != ((3 as i32))) {
                            break '__lbl_err;
                        }
                        ((*(scan_params)).ie_list).csa = ((ie) as *mut u8);
                        break '__kf_sw_2;
                    },
                    41 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) < ((7 as i32))) {
                            break '__lbl_err;
                        }
                        ((*(scan_params)).ie_list).ibssdfs = ((ie) as *mut u8);
                        break '__kf_sw_2;
                    },
                    40 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) != ((6 as i32))) {
                            break '__lbl_err;
                        }
                        ((*(scan_params)).ie_list).quiet = ((ie) as *mut u8);
                        break '__kf_sw_2;
                    },
                    42 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as u64)) != ((1 as u64))) {
                            break '__lbl_err;
                        }
                        (*(scan_params)).erp = core::ptr::read_unaligned(((&raw mut (*(((ie) as *mut erp_ie))).value)) as *const u8);
                        break '__kf_sw_2;
                    },
                    45 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as u64)) == ((26u64))) {
                            ((*(scan_params)).ie_list).htcap = (((((&raw mut (*(((ie) as *mut htcap_ie))).ie)) as *mut htcap_cmn_ie)) as *mut u8);
                        }
                        break '__kf_sw_2;
                    },
                    48 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) >= ((2 as i32))) {
                            ((*(scan_params)).ie_list).rsn = ((ie) as *mut u8);
                        }
                        break '__kf_sw_2;
                    },
                    50 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) > ((12 as i32))) {
                            break '__lbl_err;
                        }
                        ((*(scan_params)).ie_list).xrates = ((ie) as *mut u8);
                        break '__kf_sw_2;
                    },
                    60 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) != ((4 as i32))) {
                            break '__lbl_err;
                        }
                        ((*(scan_params)).ie_list).xcsa = ((ie) as *mut u8);
                        break '__kf_sw_2;
                    },
                    62 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) != ((1 as i32))) {
                            break '__lbl_err;
                        }
                        ((*(scan_params)).ie_list).secchanoff = ((ie) as *mut u8);
                        break '__kf_sw_2;
                    },
                    61 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as u64)) != ((22u64))) {
                            break '__lbl_err;
                        }
                        ((*(scan_params)).ie_list).htinfo = (((((&raw mut (*(((ie) as *mut wlan_ie_htinfo))).hi_ie)) as *mut wlan_ie_htinfo_cmn)) as *mut u8);
                        chan_idx = core::ptr::read_unaligned(((&raw mut (*(((((*(scan_params)).ie_list).htinfo) as *mut wlan_ie_htinfo_cmn))).hi_ctrlchannel)) as *const u8);
                        (*(chan_freq)) = wlan_reg_chan_band_to_freq(pdev, chan_idx, band_mask);
                        if ((((((*(scan_obj)).drop_bcn_on_invalid_freq) as i32)) != 0) && ((!(wlan_reg_is_freq_enabled(pdev, (*(chan_freq)), (0 as i32)))))) {
                            __qdf_trace_noop_ret((((21 as i32)) as u32), ((b"%pM: Drop as invalid channel %d freq %d in HT_INFO IE\0".as_ptr()) as *const u8), (((&raw mut ((*(scan_params)).bssid).bytes)) as *mut u8), ((chan_idx) as i32), (*(chan_freq)));
                            return (((4 as i32)) as u32);
                        }
                        break '__kf_sw_2;
                    },
                    68 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) < ((20 as i32))) {
                            break '__lbl_err;
                        }
                        ((*(scan_params)).ie_list).wapi = ((ie) as *mut u8);
                        break '__kf_sw_2;
                    },
                    127 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) > ((255 as i32))) {
                            break '__lbl_err;
                        }
                        ((*(scan_params)).ie_list).extcaps = ((ie) as *mut u8);
                        break '__kf_sw_2;
                    },
                    191 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as u64)) != ((12 as u64))) {
                            break '__lbl_err;
                        }
                        ((*(scan_params)).ie_list).vhtcap = ((ie) as *mut u8);
                        break '__kf_sw_2;
                    },
                    192 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as u64)) != ((5 as u64))) {
                            break '__lbl_err;
                        }
                        ((*(scan_params)).ie_list).vhtop = ((ie) as *mut u8);
                        break '__kf_sw_2;
                    },
                    199 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) != ((1 as i32))) {
                            break '__lbl_err;
                        }
                        ((*(scan_params)).ie_list).opmode = ((ie) as *mut u8);
                        break '__kf_sw_2;
                    },
                    54 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) != ((3 as i32))) {
                            break '__lbl_err;
                        }
                        ((*(scan_params)).ie_list).mdie = ((ie) as *mut u8);
                        break '__kf_sw_2;
                    },
                    221 => '__kf_sw_2: {
                        status = util_scan_parse_vendor_ie(scan_params, ie);
                        if (((0 as u32)) != (status)) {
                            break '__lbl_err_status;
                        }
                        break '__kf_sw_2;
                    },
                    195 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) < ((2 as i32))) {
                            break '__lbl_err;
                        }
                        if ((((tpe_idx) as i32)) >= ((8 as i32))) {
                            break '__lbl_err;
                        }
                        (*((((&raw mut ((*(scan_params)).ie_list).tpe)) as *mut *mut u8)).wrapping_offset(({ let __old = tpe_idx; let __nv = (__old).wrapping_add(1); tpe_idx = __nv; __old }) as isize)) = ((ie) as *mut u8);
                        break '__kf_sw_2;
                    },
                    196 => '__kf_sw_2: {
                        ((*(scan_params)).ie_list).cswrp = ((ie) as *mut u8);
                        sub_ie = (((((ie) as *mut u8)).wrapping_offset(((2u64)) as isize)) as *mut ie_header);
                        sub_ie_len = ((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as u32);
                        status = util_scan_parse_chan_switch_wrapper_ie(scan_params, sub_ie, ((sub_ie_len) as u64));
                        if (((0 as u32)) != (status)) {
                            break '__lbl_err_status;
                        }
                        break '__kf_sw_2;
                    },
                    240 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) < ((2 as i32))) {
                            break '__lbl_err;
                        }
                        ((*(scan_params)).ie_list).fils_indication = ((ie) as *mut u8);
                        break '__kf_sw_2;
                    },
                    244 => '__kf_sw_2: {
                        if (!((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) != 0)) {
                            break '__lbl_err;
                        }
                        ((*(scan_params)).ie_list).rsnxe = ((ie) as *mut u8);
                        break '__kf_sw_2;
                    },
                    255 => '__kf_sw_2: {
                        status = util_scan_parse_extn_ie(scan_params, ie);
                        if (((0 as u32)) != (status)) {
                            break '__lbl_err_status;
                        }
                        break '__kf_sw_2;
                    },
                    201 => '__kf_sw_2: {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) < ((5 as i32))) {
                            break '__lbl_err;
                        }
                        ((*(scan_params)).ie_list).rnrie = ((ie) as *mut u8);
                        status = util_scan_parse_rnr_ie(scan_params, ie);
                        if (((0 as u32)) != (status)) {
                            break '__lbl_err_status;
                        }
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        break '__kf_sw_2;
                    },
                }
                { let __old = ie_len; let __nv = __old.wrapping_sub(((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as u32)); ie_len = __nv; __nv };
                ie = ((((((ie) as *mut u8)).wrapping_offset(((2u64)) as isize)).wrapping_offset((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) as isize)) as *mut ie_header);
            }
            util_scan_override_rsnxo_ie(scan_params);
            return (0 as u32);
        } // label: err
        status = (((4 as i32)) as u32);
    } // label: err_status
    __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: failed to parse IE - id: %d, len: %d\0".as_ptr()) as *const u8), (((&raw mut ((*(scan_params)).bssid).bytes)) as *mut u8), ((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_id)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32));
    return status;
    0 as u32
}

// source line 1789
unsafe extern "C" fn util_scan_update_esp_data(mut esp_information: *mut wlan_esp_ie, mut scan_entry: *mut scan_cache_entry) {
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = (0 as i32);
    let mut total_elements: u64 = 0 as u64;
    let mut esp_info: *mut wlan_esp_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_esp_info);
    let mut esp_ie: *mut wlan_esp_ie = ((util_scan_entry_esp_info(scan_entry)) as *mut wlan_esp_ie);
    total_elements = ((((((core::ptr::read_unaligned(((&raw mut (*(esp_ie)).esp_len)) as *const u8)) as i32)).wrapping_sub((1 as i32)))) as u64);
    data = (((esp_ie) as *mut u8)).wrapping_offset(((3 as i32)) as isize);
    { let mut __base: u32 = (((3 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = total_elements; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
total_elements = { let __a: u64 = total_elements; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    if ((total_elements) > ((((4 as i32)) as u64))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No of Air time fractions are greater than supported\0".as_ptr()) as *const u8), ((b"util_scan_update_esp_data\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u64)) < (total_elements))) && (((data) < ((((esp_ie) as *mut u8)).wrapping_offset((((core::ptr::read_unaligned(((&raw mut (*(esp_ie)).esp_len)) as *const u8)) as i32)) as isize)))))) { break '__kf_loop_1; }
            esp_info = ((data) as *mut wlan_esp_info);
            if ((((wlan_esp_info::__bf_get_access_category(((esp_info) as *const wlan_esp_info))) as i32)) == ((0 as i32))) {
                qdf_mem_copy((((((&raw mut (*(esp_information)).esp_info_AC_BK)) as *mut wlan_esp_info)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), (((3 as i32)) as u32));
                data = (data).wrapping_offset(((3 as i32)) as isize);
                continue '__kf_loop_1;
            }
            if ((((wlan_esp_info::__bf_get_access_category(((esp_info) as *const wlan_esp_info))) as i32)) == ((1 as i32))) {
                qdf_mem_copy((((((&raw mut (*(esp_information)).esp_info_AC_BE)) as *mut wlan_esp_info)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), (((3 as i32)) as u32));
                data = (data).wrapping_offset(((3 as i32)) as isize);
                continue '__kf_loop_1;
            }
            if ((((wlan_esp_info::__bf_get_access_category(((esp_info) as *const wlan_esp_info))) as i32)) == ((2 as i32))) {
                qdf_mem_copy((((((&raw mut (*(esp_information)).esp_info_AC_VI)) as *mut wlan_esp_info)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), (((3 as i32)) as u32));
                data = (data).wrapping_offset(((3 as i32)) as isize);
                continue '__kf_loop_1;
            }
            if ((((wlan_esp_info::__bf_get_access_category(((esp_info) as *const wlan_esp_info))) as i32)) == ((3 as i32))) {
                qdf_mem_copy((((((&raw mut (*(esp_information)).esp_info_AC_VO)) as *mut wlan_esp_info)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), (((3 as i32)) as u32));
                data = (data).wrapping_offset(((3 as i32)) as isize);
                break '__kf_loop_1;
            }
        }
    }
}

// source line 1852
unsafe extern "C" fn util_scan_scm_update_bss_with_esp_data(mut scan_entry: *mut scan_cache_entry) {
    let mut air_time_fraction: u8 = (0 as u8);
    let mut esp_information: wlan_esp_ie = { let mut __init: wlan_esp_ie = core::mem::zeroed();
__init.esp_id = (0 as u8);
__init };
    if (!(!(((*(scan_entry)).ie_list).esp).is_null())) {
        return;
    }
    util_scan_update_esp_data((((&raw mut (esp_information))) as *mut wlan_esp_ie), scan_entry);
    if ((((wlan_esp_info::__bf_get_access_category((((&raw mut (esp_information).esp_info_AC_BE)) as *const wlan_esp_info))) as i32)) == ((1 as i32))) {
        air_time_fraction = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (esp_information).esp_info_AC_BE)) as *mut wlan_esp_info)).estimated_air_fraction)) as *const u8);
    } else {
        if ((((wlan_esp_info::__bf_get_access_category((((&raw mut (esp_information).esp_info_AC_VI)) as *const wlan_esp_info))) as i32)) == ((2 as i32))) {
            air_time_fraction = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (esp_information).esp_info_AC_VI)) as *mut wlan_esp_info)).estimated_air_fraction)) as *const u8);
        } else {
            if ((((wlan_esp_info::__bf_get_access_category((((&raw mut (esp_information).esp_info_AC_VO)) as *const wlan_esp_info))) as i32)) == ((3 as i32))) {
                air_time_fraction = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (esp_information).esp_info_AC_VO)) as *mut wlan_esp_info)).estimated_air_fraction)) as *const u8);
            } else {
                if ((((wlan_esp_info::__bf_get_access_category((((&raw mut (esp_information).esp_info_AC_BK)) as *const wlan_esp_info))) as i32)) == ((0 as i32))) {
                    air_time_fraction = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (esp_information).esp_info_AC_BK)) as *mut wlan_esp_info)).estimated_air_fraction)) as *const u8);
                }
            }
        }
    }
    (*(scan_entry)).air_time_fraction = air_time_fraction;
}

// source line 1897
unsafe extern "C" fn util_scan_scm_calc_nss_supported_by_ap(mut scan_params: *mut scan_cache_entry) -> i32 {
    let mut htcap: *mut htcap_cmn_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut htcap_cmn_ie);
    let mut vhtcaps: *mut wlan_ie_vhtcaps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_vhtcaps);
    let mut he_cap: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut end_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rx_mcs_map: u16 = (0 as u16);
    let mut mcs_map_offset: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    htcap = ((util_scan_entry_htcap(scan_params)) as *mut htcap_cmn_ie);
    vhtcaps = ((util_scan_entry_vhtcap(scan_params)) as *mut wlan_ie_vhtcaps);
    he_cap = util_scan_entry_hecap(scan_params);
    if !(he_cap).is_null() {
        end_ptr = ((he_cap).wrapping_offset(((((*(he_cap).wrapping_offset(((1 as i32)) as isize))) as i32)) as isize)).wrapping_offset(((2u64)) as isize);
        mcs_map_offset = (((he_cap).wrapping_offset(((3u64)) as isize)).wrapping_offset(((6 as i32)) as isize)).wrapping_offset(((11 as i32)) as isize);
        if (((mcs_map_offset).wrapping_offset(((2 as i32)) as isize)) <= (end_ptr)) {
            rx_mcs_map = (*(((mcs_map_offset) as *mut u16)));
        } else {
            rx_mcs_map = (((65535 as i32)) as u16);
            __qdf_trace_noop((((21 as i32)) as u32), ((b"mcs_map_offset exceeds he cap len\0".as_ptr()) as *const u8));
        }
    } else {
        if !(vhtcaps).is_null() {
            rx_mcs_map = core::ptr::read_unaligned(((&raw mut (*(vhtcaps)).rx_mcs_map)) as *const u16);
        }
    }
    if ((!(he_cap).is_null()) || (!(vhtcaps).is_null())) {
        if ((((((rx_mcs_map) as i32)) & ((49152 as i32)))) != ((49152 as i32))) {
            return (8 as i32);
        }
        if ((((((rx_mcs_map) as i32)) & ((12288 as i32)))) != ((12288 as i32))) {
            return (7 as i32);
        }
        if ((((((rx_mcs_map) as i32)) & ((3072 as i32)))) != ((3072 as i32))) {
            return (6 as i32);
        }
        if ((((((rx_mcs_map) as i32)) & ((768 as i32)))) != ((768 as i32))) {
            return (5 as i32);
        }
        if ((((((rx_mcs_map) as i32)) & ((192 as i32)))) != ((192 as i32))) {
            return (4 as i32);
        }
        if ((((((rx_mcs_map) as i32)) & ((48 as i32)))) != ((48 as i32))) {
            return (3 as i32);
        }
        if ((((((rx_mcs_map) as i32)) & ((12 as i32)))) != ((12 as i32))) {
            return (2 as i32);
        }
    } else {
        if !(htcap).is_null() {
            if ((*((((&raw mut (*(htcap)).mcsset)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) != 0 {
                return (4 as i32);
            }
            if ((*((((&raw mut (*(htcap)).mcsset)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) != 0 {
                return (3 as i32);
            }
            if ((*((((&raw mut (*(htcap)).mcsset)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) != 0 {
                return (2 as i32);
            }
        }
    }
    return (1 as i32);
}

// source line 2123
unsafe extern "C" fn scm_fill_adaptive_11r_cap(mut scan_entry: *mut scan_cache_entry) {
    let mut ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut data: u8 = 0 as u8;
    let mut adaptive_11r: bool = false;
    ie = util_scan_entry_adaptive_11r(scan_entry);
    if (!(!(ie).is_null())) {
        return;
    }
    data = (*((ie).wrapping_offset(((4 as i32)) as isize)));
    adaptive_11r = ((if (((((data) as i32)) & ((1 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    (*(scan_entry)).adaptive_11r_ap = adaptive_11r;
}

// source line 2145
unsafe extern "C" fn util_scan_set_security(mut scan_params: *mut scan_cache_entry) {
    if !(util_scan_entry_wpa(scan_params)).is_null() {
        { let __lp = ((&raw mut (*(scan_params)).security_type)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u8))); *__lp = __nv; __nv };
    }
    if !(util_scan_entry_rsn(scan_params)).is_null() {
        { let __lp = ((&raw mut (*(scan_params)).security_type)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u8))); *__lp = __nv; __nv };
    }
    if !(util_scan_entry_wapi(scan_params)).is_null() {
        { let __lp = ((&raw mut (*(scan_params)).security_type)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u8))); *__lp = __nv; __nv };
    }
    if ((!(util_scan_entry_wifi6_rsno(scan_params)).is_null()) || (!(util_scan_entry_wifi7_rsno(scan_params)).is_null())) {
        { let __lp = ((&raw mut (*(scan_params)).security_type)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u8))); *__lp = __nv; __nv };
    }
    if (((!(((*(scan_params)).security_type) != 0))) && ((((caps::__bf_get_privacy(((wlan_capability::__fld_ptr_wlan_caps((((&raw mut (*(scan_params)).cap_info)) as *mut wlan_capability))) as *const caps))) as i32)) != 0)) {
        { let __lp = ((&raw mut (*(scan_params)).security_type)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u8))); *__lp = __nv; __nv };
    }
}

// source line 2181
unsafe extern "C" fn util_get_link_info_offset(mut ml_ie: *mut u8, mut is_ml_ie_valid: *mut bool) -> u8 {
    let mut ml_ie_len: u64 = (0 as u64);
    let mut parsed_ie_len: u64 = (0 as u64);
    let mut mlie_fixed: *mut wlan_ie_multilink = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_multilink);
    let mut mlcontrol: u16 = 0 as u16;
    let mut presencebm: u16 = 0 as u16;
    let mut actual_len: u64 = 0 as u64;
    if (!(!(ml_ie).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ml_ie is null\0".as_ptr()) as *const u8), ((b"util_get_link_info_offset\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    if (!(!(is_ml_ie_valid).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: is_ml_ie_valid is null\0".as_ptr()) as *const u8), ((b"util_get_link_info_offset\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (0 as u8);
    }
    ml_ie_len = (((*(ml_ie).wrapping_offset(((1 as i32)) as isize))) as u64);
    if (!((ml_ie_len) != 0)) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ml_ie_len is zero\0".as_ptr()) as *const u8), ((b"util_get_link_info_offset\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    if ((ml_ie_len) < ((5u64))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length %zu octets is smaller than required for the fixed portion of Multi-Link element (%zu octets)\0".as_ptr()) as *const u8), ((b"util_get_link_info_offset\0".as_ptr()) as *const u8), ml_ie_len, (5u64));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (0 as u8);
    }
    mlie_fixed = ((ml_ie) as *mut wlan_ie_multilink);
    mlcontrol = core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).mlcontrol)) as *const u16);
    presencebm = ((((((((mlcontrol) as i32)) >> (((4 as i32)) as u32))) & ((4095 as i32)))) as u16);
    { let __old = parsed_ie_len; let __nv = __old.wrapping_add((5u64)); parsed_ie_len = __nv; __nv };
    { let __old = parsed_ie_len; let __nv = __old.wrapping_add((((1 as i32)) as u64)); parsed_ie_len = __nv; __nv };
    { let __old = parsed_ie_len; let __nv = __old.wrapping_add((((6 as i32)) as u64)); parsed_ie_len = __nv; __nv };
    if (((((presencebm) as i32)) & ((((((1 as u64)) as u16)) as i32)))) != 0 {
        { let __old = parsed_ie_len; let __nv = __old.wrapping_add((((1 as i32)) as u64)); parsed_ie_len = __nv; __nv };
    }
    if (((((presencebm) as i32)) & ((((((2 as u64)) as u16)) as i32)))) != 0 {
        { let __old = parsed_ie_len; let __nv = __old.wrapping_add((((1 as i32)) as u64)); parsed_ie_len = __nv; __nv };
    }
    if (((((presencebm) as i32)) & ((((((4 as u64)) as u16)) as i32)))) != 0 {
        { let __old = parsed_ie_len; let __nv = __old.wrapping_add((((2 as i32)) as u64)); parsed_ie_len = __nv; __nv };
    }
    if (((((presencebm) as i32)) & ((((((8 as u64)) as u16)) as i32)))) != 0 {
        { let __old = parsed_ie_len; let __nv = __old.wrapping_add((((2 as i32)) as u64)); parsed_ie_len = __nv; __nv };
    }
    if (((((presencebm) as i32)) & ((((((16 as u64)) as u16)) as i32)))) != 0 {
        { let __old = parsed_ie_len; let __nv = __old.wrapping_add((((2 as i32)) as u64)); parsed_ie_len = __nv; __nv };
    }
    if (((((presencebm) as i32)) & ((((((32 as u64)) as u16)) as i32)))) != 0 {
        { let __old = parsed_ie_len; let __nv = __old.wrapping_add((((1 as i32)) as u64)); parsed_ie_len = __nv; __nv };
    }
    if (((((presencebm) as i32)) & ((((((64 as u64)) as u16)) as i32)))) != 0 {
        { let __old = parsed_ie_len; let __nv = __old.wrapping_add((((2 as i32)) as u64)); parsed_ie_len = __nv; __nv };
    }
    actual_len = ((ml_ie_len).wrapping_add((2u64)));
    if ((parsed_ie_len) <= (actual_len)) {
        (*(is_ml_ie_valid)) = ((1 as i32)) != 0;
    } else {
        (*(is_ml_ie_valid)) = ((0 as i32)) != 0;
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ML IE, expect min len: %zu, actual len: %zu\0".as_ptr()) as *const u8), ((b"util_get_link_info_offset\0".as_ptr()) as *const u8), parsed_ie_len, actual_len);
    }
    if ((parsed_ie_len) < (actual_len)) {
        return ((parsed_ie_len) as u8);
    }
    return (0 as u8);
}

// source line 2329
unsafe extern "C" fn util_update_partner_info_from_rnr(mut pdev: *mut wlan_objmgr_pdev, mut scan_entry: *mut scan_cache_entry) {
    let mut link_idx: u8 = 0 as u8;
    let mut rnr_idx: u8 = 0 as u8;
    let mut cc: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rnr: *mut rnr_bss_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rnr_bss_info);
    let mut link_info: *mut partner_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut partner_link_info);
    let mut cc_ie: *mut wlan_country_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_country_ie);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                link_idx = (0 as u8);
                rnr_idx = (0 as u8);
                rnr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rnr_bss_info);
                link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut partner_link_info);
                cc_ie = util_scan_entry_country(scan_entry);
                if ((!(cc_ie).is_null()) && ((((core::ptr::read_unaligned(((&raw mut (*(cc_ie)).len)) as *const u8)) as i32)) != 0)) {
                    cc = (((&raw mut (*(cc_ie)).cc)) as *mut u8);
                } else {
                    cc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(((((((rnr_idx) as i32)) < ((33 as i32)))) && (((((rnr_idx) as i32)) < (((((*(scan_entry)).rnr).count) as i32))))))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if ((((link_idx) as i32)) >= ((3 as i32))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                rnr = (((((((&raw mut ((*(scan_entry)).rnr).bss_info)) as *mut rnr_bss_info)).wrapping_offset((rnr_idx) as isize))) as *mut rnr_bss_info);
                if (((!((*(rnr)).mld_info_valid))) || ((((core::ptr::read_unaligned(((&raw mut ((*(rnr)).mld_info).mld_id)) as *const u8)) as i32)) != 0)) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                link_info = (((((((&raw mut ((*(scan_entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((link_idx) as isize))) as *mut partner_link_info);
                qdf_copy_macaddr((((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr), (((((&raw mut (*(rnr)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                (*(link_info)).link_id = ((rnr_mld_info::__bf_get_link_id((((&raw mut (*(rnr)).mld_info)) as *const rnr_mld_info))) as u8);
                (*(link_info)).freq = ((wlan_reg_chan_opclass_to_freq_prefer_global(pdev, ((cc) as *const u8), (((*(rnr)).channel_number) as u8), (((*(rnr)).operating_class) as u8))) as u16);
                if (!(((*(link_info)).freq) != 0)) {
                    __qdf_trace_noop_ret((((21 as i32)) as u32), ((b"freq 0 rnr channel %u op_class %u %pM\0".as_ptr()) as *const u8), (*(rnr)).channel_number, (*(rnr)).operating_class, (((&raw mut ((*(rnr)).bssid).bytes)) as *mut u8));
                }
                (*(link_info)).op_class = (((*(rnr)).operating_class) as u8);
                { let __old = link_idx; let __nv = (__old).wrapping_add(1); link_idx = __nv; __old };
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: next_rnr_idx
            2 => {
                { let __old = rnr_idx; let __nv = (__old).wrapping_add(1); rnr_idx = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                ((*(scan_entry)).ml_info).num_links = link_idx;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 2378
unsafe extern "C" fn util_get_ml_bv_partner_link_info(mut pdev: *mut wlan_objmgr_pdev, mut scan_entry: *mut scan_cache_entry) {
    let mut ml_ie: *mut u8 = ((*(scan_entry)).ie_list).multi_link_bv;
    let mut end_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut is_ml_ie_valid: bool = false;
    let mut offset: u8 = util_get_link_info_offset(ml_ie, (((&raw mut (is_ml_ie_valid))) as *mut bool));
    let mut sta_ctrl: u16 = 0 as u16;
    let mut stactrl_offset: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ielist_offset: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut perstaprof_len: u8 = (0 as u8);
    let mut perstaprof_stainfo_len: u8 = (0 as u8);
    let mut ielist_len: u8 = (0 as u8);
    let mut link_info: *mut partner_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut partner_link_info);
    let mut eid: u8 = (0 as u8);
    let mut link_idx: u8 = (0 as u8);
    let mut ml_ie_len: u64 = (((((*(ml_ie).wrapping_offset(((1 as i32)) as isize))) as u64)).wrapping_add((2u64)));
    util_update_partner_info_from_rnr(pdev, scan_entry);
    if (((!((offset) != 0))) || (((((((offset) as u64)).wrapping_add((4u64)))) >= (ml_ie_len)))) {
        __qdf_trace_noop_ret((((21 as i32)) as u32), ((b"incorrect offset value %d\0".as_ptr()) as *const u8), ((offset) as i32));
        return;
    }
    if (((((*(ml_ie).wrapping_offset((offset) as isize))) as i32)) == ((0 as i32))) {
        perstaprof_len = (*(ml_ie).wrapping_offset((((((offset) as i32)).wrapping_add((1 as i32)))) as isize));
        stactrl_offset = ((((ml_ie).wrapping_offset((((((offset) as i32)).wrapping_add((2 as i32)))) as isize))) as *mut u8);
        end_ptr = ((((((ml_ie).wrapping_offset((offset) as isize))) as *mut u8)).wrapping_offset((((perstaprof_len) as i32)) as isize)).wrapping_offset(((2 as i32)) as isize);
        if (!(((end_ptr) <= ((ml_ie).wrapping_offset((ml_ie_len) as isize))))) {
            if (((((*(ml_ie).wrapping_offset(((1 as i32)) as isize))) as i32)) >= ((255 as i32))) {
                __qdf_trace_noop_ret((((21 as i32)) as u32), ((b"Possible fragmentation in ml_ie for tag_len %d. Ignore the processing\0".as_ptr()) as *const u8), (((*(ml_ie).wrapping_offset(((1 as i32)) as isize))) as i32));
            } else {
                __qdf_trace_noop_ret((((21 as i32)) as u32), ((b"perstaprof exceeds ML IE boundary for tag_len %d. Ignore the processing\0".as_ptr()) as *const u8), (((*(ml_ie).wrapping_offset(((1 as i32)) as isize))) as i32));
            }
            return;
        }
        { let __old = offset; let __nv = __old.wrapping_add((((2 as i32)) as u8)); offset = __nv; __nv };
        sta_ctrl = (*((((ml_ie).wrapping_offset((((offset) as i32)) as isize)) as *mut u16)));
        { let __old = offset; let __nv = __old.wrapping_add((((2 as i32)) as u8)); offset = __nv; __nv };
        perstaprof_stainfo_len = (*(ml_ie).wrapping_offset((offset) as isize));
        { let __old = offset; let __nv = __old.wrapping_add(((((perstaprof_stainfo_len) as i32)) as u8)); offset = __nv; __nv };
        if ((((offset) as u64)) >= (ml_ie_len)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: incorrect offset value %d\0".as_ptr()) as *const u8), ((b"util_get_ml_bv_partner_link_info\0".as_ptr()) as *const u8), ((offset) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return;
        }
        ielist_offset = ((((ml_ie).wrapping_offset((offset) as isize))) as *mut u8);
        if ((((((perstaprof_stainfo_len) as i32)).wrapping_add((2 as i32)))) < (((perstaprof_len) as i32))) {
            if (!(((ielist_offset) <= (end_ptr)))) {
                ielist_len = (0 as u8);
            } else {
                ielist_len = ((((((perstaprof_len) as i32)).wrapping_sub((((2 as i32)).wrapping_add(((perstaprof_stainfo_len) as i32)))))) as u8);
            }
        } else {
            __qdf_trace_noop_ret((((21 as i32)) as u32), ((b"No STA profile IE list found for perstaprof_stainfo_len %d perstaprof_len %d\0".as_ptr()) as *const u8), ((perstaprof_stainfo_len) as i32), ((perstaprof_len) as i32));
            ielist_len = (0 as u8);
        }
        link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut partner_link_info);
        {
            link_idx = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link_idx; let __nv = (__old).wrapping_add(1); link_idx = __nv; __old }; }
                if !(((((link_idx) as i32)) < (((((*(scan_entry)).ml_info).num_links) as i32)))) { break '__kf_loop_1; }
                if ((((((*((((&raw mut ((*(scan_entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((link_idx) as isize))).link_id) as i32)) == (((((sta_ctrl) as i32)) & ((15 as i32))))) {
                    link_info = (((((((&raw mut ((*(scan_entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((link_idx) as isize))) as *mut partner_link_info);
                }
            }
        }
        if !(link_info).is_null() {
            (*(link_info)).csa_ie = wlan_get_ie_ptr_from_eid((((37 as i32)) as u8), ((ielist_offset) as *const u8), ((ielist_len) as i32));
            (*(link_info)).ecsa_ie = wlan_get_ie_ptr_from_eid((((60 as i32)) as u8), ((ielist_offset) as *const u8), ((ielist_len) as i32));
            eid = (((52 as i32)) as u8);
            (*(link_info)).max_cst_ie = wlan_get_ext_ie_ptr_from_ext_id((((((&raw mut (eid))) as *mut u8)) as *const u8), (((1 as i32)) as u8), ((ielist_offset) as *const u8), ((ielist_len) as u16));
        }
    }
}

// source line 2503
unsafe extern "C" fn util_scan_update_ml_info(mut pdev: *mut wlan_objmgr_pdev, mut scan_entry: *mut scan_cache_entry) {
    let mut ml_ie: *mut u8 = ((*(scan_entry)).ie_list).multi_link_bv;
    let mut multi_link_ctrl: u16 = 0 as u16;
    let mut offset: u8 = 0 as u8;
    let mut mlie_min_len: u8 = 0 as u8;
    let mut is_ml_ie_valid: bool = ((1 as i32)) != 0;
    let mut end_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((*(scan_entry)).ml_info).self_link_id = (((255 as i32)) as u8);
    if (((!(!(((*(scan_entry)).ie_list).ehtcap).is_null()))) && (!(((*(scan_entry)).ie_list).multi_link_bv).is_null())) {
        ((*(scan_entry)).ie_list).multi_link_bv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        return;
    }
    if (!(!(((*(scan_entry)).ie_list).multi_link_bv).is_null())) {
        return;
    }
    mlie_min_len = util_get_link_info_offset(ml_ie, (((&raw mut (is_ml_ie_valid))) as *mut bool));
    if (!(is_ml_ie_valid)) {
        ((*(scan_entry)).ie_list).multi_link_bv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        return;
    }
    end_ptr = ((ml_ie).wrapping_offset(((((*(ml_ie).wrapping_offset(((1 as i32)) as isize))) as i32)) as isize)).wrapping_offset(((2u64)) as isize);
    multi_link_ctrl = (*((((ml_ie).wrapping_offset(((3 as i32)) as isize)) as *mut u16)));
    offset = (((5 as i32)) as u8);
    { let __old = offset; let __nv = __old.wrapping_add((((1 as i32)) as u8)); offset = __nv; __nv };
    if ((((ml_ie).wrapping_offset((((offset) as i32)) as isize)).wrapping_offset(((6 as i32)) as isize)) <= (end_ptr)) {
        qdf_mem_copy((((((&raw mut ((*(scan_entry)).ml_info).mld_mac_addr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((ml_ie).wrapping_offset((((offset) as i32)) as isize)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        { let __old = offset; let __nv = __old.wrapping_add((((6 as i32)) as u8)); offset = __nv; __nv };
    }
    ((*(scan_entry)).ml_info).num_links = (0 as u8);
    if (((((multi_link_ctrl) as u64)) & ((16 as u64)))) != 0 {
        if ((((((ml_ie).wrapping_offset((offset) as isize))) as *mut u8)) < (end_ptr)) {
            ((*(scan_entry)).ml_info).self_link_id = (((((((*(ml_ie).wrapping_offset((offset) as isize))) as i32)) & ((15 as i32)))) as u8);
        }
    }
    util_get_ml_bv_partner_link_info(pdev, scan_entry);
}

// source line 2567
unsafe extern "C" fn util_scan_gen_scan_entry(mut pdev: *mut wlan_objmgr_pdev, mut frame: *mut u8, mut frame_len: u64, mut frm_subtype: u32, mut rx_param: *mut mgmt_rx_event_params, mut mbssid_info: *mut scan_mbssid_info, mut scan_list: *mut qdf_list_s) -> u32 {
    let mut hdr: *mut wlan_frame_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_frame_hdr);
    let mut bcn: *mut wlan_bcn_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_bcn_frame);
    let mut status: u32 = (0 as u32);
    let mut ssid: *mut ie_ssid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ie_ssid);
    let mut scan_entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    let mut qbss_load: *mut qbss_load_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qbss_load_ie);
    let mut scan_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut i: u8 = 0 as u8;
    let mut chan_freq: u32 = (0 as u32);
    let mut is_6g_dup_bcon: bool = ((0 as i32)) != 0;
    let mut band_mask: u8 = 0 as u8;
    let mut recv_freq: u32 = (0 as u32);
    scan_entry = ((qdf_mem_malloc_atomic_fl((2080u64), ((b"util_scan_gen_scan_entry\0".as_ptr()) as *const u8), (((2587 as i32)) as u32))) as *mut scan_cache_entry);
    if (!(!(scan_entry).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate memory for scan_entry\0".as_ptr()) as *const u8), ((b"util_scan_gen_scan_entry\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    ((*(scan_entry)).raw_frame).ptr = ((qdf_mem_malloc_atomic_fl(frame_len, ((b"util_scan_gen_scan_entry\0".as_ptr()) as *const u8), (((2594 as i32)) as u32))) as *mut u8);
    if (!(!(((*(scan_entry)).raw_frame).ptr).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate memory for frame\0".as_ptr()) as *const u8), ((b"util_scan_gen_scan_entry\0".as_ptr()) as *const u8));
        __qdf_mem_free(((scan_entry) as *mut core::ffi::c_void));
        return (((2 as i32)) as u32);
    }
    bcn = (((frame).wrapping_offset(((24u64)) as isize)) as *mut wlan_bcn_frame);
    hdr = ((frame) as *mut wlan_frame_hdr);
    (*(scan_entry)).boottime_ns = qdf_get_bootbased_boottime_ns();
    (*(scan_entry)).frm_subtype = ((frm_subtype) as u8);
    qdf_mem_copy((((((&raw mut ((*(scan_entry)).bssid).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(hdr)).i_addr3)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_mem_copy((((((&raw mut ((*(scan_entry)).mac_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(hdr)).i_addr2)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    (*(scan_entry)).seq_num = (((((((*((((((&raw mut (*(hdr)).i_seq)) as *mut u8)) as *mut u16)))) as i32)) >> (((4 as i32)) as u32))) as u16);
    (*(scan_entry)).snr = (((*(rx_param)).snr) as u8);
    (*(scan_entry)).avg_snr = (((((((*(scan_entry)).snr) as u64)).wrapping_mul((128 as u64)))) as u32);
    (*(scan_entry)).rssi_raw = (((*(rx_param)).rssi) as i8);
    (*(scan_entry)).avg_rssi = (((((*(scan_entry)).rssi_raw) as i32)).wrapping_mul((128 as i32)));
    (*(scan_entry)).tsf_delta = (*(rx_param)).tsf_delta;
    (*(scan_entry)).pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    recv_freq = (*(rx_param)).chan_freq;
    qdf_mem_copy((((((&raw mut (*(scan_entry)).per_chain_rssi)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(rx_param)).rssi_ctl)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
    band_mask = (((((1 as u64)) << ((wlan_reg_freq_to_band(recv_freq)) as u32))) as u8);
    if (!((wlan_psoc_nif_fw_ext_cap_get(wlan_pdev_get_psoc(pdev), (((32768 as i32)) as u32))) != 0)) {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
                if (((((*((((&raw mut (*(scan_entry)).per_chain_rssi)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) != ((128 as i32))) {
                    { let __lp = ((((((&raw mut (*(scan_entry)).per_chain_rssi)) as *mut u8)).wrapping_offset((i) as isize))) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add(((((96 as i32)).wrapping_neg()) as u8)); *__lp = __nv; __nv };
                } else {
                    (*((((&raw mut (*(scan_entry)).per_chain_rssi)) as *mut u8)).wrapping_offset((i) as isize)) = (((255 as i32)) as u8);
                }
            }
        }
    }
    (*(scan_entry)).rrm_parent_tsf = ((qdf_system_ticks()) as u32);
    (*(scan_entry)).bcn_int = core::ptr::read_unaligned(((&raw mut (*(bcn)).beacon_interval)) as *const u16);
    if (!(((*(scan_entry)).bcn_int) != 0)) {
        (*(scan_entry)).bcn_int = (((100 as i32)) as u16);
    }
    wlan_capability::__fld_set_value((((&raw mut (*(scan_entry)).cap_info)) as *mut wlan_capability), wlan_capability::__fld_get_value((((&raw mut (*(bcn)).capability)) as *const wlan_capability)));
    qdf_mem_copy((((((&raw mut ((*(scan_entry)).tsf_info).data)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn)).timestamp)) as *mut u8)) as *const core::ffi::c_void), (((8 as i32)) as u32));
    (*(scan_entry)).erp = (((1 as i32)) as u8);
    (*(scan_entry)).scan_entry_time = qdf_mc_timer_get_system_time();
    ((*(scan_entry)).raw_frame).len = ((frame_len) as u32);
    qdf_mem_copy(((((*(scan_entry)).raw_frame).ptr) as *mut core::ffi::c_void), ((frame) as *const core::ffi::c_void), ((frame_len) as u32));
    status = util_scan_populate_bcn_ie_list(pdev, scan_entry, (((&raw mut (chan_freq))) as *mut u32), band_mask);
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((((*(scan_entry)).raw_frame).ptr) as *mut core::ffi::c_void));
        __qdf_mem_free(((scan_entry) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    }
    ssid = ((((*(scan_entry)).ie_list).ssid) as *mut ie_ssid);
    if ((!(ssid).is_null()) && (((((core::ptr::read_unaligned(((&raw mut (*(ssid)).ssid_len)) as *const u8)) as i32)) > ((32 as i32))))) {
        __qdf_mem_free(((((*(scan_entry)).raw_frame).ptr) as *mut core::ffi::c_void));
        __qdf_mem_free(((scan_entry) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    }
    if !(((*(scan_entry)).ie_list).p2p).is_null() {
        (*(scan_entry)).is_p2p = ((1 as i32)) != 0;
    }
    if (((!((chan_freq) != 0))) && (!(util_scan_entry_hecap(scan_entry)).is_null())) {
        status = util_scan_get_chan_from_he_6g_params(pdev, scan_entry, (((&raw mut (chan_freq))) as *mut u32), (((&raw mut (is_6g_dup_bcon))) as *mut bool), band_mask, recv_freq);
        if (((0 as u32)) != (status)) {
            __qdf_mem_free(((((*(scan_entry)).raw_frame).ptr) as *mut core::ffi::c_void));
            __qdf_mem_free(((scan_entry) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        }
    }
    if (chan_freq) != 0 {
        ((*(scan_entry)).channel).chan_freq = chan_freq;
    }
    if (!((((*(scan_entry)).channel).chan_freq) != 0)) {
        ((*(scan_entry)).channel).chan_freq = recv_freq;
    } else {
        if ((recv_freq) != (((*(scan_entry)).channel).chan_freq)) {
            if (((!(wlan_reg_is_49ghz_freq(((*(scan_entry)).channel).chan_freq)))) && ((!(is_6g_dup_bcon)))) {
                (*(scan_entry)).channel_mismatch = ((1 as i32)) != 0;
            }
        }
    }
    if util_scan_is_hidden_ssid(ssid) {
        ((*(scan_entry)).ie_list).ssid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (*(scan_entry)).is_hidden_ssid = ((1 as i32)) != 0;
    } else {
        qdf_mem_copy((((((&raw mut ((*(scan_entry)).ssid).ssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(ssid)).ssid)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*(ssid)).ssid_len)) as *const u8)) as u32));
        ((*(scan_entry)).ssid).length = core::ptr::read_unaligned(((&raw mut (*(ssid)).ssid_len)) as *const u8);
        (*(scan_entry)).hidden_ssid_timestamp = (*(scan_entry)).scan_entry_time;
    }
    qdf_mem_copy((((((&raw mut (*(scan_entry)).mbssid_info)) as *mut scan_mbssid_info)) as *mut core::ffi::c_void), ((mbssid_info) as *const core::ffi::c_void), (((18u64)) as u32));
    (*(scan_entry)).phy_mode = util_scan_get_phymode(pdev, scan_entry);
    (*(scan_entry)).non_intersected_phymode = (*(scan_entry)).phy_mode;
    (*(scan_entry)).nss = ((util_scan_scm_calc_nss_supported_by_ap(scan_entry)) as u8);
    scm_fill_adaptive_11r_cap(scan_entry);
    util_scan_set_security(scan_entry);
    util_scan_scm_update_bss_with_esp_data(scan_entry);
    qbss_load = ((util_scan_entry_qbssload(scan_entry)) as *mut qbss_load_ie);
    if !(qbss_load).is_null() {
        (*(scan_entry)).qbss_chan_load = core::ptr::read_unaligned(((&raw mut (*(qbss_load)).qbss_chan_load)) as *const u8);
    }
    scan_node = ((qdf_mem_malloc_atomic_fl((32u64), ((b"util_scan_gen_scan_entry\0".as_ptr()) as *const u8), (((2737 as i32)) as u32))) as *mut scan_cache_node);
    if (!(!(scan_node).is_null())) {
        __qdf_mem_free(((((*(scan_entry)).raw_frame).ptr) as *mut core::ffi::c_void));
        __qdf_mem_free(((scan_entry) as *mut core::ffi::c_void));
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate memory for scan_node\0".as_ptr()) as *const u8), ((b"util_scan_gen_scan_entry\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((!(({ let mut mode: u32 = (*(scan_entry)).phy_mode;
((((((((((((((((((((((mode) == ((((31 as i32)) as u32)))) || (((mode) == ((((32 as i32)) as u32)))))) || (((mode) == ((((33 as i32)) as u32)))))) || (((mode) == ((((36 as i32)) as u32)))))) || (((mode) == ((((34 as i32)) as u32)))))) || (((mode) == ((((35 as i32)) as u32)))))) || (((mode) == ((((37 as i32)) as u32)))))) || (((mode) == ((((38 as i32)) as u32)))))) || (((mode) == ((((39 as i32)) as u32)))))) || (((mode) == ((((40 as i32)) as u32)))))) as i32) }) != 0))) && (((!(util_scan_entry_ehtcap(scan_entry)).is_null()) || (!(util_scan_entry_bv_ml_ie(scan_entry)).is_null())))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"EHT cap present but phymode %d not EHT, reset eht info\0".as_ptr()) as *const u8), (*(scan_entry)).phy_mode);
        util_scan_entry_reset_11be_caps(scan_entry);
    }
    util_scan_update_ml_info(pdev, scan_entry);
    (*(scan_node)).entry = scan_entry;
    qdf_list_insert_front(scan_list, (((&raw mut (*(scan_node)).node)) as *mut list_head));
    return status;
}

// source line 2774
unsafe extern "C" fn util_is_noninh_ie(mut elem_id: u8, mut non_inh_list: *mut u8, mut len: i8) -> bool {
    let mut count: i32 = 0 as i32;
    {
        count = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
            if !(((count) < (((len) as i32)))) { break '__kf_loop_1; }
            if ((((elem_id) as i32)) == ((((*(non_inh_list).wrapping_offset((count) as isize))) as i32))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 2800
unsafe extern "C" fn util_scan_find_noninheritance_ie(mut elem_id: u8, mut ies: *mut u8, mut len: i32) -> *mut u8 {
    if (!(!(ies).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    '__kf_loop_1: while ((((len) >= ((3 as i32)))) && (((len) >= ((((((*(ies).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32))))))) {
        if (((((((*(ies).wrapping_offset(((0 as i32)) as isize))) as i32)) == (((elem_id) as i32)))) && ((((((*(ies).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((56 as i32))))) {
            return ies;
        }
        { let __old = len; let __nv = __old.wrapping_sub((((((*(ies).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))); len = __nv; __nv };
        { let __old = ies; let __nv = __old.wrapping_offset(((((((*(ies).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as isize); ies = __nv; __nv };
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
}

// source line 2830
unsafe extern "C" fn util_scan_find_ie(mut eid: u8, mut ies: *mut u8, mut len: i32) -> *mut u8 {
    if (!(!(ies).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    '__kf_loop_1: while ((((len) >= ((2 as i32)))) && (((len) >= ((((((*(ies).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32))))))) {
        if (((((*(ies).wrapping_offset(((0 as i32)) as isize))) as i32)) == (((eid) as i32))) {
            return ies;
        }
        { let __old = len; let __nv = __old.wrapping_sub((((((*(ies).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))); len = __nv; __nv };
        { let __old = ies; let __nv = __old.wrapping_offset(((((((*(ies).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as isize); ies = __nv; __nv };
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
}

// source line 2847
unsafe extern "C" fn util_gen_new_bssid(mut bssid: *mut u8, mut max_bssid: u8, mut mbssid_index: u8, mut new_bssid_addr: *mut u8) {
    let mut lsb_n: u8 = 0 as u8;
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            (*(new_bssid_addr).wrapping_offset((i) as isize)) = (*(bssid).wrapping_offset((i) as isize));
        }
    }
    lsb_n = (((((((*(new_bssid_addr).wrapping_offset(((5 as i32)) as isize))) as i32)) & ((((((1 as i32)) << ((((max_bssid) as i32)) as u32))).wrapping_sub((1 as i32)))))) as u8);
    { let __lp = (((new_bssid_addr).wrapping_offset(((5 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((((1 as i32)) << ((((max_bssid) as i32)) as u32))).wrapping_sub((1 as i32)))))) as u8))); *__lp = __nv; __nv };
    { let __lp = (((new_bssid_addr).wrapping_offset(((5 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((({ let __a: i32 = ((((lsb_n) as i32)).wrapping_add(((mbssid_index) as i32))); let __b: i32 = (((1 as i32)) << ((((max_bssid) as i32)) as u32)); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8))); *__lp = __nv; __nv };
}

// source line 2896
unsafe extern "C" fn util_parse_noninheritance_list(mut extn_elem: *mut u8, mut elem_list: *mut *mut u8, mut extn_elem_list: *mut *mut u8, mut ninh: *mut non_inheritance_ie) {
    let mut extn_rem_len: i8 = (0 as i8);
    if (((((*(extn_elem).wrapping_offset(((3 as i32)) as isize))) as i32)) < ((((*(extn_elem).wrapping_offset(((1 as i32)) as isize))) as i32))) {
        extn_rem_len = (((((((*(extn_elem).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_sub((2 as i32)))) as i8);
        (*(ninh)).non_inherit = ((1 as i32)) != 0;
        if (((((extn_rem_len) as i32)) != 0) && (((((*(extn_elem).wrapping_offset(((3 as i32)) as isize))) as i32)) != 0)) {
            if ((((extn_rem_len) as i32)) >= ((((*(extn_elem).wrapping_offset(((3 as i32)) as isize))) as i32))) {
                (*(ninh)).list_len = (*(extn_elem).wrapping_offset(((3 as i32)) as isize));
                (*(elem_list)) = (extn_elem).wrapping_offset(((4 as i32)) as isize);
                { let __old = extn_rem_len; let __nv = __old.wrapping_sub((((((*(ninh)).list_len) as i32)) as i8)); extn_rem_len = __nv; __nv };
            } else {
                (*(ninh)).non_inherit = ((0 as i32)) != 0;
                (*(extn_elem).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
            }
        }
        { let __old = extn_rem_len; let __nv = (__old).wrapping_sub(1); extn_rem_len = __nv; __old };
        if ((((extn_rem_len) as i32)) > ((0 as i32))) {
            if (!(((*(ninh)).list_len) != 0)) {
                (*(ninh)).extn_len = (*(extn_elem).wrapping_offset(((4 as i32)) as isize));
            } else {
                (*(ninh)).extn_len = (*(extn_elem).wrapping_offset(((((4 as i32)).wrapping_add((((*(ninh)).list_len) as i32)))) as isize));
            }
            if ((((extn_rem_len) as i32)) != ((((*(ninh)).extn_len) as i32))) {
                (*(ninh)).non_inherit = ((0 as i32)) != 0;
                (*(extn_elem).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
            }
            if ((*(ninh)).extn_len) != 0 {
                (*(extn_elem_list)) = (((extn_elem).wrapping_offset(((((*(ninh)).list_len) as i32)) as isize)).wrapping_offset(((4 as i32)) as isize)).wrapping_offset(((1 as i32)) as isize);
            }
        }
    }
}

// source line 2996
unsafe extern "C" fn util_handle_rnr_ie_for_mbssid(mut rnr: *const u8, mut bssid_index: u8, mut pos: *mut u8) -> i32 {
    let mut rnr_len: u64 = 0 as u64;
    let mut data: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut rnr_end: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut rnr_new: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut neighbor_ap_info: *mut neighbor_ap_info_field = (core::ptr::null_mut::<core::ffi::c_void>() as *mut neighbor_ap_info_field);
    let mut mld_param: *mut rnr_mld_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rnr_mld_info);
    let mut tbtt_type: u8 = 0 as u8;
    let mut tbtt_len: u8 = 0 as u8;
    let mut tbtt_count: u8 = 0 as u8;
    let mut mld_pos: u8 = 0 as u8;
    let mut mld_id: u8 = 0 as u8;
    let mut i: i32 = 0 as i32;
    let mut copy_len: i32 = 0 as i32;
    let mut tbtt_info_field_count: u32 = 0 as u32;
    let mut tbtt_info_field_len: u32 = (0 as u32);
    let mut nbr_ap_info_len: u8 = (((4u64)) as u8);
    rnr_len = (((*(rnr).wrapping_offset(((1 as i32)) as isize))) as u64);
    rnr_end = ((rnr).wrapping_offset((rnr_len) as isize)).wrapping_offset(((2 as i32)) as isize);
    rnr_new = pos;
    qdf_mem_copy(((pos) as *mut core::ffi::c_void), ((rnr) as *const core::ffi::c_void), (((2 as i32)) as u32));
    { let __old = pos; let __nv = __old.wrapping_offset(((2 as i32)) as isize); pos = __nv; __nv };
    data = (rnr).wrapping_offset(((2 as i32)) as isize);
    '__kf_loop_1: while (((data).wrapping_offset(((4u64)) as isize)) <= (rnr_end)) {
        neighbor_ap_info = ((data) as *mut neighbor_ap_info_field);
        tbtt_count = ((tbtt_information_header::__bf_get_tbtt_info_count((((&raw mut (*(neighbor_ap_info)).tbtt_header)) as *const tbtt_information_header))) as u8);
        tbtt_len = ((tbtt_information_header::__bf_get_tbtt_info_length((((&raw mut (*(neighbor_ap_info)).tbtt_header)) as *const tbtt_information_header))) as u8);
        tbtt_type = ((tbtt_information_header::__bf_get_tbbt_info_fieldtype((((&raw mut (*(neighbor_ap_info)).tbtt_header)) as *const tbtt_information_header))) as u8);
        __qdf_trace_noop((((21 as i32)) as u32), ((b"channel number %d, op class %d, bssid_index %d\0".as_ptr()) as *const u8), (((*(neighbor_ap_info)).channel_number) as i32), (((*(neighbor_ap_info)).operating_class) as i32), ((bssid_index) as i32));
        __qdf_trace_noop((((21 as i32)) as u32), ((b"tbtt_count %d, tbtt_length %d, tbtt_type %d\0".as_ptr()) as *const u8), ((tbtt_count) as i32), ((tbtt_len) as i32), ((tbtt_type) as i32));
        copy_len = ((((((tbtt_len) as i32)).wrapping_mul(((((tbtt_count) as i32)).wrapping_add((1 as i32)))))).wrapping_add(((nbr_ap_info_len) as i32)));
        if (((data).wrapping_offset((copy_len) as isize)) > (rnr_end)) {
            return (0 as i32);
        }
        if ((((tbtt_len) as i32)) >= ((16 as i32))) {
            mld_pos = (((13 as i32)) as u8);
        } else {
            mld_pos = (0 as u8);
        }
        if ((((((mld_pos) as i32)) == ((0 as i32)))) || (((((tbtt_type) as i32)) != ((0 as i32))))) {
            __qdf_trace_noop((((21 as i32)) as u32), ((b"no MLD params, tbtt_type %d\0".as_ptr()) as *const u8), ((tbtt_type) as i32));
            qdf_mem_copy(((pos) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), ((copy_len) as u32));
            { let __old = pos; let __nv = __old.wrapping_offset((copy_len) as isize); pos = __nv; __nv };
            { let __old = data; let __nv = __old.wrapping_offset((copy_len) as isize); data = __nv; __nv };
            continue '__kf_loop_1;
        }
        qdf_mem_copy(((pos) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), ((nbr_ap_info_len) as u32));
        neighbor_ap_info = ((pos) as *mut neighbor_ap_info_field);
        { let __old = pos; let __nv = __old.wrapping_offset((((nbr_ap_info_len) as i32)) as isize); pos = __nv; __nv };
        { let __old = data; let __nv = __old.wrapping_offset((((nbr_ap_info_len) as i32)) as isize); data = __nv; __nv };
        tbtt_info_field_count = (0 as u32);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((((tbtt_count) as i32)).wrapping_add((1 as i32)))))) { break '__kf_loop_2; }
                mld_param = ((((((data).wrapping_offset((mld_pos) as isize))) as *const u8)) as *mut rnr_mld_info);
                mld_id = core::ptr::read_unaligned(((&raw mut (*(mld_param)).mld_id)) as *const u8);
                if ((((mld_id) as i32)) == ((0 as i32))) {
                    { let __old = tbtt_info_field_len; let __nv = __old.wrapping_add(((tbtt_len) as u32)); tbtt_info_field_len = __nv; __nv };
                    { let __old = data; let __nv = __old.wrapping_offset((((tbtt_len) as i32)) as isize); data = __nv; __nv };
                    { let __old = tbtt_info_field_count; let __nv = (__old).wrapping_add(1); tbtt_info_field_count = __nv; __old };
                } else {
                    if ((((mld_id) as i32)) == (((bssid_index) as i32))) {
                        qdf_mem_copy(((pos) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), ((tbtt_len) as u32));
                        mld_param = ((((((pos).wrapping_offset((mld_pos) as isize))) as *mut u8)) as *mut rnr_mld_info);
                        __qdf_trace_noop((((21 as i32)) as u32), ((b"change MLD ID from %d to 0\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(mld_param)).mld_id)) as *const u8)) as i32));
                        core::ptr::write_unaligned(((&raw mut (*(mld_param)).mld_id)) as *mut u8, (0 as u8));
                        { let __old = data; let __nv = __old.wrapping_offset((((tbtt_len) as i32)) as isize); data = __nv; __nv };
                        { let __old = pos; let __nv = __old.wrapping_offset((((tbtt_len) as i32)) as isize); pos = __nv; __nv };
                    } else {
                        qdf_mem_copy(((pos) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), ((tbtt_len) as u32));
                        { let __old = data; let __nv = __old.wrapping_offset((((tbtt_len) as i32)) as isize); data = __nv; __nv };
                        { let __old = pos; let __nv = __old.wrapping_offset((((tbtt_len) as i32)) as isize); pos = __nv; __nv };
                    }
                }
            }
        }
        __qdf_trace_noop((((21 as i32)) as u32), ((b"skip %d neighbor info\0".as_ptr()) as *const u8), tbtt_info_field_count);
        if ((tbtt_info_field_count) == (((((((tbtt_count) as i32)).wrapping_add((1 as i32)))) as u32))) {
            { let __old = pos; let __nv = __old.wrapping_offset(((((nbr_ap_info_len) as i32)) as isize).wrapping_neg()); pos = __nv; __nv };
            { let __old = tbtt_info_field_len; let __nv = __old.wrapping_add(((nbr_ap_info_len) as u32)); tbtt_info_field_len = __nv; __nv };
        } else {
            { let __bp = (((&raw mut (*(neighbor_ap_info)).tbtt_header)) as *mut tbtt_information_header); let __old = tbtt_information_header::__bf_get_tbtt_info_count(__bp as *const tbtt_information_header); let __nv = __old.wrapping_sub(((tbtt_info_field_count) as u16)); tbtt_information_header::__bf_set_tbtt_info_count(__bp, __nv); __nv };
        }
    }
    (*(rnr_new).wrapping_offset(((1 as i32)) as isize)) = ((((rnr_len).wrapping_sub(((tbtt_info_field_len) as u64)))) as u8);
    if (((((*(rnr_new).wrapping_offset(((1 as i32)) as isize))) as i32)) > ((0 as i32))) {
        rnr_len = (((((((*(rnr_new).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u64);
    } else {
        rnr_len = (0 as u64);
    }
    return ((rnr_len) as i32);
}

// source line 3153
unsafe extern "C" fn util_can_skip_mbssid_idx_ie(mut ie: *const u8) -> bool {
    if (((((*(ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((85 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 3162
unsafe extern "C" fn util_copy_reporting_ap_vendor_ies(mut psoc: *mut wlan_objmgr_psoc, mut ie: *const u8, mut ie_len: u32, mut buf_ie: *mut u8) -> *mut u8 {
    let mut attr: action_oui_search_attr = { let mut __init: action_oui_search_attr = core::mem::zeroed();
__init.ie_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
    let mut oui_id: u32 = (((16 as i32)) as u32);
    (attr).ie_data = ((ie) as *mut u8);
    (attr).ie_length = ie_len;
    if wlan_action_oui_search(psoc, (((&raw mut (attr))) as *mut action_oui_search_attr), oui_id) {
        qdf_mem_copy(((buf_ie) as *mut core::ffi::c_void), ((ie) as *const core::ffi::c_void), ie_len);
        { let __old = buf_ie; let __nv = __old.wrapping_offset((ie_len) as isize); buf_ie = __nv; __nv };
    }
    return buf_ie;
}

// source line 3190
unsafe extern "C" fn util_gen_new_ie(mut pdev: *mut wlan_objmgr_pdev, mut ie: *mut u8, mut ielen: u32, mut subelement: *mut u8, mut subie_len: u64, mut new_ie: *mut u8, mut bssid_index: u8) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pos: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tmp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tmp_old: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut tmp_new: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut sub_copy: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut extn_elem: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ninh: non_inheritance_ie = { let mut __init: non_inheritance_ie = core::mem::zeroed();
__init.list_len = (0 as u8);
__init };
    let mut elem_list: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut extn_elem_list: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tmp_rem_len: u64 = 0 as u64;
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL PSOC\0".as_ptr()) as *const u8), ((b"util_gen_new_ie\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if ((((subie_len) == ((0 as u64)))) || ((!(!(subelement).is_null())))) {
        return (0 as u32);
    }
    sub_copy = ((__qdf_mem_malloc(subie_len, ((b"util_gen_new_ie\0".as_ptr()) as *const u8), (((3216 as i32)) as u32))) as *mut u8);
    if (!(!(sub_copy).is_null())) {
        return (0 as u32);
    }
    qdf_mem_copy(((sub_copy) as *mut core::ffi::c_void), ((subelement) as *const core::ffi::c_void), ((subie_len) as u32));
    pos = ((((new_ie).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
    tmp_new = ((util_scan_find_ie((0 as u8), sub_copy, ((subie_len) as i32))) as *const u8);
    if !(tmp_new).is_null() {
        __qdf_trace_noop((((21 as i32)) as u32), ((b" SSID %.*s\0".as_ptr()) as *const u8), (((*(tmp_new).wrapping_offset(((1 as i32)) as isize))) as i32), ((((tmp_new).wrapping_offset(((2 as i32)) as isize))) as *const u8));
        if ((((pos).wrapping_offset(((((*(tmp_new).wrapping_offset(((1 as i32)) as isize))) as i32)) as isize)).wrapping_offset(((2 as i32)) as isize)) <= ((new_ie).wrapping_offset((ielen) as isize))) {
            qdf_mem_copy(((pos) as *mut core::ffi::c_void), ((tmp_new) as *const core::ffi::c_void), (((((((*(tmp_new).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u32));
            { let __old = pos; let __nv = __old.wrapping_offset(((((((*(tmp_new).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as isize); pos = __nv; __nv };
        }
    }
    extn_elem = util_scan_find_noninheritance_ie((((255 as i32)) as u8), sub_copy, ((subie_len) as i32));
    if ((!(extn_elem).is_null()) && ((((((*(extn_elem).wrapping_offset(((1 as i32)) as isize))) as i32)) >= ((4 as i32))))) {
        if ((((((((((((extn_elem).wrapping_offset(((((*(extn_elem).wrapping_offset(((1 as i32)) as isize))) as i32)) as isize)).wrapping_offset(((2 as i32)) as isize)) as usize as isize).wrapping_sub((sub_copy) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)) <= (subie_len)) {
            util_parse_noninheritance_list(extn_elem, (((&raw mut (elem_list))) as *mut *mut u8), (((&raw mut (extn_elem_list))) as *mut *mut u8), (((&raw mut (ninh))) as *mut non_inheritance_ie));
        }
    }
    tmp_old = ((util_scan_find_ie((0 as u8), ie, ((ielen) as i32))) as *const u8);
    tmp_old = (if !(tmp_old).is_null() { ((tmp_old).wrapping_offset(((((*(tmp_old).wrapping_offset(((1 as i32)) as isize))) as i32)) as isize)).wrapping_offset(((2 as i32)) as isize) } else { ((ie) as *const u8) });
    if (((((((((tmp_old).wrapping_offset(((2 as i32)) as isize)) as usize as isize).wrapping_sub((ie) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) >= (((ielen) as i64))) {
        __qdf_mem_free(((sub_copy) as *mut core::ffi::c_void));
        return (0 as u32);
    }
    '__kf_loop_1: while ((((((((((tmp_old).wrapping_offset(((((*(tmp_old).wrapping_offset(((1 as i32)) as isize))) as i32)) as isize)).wrapping_offset(((2 as i32)) as isize)) as usize as isize).wrapping_sub((ie) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) <= (((ielen) as i64))) {
        (ninh).non_inh_ie_found = ((0 as i32)) != 0;
        if (ninh).non_inherit {
            if ((ninh).list_len) != 0 {
                (ninh).non_inh_ie_found = util_is_noninh_ie((*(tmp_old).wrapping_offset(((0 as i32)) as isize)), elem_list, (((ninh).list_len) as i8));
            }
            if (((((!((ninh).non_inh_ie_found))) && (((((ninh).extn_len) as i32)) != 0))) && ((((((*(tmp_old).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32))))) {
                (ninh).non_inh_ie_found = util_is_noninh_ie((*(tmp_old).wrapping_offset(((2 as i32)) as isize)), extn_elem_list, (((ninh).extn_len) as i8));
            }
        }
        if ((((((ninh).non_inh_ie_found) as i32)) != 0) || ((((((*(tmp_old).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))))) {
            if ((((((((((tmp_old).wrapping_offset(((((*(tmp_old).wrapping_offset(((1 as i32)) as isize))) as i32)) as isize)).wrapping_offset(((2 as i32)) as isize)) as usize as isize).wrapping_sub((ie) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) >= (((((ielen).wrapping_sub((((2 as i32)) as u32)))) as i64))) {
                break '__kf_loop_1;
            }
            { let __old = tmp_old; let __nv = __old.wrapping_offset(((((((*(tmp_old).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as isize); tmp_old = __nv; __nv };
            continue '__kf_loop_1;
        }
        tmp = util_scan_find_ie((*(tmp_old).wrapping_offset(((0 as i32)) as isize)), sub_copy, ((subie_len) as i32));
        if (!(!(tmp).is_null())) {
            if (((((*(tmp_old).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((201 as i32))) {
                { let __old = pos; let __nv = __old.wrapping_offset((util_handle_rnr_ie_for_mbssid(tmp_old, bssid_index, pos)) as isize); pos = __nv; __nv };
            } else {
                if (((((*(tmp_old).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((71 as i32))) {
                    if ((((pos).wrapping_offset(((((*(tmp_old).wrapping_offset(((1 as i32)) as isize))) as i32)) as isize)).wrapping_offset(((2 as i32)) as isize)) <= ((new_ie).wrapping_offset((ielen) as isize))) {
                        qdf_mem_copy(((pos) as *mut core::ffi::c_void), ((tmp_old) as *const core::ffi::c_void), (((((((*(tmp_old).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u32));
                        { let __old = pos; let __nv = __old.wrapping_offset(((((((*(tmp_old).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as isize); pos = __nv; __nv };
                    }
                }
            }
        } else {
            tmp_rem_len = ((subie_len).wrapping_sub(((((((((tmp) as usize as isize).wrapping_sub((sub_copy) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)));
            if (((((((*(tmp_old).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((221 as i32)))) && (((tmp_rem_len) >= ((((7 as i32)) as u64))))) {
                pos = util_copy_reporting_ap_vendor_ies(psoc, tmp_old, (((((((*(tmp_old).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u32), pos);
            } else {
                if (((((((*(tmp_old).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && (((tmp_rem_len) >= ((((3 as i32)) as u64))))) {
                    if (((((*(tmp_old).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((((*(tmp).wrapping_offset(((2 as i32)) as isize))) as i32))) {
                        if ((((pos).wrapping_offset(((((*(tmp).wrapping_offset(((1 as i32)) as isize))) as i32)) as isize)).wrapping_offset(((2 as i32)) as isize)) <= ((new_ie).wrapping_offset((ielen) as isize))) {
                            qdf_mem_copy(((pos) as *mut core::ffi::c_void), ((tmp) as *const core::ffi::c_void), (((((((*(tmp).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u32));
                            { let __old = pos; let __nv = __old.wrapping_offset(((((((*(tmp).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as isize); pos = __nv; __nv };
                            (*(tmp).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                        }
                    } else {
                        if ((((pos).wrapping_offset(((((*(tmp_old).wrapping_offset(((1 as i32)) as isize))) as i32)) as isize)).wrapping_offset(((2 as i32)) as isize)) <= ((new_ie).wrapping_offset((ielen) as isize))) {
                            qdf_mem_copy(((pos) as *mut core::ffi::c_void), ((tmp_old) as *const core::ffi::c_void), (((((((*(tmp_old).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u32));
                            { let __old = pos; let __nv = __old.wrapping_offset(((((((*(tmp_old).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as isize); pos = __nv; __nv };
                        }
                    }
                } else {
                    if ((((pos).wrapping_offset(((((*(tmp).wrapping_offset(((1 as i32)) as isize))) as i32)) as isize)).wrapping_offset(((2 as i32)) as isize)) <= ((new_ie).wrapping_offset((ielen) as isize))) {
                        qdf_mem_copy(((pos) as *mut core::ffi::c_void), ((tmp) as *const core::ffi::c_void), (((((((*(tmp).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u32));
                        { let __old = pos; let __nv = __old.wrapping_offset(((((((*(tmp).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as isize); pos = __nv; __nv };
                        (*(tmp).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                    }
                }
            }
        }
        if ((((((((((tmp_old).wrapping_offset(((((*(tmp_old).wrapping_offset(((1 as i32)) as isize))) as i32)) as isize)).wrapping_offset(((2 as i32)) as isize)) as usize as isize).wrapping_sub((ie) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) >= (((((ielen).wrapping_sub((((2 as i32)) as u32)))) as i64))) {
            break '__kf_loop_1;
        }
        { let __old = tmp_old; let __nv = __old.wrapping_offset(((((((*(tmp_old).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as isize); tmp_old = __nv; __nv };
    }
    tmp_new = ((sub_copy) as *const u8);
    '__kf_loop_2: while ((((subie_len) > ((0 as u64)))) && (((((((((((((tmp_new).wrapping_offset(((((*(tmp_new).wrapping_offset(((1 as i32)) as isize))) as i32)) as isize)).wrapping_offset(((2 as i32)) as isize)) as usize as isize).wrapping_sub((sub_copy) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)) <= (subie_len)))) {
        if (!((((((((((((*(tmp_new).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((83 as i32)))) || ((((((*(tmp_new).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32)))))) || ((((util_can_skip_mbssid_idx_ie(tmp_new)) as i32)) != 0))) || ((((((((((*(tmp_new).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && (((((*(tmp_new).wrapping_offset(((1 as i32)) as isize))) as i32)) != 0))) && ((((((*(tmp_new).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((56 as i32))))))))) {
            if ((((pos).wrapping_offset(((((*(tmp_new).wrapping_offset(((1 as i32)) as isize))) as i32)) as isize)).wrapping_offset(((2 as i32)) as isize)) <= ((new_ie).wrapping_offset((ielen) as isize))) {
                qdf_mem_copy(((pos) as *mut core::ffi::c_void), ((tmp_new) as *const core::ffi::c_void), (((((((*(tmp_new).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u32));
                { let __old = pos; let __nv = __old.wrapping_offset(((((((*(tmp_new).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as isize); pos = __nv; __nv };
            }
        }
        if ((((((((((((tmp_new).wrapping_offset(((((*(tmp_new).wrapping_offset(((1 as i32)) as isize))) as i32)) as isize)).wrapping_offset(((2 as i32)) as isize)) as usize as isize).wrapping_sub((sub_copy) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)) >= (((subie_len).wrapping_sub((((1 as i32)) as u64))))) {
            break '__kf_loop_2;
        }
        { let __old = tmp_new; let __nv = __old.wrapping_offset(((((((*(tmp_new).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as isize); tmp_new = __nv; __nv };
    }
    __qdf_mem_free(((sub_copy) as *mut core::ffi::c_void));
    if ((pos) > (new_ie)) {
        return ((((((((pos) as usize as isize).wrapping_sub((new_ie) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u32);
    } else {
        return (0 as u32);
    }
    0 as u32
}

// source line 3412
unsafe extern "C" fn util_handle_nontx_prof(mut mbssid_elem: *mut u8, mut subelement: *mut u8, mut next_subelement: *mut u8, mut mbssid_info: *mut scan_mbssid_info, mut bssid: *mut u8, mut new_bssid: *mut u8) -> u32 {
    let mut mbssid_index_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut prof_len: u32 = (((*(subelement).wrapping_offset(((1 as i32)) as isize))) as u32);
    if (*(mbssid_info)).split_prof_continue {
        if (((((((*(subelement).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((0 as i32)))) || ((((((*(subelement).wrapping_offset(((1 as i32)) as isize))) as i32)) < ((3 as i32))))) {
            return (((1 as i32)) as u32);
        }
    } else {
        if (((((((*(subelement).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((0 as i32)))) || ((((((*(subelement).wrapping_offset(((1 as i32)) as isize))) as i32)) < ((4 as i32))))) {
            return (((2 as i32)) as u32);
        }
    }
    if (*(mbssid_info)).split_profile {
        if (((((*(next_subelement).wrapping_offset(((2 as i32)) as isize))) as i32)) != ((83 as i32))) {
            (*(mbssid_info)).prof_residue = ((1 as i32)) != 0;
        }
    }
    if (((!((*(mbssid_info)).split_prof_continue))) && ((((((((*(subelement).wrapping_offset(((2 as i32)) as isize))) as i32)) != ((83 as i32)))) || ((((((*(subelement).wrapping_offset(((3 as i32)) as isize))) as i32)) != ((2 as i32))))))) {
        return (((2 as i32)) as u32);
    }
    mbssid_index_ie = util_scan_find_ie((((85 as i32)) as u8), (subelement).wrapping_offset(((2 as i32)) as isize), ((prof_len) as i32));
    if (!(!(mbssid_index_ie).is_null())) {
        if (!((*(mbssid_info)).prof_residue)) {
            return (((2 as i32)) as u32);
        }
        (*(mbssid_info)).skip_bssid_copy = ((1 as i32)) != 0;
    } else {
        if (((((((*(mbssid_index_ie).wrapping_offset(((1 as i32)) as isize))) as i32)) < ((1 as i32)))) || ((((((*(mbssid_index_ie).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))))) {
            return (((2 as i32)) as u32);
        }
    }
    if (!((*(mbssid_info)).skip_bssid_copy)) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"trans_bssid %pM\0".as_ptr()) as *const u8), bssid);
        qdf_mem_copy((((((&raw mut (*(mbssid_info)).trans_bssid)) as *mut u8)) as *mut core::ffi::c_void), ((bssid) as *const core::ffi::c_void), (((6 as i32)) as u32));
        (*(mbssid_info)).profile_num = (*(mbssid_index_ie).wrapping_offset(((2 as i32)) as isize));
        util_gen_new_bssid(bssid, (*(mbssid_elem).wrapping_offset(((2 as i32)) as isize)), (*(mbssid_index_ie).wrapping_offset(((2 as i32)) as isize)), new_bssid);
        qdf_mem_copy((((((&raw mut (*(mbssid_info)).non_trans_bssid)) as *mut u8)) as *mut core::ffi::c_void), ((new_bssid) as *const core::ffi::c_void), (((6 as i32)) as u32));
    }
    (*(mbssid_info)).skip_bssid_copy = ((0 as i32)) != 0;
    return (0 as u32);
}

// source line 3507
unsafe extern "C" fn util_scan_is_split_prof_found(mut next_elem: *mut u8, mut ie: *mut u8, mut ielen: u32) -> bool {
    let mut next_mbssid_elem: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if ((((next_elem).wrapping_offset(((2 as i32)) as isize)).wrapping_offset(((4 as i32)) as isize)) > ((ie).wrapping_offset((ielen) as isize))) {
        return ((0 as i32)) != 0;
    }
    if (((((*(next_elem).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((71 as i32))) {
        if (((((((*(next_elem).wrapping_offset(((1 as i32)) as isize))) as i32)) >= ((4 as i32)))) && ((((((*(next_elem).wrapping_offset(((5 as i32)) as isize))) as i32)) != ((83 as i32))))) {
            return ((1 as i32)) != 0;
        }
    } else {
        next_mbssid_elem = util_scan_find_ie((((71 as i32)) as u8), next_elem, ((((((ielen) as i64)).wrapping_sub(((((((next_elem) as usize as isize).wrapping_sub((ie) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)))) as i32));
        if (!(!(next_mbssid_elem).is_null())) {
            return ((0 as i32)) != 0;
        }
        if (((((((*(next_mbssid_elem).wrapping_offset(((1 as i32)) as isize))) as i32)) >= ((4 as i32)))) && ((((((*(next_mbssid_elem).wrapping_offset(((5 as i32)) as isize))) as i32)) != ((83 as i32))))) {
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 3539
unsafe extern "C" fn util_scan_parse_mbssid(mut pdev: *mut wlan_objmgr_pdev, mut frame: *mut u8, mut frame_len: u64, mut frm_subtype: u32, mut rx_param: *mut mgmt_rx_event_params, mut scan_list: *mut qdf_list_s) -> u32 {
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut bcn: *mut wlan_bcn_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_bcn_frame);
    let mut hdr: *mut wlan_frame_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_frame_hdr);
    let mut mbssid_info: scan_mbssid_info = { let mut __init: scan_mbssid_info = core::mem::zeroed();
__init.profile_num = (0 as u8);
__init };
    let mut status: u32 = 0 as u32;
    let mut pos: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut subelement: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut next_elem: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut mbssid_elem: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut subie_len: u32 = 0 as u32;
    let mut new_ie_len: u32 = 0 as u32;
    let mut ielen: u32 = 0 as u32;
    let mut next_subelement: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut new_bssid: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut bssid: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut new_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut split_prof_start: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut split_prof_end: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut new_frame: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut new_frame_len: i32 = (0 as i32);
    let mut split_prof_len: i32 = (0 as i32);
    let mut retval: u32 = 0 as u32;
    let mut nontx_profile: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    scan_obj = wlan_pdev_get_scan_obj(pdev);
    if (!(!(scan_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    hdr = ((frame) as *mut wlan_frame_hdr);
    bcn = (((frame).wrapping_offset(((24u64)) as isize)) as *mut wlan_bcn_frame);
    ie = (((((&raw mut (*(bcn)).ie)) as *mut ie_header)) as *mut u8);
    ielen = ((((((((frame_len).wrapping_sub((24u64)))).wrapping_sub((12 as u64)))) as u16)) as u32);
    qdf_mem_copy((((((&raw mut (bssid))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(hdr)).i_addr3)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    if (!(!(util_scan_find_ie((((71 as i32)) as u8), ie, ((ielen) as i32))).is_null())) {
        return (((16 as i32)) as u32);
    }
    pos = ie;
    new_ie = ((__qdf_mem_malloc(((ielen) as u64), ((b"util_scan_parse_mbssid\0".as_ptr()) as *const u8), (((3578 as i32)) as u32))) as *mut u8);
    if (!(!(new_ie).is_null())) {
        return (((2 as i32)) as u32);
    }
    '__kf_loop_1: while ((pos) < (((ie).wrapping_offset((ielen) as isize)).wrapping_offset(((2 as i32)) as isize))) {
        mbssid_elem = util_scan_find_ie((((71 as i32)) as u8), pos, ((((((ielen) as i64)).wrapping_sub(((((((pos) as usize as isize).wrapping_sub((ie) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)))) as i32));
        if (!(!(mbssid_elem).is_null())) {
            break '__kf_loop_1;
        }
        if (!(((*(mbssid_elem).wrapping_offset(((1 as i32)) as isize))) != 0)) {
            __qdf_trace_noop_ret((((21 as i32)) as u32), ((b"MBSSID IE is of length zero\0".as_ptr()) as *const u8));
            break '__kf_loop_1;
        }
        (mbssid_info).profile_count = (((((1 as i32)) << (((((*(mbssid_elem).wrapping_offset(((2 as i32)) as isize))) as i32)) as u32))) as u8);
        next_elem = ((mbssid_elem).wrapping_offset(((((*(mbssid_elem).wrapping_offset(((1 as i32)) as isize))) as i32)) as isize)).wrapping_offset(((2 as i32)) as isize);
        if (((!((mbssid_info).split_profile))) && ((((((*(mbssid_elem).wrapping_offset(((1 as i32)) as isize))) as i32)) < ((4 as i32))))) {
            break '__kf_loop_1;
        }
        (mbssid_info).split_profile = util_scan_is_split_prof_found(next_elem, ie, ielen);
        {
            subelement = (mbssid_elem).wrapping_offset(((3 as i32)) as isize);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = subelement; let __nv = __old.wrapping_offset(((((2 as i32)).wrapping_add((((*(subelement).wrapping_offset(((1 as i32)) as isize))) as i32)))) as isize); subelement = __nv; __nv }; }
                if !(((subelement) < ((next_elem).wrapping_offset((((1 as i32)) as isize).wrapping_neg())))) { break '__kf_loop_2; }
                subie_len = (((*(subelement).wrapping_offset(((1 as i32)) as isize))) as u32);
                if (mbssid_info).prof_residue {
                    (mbssid_info).split_prof_continue = ((1 as i32)) != 0;
                } else {
                    (mbssid_info).split_prof_continue = ((0 as i32)) != 0;
                }
                if ((subie_len) > ((((252 as i32)) as u32))) {
                    __qdf_trace_noop_ret((((21 as i32)) as u32), ((b"Corrupt frame with subie_len: %d split_prof_continue: %d,prof_residue: %d\0".as_ptr()) as *const u8), subie_len, (((mbssid_info).split_prof_continue) as i32), (((mbssid_info).prof_residue) as i32));
                    if (mbssid_info).split_prof_continue {
                        __qdf_mem_free(((split_prof_start) as *mut core::ffi::c_void));
                        split_prof_start = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                    }
                    __qdf_mem_free(((new_ie) as *mut core::ffi::c_void));
                    return (((4 as i32)) as u32);
                }
                if ((((((((next_elem) as usize as isize).wrapping_sub((subelement) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) < ((((((((2 as i32)) as u32)).wrapping_add(subie_len))) as i64))) {
                    break '__kf_loop_2;
                }
                next_subelement = ((subelement).wrapping_offset((subie_len) as isize)).wrapping_offset(((2 as i32)) as isize);
                retval = util_handle_nontx_prof(mbssid_elem, subelement, next_subelement, (((&raw mut (mbssid_info))) as *mut scan_mbssid_info), (((&raw mut (bssid))) as *mut u8), (((&raw mut (new_bssid))) as *mut u8));
                if ((retval) == ((((1 as i32)) as u32))) {
                    __qdf_trace_noop_ret((((21 as i32)) as u32), ((b"Corrupt frame with ID_POS: %d,TAG_LEN_POS: %d\0".as_ptr()) as *const u8), (((*(subelement).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(subelement).wrapping_offset(((1 as i32)) as isize))) as i32));
                    __qdf_mem_free(((split_prof_start) as *mut core::ffi::c_void));
                    split_prof_start = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                    __qdf_mem_free(((new_ie) as *mut core::ffi::c_void));
                    return (((4 as i32)) as u32);
                } else {
                    if ((retval) == ((((2 as i32)) as u32))) {
                        continue '__kf_loop_2;
                    }
                }
                if (mbssid_info).prof_residue {
                    if (!((mbssid_info).split_prof_continue)) {
                        split_prof_start = ((__qdf_mem_malloc(((ielen) as u64), ((b"util_scan_parse_mbssid\0".as_ptr()) as *const u8), (((3699 as i32)) as u32))) as *mut u8);
                        if (!(!(split_prof_start).is_null())) {
                            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Malloc failed\0".as_ptr()) as *const u8), ((b"util_scan_parse_mbssid\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                            __qdf_mem_free(((new_ie) as *mut core::ffi::c_void));
                            return (((2 as i32)) as u32);
                        }
                        qdf_mem_copy(((split_prof_start) as *mut core::ffi::c_void), ((subelement) as *const core::ffi::c_void), ((subie_len).wrapping_add((((2 as i32)) as u32))));
                        split_prof_end = ((split_prof_start).wrapping_offset((subie_len) as isize)).wrapping_offset(((2 as i32)) as isize);
                        break '__kf_loop_2;
                    }
                    if !(split_prof_end).is_null() {
                        qdf_mem_copy(((split_prof_end) as *mut core::ffi::c_void), (((subelement).wrapping_offset(((2 as i32)) as isize)) as *const core::ffi::c_void), subie_len);
                        { let __old = split_prof_end; let __nv = __old.wrapping_offset((subie_len) as isize); split_prof_end = __nv; __nv };
                    }
                    if (((!((mbssid_info).split_profile))) || ((((((*(next_subelement).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((83 as i32))))) {
                        (mbssid_info).prof_residue = ((0 as i32)) != 0;
                    }
                    if (mbssid_info).prof_residue {
                        break '__kf_loop_2;
                    }
                    if !(split_prof_end).is_null() {
                        split_prof_len = ((((((((((split_prof_end) as usize as isize).wrapping_sub((split_prof_start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)).wrapping_sub((((2 as i32)) as i64)))) as i32);
                    }
                }
                if (mbssid_info).split_prof_continue {
                    if (!(!(split_prof_start).is_null())) {
                        break '__kf_loop_2;
                    }
                    nontx_profile = split_prof_start;
                    subie_len = ((split_prof_len) as u32);
                } else {
                    nontx_profile = subelement;
                }
                new_ie_len = util_gen_new_ie(pdev, ie, ielen, (nontx_profile).wrapping_offset(((2 as i32)) as isize), ((subie_len) as u64), new_ie, (mbssid_info).profile_num);
                if (!((new_ie_len) != 0)) {
                    if (mbssid_info).split_prof_continue {
                        __qdf_mem_free(((split_prof_start) as *mut core::ffi::c_void));
                        split_prof_start = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                        split_prof_end = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                        split_prof_len = (0 as i32);
                    }
                    continue '__kf_loop_2;
                }
                new_frame_len = ((((((frame_len).wrapping_sub(((ielen) as u64)))).wrapping_add(((new_ie_len) as u64)))) as i32);
                if ((((new_frame_len) < ((0 as i32)))) || (((((new_frame_len) as u64)) > (frame_len)))) {
                    if (mbssid_info).split_prof_continue {
                        __qdf_mem_free(((split_prof_start) as *mut core::ffi::c_void));
                        split_prof_start = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                    }
                    __qdf_mem_free(((new_ie) as *mut core::ffi::c_void));
                    __qdf_trace_noop_ret((((21 as i32)) as u32), ((b"Invalid frame:Stop MBSSIE parsing, Frame_len: %zu ielen:%u,new_ie_len:%u\0".as_ptr()) as *const u8), frame_len, ielen, new_ie_len);
                    return (((4 as i32)) as u32);
                }
                new_frame = ((__qdf_mem_malloc(((new_frame_len) as u64), ((b"util_scan_parse_mbssid\0".as_ptr()) as *const u8), (((3809 as i32)) as u32))) as *mut u8);
                if (!(!(new_frame).is_null())) {
                    if (mbssid_info).split_prof_continue {
                        __qdf_mem_free(((split_prof_start) as *mut core::ffi::c_void));
                        split_prof_start = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                    }
                    __qdf_mem_free(((new_ie) as *mut core::ffi::c_void));
                    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Malloc for new_frame failed\0".as_ptr()) as *const u8), ((b"util_scan_parse_mbssid\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: split_prof_continue: %d\0".as_ptr()) as *const u8), ((b"util_scan_parse_mbssid\0".as_ptr()) as *const u8), (((mbssid_info).split_prof_continue) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                    return (((2 as i32)) as u32);
                }
                qdf_mem_copy(((new_frame) as *mut core::ffi::c_void), ((frame) as *const core::ffi::c_void), (((36 as i32)) as u32));
                hdr = ((new_frame) as *mut wlan_frame_hdr);
                qdf_mem_copy((((((&raw mut (*(hdr)).i_addr2)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (new_bssid))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                qdf_mem_copy((((((&raw mut (*(hdr)).i_addr3)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (new_bssid))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                bcn = (((new_frame).wrapping_offset(((24u64)) as isize)) as *mut wlan_bcn_frame);
                qdf_mem_copy((((((&raw mut (*(bcn)).capability)) as *mut wlan_capability)) as *mut core::ffi::c_void), (((nontx_profile).wrapping_offset(((4 as i32)) as isize)) as *const core::ffi::c_void), (((2 as i32)) as u32));
                qdf_mem_copy(((((new_frame).wrapping_offset(((12 as u64)) as isize)).wrapping_offset(((24u64)) as isize)) as *mut core::ffi::c_void), ((new_ie) as *const core::ffi::c_void), new_ie_len);
                if (((*(scan_obj)).cb).inform_mbssid_bcn_prb_rsp).is_some() {
                    ((((*(scan_obj)).cb).inform_mbssid_bcn_prb_rsp).unwrap_unchecked())(new_frame, ((new_frame_len) as u32), ((frm_subtype) as u8), (((&raw mut (new_bssid))) as *mut u8));
                }
                status = util_scan_gen_scan_entry(pdev, new_frame, ((new_frame_len) as u64), frm_subtype, rx_param, (((&raw mut (mbssid_info))) as *mut scan_mbssid_info), scan_list);
                if (((0 as u32)) != (status)) {
                    if (mbssid_info).split_prof_continue {
                        __qdf_mem_free(((split_prof_start) as *mut core::ffi::c_void));
                        split_prof_start = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                        split_prof_end = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                        split_prof_len = (0 as i32);
                        qdf_mem_zero((((((&raw mut (mbssid_info))) as *mut scan_mbssid_info)) as *mut core::ffi::c_void), (((18u64)) as u32));
                    }
                    __qdf_mem_free(((new_frame) as *mut core::ffi::c_void));
                    __qdf_trace_noop_ret((((21 as i32)) as u32), ((b"failed to generate a scan entry split_prof_continue: %d\0".as_ptr()) as *const u8), (((mbssid_info).split_prof_continue) as i32));
                    break '__kf_loop_2;
                }
                if (mbssid_info).split_prof_continue {
                    __qdf_mem_free(((split_prof_start) as *mut core::ffi::c_void));
                    split_prof_start = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                    split_prof_end = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                    split_prof_len = (0 as i32);
                }
                __qdf_mem_free(((new_frame) as *mut core::ffi::c_void));
            }
        }
        pos = next_elem;
    }
    __qdf_mem_free(((new_ie) as *mut core::ffi::c_void));
    if !(split_prof_start).is_null() {
        __qdf_mem_free(((split_prof_start) as *mut core::ffi::c_void));
    }
    return (0 as u32);
}

// source line 4114
unsafe extern "C" fn util_scan_parse_eht_beacon(mut pdev: *mut wlan_objmgr_pdev, mut frame: *mut u8, mut frame_len: u64, mut ie_list: *mut u8, mut ielen: u32, mut frm_subtype: u32, mut rx_param: *mut mgmt_rx_event_params, mut scan_list: *mut qdf_list_s, mut mbssid_info: *mut scan_mbssid_info, mut mbssid_ie: *mut u8) -> u32 {
    return (0 as u32);
}

// source line 4127
unsafe extern "C" fn util_scan_is_platform_eht_capable(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    return ((0 as i32)) != 0;
}

// source line 4134
unsafe extern "C" fn util_scan_parse_beacon_frame(mut pdev: *mut wlan_objmgr_pdev, mut frame: *mut u8, mut frame_len: u64, mut frm_subtype: u32, mut rx_param: *mut mgmt_rx_event_params, mut scan_list: *mut qdf_list_s) -> u32 {
    let mut bcn: *mut wlan_bcn_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_bcn_frame);
    let mut hdr: *mut wlan_frame_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_frame_hdr);
    let mut mbssid_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut extcap_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ie_len: u32 = (0 as u32);
    let mut status: u32 = (((16 as i32)) as u32);
    let mut mbssid_info: scan_mbssid_info = { let mut __init: scan_mbssid_info = core::mem::zeroed();
__init.profile_num = (0 as u8);
__init };
    let mut ie_list: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut eht_support: bool = ((0 as i32)) != 0;
    hdr = ((frame) as *mut wlan_frame_hdr);
    bcn = (((frame).wrapping_offset(((24u64)) as isize)) as *mut wlan_bcn_frame);
    ie_list = (((((&raw mut (*(bcn)).ie)) as *mut ie_header)) as *mut u8);
    ie_len = ((((((((frame_len).wrapping_sub((24u64)))).wrapping_sub((12 as u64)))) as u16)) as u32);
    extcap_ie = util_scan_find_ie((((127 as i32)) as u8), (((((&raw mut (*(bcn)).ie)) as *mut ie_header)) as *mut u8), ((ie_len) as i32));
    if ((((((!(extcap_ie).is_null()) && ((((((*(extcap_ie).wrapping_offset(((1 as i32)) as isize))) as i32)) >= ((3 as i32)))))) && ((((((*(extcap_ie).wrapping_offset(((1 as i32)) as isize))) as i32)) <= ((255 as i32)))))) && (((((((*(extcap_ie).wrapping_offset(((4 as i32)) as isize))) as i32)) & ((64 as i32)))) != 0)) {
        mbssid_ie = util_scan_find_ie((((71 as i32)) as u8), (((((&raw mut (*(bcn)).ie)) as *mut ie_header)) as *mut u8), ((ie_len) as i32));
        if !(mbssid_ie).is_null() {
            if (((((*(mbssid_ie).wrapping_offset(((1 as i32)) as isize))) as i32)) < ((1 as i32))) {
                __qdf_trace_noop((((21 as i32)) as u32), ((b"MBSSID IE length is wrong %d\0".as_ptr()) as *const u8), (((*(mbssid_ie).wrapping_offset(((1 as i32)) as isize))) as i32));
                return status;
            }
            qdf_mem_copy((((((&raw mut (mbssid_info).trans_bssid)) as *mut [u8; 6])) as *mut core::ffi::c_void), (((((&raw mut (*(hdr)).i_addr3)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            (mbssid_info).profile_count = (((((1 as i32)) << (((((*(mbssid_ie).wrapping_offset(((2 as i32)) as isize))) as i32)) as u32))) as u8);
        }
    }
    eht_support = util_scan_is_platform_eht_capable(pdev);
    if eht_support {
        status = util_scan_parse_eht_beacon(pdev, frame, frame_len, ie_list, ie_len, frm_subtype, rx_param, scan_list, (((&raw mut (mbssid_info))) as *mut scan_mbssid_info), mbssid_ie);
        return status;
    }
    status = util_scan_gen_scan_entry(pdev, frame, frame_len, frm_subtype, rx_param, (((&raw mut (mbssid_info))) as *mut scan_mbssid_info), scan_list);
    if !(mbssid_ie).is_null() {
        status = util_scan_parse_mbssid(pdev, frame, frame_len, frm_subtype, rx_param, scan_list);
    }
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop_ret((((21 as i32)) as u32), ((b"Failed to create scan entry\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 4207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_scan_unpack_beacon_frame(mut pdev: *mut wlan_objmgr_pdev, mut frame: *mut u8, mut frame_len: u64, mut frm_subtype: u32, mut rx_param: *mut mgmt_rx_event_params) -> *mut qdf_list_s {
    let mut scan_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut status: u32 = 0 as u32;
    scan_list = ((qdf_mem_malloc_atomic_fl((24u64), ((b"util_scan_unpack_beacon_frame\0".as_ptr()) as *const u8), (((4214 as i32)) as u32))) as *mut qdf_list_s);
    if (!(!(scan_list).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate scan_list\0".as_ptr()) as *const u8), ((b"util_scan_unpack_beacon_frame\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    }
    qdf_list_create(scan_list, (((500 as i32)) as u32));
    status = util_scan_parse_beacon_frame(pdev, frame, frame_len, frm_subtype, rx_param, scan_list);
    if (((0 as u32)) != (status)) {
        ucfg_scan_purge_results(scan_list);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    }
    return scan_list;
}

// source line 4233
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_scan_entry_update_mlme_info(mut pdev: *mut wlan_objmgr_pdev, mut scan_entry: *mut scan_cache_entry) -> u32 {
    if (((!(!(pdev).is_null()))) || ((!(!(scan_entry).is_null())))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev 0x%pK, scan_entry: 0x%pK\0".as_ptr()) as *const u8), ((b"util_scan_entry_update_mlme_info\0".as_ptr()) as *const u8), pdev, scan_entry);
        return (((4 as i32)) as u32);
    }
    return scm_update_scan_mlme_info(pdev, scan_entry);
}

// source line 4245
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_is_scan_completed(mut event: *mut scan_event, mut success: *mut bool) -> bool {
    if (((((((*(event)).r#type) == ((((1 as i32)) as u32)))) || ((((*(event)).r#type) == ((((4 as i32)) as u32)))))) || ((((*(event)).r#type) == ((((6 as i32)) as u32))))) {
        if (((((*(event)).r#type) == ((((1 as i32)) as u32)))) && ((((*(event)).reason) == ((((1 as i32)) as u32))))) {
            (*(success)) = ((1 as i32)) != 0;
        } else {
            (*(success)) = ((0 as i32)) != 0;
        }
        return ((1 as i32)) != 0;
    }
    (*(success)) = ((0 as i32)) != 0;
    return ((0 as i32)) != 0;
}

// source line 4265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_scan_entry_single_pmk(mut psoc: *mut wlan_objmgr_psoc, mut scan_entry: *mut scan_cache_entry) -> bool {
    if ((!(((*(scan_entry)).ie_list).single_pmk).is_null()) && ((((wlan_mlme_is_sae_single_pmk_enabled(psoc)) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 4276
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_is_bssid_non_tx(mut psoc: *mut wlan_objmgr_psoc, mut bssid: *mut qdf_mac_addr, mut freq: u32) -> bool {
    let mut i: i32 = 0 as i32;
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut channel: *mut meta_rnr_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut meta_rnr_channel);
    let mut rnr_node: *mut scan_rnr_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_rnr_node);
    let mut rnr_channel_db: *mut channel_list_db = (core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_list_db);
    let mut ret: bool = ((0 as i32)) != 0;
    if (!(!(psoc).is_null())) {
        return ((0 as i32)) != 0;
    }
    rnr_channel_db = scm_get_rnr_channel_db(psoc);
    if (!(!(rnr_channel_db).is_null())) {
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(rnr_channel_db)).rnr_db_lock)) as *mut qdf_lock_s));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((60 as u64)))) { break '__kf_loop_1; }
            channel = (((((((&raw mut (*(rnr_channel_db)).channel)) as *mut meta_rnr_channel)).wrapping_offset((i) as isize))) as *mut meta_rnr_channel);
            if (((*(channel)).chan_freq) != (freq)) {
                continue '__kf_loop_1;
            }
            cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            qdf_list_peek_front((((&raw mut (*(channel)).rnr_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
            '__kf_loop_2: while !(cur_node).is_null() {
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                qdf_list_peek_next((((&raw mut (*(channel)).rnr_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
                rnr_node = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_rnr_node) };
                if (((((qdf_is_macaddr_equal((((((&raw mut ((*(rnr_node)).entry).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((bssid) as *const qdf_mac_addr))) as i32)) != 0) && (((((((((*(rnr_node)).entry).bss_params) as i32)) & ((12 as i32)))) == ((4 as i32))))) {
                    ret = ((1 as i32)) != 0;
                    break '__kf_loop_2;
                }
                cur_node = next_node;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(rnr_channel_db)).rnr_db_lock)) as *mut qdf_lock_s));
    return ret;
}

// source line 4324
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_is_scan_entry_non_tx_bssid(mut scan_entry: *mut scan_cache_entry) -> bool {
    if (((((((*(scan_entry)).mbssid_info).profile_num) as i32)) != 0) && ((qdf_mem_cmp((((((&raw mut ((*(scan_entry)).mbssid_info).trans_bssid)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut ((*(scan_entry)).mbssid_info).non_trans_bssid)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 4336
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_scan_entry_renew_timestamp(mut pdev: *mut wlan_objmgr_pdev, mut scan_entry: *mut scan_cache_entry) {
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    (*(scan_entry)).scan_entry_time = qdf_mc_timer_get_system_time();
    (*(scan_entry)).boottime_ns = qdf_get_bootbased_boottime_ns();
    scan_obj = wlan_psoc_get_scan_obj_fl(wlan_pdev_get_psoc(pdev), ((b"util_scan_entry_renew_timestamp\0".as_ptr()) as *const u8), (((4345 as i32)) as u32));
    if (((*(scan_obj)).cb).inform_beacon).is_some() {
        ((((*(scan_obj)).cb).inform_beacon).unwrap_unchecked())(pdev, scan_entry);
    }
}

// source line 4351
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_scan_entry_rsn_by_gen(mut scan_entry: *mut scan_cache_entry, mut rsno_gen: u8) -> *mut u8 {
    if (!(!(scan_entry).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if ((((rsno_gen) as i32)) == ((1 as i32))) {
        return util_scan_entry_rsn(scan_entry);
    }
    if ((((rsno_gen) as i32)) == ((3 as i32))) {
        return util_scan_entry_wifi7_rsno(scan_entry);
    }
    if ((((rsno_gen) as i32)) == ((2 as i32))) {
        return util_scan_entry_wifi6_rsno(scan_entry);
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
}

// source line 4368
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_scan_entry_rsnxe_by_gen(mut scan_entry: *mut scan_cache_entry, mut rsno_gen: u8) -> *mut u8 {
    if (!(!(scan_entry).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if ((((rsno_gen) as i32)) == ((1 as i32))) {
        return ((*(scan_entry)).ie_list).rsnxe;
    }
    return util_scan_entry_rsnxo(scan_entry);
}

// source line 4381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_get_rsnxe_len_by_gen(mut scan_entry: *mut scan_cache_entry, mut rsno_gen: u8) -> u8 {
    if (!(!(scan_entry).is_null())) {
        return (0 as u8);
    }
    if ((((rsno_gen) as i32)) == ((1 as i32))) {
        if !(((*(scan_entry)).ie_list).rsnxe).is_null() {
            return (*(((*(scan_entry)).ie_list).rsnxe).wrapping_offset(((1 as i32)) as isize));
        }
        return (0 as u8);
    }
    if !(util_scan_entry_rsnxo(scan_entry)).is_null() {
        return (((((((*(((*(scan_entry)).ie_list).rsnxo).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_sub((4 as i32)))) as u8);
    }
    return (0 as u8);
}

// source line 4400
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_scan_is_valid_rsn_present(mut entry: *mut scan_cache_entry, mut params: *mut wlan_crypto_params) -> u32 {
    let mut rsn_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut status: u32 = (((4 as i32)) as u32);
    rsn_ie = util_scan_entry_rsn(entry);
    if !(rsn_ie).is_null() {
        status = wlan_crypto_rsnie_check(params, ((rsn_ie) as *const u8));
        if (((0 as u32)) == (status)) {
            return status;
        }
    }
    rsn_ie = util_scan_entry_wifi6_rsno(entry);
    if !(rsn_ie).is_null() {
        status = wlan_crypto_rsnie_check(params, ((rsn_ie) as *const u8));
        if (((0 as u32)) == (status)) {
            return status;
        }
    }
    rsn_ie = util_scan_entry_wifi7_rsno(entry);
    if !(rsn_ie).is_null() {
        status = wlan_crypto_rsnie_check(params, ((rsn_ie) as *const u8));
        if (((0 as u32)) == (status)) {
            return status;
        }
    }
    return (((4 as i32)) as u32);
}

