// ===========================================================================
// LAYER 1: Module Core Logic — wlan_scan_filter
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/core/src/wlan_scan_filter.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 39
unsafe extern "C" fn scm_check_open(mut filter: *mut scan_filter, mut db_entry: *mut scan_cache_entry, mut security: *mut security_info) -> bool {
    if (caps::__bf_get_privacy(((wlan_capability::__fld_ptr_wlan_caps((((&raw mut (*(db_entry)).cap_info)) as *mut wlan_capability))) as *const caps))) != 0 {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM : have privacy set\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    if ((((*(filter)).ucastcipherset) != 0) && ((!(((((*(filter)).ucastcipherset) & ((((131072 as i32)) as u32)))) != 0)))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM : Filter doesn't have CIPHER none in uc %x\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), (*(filter)).ucastcipherset);
        return ((0 as i32)) != 0;
    }
    if ((((*(filter)).mcastcipherset) != 0) && ((!(((((*(filter)).mcastcipherset) & ((((131072 as i32)) as u32)))) != 0)))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM : Filter doesn't have CIPHER none in mc %x\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), (*(filter)).mcastcipherset);
        return ((0 as i32)) != 0;
    }
    { let __lp = ((&raw mut (*(security)).ucastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((131072 as i32)) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(security)).mcastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((131072 as i32)) as u32))); *__lp = __nv; __nv };
    return ((1 as i32)) != 0;
}

// source line 79
unsafe extern "C" fn scm_check_wep(mut filter: *mut scan_filter, mut db_entry: *mut scan_cache_entry, mut security: *mut security_info) -> bool {
    if (!((caps::__bf_get_privacy(((wlan_capability::__fld_ptr_wlan_caps((((&raw mut (*(db_entry)).cap_info)) as *mut wlan_capability))) as *const caps))) != 0)) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM : doesn't have privacy set\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    if (!(((((((*(db_entry)).security_type) as i32)) & ((1 as i32)))) != 0)) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM : doesn't support WEP\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    if (((!(((*(filter)).ucastcipherset) != 0))) || ((!(((*(filter)).mcastcipherset) != 0)))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM : Filter uc %x or mc %x cipher are 0\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), (*(filter)).ucastcipherset, (*(filter)).mcastcipherset);
        return ((0 as i32)) != 0;
    }
    if (!(((((((((*(filter)).ucastcipherset) & ((((1 as i32)) as u32)))) != 0) || (((((*(filter)).ucastcipherset) & ((((32768 as i32)) as u32)))) != 0))) || (((((*(filter)).ucastcipherset) & ((((65536 as i32)) as u32)))) != 0)))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM : Filter doesn't have WEP cipher in uc %x\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), (*(filter)).ucastcipherset);
        return ((0 as i32)) != 0;
    }
    if (!(((((((((*(filter)).mcastcipherset) & ((((1 as i32)) as u32)))) != 0) || (((((*(filter)).mcastcipherset) & ((((32768 as i32)) as u32)))) != 0))) || (((((*(filter)).mcastcipherset) & ((((65536 as i32)) as u32)))) != 0)))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM : Filter doesn't have WEP cipher in mc %x\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), (*(filter)).mcastcipherset);
        return ((0 as i32)) != 0;
    }
    if ((((*(filter)).ucastcipherset) & ((((1 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut (*(security)).ucastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((*(filter)).ucastcipherset) & ((((32768 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut (*(security)).ucastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32768 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((*(filter)).ucastcipherset) & ((((65536 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut (*(security)).ucastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((65536 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((*(filter)).mcastcipherset) & ((((1 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut (*(security)).mcastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((*(filter)).mcastcipherset) & ((((32768 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut (*(security)).mcastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32768 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((*(filter)).mcastcipherset) & ((((65536 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut (*(security)).mcastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((65536 as i32)) as u32))); *__lp = __nv; __nv };
    }
    return ((1 as i32)) != 0;
}

// source line 156
unsafe extern "C" fn scm_chk_if_cipher_n_akm_match(mut filter: *mut scan_filter, mut ap_crypto: *mut wlan_crypto_params) -> bool {
    if (!(((((*(filter)).ucastcipherset) & ((*(ap_crypto)).ucastcipherset))) != 0)) {
        return ((0 as i32)) != 0;
    }
    if (!(((((*(filter)).mcastcipherset) & ((*(ap_crypto)).mcastcipherset))) != 0)) {
        return ((0 as i32)) != 0;
    }
    if (!(((((*(filter)).key_mgmt) & ((*(ap_crypto)).key_mgmt))) != 0)) {
        return ((0 as i32)) != 0;
    }
    if ((((((*(filter)).mgmtcipherset) != 0) && (((*(ap_crypto)).mgmtcipherset) != 0))) && ((!(((((*(filter)).mgmtcipherset) & ((*(ap_crypto)).mgmtcipherset))) != 0)))) {
        return ((0 as i32)) != 0;
    }
    if (scan_filter::__bf_get_ignore_pmf_cap(((filter) as *const scan_filter))) != 0 {
        return ((1 as i32)) != 0;
    }
    if (((((*(filter)).pmf_cap) == ((((2 as i32)) as u32)))) && ((!(((((((*(ap_crypto)).rsn_caps) as i32)) & ((128 as i32)))) != 0)))) {
        return ((0 as i32)) != 0;
    }
    if (((((*(filter)).pmf_cap) == ((0 as u32)))) && (((((((*(ap_crypto)).rsn_caps) as i32)) & ((64 as i32)))) != 0)) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 190
unsafe extern "C" fn scm_chk_crypto_params(mut filter: *mut scan_filter, mut ap_crypto: *mut wlan_crypto_params, mut is_adaptive_11r: bool, mut db_entry: *mut scan_cache_entry, mut security: *mut security_info) -> bool {
    if (!(scm_chk_if_cipher_n_akm_match(filter, ap_crypto))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: fail. adaptive 11r %d Self: AKM %x CIPHER: mc %x uc %x mgmt %x pmf %d AP: AKM %x CIPHER: mc %x uc %x mgmt %x, RSN caps %x\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), ((is_adaptive_11r) as i32), (*(filter)).key_mgmt, (*(filter)).mcastcipherset, (*(filter)).ucastcipherset, (*(filter)).mgmtcipherset, (*(filter)).pmf_cap, (*(ap_crypto)).key_mgmt, (*(ap_crypto)).mcastcipherset, (*(ap_crypto)).ucastcipherset, (*(ap_crypto)).mgmtcipherset, (((*(ap_crypto)).rsn_caps) as i32));
        return ((0 as i32)) != 0;
    }
    (*(security)).mcastcipherset = (((*(ap_crypto)).mcastcipherset) & ((*(filter)).mcastcipherset));
    (*(security)).ucastcipherset = (((*(ap_crypto)).ucastcipherset) & ((*(filter)).ucastcipherset));
    (*(security)).key_mgmt = (((*(ap_crypto)).key_mgmt) & ((*(filter)).key_mgmt));
    (*(security)).rsn_caps = (*(ap_crypto)).rsn_caps;
    return ((1 as i32)) != 0;
}

// source line 226
unsafe extern "C" fn scm_check_and_update_adaptive_11r_key_mgmt_support(mut ap_crypto: *mut wlan_crypto_params) {
    let mut i: u32 = 0 as u32;
    let mut first_key_mgmt: u32 = (((29 as i32)) as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((29 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (*(ap_crypto)).akm_list)) as *mut key_mgmt_list)).wrapping_offset((i) as isize))).key_mgmt) == ((0 as u32)))) || (((((*((((&raw mut (*(ap_crypto)).akm_list)) as *mut key_mgmt_list)).wrapping_offset((i) as isize))).key_mgmt) == ((((7 as i32)) as u32))))) {
                first_key_mgmt = (0 as u32);
                break '__kf_loop_1;
            }
            if ((((((*((((&raw mut (*(ap_crypto)).akm_list)) as *mut key_mgmt_list)).wrapping_offset((i) as isize))).key_mgmt) == ((((1 as i32)) as u32)))) || (((((*((((&raw mut (*(ap_crypto)).akm_list)) as *mut key_mgmt_list)).wrapping_offset((i) as isize))).key_mgmt) == ((((8 as i32)) as u32))))) {
                first_key_mgmt = (((1 as i32)) as u32);
                break '__kf_loop_1;
            }
        }
    }
    if ((first_key_mgmt) == ((((29 as i32)) as u32))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"No adaptive 11r's AKM present in RSN IE\0".as_ptr()) as *const u8));
        return;
    }
    if ((first_key_mgmt) == ((0 as u32))) {
        { let __lp = ((&raw mut (*(ap_crypto)).key_mgmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((first_key_mgmt) == ((((1 as i32)) as u32))) {
        { let __lp = ((&raw mut (*(ap_crypto)).key_mgmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u32))); *__lp = __nv; __nv };
    }
}

// source line 289
unsafe extern "C" fn scm_check_rsn(mut filter: *mut scan_filter, mut db_entry: *mut scan_cache_entry, mut security: *mut security_info) -> bool {
    let mut is_adaptive_11r: bool = false;
    let mut status: u32 = 0 as u32;
    let mut ap_crypto: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut r#match: bool = ((0 as i32)) != 0;
    let mut rsn: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut mrsn_gen: u8 = (*(filter)).mrsno_gen;
    if (!(!(util_scan_entry_rsn_by_gen(db_entry, (((1 as i32)) as u8))).is_null())) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM : doesn't have RSN IE\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    ap_crypto = ((__qdf_mem_malloc((280u64), ((b"scm_check_rsn\0".as_ptr()) as *const u8), (((306 as i32)) as u32))) as *mut wlan_crypto_params);
    if (!(!(ap_crypto).is_null())) {
        return ((0 as i32)) != 0;
    }
    if ((((((mrsn_gen) as i32)) < ((1 as i32)))) || (((((mrsn_gen) as i32)) > ((3 as i32))))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"Invalid mrsn gen %d\0".as_ptr()) as *const u8), ((mrsn_gen) as i32));
        mrsn_gen = (((1 as i32)) as u8);
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            qdf_mem_zero(((ap_crypto) as *mut core::ffi::c_void), (((280u64)) as u32));
            rsn = util_scan_entry_rsn_by_gen(db_entry, mrsn_gen);
            if (!(!(rsn).is_null())) {
                { let __old = mrsn_gen; let __nv = (__old).wrapping_sub(1); mrsn_gen = __nv; __old };
                break '__kf_dw_1;
            }
            status = wlan_crypto_rsnie_check(ap_crypto, ((rsn) as *const u8));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pM: failed to parse RSN IE gen %d, status %d\0".as_ptr()) as *const u8), ((b"scm_check_rsn\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), ((mrsn_gen) as i32), status);
                r#match = ((0 as i32)) != 0;
                { let __old = mrsn_gen; let __nv = (__old).wrapping_sub(1); mrsn_gen = __nv; __old };
                break '__kf_dw_1;
            }
            is_adaptive_11r = ((((((*(db_entry)).adaptive_11r_ap) as i32)) != 0) && ((((scan_filter::__bf_get_enable_adaptive_11r(((filter) as *const scan_filter))) as i32)) != 0));
            if is_adaptive_11r {
                scm_check_and_update_adaptive_11r_key_mgmt_support(ap_crypto);
            }
            r#match = scm_chk_crypto_params(filter, ap_crypto, is_adaptive_11r, db_entry, security);
            if (!(r#match)) {
                { let __old = mrsn_gen; let __nv = (__old).wrapping_sub(1); mrsn_gen = __nv; __old };
                break '__kf_dw_1;
            }
            (*(security)).rsn_gen_selected = mrsn_gen;
            if ((((mrsn_gen) as i32)) > ((1 as i32))) {
                __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM RSN gen selected %d\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), (((*(security)).rsn_gen_selected) as i32));
            }
        }
        if !((((!(r#match))) && (((((mrsn_gen) as i32)) >= ((1 as i32)))))) { break '__kf_loop_1; }
    }
    __qdf_mem_free(((ap_crypto) as *mut core::ffi::c_void));
    return r#match;
}

// source line 370
unsafe extern "C" fn scm_check_wpa(mut filter: *mut scan_filter, mut db_entry: *mut scan_cache_entry, mut security: *mut security_info) -> bool {
    let mut status: u32 = 0 as u32;
    let mut ap_crypto: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut r#match: bool = false;
    if (!(!(util_scan_entry_wpa(db_entry)).is_null())) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM : doesn't have WPA IE\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    ap_crypto = ((__qdf_mem_malloc((280u64), ((b"scm_check_wpa\0".as_ptr()) as *const u8), (((384 as i32)) as u32))) as *mut wlan_crypto_params);
    if (!(!(ap_crypto).is_null())) {
        return ((0 as i32)) != 0;
    }
    status = wlan_crypto_wpaie_check(ap_crypto, ((util_scan_entry_wpa(db_entry)) as *const u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pM: failed to parse WPA IE, status %d\0".as_ptr()) as *const u8), ((b"scm_check_wpa\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), status);
        __qdf_mem_free(((ap_crypto) as *mut core::ffi::c_void));
        return ((0 as i32)) != 0;
    }
    r#match = scm_chk_crypto_params(filter, ap_crypto, ((0 as i32)) != 0, db_entry, security);
    __qdf_mem_free(((ap_crypto) as *mut core::ffi::c_void));
    return r#match;
}

// source line 412
unsafe extern "C" fn scm_check_wapi(mut filter: *mut scan_filter, mut db_entry: *mut scan_cache_entry, mut security: *mut security_info) -> bool {
    let mut status: u32 = 0 as u32;
    let mut ap_crypto: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    if (!(!(util_scan_entry_wapi(db_entry)).is_null())) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM : doesn't have WAPI IE\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    ap_crypto = ((__qdf_mem_malloc((280u64), ((b"scm_check_wapi\0".as_ptr()) as *const u8), (((425 as i32)) as u32))) as *mut wlan_crypto_params);
    if (!(!(ap_crypto).is_null())) {
        return ((0 as i32)) != 0;
    }
    status = wlan_crypto_wapiie_check(ap_crypto, ((util_scan_entry_wapi(db_entry)) as *const u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pM: failed to parse WAPI IE, status %d\0".as_ptr()) as *const u8), ((b"scm_check_wapi\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), status);
        __qdf_mem_free(((ap_crypto) as *mut core::ffi::c_void));
        return ((0 as i32)) != 0;
    }
    if (!(scm_chk_if_cipher_n_akm_match(filter, ap_crypto))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: fail. Self: AKM %x CIPHER: mc %x uc %x mgmt %x pmf %d AP: AKM %x CIPHER: mc %x uc %x mgmt %x, RSN caps %x\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), (*(filter)).key_mgmt, (*(filter)).mcastcipherset, (*(filter)).ucastcipherset, (*(filter)).mgmtcipherset, (*(filter)).pmf_cap, (*(ap_crypto)).key_mgmt, (*(ap_crypto)).mcastcipherset, (*(ap_crypto)).ucastcipherset, (*(ap_crypto)).mgmtcipherset, (((*(ap_crypto)).rsn_caps) as i32));
        __qdf_mem_free(((ap_crypto) as *mut core::ffi::c_void));
        return ((0 as i32)) != 0;
    }
    (*(security)).mcastcipherset = (((*(ap_crypto)).mcastcipherset) & ((*(filter)).mcastcipherset));
    (*(security)).ucastcipherset = (((*(ap_crypto)).ucastcipherset) & ((*(filter)).ucastcipherset));
    (*(security)).key_mgmt = (((*(ap_crypto)).key_mgmt) & ((*(filter)).key_mgmt));
    (*(security)).rsn_caps = (*(ap_crypto)).rsn_caps;
    __qdf_mem_free(((ap_crypto) as *mut core::ffi::c_void));
    return ((1 as i32)) != 0;
}

// source line 470
unsafe extern "C" fn scm_match_any_security(mut filter: *mut scan_filter, mut db_entry: *mut scan_cache_entry, mut security: *mut security_info) -> bool {
    let mut ap_crypto: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut status: u32 = 0 as u32;
    let mut r#match: bool = false;
    '__lbl_free: {
        ap_crypto = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
        r#match = ((0 as i32)) != 0;
        ap_crypto = ((__qdf_mem_malloc((280u64), ((b"scm_match_any_security\0".as_ptr()) as *const u8), (((478 as i32)) as u32))) as *mut wlan_crypto_params);
        if (!(!(ap_crypto).is_null())) {
            return r#match;
        }
        if !(util_scan_entry_rsn(db_entry)).is_null() {
            status = wlan_crypto_rsnie_check(ap_crypto, ((util_scan_entry_rsn(db_entry)) as *const u8));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pM: failed to parse RSN IE, status %d\0".as_ptr()) as *const u8), ((b"scm_match_any_security\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), status);
                break '__lbl_free;
            }
            (*(security)).mcastcipherset = (*(ap_crypto)).mcastcipherset;
            (*(security)).ucastcipherset = (*(ap_crypto)).ucastcipherset;
            (*(security)).key_mgmt = (*(ap_crypto)).key_mgmt;
            (*(security)).rsn_caps = (*(ap_crypto)).rsn_caps;
            { let __lp = ((&raw mut (*(security)).authmodeset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u32))); *__lp = __nv; __nv };
            r#match = ((1 as i32)) != 0;
            break '__lbl_free;
        }
        if !(util_scan_entry_wpa(db_entry)).is_null() {
            status = wlan_crypto_wpaie_check(ap_crypto, ((util_scan_entry_wpa(db_entry)) as *const u8));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pM: failed to parse WPA IE, status %d\0".as_ptr()) as *const u8), ((b"scm_match_any_security\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), status);
                break '__lbl_free;
            }
            (*(security)).mcastcipherset = (*(ap_crypto)).mcastcipherset;
            (*(security)).ucastcipherset = (*(ap_crypto)).ucastcipherset;
            (*(security)).key_mgmt = (*(ap_crypto)).key_mgmt;
            (*(security)).rsn_caps = (*(ap_crypto)).rsn_caps;
            { let __lp = ((&raw mut (*(security)).authmodeset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u32))); *__lp = __nv; __nv };
            r#match = ((1 as i32)) != 0;
            break '__lbl_free;
        }
        if !(util_scan_entry_wapi(db_entry)).is_null() {
            status = wlan_crypto_wapiie_check(ap_crypto, ((util_scan_entry_wapi(db_entry)) as *const u8));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pM: failed to parse WPA IE, status %d\0".as_ptr()) as *const u8), ((b"scm_match_any_security\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), status);
                break '__lbl_free;
            }
            (*(security)).mcastcipherset = (*(ap_crypto)).mcastcipherset;
            (*(security)).ucastcipherset = (*(ap_crypto)).ucastcipherset;
            (*(security)).key_mgmt = (*(ap_crypto)).key_mgmt;
            (*(security)).rsn_caps = (*(ap_crypto)).rsn_caps;
            { let __lp = ((&raw mut (*(security)).authmodeset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u32))); *__lp = __nv; __nv };
            r#match = ((1 as i32)) != 0;
            break '__lbl_free;
        }
        if (caps::__bf_get_privacy(((wlan_capability::__fld_ptr_wlan_caps((((&raw mut (*(db_entry)).cap_info)) as *mut wlan_capability))) as *const caps))) != 0 {
            { let __lp = ((&raw mut (*(security)).ucastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(security)).mcastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(security)).authmodeset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
            r#match = ((1 as i32)) != 0;
            break '__lbl_free;
        }
        { let __lp = ((&raw mut (*(security)).ucastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((131072 as i32)) as u32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(security)).mcastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((131072 as i32)) as u32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(security)).authmodeset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
        r#match = ((1 as i32)) != 0;
    } // label: free
    __qdf_mem_free(((ap_crypto) as *mut core::ffi::c_void));
    return r#match;
    false
}

// source line 561
unsafe extern "C" fn scm_is_security_match(mut filter: *mut scan_filter, mut db_entry: *mut scan_cache_entry, mut security: *mut security_info) -> bool {
    let mut i: i32 = 0 as i32;
    let mut r#match: bool = ((0 as i32)) != 0;
    if (!(((*(filter)).authmodeset) != 0)) {
        return scm_match_any_security(filter, db_entry, security);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) < ((11 as i32)))) && ((!(r#match))))) { break '__kf_loop_1; }
            if (!(((((*(filter)).authmodeset) & ((((((1 as i32)) << ((i) as u32))) as u32)))) != 0)) {
                continue '__kf_loop_1;
            }
            (*(security)).authmodeset = (0 as u32);
            { let __lp = ((&raw mut (*(security)).authmodeset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((i) as u32))) as u32))); *__lp = __nv; __nv };
            let __kf_sw_s_2: usize = match ((i) as i128) {
                0 => 0,
                1 => 1,
                4 => 2,
                2 => 3,
                3 => 4,
                6 => 5,
                7 => 6,
                9 => 7,
                10 => 8,
                5 => 9,
                8 => 10,
                _ => 11,
            };
            '__kf_sw_2: {
                if __kf_sw_s_2 <= 2 {
                    r#match = scm_check_open(filter, db_entry, security);
                    if r#match {
                        break '__kf_sw_2;
                    }
                }
                if __kf_sw_s_2 <= 3 {
                    r#match = scm_check_wep(filter, db_entry, security);
                    break '__kf_sw_2;
                }
                if __kf_sw_s_2 <= 8 {
                    r#match = scm_check_rsn(filter, db_entry, security);
                    break '__kf_sw_2;
                }
                if __kf_sw_s_2 <= 9 {
                    r#match = scm_check_wpa(filter, db_entry, security);
                    break '__kf_sw_2;
                }
                if __kf_sw_s_2 <= 10 {
                    r#match = scm_check_wapi(filter, db_entry, security);
                    break '__kf_sw_2;
                }
                if __kf_sw_s_2 <= 11 {
                    break '__kf_sw_2;
                }
            }
        }
    }
    return r#match;
}

// source line 613
unsafe extern "C" fn scm_ignore_ssid_check_for_hidden_bss(mut filter: *mut scan_filter, mut db_entry: *mut scan_cache_entry) -> bool {
    let mut is_hidden: bool = util_scan_entry_is_hidden_ap(db_entry);
    if (((((((is_hidden) as i32)) != 0) && ((((!(qdf_is_macaddr_zero((((((&raw mut (*(filter)).bssid_hint)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))))) || (((((*(filter)).key_mgmt) & ((((4194304 as i32)) as u32)))) != 0))))) && ((((util_is_bssid_match((((&raw mut (*(filter)).bssid_hint)) as *mut qdf_mac_addr), (((&raw mut (*(db_entry)).bssid)) as *mut qdf_mac_addr))) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    if (((((is_hidden) as i32)) != 0) && ((!(qdf_is_macaddr_zero((((((&raw mut (*(filter)).bssid_hint)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: Ignore hidden AP as key_mgmt 0x%x is not OWE or bssid hint: %pM does not match\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), (*(filter)).key_mgmt, (((&raw mut ((*(filter)).bssid_hint).bytes)) as *mut u8));
    }
    return ((0 as i32)) != 0;
}

// source line 643
unsafe extern "C" fn scm_is_fils_config_match(mut filter: *mut scan_filter, mut db_entry: *mut scan_cache_entry) -> bool {
    let mut i: i32 = 0 as i32;
    let mut indication_ie: *mut fils_indication_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fils_indication_ie);
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut end_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(((*(filter)).fils_scan_filter).realm_check)) {
        return ((1 as i32)) != 0;
    }
    if (!(!(((*(db_entry)).ie_list).fils_indication).is_null())) {
        return ((0 as i32)) != 0;
    }
    indication_ie = ((((*(db_entry)).ie_list).fils_indication) as *mut fils_indication_ie);
    if (!((fils_indication_ie::__bf_get_realm_identifiers_cnt(((indication_ie) as *const fils_indication_ie))) != 0)) {
        return ((1 as i32)) != 0;
    }
    end_ptr = ((((indication_ie) as *mut u8)).wrapping_offset((((core::ptr::read_unaligned(((&raw mut (*(indication_ie)).len)) as *const u8)) as i32)) as isize)).wrapping_offset(((2 as i32)) as isize);
    data = (((&raw mut (*(indication_ie)).variable_data)) as *mut u8);
    if (((((fils_indication_ie::__bf_get_is_cache_id_present(((indication_ie) as *const fils_indication_ie))) as i32)) != 0) && ((((data).wrapping_offset(((2 as i32)) as isize)) <= (end_ptr)))) {
        { let __old = data; let __nv = __old.wrapping_offset(((2 as i32)) as isize); data = __nv; __nv };
    }
    if (((((fils_indication_ie::__bf_get_is_hessid_present(((indication_ie) as *const fils_indication_ie))) as i32)) != 0) && ((((data).wrapping_offset(((6 as i32)) as isize)) <= (end_ptr)))) {
        { let __old = data; let __nv = __old.wrapping_offset(((6 as i32)) as isize); data = __nv; __nv };
    }
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) <= (((fils_indication_ie::__bf_get_realm_identifiers_cnt(((indication_ie) as *const fils_indication_ie))) as i32)))) && ((((data).wrapping_offset(((2 as i32)) as isize)) <= (end_ptr))))) { break '__kf_loop_1; }
            if (!((qdf_mem_cmp((((((&raw mut ((*(filter)).fils_scan_filter).fils_realm)) as *mut u8)) as *const core::ffi::c_void), ((data) as *const core::ffi::c_void), (((2 as i32)) as u64))) != 0)) {
                return ((1 as i32)) != 0;
            }
            if ((((fils_indication_ie::__bf_get_realm_identifiers_cnt(((indication_ie) as *const fils_indication_ie))) as i32)) == (i)) {
                break '__kf_loop_1;
            }
            data = (data).wrapping_offset(((2 as i32)) as isize);
        }
    }
    return ((0 as i32)) != 0;
}

// source line 702
unsafe extern "C" fn scm_check_dot11mode(mut db_entry: *mut scan_cache_entry, mut filter: *mut scan_filter) -> bool {
    match (((*(filter)).dot11mode) as i128) {
        0 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (!(!(util_scan_entry_htcap(db_entry)).is_null())) {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if (!(!(util_scan_entry_vhtcap(db_entry)).is_null())) {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if (!(!(util_scan_entry_hecap(db_entry)).is_null())) {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if (!(!(util_scan_entry_ehtcap(db_entry)).is_null())) {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((21 as i32)) as u32), ((b"Invalid dot11mode filter passed %d\0".as_ptr()) as *const u8), (*(filter)).dot11mode);
        },
    }
    return ((1 as i32)) != 0;
}

// source line 733
unsafe extern "C" fn scm_mlo_filter_match(mut pdev: *mut wlan_objmgr_pdev, mut filter: *mut scan_filter, mut db_entry: *mut scan_cache_entry) -> bool {
    let mut i: u8 = 0 as u8;
    let mut band_bitmap: u8 = 0 as u8;
    let mut assoc_band_bitmap: u8 = 0 as u8;
    let mut band: u32 = 0 as u32;
    let mut partner_link: *mut partner_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut partner_link_info);
    let mut is_disabled: bool = false;
    let mut mld_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    if (scan_filter::__bf_get_match_mld_addr(((filter) as *const scan_filter))) != 0 {
        mld_addr = util_scan_entry_mldaddr(db_entry);
        if (((!(!(mld_addr).is_null()))) || ((!(qdf_is_macaddr_equal((((((&raw mut (*(filter)).mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((mld_addr) as *const qdf_mac_addr)))))) {
            __qdf_trace_noop((((21 as i32)) as u32), ((b"Scan filter MLD mismatch %pM\0".as_ptr()) as *const u8), (((&raw mut ((*(filter)).mld_addr).bytes)) as *mut u8));
            return ((0 as i32)) != 0;
        }
    }
    if (((((((scan_filter::__bf_get_match_link_id(((filter) as *const scan_filter))) as i32)) != 0) && ((((((*(filter)).link_id) as i32)) != ((255 as i32)))))) && ((((((*(filter)).link_id) as i32)) != (((util_scan_entry_self_linkid(db_entry)) as i32))))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM link id %d mismatch filter link id %d\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), ((util_scan_entry_self_linkid(db_entry)) as i32), (((*(filter)).link_id) as i32));
        return ((0 as i32)) != 0;
    }
    if (!(!(((*(db_entry)).ie_list).multi_link_bv).is_null())) {
        return ((1 as i32)) != 0;
    }
    if (!(((*(filter)).band_bitmap) != 0)) {
        return ((1 as i32)) != 0;
    }
    band_bitmap = (((((*(filter)).band_bitmap) & ((((15 as i32)) as u32)))) as u8);
    assoc_band_bitmap = (((((((*(filter)).band_bitmap) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))) as u8);
    band = wlan_reg_freq_to_band(((*(db_entry)).channel).chan_freq);
    if (((((((assoc_band_bitmap) as i32)) != 0) && ((!((((((((band_bitmap) as u64)) & ((((1 as u64)) << ((band) as u32))))) & (((assoc_band_bitmap) as u64)))) != 0))))) || ((((!((assoc_band_bitmap) != 0))) && ((!((((((band_bitmap) as u64)) & ((((1 as u64)) << ((band) as u32))))) != 0)))))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: Ignore as bss freq %d not match band bitmap: 0x%x\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), ((*(db_entry)).channel).chan_freq, (*(filter)).band_bitmap);
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(db_entry)).ml_info).num_links) as i32)))) { break '__kf_loop_1; }
            partner_link = (((((((&raw mut ((*(db_entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))) as *mut partner_link_info);
            band = wlan_reg_freq_to_band((((*(partner_link)).freq) as u32));
            is_disabled = wlan_reg_is_disable_for_pwrmode(pdev, (((*(partner_link)).freq) as u32), ((-1i128) as i32));
            if is_disabled {
                __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: Partner %pM link id %d freq %d disabled\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), (((&raw mut ((*(partner_link)).link_addr).bytes)) as *mut u8), (((*(partner_link)).link_id) as i32), (((*(partner_link)).freq) as i32));
                continue '__kf_loop_1;
            }
            if (((((*(partner_link)).link_id) as i32)) == (((((*(db_entry)).ml_info).self_link_id) as i32))) {
                __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM dup link id %d\0".as_ptr()) as *const u8), (((&raw mut ((*(partner_link)).link_addr).bytes)) as *mut u8), (((*(partner_link)).link_id) as i32));
                (*(partner_link)).is_valid_link = ((0 as i32)) != 0;
                continue '__kf_loop_1;
            }
            if qdf_is_macaddr_equal((((((&raw mut (*(partner_link)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*(db_entry)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM link id %d dup mac\0".as_ptr()) as *const u8), (((&raw mut ((*(partner_link)).link_addr).bytes)) as *mut u8), (((*(partner_link)).link_id) as i32));
                (*(partner_link)).is_valid_link = ((0 as i32)) != 0;
                continue '__kf_loop_1;
            }
            if (((((((*(db_entry)).mbssid_info).profile_num) as i32)) != 0) && ((((qdf_is_macaddr_equal((((((((&raw mut ((*(db_entry)).mbssid_info).trans_bssid)) as *mut u8)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*(partner_link)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0)) {
                __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM link (%d) dup mac with tx mbssid\0".as_ptr()) as *const u8), (((&raw mut ((*(partner_link)).link_addr).bytes)) as *mut u8), (((*(partner_link)).freq) as i32));
                (*(partner_link)).is_valid_link = ((0 as i32)) != 0;
                continue '__kf_loop_1;
            }
            if (((((band_bitmap) as u64)) & ((((1 as u64)) << ((band) as u32))))) != 0 {
                (*(partner_link)).is_valid_link = ((1 as i32)) != 0;
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 854
unsafe extern "C" fn scm_eht_puncture_valid(mut pdev: *mut wlan_objmgr_pdev, mut db_entry: *mut scan_cache_entry) -> bool {
    let mut eht_ops: *mut wlan_ie_ehtops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_ehtops);
    let mut orig_width: i8 = 0 as i8;
    let mut width: u32 = 0 as u32;
    let mut center_freq_320m: u32 = 0 as u32;
    let mut orig_puncture_bitmap: u16 = 0 as u16;
    let mut new_puncture_bitmap: u16 = (0 as u16);
    let mut status: u32 = 0 as u32;
    let mut cfreq1: u32 = 0 as u32;
    let mut band_mask: u8 = 0 as u8;
    eht_ops = ((util_scan_entry_ehtop(db_entry)) as *mut wlan_ie_ehtops);
    if (!(!(eht_ops).is_null())) {
        return ((1 as i32)) != 0;
    }
    if (!((((((core::ptr::read_unaligned(((&raw mut (*(eht_ops)).ehtop_param)) as *const u8)) as i32)) & ((1 as i32)))) != 0)) {
        return ((1 as i32)) != 0;
    }
    if (((((((core::ptr::read_unaligned(((&raw mut (*(eht_ops)).ehtop_param)) as *const u8)) as i32)) >> (((1 as i32)) as u32))) & ((1 as i32)))) != 0 {
        orig_puncture_bitmap = (((((((*((((&raw mut (*(eht_ops)).disabled_sub_chan_bitmap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((255 as i32)))) as u16);
        { let __old = orig_puncture_bitmap; let __nv = (__old | ((((((((((*((((&raw mut (*(eht_ops)).disabled_sub_chan_bitmap)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((255 as i32)))) << (((8 as i32)) as u32))) as u16))); orig_puncture_bitmap = __nv; __nv };
    } else {
        orig_puncture_bitmap = (0 as u16);
    }
    if (!((orig_puncture_bitmap) != 0)) {
        return ((1 as i32)) != 0;
    }
    orig_width = ((((((core::ptr::read_unaligned(((&raw mut (*(eht_ops)).control)) as *const u8)) as i32)) & ((7 as i32)))) as i8);
    band_mask = (((((1 as u64)) << ((wlan_reg_freq_to_band(((*(db_entry)).channel).chan_freq)) as u32))) as u8);
    if (((((core::ptr::read_unaligned(((&raw mut (*(eht_ops)).ehtop_param)) as *const u8)) as i32)) & ((1 as i32)))) != 0 {
        cfreq1 = wlan_reg_chan_band_to_freq(pdev, core::ptr::read_unaligned(((&raw mut (*(eht_ops)).ccfs1)) as *const u8), band_mask);
    } else {
        cfreq1 = (0 as u32);
    }
    if ((((orig_width) as i32)) == ((4 as i32))) {
        width = (((7 as i32)) as u32);
        center_freq_320m = cfreq1;
    } else {
        width = ((orig_width) as u32);
        center_freq_320m = (0 as u32);
    }
    status = wlan_reg_extract_puncture_by_bw(width, orig_puncture_bitmap, ((*(db_entry)).channel).chan_freq, center_freq_320m, (0 as u32), (((&raw mut (new_puncture_bitmap))) as *mut u16));
    if (((((0 as u32)) != (status))) || ((((new_puncture_bitmap) as i32)) != 0)) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pMfreq %d width %d 320m center %d puncture: orig %d new %d status %d\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), ((*(db_entry)).channel).chan_freq, width, center_freq_320m, ((orig_puncture_bitmap) as i32), ((new_puncture_bitmap) as i32), status);
        return ((0 as i32)) != 0;
    } else {
        return ((1 as i32)) != 0;
    }
    false
}

// source line 935
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_filter_match(mut psoc: *mut wlan_objmgr_psoc, mut db_entry: *mut scan_cache_entry, mut filter: *mut scan_filter, mut security: *mut security_info) -> bool {
    let mut i: i32 = 0 as i32;
    let mut r#match: bool = ((0 as i32)) != 0;
    let mut def_param: *mut scan_default_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_default_params);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    if (scan_filter::__bf_get_flush_all_except_conn_entry(((filter) as *const scan_filter))) != 0 {
        if ((((*(db_entry)).mlme_info).assoc_state) == ((((2 as i32)) as u32))) {
            return ((0 as i32)) != 0;
        } else {
            return ((1 as i32)) != 0;
        }
    }
    def_param = wlan_scan_psoc_get_def_params(psoc);
    if (!(!(def_param).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (((*(db_entry)).ssid).length) != 0 {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(filter)).num_of_ssid) as i32)))) { break '__kf_loop_1; }
                if util_is_ssid_match((((((((&raw mut (*(filter)).ssid_list)) as *mut wlan_ssid)).wrapping_offset((i) as isize))) as *mut wlan_ssid), (((&raw mut (*(db_entry)).ssid)) as *mut wlan_ssid)) {
                    r#match = ((1 as i32)) != 0;
                    break '__kf_loop_1;
                }
            }
        }
    }
    if (!(r#match)) {
        r#match = scm_ignore_ssid_check_for_hidden_bss(filter, db_entry);
    }
    if (((!(r#match))) && (((((*(filter)).num_of_ssid) as i32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    r#match = ((0 as i32)) != 0;
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(filter)).num_of_bssid) as i32)))) { break '__kf_loop_2; }
            if util_is_bssid_match((((((((&raw mut (*(filter)).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))) as *mut qdf_mac_addr), (((&raw mut (*(db_entry)).bssid)) as *mut qdf_mac_addr)) {
                r#match = ((1 as i32)) != 0;
                break '__kf_loop_2;
            }
        }
    }
    if (((!(r#match))) && (((((*(filter)).num_of_bssid) as i32)) != 0)) {
        if ((*(filter)).num_of_ssid) != 0 {
            __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: Ignore as BSSID not in list (no. of BSSID in list %d)\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), (((*(filter)).num_of_bssid) as i32));
        }
        return ((0 as i32)) != 0;
    }
    if ((((*(filter)).age_threshold) != 0) && ((((*(filter)).age_threshold) < (util_scan_entry_age(db_entry))))) {
        if ((((((*(filter)).num_of_bssid) as i32)) != 0) || (((((*(filter)).num_of_ssid) as i32)) != 0)) {
            __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: Ignore as age %lu ms is greater than threshold %lu ms\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), util_scan_entry_age(db_entry), (*(filter)).age_threshold);
        }
        return ((0 as i32)) != 0;
    }
    if ((((*(filter)).dot11mode) != 0) && ((!(scm_check_dot11mode(db_entry, filter))))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: Ignore as dot11mode %d didn't match phymode %d\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), (*(filter)).dot11mode, (*(db_entry)).phy_mode);
        return ((0 as i32)) != 0;
    }
    if (((((scan_filter::__bf_get_ignore_6ghz_channel(((filter) as *const scan_filter))) as i32)) != 0) && ((((wlan_reg_is_6ghz_chan_freq(((((*(db_entry)).channel).chan_freq) as u16))) as i32)) != 0)) {
        if ((((((*(filter)).num_of_bssid) as i32)) != 0) || (((((*(filter)).num_of_ssid) as i32)) != 0)) {
            __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: Ignore as its on 6Ghz freq %d\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), ((*(db_entry)).channel).chan_freq);
        }
        return ((0 as i32)) != 0;
    }
    pdev = wlan_objmgr_get_pdev_by_id(psoc, (*(db_entry)).pdev_id, (((12 as i32)) as u32));
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pM: Ignore as pdev not found\0".as_ptr()) as *const u8), ((b"scm_filter_match\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    if (((((scan_filter::__bf_get_ignore_nol_chan(((filter) as *const scan_filter))) as i32)) != 0) && ((((utils_dfs_is_freq_in_nol(pdev, ((*(db_entry)).channel).chan_freq)) as i32)) != 0)) {
        wlan_objmgr_pdev_release_ref(pdev, (((12 as i32)) as u32));
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: Ignore as chan in NOL list\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    wlan_objmgr_pdev_release_ref(pdev, (((12 as i32)) as u32));
    r#match = ((0 as i32)) != 0;
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(filter)).num_of_channels) as i32)))) { break '__kf_loop_3; }
            if (((!(((*((((&raw mut (*(filter)).chan_freq_list)) as *mut u32)).wrapping_offset((i) as isize))) != 0))) || ((((*((((&raw mut (*(filter)).chan_freq_list)) as *mut u32)).wrapping_offset((i) as isize))) == (((*(db_entry)).channel).chan_freq)))) {
                r#match = ((1 as i32)) != 0;
                break '__kf_loop_3;
            }
        }
    }
    if (((!(r#match))) && (((((*(filter)).num_of_channels) as i32)) != 0)) {
        if ((((((*(filter)).num_of_bssid) as i32)) != 0) || (((((*(filter)).num_of_ssid) as i32)) != 0)) {
            __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: Ignore as AP's freq %d is not in freq list\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), ((*(db_entry)).channel).chan_freq);
        }
        return ((0 as i32)) != 0;
    }
    if (scan_filter::__bf_get_rrm_measurement_filter(((filter) as *const scan_filter))) != 0 {
        return ((1 as i32)) != 0;
    }
    if (((((!((scan_filter::__bf_get_ignore_auth_enc_type(((filter) as *const scan_filter))) != 0))) && ((!(((*(filter)).match_security_func).is_some()))))) && ((!(scm_is_security_match(filter, db_entry, security))))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: Ignore as security profile didn't match\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    if ((((*(filter)).match_security_func).is_some()) && ((!((((*(filter)).match_security_func).unwrap_unchecked())((((*(filter)).match_security_func_arg) as *mut core::ffi::c_void), db_entry))))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: Ignore as custom security match failed\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    if ((((*(filter)).ccx_validate_bss).is_some()) && ((!((((*(filter)).ccx_validate_bss).unwrap_unchecked())((((*(filter)).ccx_validate_bss_arg) as *mut core::ffi::c_void), db_entry, (0 as i32)))))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: Ignore as CCX validateion failed\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    if (!(util_is_bss_type_match((*(filter)).bss_type, (*(db_entry)).cap_info))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: Ignore as bss type didn't match cap_info %x bss_type %d\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8), ((wlan_capability::__fld_get_value((((&raw mut (*(db_entry)).cap_info)) as *const wlan_capability))) as i32), (*(filter)).bss_type);
        return ((0 as i32)) != 0;
    }
    if (!(scm_is_fils_config_match(filter, db_entry))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM:Ignore as fils config didn't match\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    if (!(util_mdie_match((((*(filter)).mobility_domain) as u16), ((((*(db_entry)).ie_list).mdie) as *mut rsn_mdie)))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: Ignore as mdie didn't match\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    if (!(scm_mlo_filter_match(pdev, filter, db_entry))) {
        return ((0 as i32)) != 0;
    }
    pdev = wlan_objmgr_get_pdev_by_id(psoc, (*(db_entry)).pdev_id, (((12 as i32)) as u32));
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pM: Ignore as pdev not found\0".as_ptr()) as *const u8), ((b"scm_filter_match\0".as_ptr()) as *const u8), (((&raw mut ((*(db_entry)).bssid).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    if (!(scm_eht_puncture_valid(pdev, db_entry))) {
        wlan_objmgr_pdev_release_ref(pdev, (((12 as i32)) as u32));
        return ((0 as i32)) != 0;
    }
    wlan_objmgr_pdev_release_ref(pdev, (((12 as i32)) as u32));
    return ((1 as i32)) != 0;
}

