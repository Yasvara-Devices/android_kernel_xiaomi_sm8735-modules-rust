// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cfg80211_crypto
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/crypto/src/wlan_cfg80211_crypto.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 37
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_translate_ml_sta_key(mut key_index: u8, mut key_type: u32, mut mac_addr: *const u8, mut params: *mut key_params, mut crypto_key: *mut wlan_crypto_key) {
    qdf_mem_zero(((crypto_key) as *mut core::ffi::c_void), (((432u64)) as u32));
    (*(crypto_key)).keylen = (((*(params)).key_len) as u8);
    (*(crypto_key)).keyix = ((key_index) as u16);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"key_type %d, key_len %d, seq_len %d\0".as_ptr()) as *const u8), key_type, (*(params)).key_len, (*(params)).seq_len);
    qdf_mem_copy((((((((((&raw mut (*(crypto_key)).keyval)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((*(params)).key) as *const core::ffi::c_void), (((*(params)).key_len) as u32));
    qdf_mem_copy((((((((((&raw mut (*(crypto_key)).keyrsc)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64)) as *mut core::ffi::c_void), (((*(params)).seq) as *const core::ffi::c_void), (((*(params)).seq_len) as u32));
    (*(crypto_key)).key_type = key_type;
    (*(crypto_key)).cipher_type = osif_nl_to_crypto_cipher_type((*(params)).cipher);
    if (((((((((*(crypto_key)).cipher_type) == ((0 as u32)))) || ((((*(crypto_key)).cipher_type) == ((((15 as i32)) as u32)))))) || ((((*(crypto_key)).cipher_type) == ((((16 as i32)) as u32)))))) && ((!(!(mac_addr).is_null())))) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"No Mac Address to copy\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_copy((((((&raw mut (*(crypto_key)).macaddr)) as *mut [u8; 6])) as *mut core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    __qdf_trace_noop((((72 as i32)) as u32), ((b"crypto key mac %pM\0".as_ptr()) as *const u8), (((&raw mut (*(crypto_key)).macaddr)) as *mut u8));
}

// source line 71
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_translate_key(mut vdev: *mut wlan_objmgr_vdev, mut key_index: u8, mut key_type: u32, mut mac_addr: *const u8, mut params: *mut key_params, mut crypto_key: *mut wlan_crypto_key) {
    qdf_mem_zero(((crypto_key) as *mut core::ffi::c_void), (((432u64)) as u32));
    (*(crypto_key)).keylen = (((*(params)).key_len) as u8);
    (*(crypto_key)).keyix = ((key_index) as u16);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"key_type %d, opmode %d, key_len %d, seq_len %d\0".as_ptr()) as *const u8), key_type, ((*(vdev)).vdev_mlme).vdev_opmode, (*(params)).key_len, (*(params)).seq_len);
    qdf_mem_copy((((((((((&raw mut (*(crypto_key)).keyval)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((*(params)).key) as *const core::ffi::c_void), (((*(params)).key_len) as u32));
    qdf_mem_copy((((((((((&raw mut (*(crypto_key)).keyrsc)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64)) as *mut core::ffi::c_void), (((*(params)).seq) as *const core::ffi::c_void), (((*(params)).seq_len) as u32));
    (*(crypto_key)).key_type = key_type;
    (*(crypto_key)).cipher_type = osif_nl_to_crypto_cipher_type((*(params)).cipher);
    if (((((((((*(crypto_key)).cipher_type) == ((0 as u32)))) || ((((*(crypto_key)).cipher_type) == ((((15 as i32)) as u32)))))) || ((((*(crypto_key)).cipher_type) == ((((16 as i32)) as u32)))))) && ((!(!(mac_addr).is_null())))) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"No Mac Address to copy\0".as_ptr()) as *const u8));
        return;
    }
    if ((key_type) == ((0 as u32))) {
        qdf_mem_copy((((((&raw mut (*(crypto_key)).macaddr)) as *mut [u8; 6])) as *mut core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    } else {
        if ((((((*(vdev)).vdev_mlme).vdev_opmode) == ((0 as u32)))) || (((((*(vdev)).vdev_mlme).vdev_opmode) == ((((2 as i32)) as u32))))) {
            qdf_mem_copy((((((&raw mut (*(crypto_key)).macaddr)) as *mut [u8; 6])) as *mut core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
        } else {
            qdf_mem_copy((((((&raw mut (*(crypto_key)).macaddr)) as *mut [u8; 6])) as *mut core::ffi::c_void), (((((&raw mut ((*(vdev)).vdev_mlme).macaddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        }
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"mac %pM\0".as_ptr()) as *const u8), (((&raw mut (*(crypto_key)).macaddr)) as *mut u8));
}

// source line 116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_store_link_key(mut psoc: *mut wlan_objmgr_psoc, mut key_index: u8, mut key_type: u32, mut mac_addr: *const u8, mut params: *mut key_params, mut link_addr: *mut qdf_mac_addr, mut link_id: u8) -> i32 {
    let mut crypto_key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut cipher: u32 = 0 as u32;
    let mut cipher_len: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_store_link_key\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(params).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Key params is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_store_link_key\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    cipher_len = osif_nl_to_crypto_cipher_len((*(params)).cipher);
    if ((((cipher_len) < ((0 as i32)))) || ((((*(params)).key_len) < (cipher_len)))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cipher length %d less than reqd len %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_store_link_key\0".as_ptr()) as *const u8), (*(params)).key_len, cipher_len);
        return ((22 as i32)).wrapping_neg();
    }
    cipher = osif_nl_to_crypto_cipher_type((*(params)).cipher);
    if (!(((((((cipher) == ((0 as u32)))) || (((cipher) == ((((15 as i32)) as u32)))))) || (((cipher) == ((((16 as i32)) as u32))))))) {
        if ((((key_type) == ((0 as u32)))) && ((!(!(mac_addr).is_null())))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac_addr is NULL for pairwise Key\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_store_link_key\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
    }
    status = wlan_crypto_validate_key_params(cipher, key_index, (((*(params)).key_len) as u8), (((*(params)).seq_len) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid key params\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_store_link_key\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wlan_crypto_aquire_lock();
    crypto_key = wlan_crypto_get_ml_sta_link_key(psoc, key_index, link_addr, link_id);
    if (!(!(crypto_key).is_null())) {
        wlan_crypto_release_lock();
        crypto_key = ((__qdf_mem_malloc((432u64), ((b"wlan_cfg80211_store_link_key\0".as_ptr()) as *const u8), (((167 as i32)) as u32))) as *mut wlan_crypto_key);
        if (!(!(crypto_key).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        wlan_crypto_aquire_lock();
    }
    wlan_cfg80211_translate_ml_sta_key(key_index, key_type, mac_addr, params, crypto_key);
    status = wlan_crypto_save_ml_sta_key(psoc, key_index, crypto_key, link_addr, link_id);
    if (((0 as u32)) != (status)) {
        wlan_crypto_release_lock();
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to save key\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_store_link_key\0".as_ptr()) as *const u8));
        __qdf_mem_free(((crypto_key) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    wlan_crypto_release_lock();
    return (0 as i32);
}

// source line 189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_store_key(mut vdev: *mut wlan_objmgr_vdev, mut key_index: u8, mut key_type: u32, mut mac_addr: *const u8, mut params: *mut key_params) -> i32 {
    let mut crypto_key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut cipher: u32 = 0 as u32;
    let mut cipher_len: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_store_key\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(params).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Key params is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_store_key\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    cipher_len = osif_nl_to_crypto_cipher_len((*(params)).cipher);
    if ((((cipher_len) < ((0 as i32)))) || ((((*(params)).key_len) < (cipher_len)))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cipher length %d less than reqd len %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_store_key\0".as_ptr()) as *const u8), (*(params)).key_len, cipher_len);
        return ((22 as i32)).wrapping_neg();
    }
    cipher = osif_nl_to_crypto_cipher_type((*(params)).cipher);
    if (!(((((((cipher) == ((0 as u32)))) || (((cipher) == ((((15 as i32)) as u32)))))) || (((cipher) == ((((16 as i32)) as u32))))))) {
        if ((((key_type) == ((0 as u32)))) && ((!(!(mac_addr).is_null())))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac_addr is NULL for pairwise Key\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_store_key\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
    }
    status = wlan_crypto_validate_key_params(cipher, key_index, (((*(params)).key_len) as u8), (((*(params)).seq_len) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid key params\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_store_key\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wlan_crypto_aquire_lock();
    crypto_key = wlan_crypto_get_key(vdev, mac_addr, key_index);
    if (!(!(crypto_key).is_null())) {
        wlan_crypto_release_lock();
        crypto_key = ((__qdf_mem_malloc((432u64), ((b"wlan_cfg80211_store_key\0".as_ptr()) as *const u8), (((236 as i32)) as u32))) as *mut wlan_crypto_key);
        if (!(!(crypto_key).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        wlan_crypto_aquire_lock();
    }
    wlan_cfg80211_translate_key(vdev, key_index, key_type, mac_addr, params, crypto_key);
    status = wlan_crypto_save_key(vdev, mac_addr, key_index, crypto_key);
    if (((0 as u32)) != (status)) {
        wlan_crypto_release_lock();
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to save key\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_store_key\0".as_ptr()) as *const u8));
        __qdf_mem_free(((crypto_key) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    wlan_crypto_release_lock();
    return (0 as i32);
}

// source line 259
unsafe extern "C" fn wlan_cfg80211_crypto_add_key_cb(mut context: *mut core::ffi::c_void, mut result: *mut crypto_add_key_result) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut crypto_add_key_result = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_add_key_result);
    request = osif_request_get(context);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_crypto_add_key_cb\0".as_ptr()) as *const u8));
        return;
    }
    r#priv = ((osif_request_priv(request)) as *mut crypto_add_key_result);
    qdf_mem_copy(((r#priv) as *mut core::ffi::c_void), ((result) as *const core::ffi::c_void), (((24u64)) as u32));
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_crypto_add_key(mut vdev: *mut wlan_objmgr_vdev, mut peer_mac: *const u8, mut key_type: u32, mut key_index: u8, mut sync: bool) -> i32 {
    let mut crypto_key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut status: u32 = 0 as u32;
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut result: *mut crypto_add_key_result = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_add_key_result);
    let mut r#priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut ret: i32 = 0 as i32;
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((24u64)) as u32);
__init.timeout_ms = (((100 as i32)) as u32);
__init } };
    wlan_crypto_aquire_lock();
    crypto_key = wlan_crypto_get_key(vdev, peer_mac, key_index);
    if (!(!(crypto_key).is_null())) {
        wlan_crypto_release_lock();
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Crypto KEY is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_crypto_add_key\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wlan_crypto_release_lock();
    if sync {
        r#priv = ((wlan_get_vdev_crypto_obj(vdev)) as *mut wlan_crypto_comp_priv);
        if (!(!(r#priv).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid crypto_priv\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_crypto_add_key\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_crypto_add_key\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        (*(r#priv)).add_key_ctx = osif_request_cookie(request);
        (*(r#priv)).add_key_cb = Some(wlan_cfg80211_crypto_add_key_cb);
        status = ucfg_crypto_set_key_req(vdev, crypto_key, key_type);
        if (((0 as u32)) == (status)) {
            ret = osif_request_wait_for_response(request);
            if (ret) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Target response timed out\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_crypto_add_key\0".as_ptr()) as *const u8));
            } else {
                result = ((osif_request_priv(request)) as *mut crypto_add_key_result);
                __qdf_trace_noop((((72 as i32)) as u32), ((b"complete, vdev_id %u, ix: %u, flags: %u, status: %u\0".as_ptr()) as *const u8), (*(result)).vdev_id, (*(result)).key_ix, (*(result)).key_flags, (*(result)).status);
            }
        }
        (*(r#priv)).add_key_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (*(r#priv)).add_key_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut crypto_add_key_result)>::None);
        osif_request_put(request);
    } else {
        status = ucfg_crypto_set_key_req(vdev, crypto_key, key_type);
    }
    return qdf_status_to_os_return(status);
}

// source line 340
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_set_default_key(mut vdev: *mut wlan_objmgr_vdev, mut key_index: u8, mut bssid: *mut qdf_mac_addr) -> i32 {
    return ((wlan_crypto_default_key(vdev, ((bssid) as *mut u8), key_index, ((1 as i32)) != 0)) as i32);
}

