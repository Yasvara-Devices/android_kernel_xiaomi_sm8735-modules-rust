// ===========================================================================
// LAYER 1: Module Core Logic — osif_cm_req
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/mlme/src/osif_cm_req.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 65
#[inline(always)]
unsafe extern "C" fn osif_cm_update_wep_seq_info(mut connect_req: *mut wlan_cm_connect_req, mut req: *const cfg80211_connect_params) -> u32 {
    return (0 as u32);
}

// source line 73
unsafe extern "C" fn osif_cm_set_wep_key_params(mut connect_req: *mut wlan_cm_connect_req, mut req: *const cfg80211_connect_params) -> u32 {
    if (!(((*(req)).key_len) != 0)) {
        return (0 as u32);
    }
    (((*(connect_req)).crypto).wep_keys).key_len = (*(req)).key_len;
    (((*(connect_req)).crypto).wep_keys).key_idx = (*(req)).key_idx;
    (((*(connect_req)).crypto).wep_keys).key = ((__qdf_mem_malloc((((((*(connect_req)).crypto).wep_keys).key_len) as u64), ((b"osif_cm_set_wep_key_params\0".as_ptr()) as *const u8), (((83 as i32)) as u32))) as *mut u8);
    if (!(!((((*(connect_req)).crypto).wep_keys).key).is_null())) {
        return (((2 as i32)) as u32);
    }
    qdf_mem_copy((((((*(connect_req)).crypto).wep_keys).key) as *mut core::ffi::c_void), (((*(req)).key) as *const core::ffi::c_void), (((((*(connect_req)).crypto).wep_keys).key_len) as u32));
    return osif_cm_update_wep_seq_info(connect_req, req);
}

// source line 93
unsafe extern "C" fn osif_cm_set_auth_type(mut connect_req: *mut wlan_cm_connect_req, mut req: *const cfg80211_connect_params) {
    let mut crypto_auth_type: u32 = osif_nl_to_crypto_auth_type((*(req)).auth_type);
    if ((((crypto_auth_type) == ((((4 as i32)) as u32)))) && ((((*(req)).crypto).wpa_versions) != 0)) {
        if (((((*(req)).crypto).wpa_versions) & ((((1 as i32)) as u32)))) != 0 {
            crypto_auth_type = (((5 as i32)) as u32);
        } else {
            crypto_auth_type = (((6 as i32)) as u32);
        }
    } else {
        if (!((((*(req)).crypto).n_ciphers_pairwise) != 0)) {
            crypto_auth_type = (((1 as i32)) as u32);
        }
    }
    { let __lp = ((&raw mut ((*(connect_req)).crypto).auth_type)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((crypto_auth_type) as u32))) as u32))); *__lp = __nv; __nv };
}

// source line 114
unsafe extern "C" fn osif_cm_get_num_akm_suites(mut req: *const cfg80211_connect_params) -> i32 {
    return ((*(req)).crypto).n_akm_suites;
}

// source line 120
unsafe extern "C" fn osif_cm_get_akm_suites(mut req: *const cfg80211_connect_params) -> *mut u32 {
    return (((((&raw const ((*(req)).crypto).akm_suites)) as *const u32)) as *mut u32);
}

// source line 131
unsafe extern "C" fn osif_cm_set_akm_params(mut connect_req: *mut wlan_cm_connect_req, mut req: *const cfg80211_connect_params) {
    let mut i: u32 = 0 as u32;
    let mut akm: u32 = 0 as u32;
    if (((*(req)).crypto).n_akm_suites) != 0 {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) < (((((*(req)).crypto).n_akm_suites) as u32)))) && (((i) < ((((5 as i32)) as u32)))))) { break '__kf_loop_1; }
                akm = osif_nl_to_crypto_akm_type((*((((&raw const ((*(req)).crypto).akm_suites)) as *const u32)).wrapping_offset((i) as isize)));
                { let __lp = ((&raw mut ((*(connect_req)).crypto).akm_suites)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((akm) as u32))) as u32))); *__lp = __nv; __nv };
            }
        }
    } else {
        { let __lp = ((&raw mut ((*(connect_req)).crypto).akm_suites)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
    }
}

// source line 152
#[inline(always)]
unsafe extern "C" fn osif_cm_get_rsn_cap_mfp(mut mfp_state: u32) -> u8 {
    match ((mfp_state) as i128) {
        1 => '__kf_sw_1: {
            return (((64 as i32)) as u8);
        },
        2 => '__kf_sw_1: {
            return (((128 as i32)) as u8);
        },
        _ => '__kf_sw_1: {
            return (0 as u8);
        },
    }
    0 as u8
}

// source line 174
unsafe extern "C" fn osif_cm_populate_user_crypto_param(mut connect_req: *mut wlan_cm_connect_req, mut req: *const cfg80211_connect_params) {
    ((*(connect_req)).crypto).user_cipher_pairwise = (*((((&raw const ((*(req)).crypto).ciphers_pairwise)) as *const u32)).wrapping_offset(((0 as i32)) as isize));
    ((*(connect_req)).crypto).user_akm_suite = (*((((&raw const ((*(req)).crypto).akm_suites)) as *const u32)).wrapping_offset(((0 as i32)) as isize));
    ((*(connect_req)).crypto).user_auth_type = (*(req)).auth_type;
    ((*(connect_req)).crypto).user_grp_cipher = ((*(req)).crypto).cipher_group;
}

// source line 192
unsafe extern "C" fn osif_cm_set_crypto_params(mut connect_req: *mut wlan_cm_connect_req, mut req: *const cfg80211_connect_params) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut cipher: u32 = (((17 as i32)) as u32);
    ((*(connect_req)).crypto).wpa_versions = ((*(req)).crypto).wpa_versions;
    osif_cm_set_auth_type(connect_req, req);
    if (((*(req)).crypto).cipher_group) != 0 {
        cipher = osif_nl_to_crypto_cipher_type(((*(req)).crypto).cipher_group);
    }
    { let __lp = ((&raw mut ((*(connect_req)).crypto).group_cipher)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((cipher) as u32))) as u32))); *__lp = __nv; __nv };
    if (((*(req)).crypto).n_ciphers_pairwise) != 0 {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) < (((((*(req)).crypto).n_ciphers_pairwise) as u32)))) && (((i) < ((((5 as i32)) as u32)))))) { break '__kf_loop_1; }
                cipher = osif_nl_to_crypto_cipher_type((*((((&raw const ((*(req)).crypto).ciphers_pairwise)) as *const u32)).wrapping_offset((i) as isize)));
                { let __lp = ((&raw mut ((*(connect_req)).crypto).ciphers_pairwise)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((cipher) as u32))) as u32))); *__lp = __nv; __nv };
            }
        }
    } else {
        { let __lp = ((&raw mut ((*(connect_req)).crypto).ciphers_pairwise)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((131072 as i32)) as u32))); *__lp = __nv; __nv };
    }
    osif_cm_set_akm_params(connect_req, req);
    status = osif_cm_set_wep_key_params(connect_req, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: set wep key params failed\0".as_ptr()) as *const u8), ((b"osif_cm_set_crypto_params\0".as_ptr()) as *const u8));
    }
    ((*(connect_req)).crypto).user_mfp = osif_cm_get_rsn_cap_mfp((*(req)).mfp);
    osif_cm_populate_user_crypto_param(connect_req, req);
    return status;
}

// source line 240
unsafe extern "C" fn osif_cm_is_akm_suite_fils(mut key_mgmt: u32) -> bool {
    match ((key_mgmt) as i128) {
        1027086 | 1027087 | 1027088 | 1027089 => '__kf_sw_1: {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"Fils AKM : %x\0".as_ptr()) as *const u8), key_mgmt);
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 254
unsafe extern "C" fn osif_cm_is_conn_type_fils(mut connect_req: *mut wlan_cm_connect_req, mut req: *const cfg80211_connect_params) -> bool {
    let mut num_akm_suites: i32 = 0 as i32;
    let mut akm_suites: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: u8 = 0 as u8;
    num_akm_suites = osif_cm_get_num_akm_suites(req);
    akm_suites = osif_cm_get_akm_suites(req);
    if ((num_akm_suites) <= ((0 as i32))) {
        return ((0 as i32)) != 0;
    }
    if ((((((*(connect_req)).fils_info).auth_type) == ((((3 as i32)) as u32)))) && ((((*(req)).auth_type) != ((0 as u32))))) {
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (num_akm_suites))) { break '__kf_loop_1; }
            if (!(osif_cm_is_akm_suite_fils((*(akm_suites).wrapping_offset((i) as isize))))) {
                continue '__kf_loop_1;
            }
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_get_fils_auth_type(mut auth: u32) -> u32 {
    match ((auth) as i128) {
        5 => '__kf_sw_1: {
            return (0 as u32);
        },
        6 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 300
unsafe extern "C" fn osif_cm_set_fils_info(mut vdev: *mut wlan_objmgr_vdev, mut connect_req: *mut wlan_cm_connect_req, mut req: *const cfg80211_connect_params) -> u32 {
    let mut value: bool = ((0 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return ((((4 as i32)).wrapping_neg()) as u32);
    }
    ((*(connect_req)).fils_info).auth_type = osif_cm_get_fils_auth_type((*(req)).auth_type);
    ((*(connect_req)).fils_info).is_fils_connection = osif_cm_is_conn_type_fils(connect_req, req);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"auth type %d is fils %d\0".as_ptr()) as *const u8), ((*(connect_req)).fils_info).auth_type, ((((*(connect_req)).fils_info).is_fils_connection) as i32));
    if (!(((*(connect_req)).fils_info).is_fils_connection)) {
        return (0 as u32);
    }
    status = ucfg_mlme_get_fils_enabled_info(psoc, (((&raw mut (value))) as *mut bool));
    if (((((0 as u32)) != (status))) || ((!(value)))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_fils_enabled status: %d fils_enabled: %d\0".as_ptr()) as *const u8), ((b"osif_cm_set_fils_info\0".as_ptr()) as *const u8), status, ((value) as i32));
        return (((4 as i32)) as u32);
    }
    if (((*(req)).auth_type) != ((((5 as i32)) as u32))) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"set is fils false for initial connection\0".as_ptr()) as *const u8));
        ((*(connect_req)).fils_info).is_fils_connection = ((0 as i32)) != 0;
        return (0 as u32);
    }
    ((*(connect_req)).fils_info).realm_len = (((*(req)).fils_erp_realm_len) as u32);
    if ((((*(connect_req)).fils_info).realm_len) > ((((255 as i32)) as u32))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid fils realm len %d\0".as_ptr()) as *const u8), ((b"osif_cm_set_fils_info\0".as_ptr()) as *const u8), ((*(connect_req)).fils_info).realm_len);
        return (((4 as i32)) as u32);
    }
    qdf_mem_zero((((((&raw mut ((*(connect_req)).fils_info).realm)) as *mut u8)) as *mut core::ffi::c_void), (((255 as i32)) as u32));
    qdf_mem_copy((((((&raw mut ((*(connect_req)).fils_info).realm)) as *mut u8)) as *mut core::ffi::c_void), (((*(req)).fils_erp_realm) as *const core::ffi::c_void), ((*(connect_req)).fils_info).realm_len);
    ((*(connect_req)).fils_info).next_seq_num = (((((((*(req)).fils_erp_next_seq_num) as i32)).wrapping_add((1 as i32)))) as u16);
    ((*(connect_req)).fils_info).rrk_len = (((*(req)).fils_erp_rrk_len) as u32);
    if ((((*(connect_req)).fils_info).rrk_len) > ((((64 as i32)) as u32))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid fils rrk len %d\0".as_ptr()) as *const u8), ((b"osif_cm_set_fils_info\0".as_ptr()) as *const u8), ((*(connect_req)).fils_info).rrk_len);
        return (((4 as i32)) as u32);
    }
    qdf_mem_zero((((((&raw mut ((*(connect_req)).fils_info).rrk)) as *mut u8)) as *mut core::ffi::c_void), (((64 as i32)) as u32));
    qdf_mem_copy((((((&raw mut ((*(connect_req)).fils_info).rrk)) as *mut u8)) as *mut core::ffi::c_void), (((*(req)).fils_erp_rrk) as *const core::ffi::c_void), ((*(connect_req)).fils_info).rrk_len);
    ((*(connect_req)).fils_info).username_len = (((((((*(req)).fils_erp_username_len).wrapping_add((1u64)))).wrapping_add((*(req)).fils_erp_realm_len))) as u32);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"usrname len %d = usrname recv len %zu + realm len %d + %zu\0".as_ptr()) as *const u8), ((*(connect_req)).fils_info).username_len, (*(req)).fils_erp_username_len, ((*(connect_req)).fils_info).realm_len, (1u64));
    if ((((*(connect_req)).fils_info).username_len) > ((((253 as i32)) as u32))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid fils username len %d\0".as_ptr()) as *const u8), ((b"osif_cm_set_fils_info\0".as_ptr()) as *const u8), ((*(connect_req)).fils_info).username_len);
        return (((4 as i32)) as u32);
    }
    if (!(((*(req)).fils_erp_username_len) != 0)) {
        qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: FILS_PMKSA: No ERP username, return success\0".as_ptr()) as *const u8), ((b"osif_cm_set_fils_info\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    buf = (((&raw mut ((*(connect_req)).fils_info).username)) as *mut u8);
    qdf_mem_zero((((((&raw mut ((*(connect_req)).fils_info).username)) as *mut u8)) as *mut core::ffi::c_void), (((253 as i32)) as u32));
    qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((*(req)).fils_erp_username) as *const core::ffi::c_void), (((*(req)).fils_erp_username_len) as u32));
    { let __old = buf; let __nv = __old.wrapping_offset(((*(req)).fils_erp_username_len) as isize); buf = __nv; __nv };
    (*({ let __old = buf; let __nv = (__old).wrapping_offset(1); buf = __nv; __old })) = (((64 as i32)) as u8);
    qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((*(req)).fils_erp_realm) as *const core::ffi::c_void), (((*(req)).fils_erp_realm_len) as u32));
    return (0 as u32);
}

// source line 405
#[inline(always)]
unsafe extern "C" fn osif_cm_set_prev_bssid(mut connect_req: *mut wlan_cm_connect_req, mut req: *const cfg80211_connect_params) {
    if !((*(req)).prev_bssid).is_null() {
        qdf_mem_copy((((((&raw mut ((*(connect_req)).prev_bssid).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((*(req)).prev_bssid) as *const core::ffi::c_void), (((6 as i32)) as u32));
    }
}

// source line 414
#[inline(always)]
unsafe extern "C" fn osif_cm_dump_prev_bssid(mut req: *const cfg80211_connect_params) {
    if !((*(req)).prev_bssid).is_null() {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"prev BSSID %pM\0".as_ptr()) as *const u8), (*(req)).prev_bssid);
    }
}

// source line 436
#[inline(always)]
unsafe extern "C" fn osif_cm_dump_connect_req(mut dev: *mut net_device, mut vdev_id: u8, mut req: *const cfg80211_connect_params) {
    let mut i: u32 = 0 as u32;
    let mut num_akm_suites: u32 = 0 as u32;
    let mut akm_suites: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    num_akm_suites = ((osif_cm_get_num_akm_suites(req)) as u32);
    akm_suites = osif_cm_get_akm_suites(req);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"connect req for %s(vdevid-%d) freq %d SSID %.*s auth type %d WPA ver %d n_akm %d n_cipher %d grp_cipher %x mfp %d freq hint %d\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8), ((vdev_id) as i32), (if !((*(req)).channel).is_null() { (*((*(req)).channel)).center_freq } else { (0 as u32) }), (((*(req)).ssid_len) as i32), (*(req)).ssid, (*(req)).auth_type, ((*(req)).crypto).wpa_versions, num_akm_suites, ((*(req)).crypto).n_ciphers_pairwise, ((*(req)).crypto).cipher_group, (*(req)).mfp, (if !((*(req)).channel_hint).is_null() { (*((*(req)).channel_hint)).center_freq } else { (0 as u32) }));
    if !((*(req)).bssid).is_null() {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"BSSID %pM\0".as_ptr()) as *const u8), (*(req)).bssid);
    }
    if !((*(req)).bssid_hint).is_null() {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"BSSID hint %pM\0".as_ptr()) as *const u8), (*(req)).bssid_hint);
    }
    osif_cm_dump_prev_bssid(req);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_akm_suites))) { break '__kf_loop_1; }
            __qdf_trace_noop((((72 as i32)) as u32), ((b"akm[%d] = %x\0".as_ptr()) as *const u8), i, (*(akm_suites).wrapping_offset((i) as isize)));
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((((*(req)).crypto).n_ciphers_pairwise) as u32)))) { break '__kf_loop_2; }
            __qdf_trace_noop((((72 as i32)) as u32), ((b"cipher_pairwise[%d] = %x\0".as_ptr()) as *const u8), i, (*((((&raw const ((*(req)).crypto).ciphers_pairwise)) as *const u32)).wrapping_offset((i) as isize)));
        }
    }
}

// source line 472
unsafe extern "C" fn osif_cm_fill_connect_params(mut req: *mut wlan_cm_connect_req, mut params: *const osif_connect_params) {
    if (!(!(params).is_null())) {
        return;
    }
    if (((*(params)).scan_ie).len) != 0 {
        ((*(req)).scan_ie).ptr = ((__qdf_mem_malloc(((((*(params)).scan_ie).len) as u64), ((b"osif_cm_fill_connect_params\0".as_ptr()) as *const u8), (((479 as i32)) as u32))) as *mut u8);
        if !(((*(req)).scan_ie).ptr).is_null() {
            qdf_mem_copy(((((*(req)).scan_ie).ptr) as *mut core::ffi::c_void), ((((*(params)).scan_ie).ptr) as *const core::ffi::c_void), ((*(params)).scan_ie).len);
            ((*(req)).scan_ie).len = ((*(params)).scan_ie).len;
        }
    }
    (*(req)).dot11mode_filter = (*(params)).dot11mode_filter;
    wlan_cm_connect_req::__bf_set_force_rsne_override(((req) as *mut wlan_cm_connect_req), (((*(params)).force_rsne_override) as u8));
    (*(req)).sae_pwe = (*(params)).sae_pwe;
    if (!(qdf_is_macaddr_zero((((((((&raw const (*(params)).prev_bssid)) as *const qdf_mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
        qdf_copy_macaddr((((&raw mut (*(req)).prev_bssid)) as *mut qdf_mac_addr), (((((((&raw const (*(params)).prev_bssid)) as *const qdf_mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    }
}

// source line 498
#[inline(always)]
unsafe extern "C" fn osif_update_mlo_partner_info(mut vdev: *mut wlan_objmgr_vdev, mut connect_req: *mut wlan_cm_connect_req, mut req: *const cfg80211_connect_params) -> u32 {
    return (0 as u32);
}

// source line 757
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_connect(mut dev: *mut net_device, mut vdev: *mut wlan_objmgr_vdev, mut req: *const cfg80211_connect_params, mut params: *const osif_connect_params) -> i32 {
    let mut connect_req: *mut wlan_cm_connect_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_req);
    let mut bssid_hint: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut vdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut temp_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_connect_start_fail: {
        bssid_hint = (*(req)).bssid_hint;
        vdev_id = ((*(vdev)).vdev_objmgr).vdev_id;
        bssid = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (((255 as i32)) as u8);
__init.bytes[1] = (((255 as i32)) as u8);
__init.bytes[2] = (((255 as i32)) as u8);
__init.bytes[3] = (((255 as i32)) as u8);
__init.bytes[4] = (((255 as i32)) as u8);
__init.bytes[5] = (((255 as i32)) as u8);
__init };
        if !((*(req)).bssid).is_null() {
            qdf_mem_copy((((((&raw mut (bssid).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((*(req)).bssid) as *const core::ffi::c_void), (((6 as i32)) as u32));
        } else {
            if !(bssid_hint).is_null() {
                qdf_mem_copy((((((&raw mut (bssid).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((*(req)).bssid_hint) as *const core::ffi::c_void), (((6 as i32)) as u32));
            }
        }
        temp_vdev = wlan_objmgr_get_vdev_by_macaddr_from_pdev(wlan_vdev_get_pdev(vdev), (((((&raw mut (bssid).bytes)) as *mut u8)) as *const u8), (((88 as i32)) as u32));
        if !(temp_vdev).is_null() {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d already exist with same mac address%pM\0".as_ptr()) as *const u8), ((b"osif_cm_connect\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(temp_vdev)) as i32), (((&raw mut (bssid).bytes)) as *mut u8));
            wlan_objmgr_vdev_release_ref(temp_vdev, (((88 as i32)) as u32));
            return ((22 as i32)).wrapping_neg();
        }
        osif_cm_dump_connect_req(dev, vdev_id, req);
        status = osif_cm_reset_id_and_src(vdev);
        if (((0 as u32)) != (status)) {
            return qdf_status_to_os_return(status);
        }
        connect_req = ((__qdf_mem_malloc((992u64), ((b"osif_cm_connect\0".as_ptr()) as *const u8), (((793 as i32)) as u32))) as *mut wlan_cm_connect_req);
        if (!(!(connect_req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(connect_req)).vdev_id = vdev_id;
        (*(connect_req)).source = (0 as u32);
        if !((*(req)).bssid).is_null() {
            qdf_mem_copy((((((&raw mut ((*(connect_req)).bssid).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((*(req)).bssid) as *const core::ffi::c_void), (((6 as i32)) as u32));
        } else {
            if !(bssid_hint).is_null() {
                qdf_mem_copy((((((&raw mut ((*(connect_req)).bssid_hint).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((*(req)).bssid_hint) as *const core::ffi::c_void), (((6 as i32)) as u32));
            }
        }
        osif_cm_set_prev_bssid(connect_req, req);
        ((*(connect_req)).ssid).length = (((*(req)).ssid_len) as u8);
        if ((((((*(connect_req)).ssid).length) as i32)) > ((32 as i32))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ssid len %zu\0".as_ptr()) as *const u8), ((b"osif_cm_connect\0".as_ptr()) as *const u8), (*(req)).ssid_len);
            ucfg_cm_free_connect_req(connect_req);
            return ((22 as i32)).wrapping_neg();
        }
        qdf_mem_copy((((((&raw mut ((*(connect_req)).ssid).ssid)) as *mut u8)) as *mut core::ffi::c_void), (((*(req)).ssid) as *const core::ffi::c_void), ((((*(connect_req)).ssid).length) as u32));
        if !((*(req)).channel).is_null() {
            (*(connect_req)).chan_freq = (*((*(req)).channel)).center_freq;
        }
        if !((*(req)).channel_hint).is_null() {
            (*(connect_req)).chan_freq_hint = (*((*(req)).channel_hint)).center_freq;
        }
        status = osif_cm_set_crypto_params(connect_req, req);
        if (((0 as u32)) != (status)) {
            break '__lbl_connect_start_fail;
        }
        (*(connect_req)).ht_caps = core::ptr::read_unaligned(((&raw const ((*(req)).ht_capa).cap_info)) as *const u16);
        (*(connect_req)).ht_caps_mask = core::ptr::read_unaligned(((&raw const ((*(req)).ht_capa_mask).cap_info)) as *const u16);
        (*(connect_req)).vht_caps = core::ptr::read_unaligned(((&raw const ((*(req)).vht_capa).vht_cap_info)) as *const u32);
        (*(connect_req)).vht_caps_mask = core::ptr::read_unaligned(((&raw const ((*(req)).vht_capa_mask).vht_cap_info)) as *const u32);
        if ((*(req)).ie_len) != 0 {
            ((*(connect_req)).assoc_ie).len = (((*(req)).ie_len) as u32);
            ((*(connect_req)).assoc_ie).ptr = ((__qdf_mem_malloc((*(req)).ie_len, ((b"osif_cm_connect\0".as_ptr()) as *const u8), (((836 as i32)) as u32))) as *mut u8);
            if (!(!(((*(connect_req)).assoc_ie).ptr).is_null())) {
                ((*(connect_req)).assoc_ie).len = (0 as u32);
                status = (((2 as i32)) as u32);
                break '__lbl_connect_start_fail;
            }
            qdf_mem_copy(((((*(connect_req)).assoc_ie).ptr) as *mut core::ffi::c_void), (((*(req)).ie) as *const core::ffi::c_void), ((*(connect_req)).assoc_ie).len);
        }
        status = osif_cm_set_fils_info(vdev, connect_req, req);
        if (((0 as u32)) != (status)) {
            break '__lbl_connect_start_fail;
        }
        osif_cm_fill_connect_params(connect_req, params);
        status = osif_update_mlo_partner_info(vdev, connect_req, req);
        if (((0 as u32)) != (status)) {
            break '__lbl_connect_start_fail;
        }
        status = mlo_connect(vdev, connect_req);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Connect failed with status %d\0".as_ptr()) as *const u8), ((b"osif_cm_connect\0".as_ptr()) as *const u8), status);
            ucfg_cm_handle_legacy_conn_fail(wlan_vdev_get_psoc(vdev), wlan_vdev_get_id(vdev));
        }
    } // label: connect_start_fail
    ucfg_cm_free_connect_req(connect_req);
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 869
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_disconnect(mut dev: *mut net_device, mut vdev: *mut wlan_objmgr_vdev, mut reason: u16) -> i32 {
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut status: u32 = 0 as u32;
    qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: %s(vdevid-%d): Received Disconnect reason:%d %s\0".as_ptr()) as *const u8), ((b"osif_cm_disconnect\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8), ((vdev_id) as i32), ((reason) as i32), ucfg_cm_reason_code_to_str(((reason) as u32)));
    status = mlo_disconnect(vdev, (((5 as i32)) as u32), ((reason) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Disconnect failed with status %d\0".as_ptr()) as *const u8), ((b"osif_cm_disconnect\0".as_ptr()) as *const u8), status);
    }
    return qdf_status_to_os_return(status);
}

// source line 886
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_disconnect_sync(mut vdev: *mut wlan_objmgr_vdev, mut reason: u16) -> i32 {
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut status: u32 = 0 as u32;
    qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdevid-%d: Received Disconnect reason:%d %s\0".as_ptr()) as *const u8), ((b"osif_cm_disconnect_sync\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((reason) as i32), ucfg_cm_reason_code_to_str(((reason) as u32)));
    status = mlo_sync_disconnect(vdev, (((5 as i32)) as u32), ((reason) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
    return qdf_status_to_os_return(status);
}

