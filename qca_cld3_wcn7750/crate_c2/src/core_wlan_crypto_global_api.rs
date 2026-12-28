// ===========================================================================
// LAYER 1: Module Core Logic — wlan_crypto_global_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/src/wlan_crypto_global_api.c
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
    #[unsafe(no_mangle)]
    pub static mut wlan_crypto_cipher_ops: [*const wlan_crypto_cipher; 18] = [(core::ptr::null::<core::ffi::c_void>() as *const wlan_crypto_cipher); 18];
}
pub use __globals::wlan_crypto_cipher_ops;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_crypto_get_peer_param: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_crypto_get_peer_param ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_crypto_is_htallowed: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_crypto_is_htallowed ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_crypto_get_key_type: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_crypto_get_key_type ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_crypto_vdev_getkey: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_crypto_vdev_getkey ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_crypto_peer_getkey: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_crypto_peer_getkey ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_crypto_encap: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_crypto_encap ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_crypto_decap: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_crypto_decap ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_crypto_get_crypto_rx_ops: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_crypto_get_crypto_rx_ops ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_crypto_vdev_has_auth_mode: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_crypto_vdev_has_auth_mode ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_crypto_peer_has_auth_mode: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_crypto_peer_has_auth_mode ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_crypto_vdev_has_ucastcipher: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_crypto_vdev_has_ucastcipher ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_crypto_peer_has_ucastcipher: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_crypto_peer_has_ucastcipher ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_crypto_vdev_has_mcastcipher: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_crypto_vdev_has_mcastcipher ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_crypto_peer_has_mcastcipher: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_crypto_peer_has_mcastcipher ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_crypto_vdev_has_mgmtcipher: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_crypto_vdev_has_mgmtcipher ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_crypto_peer_has_mgmtcipher: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_crypto_peer_has_mgmtcipher ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_crypto_get_key_header: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_crypto_get_key_header ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_crypto_get_key_trailer: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_crypto_get_key_trailer ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_crypto_get_key_miclen: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_crypto_get_key_miclen ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_crypto_get_keyid: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_crypto_get_keyid ; .previous");

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_valid_keyix(mut keyix: u16) -> bool {
    if ((((keyix) as i32)) >= ((8 as i32))) {
        return ((0 as i32)) != 0;
    } else {
        return ((1 as i32)) != 0;
    }
    false
}

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_igtk(mut keyix: u16) -> bool {
    if ((((keyix) as i32)) < ((4 as i32))) {
        return ((0 as i32)) != 0;
    } else {
        if ((((((keyix) as i32)).wrapping_sub((4 as i32)))) >= ((2 as i32))) {
            return ((0 as i32)) != 0;
        } else {
            return ((1 as i32)) != 0;
        }
    }
    false
}

// source line 80
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_bigtk(mut keyix: u16) -> bool {
    if ((((keyix) as i32)) < ((6 as i32))) {
        return ((0 as i32)) != 0;
    }
    if ((((((((keyix) as i32)).wrapping_sub((4 as i32)))).wrapping_sub((2 as i32)))) >= ((2 as i32))) {
        return ((0 as i32)) != 0;
    } else {
        return ((1 as i32)) != 0;
    }
    false
}

// source line 91
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_gtk(mut keyix: u16) -> bool {
    if ((((((keyix) as i32)) == ((1 as i32)))) || (((((keyix) as i32)) == ((2 as i32))))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 108
unsafe extern "C" fn wlan_crypto_vdev_get_comp_params(mut vdev: *mut wlan_objmgr_vdev, mut crypto_priv: *mut *mut wlan_crypto_comp_priv) -> *mut wlan_crypto_params {
    (*(crypto_priv)) = ((wlan_get_vdev_crypto_obj(vdev)) as *mut wlan_crypto_comp_priv);
    if (!(!((*(crypto_priv))).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_vdev_get_comp_params\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    }
    return (((&raw mut (*((*(crypto_priv)))).crypto_params)) as *mut wlan_crypto_params);
}

// source line 131
unsafe extern "C" fn wlan_crypto_peer_get_comp_params(mut peer: *mut wlan_objmgr_peer, mut crypto_priv: *mut *mut wlan_crypto_comp_priv) -> *mut wlan_crypto_params {
    (*(crypto_priv)) = ((wlan_get_peer_crypto_obj(peer)) as *mut wlan_crypto_comp_priv);
    if (!(!((*(crypto_priv))).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_peer_get_comp_params\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    }
    return (((&raw mut (*((*(crypto_priv)))).crypto_params)) as *mut wlan_crypto_params);
}

// source line 146
unsafe extern "C" fn wlan_crypto_set_igtk_key(mut key: *mut wlan_crypto_key) -> u32 {
    return (0 as u32);
}

// source line 161
unsafe extern "C" fn wlan_crypto_set_param(mut crypto_params: *mut wlan_crypto_params, mut param: u32, mut value: u32) -> u32 {
    let mut status: u32 = (((4 as i32)) as u32);
    __qdf_trace_noop((((28 as i32)) as u32), ((b"param %d, value %d\0".as_ptr()) as *const u8), param, value);
    match ((param) as i128) {
        0 => '__kf_sw_1: {
            status = wlan_crypto_set_authmode(crypto_params, value);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            status = wlan_crypto_set_ucastciphers(crypto_params, value);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            status = wlan_crypto_set_mcastcipher(crypto_params, value);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            status = wlan_crypto_set_mgmtcipher(crypto_params, value);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            status = wlan_crypto_set_cipher_cap(crypto_params, value);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            status = wlan_crypto_set_rsn_cap(crypto_params, value);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            status = wlan_crypto_set_rsnx_cap(crypto_params, value);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            status = wlan_crypto_set_key_mgmt(crypto_params, value);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            status = wlan_crypto_set_random_pmkid(crypto_params, value);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = (((4 as i32)) as u32);
        },
    }
    return status;
}

// source line 202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_set_vdev_param(mut vdev: *mut wlan_objmgr_vdev, mut param: u32, mut value: u32) -> u32 {
    let mut status: u32 = (((4 as i32)) as u32);
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    crypto_priv = ((wlan_get_vdev_crypto_obj(vdev)) as *mut wlan_crypto_comp_priv);
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_set_vdev_param\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    crypto_params = (((&raw mut (*(crypto_priv)).crypto_params)) as *mut wlan_crypto_params);
    status = wlan_crypto_set_param(crypto_params, param, value);
    return status;
}

// source line 225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_set_peer_param(mut peer: *mut wlan_objmgr_peer, mut param: u32, mut value: u32) -> u32 {
    let mut status: u32 = (((4 as i32)) as u32);
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_params: *mut wlan_crypto_params = wlan_crypto_peer_get_comp_params(peer, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_set_peer_param\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    crypto_params = (((&raw mut (*(crypto_priv)).crypto_params)) as *mut wlan_crypto_params);
    status = wlan_crypto_set_param(crypto_params, param, value);
    return status;
}

// source line 257
unsafe extern "C" fn wlan_crypto_get_param_value(mut param: u32, mut crypto_params: *mut wlan_crypto_params) -> i32 {
    let mut value: i32 = 0 as i32;
    match ((param) as i128) {
        0 => '__kf_sw_1: {
            value = wlan_crypto_get_authmode(crypto_params);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            value = wlan_crypto_get_ucastciphers(crypto_params);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            value = wlan_crypto_get_mcastcipher(crypto_params);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            value = wlan_crypto_get_mgmtciphers(crypto_params);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            value = wlan_crypto_get_cipher_cap(crypto_params);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            value = wlan_crypto_get_rsn_cap(crypto_params);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            value = wlan_crypto_get_key_mgmt(crypto_params);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            value = wlan_crypto_get_random_pmkid(crypto_params);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            value = ((1 as i32)).wrapping_neg();
        },
    }
    return value;
}

// source line 294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_param(mut vdev: *mut wlan_objmgr_vdev, mut param: u32) -> i32 {
    let mut value: i32 = ((1 as i32)).wrapping_neg();
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    crypto_priv = ((wlan_get_vdev_crypto_obj(vdev)) as *mut wlan_crypto_comp_priv);
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_get_param\0".as_ptr()) as *const u8));
        return value;
    }
    crypto_params = (((&raw mut (*(crypto_priv)).crypto_params)) as *mut wlan_crypto_params);
    value = wlan_crypto_get_param_value(param, crypto_params);
    return value;
}

// source line 314
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_peer_param(mut peer: *mut wlan_objmgr_peer, mut param: u32) -> i32 {
    let mut value: i32 = ((1 as i32)).wrapping_neg();
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_params: *mut wlan_crypto_params = wlan_crypto_peer_get_comp_params(peer, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
    if (!(!(crypto_params).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_params NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_get_peer_param\0".as_ptr()) as *const u8));
        return value;
    }
    value = wlan_crypto_get_param_value(param, crypto_params);
    return value;
}

// source line 339
unsafe extern "C" fn wlan_crypto_set_pmksa(mut crypto_params: *mut wlan_crypto_params, mut pmksa: *mut wlan_crypto_pmksa) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut first_available_slot: u8 = (0 as u8);
    let mut slot_found: bool = ((0 as i32)) != 0;
    wlan_crypto_del_pmksa(crypto_params, pmksa);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize))).is_null())) {
                slot_found = ((1 as i32)) != 0;
                first_available_slot = i;
                break '__kf_loop_1;
            }
        }
    }
    if ((((((i) as i32)) == ((16 as i32)))) && ((!(slot_found)))) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no entry available for pmksa\0".as_ptr()) as *const u8), ((b"wlan_crypto_set_pmksa\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((first_available_slot) as isize)) = pmksa;
    __qdf_trace_noop((((28 as i32)) as u32), ((b"PMKSA: Added the PMKSA entry at index=%d\0".as_ptr()) as *const u8), ((first_available_slot) as i32));
    return (0 as u32);
}

// source line 369
unsafe extern "C" fn wlan_crypto_del_pmksa(mut crypto_params: *mut wlan_crypto_params, mut pmksa: *mut wlan_crypto_pmksa) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut valid_entries_in_table: u8 = (0 as u8);
    let mut match_found: bool = ((0 as i32)) != 0;
    let mut del_pmk: [u8; 64] = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            { let __old = valid_entries_in_table; let __nv = (__old).wrapping_add(1); valid_entries_in_table = __nv; __old };
            if (((((!(((*(pmksa)).ssid_len) != 0))) && ((!(qdf_is_macaddr_zero((((((&raw mut (*(pmksa)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))))))) && ((((qdf_is_macaddr_equal((((((&raw mut (*(pmksa)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize)))).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0)) {
                match_found = ((1 as i32)) != 0;
            } else {
                if ((((((((*(pmksa)).ssid_len) as i32)) != 0) && ((!((qdf_mem_cmp((((((&raw mut (*(pmksa)).ssid)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize)))).ssid)) as *mut u8)) as *const core::ffi::c_void), (((*(pmksa)).ssid_len) as u64))) != 0))))) && ((!((qdf_mem_cmp((((((&raw mut (*(pmksa)).cache_id)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize)))).cache_id)) as *mut u8)) as *const core::ffi::c_void), (((2 as i32)) as u64))) != 0)))) {
                    match_found = ((1 as i32)) != 0;
                }
            }
            if match_found {
                qdf_mem_copy((((((&raw mut (del_pmk))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize)))).pmk)) as *mut u8)) as *const core::ffi::c_void), (((*((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize)))).pmk_len) as u32));
                qdf_mem_zero((((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void), (((152u64)) as u32));
                __qdf_mem_free((((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
                (*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_pmksa);
                __qdf_trace_noop((((28 as i32)) as u32), ((b"PMKSA: Deleted PMKSA entry at index=%d\0".as_ptr()) as *const u8), ((i) as i32));
                {
                    j = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as i32)) < ((16 as i32)))) { break '__kf_loop_2; }
                        if (!(!((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((j) as isize))).is_null())) {
                            continue '__kf_loop_2;
                        }
                        if ((((((*((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((j) as isize)))).pmk_len) as i32)) != 0) && ((!((qdf_mem_cmp((((((&raw mut (*((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((j) as isize)))).pmk)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (del_pmk))) as *mut u8)) as *const core::ffi::c_void), (((*((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((j) as isize)))).pmk_len) as u64))) != 0)))) {
                            qdf_mem_zero((((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((j) as isize))) as *mut core::ffi::c_void), (((152u64)) as u32));
                            __qdf_mem_free((((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((j) as isize))) as *mut core::ffi::c_void));
                            (*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((j) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_pmksa);
                            __qdf_trace_noop((((28 as i32)) as u32), ((b"PMKSA: Deleted PMKSA at idx=%d\0".as_ptr()) as *const u8), ((j) as i32));
                        }
                    }
                }
                qdf_mem_zero((((((&raw mut (del_pmk))) as *mut u8)) as *mut core::ffi::c_void), (((64 as i32)) as u32));
                return (0 as u32);
            }
        }
    }
    if ((((((i) as i32)) == ((16 as i32)))) && ((!(match_found)))) {
        __qdf_trace_noop((((28 as i32)) as u32), ((b"No such pmksa entry exists: valid entries:%d\0".as_ptr()) as *const u8), ((valid_entries_in_table) as i32));
    }
    return (0 as u32);
}

// source line 439
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_pmksa_flush(mut crypto_params: *mut wlan_crypto_params) -> u32 {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            qdf_mem_zero((((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void), (((152u64)) as u32));
            __qdf_mem_free((((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
            (*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_pmksa);
        }
    }
    __qdf_trace_noop((((28 as i32)) as u32), ((b"Flushed the pmksa table\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 457
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_set_del_pmksa(mut vdev: *mut wlan_objmgr_vdev, mut pmksa: *mut wlan_crypto_pmksa, mut set: bool) -> u32 {
    let mut status: u32 = (((4 as i32)) as u32);
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut pmkid_cache: *mut wlan_crypto_pmksa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_pmksa);
    let mut op_mode: u32 = wlan_vdev_mlme_get_opmode(vdev);
    if ((((((((op_mode) != ((0 as u32)))) && (((op_mode) != ((((1 as i32)) as u32)))))) && (((op_mode) != ((((3 as i32)) as u32)))))) && (((op_mode) != ((((2 as i32)) as u32))))) {
        return (((11 as i32)) as u32);
    }
    if (((!(!(pmksa).is_null()))) && ((((set) as i32)) != 0)) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmksa is NULL for set operation\0".as_ptr()) as *const u8), ((b"wlan_crypto_set_del_pmksa\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    crypto_priv = ((wlan_get_vdev_crypto_obj(vdev)) as *mut wlan_crypto_comp_priv);
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_set_del_pmksa\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    crypto_params = (((&raw mut (*(crypto_priv)).crypto_params)) as *mut wlan_crypto_params);
    if set {
        pmkid_cache = wlan_crypto_get_pmksa(vdev, (((&raw mut (*(pmksa)).bssid)) as *mut qdf_mac_addr));
        if ((!(pmkid_cache).is_null()) && (((((((((*(pmksa)).pmk_len) as i32)) != 0) && ((((((*(pmksa)).pmk_len) as i32)) == ((((*(pmkid_cache)).pmk_len) as i32)))))) && ((!((qdf_mem_cmp((((((&raw mut (*(pmkid_cache)).pmk)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*(pmksa)).pmk)) as *mut u8)) as *const core::ffi::c_void), (((*(pmksa)).pmk_len) as u64))) != 0)))))) {
            __qdf_trace_noop((((28 as i32)) as u32), ((b"PMKSA entry found with same PMK\0".as_ptr()) as *const u8));
            pmkid_cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_pmksa);
            return (((14 as i32)) as u32);
        }
        status = wlan_crypto_set_pmksa(crypto_params, pmksa);
    } else {
        if (!(!(pmksa).is_null())) {
            status = wlan_crypto_pmksa_flush(crypto_params);
        } else {
            status = wlan_crypto_del_pmksa(crypto_params, pmksa);
        }
    }
    return status;
}

// source line 510
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_update_pmk_cache_ft(mut vdev: *mut wlan_objmgr_vdev, mut pmksa: *mut wlan_crypto_pmksa) -> u32 {
    let mut status: u32 = (((4 as i32)) as u32);
    let mut cached_pmksa: *mut wlan_crypto_pmksa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_pmksa);
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut mdie_present: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut mobility_domain: u16 = 0 as u16;
    if (!(!(pmksa).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmksa is NULL for set operation\0".as_ptr()) as *const u8), ((b"wlan_crypto_update_pmk_cache_ft\0".as_ptr()) as *const u8));
        return status;
    }
    crypto_priv = ((wlan_get_vdev_crypto_obj(vdev)) as *mut wlan_crypto_comp_priv);
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_update_pmk_cache_ft\0".as_ptr()) as *const u8));
        return status;
    }
    crypto_params = (((&raw mut (*(crypto_priv)).crypto_params)) as *mut wlan_crypto_params);
    if (((*(pmksa)).mdid).mdie_present) != 0 {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
                if (!(!((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize))).is_null())) {
                    continue '__kf_loop_1;
                }
                cached_pmksa = (*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize));
                mdie_present = ((*(cached_pmksa)).mdid).mdie_present;
                mobility_domain = ((*(cached_pmksa)).mdid).mobility_domain;
                if qdf_is_macaddr_equal((((((&raw mut (*(cached_pmksa)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*(pmksa)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                    ((*(cached_pmksa)).mdid).mdie_present = (((1 as i32)) as u8);
                    ((*(cached_pmksa)).mdid).mobility_domain = ((*(pmksa)).mdid).mobility_domain;
                    __qdf_trace_noop((((28 as i32)) as u32), ((b"Updated the MDID at index=%d\0".as_ptr()) as *const u8), ((i) as i32));
                    status = (0 as u32);
                } else {
                    if ((((((((*(pmksa)).ssid_len) as i32)) != 0) && ((!((qdf_mem_cmp((((((&raw mut (*(pmksa)).ssid)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*(cached_pmksa)).ssid)) as *mut u8)) as *const core::ffi::c_void), (((*(pmksa)).ssid_len) as u64))) != 0))))) && ((!((qdf_mem_cmp((((((&raw mut (*(pmksa)).cache_id)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*(cached_pmksa)).cache_id)) as *mut u8)) as *const core::ffi::c_void), (((2 as i32)) as u64))) != 0)))) {
                        ((*(cached_pmksa)).mdid).mdie_present = (((1 as i32)) as u8);
                        ((*(cached_pmksa)).mdid).mobility_domain = ((*(pmksa)).mdid).mobility_domain;
                        __qdf_trace_noop((((28 as i32)) as u32), ((b"Updated the MDID at index=%d\0".as_ptr()) as *const u8), ((i) as i32));
                        status = (0 as u32);
                    } else {
                        if (((((mdie_present) as i32)) != 0) && (((((((*(pmksa)).mdid).mobility_domain) as i32)) == (((mobility_domain) as i32))))) {
                            qdf_mem_zero((((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void), (((152u64)) as u32));
                            __qdf_mem_free((((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
                            (*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_pmksa);
                            __qdf_trace_noop((((28 as i32)) as u32), ((b"Deleted PMKSA at index=%d\0".as_ptr()) as *const u8), ((i) as i32));
                            status = (0 as u32);
                        }
                    }
                }
            }
        }
    }
    return status;
}

// source line 586
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_peer_pmksa(mut vdev: *mut wlan_objmgr_vdev, mut pmksa: *mut wlan_crypto_pmksa) -> *mut wlan_crypto_pmksa {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut i: u8 = 0 as u8;
    if (!(!(pmksa).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmksa is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_get_peer_pmksa\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_pmksa);
    }
    crypto_priv = ((wlan_get_vdev_crypto_obj(vdev)) as *mut wlan_crypto_comp_priv);
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_get_peer_pmksa\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_pmksa);
    }
    crypto_params = (((&raw mut (*(crypto_priv)).crypto_params)) as *mut wlan_crypto_params);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            if ((((((((*(pmksa)).ssid_len) as i32)) != 0) && ((!((qdf_mem_cmp((((((&raw mut (*(pmksa)).ssid)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize)))).ssid)) as *mut u8)) as *const core::ffi::c_void), (((*(pmksa)).ssid_len) as u64))) != 0))))) && ((!((qdf_mem_cmp((((((&raw mut (*(pmksa)).cache_id)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize)))).cache_id)) as *mut u8)) as *const core::ffi::c_void), (((2 as i32)) as u64))) != 0)))) {
                return (*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize));
            } else {
                if (((((!(((*(pmksa)).ssid_len) != 0))) && ((!(qdf_is_macaddr_zero((((((&raw mut (*(pmksa)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))))))) && ((((qdf_is_macaddr_equal((((((&raw mut (*(pmksa)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize)))).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0)) {
                    return (*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize));
                }
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_pmksa);
}

// source line 631
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_pmksa(mut vdev: *mut wlan_objmgr_vdev, mut bssid: *mut qdf_mac_addr) -> *mut wlan_crypto_pmksa {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut i: u8 = 0 as u8;
    if (!(!(bssid).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: bssid is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_get_pmksa\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_pmksa);
    }
    crypto_priv = ((wlan_get_vdev_crypto_obj(vdev)) as *mut wlan_crypto_comp_priv);
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_get_pmksa\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_pmksa);
    }
    crypto_params = (((&raw mut (*(crypto_priv)).crypto_params)) as *mut wlan_crypto_params);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            if qdf_is_macaddr_equal(((bssid) as *const qdf_mac_addr), (((((&raw mut (*((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize)))).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                __qdf_trace_noop((((28 as i32)) as u32), ((b"PMKSA: Entry found at index %d\0".as_ptr()) as *const u8), ((i) as i32));
                return (*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize));
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_pmksa);
}

// source line 665
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_fils_pmksa(mut vdev: *mut wlan_objmgr_vdev, mut cache_id: *mut u8, mut ssid: *mut u8, mut ssid_len: u8) -> *mut wlan_crypto_pmksa {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut i: u8 = 0 as u8;
    crypto_priv = ((wlan_get_vdev_crypto_obj(vdev)) as *mut wlan_crypto_comp_priv);
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_get_fils_pmksa\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_pmksa);
    }
    crypto_params = (((&raw mut (*(crypto_priv)).crypto_params)) as *mut wlan_crypto_params);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            if (((((!((qdf_mem_cmp(((cache_id) as *const core::ffi::c_void), (((((&raw mut (*((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize)))).cache_id)) as *mut u8)) as *const core::ffi::c_void), (((2 as i32)) as u64))) != 0))) && ((!((qdf_mem_cmp(((ssid) as *const core::ffi::c_void), (((((&raw mut (*((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize)))).ssid)) as *mut u8)) as *const core::ffi::c_void), ((ssid_len) as u64))) != 0))))) && (((((ssid_len) as i32)) == ((((*((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize)))).ssid_len) as i32))))) {
                return (*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize));
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_pmksa);
}

// source line 698
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_is_htallowed(mut vdev: *mut wlan_objmgr_vdev, mut peer: *mut wlan_objmgr_peer) -> u8 {
    let mut ucast_cipher: i32 = 0 as i32;
    if (!(((!(vdev).is_null()) || (!(peer).is_null())))) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid params\0".as_ptr()) as *const u8), ((b"wlan_crypto_is_htallowed\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    if !(vdev).is_null() {
        ucast_cipher = wlan_crypto_get_param(vdev, (((1 as i32)) as u32));
    } else {
        ucast_cipher = wlan_crypto_get_peer_param(peer, (((1 as i32)) as u32));
    }
    if ((ucast_cipher) == (((1 as i32)).wrapping_neg())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid params\0".as_ptr()) as *const u8), ((b"wlan_crypto_is_htallowed\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    return (((((((ucast_cipher) & ((1 as i32)))) != 0) || ((((((((((((ucast_cipher) & ((2 as i32)))) != 0) && ((!((((ucast_cipher) & ((8 as i32)))) != 0))))) && ((!((((ucast_cipher) & ((512 as i32)))) != 0))))) && ((!((((ucast_cipher) & ((1024 as i32)))) != 0))))) && ((!((((ucast_cipher) & ((128 as i32)))) != 0))))))) as u8);
}

// source line 738
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_setkey(mut vdev: *mut wlan_objmgr_vdev, mut req_key: *mut wlan_crypto_req_key) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut priv_key: *mut wlan_crypto_keys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_keys);
    let mut cipher: *const wlan_crypto_cipher = (core::ptr::null_mut::<core::ffi::c_void>() as *const wlan_crypto_cipher);
    let mut macaddr: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut isbcast: bool = false;
    let mut vdev_mode: u32 = 0 as u32;
    let mut igtk_idx: u8 = 0 as u8;
    let mut bigtk_idx: u8 = 0 as u8;
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    let mut crypto_key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut pdev_id: u8 = 0 as u8;
    let mut crypto_key__1: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut kid: u16 = 0 as u16;
    let mut iv_AP: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut iv_STA: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut i: u8 = 0 as u8;
    let mut mgmt_cipher: u32 = 0 as u32;
    '__lbl_err: {
        status = (((4 as i32)) as u32);
        peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
        key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
        priv_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_keys);
        macaddr = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (((255 as i32)) as u8);
__init[1] = (((255 as i32)) as u8);
__init[2] = (((255 as i32)) as u8);
__init[3] = (((255 as i32)) as u8);
__init[4] = (((255 as i32)) as u8);
__init[5] = (((255 as i32)) as u8);
__init };
        igtk_idx = (0 as u8);
        bigtk_idx = (0 as u8);
        if (((((!(!(vdev).is_null()))) || ((!(!(req_key).is_null()))))) || ((((((*(req_key)).keylen) as u64)) > ((48u64))))) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid params vdev%pK, req_key%pK\0".as_ptr()) as *const u8), ((b"wlan_crypto_setkey\0".as_ptr()) as *const u8), vdev, req_key);
            return (((4 as i32)) as u32);
        }
        isbcast = qdf_is_macaddr_group((((((&raw mut (*(req_key)).macaddr)) as *mut u8)) as *mut qdf_mac_addr));
        if (((((((*(req_key)).keylen) as i32)) == ((0 as i32)))) && ((!((((((*(req_key)).r#type) as i32)) == ((14 as i32))))))) {
            if ((((((((((*(req_key)).flags) as i32)) & ((128 as i32)))) != 0) && ((((((*(req_key)).keyix) as i32)) != (((((((1 as i32)).wrapping_neg()) as u16)) as i32)))))) && ((!((((((((((((*(req_key)).r#type) as i32)) == ((6 as i32)))) || ((((((*(req_key)).r#type) as i32)) == ((8 as i32)))))) || ((((((*(req_key)).r#type) as i32)) == ((11 as i32)))))) || ((((((*(req_key)).r#type) as i32)) == ((12 as i32))))))))) {
                wlan_crypto_default_key(vdev, (((&raw mut (*(req_key)).macaddr)) as *mut u8), (((*(req_key)).keyix) as u8), (!(isbcast)));
                return (0 as u32);
            }
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: req_key len zero\0".as_ptr()) as *const u8), ((b"wlan_crypto_setkey\0".as_ptr()) as *const u8));
            return (((51 as i32)) as u32);
        }
        cipher = (*((((&raw mut (wlan_crypto_cipher_ops))) as *mut *const wlan_crypto_cipher)).wrapping_offset(((*(req_key)).r#type) as isize));
        if (((!(!(cipher).is_null()))) && ((!((((((((((((*(req_key)).r#type) as i32)) == ((6 as i32)))) || ((((((*(req_key)).r#type) as i32)) == ((8 as i32)))))) || ((((((*(req_key)).r#type) as i32)) == ((11 as i32)))))) || ((((((*(req_key)).r#type) as i32)) == ((12 as i32))))))))) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cipher invalid\0".as_ptr()) as *const u8), ((b"wlan_crypto_setkey\0".as_ptr()) as *const u8));
            return (((53 as i32)) as u32);
        }
        if ((((((!(cipher).is_null()) && ((!((((((*(req_key)).r#type) as i32)) == ((14 as i32)))))))) && ((!((((((((((((*(req_key)).r#type) as i32)) == ((6 as i32)))) || ((((((*(req_key)).r#type) as i32)) == ((8 as i32)))))) || ((((((*(req_key)).r#type) as i32)) == ((11 as i32)))))) || ((((((*(req_key)).r#type) as i32)) == ((12 as i32)))))))))) && ((((((((*(req_key)).keylen) as u32)) != ({ let __a: u32 = (*(cipher)).keylen; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) && ((((((*(req_key)).r#type) as i32)) != ((0 as i32))))))) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cipher invalid\0".as_ptr()) as *const u8), ((b"wlan_crypto_setkey\0".as_ptr()) as *const u8));
            return (((53 as i32)) as u32);
        } else {
            if (((((((*(req_key)).r#type) as i32)) == ((0 as i32)))) && ((!((((((((((*(req_key)).keylen) as i32)) == ((5 as i32)))) || ((((((*(req_key)).keylen) as i32)) == ((13 as i32)))))) || ((((((*(req_key)).keylen) as i32)) == ((16 as i32))))))))) {
                qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wep key len invalid. keylen: %d\0".as_ptr()) as *const u8), ((b"wlan_crypto_setkey\0".as_ptr()) as *const u8), (((*(req_key)).keylen) as i32));
                return (((51 as i32)) as u32);
            }
        }
        if (((((*(req_key)).keyix) as i32)) == (((((((1 as i32)).wrapping_neg()) as u16)) as i32))) {
            if (((((*(req_key)).flags) as i32)) != ((3 as i32))) {
                { let __lp = ((&raw mut (*(req_key)).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((3 as i32)) as u16))); *__lp = __nv; __nv };
            }
        } else {
            if (((((((*(req_key)).keyix) as i32)) >= ((4 as i32)))) && ((!((((((((((((*(req_key)).r#type) as i32)) == ((6 as i32)))) || ((((((*(req_key)).r#type) as i32)) == ((8 as i32)))))) || ((((((*(req_key)).r#type) as i32)) == ((11 as i32)))))) || ((((((*(req_key)).r#type) as i32)) == ((12 as i32))))))))) {
                return (((52 as i32)) as u32);
            }
            { let __lp = ((&raw mut (*(req_key)).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((3 as i32)) as u16))); *__lp = __nv; __nv };
            if isbcast {
                { let __lp = ((&raw mut (*(req_key)).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u16))); *__lp = __nv; __nv };
            }
        }
        vdev_mode = wlan_vdev_mlme_get_opmode(vdev);
        wlan_vdev_obj_lock(vdev);
        qdf_mem_copy((((((&raw mut (macaddr))) as *mut u8)) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            wlan_vdev_obj_unlock(vdev);
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_setkey\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        wlan_vdev_obj_unlock(vdev);
        if (((((*(req_key)).r#type) as i32)) == ((0 as i32))) {
            if wlan_crypto_vdev_has_auth_mode(vdev, (((8 as i32)) as u32)) {
                { let __lp = ((&raw mut (*(req_key)).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u16))); *__lp = __nv; __nv };
            }
        }
        if isbcast {
            crypto_params = wlan_crypto_vdev_get_comp_params(vdev, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
            if (!(!(crypto_priv).is_null())) {
                qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_setkey\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            priv_key = (((&raw mut (*(crypto_priv)).crypto_key)) as *mut wlan_crypto_keys);
            if (((((((((((*(req_key)).r#type) as i32)) == ((6 as i32)))) || ((((((*(req_key)).r#type) as i32)) == ((8 as i32)))))) || ((((((*(req_key)).r#type) as i32)) == ((11 as i32)))))) || ((((((*(req_key)).r#type) as i32)) == ((12 as i32))))) {
                crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
                igtk_idx = (((((((*(req_key)).keyix) as i32)).wrapping_sub((4 as i32)))) as u8);
                bigtk_idx = ((((((igtk_idx) as i32)).wrapping_sub((2 as i32)))) as u8);
                if (((!(is_igtk((*(req_key)).keyix)))) && ((!(is_bigtk((*(req_key)).keyix))))) {
                    qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: igtk/bigtk key invalid keyid %d\0".as_ptr()) as *const u8), ((b"wlan_crypto_setkey\0".as_ptr()) as *const u8), (((*(req_key)).keyix) as i32));
                    return (((52 as i32)) as u32);
                }
                key = ((__qdf_mem_malloc((432u64), ((b"wlan_crypto_setkey\0".as_ptr()) as *const u8), (((859 as i32)) as u32))) as *mut wlan_crypto_key);
                if (!(!(key).is_null())) {
                    return (((2 as i32)) as u32);
                }
                if is_igtk((*(req_key)).keyix) {
                    crypto_key = (*((((&raw mut (*(priv_key)).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((igtk_idx) as isize));
                    if !(crypto_key).is_null() {
                        __qdf_mem_free(((crypto_key) as *mut core::ffi::c_void));
                    }
                    (*((((&raw mut (*(priv_key)).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((igtk_idx) as isize)) = key;
                    (*(priv_key)).igtk_key_type = (((*(req_key)).r#type) as u32);
                    (*(priv_key)).def_igtk_tx_keyid = igtk_idx;
                    bigtk_idx = (0 as u8);
                } else {
                    crypto_key = (*((((&raw mut (*(priv_key)).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((bigtk_idx) as isize));
                    if !(crypto_key).is_null() {
                        __qdf_mem_free(((crypto_key) as *mut core::ffi::c_void));
                    }
                    (*((((&raw mut (*(priv_key)).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((bigtk_idx) as isize)) = key;
                    (*(priv_key)).def_bigtk_tx_keyid = bigtk_idx;
                    igtk_idx = (0 as u8);
                }
            } else {
                if (((((*(req_key)).r#type) as i32)) == ((14 as i32))) {
                    qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FILS key is not for BroadCast pkt\0".as_ptr()) as *const u8), ((b"wlan_crypto_setkey\0".as_ptr()) as *const u8));
                    return (((53 as i32)) as u32);
                }
                if (((!(((((*(crypto_params)).mcastcipherset) & ((((((1 as i32)) << (((((*(req_key)).r#type) as i32)) as u32))) as u32)))) != 0))) && ((((((*(req_key)).r#type) as i32)) != ((0 as i32))))) {
                    qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set BroadCast key without Mcast cipher set for %d\0".as_ptr()) as *const u8), ((b"wlan_crypto_setkey\0".as_ptr()) as *const u8), (((*(req_key)).r#type) as i32));
                }
                if (!(!((*((((&raw mut (*(priv_key)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset(((*(req_key)).keyix) as isize))).is_null())) {
                    (*((((&raw mut (*(priv_key)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset(((*(req_key)).keyix) as isize)) = ((__qdf_mem_malloc((432u64), ((b"wlan_crypto_setkey\0".as_ptr()) as *const u8), (((896 as i32)) as u32))) as *mut wlan_crypto_key);
                    if (!(!((*((((&raw mut (*(priv_key)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset(((*(req_key)).keyix) as isize))).is_null())) {
                        return (((2 as i32)) as u32);
                    }
                }
                key = (*((((&raw mut (*(priv_key)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset(((*(req_key)).keyix) as isize));
                (*(priv_key)).def_tx_keyid = (((*(req_key)).keyix) as u8);
            }
            if ((vdev_mode) == ((0 as u32))) {
                peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((19 as i32)) as u32));
                if (!(!(peer).is_null())) {
                    qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_setkey\0".as_ptr()) as *const u8));
                    if (((((((((((*(req_key)).r#type) as i32)) == ((6 as i32)))) || ((((((*(req_key)).r#type) as i32)) == ((8 as i32)))))) || ((((((*(req_key)).r#type) as i32)) == ((11 as i32)))))) || ((((((*(req_key)).r#type) as i32)) == ((12 as i32))))) {
                        (*((((&raw mut (*(priv_key)).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((igtk_idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
                        (*((((&raw mut (*(priv_key)).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((bigtk_idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
                        (*(priv_key)).igtk_key_type = (((17 as i32)) as u32);
                    } else {
                        (*((((&raw mut (*(priv_key)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset(((*(req_key)).keyix) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
                    }
                    if !(key).is_null() {
                        __qdf_mem_free(((key) as *mut core::ffi::c_void));
                    }
                    return (((4 as i32)) as u32);
                }
                qdf_mem_copy((((((&raw mut (macaddr))) as *mut u8)) as *mut core::ffi::c_void), ((wlan_peer_get_macaddr(peer)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                wlan_objmgr_peer_release_ref(peer, (((19 as i32)) as u32));
                peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
            }
        } else {
            pdev_id = wlan_objmgr_pdev_get_pdev_id(wlan_vdev_get_pdev(vdev));
            peer = wlan_objmgr_get_peer_by_mac_n_vdev(psoc, pdev_id, (((&raw mut (macaddr))) as *mut u8), (((&raw mut (*(req_key)).macaddr)) as *mut u8), (((19 as i32)) as u32));
            if (!(!(peer).is_null())) {
                qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_setkey\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            qdf_mem_copy((((((&raw mut (macaddr))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(req_key)).macaddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            crypto_params = wlan_crypto_peer_get_comp_params(peer, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
            if (!(!(crypto_priv).is_null())) {
                qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_setkey\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_err;
            }
            priv_key = (((&raw mut (*(crypto_priv)).crypto_key)) as *mut wlan_crypto_keys);
            if (((((((((((*(req_key)).r#type) as i32)) == ((6 as i32)))) || ((((((*(req_key)).r#type) as i32)) == ((8 as i32)))))) || ((((((*(req_key)).r#type) as i32)) == ((11 as i32)))))) || ((((((*(req_key)).r#type) as i32)) == ((12 as i32))))) {
                crypto_key__1 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
                igtk_idx = (((((((*(req_key)).keyix) as i32)).wrapping_sub((4 as i32)))) as u8);
                bigtk_idx = ((((((igtk_idx) as i32)).wrapping_sub((2 as i32)))) as u8);
                if (((!(is_igtk((*(req_key)).keyix)))) && ((!(is_bigtk((*(req_key)).keyix))))) {
                    qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: igtk/bigtk key invalid keyid %d\0".as_ptr()) as *const u8), ((b"wlan_crypto_setkey\0".as_ptr()) as *const u8), (((*(req_key)).keyix) as i32));
                    status = (((52 as i32)) as u32);
                    break '__lbl_err;
                }
                key = ((__qdf_mem_malloc((432u64), ((b"wlan_crypto_setkey\0".as_ptr()) as *const u8), (((967 as i32)) as u32))) as *mut wlan_crypto_key);
                if (!(!(key).is_null())) {
                    status = (((2 as i32)) as u32);
                    break '__lbl_err;
                }
                if is_igtk((*(req_key)).keyix) {
                    crypto_key__1 = (*((((&raw mut (*(priv_key)).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((igtk_idx) as isize));
                    if !(crypto_key__1).is_null() {
                        __qdf_mem_free(((crypto_key__1) as *mut core::ffi::c_void));
                    }
                    (*((((&raw mut (*(priv_key)).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((igtk_idx) as isize)) = key;
                    (*(priv_key)).igtk_key_type = (((*(req_key)).r#type) as u32);
                    (*(priv_key)).def_igtk_tx_keyid = igtk_idx;
                } else {
                    crypto_key__1 = (*((((&raw mut (*(priv_key)).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((bigtk_idx) as isize));
                    if !(crypto_key__1).is_null() {
                        __qdf_mem_free(((crypto_key__1) as *mut core::ffi::c_void));
                    }
                    (*((((&raw mut (*(priv_key)).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((bigtk_idx) as isize)) = key;
                    (*(priv_key)).def_bigtk_tx_keyid = bigtk_idx;
                }
            } else {
                kid = (*(req_key)).keyix;
                if ((((kid) as i32)) == (((((((1 as i32)).wrapping_neg()) as u16)) as i32))) {
                    kid = (0 as u16);
                }
                if ((((kid) as i32)) >= ((4 as i32))) {
                    qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid keyid %d\0".as_ptr()) as *const u8), ((b"wlan_crypto_setkey\0".as_ptr()) as *const u8), ((kid) as i32));
                    status = (((52 as i32)) as u32);
                    break '__lbl_err;
                }
                if (!(!((*((((&raw mut (*(priv_key)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((kid) as isize))).is_null())) {
                    (*((((&raw mut (*(priv_key)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((kid) as isize)) = ((__qdf_mem_malloc((432u64), ((b"wlan_crypto_setkey\0".as_ptr()) as *const u8), (((1001 as i32)) as u32))) as *mut wlan_crypto_key);
                    if (!(!((*((((&raw mut (*(priv_key)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((kid) as isize))).is_null())) {
                        status = (((2 as i32)) as u32);
                        break '__lbl_err;
                    }
                }
                key = (*((((&raw mut (*(priv_key)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((kid) as isize));
            }
        }
        (*(key)).cipher_table = ((cipher) as *mut core::ffi::c_void);
        (*(key)).keylen = (*(req_key)).keylen;
        (*(key)).flags = (*(req_key)).flags;
        if (((((*(req_key)).keyix) as i32)) == (((((((1 as i32)).wrapping_neg()) as u16)) as i32))) {
            (*(key)).keyix = (0 as u16);
        } else {
            (*(key)).keyix = (*(req_key)).keyix;
        }
        if ((((((((*(req_key)).flags) as i32)) & ((128 as i32)))) != 0) && ((!((((((((((((*(req_key)).r#type) as i32)) == ((6 as i32)))) || ((((((*(req_key)).r#type) as i32)) == ((8 as i32)))))) || ((((((*(req_key)).r#type) as i32)) == ((11 as i32)))))) || ((((((*(req_key)).r#type) as i32)) == ((12 as i32))))))))) {
            ((*(crypto_priv)).crypto_key).def_tx_keyid = (((*(key)).keyix) as u8);
            { let __lp = ((&raw mut (*(key)).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u16))); *__lp = __nv; __nv };
        }
        if (((((((*(req_key)).r#type) as i32)) == ((4 as i32)))) || ((((((*(req_key)).r#type) as i32)) == ((13 as i32))))) {
            iv_AP = { let mut __init: [u8; 16] = core::mem::zeroed();
__init[0] = (((92 as i32)) as u8);
__init[1] = (((54 as i32)) as u8);
__init[2] = (((92 as i32)) as u8);
__init[3] = (((54 as i32)) as u8);
__init[4] = (((92 as i32)) as u8);
__init[5] = (((54 as i32)) as u8);
__init[6] = (((92 as i32)) as u8);
__init[7] = (((54 as i32)) as u8);
__init[8] = (((92 as i32)) as u8);
__init[9] = (((54 as i32)) as u8);
__init[10] = (((92 as i32)) as u8);
__init[11] = (((54 as i32)) as u8);
__init[12] = (((92 as i32)) as u8);
__init[13] = (((54 as i32)) as u8);
__init[14] = (((92 as i32)) as u8);
__init[15] = (((55 as i32)) as u8);
__init };
            iv_STA = { let mut __init: [u8; 16] = core::mem::zeroed();
__init[0] = (((92 as i32)) as u8);
__init[1] = (((54 as i32)) as u8);
__init[2] = (((92 as i32)) as u8);
__init[3] = (((54 as i32)) as u8);
__init[4] = (((92 as i32)) as u8);
__init[5] = (((54 as i32)) as u8);
__init[6] = (((92 as i32)) as u8);
__init[7] = (((54 as i32)) as u8);
__init[8] = (((92 as i32)) as u8);
__init[9] = (((54 as i32)) as u8);
__init[10] = (((92 as i32)) as u8);
__init[11] = (((54 as i32)) as u8);
__init[12] = (((92 as i32)) as u8);
__init[13] = (((54 as i32)) as u8);
__init[14] = (((92 as i32)) as u8);
__init[15] = (((54 as i32)) as u8);
__init };
            if ((vdev_mode) == ((((1 as i32)) as u32))) {
                { let __lp = ((((((&raw mut (iv_AP))) as *mut u8)).wrapping_offset(((15 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((2 as i32)) as u8)); *__lp = __nv; __nv };
                qdf_mem_copy((((((&raw mut (*(key)).recviv)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (iv_STA))) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
                qdf_mem_copy((((((&raw mut (*(key)).txiv)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (iv_AP))) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
            } else {
                { let __lp = ((((((&raw mut (iv_STA))) as *mut u8)).wrapping_offset(((15 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((2 as i32)) as u8)); *__lp = __nv; __nv };
                qdf_mem_copy((((((&raw mut (*(key)).recviv)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (iv_AP))) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
                qdf_mem_copy((((((&raw mut (*(key)).txiv)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (iv_STA))) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
            }
        } else {
            i = (0 as u8);
            qdf_mem_copy((((((((&raw mut (*(key)).keytsc)) as *mut u64)) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (*(req_key)).keytsc)) as *mut u64)) as *mut u8)) as *const core::ffi::c_void), (((8u64)) as u32));
            {
                i = (0 as u8);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((17 as i32)))) { break '__kf_loop_1; }
                    qdf_mem_copy((((((((((((&raw mut (*(key)).keyrsc)) as *mut u64)).wrapping_offset((i) as isize))) as *mut u64)) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (*(req_key)).keyrsc)) as *mut u64)) as *mut u8)) as *const core::ffi::c_void), (((8u64)) as u32));
                }
            }
        }
        tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
        if (!(!(tx_ops).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_setkey\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_err;
        }
        qdf_mem_copy((((((&raw mut (*(key)).keyval)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(req_key)).keydata)) as *mut u8)) as *const core::ffi::c_void), (((48u64)) as u32));
        (*(key)).valid = ((1 as i32)) != 0;
        if (((((((((((*(req_key)).r#type) as i32)) == ((6 as i32)))) || ((((((*(req_key)).r#type) as i32)) == ((8 as i32)))))) || ((((((*(req_key)).r#type) as i32)) == ((11 as i32)))))) || ((((((*(req_key)).r#type) as i32)) == ((12 as i32))))) {
            mgmt_cipher = (0 as u32);
            if ((((((*(crypto_params)).cipher_caps) & ((((16384 as i32)) as u32)))) != 0) || ((((is_bigtk((*(req_key)).keyix)) as i32)) != 0)) {
                if (((*(tx_ops)).crypto_tx_ops).setkey).is_some() {
                    ((((*(tx_ops)).crypto_tx_ops).setkey).unwrap_unchecked())(vdev, key, (((&raw mut (macaddr))) as *mut u8), (((*(req_key)).r#type) as u32));
                }
            }
            { let __old = mgmt_cipher; let __nv = (__old | ((((((1 as i32)) << (((((*(req_key)).r#type) as i32)) as u32))) as u32))); mgmt_cipher = __nv; __nv };
            wlan_crypto_set_mgmtcipher(crypto_params, mgmt_cipher);
            status = wlan_crypto_set_igtk_key(key);
        } else {
            if (((((*(req_key)).r#type) as i32)) == ((14 as i32))) {
                (*(key)).private = ((req_key) as *mut core::ffi::c_void);
            } else {
                if (((*(tx_ops)).crypto_tx_ops).setkey).is_some() {
                    if (((((*(tx_ops)).crypto_tx_ops).setkey).unwrap_unchecked())(vdev, key, (((&raw mut (macaddr))) as *mut u8), (((*(req_key)).r#type) as u32))) != 0 {
                        status = (((4 as i32)) as u32);
                        break '__lbl_err;
                    }
                }
            }
        }
        if !(cipher).is_null() {
            status = (((*(cipher)).setkey).unwrap_unchecked())(key);
        }
        if ((((((((((((*(req_key)).flags) as i32)) & ((128 as i32)))) != 0) && ((((((*(req_key)).keyix) as i32)) != (((((((1 as i32)).wrapping_neg()) as u16)) as i32)))))) && ((!((((((((((((*(req_key)).r#type) as i32)) == ((6 as i32)))) || ((((((*(req_key)).r#type) as i32)) == ((8 as i32)))))) || ((((((*(req_key)).r#type) as i32)) == ((11 as i32)))))) || ((((((*(req_key)).r#type) as i32)) == ((12 as i32)))))))))) && ((((isbcast) as i32)) != 0)) {
            wlan_crypto_default_key(vdev, (((&raw mut (*(req_key)).macaddr)) as *mut u8), (((*(req_key)).keyix) as u8), (!(isbcast)));
        }
    } // label: err
    if !(peer).is_null() {
        wlan_objmgr_peer_release_ref(peer, (((19 as i32)) as u32));
    }
    return status;
    0 as u32
}

// source line 1128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_key_type(mut key: *mut wlan_crypto_key) -> u32 {
    if ((!(key).is_null()) && (!((*(key)).cipher_table).is_null())) {
        return (*((((*(key)).cipher_table) as *mut wlan_crypto_cipher))).cipher;
    }
    return (((17 as i32)) as u32);
}

// source line 1138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_vdev_getkey(mut vdev: *mut wlan_objmgr_vdev, mut keyix: u16) -> *mut wlan_crypto_key {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut priv_key: *mut wlan_crypto_keys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_keys);
    crypto_params = wlan_crypto_vdev_get_comp_params(vdev, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_vdev_getkey\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    }
    priv_key = (((&raw mut (*(crypto_priv)).crypto_key)) as *mut wlan_crypto_keys);
    if ((((((keyix) as i32)) == (((((((1 as i32)).wrapping_neg()) as u16)) as i32)))) || ((!(is_valid_keyix(keyix))))) {
        key = (*((((&raw mut (*(priv_key)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((((*(crypto_priv)).crypto_key).def_tx_keyid) as isize));
    } else {
        if is_bigtk(keyix) {
            key = (*((((&raw mut (*(priv_key)).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((((((((keyix) as i32)).wrapping_sub((4 as i32)))).wrapping_sub((2 as i32)))) as isize));
        } else {
            if is_igtk(keyix) {
                key = (*((((&raw mut (*(priv_key)).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((((((keyix) as i32)).wrapping_sub((4 as i32)))) as isize));
            } else {
                key = (*((((&raw mut (*(priv_key)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((keyix) as isize));
            }
        }
    }
    if ((!(key).is_null()) && (((((*(key)).valid) as i32)) != 0)) {
        return key;
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
}

// source line 1177
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_peer_getkey(mut peer: *mut wlan_objmgr_peer, mut keyix: u16) -> *mut wlan_crypto_key {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut priv_key: *mut wlan_crypto_keys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_keys);
    crypto_params = wlan_crypto_peer_get_comp_params(peer, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_peer_getkey\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    }
    priv_key = (((&raw mut (*(crypto_priv)).crypto_key)) as *mut wlan_crypto_keys);
    if ((((((keyix) as i32)) == (((((((1 as i32)).wrapping_neg()) as u16)) as i32)))) || ((!(is_valid_keyix(keyix))))) {
        key = (*((((&raw mut (*(priv_key)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((((*(crypto_priv)).crypto_key).def_tx_keyid) as isize));
    } else {
        if is_bigtk(keyix) {
            key = (*((((&raw mut (*(priv_key)).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((((((((keyix) as i32)).wrapping_sub((4 as i32)))).wrapping_sub((2 as i32)))) as isize));
        } else {
            if is_igtk(keyix) {
                key = (*((((&raw mut (*(priv_key)).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((((((keyix) as i32)).wrapping_sub((4 as i32)))) as isize));
            } else {
                key = (*((((&raw mut (*(priv_key)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((keyix) as isize));
            }
        }
    }
    if ((!(key).is_null()) && (((((*(key)).valid) as i32)) != 0)) {
        return key;
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
}

// source line 1216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_getkey(mut vdev: *mut wlan_objmgr_vdev, mut req_key: *mut wlan_crypto_req_key, mut mac_addr: *mut u8) -> u32 {
    let mut cipher_table: *mut wlan_crypto_cipher = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_cipher);
    let mut key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_rx_ops);
    let mut macaddr: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut status: u32 = 0 as u32;
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut pdev_id: u8 = 0 as u8;
    let mut get_pn_enable: u16 = 0 as u16;
    let mut is_bcast: bool = false;
    let mut pn_mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_err: {
        macaddr = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (((255 as i32)) as u8);
__init[1] = (((255 as i32)) as u8);
__init[2] = (((255 as i32)) as u8);
__init[3] = (((255 as i32)) as u8);
__init[4] = (((255 as i32)) as u8);
__init[5] = (((255 as i32)) as u8);
__init };
        status = (((4 as i32)) as u32);
        peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
        if (!(!(req_key).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: req_key NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_getkey\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        get_pn_enable = (((((((*(req_key)).flags) as i32)) & ((1024 as i32)))) as u16);
        wlan_vdev_obj_lock(vdev);
        qdf_mem_copy((((((&raw mut (macaddr))) as *mut u8)) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            wlan_vdev_obj_unlock(vdev);
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_getkey\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        wlan_vdev_obj_unlock(vdev);
        tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
        if (!(!(tx_ops).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_getkey\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        rx_ops = wlan_psoc_get_lmac_if_rxops(psoc);
        if (!(!(rx_ops).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_getkey\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        is_bcast = qdf_is_macaddr_broadcast(((((mac_addr) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        if is_bcast {
            key = wlan_crypto_vdev_getkey(vdev, (*(req_key)).keyix);
            if (!(!(key).is_null())) {
                return (((4 as i32)) as u32);
            }
        } else {
            pdev_id = wlan_objmgr_pdev_get_pdev_id(wlan_vdev_get_pdev(vdev));
            peer = wlan_objmgr_get_peer_by_mac_n_vdev(psoc, pdev_id, (((&raw mut (macaddr))) as *mut u8), mac_addr, (((19 as i32)) as u32));
            if (!(!(peer).is_null())) {
                qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_getkey\0".as_ptr()) as *const u8));
                return (((17 as i32)) as u32);
            }
            key = wlan_crypto_peer_getkey(peer, (*(req_key)).keyix);
            if (!(!(key).is_null())) {
                qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Key is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_getkey\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_err;
            }
        }
        if (*(key)).valid {
            qdf_mem_copy((((((&raw mut (*(req_key)).keydata)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(key)).keyval)) as *mut u8)) as *const core::ffi::c_void), (((*(key)).keylen) as u32));
            (*(req_key)).keylen = (*(key)).keylen;
            (*(req_key)).keyix = (*(key)).keyix;
            (*(req_key)).flags = (*(key)).flags;
            if (((((is_igtk((*(req_key)).keyix)) as i32)) != 0) || ((((is_bigtk((*(req_key)).keyix)) as i32)) != 0)) {
                (*(req_key)).r#type = (((*(key)).cipher_type) as u8);
            } else {
                cipher_table = (((*(key)).cipher_table) as *mut wlan_crypto_cipher);
                if (!(!(cipher_table).is_null())) {
                    status = (0 as u32);
                    break '__lbl_err;
                }
                (*(req_key)).r#type = (((*(cipher_table)).cipher) as u8);
            }
            if (((((*(req_key)).r#type) as i32)) == ((4 as i32))) {
                qdf_mem_copy((((((((&raw mut (*(req_key)).txiv)) as *mut [u8; 16])) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(key)).txiv)) as *mut u8)) as *const core::ffi::c_void), (((16u64)) as u32));
                qdf_mem_copy((((((((&raw mut (*(req_key)).recviv)) as *mut [u8; 16])) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(key)).recviv)) as *mut u8)) as *const core::ffi::c_void), (((16u64)) as u32));
            }
            if (get_pn_enable) != 0 {
                pn_mac_addr = (if (((((((is_gtk((*(req_key)).keyix)) as i32)) != 0) || ((((is_bigtk((*(req_key)).keyix)) as i32)) != 0))) && ((((is_bcast) as i32)) != 0)) { (((&raw mut (macaddr))) as *mut u8) } else { mac_addr });
                if (((*(tx_ops)).crypto_tx_ops).getpn).is_some() {
                    ((((*(tx_ops)).crypto_tx_ops).getpn).unwrap_unchecked())(vdev, pn_mac_addr, (((*(req_key)).keyix) as u8), (((*(req_key)).r#type) as u32));
                }
                if ((*((((&raw mut (*(rx_ops)).crypto_rx_ops)) as *mut wlan_lmac_if_crypto_rx_ops))).get_rxpn).is_some() {
                    (((*((((&raw mut (*(rx_ops)).crypto_rx_ops)) as *mut wlan_lmac_if_crypto_rx_ops))).get_rxpn).unwrap_unchecked())(vdev, mac_addr, (*(req_key)).keyix);
                }
                qdf_mem_copy((((((((&raw mut (*(req_key)).keytsc)) as *mut u64)) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (*(key)).keytsc)) as *mut u64)) as *mut u8)) as *const core::ffi::c_void), (((8u64)) as u32));
                qdf_mem_copy((((((((&raw mut (*(req_key)).keyrsc)) as *mut u64)) as *mut u8)) as *mut core::ffi::c_void), (((((((((((&raw mut (*(key)).keyrsc)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64)) as *mut u8)) as *const core::ffi::c_void), (((8u64)) as u32));
            }
        }
        status = (0 as u32);
    } // label: err
    if !(peer).is_null() {
        wlan_objmgr_peer_release_ref(peer, (((19 as i32)) as u32));
    }
    return status;
    0 as u32
}

// source line 1353
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_delkey(mut vdev: *mut wlan_objmgr_vdev, mut macaddr: *mut u8, mut key_idx: u8) -> u32 {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut cipher_table: *mut wlan_crypto_cipher = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_cipher);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    let mut bssid_mac: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut ret: u32 = 0 as u32;
    let mut pdev_id: u8 = 0 as u8;
    let mut igtk_idx: u8 = 0 as u8;
    let mut bigtk_idx: u8 = 0 as u8;
    '__lbl_ret_rel_ref: {
        peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
        ret = (0 as u32);
        if (((((!(!(vdev).is_null()))) || ((!(!(macaddr).is_null()))))) || ((!(is_valid_keyix(((key_idx) as u16)))))) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid param vdev %pK macaddr %pK keyidx %d\0".as_ptr()) as *const u8), ((b"wlan_crypto_delkey\0".as_ptr()) as *const u8), vdev, macaddr, ((key_idx) as i32));
            return (((4 as i32)) as u32);
        }
        wlan_vdev_obj_lock(vdev);
        qdf_mem_copy((((((&raw mut (bssid_mac))) as *mut u8)) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            wlan_vdev_obj_unlock(vdev);
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_delkey\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        wlan_vdev_obj_unlock(vdev);
        if qdf_is_macaddr_broadcast(((((macaddr) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
            crypto_params = wlan_crypto_vdev_get_comp_params(vdev, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
            if (!(!(crypto_priv).is_null())) {
                qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_delkey\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
        } else {
            pdev_id = wlan_objmgr_pdev_get_pdev_id(wlan_vdev_get_pdev(vdev));
            peer = wlan_objmgr_get_peer_by_mac_n_vdev(psoc, pdev_id, (((&raw mut (bssid_mac))) as *mut u8), macaddr, (((19 as i32)) as u32));
            if (!(!(peer).is_null())) {
                return (((4 as i32)) as u32);
            }
            crypto_params = wlan_crypto_peer_get_comp_params(peer, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
            if (!(!(crypto_priv).is_null())) {
                qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_delkey\0".as_ptr()) as *const u8));
                ret = (((4 as i32)) as u32);
                break '__lbl_ret_rel_ref;
            }
        }
        if ((((key_idx) as i32)) >= ((4 as i32))) {
            igtk_idx = ((((((key_idx) as i32)).wrapping_sub((4 as i32)))) as u8);
            bigtk_idx = ((((((igtk_idx) as i32)).wrapping_sub((2 as i32)))) as u8);
            if (((!(is_igtk(((key_idx) as u16))))) && ((!(is_bigtk(((key_idx) as u16)))))) {
                qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: igtk/bigtk key invalid keyid %d\0".as_ptr()) as *const u8), ((b"wlan_crypto_delkey\0".as_ptr()) as *const u8), ((key_idx) as i32));
                ret = (((4 as i32)) as u32);
                break '__lbl_ret_rel_ref;
            }
            if is_igtk(((key_idx) as u16)) {
                key = (*((((&raw mut ((*(crypto_priv)).crypto_key).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((igtk_idx) as isize));
                (*((((&raw mut ((*(crypto_priv)).crypto_key).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((igtk_idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
            } else {
                key = (*((((&raw mut ((*(crypto_priv)).crypto_key).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((bigtk_idx) as isize));
                (*((((&raw mut ((*(crypto_priv)).crypto_key).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((bigtk_idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
            }
            if !(key).is_null() {
                (*(key)).valid = ((0 as i32)) != 0;
            }
        } else {
            key = (*((((&raw mut ((*(crypto_priv)).crypto_key).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((key_idx) as isize));
            (*((((&raw mut ((*(crypto_priv)).crypto_key).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((key_idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
        }
        if (!(!(key).is_null())) {
            ret = (((4 as i32)) as u32);
            break '__lbl_ret_rel_ref;
        }
        if (*(key)).valid {
            cipher_table = (((*(key)).cipher_table) as *mut wlan_crypto_cipher);
            qdf_mem_zero((((((&raw mut (*(key)).keyval)) as *mut u8)) as *mut core::ffi::c_void), (((48u64)) as u32));
            tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
            if (!(!(tx_ops).is_null())) {
                qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_delkey\0".as_ptr()) as *const u8));
                ret = (((4 as i32)) as u32);
                break '__lbl_ret_rel_ref;
            }
            if (((!((((*(cipher_table)).cipher) == ((((14 as i32)) as u32)))))) && ((((*(tx_ops)).crypto_tx_ops).delkey).is_some())) {
                ((((*(tx_ops)).crypto_tx_ops).delkey).unwrap_unchecked())(vdev, key, macaddr, (*(cipher_table)).cipher);
            } else {
                if (((*(cipher_table)).cipher) == ((((14 as i32)) as u32))) {
                    if !((*(key)).private).is_null() {
                        __qdf_mem_free((*(key)).private);
                    }
                }
            }
        }
        qdf_mem_zero(((key) as *mut core::ffi::c_void), (((432u64)) as u32));
        __qdf_mem_free(((key) as *mut core::ffi::c_void));
        key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    } // label: ret_rel_ref
    if !(peer).is_null() {
        wlan_objmgr_peer_release_ref(peer, (((19 as i32)) as u32));
    }
    return ret;
    0 as u32
}

// source line 1476
unsafe extern "C" fn wlan_crypto_set_default_key(mut vdev: *mut wlan_objmgr_vdev, mut key_idx: u8, mut macaddr: *mut u8) -> u32 {
    return (0 as u32);
}

// source line 1507
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_default_key(mut vdev: *mut wlan_objmgr_vdev, mut macaddr: *mut u8, mut key_idx: u8, mut unicast: bool) -> u32 {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut bssid_mac: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    if (((((!(!(vdev).is_null()))) || ((!(!(macaddr).is_null()))))) || (((((key_idx) as i32)) >= ((4 as i32))))) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid param vdev %pK macaddr %pK keyidx %d\0".as_ptr()) as *const u8), ((b"wlan_crypto_default_key\0".as_ptr()) as *const u8), vdev, macaddr, ((key_idx) as i32));
        return (((4 as i32)) as u32);
    }
    wlan_vdev_obj_lock(vdev);
    qdf_mem_copy((((((&raw mut (bssid_mac))) as *mut u8)) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        wlan_vdev_obj_unlock(vdev);
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_default_key\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wlan_vdev_obj_unlock(vdev);
    if qdf_is_macaddr_broadcast(((((macaddr) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        crypto_params = wlan_crypto_vdev_get_comp_params(vdev, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
        if (!(!(crypto_priv).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_default_key\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        key = (*((((&raw mut ((*(crypto_priv)).crypto_key).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((key_idx) as isize));
        if (!(!(key).is_null())) {
            return (((4 as i32)) as u32);
        }
    } else {
        let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
        let mut pdev_id: u8 = wlan_objmgr_pdev_get_pdev_id(wlan_vdev_get_pdev(vdev));
        peer = wlan_objmgr_get_peer_by_mac_n_vdev(psoc, pdev_id, (((&raw mut (bssid_mac))) as *mut u8), macaddr, (((19 as i32)) as u32));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_default_key\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        crypto_params = wlan_crypto_peer_get_comp_params(peer, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
        wlan_objmgr_peer_release_ref(peer, (((19 as i32)) as u32));
        if (!(!(crypto_priv).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_default_key\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        key = (*((((&raw mut ((*(crypto_priv)).crypto_key).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((key_idx) as isize));
        if (!(!(key).is_null())) {
            return (((4 as i32)) as u32);
        }
    }
    if (!((*(key)).valid)) {
        return (((4 as i32)) as u32);
    }
    if ((wlan_crypto_set_default_key(vdev, key_idx, macaddr)) != ((0 as u32))) {
        return (((4 as i32)) as u32);
    }
    ((*(crypto_priv)).crypto_key).def_tx_keyid = key_idx;
    return (0 as u32);
}

// source line 1585
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_encap(mut vdev: *mut wlan_objmgr_vdev, mut wbuf: *mut sk_buff, mut mac_addr: *mut u8, mut encapdone: u8) -> u32 {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut priv_key: *mut wlan_crypto_keys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_keys);
    let mut status: u32 = 0 as u32;
    let mut cipher_table: *mut wlan_crypto_cipher = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_cipher);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut bssid_mac: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut pdev_id: u8 = 0 as u8;
    let mut hdrlen: u8 = 0 as u8;
    let mut opmode: u32 = 0 as u32;
    '__lbl_err: {
        priv_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_keys);
        opmode = wlan_vdev_mlme_get_opmode(vdev);
        wlan_vdev_obj_lock(vdev);
        qdf_mem_copy((((((&raw mut (bssid_mac))) as *mut u8)) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            wlan_vdev_obj_unlock(vdev);
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_encap\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        wlan_vdev_obj_unlock(vdev);
        pdev_id = wlan_objmgr_pdev_get_pdev_id(wlan_vdev_get_pdev(vdev));
        peer = wlan_objmgr_get_peer(psoc, pdev_id, ((mac_addr) as *const u8), (((19 as i32)) as u32));
        if (((((!(wlan_crypto_is_data_protected(((qdf_nbuf_data(wbuf)) as *const core::ffi::c_void))))) && (!(peer).is_null()))) && ((!((wlan_crypto_get_peer_fils_aead(peer)) != 0)))) {
            wlan_objmgr_peer_release_ref(peer, (((19 as i32)) as u32));
            return (((4 as i32)) as u32);
        }
        if !(peer).is_null() {
            wlan_objmgr_peer_release_ref(peer, (((19 as i32)) as u32));
        }
        peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
        if qdf_is_macaddr_group(((mac_addr) as *mut qdf_mac_addr)) {
            crypto_params = wlan_crypto_vdev_get_comp_params(vdev, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
            if (!(!(crypto_priv).is_null())) {
                qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_encap\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            priv_key = (((&raw mut (*(crypto_priv)).crypto_key)) as *mut wlan_crypto_keys);
            key = (*((((&raw mut (*(priv_key)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset(((*(priv_key)).def_tx_keyid) as isize));
            if (!(!(key).is_null())) {
                return (((4 as i32)) as u32);
            }
        } else {
            peer = wlan_objmgr_get_peer_by_mac_n_vdev(psoc, pdev_id, (((&raw mut (bssid_mac))) as *mut u8), mac_addr, (((19 as i32)) as u32));
            if (!(!(peer).is_null())) {
                qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_encap\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            crypto_params = wlan_crypto_peer_get_comp_params(peer, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
            if (!(!(crypto_priv).is_null())) {
                qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_encap\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_err;
            }
            priv_key = (((&raw mut (*(crypto_priv)).crypto_key)) as *mut wlan_crypto_keys);
            key = (*((((&raw mut (*(priv_key)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset(((*(priv_key)).def_tx_keyid) as isize));
            if (!(!(key).is_null())) {
                qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Key is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_encap\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_err;
            }
        }
        if ((opmode) == ((((6 as i32)) as u32))) {
            hdrlen = ieee80211_hdrsize(((qdf_nbuf_data(wbuf)) as *const core::ffi::c_void));
        } else {
            hdrlen = ieee80211_hdrspace(wlan_vdev_get_pdev(vdev), ((qdf_nbuf_data(wbuf)) as *const core::ffi::c_void));
        }
        if (((!((*(key)).valid))) || ((!(!((*(key)).cipher_table).is_null())))) {
            status = (((4 as i32)) as u32);
            break '__lbl_err;
        }
        cipher_table = (((*(key)).cipher_table) as *mut wlan_crypto_cipher);
        status = (((*(cipher_table)).encap).unwrap_unchecked())(key, wbuf, encapdone, hdrlen);
    } // label: err
    if !(peer).is_null() {
        wlan_objmgr_peer_release_ref(peer, (((19 as i32)) as u32));
    }
    return status;
    0 as u32
}

// source line 1694
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_decap(mut vdev: *mut wlan_objmgr_vdev, mut wbuf: *mut sk_buff, mut mac_addr: *mut u8, mut tid: u8) -> u32 {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut status: u32 = 0 as u32;
    let mut cipher_table: *mut wlan_crypto_cipher = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_cipher);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut bssid_mac: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut keyid: u8 = 0 as u8;
    let mut pdev_id: u8 = 0 as u8;
    let mut hdrlen: u8 = 0 as u8;
    let mut opmode: u32 = 0 as u32;
    '__lbl_err: {
        opmode = wlan_vdev_mlme_get_opmode(vdev);
        wlan_vdev_obj_lock(vdev);
        qdf_mem_copy((((((&raw mut (bssid_mac))) as *mut u8)) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            wlan_vdev_obj_unlock(vdev);
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_decap\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        wlan_vdev_obj_unlock(vdev);
        if ((opmode) == ((((6 as i32)) as u32))) {
            hdrlen = ieee80211_hdrsize(((qdf_nbuf_data(wbuf)) as *const core::ffi::c_void));
        } else {
            hdrlen = ieee80211_hdrspace(wlan_vdev_get_pdev(vdev), ((qdf_nbuf_data(wbuf)) as *const core::ffi::c_void));
        }
        keyid = ((wlan_crypto_get_keyid(qdf_nbuf_data(wbuf), ((hdrlen) as i32))) as u8);
        if ((((keyid) as i32)) >= ((4 as i32))) {
            return (((4 as i32)) as u32);
        }
        pdev_id = wlan_objmgr_pdev_get_pdev_id(wlan_vdev_get_pdev(vdev));
        peer = wlan_objmgr_get_peer(psoc, pdev_id, ((mac_addr) as *const u8), (((19 as i32)) as u32));
        if (((((!(wlan_crypto_is_data_protected(((qdf_nbuf_data(wbuf)) as *const core::ffi::c_void))))) && (!(peer).is_null()))) && ((!((wlan_crypto_get_peer_fils_aead(peer)) != 0)))) {
            wlan_objmgr_peer_release_ref(peer, (((19 as i32)) as u32));
            return (((4 as i32)) as u32);
        }
        if !(peer).is_null() {
            wlan_objmgr_peer_release_ref(peer, (((19 as i32)) as u32));
        }
        peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
        if qdf_is_macaddr_group(((mac_addr) as *mut qdf_mac_addr)) {
            crypto_params = wlan_crypto_vdev_get_comp_params(vdev, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
            if (!(!(crypto_priv).is_null())) {
                qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_decap\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            key = (*((((&raw mut ((*(crypto_priv)).crypto_key).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((keyid) as isize));
            if (!(!(key).is_null())) {
                return (((4 as i32)) as u32);
            }
        } else {
            peer = wlan_objmgr_get_peer_by_mac_n_vdev(psoc, pdev_id, (((&raw mut (bssid_mac))) as *mut u8), mac_addr, (((19 as i32)) as u32));
            if (!(!(peer).is_null())) {
                qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_decap\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            crypto_params = wlan_crypto_peer_get_comp_params(peer, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
            if (!(!(crypto_priv).is_null())) {
                qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_decap\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_err;
            }
            key = (*((((&raw mut ((*(crypto_priv)).crypto_key).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((keyid) as isize));
            if (!(!(key).is_null())) {
                qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Key is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_decap\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_err;
            }
        }
        if (((!((*(key)).valid))) || ((!(!((*(key)).cipher_table).is_null())))) {
            status = (((4 as i32)) as u32);
            break '__lbl_err;
        }
        cipher_table = (((*(key)).cipher_table) as *mut wlan_crypto_cipher);
        status = (((*(cipher_table)).decap).unwrap_unchecked())(key, wbuf, tid, hdrlen);
    } // label: err
    if !(peer).is_null() {
        wlan_objmgr_peer_release_ref(peer, (((19 as i32)) as u32));
    }
    return status;
    0 as u32
}

// source line 1803
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_enmic(mut vdev: *mut wlan_objmgr_vdev, mut wbuf: *mut sk_buff, mut mac_addr: *mut u8, mut encapdone: u8) -> u32 {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut priv_key: *mut wlan_crypto_keys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_keys);
    let mut status: u32 = 0 as u32;
    let mut cipher_table: *mut wlan_crypto_cipher = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_cipher);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut bssid_mac: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut hdrlen: u8 = 0 as u8;
    let mut opmode: u32 = wlan_vdev_mlme_get_opmode(vdev);
    wlan_vdev_obj_lock(vdev);
    qdf_mem_copy((((((&raw mut (bssid_mac))) as *mut u8)) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        wlan_vdev_obj_unlock(vdev);
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_enmic\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wlan_vdev_obj_unlock(vdev);
    if qdf_is_macaddr_broadcast(((((mac_addr) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        crypto_params = wlan_crypto_vdev_get_comp_params(vdev, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
        if (!(!(crypto_priv).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_enmic\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        priv_key = (((&raw mut (*(crypto_priv)).crypto_key)) as *mut wlan_crypto_keys);
        key = (*((((&raw mut (*(priv_key)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((((*(crypto_priv)).crypto_key).def_tx_keyid) as isize));
        if (!(!(key).is_null())) {
            return (((4 as i32)) as u32);
        }
    } else {
        let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
        let mut pdev_id: u8 = wlan_objmgr_pdev_get_pdev_id(wlan_vdev_get_pdev(vdev));
        peer = wlan_objmgr_get_peer_by_mac_n_vdev(psoc, pdev_id, (((&raw mut (bssid_mac))) as *mut u8), mac_addr, (((19 as i32)) as u32));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_enmic\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        crypto_params = wlan_crypto_peer_get_comp_params(peer, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
        wlan_objmgr_peer_release_ref(peer, (((19 as i32)) as u32));
        if (!(!(crypto_priv).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_enmic\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        priv_key = (((&raw mut (*(crypto_priv)).crypto_key)) as *mut wlan_crypto_keys);
        key = (*((((&raw mut (*(priv_key)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((((*(crypto_priv)).crypto_key).def_tx_keyid) as isize));
        if (!(!(key).is_null())) {
            return (((4 as i32)) as u32);
        }
    }
    if ((opmode) == ((((6 as i32)) as u32))) {
        hdrlen = ieee80211_hdrsize(((qdf_nbuf_data(wbuf)) as *const core::ffi::c_void));
    } else {
        hdrlen = ieee80211_hdrspace(wlan_vdev_get_pdev(vdev), ((qdf_nbuf_data(wbuf)) as *const core::ffi::c_void));
    }
    cipher_table = (((*(key)).cipher_table) as *mut wlan_crypto_cipher);
    status = (((*(cipher_table)).enmic).unwrap_unchecked())(key, wbuf, encapdone, hdrlen);
    return status;
}

// source line 1889
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_demic(mut vdev: *mut wlan_objmgr_vdev, mut wbuf: *mut sk_buff, mut mac_addr: *mut u8, mut tid: u8, mut keyid: u8) -> u32 {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut status: u32 = 0 as u32;
    let mut cipher_table: *mut wlan_crypto_cipher = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_cipher);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut bssid_mac: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut hdrlen: u8 = 0 as u8;
    let mut opmode: u32 = wlan_vdev_mlme_get_opmode(vdev);
    if ((opmode) == ((((6 as i32)) as u32))) {
        hdrlen = ieee80211_hdrsize(((qdf_nbuf_data(wbuf)) as *const core::ffi::c_void));
    } else {
        hdrlen = ieee80211_hdrspace(wlan_vdev_get_pdev(vdev), ((qdf_nbuf_data(wbuf)) as *const core::ffi::c_void));
    }
    wlan_vdev_obj_lock(vdev);
    qdf_mem_copy((((((&raw mut (bssid_mac))) as *mut u8)) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        wlan_vdev_obj_unlock(vdev);
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_demic\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wlan_vdev_obj_unlock(vdev);
    if qdf_is_macaddr_broadcast(((((mac_addr) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        crypto_params = wlan_crypto_vdev_get_comp_params(vdev, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
        if (!(!(crypto_priv).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_demic\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        key = (*((((&raw mut ((*(crypto_priv)).crypto_key).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((keyid) as isize));
        if (!(!(key).is_null())) {
            return (((4 as i32)) as u32);
        }
    } else {
        let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
        let mut pdev_id: u8 = wlan_objmgr_pdev_get_pdev_id(wlan_vdev_get_pdev(vdev));
        peer = wlan_objmgr_get_peer_by_mac_n_vdev(psoc, pdev_id, (((&raw mut (bssid_mac))) as *mut u8), mac_addr, (((19 as i32)) as u32));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_demic\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        crypto_params = wlan_crypto_peer_get_comp_params(peer, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
        wlan_objmgr_peer_release_ref(peer, (((19 as i32)) as u32));
        if (!(!(crypto_priv).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_demic\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        key = (*((((&raw mut ((*(crypto_priv)).crypto_key).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((keyid) as isize));
        if (!(!(key).is_null())) {
            return (((4 as i32)) as u32);
        }
    }
    cipher_table = (((*(key)).cipher_table) as *mut wlan_crypto_cipher);
    status = (((*(cipher_table)).demic).unwrap_unchecked())(key, wbuf, tid, hdrlen);
    return status;
}

// source line 1970
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_vdev_is_pmf_enabled(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut vdev_crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    if (!(!(vdev).is_null())) {
        return ((0 as i32)) != 0;
    }
    vdev_crypto_params = wlan_crypto_vdev_get_comp_params(vdev, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_vdev_is_pmf_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((((((((*(vdev_crypto_params)).rsn_caps) as i32)) & ((128 as i32)))) != 0) || (((((((*(vdev_crypto_params)).rsn_caps) as i32)) & ((64 as i32)))) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1995
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_vdev_is_pmf_required(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut vdev_crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    if (!(!(vdev).is_null())) {
        return ((0 as i32)) != 0;
    }
    vdev_crypto_params = wlan_crypto_vdev_get_comp_params(vdev, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_vdev_is_pmf_required\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((((((*(vdev_crypto_params)).rsn_caps) as i32)) & ((64 as i32)))) != 0 {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2016
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_is_pmf_enabled(mut vdev: *mut wlan_objmgr_vdev, mut peer: *mut wlan_objmgr_peer) -> bool {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut vdev_crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut peer_crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    if (((!(!(vdev).is_null()))) || ((!(!(peer).is_null())))) {
        return ((0 as i32)) != 0;
    }
    vdev_crypto_params = wlan_crypto_vdev_get_comp_params(vdev, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_is_pmf_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    peer_crypto_params = wlan_crypto_peer_get_comp_params(peer, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_is_pmf_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((((((((((*(vdev_crypto_params)).rsn_caps) as i32)) & ((128 as i32)))) != 0) && (((((((*(peer_crypto_params)).rsn_caps) as i32)) & ((128 as i32)))) != 0))) || (((((((*(vdev_crypto_params)).rsn_caps) as i32)) & ((64 as i32)))) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2050
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_is_key_valid(mut vdev: *mut wlan_objmgr_vdev, mut peer: *mut wlan_objmgr_peer, mut keyidx: u16) -> bool {
    let mut key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    if (((!(!(vdev).is_null()))) && ((!(!(peer).is_null())))) {
        return ((0 as i32)) != 0;
    }
    if !(peer).is_null() {
        key = wlan_crypto_peer_getkey(peer, keyidx);
    } else {
        if !(vdev).is_null() {
            key = wlan_crypto_vdev_getkey(vdev, keyidx);
        }
    }
    if ((!(key).is_null()) && (((((*(key)).valid) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2070
unsafe extern "C" fn wlan_crypto_gmac_pn_swap(mut a: *mut u8, mut b: *mut u8) {
    (*(a).wrapping_offset(((0 as i32)) as isize)) = (*(b).wrapping_offset(((5 as i32)) as isize));
    (*(a).wrapping_offset(((1 as i32)) as isize)) = (*(b).wrapping_offset(((4 as i32)) as isize));
    (*(a).wrapping_offset(((2 as i32)) as isize)) = (*(b).wrapping_offset(((3 as i32)) as isize));
    (*(a).wrapping_offset(((3 as i32)) as isize)) = (*(b).wrapping_offset(((2 as i32)) as isize));
    (*(a).wrapping_offset(((4 as i32)) as isize)) = (*(b).wrapping_offset(((1 as i32)) as isize));
    (*(a).wrapping_offset(((5 as i32)) as isize)) = (*(b).wrapping_offset(((0 as i32)) as isize));
}

// source line 2086
unsafe extern "C" fn is_mlo_adv_enable() -> bool {
    return ((1 as i32)) != 0;
}

// source line 2104
#[inline(always)]
unsafe extern "C" fn wlan_crypto_is_store_in_psoc(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return ((((((wlan_vdev_mlme_get_opmode(vdev)) == ((0 as u32)))) || (((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32)))))) && ((((((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0) && ((((is_mlo_adv_enable()) as i32)) != 0))) || ((((wlan_crypto_vdev_is_pmf_enabled(vdev)) as i32)) != 0))));
}

// source line 2121
unsafe extern "C" fn wlan_crypto_get_wlan_crypto_keys(mut vdev: *mut wlan_objmgr_vdev) -> *mut wlan_crypto_keys {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut crypto_keys: *mut wlan_crypto_keys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_keys);
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_psoc_obj: *mut crypto_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_psoc_priv_obj);
    let mut link_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut key_entry: *mut wlan_crypto_key_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry);
    let mut link_id: u8 = 0 as u8;
    if wlan_crypto_is_store_in_psoc(vdev) {
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_get_wlan_crypto_keys\0".as_ptr()) as *const u8));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_keys);
        }
        crypto_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((14 as i32)) as u32))) as *mut crypto_psoc_priv_obj);
        if (!(!(crypto_psoc_obj).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_psoc_obj NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_get_wlan_crypto_keys\0".as_ptr()) as *const u8));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_keys);
        }
        link_id = wlan_vdev_get_link_id(vdev);
        link_addr = ((wlan_vdev_mlme_get_linkaddr(vdev)) as *mut qdf_mac_addr);
        if (!(!(link_addr).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link_addr NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_get_wlan_crypto_keys\0".as_ptr()) as *const u8));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_keys);
        }
        key_entry = crypto_hash_find_by_linkid_and_macaddr(crypto_psoc_obj, link_id, ((link_addr) as *mut u8));
        if !(key_entry).is_null() {
            crypto_keys = (((&raw mut (*(key_entry)).keys)) as *mut wlan_crypto_keys);
        }
    } else {
        crypto_priv = ((wlan_get_vdev_crypto_obj(vdev)) as *mut wlan_crypto_comp_priv);
        if (!(!(crypto_priv).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_get_wlan_crypto_keys\0".as_ptr()) as *const u8));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_keys);
        }
        crypto_keys = (((&raw mut (*(crypto_priv)).crypto_key)) as *mut wlan_crypto_keys);
    }
    return crypto_keys;
}

// source line 2175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_add_mmie(mut vdev: *mut wlan_objmgr_vdev, mut bfrm: *mut u8, mut len: u32) -> *mut u8 {
    let mut key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut mmie: *mut wlan_crypto_mmie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_mmie);
    let mut pn: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut aad: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut efrm: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut nonce: [u8; 12] = core::mem::zeroed::<[u8; 12]>();
    let mut hdr: *mut wlan_frame_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_frame_hdr);
    let mut i: u32 = 0 as u32;
    let mut hdrlen: u32 = 0 as u32;
    let mut mic_len: u32 = 0 as u32;
    let mut aad_len: u32 = 0 as u32;
    let mut mic: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut crypto_keys: *mut wlan_crypto_keys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_keys);
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    if (!(!(bfrm).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: frame is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_add_mmie\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    crypto_keys = wlan_crypto_get_wlan_crypto_keys(vdev);
    if (!(!(crypto_keys).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_keys NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_add_mmie\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if (((((*(crypto_keys)).def_igtk_tx_keyid) as i32)) >= ((2 as i32))) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: igtk key invalid keyid %d\0".as_ptr()) as *const u8), ((b"wlan_crypto_add_mmie\0".as_ptr()) as *const u8), (((*(crypto_keys)).def_igtk_tx_keyid) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    key = (*((((&raw mut (*(crypto_keys)).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset(((*(crypto_keys)).def_igtk_tx_keyid) as isize));
    if (!(!(key).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No igtk key present\0".as_ptr()) as *const u8), ((b"wlan_crypto_add_mmie\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    mic_len = (((if (((*(crypto_keys)).igtk_key_type) == ((((6 as i32)) as u32))) { (8 as i32) } else { (16 as i32) })) as u32);
    efrm = (bfrm).wrapping_offset((len) as isize);
    aad_len = (((20 as i32)) as u32);
    hdrlen = (((24u64)) as u32);
    { let __old = len; let __nv = __old.wrapping_add((((26u64)) as u32)); len = __nv; __nv };
    mmie = ((efrm) as *mut wlan_crypto_mmie);
    qdf_mem_zero(((((mmie) as *mut u8)) as *mut core::ffi::c_void), (((26u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(mmie)).element_id)) as *mut u8, (((76 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(mmie)).length)) as *mut u8, (((24 as u64)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(mmie)).key_id)) as *mut u16, (*(key)).keyix);
    mic_len = (((if (((*(crypto_keys)).igtk_key_type) == ((((6 as i32)) as u32))) { (8 as i32) } else { (16 as i32) })) as u32);
    if ((mic_len) == ((((8 as i32)) as u32))) {
        { let __up = ((&raw mut (*(mmie)).length)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = __old.wrapping_sub((((8 as i32)) as u8)); core::ptr::write_unaligned(__up, __nv); __nv };
        { let __old = len; let __nv = __old.wrapping_sub((((8 as i32)) as u32)); len = __nv; __nv };
    }
    pn = (((((&raw mut (*(key)).keytsc)) as *mut u64)) as *mut u8);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= ((((5 as i32)) as u32)))) { break '__kf_loop_1; }
            { let __lp = (((pn).wrapping_offset((i) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if ((*(pn).wrapping_offset((i) as isize))) != 0 {
                break '__kf_loop_1;
            }
        }
    }
    qdf_mem_copy((((((&raw mut (*(mmie)).sequence_number)) as *mut u8)) as *mut core::ffi::c_void), ((pn) as *const core::ffi::c_void), (((6 as i32)) as u32));
    hdr = ((bfrm) as *mut wlan_frame_hdr);
    buf = ((__qdf_mem_malloc(((((((len).wrapping_sub(hdrlen))).wrapping_add((((20 as i32)) as u32)))) as u64), ((b"wlan_crypto_add_mmie\0".as_ptr()) as *const u8), (((2244 as i32)) as u32))) as *mut u8);
    if (!(!(buf).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    qdf_mem_zero(((buf) as *mut core::ffi::c_void), ((((len).wrapping_sub(hdrlen))).wrapping_add((((20 as i32)) as u32))));
    aad = buf;
    (*(aad).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(hdr)).i_fc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
    (*(aad).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(hdr)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((!((56 as i32)))))) as u8);
    qdf_mem_copy((((aad).wrapping_offset(((2 as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (*(hdr)).i_addr1)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_mem_copy((((aad).wrapping_offset(((8 as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (*(hdr)).i_addr2)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_mem_copy((((aad).wrapping_offset(((14 as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (*(hdr)).i_addr3)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_mem_zero((((((&raw mut (mic))) as *mut u8)) as *mut core::ffi::c_void), (((16 as i32)) as u32));
    qdf_mem_copy((((buf).wrapping_offset((aad_len) as isize)) as *mut core::ffi::c_void), (((bfrm).wrapping_offset((hdrlen) as isize)) as *const core::ffi::c_void), ((len).wrapping_sub(hdrlen)));
    if (((*(crypto_keys)).igtk_key_type) == ((((6 as i32)) as u32))) {
        ret = omac1_aes_128((((((&raw mut (*(key)).keyval)) as *mut u8)) as *const u8), ((buf) as *const u8), ((((((len).wrapping_add(aad_len))).wrapping_sub(hdrlen))) as u64), (((&raw mut (mic))) as *mut u8));
        qdf_mem_copy((((((&raw mut (*(mmie)).mic)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (mic))) as *mut u8)) as *const core::ffi::c_void), (((8 as i32)) as u32));
    } else {
        if (((*(crypto_keys)).igtk_key_type) == ((((8 as i32)) as u32))) {
            ret = omac1_aes_256((((((&raw mut (*(key)).keyval)) as *mut u8)) as *const u8), ((buf) as *const u8), ((((((len).wrapping_add(aad_len))).wrapping_sub(hdrlen))) as u64), (((&raw mut (*(mmie)).mic)) as *mut u8));
        } else {
            if (((((*(crypto_keys)).igtk_key_type) == ((((11 as i32)) as u32)))) || ((((*(crypto_keys)).igtk_key_type) == ((((12 as i32)) as u32))))) {
                qdf_mem_copy((((((&raw mut (nonce))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(hdr)).i_addr2)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                wlan_crypto_gmac_pn_swap(((((&raw mut (nonce))) as *mut u8)).wrapping_offset(((6 as i32)) as isize), pn);
                ret = wlan_crypto_aes_gmac((((((&raw mut (*(key)).keyval)) as *mut u8)) as *const u8), (((*(key)).keylen) as u64), (((&raw mut (nonce))) as *mut u8), (12u64), ((buf) as *const u8), ((((((len).wrapping_add(aad_len))).wrapping_sub(hdrlen))) as u64), (((&raw mut (*(mmie)).mic)) as *mut u8));
            }
        }
    }
    __qdf_mem_free(((buf) as *mut core::ffi::c_void));
    if ((ret) < ((0 as i32))) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: add mmie failed\0".as_ptr()) as *const u8), ((b"wlan_crypto_add_mmie\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    return (bfrm).wrapping_offset((len) as isize);
}

// source line 2300
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_is_mmie_valid(mut vdev: *mut wlan_objmgr_vdev, mut frm: *mut u8, mut efrm: *mut u8) -> bool {
    let mut mmie: *mut wlan_crypto_mmie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_mmie);
    let mut ipn: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut aad: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut mic: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut nonce: [u8; 12] = core::mem::zeroed::<[u8; 12]>();
    let mut key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut crypto_keys: *mut wlan_crypto_keys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_keys);
    let mut hdr: *mut wlan_frame_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_frame_hdr);
    let mut mic_len: u16 = 0 as u16;
    let mut hdrlen: u16 = 0 as u16;
    let mut len: u16 = 0 as u16;
    let mut aad_len: u8 = (((20 as i32)) as u8);
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    if (((((((!(!(frm).is_null()))) || ((!(!(efrm).is_null()))))) || (((efrm) < (frm))))) || (((((((((((efrm) as usize as isize).wrapping_sub((frm) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)) < ((24u64))))) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid params\0".as_ptr()) as *const u8), ((b"wlan_crypto_is_mmie_valid\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    len = ((((((((efrm) as usize as isize).wrapping_sub((frm) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u16);
    crypto_keys = wlan_crypto_get_wlan_crypto_keys(vdev);
    if (!(!(crypto_keys).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_keys NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_is_mmie_valid\0".as_ptr()) as *const u8));
        return !((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)).is_null();
    }
    mic_len = (((if (((*(crypto_keys)).igtk_key_type) == ((((6 as i32)) as u32))) { (8 as i32) } else { (16 as i32) })) as u16);
    hdrlen = (((24u64)) as u16);
    if ((((mic_len) as i32)) == ((8 as i32))) {
        mmie = ((((efrm).wrapping_offset((((26u64)) as isize).wrapping_neg())).wrapping_offset(((8 as i32)) as isize)) as *mut wlan_crypto_mmie);
    } else {
        mmie = (((efrm).wrapping_offset((((26u64)) as isize).wrapping_neg())) as *mut wlan_crypto_mmie);
    }
    if (((!(!(mmie).is_null()))) || (((((core::ptr::read_unaligned(((&raw mut (*(mmie)).element_id)) as *const u8)) as i32)) != ((76 as i32))))) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: IE is not MMIE\0".as_ptr()) as *const u8), ((b"wlan_crypto_is_mmie_valid\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((((((core::ptr::read_unaligned(((&raw mut (*(mmie)).key_id)) as *const u16)) as i32)) >= ((6 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(mmie)).key_id)) as *const u16)) as i32)) < ((4 as i32))))) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: keyid not valid\0".as_ptr()) as *const u8), ((b"wlan_crypto_is_mmie_valid\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    key = (*((((&raw mut (*(crypto_keys)).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((((((core::ptr::read_unaligned(((&raw mut (*(mmie)).key_id)) as *const u16)) as i32)).wrapping_sub((4 as i32)))) as isize));
    if (!(!(key).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No igtk key present\0".as_ptr()) as *const u8), ((b"wlan_crypto_is_mmie_valid\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    ipn = (((&raw mut (*(mmie)).sequence_number)) as *mut u8);
    if ((qdf_mem_cmp(((ipn) as *const core::ffi::c_void), (((((&raw mut (*(key)).keyrsc)) as *mut u64)) as *const core::ffi::c_void), (((6 as i32)) as u64))) <= ((0 as i32))) {
        let mut su: *mut u8 = (((((&raw mut (*(key)).keyrsc)) as *mut u64)) as *mut u8);
        let mut end: *mut u8 = (ipn).wrapping_offset(((6 as i32)) as isize);
        let mut peer: *mut wlan_objmgr_peer = wlan_vdev_get_selfpeer(vdev);
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: replay error :\0".as_ptr()) as *const u8), ((b"wlan_crypto_is_mmie_valid\0".as_ptr()) as *const u8));
        '__kf_loop_1: while ((ipn) < (end)) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: expected pn = %x received pn = %x\0".as_ptr()) as *const u8), ((b"wlan_crypto_is_mmie_valid\0".as_ptr()) as *const u8), (((*({ let __old = ipn; let __nv = (__old).wrapping_offset(1); ipn = __nv; __old }))) as i32), (((*({ let __old = su; let __nv = (__old).wrapping_offset(1); su = __nv; __old }))) as i32));
        }
        wlan_cp_stats_vdev_mcast_rx_pnerr(vdev);
        wlan_cp_stats_peer_rx_pnerr(peer);
        return ((0 as i32)) != 0;
    }
    buf = ((__qdf_mem_malloc(((((((((len) as i32)).wrapping_sub(((hdrlen) as i32)))).wrapping_add((20 as i32)))) as u64), ((b"wlan_crypto_is_mmie_valid\0".as_ptr()) as *const u8), (((2372 as i32)) as u32))) as *mut u8);
    if (!(!(buf).is_null())) {
        return ((0 as i32)) != 0;
    }
    aad = buf;
    hdr = ((frm) as *mut wlan_frame_hdr);
    (*(aad).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(hdr)).i_fc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
    (*(aad).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(hdr)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((!((56 as i32)))))) as u8);
    qdf_mem_copy((((aad).wrapping_offset(((2 as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (*(hdr)).i_addr1)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_mem_copy((((aad).wrapping_offset(((8 as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (*(hdr)).i_addr2)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_mem_copy((((aad).wrapping_offset(((14 as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (*(hdr)).i_addr3)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_mem_copy((((buf).wrapping_offset(((20 as i32)) as isize)) as *mut core::ffi::c_void), (((frm).wrapping_offset((((hdrlen) as i32)) as isize)) as *const core::ffi::c_void), ((((((len) as i32)).wrapping_sub(((hdrlen) as i32)))) as u32));
    qdf_mem_zero((((buf).wrapping_offset((((((((((len) as i32)).wrapping_sub(((hdrlen) as i32)))).wrapping_add((20 as i32)))).wrapping_sub(((mic_len) as i32)))) as isize)) as *mut core::ffi::c_void), ((mic_len) as u32));
    mic = ((__qdf_mem_malloc((((16 as i32)) as u64), ((b"wlan_crypto_is_mmie_valid\0".as_ptr()) as *const u8), (((2399 as i32)) as u32))) as *mut u8);
    if (!(!(mic).is_null())) {
        __qdf_mem_free(((buf) as *mut core::ffi::c_void));
        return ((0 as i32)) != 0;
    }
    if (((*(crypto_keys)).igtk_key_type) == ((((6 as i32)) as u32))) {
        ret = omac1_aes_128((((((&raw mut (*(key)).keyval)) as *mut u8)) as *const u8), ((buf) as *const u8), ((((((((len) as i32)).wrapping_sub(((hdrlen) as i32)))).wrapping_add(((aad_len) as i32)))) as u64), mic);
    } else {
        if (((*(crypto_keys)).igtk_key_type) == ((((8 as i32)) as u32))) {
            ret = omac1_aes_256((((((&raw mut (*(key)).keyval)) as *mut u8)) as *const u8), ((buf) as *const u8), ((((((((len) as i32)).wrapping_add(((aad_len) as i32)))).wrapping_sub(((hdrlen) as i32)))) as u64), mic);
        } else {
            if (((((*(crypto_keys)).igtk_key_type) == ((((11 as i32)) as u32)))) || ((((*(crypto_keys)).igtk_key_type) == ((((12 as i32)) as u32))))) {
                qdf_mem_copy((((((&raw mut (nonce))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(hdr)).i_addr2)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                wlan_crypto_gmac_pn_swap(((((&raw mut (nonce))) as *mut u8)).wrapping_offset(((6 as i32)) as isize), ipn);
                ret = wlan_crypto_aes_gmac((((((&raw mut (*(key)).keyval)) as *mut u8)) as *const u8), (((*(key)).keylen) as u64), (((&raw mut (nonce))) as *mut u8), (12u64), ((buf) as *const u8), ((((((((len) as i32)).wrapping_add(((aad_len) as i32)))).wrapping_sub(((hdrlen) as i32)))) as u64), mic);
            }
        }
    }
    __qdf_mem_free(((buf) as *mut core::ffi::c_void));
    if ((ret) < ((0 as i32))) {
        __qdf_mem_free(((mic) as *mut core::ffi::c_void));
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: generate mmie failed\0".as_ptr()) as *const u8), ((b"wlan_crypto_is_mmie_valid\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((qdf_mem_cmp(((mic) as *const core::ffi::c_void), (((((&raw mut (*(mmie)).mic)) as *mut u8)) as *const core::ffi::c_void), ((mic_len) as u64))) != ((0 as i32))) {
        __qdf_mem_free(((mic) as *mut core::ffi::c_void));
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mmie mismatch\0".as_ptr()) as *const u8), ((b"wlan_crypto_is_mmie_valid\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    __qdf_mem_free(((mic) as *mut core::ffi::c_void));
    qdf_mem_copy((((((&raw mut (*(key)).keyrsc)) as *mut u64)) as *mut core::ffi::c_void), ((ipn) as *const core::ffi::c_void), (((6 as i32)) as u32));
    __qdf_trace_noop((((28 as i32)) as u32), ((b"mmie matched\0".as_ptr()) as *const u8));
    return ((1 as i32)) != 0;
}

// source line 2446
unsafe extern "C" fn wlan_crypto_wpa_cipher_to_suite(mut cipher: u32) -> i32 {
    let mut status: i32 = ((1 as i32)).wrapping_neg();
    match ((cipher) as i128) {
        1 => '__kf_sw_1: {
            return (49434624 as i32);
        },
        3 => '__kf_sw_1: {
            return (82989056 as i32);
        },
        17 => '__kf_sw_1: {
            return (15880192 as i32);
        },
        _ => {}
    }
    return status;
}

// source line 2462
unsafe extern "C" fn wlan_crypto_rsn_cipher_to_suite(mut cipher: u32) -> i32 {
    let mut status: i32 = ((1 as i32)).wrapping_neg();
    match ((cipher) as i128) {
        1 => '__kf_sw_1: {
            return (44830464 as i32);
        },
        3 => '__kf_sw_1: {
            return (78384896 as i32);
        },
        7 => '__kf_sw_1: {
            return (179048192 as i32);
        },
        9 => '__kf_sw_1: {
            return (145493760 as i32);
        },
        10 => '__kf_sw_1: {
            return (162270976 as i32);
        },
        6 => '__kf_sw_1: {
            return (111939328 as i32);
        },
        8 => '__kf_sw_1: {
            return (229379840 as i32);
        },
        11 => '__kf_sw_1: {
            return (195825408 as i32);
        },
        12 => '__kf_sw_1: {
            return (212602624 as i32);
        },
        17 => '__kf_sw_1: {
            return (11276032 as i32);
        },
        _ => {}
    }
    return status;
}

// source line 2497
unsafe extern "C" fn wlan_crypto_rsn_keymgmt_to_suite(mut keymgmt: u32) -> i32 {
    let mut status: i32 = ((1 as i32)).wrapping_neg();
    match ((keymgmt) as i128) {
        2 => '__kf_sw_1: {
            return (11276032 as i32);
        },
        0 => '__kf_sw_1: {
            return (28053248 as i32);
        },
        1 => '__kf_sw_1: {
            return (44830464 as i32);
        },
        5 => '__kf_sw_1: {
            return (61607680 as i32);
        },
        6 => '__kf_sw_1: {
            return (78384896 as i32);
        },
        7 => '__kf_sw_1: {
            return (95162112 as i32);
        },
        8 => '__kf_sw_1: {
            return (111939328 as i32);
        },
        10 => '__kf_sw_1: {
            return (145493760 as i32);
        },
        11 => '__kf_sw_1: {
            return (162270976 as i32);
        },
        16 => '__kf_sw_1: {
            return (195825408 as i32);
        },
        17 => '__kf_sw_1: {
            return (212602624 as i32);
        },
        14 => '__kf_sw_1: {
            return (9846784 as i32);
        },
        15 => '__kf_sw_1: {
            return (26898256 as i32);
        },
        18 => '__kf_sw_1: {
            return (246157056 as i32);
        },
        19 => '__kf_sw_1: {
            return (262934272 as i32);
        },
        20 => '__kf_sw_1: {
            return (279711488 as i32);
        },
        21 => '__kf_sw_1: {
            return (296488704 as i32);
        },
        22 => '__kf_sw_1: {
            return (313265920 as i32);
        },
        23 => '__kf_sw_1: {
            return (43675472 as i32);
        },
        24 => '__kf_sw_1: {
            return (229379840 as i32);
        },
        27 => '__kf_sw_1: {
            return (413929216 as i32);
        },
        28 => '__kf_sw_1: {
            return (430706432 as i32);
        },
        _ => {}
    }
    return status;
}

// source line 2556
unsafe extern "C" fn wlan_crypto_wpa_keymgmt_to_suite(mut keymgmt: u32) -> i32 {
    let mut status: i32 = ((1 as i32)).wrapping_neg();
    match ((keymgmt) as i128) {
        2 => '__kf_sw_1: {
            return (15880192 as i32);
        },
        0 => '__kf_sw_1: {
            return (32657408 as i32);
        },
        1 => '__kf_sw_1: {
            return (49434624 as i32);
        },
        14 => '__kf_sw_1: {
            return (9846784 as i32);
        },
        _ => {}
    }
    return status;
}

// source line 2579
unsafe extern "C" fn wlan_crypto_wpa_suite_to_cipher(mut sel: *const u8) -> i32 {
    let mut w: u32 = (((((((((((*(sel).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(sel).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*(sel).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(sel).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
    let mut status: i32 = ((1 as i32)).wrapping_neg();
    match ((w) as i128) {
        49434624 => '__kf_sw_1: {
            return (1 as i32);
        },
        82989056 => '__kf_sw_1: {
            return (3 as i32);
        },
        15880192 => '__kf_sw_1: {
            return (17 as i32);
        },
        _ => {}
    }
    return status;
}

// source line 2600
unsafe extern "C" fn wlan_crypto_wpa_suite_to_keymgmt(mut sel: *const u8) -> i32 {
    let mut w: u32 = (((((((((((*(sel).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(sel).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*(sel).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(sel).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
    let mut status: i32 = ((1 as i32)).wrapping_neg();
    match ((w) as i128) {
        32657408 => '__kf_sw_1: {
            return (0 as i32);
        },
        49434624 => '__kf_sw_1: {
            return (1 as i32);
        },
        9846784 => '__kf_sw_1: {
            return (14 as i32);
        },
        15880192 => '__kf_sw_1: {
            return (2 as i32);
        },
        _ => {}
    }
    return status;
}

// source line 2623
unsafe extern "C" fn wlan_crypto_rsn_suite_to_cipher(mut sel: *const u8) -> i32 {
    let mut w: u32 = (((((((((((*(sel).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(sel).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*(sel).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(sel).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
    let mut status: i32 = ((1 as i32)).wrapping_neg();
    match ((w) as i128) {
        44830464 => '__kf_sw_1: {
            return (1 as i32);
        },
        78384896 => '__kf_sw_1: {
            return (3 as i32);
        },
        179048192 => '__kf_sw_1: {
            return (7 as i32);
        },
        145493760 => '__kf_sw_1: {
            return (9 as i32);
        },
        162270976 => '__kf_sw_1: {
            return (10 as i32);
        },
        111939328 => '__kf_sw_1: {
            return (6 as i32);
        },
        229379840 => '__kf_sw_1: {
            return (8 as i32);
        },
        195825408 => '__kf_sw_1: {
            return (11 as i32);
        },
        212602624 => '__kf_sw_1: {
            return (12 as i32);
        },
        11276032 => '__kf_sw_1: {
            return (17 as i32);
        },
        _ => {}
    }
    return status;
}

// source line 2657
unsafe extern "C" fn wlan_crypto_rsn_suite_to_keymgmt(mut sel: *const u8) -> i32 {
    let mut w: u32 = (((((((((((*(sel).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(sel).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*(sel).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(sel).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
    let mut status: i32 = ((1 as i32)).wrapping_neg();
    match ((w) as i128) {
        28053248 => '__kf_sw_1: {
            return (0 as i32);
        },
        44830464 => '__kf_sw_1: {
            return (1 as i32);
        },
        61607680 => '__kf_sw_1: {
            return (5 as i32);
        },
        78384896 => '__kf_sw_1: {
            return (6 as i32);
        },
        95162112 => '__kf_sw_1: {
            return (7 as i32);
        },
        111939328 => '__kf_sw_1: {
            return (8 as i32);
        },
        145493760 => '__kf_sw_1: {
            return (10 as i32);
        },
        162270976 => '__kf_sw_1: {
            return (11 as i32);
        },
        195825408 => '__kf_sw_1: {
            return (16 as i32);
        },
        212602624 => '__kf_sw_1: {
            return (17 as i32);
        },
        9846784 => '__kf_sw_1: {
            return (14 as i32);
        },
        26898256 => '__kf_sw_1: {
            return (15 as i32);
        },
        246157056 => '__kf_sw_1: {
            return (18 as i32);
        },
        262934272 => '__kf_sw_1: {
            return (19 as i32);
        },
        279711488 => '__kf_sw_1: {
            return (20 as i32);
        },
        296488704 => '__kf_sw_1: {
            return (21 as i32);
        },
        313265920 => '__kf_sw_1: {
            return (22 as i32);
        },
        43675472 => '__kf_sw_1: {
            return (23 as i32);
        },
        229379840 => '__kf_sw_1: {
            return (24 as i32);
        },
        330043136 => '__kf_sw_1: {
            return (25 as i32);
        },
        346820352 => '__kf_sw_1: {
            return (26 as i32);
        },
        413929216 => '__kf_sw_1: {
            return (27 as i32);
        },
        430706432 => '__kf_sw_1: {
            return (28 as i32);
        },
        _ => {}
    }
    return status;
}

// source line 2714
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_wpaie_check(mut crypto_params: *mut wlan_crypto_params, mut frm: *const u8) -> u32 {
    let mut len: u8 = (*(frm).wrapping_offset(((1 as i32)) as isize));
    let mut w: i32 = 0 as i32;
    let mut n: i32 = 0 as i32;
    { let __lp = ((&raw mut (*(crypto_params)).authmodeset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u32))); *__lp = __nv; __nv };
    if ((((len) as i32)) < ((14 as i32))) {
        return (((4 as i32)) as u32);
    }
    { { let __old = frm; let __nv = __old.wrapping_offset(((6 as i32)) as isize); frm = __nv; __nv }; { let __old = len; let __nv = __old.wrapping_sub((((4 as i32)) as u8)); len = __nv; __nv } };
    w = (((((((((*(frm).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(frm).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u16)) as i32);
    if ((w) != ((1 as i32))) {
        return (((4 as i32)) as u32);
    }
    { { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv }; { let __old = len; let __nv = __old.wrapping_sub((((2 as i32)) as u8)); len = __nv; __nv } };
    w = wlan_crypto_wpa_suite_to_cipher(frm);
    if ((w) < ((0 as i32))) {
        return (((4 as i32)) as u32);
    }
    { let __lp = ((&raw mut (*(crypto_params)).mcastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((w) as u32))) as u32))); *__lp = __nv; __nv };
    { { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv }; { let __old = len; let __nv = __old.wrapping_sub((((4 as i32)) as u8)); len = __nv; __nv } };
    n = (((((((((*(frm).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(frm).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u16)) as i32);
    { { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv }; { let __old = len; let __nv = __old.wrapping_sub((((2 as i32)) as u8)); len = __nv; __nv } };
    if ((((len) as i32)) < (((((n).wrapping_mul((4 as i32)))).wrapping_add((2 as i32))))) {
        return (((4 as i32)) as u32);
    }
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = n; let __nv = (__old).wrapping_sub(1); n = __nv; __old }; }
            if !(((n) > ((0 as i32)))) { break '__kf_loop_1; }
            w = wlan_crypto_wpa_suite_to_cipher(frm);
            if ((w) < ((0 as i32))) {
                return (((4 as i32)) as u32);
            }
            { let __lp = ((&raw mut (*(crypto_params)).ucastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((w) as u32))) as u32))); *__lp = __nv; __nv };
            { { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv }; { let __old = len; let __nv = __old.wrapping_sub((((4 as i32)) as u8)); len = __nv; __nv } };
        }
    }
    if (!(((*(crypto_params)).ucastcipherset) != 0)) {
        return (((4 as i32)) as u32);
    }
    n = (((((((((*(frm).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(frm).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u16)) as i32);
    { { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv }; { let __old = len; let __nv = __old.wrapping_sub((((2 as i32)) as u8)); len = __nv; __nv } };
    if ((((len) as i32)) < (((n).wrapping_mul((4 as i32))))) {
        return (((4 as i32)) as u32);
    }
    w = (0 as i32);
    {
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = n; let __nv = (__old).wrapping_sub(1); n = __nv; __old }; }
            if !(((n) > ((0 as i32)))) { break '__kf_loop_2; }
            w = wlan_crypto_wpa_suite_to_keymgmt(frm);
            if ((w) < ((0 as i32))) {
                return (((4 as i32)) as u32);
            }
            { let __lp = ((&raw mut (*(crypto_params)).key_mgmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((w) as u32))) as u32))); *__lp = __nv; __nv };
            { { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv }; { let __old = len; let __nv = __old.wrapping_sub((((4 as i32)) as u8)); len = __nv; __nv } };
        }
    }
    if ((((len) as i32)) >= ((2 as i32))) {
        (*(crypto_params)).rsn_caps = (((((((*(frm).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(frm).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u16);
        { { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv }; { let __old = len; let __nv = __old.wrapping_sub((((2 as i32)) as u8)); len = __nv; __nv } };
    }
    return (0 as u32);
}

// source line 2797
unsafe extern "C" fn wlan_crypto_store_akm_list_in_order(mut crypto_params: *mut wlan_crypto_params, mut key_mgmt: i32, mut akm_index: i32) {
    if ((akm_index) >= ((29 as i32))) {
        __qdf_trace_noop((((28 as i32)) as u32), ((b"Invalid AKM Index\0".as_ptr()) as *const u8));
        return;
    }
    ((*((((&raw mut (*(crypto_params)).akm_list)) as *mut key_mgmt_list)).wrapping_offset((akm_index) as isize))).key_mgmt = ((key_mgmt) as u32);
}

// source line 2815
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_rsnxie_check(mut crypto_params: *mut wlan_crypto_params, mut rsnxe: *const u8) {
    let mut i: u8 = (0 as u8);
    let mut len: u8 = (*(rsnxe).wrapping_offset(((1 as i32)) as isize));
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = len; let __nv = (__old).wrapping_sub(1); len = __nv; __old }; }
            if !(((((len) as i32)) > ((0 as i32)))) { break '__kf_loop_1; }
            (*((((((&raw mut (*(crypto_params)).rsnx_caps)) as *mut u32)) as *mut u8)).wrapping_offset((i) as isize)) = (*(rsnxe).wrapping_offset(((((2 as i32)).wrapping_add(((i) as i32)))) as isize));
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        }
    }
    { let __lp = ((((((((&raw mut (*(crypto_params)).rsnx_caps)) as *mut u32)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old & ((((240 as i32)) as u8))); *__lp = __nv; __nv };
}

// source line 2845
#[inline(always)]
unsafe extern "C" fn wlan_crypto_get_ie_offset(mut frm: *mut *const u8, mut len: *mut u8, mut eid: u32) -> u32 {
    let mut ie: *const u8 = (*(frm));
    if (((((*(ie).wrapping_offset(((0 as i32)) as isize))) as u32)) == (eid)) {
        { let __lp = (frm) as *mut *const u8; let __old = *__lp; let __nv = __old.wrapping_offset(((2 as i32)) as isize); *__lp = __nv; __nv };
        (*(len)) = (*(ie).wrapping_offset(((1 as i32)) as isize));
    } else {
        if (((((*(ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((221 as i32))) {
            if (((((*(ie).wrapping_offset(((1 as i32)) as isize))) as i32)) <= ((4 as i32))) {
                return (((4 as i32)) as u32);
            }
            { let __lp = (frm) as *mut *const u8; let __old = *__lp; let __nv = __old.wrapping_offset(((6 as i32)) as isize); *__lp = __nv; __nv };
            (*(len)) = (((((((*(ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_sub((4 as i32)))) as u8);
        } else {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unknown eid %x\0".as_ptr()) as *const u8), ((b"wlan_crypto_get_ie_offset\0".as_ptr()) as *const u8), (((*(ie).wrapping_offset(((0 as i32)) as isize))) as i32));
            return (((4 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 2866
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_rsnie_check(mut crypto_params: *mut wlan_crypto_params, mut frm: *const u8) -> u32 {
    let mut len: u8 = (*(frm).wrapping_offset(((1 as i32)) as isize));
    let mut w: i32 = 0 as i32;
    let mut n: i32 = 0 as i32;
    let mut akm_index: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    if ((((len) as i32)) < ((2 as i32))) {
        return (((4 as i32)) as u32);
    }
    qdf_mem_zero(((crypto_params) as *mut core::ffi::c_void), (((280u64)) as u32));
    { let __lp = ((&raw mut (*(crypto_params)).authmodeset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u32))); *__lp = __nv; __nv };
    status = wlan_crypto_get_ie_offset((((&raw mut (frm))) as *mut *const u8), (((&raw mut (len))) as *mut u8), (((48 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        return status;
    }
    w = (((((((((*(frm).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(frm).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u16)) as i32);
    if ((w) != ((1 as i32))) {
        return (((4 as i32)) as u32);
    }
    { { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv }; { let __old = len; let __nv = __old.wrapping_sub((((2 as i32)) as u8)); len = __nv; __nv } };
    if (!((len) != 0)) {
        { let __lp = ((&raw mut (*(crypto_params)).mcastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(crypto_params)).ucastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(crypto_params)).key_mgmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
        return (0 as u32);
    } else {
        if ((((len) as i32)) < ((4 as i32))) {
            return (((4 as i32)) as u32);
        }
    }
    w = wlan_crypto_rsn_suite_to_cipher(frm);
    if ((w) < ((0 as i32))) {
        return (((4 as i32)) as u32);
    } else {
        { let __lp = ((&raw mut (*(crypto_params)).mcastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((w) as u32))) as u32))); *__lp = __nv; __nv };
        { { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv }; { let __old = len; let __nv = __old.wrapping_sub((((4 as i32)) as u8)); len = __nv; __nv } };
    }
    if (((*(crypto_params)).mcastcipherset) == ((0 as u32))) {
        return (((4 as i32)) as u32);
    }
    if (!((len) != 0)) {
        { let __lp = ((&raw mut (*(crypto_params)).ucastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(crypto_params)).key_mgmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
        return (0 as u32);
    } else {
        if ((((len) as i32)) < ((2 as i32))) {
            return (((4 as i32)) as u32);
        }
    }
    n = (((((((((*(frm).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(frm).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u16)) as i32);
    { { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv }; { let __old = len; let __nv = __old.wrapping_sub((((2 as i32)) as u8)); len = __nv; __nv } };
    if (n) != 0 {
        if ((((len) as i32)) < (((n).wrapping_mul((4 as i32))))) {
            return (((4 as i32)) as u32);
        }
        {
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = n; let __nv = (__old).wrapping_sub(1); n = __nv; __old }; }
                if !(((n) > ((0 as i32)))) { break '__kf_loop_1; }
                w = wlan_crypto_rsn_suite_to_cipher(frm);
                if ((w) >= ((0 as i32))) {
                    { let __lp = ((&raw mut (*(crypto_params)).ucastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((w) as u32))) as u32))); *__lp = __nv; __nv };
                }
                { { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv }; { let __old = len; let __nv = __old.wrapping_sub((((4 as i32)) as u8)); len = __nv; __nv } };
            }
        }
    } else {
        { let __lp = ((&raw mut (*(crypto_params)).ucastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (((*(crypto_params)).ucastcipherset) == ((0 as u32))) {
        return (((4 as i32)) as u32);
    }
    if (!((len) != 0)) {
        { let __lp = ((&raw mut (*(crypto_params)).key_mgmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
        return (0 as u32);
    } else {
        if ((((len) as i32)) < ((2 as i32))) {
            return (((4 as i32)) as u32);
        }
    }
    n = (((((((((*(frm).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(frm).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u16)) as i32);
    { { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv }; { let __old = len; let __nv = __old.wrapping_sub((((2 as i32)) as u8)); len = __nv; __nv } };
    if (n) != 0 {
        if ((((len) as i32)) < (((n).wrapping_mul((4 as i32))))) {
            return (((4 as i32)) as u32);
        }
        akm_index = (0 as i32);
        {
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = n; let __nv = (__old).wrapping_sub(1); n = __nv; __old }; }
                if !(((n) > ((0 as i32)))) { break '__kf_loop_2; }
                w = wlan_crypto_rsn_suite_to_keymgmt(frm);
                if ((w) >= ((0 as i32))) {
                    { let __lp = ((&raw mut (*(crypto_params)).key_mgmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((w) as u32))) as u32))); *__lp = __nv; __nv };
                    wlan_crypto_store_akm_list_in_order(crypto_params, w, akm_index);
                    { let __old = akm_index; let __nv = (__old).wrapping_add(1); akm_index = __nv; __old };
                }
                { { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv }; { let __old = len; let __nv = __old.wrapping_sub((((4 as i32)) as u8)); len = __nv; __nv } };
            }
        }
    } else {
        { let __lp = ((&raw mut (*(crypto_params)).key_mgmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (((*(crypto_params)).key_mgmt) == ((0 as u32))) {
        return (((4 as i32)) as u32);
    }
    if ((((len) as i32)) >= ((2 as i32))) {
        (*(crypto_params)).rsn_caps = (((((((*(frm).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(frm).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u16);
        { { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv }; { let __old = len; let __nv = __old.wrapping_sub((((2 as i32)) as u8)); len = __nv; __nv } };
    } else {
        if (((((len) as i32)) != 0) && (((((len) as i32)) < ((2 as i32))))) {
            return (((4 as i32)) as u32);
        }
    }
    if ((((len) as i32)) >= ((2 as i32))) {
        n = (((((((((*(frm).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(frm).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u16)) as i32);
        { { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv }; { let __old = len; let __nv = __old.wrapping_sub((((2 as i32)) as u8)); len = __nv; __nv } };
        if (((n) != 0) && ((((len) as i32)) != 0)) {
            if ((((len) as i32)) >= (((n).wrapping_mul((16 as i32))))) {
                { { let __old = frm; let __nv = __old.wrapping_offset((((n).wrapping_mul((16 as i32)))) as isize); frm = __nv; __nv }; { let __old = len; let __nv = __old.wrapping_sub(((((n).wrapping_mul((16 as i32)))) as u8)); len = __nv; __nv } };
            } else {
                return (((4 as i32)) as u32);
            }
        } else {
            if (((n) != 0) && ((!((len) != 0)))) {
                return (((4 as i32)) as u32);
            }
        }
    } else {
        if ((((len) as i32)) == ((1 as i32))) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PMKID is truncated\0".as_ptr()) as *const u8), ((b"wlan_crypto_rsnie_check\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
    }
    if (!((len) != 0)) {
        if ((((((*(crypto_params)).rsn_caps) as i32)) & ((128 as i32)))) != 0 {
            { let __lp = ((&raw mut (*(crypto_params)).mgmtcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u32))); *__lp = __nv; __nv };
        }
        return (0 as u32);
    } else {
        if ((((len) as i32)) < ((4 as i32))) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mgmt cipher is truncated\0".as_ptr()) as *const u8), ((b"wlan_crypto_rsnie_check\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
    }
    w = wlan_crypto_rsn_suite_to_cipher(frm);
    { { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv }; { let __old = len; let __nv = __old.wrapping_sub((((4 as i32)) as u8)); len = __nv; __nv } };
    { let __lp = ((&raw mut (*(crypto_params)).mgmtcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((w) as u32))) as u32))); *__lp = __nv; __nv };
    return (0 as u32);
}

// source line 3030
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_build_wpaie(mut vdev: *mut wlan_objmgr_vdev, mut iebuf: *mut u8) -> *mut u8 {
    let mut frm: *mut u8 = iebuf;
    let mut selcnt: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    if (!(!(frm).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    crypto_params = wlan_crypto_vdev_get_comp_params(vdev, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
    if (!(!(crypto_params).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    (*({ let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old })) = (((221 as i32)) as u8);
    (*({ let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old })) = (0 as u8);
    {
        let mut value: u32 = (((32657408 as i32)) as u32);
        qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
        { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
    }
    {
        (*(frm).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u8);
        (*(frm).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
        { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv };
    }
    if ((((*(crypto_params)).mcastcipherset) & ((((2 as i32)) as u32)))) != 0 {
        let mut value: u32 = ((wlan_crypto_wpa_cipher_to_suite((((1 as i32)) as u32))) as u32);
        qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
        { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
    } else {
        if ((((*(crypto_params)).mcastcipherset) & ((((8 as i32)) as u32)))) != 0 {
            let mut value: u32 = ((wlan_crypto_wpa_cipher_to_suite((((3 as i32)) as u32))) as u32);
            qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
            { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
        }
    }
    selcnt = frm;
    {
        (*(frm).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
        (*(frm).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
        { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv };
    }
    if ((((*(crypto_params)).ucastcipherset) & ((((8 as i32)) as u32)))) != 0 {
        { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        {
            let mut value: u32 = ((wlan_crypto_wpa_cipher_to_suite((((3 as i32)) as u32))) as u32);
            qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
            { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
        }
    }
    if ((((*(crypto_params)).ucastcipherset) & ((((2 as i32)) as u32)))) != 0 {
        { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        {
            let mut value: u32 = ((wlan_crypto_wpa_cipher_to_suite((((1 as i32)) as u32))) as u32);
            qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
            { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
        }
    }
    selcnt = frm;
    {
        (*(frm).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
        (*(frm).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
        { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv };
    }
    if ((((*(crypto_params)).key_mgmt) & ((((1 as i32)) as u32)))) != 0 {
        { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        {
            let mut value: u32 = ((wlan_crypto_wpa_keymgmt_to_suite((0 as u32))) as u32);
            qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
            { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
        }
    } else {
        if ((((*(crypto_params)).key_mgmt) & ((((2 as i32)) as u32)))) != 0 {
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                let mut value: u32 = ((wlan_crypto_wpa_keymgmt_to_suite((((1 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        } else {
            if ((((*(crypto_params)).key_mgmt) & ((((16384 as i32)) as u32)))) != 0 {
                { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                {
                    let mut value: u32 = ((wlan_crypto_wpa_keymgmt_to_suite((((14 as i32)) as u32))) as u32);
                    qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                    { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
                }
            } else {
                { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                {
                    let mut value: u32 = ((wlan_crypto_wpa_keymgmt_to_suite((((2 as i32)) as u32))) as u32);
                    qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                    { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
                }
            }
        }
    }
    if (((((((*(crypto_params)).rsn_caps) as i32)) != ((0 as i32)))) && ((((((*(crypto_params)).rsn_caps) as i32)) != ((1 as i32))))) {
        {
            (*(frm).wrapping_offset(((0 as i32)) as isize)) = (((((((*(crypto_params)).rsn_caps) as i32)) & ((255 as i32)))) as u8);
            (*(frm).wrapping_offset(((1 as i32)) as isize)) = (((((((*(crypto_params)).rsn_caps) as i32)) >> (((8 as i32)) as u32))) as u8);
            { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv };
        }
    }
    (*(iebuf).wrapping_offset(((1 as i32)) as isize)) = ((((((((((frm) as usize as isize).wrapping_sub((iebuf) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)).wrapping_sub((((2 as i32)) as i64)))) as u8);
    return frm;
}

// source line 3109
#[inline(always)]
unsafe extern "C" fn generate_pmkid(mut vdev: *mut wlan_objmgr_vdev, mut pmksa: *mut wlan_crypto_pmksa, mut pmkid_cnt: *mut u8) -> *mut u8 {
    let mut random_pmkid: i32 = 0 as i32;
    let mut pmkid_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut temp_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    random_pmkid = wlan_crypto_get_param(vdev, (((9 as i32)) as u32));
    if ((((random_pmkid) < ((0 as i32)))) || (((random_pmkid) > ((12 as i32))))) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid random PMKID count, therefore not appending random PMKID\0".as_ptr()) as *const u8), ((b"generate_pmkid\0".as_ptr()) as *const u8));
        random_pmkid = (0 as i32);
    }
    (*(pmkid_cnt)) = (0 as u8);
    if (((!(!(pmksa).is_null()))) && ((!((random_pmkid) != 0)))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if !(pmksa).is_null() {
        (*(pmkid_cnt)) = (((1 as i32)) as u8);
    }
    { let __lp = (pmkid_cnt) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add(((random_pmkid) as u8)); *__lp = __nv; __nv };
    if (((((*(pmkid_cnt))) as i32)) > ((1 as i32))) {
        __qdf_trace_noop((((28 as i32)) as u32), ((b"Appending %d PMKIDs to the RSN IE\0".as_ptr()) as *const u8), (((*(pmkid_cnt))) as i32));
    }
    pmkid_buf = ((__qdf_mem_malloc((((((((*(pmkid_cnt))) as i32)).wrapping_mul((16 as i32)))) as u64), ((b"generate_pmkid\0".as_ptr()) as *const u8), (((3142 as i32)) as u32))) as *mut u8);
    if (!(!(pmkid_buf).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PMKID memory allocation failed\0".as_ptr()) as *const u8), ((b"generate_pmkid\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    temp_ptr = pmkid_buf;
    if !(pmksa).is_null() {
        qdf_mem_copy(((pmkid_buf) as *mut core::ffi::c_void), (((((&raw mut (*(pmksa)).pmkid)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
        { let __old = pmkid_buf; let __nv = __old.wrapping_offset(((16 as i32)) as isize); pmkid_buf = __nv; __nv };
    }
    if (random_pmkid) != 0 {
        qdf_get_random_bytes(((pmkid_buf) as *mut core::ffi::c_void), ((random_pmkid).wrapping_mul((16 as i32))));
    }
    return temp_ptr;
}

// source line 3161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_build_rsnie_with_pmksa(mut vdev: *mut wlan_objmgr_vdev, mut iebuf: *mut u8, mut pmksa: *mut wlan_crypto_pmksa) -> *mut u8 {
    let mut frm: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut selcnt: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut rsn_pmkid: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pmkid_cnt: u8 = 0 as u8;
    let mut value: u32 = 0 as u32;
    let mut value__1: u32 = 0 as u32;
    let mut value__2: u32 = 0 as u32;
    let mut value__3: u32 = 0 as u32;
    let mut value__4: u32 = 0 as u32;
    let mut value__5: u32 = 0 as u32;
    let mut value__6: u32 = 0 as u32;
    let mut value__7: u32 = 0 as u32;
    let mut value__8: u32 = 0 as u32;
    let mut value__9: u32 = 0 as u32;
    let mut value__10: u32 = 0 as u32;
    let mut value__11: u32 = 0 as u32;
    let mut value__12: u32 = 0 as u32;
    let mut value__13: u32 = 0 as u32;
    let mut value__14: u32 = 0 as u32;
    let mut value__15: u32 = 0 as u32;
    let mut value__16: u32 = 0 as u32;
    let mut value__17: u32 = 0 as u32;
    let mut value__18: u32 = 0 as u32;
    let mut kmgmt: u32 = 0 as u32;
    let mut value__19: u32 = 0 as u32;
    let mut kmgmt__20: u32 = 0 as u32;
    let mut value__21: u32 = 0 as u32;
    let mut value__22: u32 = 0 as u32;
    let mut value__23: u32 = 0 as u32;
    let mut value__24: u32 = 0 as u32;
    let mut value__25: u32 = 0 as u32;
    let mut value__26: u32 = 0 as u32;
    let mut value__27: u32 = 0 as u32;
    let mut value__28: u32 = 0 as u32;
    let mut value__29: u32 = 0 as u32;
    let mut kmgmt__30: u32 = 0 as u32;
    let mut value__31: u32 = 0 as u32;
    let mut value__32: u32 = 0 as u32;
    let mut value__33: u32 = 0 as u32;
    let mut value__34: u32 = 0 as u32;
    let mut value__35: u32 = 0 as u32;
    let mut value__36: u32 = 0 as u32;
    '__lbl_add_rsn_caps: {
        frm = iebuf;
        rsn_pmkid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        pmkid_cnt = (0 as u8);
        if (!(!(frm).is_null())) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
        crypto_params = wlan_crypto_vdev_get_comp_params(vdev, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
        if (!(!(crypto_params).is_null())) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
        rsn_pmkid = generate_pmkid(vdev, pmksa, (((&raw mut (pmkid_cnt))) as *mut u8));
        (*({ let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old })) = (((48 as i32)) as u8);
        (*({ let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old })) = (0 as u8);
        {
            (*(frm).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u8);
            (*(frm).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
            { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv };
        }
        if ((((*(crypto_params)).mcastcipherset) & ((((2 as i32)) as u32)))) != 0 {
            value = ((wlan_crypto_rsn_cipher_to_suite((((1 as i32)) as u32))) as u32);
            qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
            { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
        } else {
            if ((((*(crypto_params)).mcastcipherset) & ((((8 as i32)) as u32)))) != 0 {
                value__1 = ((wlan_crypto_rsn_cipher_to_suite((((3 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__1))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            } else {
                if ((((*(crypto_params)).mcastcipherset) & ((((128 as i32)) as u32)))) != 0 {
                    value__2 = ((wlan_crypto_rsn_cipher_to_suite((((7 as i32)) as u32))) as u32);
                    qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__2))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                    { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
                } else {
                    if ((((*(crypto_params)).mcastcipherset) & ((((512 as i32)) as u32)))) != 0 {
                        value__3 = ((wlan_crypto_rsn_cipher_to_suite((((9 as i32)) as u32))) as u32);
                        qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__3))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                        { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
                    } else {
                        if ((((*(crypto_params)).mcastcipherset) & ((((1024 as i32)) as u32)))) != 0 {
                            value__4 = ((wlan_crypto_rsn_cipher_to_suite((((10 as i32)) as u32))) as u32);
                            qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__4))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                            { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
                        }
                    }
                }
            }
        }
        selcnt = frm;
        {
            (*(frm).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
            (*(frm).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
            { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv };
        }
        if ((((*(crypto_params)).ucastcipherset) & ((((128 as i32)) as u32)))) != 0 {
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__5 = ((wlan_crypto_rsn_cipher_to_suite((((7 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__5))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).ucastcipherset) & ((((1024 as i32)) as u32)))) != 0 {
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__6 = ((wlan_crypto_rsn_cipher_to_suite((((10 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__6))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).ucastcipherset) & ((((8 as i32)) as u32)))) != 0 {
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__7 = ((wlan_crypto_rsn_cipher_to_suite((((3 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__7))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).ucastcipherset) & ((((512 as i32)) as u32)))) != 0 {
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__8 = ((wlan_crypto_rsn_cipher_to_suite((((9 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__8))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).ucastcipherset) & ((((2 as i32)) as u32)))) != 0 {
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__9 = ((wlan_crypto_rsn_cipher_to_suite((((1 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__9))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        selcnt = frm;
        {
            (*(frm).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
            (*(frm).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
            { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv };
        }
        if ((((*(crypto_params)).key_mgmt) & ((((16384 as i32)) as u32)))) != 0 {
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__10 = ((wlan_crypto_rsn_keymgmt_to_suite((((14 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__10))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
            break '__lbl_add_rsn_caps;
        }
        if ((((*(crypto_params)).key_mgmt) & ((((1 as i32)) as u32)))) != 0 {
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__11 = ((wlan_crypto_rsn_keymgmt_to_suite((0 as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__11))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).key_mgmt) & ((((2 as i32)) as u32)))) != 0 {
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__12 = ((wlan_crypto_rsn_keymgmt_to_suite((((1 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__12))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).key_mgmt) & ((((32 as i32)) as u32)))) != 0 {
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__13 = ((wlan_crypto_rsn_keymgmt_to_suite((((5 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__13))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).key_mgmt) & ((((64 as i32)) as u32)))) != 0 {
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__14 = ((wlan_crypto_rsn_keymgmt_to_suite((((6 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__14))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).key_mgmt) & ((((128 as i32)) as u32)))) != 0 {
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__15 = ((wlan_crypto_rsn_keymgmt_to_suite((((7 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__15))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).key_mgmt) & ((((256 as i32)) as u32)))) != 0 {
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__16 = ((wlan_crypto_rsn_keymgmt_to_suite((((8 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__16))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).key_mgmt) & ((((1024 as i32)) as u32)))) != 0 {
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__17 = ((wlan_crypto_rsn_keymgmt_to_suite((((10 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__17))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).key_mgmt) & ((((2048 as i32)) as u32)))) != 0 {
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__18 = ((wlan_crypto_rsn_keymgmt_to_suite((((11 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__18))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).key_mgmt) & ((((65536 as i32)) as u32)))) != 0 {
            kmgmt = (((16 as i32)) as u32);
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__19 = ((wlan_crypto_rsn_keymgmt_to_suite(kmgmt)) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__19))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).key_mgmt) & ((((131072 as i32)) as u32)))) != 0 {
            kmgmt__20 = (((17 as i32)) as u32);
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__21 = ((wlan_crypto_rsn_keymgmt_to_suite(kmgmt__20)) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__21))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).key_mgmt) & ((((262144 as i32)) as u32)))) != 0 {
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__22 = ((wlan_crypto_rsn_keymgmt_to_suite((((18 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__22))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).key_mgmt) & ((((524288 as i32)) as u32)))) != 0 {
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__23 = ((wlan_crypto_rsn_keymgmt_to_suite((((19 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__23))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).key_mgmt) & ((((1048576 as i32)) as u32)))) != 0 {
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__24 = ((wlan_crypto_rsn_keymgmt_to_suite((((20 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__24))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).key_mgmt) & ((((2097152 as i32)) as u32)))) != 0 {
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__25 = ((wlan_crypto_rsn_keymgmt_to_suite((((21 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__25))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).key_mgmt) & ((((4194304 as i32)) as u32)))) != 0 {
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__26 = ((wlan_crypto_rsn_keymgmt_to_suite((((22 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__26))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).key_mgmt) & ((((8388608 as i32)) as u32)))) != 0 {
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__27 = ((wlan_crypto_rsn_keymgmt_to_suite((((23 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__27))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).key_mgmt) & ((((32768 as i32)) as u32)))) != 0 {
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__28 = ((wlan_crypto_rsn_keymgmt_to_suite((((15 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__28))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).key_mgmt) & ((((134217728 as i32)) as u32)))) != 0 {
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__29 = ((wlan_crypto_rsn_keymgmt_to_suite((((27 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__29))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).key_mgmt) & ((((16777216 as i32)) as u32)))) != 0 {
            kmgmt__30 = (((24 as i32)) as u32);
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__31 = ((wlan_crypto_rsn_keymgmt_to_suite(kmgmt__30)) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__31))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).key_mgmt) & ((((268435456 as i32)) as u32)))) != 0 {
            { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                value__32 = ((wlan_crypto_rsn_keymgmt_to_suite((((28 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__32))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
    } // label: add_rsn_caps
    {
        (*(frm).wrapping_offset(((0 as i32)) as isize)) = (((((((*(crypto_params)).rsn_caps) as i32)) & ((255 as i32)))) as u8);
        (*(frm).wrapping_offset(((1 as i32)) as isize)) = (((((((*(crypto_params)).rsn_caps) as i32)) >> (((8 as i32)) as u32))) as u8);
        { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv };
    }
    if ((((((*(crypto_params)).rsn_caps) as i32)) & ((128 as i32)))) != 0 {
        if !(rsn_pmkid).is_null() {
            {
                (*(frm).wrapping_offset(((0 as i32)) as isize)) = ((((((pmkid_cnt) as i32)) & ((255 as i32)))) as u8);
                (*(frm).wrapping_offset(((1 as i32)) as isize)) = ((((((pmkid_cnt) as i32)) >> (((8 as i32)) as u32))) as u8);
                { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv };
            }
            qdf_mem_copy(((frm) as *mut core::ffi::c_void), ((rsn_pmkid) as *const core::ffi::c_void), ((((((pmkid_cnt) as i32)).wrapping_mul((16 as i32)))) as u32));
            { let __old = frm; let __nv = __old.wrapping_offset((((((pmkid_cnt) as i32)).wrapping_mul((16 as i32)))) as isize); frm = __nv; __nv };
        } else {
            {
                (*(frm).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                (*(frm).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
                { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).mgmtcipherset) & ((((64 as i32)) as u32)))) != 0 {
            {
                value__33 = ((wlan_crypto_rsn_cipher_to_suite((((6 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__33))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).mgmtcipherset) & ((((2048 as i32)) as u32)))) != 0 {
            {
                value__34 = ((wlan_crypto_rsn_cipher_to_suite((((11 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__34))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).mgmtcipherset) & ((((256 as i32)) as u32)))) != 0 {
            {
                value__35 = ((wlan_crypto_rsn_cipher_to_suite((((8 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__35))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
        if ((((*(crypto_params)).mgmtcipherset) & ((((4096 as i32)) as u32)))) != 0 {
            {
                value__36 = ((wlan_crypto_rsn_cipher_to_suite((((12 as i32)) as u32))) as u32);
                qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value__36))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
            }
        }
    } else {
        if !(rsn_pmkid).is_null() {
            {
                (*(frm).wrapping_offset(((0 as i32)) as isize)) = ((((((pmkid_cnt) as i32)) & ((255 as i32)))) as u8);
                (*(frm).wrapping_offset(((1 as i32)) as isize)) = ((((((pmkid_cnt) as i32)) >> (((8 as i32)) as u32))) as u8);
                { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv };
            }
            qdf_mem_copy(((frm) as *mut core::ffi::c_void), ((rsn_pmkid) as *const core::ffi::c_void), ((((((pmkid_cnt) as i32)).wrapping_mul((16 as i32)))) as u32));
            { let __old = frm; let __nv = __old.wrapping_offset((((((pmkid_cnt) as i32)).wrapping_mul((16 as i32)))) as isize); frm = __nv; __nv };
        }
    }
    (*(iebuf).wrapping_offset(((1 as i32)) as isize)) = ((((((((((frm) as usize as isize).wrapping_sub((iebuf) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)).wrapping_sub((((2 as i32)) as i64)))) as u8);
    __qdf_mem_free(((rsn_pmkid) as *mut core::ffi::c_void));
    return frm;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 3381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_build_rsnie(mut vdev: *mut wlan_objmgr_vdev, mut iebuf: *mut u8, mut bssid: *mut qdf_mac_addr) -> *mut u8 {
    let mut pmksa: *mut wlan_crypto_pmksa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_pmksa);
    if !(bssid).is_null() {
        pmksa = wlan_crypto_get_pmksa(vdev, bssid);
    }
    return wlan_crypto_build_rsnie_with_pmksa(vdev, iebuf, pmksa);
}

// source line 3393
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_rsn_info(mut vdev: *mut wlan_objmgr_vdev, mut crypto_params: *mut wlan_crypto_params) -> bool {
    let mut my_crypto_params: *mut wlan_crypto_params = wlan_crypto_vdev_get_crypto_params(vdev);
    if (!(!(my_crypto_params).is_null())) {
        __qdf_trace_noop((((28 as i32)) as u32), ((b"vdev crypto params is NULL\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!((((((*(crypto_params)).ucastcipherset) & ((*(my_crypto_params)).ucastcipherset))) != ((0 as u32))))) {
        __qdf_trace_noop((((28 as i32)) as u32), ((b"Unicast cipher match failed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!((((((*(crypto_params)).mcastcipherset) & ((*(my_crypto_params)).mcastcipherset))) != ((0 as u32))))) {
        __qdf_trace_noop((((28 as i32)) as u32), ((b"Multicast cipher match failed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!((((((((*(crypto_params)).key_mgmt) & ((*(my_crypto_params)).key_mgmt))) != ((0 as u32)))) || ((((!(((*(crypto_params)).key_mgmt) != 0))) && ((!(((*(my_crypto_params)).key_mgmt) != 0)))))))) {
        __qdf_trace_noop((((28 as i32)) as u32), ((b"Key mgmt match failed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((((wlan_crypto_vdev_is_pmf_required(vdev)) as i32)) != 0) && ((!(((((((*(crypto_params)).rsn_caps) as i32)) & ((128 as i32)))) != 0)))) {
        __qdf_trace_noop((((28 as i32)) as u32), ((b"Peer is not PMF capable\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((!(wlan_crypto_vdev_is_pmf_enabled(vdev)))) && (((((((*(crypto_params)).rsn_caps) as i32)) & ((64 as i32)))) != 0)) {
        __qdf_trace_noop((((28 as i32)) as u32), ((b"Peer needs PMF, but vdev is not capable\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 3442
unsafe extern "C" fn wlan_crypto_wapi_suite_to_cipher(mut sel: *const u8) -> i32 {
    let mut w: u32 = (((((((((((*(sel).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(sel).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*(sel).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(sel).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
    let mut status: i32 = ((1 as i32)).wrapping_neg();
    match ((w) as i128) {
        24253440 => '__kf_sw_1: {
            return (4 as i32);
        },
        _ => {}
    }
    return status;
}

// source line 3459
unsafe extern "C" fn wlan_crypto_wapi_keymgmt(mut sel: *const u8) -> i32 {
    let mut w: u32 = (((((((((((*(sel).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(sel).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*(sel).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(sel).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
    let mut status: i32 = ((1 as i32)).wrapping_neg();
    match ((w) as i128) {
        41030656 => '__kf_sw_1: {
            return (12 as i32);
        },
        24253440 => '__kf_sw_1: {
            return (13 as i32);
        },
        _ => {}
    }
    return status;
}

// source line 3474
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_wapiie_check(mut crypto_params: *mut wlan_crypto_params, mut frm: *const u8) -> u32 {
    let mut len: u8 = (*(frm).wrapping_offset(((1 as i32)) as isize));
    let mut w: i32 = 0 as i32;
    let mut n: i32 = 0 as i32;
    { let __lp = ((&raw mut (*(crypto_params)).authmodeset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u32))); *__lp = __nv; __nv };
    if ((((len) as i32)) < ((20 as i32))) {
        return (((4 as i32)) as u32);
    }
    { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv };
    w = (((((((((*(frm).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(frm).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u16)) as i32);
    { { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv }; { let __old = len; let __nv = __old.wrapping_sub((((2 as i32)) as u8)); len = __nv; __nv } };
    if ((w) != ((1 as i32))) {
        return (((4 as i32)) as u32);
    }
    n = (((((((((*(frm).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(frm).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u16)) as i32);
    { { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv }; { let __old = len; let __nv = __old.wrapping_sub((((2 as i32)) as u8)); len = __nv; __nv } };
    if ((((len) as i32)) < (((((n).wrapping_mul((4 as i32)))).wrapping_add((2 as i32))))) {
        return (((4 as i32)) as u32);
    }
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = n; let __nv = (__old).wrapping_sub(1); n = __nv; __old }; }
            if !(((n) > ((0 as i32)))) { break '__kf_loop_1; }
            w = wlan_crypto_wapi_keymgmt(frm);
            if ((w) < ((0 as i32))) {
                return (((4 as i32)) as u32);
            }
            { let __lp = ((&raw mut (*(crypto_params)).key_mgmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((w) as u32))) as u32))); *__lp = __nv; __nv };
            { { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv }; { let __old = len; let __nv = __old.wrapping_sub((((4 as i32)) as u8)); len = __nv; __nv } };
        }
    }
    n = (((((((((*(frm).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(frm).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u16)) as i32);
    { { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv }; { let __old = len; let __nv = __old.wrapping_sub((((2 as i32)) as u8)); len = __nv; __nv } };
    if ((((len) as i32)) < (((((n).wrapping_mul((4 as i32)))).wrapping_add((2 as i32))))) {
        return (((4 as i32)) as u32);
    }
    {
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = n; let __nv = (__old).wrapping_sub(1); n = __nv; __old }; }
            if !(((n) > ((0 as i32)))) { break '__kf_loop_2; }
            w = wlan_crypto_wapi_suite_to_cipher(frm);
            if ((w) < ((0 as i32))) {
                return (((4 as i32)) as u32);
            }
            { let __lp = ((&raw mut (*(crypto_params)).ucastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((w) as u32))) as u32))); *__lp = __nv; __nv };
            { { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv }; { let __old = len; let __nv = __old.wrapping_sub((((4 as i32)) as u8)); len = __nv; __nv } };
        }
    }
    if (!(((*(crypto_params)).ucastcipherset) != 0)) {
        return (((4 as i32)) as u32);
    }
    w = wlan_crypto_wapi_suite_to_cipher(frm);
    if ((w) < ((0 as i32))) {
        return (((4 as i32)) as u32);
    }
    { let __lp = ((&raw mut (*(crypto_params)).mcastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((w) as u32))) as u32))); *__lp = __nv; __nv };
    { { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv }; { let __old = len; let __nv = __old.wrapping_sub((((4 as i32)) as u8)); len = __nv; __nv } };
    return (0 as u32);
}

// source line 3542
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_build_wapiie(mut vdev: *mut wlan_objmgr_vdev, mut iebuf: *mut u8) -> *mut u8 {
    let mut frm: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut selcnt: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    frm = iebuf;
    if (!(!(frm).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ie buffer NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_build_wapiie\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    crypto_params = wlan_crypto_vdev_get_comp_params(vdev, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
    if (!(!(crypto_params).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_params NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_build_wapiie\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    (*({ let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old })) = (((68 as i32)) as u8);
    (*({ let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old })) = (0 as u8);
    {
        (*(frm).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u8);
        (*(frm).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
        { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv };
    }
    selcnt = frm;
    {
        (*(frm).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
        (*(frm).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
        { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv };
    }
    if ((((*(crypto_params)).key_mgmt) & ((((4096 as i32)) as u32)))) != 0 {
        { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        {
            let mut value: u32 = (((41030656 as i32)) as u32);
            qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
            { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
        }
    }
    if ((((*(crypto_params)).key_mgmt) & ((((8192 as i32)) as u32)))) != 0 {
        { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        {
            let mut value: u32 = (((24253440 as i32)) as u32);
            qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
            { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
        }
    }
    selcnt = frm;
    {
        (*(frm).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
        (*(frm).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
        { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv };
    }
    if ((((*(crypto_params)).ucastcipherset) & ((((16 as i32)) as u32)))) != 0 {
        { let __lp = (((selcnt).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        {
            let mut value: u32 = (((24253440 as i32)) as u32);
            qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
            { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
        }
    }
    {
        let mut value: u32 = (((24253440 as i32)) as u32);
        qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((&raw mut (value))) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
        { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
    }
    {
        (*(frm).wrapping_offset(((0 as i32)) as isize)) = (((((((*(crypto_params)).rsn_caps) as i32)) & ((255 as i32)))) as u8);
        (*(frm).wrapping_offset(((1 as i32)) as isize)) = (((((((*(crypto_params)).rsn_caps) as i32)) >> (((8 as i32)) as u32))) as u8);
        { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv };
    }
    if ((((((*(vdev)).vdev_mlme).vdev_opmode) == ((0 as u32)))) || (((((*(vdev)).vdev_mlme).vdev_opmode) == ((((2 as i32)) as u32))))) {
        (*(frm).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
        (*(frm).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
        { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv };
    }
    (*(iebuf).wrapping_offset(((1 as i32)) as isize)) = ((((((((((frm) as usize as isize).wrapping_sub((iebuf) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)).wrapping_sub((((2 as i32)) as i64)))) as u8);
    return frm;
}

// source line 3612
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_pn_check(mut vdev: *mut wlan_objmgr_vdev, mut wbuf: *mut sk_buff) -> u32 {
    return (0 as u32);
}

// source line 3621
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_vdev_get_crypto_params(mut vdev: *mut wlan_objmgr_vdev) -> *mut wlan_crypto_params {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    return wlan_crypto_vdev_get_comp_params(vdev, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
}

// source line 3629
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_peer_get_crypto_params(mut peer: *mut wlan_objmgr_peer) -> *mut wlan_crypto_params {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    return wlan_crypto_peer_get_comp_params(peer, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
}

// source line 3638
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_set_peer_wep_keys(mut vdev: *mut wlan_objmgr_vdev, mut peer: *mut wlan_objmgr_peer) -> u32 {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut sta_crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut sta_key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut sta_priv: *mut wlan_crypto_keys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_keys);
    let mut cipher_table: *mut wlan_crypto_cipher = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_cipher);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    let mut mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    let mut opmode: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    '__lbl_exit: {
        sta_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_keys);
        status = (0 as u32);
        if (!(!(vdev).is_null())) {
            return (((29 as i32)) as u32);
        }
        if (!(!(peer).is_null())) {
            __qdf_trace_noop((((28 as i32)) as u32), ((b"peer NULL\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        opmode = wlan_vdev_mlme_get_opmode(vdev);
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_set_peer_wep_keys\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        wlan_peer_obj_lock(peer);
        mac_addr = wlan_peer_get_macaddr(peer);
        wlan_peer_obj_unlock(peer);
        crypto_params = wlan_crypto_vdev_get_comp_params(vdev, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
        if (!(!(crypto_priv).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_set_peer_wep_keys\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        if ((((*(crypto_params)).authmodeset) & ((((8 as i32)) as u32)))) != 0 {
            return (((4 as i32)) as u32);
        }
        if ((opmode) == ((0 as u32))) {
            peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((19 as i32)) as u32));
            if (!(!(peer).is_null())) {
                __qdf_trace_noop((((28 as i32)) as u32), ((b"peer NULL\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
        }
        wlan_crypto_peer_get_comp_params(peer, (((&raw mut (sta_crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
        if (!(!(sta_crypto_priv).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sta priv is null\0".as_ptr()) as *const u8), ((b"wlan_crypto_set_peer_wep_keys\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_exit;
        }
        sta_priv = (((&raw mut (*(sta_crypto_priv)).crypto_key)) as *mut wlan_crypto_keys);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                if !((*((((&raw mut ((*(crypto_priv)).crypto_key).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize))).is_null() {
                    key = (*((((&raw mut ((*(crypto_priv)).crypto_key).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize));
                    if (((!(!(key).is_null()))) || ((!((*(key)).valid)))) {
                        continue '__kf_loop_1;
                    }
                    cipher_table = (((*(key)).cipher_table) as *mut wlan_crypto_cipher);
                    if (!(!(cipher_table).is_null())) {
                        continue '__kf_loop_1;
                    }
                    if (((*(cipher_table)).cipher) == ((0 as u32))) {
                        tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
                        if (!(!(tx_ops).is_null())) {
                            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_set_peer_wep_keys\0".as_ptr()) as *const u8));
                            return (((4 as i32)) as u32);
                        }
                        sta_key = ((__qdf_mem_malloc((432u64), ((b"wlan_crypto_set_peer_wep_keys\0".as_ptr()) as *const u8), (((3722 as i32)) as u32))) as *mut wlan_crypto_key);
                        if (!(!(sta_key).is_null())) {
                            status = (((2 as i32)) as u32);
                            break '__lbl_exit;
                        }
                        (*((((&raw mut (*(sta_priv)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize)) = sta_key;
                        qdf_mem_copy(((sta_key) as *mut core::ffi::c_void), ((key) as *const core::ffi::c_void), (((432u64)) as u32));
                        { let __lp = ((&raw mut (*(sta_key)).flags)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((128 as i32)))) as u16))); *__lp = __nv; __nv };
                        if ((((((*(crypto_priv)).crypto_key).def_tx_keyid) as i32)) == (i)) {
                            { let __lp = ((&raw mut (*(sta_key)).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u16))); *__lp = __nv; __nv };
                            (*(sta_priv)).def_tx_keyid = ((*(crypto_priv)).crypto_key).def_tx_keyid;
                        }
                        if ((((opmode) == ((0 as u32)))) || (((opmode) == ((((5 as i32)) as u32))))) {
                            if (((*(tx_ops)).crypto_tx_ops).setkey).is_some() {
                                ((((*(tx_ops)).crypto_tx_ops).setkey).unwrap_unchecked())(vdev, sta_key, mac_addr, (*(cipher_table)).cipher);
                            }
                        }
                        { let __lp = ((&raw mut (*(sta_key)).flags)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((4 as i32)))) as u16))); *__lp = __nv; __nv };
                        if (((*(tx_ops)).crypto_tx_ops).setkey).is_some() {
                            ((((*(tx_ops)).crypto_tx_ops).setkey).unwrap_unchecked())(vdev, sta_key, mac_addr, (*(cipher_table)).cipher);
                        }
                    }
                }
            }
        }
    } // label: exit
    if ((opmode) == ((0 as u32))) {
        wlan_objmgr_peer_release_ref(peer, (((19 as i32)) as u32));
    }
    return status;
    0 as u32
}

// source line 3770
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_register_crypto_rx_ops(mut crypto_rx_ops: *mut wlan_lmac_if_crypto_rx_ops) -> u32 {
    (*(crypto_rx_ops)).crypto_encap = Some(wlan_crypto_encap);
    (*(crypto_rx_ops)).crypto_decap = Some(wlan_crypto_decap);
    (*(crypto_rx_ops)).crypto_enmic = Some(wlan_crypto_enmic);
    (*(crypto_rx_ops)).crypto_demic = Some(wlan_crypto_demic);
    (*(crypto_rx_ops)).set_peer_wep_keys = Some(wlan_crypto_set_peer_wep_keys);
    return (0 as u32);
}

// source line 3782
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_crypto_rx_ops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_crypto_rx_ops {
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = wlan_psoc_get_lmac_if_rxops(psoc);
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_get_crypto_rx_ops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_crypto_rx_ops);
    }
    return (((&raw mut (*(rx_ops)).crypto_rx_ops)) as *mut wlan_lmac_if_crypto_rx_ops);
}

// source line 3798
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_vdev_has_auth_mode(mut vdev: *mut wlan_objmgr_vdev, mut authvalue: u32) -> bool {
    let mut res: i32 = wlan_crypto_get_param(vdev, (0 as u32));
    if ((res) != (((1 as i32)).wrapping_neg())) {
        return ((if (((((res) as u32)) & (authvalue))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 3811
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_peer_has_auth_mode(mut peer: *mut wlan_objmgr_peer, mut authvalue: u32) -> bool {
    let mut res: i32 = wlan_crypto_get_peer_param(peer, (0 as u32));
    if ((res) != (((1 as i32)).wrapping_neg())) {
        return ((if (((((res) as u32)) & (authvalue))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 3825
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_vdev_has_ucastcipher(mut vdev: *mut wlan_objmgr_vdev, mut ucastcipher: u32) -> bool {
    let mut res: i32 = wlan_crypto_get_param(vdev, (((1 as i32)) as u32));
    if ((res) != (((1 as i32)).wrapping_neg())) {
        return ((if (((((res) as u32)) & (ucastcipher))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 3839
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_peer_has_ucastcipher(mut peer: *mut wlan_objmgr_peer, mut ucastcipher: u32) -> bool {
    let mut res: i32 = wlan_crypto_get_peer_param(peer, (((1 as i32)) as u32));
    if ((res) != (((1 as i32)).wrapping_neg())) {
        return ((if (((((res) as u32)) & (ucastcipher))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 3853
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_vdev_has_mcastcipher(mut vdev: *mut wlan_objmgr_vdev, mut mcastcipher: u32) -> bool {
    let mut res: i32 = wlan_crypto_get_param(vdev, (((2 as i32)) as u32));
    if ((res) != (((1 as i32)).wrapping_neg())) {
        return ((if (((((res) as u32)) & (mcastcipher))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 3867
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_peer_has_mcastcipher(mut peer: *mut wlan_objmgr_peer, mut mcastcipher: u32) -> bool {
    let mut res: i32 = wlan_crypto_get_peer_param(peer, (((2 as i32)) as u32));
    if ((res) != (((1 as i32)).wrapping_neg())) {
        return ((if (((((res) as u32)) & (mcastcipher))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 3881
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_vdev_has_mgmtcipher(mut vdev: *mut wlan_objmgr_vdev, mut mgmtcipher: u32) -> bool {
    let mut res: i32 = wlan_crypto_get_param(vdev, (((3 as i32)) as u32));
    if ((res) != (((1 as i32)).wrapping_neg())) {
        return ((if (((((res) as u32)) & (mgmtcipher))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 3896
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_peer_has_mgmtcipher(mut peer: *mut wlan_objmgr_peer, mut mgmtcipher: u32) -> bool {
    let mut res: i32 = wlan_crypto_get_peer_param(peer, (((3 as i32)) as u32));
    if ((res) != (((1 as i32)).wrapping_neg())) {
        return ((if (((((res) as u32)) & (mgmtcipher))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 3911
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_peer_fils_aead(mut peer: *mut wlan_objmgr_peer) -> u8 {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Input\0".as_ptr()) as *const u8), ((b"wlan_crypto_get_peer_fils_aead\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    crypto_priv = ((wlan_get_peer_crypto_obj(peer)) as *mut wlan_crypto_comp_priv);
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_get_peer_fils_aead\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    return (*(crypto_priv)).fils_aead_set;
}

// source line 3930
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_set_peer_fils_aead(mut peer: *mut wlan_objmgr_peer, mut value: u8) {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Input\0".as_ptr()) as *const u8), ((b"wlan_crypto_set_peer_fils_aead\0".as_ptr()) as *const u8));
        return;
    }
    crypto_priv = ((wlan_get_peer_crypto_obj(peer)) as *mut wlan_crypto_comp_priv);
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_set_peer_fils_aead\0".as_ptr()) as *const u8));
        return;
    }
    (*(crypto_priv)).fils_aead_set = value;
}

// source line 3948
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_key_header(mut key: *mut wlan_crypto_key) -> u8 {
    let mut cipher_table: *mut wlan_crypto_cipher = (((*(key)).cipher_table) as *mut wlan_crypto_cipher);
    if !(cipher_table).is_null() {
        return (*(cipher_table)).header;
    } else {
        return (0 as u8);
    }
    0 as u8
}

// source line 3961
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_key_trailer(mut key: *mut wlan_crypto_key) -> u8 {
    let mut cipher_table: *mut wlan_crypto_cipher = (((*(key)).cipher_table) as *mut wlan_crypto_cipher);
    if !(cipher_table).is_null() {
        return (*(cipher_table)).trailer;
    } else {
        return (0 as u8);
    }
    0 as u8
}

// source line 3974
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_key_miclen(mut key: *mut wlan_crypto_key) -> u8 {
    let mut cipher_table: *mut wlan_crypto_cipher = (((*(key)).cipher_table) as *mut wlan_crypto_cipher);
    if !(cipher_table).is_null() {
        return (*(cipher_table)).miclen;
    } else {
        return (0 as u8);
    }
    0 as u8
}

// source line 3987
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_keyid(mut data: *mut u8, mut hdrlen: i32) -> u16 {
    let mut hdr: *mut wlan_frame_hdr = ((data) as *mut wlan_frame_hdr);
    let mut iv: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut stype: u8 = (((((((((*((((&raw mut (*(hdr)).i_fc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((240 as i32)))) >> (((4 as i32)) as u32))) as u8);
    let mut r#type: u8 = (((((((((*((((&raw mut (*(hdr)).i_fc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((12 as i32)))) >> (((2 as i32)) as u32))) as u8);
    if ((((((r#type) as i32)) == ((0 as i32)))) && (((((((((((stype) as i32)) == ((0 as i32)))) || (((((stype) as i32)) == ((2 as i32)))))) || (((((stype) as i32)) == ((1 as i32)))))) || (((((stype) as i32)) == ((3 as i32))))))) {
        return (0 as u16);
    }
    if ((((((*((((&raw mut (*(hdr)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((64 as i32)))) != 0 {
        iv = (data).wrapping_offset((hdrlen) as isize);
        return (((((((((*(iv).wrapping_offset(((3 as i32)) as isize))) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) as u16);
    } else {
        return ((((1 as i32)).wrapping_neg()) as u16);
    }
    0 as u16
}

// source line 4030
unsafe extern "C" fn crypto_plumb_peer_keys(mut vdev: *mut wlan_objmgr_vdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut peer: *mut wlan_objmgr_peer = ((object) as *mut wlan_objmgr_peer);
    let mut psoc: *mut wlan_objmgr_psoc = ((arg) as *mut wlan_objmgr_psoc);
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    let mut i: i32 = 0 as i32;
    if (((((!(!(peer).is_null()))) || ((!(!(vdev).is_null()))))) || ((!(!(psoc).is_null())))) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer or vdev or psoc objects are null!\0".as_ptr()) as *const u8), ((b"crypto_plumb_peer_keys\0".as_ptr()) as *const u8));
        return;
    }
    crypto_params = wlan_crypto_peer_get_comp_params(peer, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"crypto_plumb_peer_keys\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            key = (*((((&raw mut ((*(crypto_priv)).crypto_key).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize));
            if ((!(key).is_null()) && (((((*(key)).valid) as i32)) != 0)) {
                tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
                if (!(!(tx_ops).is_null())) {
                    qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"crypto_plumb_peer_keys\0".as_ptr()) as *const u8));
                    return;
                }
                if (((*(tx_ops)).crypto_tx_ops).setkey).is_some() {
                    ((((*(tx_ops)).crypto_tx_ops).setkey).unwrap_unchecked())(vdev, key, wlan_peer_get_macaddr(peer), wlan_crypto_get_key_type(key));
                }
            }
        }
    }
}

// source line 4076
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_restore_keys(mut vdev: *mut wlan_objmgr_vdev) {
    let mut i: i32 = 0 as i32;
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut macaddr: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (((255 as i32)) as u8);
__init[1] = (((255 as i32)) as u8);
__init[2] = (((255 as i32)) as u8);
__init[3] = (((255 as i32)) as u8);
__init[4] = (((255 as i32)) as u8);
__init[5] = (((255 as i32)) as u8);
__init };
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    pdev = wlan_vdev_get_pdev(vdev);
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_restore_keys\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_restore_keys\0".as_ptr()) as *const u8));
        return;
    }
    if (wlan_vdev_mlme_feat_cap_get(vdev, (((1 as i32)) as u32))) != 0 {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                crypto_params = wlan_crypto_vdev_get_comp_params(vdev, (((&raw mut (crypto_priv))) as *mut *mut wlan_crypto_comp_priv));
                if (!(!(crypto_priv).is_null())) {
                    qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_restore_keys\0".as_ptr()) as *const u8));
                    return;
                }
                key = (*((((&raw mut ((*(crypto_priv)).crypto_key).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize));
                if ((!(key).is_null()) && (((((*(key)).valid) as i32)) != 0)) {
                    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
                    if (!(!(tx_ops).is_null())) {
                        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_restore_keys\0".as_ptr()) as *const u8));
                        return;
                    }
                    if (((*(tx_ops)).crypto_tx_ops).setkey).is_some() {
                        ((((*(tx_ops)).crypto_tx_ops).setkey).unwrap_unchecked())(vdev, key, (((&raw mut (macaddr))) as *mut u8), wlan_crypto_get_key_type(key));
                    }
                }
            }
        }
        wlan_objmgr_iterate_peerobj_list(vdev, Some(crypto_plumb_peer_keys), ((psoc) as *mut core::ffi::c_void), (((19 as i32)) as u32));
    }
}

// source line 4140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_crypto_params_from_rsn_ie(mut crypto_params: *mut wlan_crypto_params, mut ie_ptr: *const u8, mut ie_len: u16) -> u32 {
    let mut rsn_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut status: u32 = 0 as u32;
    qdf_mem_zero(((crypto_params) as *mut core::ffi::c_void), (((280u64)) as u32));
    rsn_ie = wlan_get_rsn_data_from_ie_ptr(ie_ptr, ((ie_len) as i32));
    if (!(!(rsn_ie).is_null())) {
        __qdf_trace_noop((((28 as i32)) as u32), ((b"RSN IE not present\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wlan_crypto_rsnie_check(crypto_params, rsn_ie);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RSN IE check failed\0".as_ptr()) as *const u8), ((b"wlan_get_crypto_params_from_rsn_ie\0".as_ptr()) as *const u8));
        return status;
    }
    return (0 as u32);
}

// source line 4163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_crypto_params_from_wpa_ie(mut crypto_params: *mut wlan_crypto_params, mut ie_ptr: *const u8, mut ie_len: u16) -> u32 {
    let mut wpa_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut wpa_oui: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    qdf_mem_zero(((crypto_params) as *mut core::ffi::c_void), (((280u64)) as u32));
    wpa_oui = (((32657408 as i32)) as u32);
    wpa_ie = wlan_get_vendor_ie_ptr_from_oui((((((((&raw mut (wpa_oui))) as *mut u32)) as *mut u8)) as *const u8), (((4 as i32)) as u8), ie_ptr, ie_len);
    if (!(!(wpa_ie).is_null())) {
        __qdf_trace_noop((((28 as i32)) as u32), ((b"WPA IE not present\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wlan_crypto_wpaie_check(crypto_params, wpa_ie);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WPA IE check failed\0".as_ptr()) as *const u8), ((b"wlan_get_crypto_params_from_wpa_ie\0".as_ptr()) as *const u8));
        return status;
    }
    return (0 as u32);
}

// source line 4191
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_crypto_params_from_wapi_ie(mut crypto_params: *mut wlan_crypto_params, mut ie_ptr: *const u8, mut ie_len: u16) -> u32 {
    let mut wapi_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut status: u32 = 0 as u32;
    qdf_mem_zero(((crypto_params) as *mut core::ffi::c_void), (((280u64)) as u32));
    wapi_ie = wlan_get_ie_ptr_from_eid((((68 as i32)) as u8), ie_ptr, ((ie_len) as i32));
    if (!(!(wapi_ie).is_null())) {
        __qdf_trace_noop((((28 as i32)) as u32), ((b"WAPI ie not present\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wlan_crypto_wapiie_check(crypto_params, wapi_ie);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WAPI IE check failed\0".as_ptr()) as *const u8), ((b"wlan_get_crypto_params_from_wapi_ie\0".as_ptr()) as *const u8));
        return status;
    }
    return (0 as u32);
}

// source line 4214
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_check_rsn_match(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut ie_ptr: *mut u8, mut ie_len: u16, mut peer_crypto_params: *mut wlan_crypto_params) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut r#match: bool = ((1 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_check_rsn_match\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    status = wlan_get_crypto_params_from_rsn_ie(peer_crypto_params, ((ie_ptr) as *const u8), ie_len);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get crypto prarams from RSN IE failed\0".as_ptr()) as *const u8), ((b"wlan_crypto_check_rsn_match\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((19 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_check_rsn_match\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    r#match = wlan_crypto_rsn_info(vdev, peer_crypto_params);
    wlan_objmgr_vdev_release_ref(vdev, (((19 as i32)) as u32));
    return r#match;
}

// source line 4247
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_check_wpa_match(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut ie_ptr: *mut u8, mut ie_len: u16, mut peer_crypto_params: *mut wlan_crypto_params) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut r#match: bool = false;
    let mut status: u32 = 0 as u32;
    '__lbl_send_res: {
        r#match = ((1 as i32)) != 0;
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_check_wpa_match\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((19 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_check_wpa_match\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
        status = wlan_get_crypto_params_from_wpa_ie(peer_crypto_params, ((ie_ptr) as *const u8), ie_len);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get crypto prarams from WPA IE failed\0".as_ptr()) as *const u8), ((b"wlan_crypto_check_wpa_match\0".as_ptr()) as *const u8));
            r#match = ((0 as i32)) != 0;
            break '__lbl_send_res;
        }
        r#match = wlan_crypto_rsn_info(vdev, peer_crypto_params);
    } // label: send_res
    wlan_objmgr_vdev_release_ref(vdev, (((19 as i32)) as u32));
    return r#match;
    false
}

// source line 4284
unsafe extern "C" fn wlan_crypto_merge_prarams(mut dst_params: *mut wlan_crypto_params, mut src_params: *mut wlan_crypto_params) {
    { let __lp = ((&raw mut (*(dst_params)).authmodeset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(src_params)).authmodeset)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(dst_params)).ucastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(src_params)).ucastcipherset)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(dst_params)).mcastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(src_params)).mcastcipherset)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(dst_params)).mgmtcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(src_params)).mgmtcipherset)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(dst_params)).cipher_caps)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(src_params)).cipher_caps)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(dst_params)).key_mgmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(src_params)).key_mgmt)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(dst_params)).rsn_caps)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((*(src_params)).rsn_caps) as i32)) as u16))); *__lp = __nv; __nv };
}

// source line 4297
unsafe extern "C" fn wlan_crypto_reset_prarams(mut params: *mut wlan_crypto_params) {
    (*(params)).authmodeset = (0 as u32);
    (*(params)).ucastcipherset = (0 as u32);
    (*(params)).mcastcipherset = (0 as u32);
    (*(params)).mgmtcipherset = (0 as u32);
    (*(params)).key_mgmt = (0 as u32);
    (*(params)).rsn_caps = (0 as u16);
}

// source line 4308
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_parse_rsnxe_ie(mut rsnxe_ie: *const u8, mut cap_len: *mut u8) -> *const u8 {
    let mut len: u8 = (0 as u8);
    let mut ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut status: u32 = 0 as u32;
    if (!(!(rsnxe_ie).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    }
    ie = rsnxe_ie;
    status = wlan_crypto_get_ie_offset((((&raw mut (ie))) as *mut *const u8), (((&raw mut (len))) as *mut u8), (((244 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    }
    if (!((len) != 0)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    }
    (*(cap_len)) = (((((((*(ie).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((15 as i32)))) as u8);
    return ie;
}

// source line 4331
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_set_vdev_crypto_params_from_ie(mut vdev: *mut wlan_objmgr_vdev, mut ie_ptr: *mut u8, mut ie_len: u16) -> u32 {
    let mut crypto_params: wlan_crypto_params = core::mem::zeroed::<wlan_crypto_params>();
    let mut status: u32 = 0 as u32;
    let mut vdev_crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut send_fail: bool = ((0 as i32)) != 0;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL\0".as_ptr()) as *const u8), ((b"wlan_set_vdev_crypto_params_from_ie\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(!(ie_ptr).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: IE ptr is NULL\0".as_ptr()) as *const u8), ((b"wlan_set_vdev_crypto_params_from_ie\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    crypto_priv = ((wlan_get_vdev_crypto_obj(vdev)) as *mut wlan_crypto_comp_priv);
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_set_vdev_crypto_params_from_ie\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    vdev_crypto_params = (((&raw mut (*(crypto_priv)).crypto_params)) as *mut wlan_crypto_params);
    wlan_crypto_reset_prarams(vdev_crypto_params);
    status = wlan_get_crypto_params_from_rsn_ie((((&raw mut (crypto_params))) as *mut wlan_crypto_params), ((ie_ptr) as *const u8), ie_len);
    if (((0 as u32)) == (status)) {
        wlan_crypto_merge_prarams(vdev_crypto_params, (((&raw mut (crypto_params))) as *mut wlan_crypto_params));
    } else {
        send_fail = ((1 as i32)) != 0;
    }
    status = wlan_get_crypto_params_from_wpa_ie((((&raw mut (crypto_params))) as *mut wlan_crypto_params), ((ie_ptr) as *const u8), ie_len);
    if (((0 as u32)) == (status)) {
        wlan_crypto_merge_prarams(vdev_crypto_params, (((&raw mut (crypto_params))) as *mut wlan_crypto_params));
        send_fail = ((0 as i32)) != 0;
    }
    status = wlan_get_crypto_params_from_wapi_ie((((&raw mut (crypto_params))) as *mut wlan_crypto_params), ((ie_ptr) as *const u8), ie_len);
    if (((0 as u32)) == (status)) {
        wlan_crypto_merge_prarams(vdev_crypto_params, (((&raw mut (crypto_params))) as *mut wlan_crypto_params));
        send_fail = ((0 as i32)) != 0;
    }
    return (((if (((send_fail) as i32)) != 0 { (16 as i32) } else { (0 as i32) })) as u32);
}

// source line 4386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_default_key_idx(mut vdev: *mut wlan_objmgr_vdev, mut igtk: bool) -> i8 {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = ((wlan_get_vdev_crypto_obj(vdev)) as *mut wlan_crypto_comp_priv);
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_get_default_key_idx\0".as_ptr()) as *const u8));
        return (((16 as i32)) as i8);
    }
    if igtk {
        return ((((*(crypto_priv)).crypto_key).def_igtk_tx_keyid) as i8);
    } else {
        return ((((*(crypto_priv)).crypto_key).def_tx_keyid) as i8);
    }
    0 as i8
}

// source line 4403
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_cipher(mut vdev: *mut wlan_objmgr_vdev, mut peer_mac: *const u8, mut pairwise: bool, mut key_index: u8) -> u32 {
    let mut crypto_key: *mut wlan_crypto_key = wlan_crypto_get_key(vdev, peer_mac, key_index);
    if !(crypto_key).is_null() {
        return (*(crypto_key)).cipher_type;
    } else {
        return (((19 as i32)) as u32);
    }
    0 as u32
}

// source line 4416
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_secure_akm_available(mut akm: u32) -> u32 {
    if (!((akm) != 0)) {
        return (((29 as i32)) as u32);
    } else {
        if (((akm) & ((((2097152 as i32)) as u32)))) != 0 {
            return (((21 as i32)) as u32);
        } else {
            if (((akm) & ((((1048576 as i32)) as u32)))) != 0 {
                return (((20 as i32)) as u32);
            } else {
                if (((akm) & ((((524288 as i32)) as u32)))) != 0 {
                    return (((19 as i32)) as u32);
                } else {
                    if (((akm) & ((((262144 as i32)) as u32)))) != 0 {
                        return (((18 as i32)) as u32);
                    } else {
                        if (((akm) & ((((16777216 as i32)) as u32)))) != 0 {
                            return (((24 as i32)) as u32);
                        } else {
                            if (((akm) & ((((131072 as i32)) as u32)))) != 0 {
                                return (((17 as i32)) as u32);
                            } else {
                                if (((akm) & ((((65536 as i32)) as u32)))) != 0 {
                                    return (((16 as i32)) as u32);
                                } else {
                                    if (((akm) & ((((268435456 as i32)) as u32)))) != 0 {
                                        return (((28 as i32)) as u32);
                                    } else {
                                        if (((akm) & ((((134217728 as i32)) as u32)))) != 0 {
                                            return (((27 as i32)) as u32);
                                        } else {
                                            if (((akm) & ((((2048 as i32)) as u32)))) != 0 {
                                                return (((11 as i32)) as u32);
                                            } else {
                                                if (((akm) & ((((1024 as i32)) as u32)))) != 0 {
                                                    return (((10 as i32)) as u32);
                                                } else {
                                                    if (((akm) & ((((4194304 as i32)) as u32)))) != 0 {
                                                        return (((22 as i32)) as u32);
                                                    } else {
                                                        if (((akm) & ((((8388608 as i32)) as u32)))) != 0 {
                                                            return (((23 as i32)) as u32);
                                                        } else {
                                                            if (((akm) & ((((128 as i32)) as u32)))) != 0 {
                                                                return (((7 as i32)) as u32);
                                                            } else {
                                                                if (((akm) & ((((32 as i32)) as u32)))) != 0 {
                                                                    return (((5 as i32)) as u32);
                                                                } else {
                                                                    if (((akm) & ((((1 as i32)) as u32)))) != 0 {
                                                                        return (0 as u32);
                                                                    } else {
                                                                        if (((akm) & ((((33554432 as i32)) as u32)))) != 0 {
                                                                            return (((25 as i32)) as u32);
                                                                        } else {
                                                                            if (((akm) & ((((67108864 as i32)) as u32)))) != 0 {
                                                                                return (((26 as i32)) as u32);
                                                                            } else {
                                                                                if (((akm) & ((((256 as i32)) as u32)))) != 0 {
                                                                                    return (((8 as i32)) as u32);
                                                                                } else {
                                                                                    if (((akm) & ((((64 as i32)) as u32)))) != 0 {
                                                                                        return (((6 as i32)) as u32);
                                                                                    } else {
                                                                                        if (((akm) & ((((2 as i32)) as u32)))) != 0 {
                                                                                            return (((1 as i32)) as u32);
                                                                                        } else {
                                                                                            if (((akm) & ((((4096 as i32)) as u32)))) != 0 {
                                                                                                return (((12 as i32)) as u32);
                                                                                            } else {
                                                                                                if (((akm) & ((((8192 as i32)) as u32)))) != 0 {
                                                                                                    return (((13 as i32)) as u32);
                                                                                                } else {
                                                                                                    if (((akm) & ((((16384 as i32)) as u32)))) != 0 {
                                                                                                        return (((14 as i32)) as u32);
                                                                                                    } else {
                                                                                                        if (((akm) & ((((32768 as i32)) as u32)))) != 0 {
                                                                                                            return (((15 as i32)) as u32);
                                                                                                        } else {
                                                                                                            if (((akm) & ((((512 as i32)) as u32)))) != 0 {
                                                                                                                return (((9 as i32)) as u32);
                                                                                                            } else {
                                                                                                                if (((akm) & ((((8 as i32)) as u32)))) != 0 {
                                                                                                                    return (((3 as i32)) as u32);
                                                                                                                } else {
                                                                                                                    if (((akm) & ((((16 as i32)) as u32)))) != 0 {
                                                                                                                        return (((4 as i32)) as u32);
                                                                                                                    } else {
                                                                                                                        return (((29 as i32)) as u32);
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
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    0 as u32
}

// source line 4481
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_validate_key_params(mut cipher: u32, mut key_index: u8, mut key_len: u8, mut seq_len: u8) -> u32 {
    if (!(is_valid_keyix(((key_index) as u16)))) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Key index %d\0".as_ptr()) as *const u8), ((b"wlan_crypto_validate_key_params\0".as_ptr()) as *const u8), ((key_index) as i32));
        return (((4 as i32)) as u32);
    }
    if ((cipher) == ((((19 as i32)) as u32))) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Cipher %d\0".as_ptr()) as *const u8), ((b"wlan_crypto_validate_key_params\0".as_ptr()) as *const u8), cipher);
        return (((4 as i32)) as u32);
    }
    if (((!(((((((((cipher) == ((((6 as i32)) as u32)))) || (((cipher) == ((((8 as i32)) as u32)))))) || (((cipher) == ((((11 as i32)) as u32)))))) || (((cipher) == ((((12 as i32)) as u32)))))))) && (((((key_index) as i32)) >= ((4 as i32))))) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid key index %d for cipher %d\0".as_ptr()) as *const u8), ((b"wlan_crypto_validate_key_params\0".as_ptr()) as *const u8), ((key_index) as i32), cipher);
        return (((4 as i32)) as u32);
    }
    if ((((key_len) as i32)) > ((48 as i32))) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid key length %d\0".as_ptr()) as *const u8), ((b"wlan_crypto_validate_key_params\0".as_ptr()) as *const u8), ((key_len) as i32));
        return (((4 as i32)) as u32);
    }
    if ((((seq_len) as i32)) > ((16 as i32))) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid seq length %d\0".as_ptr()) as *const u8), ((b"wlan_crypto_validate_key_params\0".as_ptr()) as *const u8), ((seq_len) as i32));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((28 as i32)) as u32), ((b"key: idx:%d, len:%d, seq len:%d\0".as_ptr()) as *const u8), ((key_index) as i32), ((key_len) as i32), ((seq_len) as i32));
    return (0 as u32);
}

// source line 4519
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_save_ml_sta_key(mut psoc: *mut wlan_objmgr_psoc, mut key_index: u8, mut crypto_key: *mut wlan_crypto_key, mut link_addr: *mut qdf_mac_addr, mut link_id: u8) -> u32 {
    let mut crypto_psoc_obj: *mut crypto_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_psoc_priv_obj);
    let mut status: i32 = (0 as i32);
    __qdf_trace_noop((((28 as i32)) as u32), ((b"save crypto key index %d link_id %d link addr %pM\0".as_ptr()) as *const u8), ((key_index) as i32), ((link_id) as i32), (((&raw mut (*(link_addr)).bytes)) as *mut u8));
    if (!(is_valid_keyix(((key_index) as u16)))) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Key index %d\0".as_ptr()) as *const u8), ((b"wlan_crypto_save_ml_sta_key\0".as_ptr()) as *const u8), ((key_index) as i32));
        return (((16 as i32)) as u32);
    }
    crypto_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((14 as i32)) as u32))) as *mut crypto_psoc_priv_obj);
    if (!(!(crypto_psoc_obj).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_psoc_obj NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_save_ml_sta_key\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(crypto_key)).valid = ((1 as i32)) != 0;
    status = ((crypto_add_entry(crypto_psoc_obj, link_id, ((link_addr) as *mut u8), crypto_key, key_index)) as i32);
    if (((0 as i32)) != (status)) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to add crypto entry %d\0".as_ptr()) as *const u8), ((b"wlan_crypto_save_ml_sta_key\0".as_ptr()) as *const u8), status);
        return ((status) as u32);
    }
    (*(crypto_key)).valid = ((1 as i32)) != 0;
    return (0 as u32);
}

// source line 4577
unsafe extern "C" fn wlan_crypto_save_key_at_psoc(mut vdev: *mut wlan_objmgr_vdev, mut peer_mac: *const u8, mut key_index: u8, mut crypto_key: *mut wlan_crypto_key) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut crypto_psoc_obj: *mut crypto_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_psoc_priv_obj);
    let mut link_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut link_id: u8 = (((255 as i32)) as u8);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut status: i32 = (0 as i32);
    psoc = wlan_vdev_get_psoc(vdev);
    crypto_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((14 as i32)) as u32))) as *mut crypto_psoc_priv_obj);
    if (!(!(crypto_psoc_obj).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_psoc_obj NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_save_key_at_psoc\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(is_valid_keyix(((key_index) as u16)))) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Key index %d\0".as_ptr()) as *const u8), ((b"wlan_crypto_save_key_at_psoc\0".as_ptr()) as *const u8), ((key_index) as i32));
        return (((16 as i32)) as u32);
    }
    if wlan_vdev_mlme_is_mlo_vdev(vdev) {
        link_id = wlan_vdev_get_link_id(vdev);
    }
    if !(peer_mac).is_null() {
        peer = wlan_objmgr_get_peer_by_mac(psoc, ((peer_mac) as *mut u8), (((19 as i32)) as u32));
        if !(peer).is_null() {
            if ((wlan_peer_get_peer_type(peer)) == ((((6 as i32)) as u32))) {
                link_addr = ((wlan_peer_get_macaddr(peer)) as *mut qdf_mac_addr);
            }
            wlan_objmgr_peer_release_ref(peer, (((19 as i32)) as u32));
        }
    }
    if (!(!(link_addr).is_null())) {
        link_addr = ((wlan_vdev_mlme_get_linkaddr(vdev)) as *mut qdf_mac_addr);
        if (!(!(link_addr).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link_addr NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_save_key_at_psoc\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
    }
    __qdf_trace_noop((((28 as i32)) as u32), ((b"save crypto key index %d link_id %d link addr %pM\0".as_ptr()) as *const u8), ((key_index) as i32), ((link_id) as i32), (((&raw mut (*(link_addr)).bytes)) as *mut u8));
    status = ((crypto_add_entry(crypto_psoc_obj, link_id, ((link_addr) as *mut u8), crypto_key, key_index)) as i32);
    if (((0 as i32)) != (status)) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to add crypto entry %d\0".as_ptr()) as *const u8), ((b"wlan_crypto_save_key_at_psoc\0".as_ptr()) as *const u8), status);
        return ((status) as u32);
    }
    (*(crypto_key)).valid = ((1 as i32)) != 0;
    return (0 as u32);
}

// source line 4641
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_save_key(mut vdev: *mut wlan_objmgr_vdev, mut peer_mac: *const u8, mut key_index: u8, mut crypto_key: *mut wlan_crypto_key) -> u32 {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut priv_key: *mut wlan_crypto_keys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_keys);
    crypto_priv = ((wlan_get_vdev_crypto_obj(vdev)) as *mut wlan_crypto_comp_priv);
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_save_key\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(is_valid_keyix(((key_index) as u16)))) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Key index %d\0".as_ptr()) as *const u8), ((b"wlan_crypto_save_key\0".as_ptr()) as *const u8), ((key_index) as i32));
        return (((16 as i32)) as u32);
    }
    if wlan_crypto_is_store_in_psoc(vdev) {
        wlan_crypto_save_key_at_psoc(vdev, peer_mac, key_index, crypto_key);
    } else {
        priv_key = (((&raw mut (*(crypto_priv)).crypto_key)) as *mut wlan_crypto_keys);
        if ((((key_index) as i32)) < ((4 as i32))) {
            (*((((&raw mut (*(priv_key)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((key_index) as isize)) = crypto_key;
        } else {
            if is_igtk(((key_index) as u16)) {
                (*((((&raw mut (*(priv_key)).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((((((key_index) as i32)).wrapping_sub((4 as i32)))) as isize)) = crypto_key;
                (*(priv_key)).def_igtk_tx_keyid = ((((((key_index) as i32)).wrapping_sub((4 as i32)))) as u8);
                (*(priv_key)).igtk_key_type = (*(crypto_key)).cipher_type;
            } else {
                (*((((&raw mut (*(priv_key)).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((((((((key_index) as i32)).wrapping_sub((4 as i32)))).wrapping_sub((2 as i32)))) as isize)) = crypto_key;
                (*(priv_key)).def_bigtk_tx_keyid = ((((((((key_index) as i32)).wrapping_sub((4 as i32)))).wrapping_sub((2 as i32)))) as u8);
            }
        }
        (*(crypto_key)).valid = ((1 as i32)) != 0;
    }
    return (0 as u32);
}

// source line 4685
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_ml_sta_link_key(mut psoc: *mut wlan_objmgr_psoc, mut key_index: u8, mut link_addr: *mut qdf_mac_addr, mut link_id: u8) -> *mut wlan_crypto_key {
    let mut crypto_psoc_obj: *mut crypto_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_psoc_priv_obj);
    let mut key_entry: *mut wlan_crypto_key_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry);
    __qdf_trace_noop((((28 as i32)) as u32), ((b"crypto get key index %d link_id %d \0".as_ptr()) as *const u8), ((key_index) as i32), ((link_id) as i32));
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_get_ml_sta_link_key\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    }
    if (!(!(link_addr).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link_addr NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_get_ml_sta_link_key\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    }
    crypto_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((14 as i32)) as u32))) as *mut crypto_psoc_priv_obj);
    if (!(!(crypto_psoc_obj).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_psoc_obj NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_get_ml_sta_link_key\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    }
    key_entry = crypto_hash_find_by_linkid_and_macaddr(crypto_psoc_obj, link_id, ((link_addr) as *mut u8));
    if !(key_entry).is_null() {
        if ((((key_index) as i32)) < ((4 as i32))) {
            return (*((((&raw mut ((*(key_entry)).keys).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((key_index) as isize));
        } else {
            if is_igtk(((key_index) as u16)) {
                return (*((((&raw mut ((*(key_entry)).keys).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((((((key_index) as i32)).wrapping_sub((4 as i32)))) as isize));
            } else {
                return (*((((&raw mut ((*(key_entry)).keys).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((((((((key_index) as i32)).wrapping_sub((4 as i32)))).wrapping_sub((2 as i32)))) as isize));
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
}

// source line 4750
unsafe extern "C" fn wlan_crypto_get_ml_keys_from_index(mut vdev: *mut wlan_objmgr_vdev, mut peer_mac: *const u8, mut key_index: u8) -> *mut wlan_crypto_key {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut crypto_psoc_obj: *mut crypto_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_psoc_priv_obj);
    let mut link_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut key_entry: *mut wlan_crypto_key_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry);
    let mut link_id: u8 = (((255 as i32)) as u8);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    __qdf_trace_noop((((28 as i32)) as u32), ((b"crypto get key index %d\0".as_ptr()) as *const u8), ((key_index) as i32));
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_get_ml_keys_from_index\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    }
    crypto_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((14 as i32)) as u32))) as *mut crypto_psoc_priv_obj);
    if (!(!(crypto_psoc_obj).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_psoc_obj NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_get_ml_keys_from_index\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    }
    if wlan_vdev_mlme_is_mlo_vdev(vdev) {
        link_id = wlan_vdev_get_link_id(vdev);
    }
    if !(peer_mac).is_null() {
        peer = wlan_objmgr_get_peer_by_mac(psoc, ((peer_mac) as *mut u8), (((19 as i32)) as u32));
        if !(peer).is_null() {
            if ((wlan_peer_get_peer_type(peer)) == ((((6 as i32)) as u32))) {
                link_addr = ((wlan_peer_get_macaddr(peer)) as *mut qdf_mac_addr);
            }
            wlan_objmgr_peer_release_ref(peer, (((19 as i32)) as u32));
        }
    }
    if (!(!(link_addr).is_null())) {
        link_addr = ((wlan_vdev_mlme_get_linkaddr(vdev)) as *mut qdf_mac_addr);
        if (!(!(link_addr).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link_addr NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_get_ml_keys_from_index\0".as_ptr()) as *const u8));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
        }
    }
    key_entry = crypto_hash_find_by_linkid_and_macaddr(crypto_psoc_obj, link_id, ((link_addr) as *mut u8));
    if !(key_entry).is_null() {
        if ((((key_index) as i32)) < ((4 as i32))) {
            return (*((((&raw mut ((*(key_entry)).keys).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((key_index) as isize));
        } else {
            if is_igtk(((key_index) as u16)) {
                return (*((((&raw mut ((*(key_entry)).keys).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((((((key_index) as i32)).wrapping_sub((4 as i32)))) as isize));
            } else {
                return (*((((&raw mut ((*(key_entry)).keys).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((((((((key_index) as i32)).wrapping_sub((4 as i32)))).wrapping_sub((2 as i32)))) as isize));
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
}

// source line 4819
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_key(mut vdev: *mut wlan_objmgr_vdev, mut peer_mac: *const u8, mut key_index: u8) -> *mut wlan_crypto_key {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut priv_key: *mut wlan_crypto_keys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_keys);
    crypto_priv = ((wlan_get_vdev_crypto_obj(vdev)) as *mut wlan_crypto_comp_priv);
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_get_key\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    }
    priv_key = (((&raw mut (*(crypto_priv)).crypto_key)) as *mut wlan_crypto_keys);
    if (!(is_valid_keyix(((key_index) as u16)))) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Key index %d\0".as_ptr()) as *const u8), ((b"wlan_crypto_get_key\0".as_ptr()) as *const u8), ((key_index) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    }
    if wlan_crypto_is_store_in_psoc(vdev) {
        return wlan_crypto_get_ml_keys_from_index(vdev, peer_mac, key_index);
    } else {
        if ((((key_index) as i32)) < ((4 as i32))) {
            return (*((((&raw mut (*(priv_key)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((key_index) as isize));
        } else {
            if is_igtk(((key_index) as u16)) {
                return (*((((&raw mut (*(priv_key)).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((((((key_index) as i32)).wrapping_sub((4 as i32)))) as isize));
            } else {
                return (*((((&raw mut (*(priv_key)).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((((((((key_index) as i32)).wrapping_sub((4 as i32)))).wrapping_sub((2 as i32)))) as isize));
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
}

// source line 4855
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_set_key_req(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_crypto_key, mut key_type: u32) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    let mut status: u32 = (((16 as i32)) as u32);
    psoc = wlan_vdev_get_psoc(vdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_set_key_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((!(psoc).is_null()) && ((((*(tx_ops)).crypto_tx_ops).set_key).is_some())) {
        status = ((((*(tx_ops)).crypto_tx_ops).set_key).unwrap_unchecked())(vdev, req, key_type);
    }
    return status;
}

// source line 4878
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_update_set_key_peer(mut vdev: *mut wlan_objmgr_vdev, mut pairwise: bool, mut key_index: u8, mut peer_mac: *mut qdf_mac_addr) {
    let mut crypto_key: *mut wlan_crypto_key = wlan_crypto_get_key(vdev, (((((&raw mut (*(peer_mac)).bytes)) as *mut u8)) as *const u8), key_index);
    if (!(!(crypto_key).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_key not present for key_idx %d\0".as_ptr()) as *const u8), ((b"wlan_crypto_update_set_key_peer\0".as_ptr()) as *const u8), ((key_index) as i32));
        return;
    }
    qdf_mem_copy((((((&raw mut (*(crypto_key)).macaddr)) as *mut u8)) as *mut core::ffi::c_void), ((peer_mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
}

// source line 4896
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_selective_clear_sae_single_pmk_entries(mut vdev: *mut wlan_objmgr_vdev, mut conn_bssid: *mut qdf_mac_addr) {
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut i: i32 = 0 as i32;
    crypto_priv = ((wlan_get_vdev_crypto_obj(vdev)) as *mut wlan_crypto_comp_priv);
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_selective_clear_sae_single_pmk_entries\0".as_ptr()) as *const u8));
        return;
    }
    crypto_params = (((&raw mut (*(crypto_priv)).crypto_params)) as *mut wlan_crypto_params);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            if ((((((*((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize)))).single_pmk_supported) as i32)) != 0) && ((!(qdf_is_macaddr_equal(((conn_bssid) as *const qdf_mac_addr), (((((&raw mut (*((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize)))).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))))) {
                qdf_mem_zero((((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void), (((152u64)) as u32));
                __qdf_mem_free((((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
                (*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_pmksa);
            }
        }
    }
}

// source line 4929
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_set_sae_single_pmk_bss_cap(mut vdev: *mut wlan_objmgr_vdev, mut bssid: *mut qdf_mac_addr, mut single_pmk_capable_bss: bool) {
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut i: i32 = 0 as i32;
    crypto_priv = ((wlan_get_vdev_crypto_obj(vdev)) as *mut wlan_crypto_comp_priv);
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_set_sae_single_pmk_bss_cap\0".as_ptr()) as *const u8));
        return;
    }
    crypto_params = (((&raw mut (*(crypto_priv)).crypto_params)) as *mut wlan_crypto_params);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            if qdf_is_macaddr_equal(((bssid) as *const qdf_mac_addr), (((((&raw mut (*((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize)))).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                (*((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize)))).single_pmk_supported = single_pmk_capable_bss;
            }
        }
    }
}

// source line 4959
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_set_sae_single_pmk_info(mut vdev: *mut wlan_objmgr_vdev, mut roam_sync_pmksa: *mut wlan_crypto_pmksa) {
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut i: i32 = 0 as i32;
    crypto_priv = ((wlan_get_vdev_crypto_obj(vdev)) as *mut wlan_crypto_comp_priv);
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_set_sae_single_pmk_info\0".as_ptr()) as *const u8));
        return;
    }
    crypto_params = (((&raw mut (*(crypto_priv)).crypto_params)) as *mut wlan_crypto_params);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            if (((((((qdf_is_macaddr_equal((((((&raw mut (*(roam_sync_pmksa)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize)))).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0) && (((((*(roam_sync_pmksa)).single_pmk_supported) as i32)) != 0))) && (((((*(roam_sync_pmksa)).pmk_len) as i32)) != 0)) {
                (*((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize)))).single_pmk_supported = (*(roam_sync_pmksa)).single_pmk_supported;
                (*((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize)))).pmk_len = (*(roam_sync_pmksa)).pmk_len;
                qdf_mem_copy((((((&raw mut (*((*((((&raw mut (*(crypto_params)).pmksa)) as *mut *mut wlan_crypto_pmksa)).wrapping_offset((i) as isize)))).pmk)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(roam_sync_pmksa)).pmk)) as *mut u8)) as *const core::ffi::c_void), (((*(roam_sync_pmksa)).pmk_len) as u32));
            }
        }
    }
}

// source line 4996
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_reset_vdev_params(mut vdev: *mut wlan_objmgr_vdev) {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    __qdf_trace_noop((((28 as i32)) as u32), ((b"reset params for vdev %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
    crypto_priv = ((wlan_get_vdev_crypto_obj(vdev)) as *mut wlan_crypto_comp_priv);
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_reset_vdev_params\0".as_ptr()) as *const u8));
        return;
    }
    wlan_crypto_reset_prarams((((&raw mut (*(crypto_priv)).crypto_params)) as *mut wlan_crypto_params));
}

// source line 5012
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_psoc_enable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((*(tx_ops)).crypto_tx_ops).register_events).is_some() {
        return ((((*(tx_ops)).crypto_tx_ops).register_events).unwrap_unchecked())(psoc);
    }
    return (((16 as i32)) as u32);
}

// source line 5028
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_psoc_disable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((*(tx_ops)).crypto_tx_ops).deregister_events).is_some() {
        return ((((*(tx_ops)).crypto_tx_ops).deregister_events).unwrap_unchecked())(psoc);
    }
    return (((16 as i32)) as u32);
}

// source line 5046
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_create_fils_rik(mut rrk: *mut u8, mut rrk_len: u8, mut rik: *mut u8, mut rik_len: *mut u32) -> u32 {
    let mut optional_data: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut label: [u8; 41] = [82u8, 101u8, 45u8, 97u8, 117u8, 116u8, 104u8, 101u8, 110u8, 116u8, 105u8, 99u8, 97u8, 116u8, 105u8, 111u8, 110u8, 32u8, 73u8, 110u8, 116u8, 101u8, 103u8, 114u8, 105u8, 116u8, 121u8, 32u8, 75u8, 101u8, 121u8, 64u8, 105u8, 101u8, 116u8, 102u8, 46u8, 111u8, 114u8, 103u8, 0u8];
    let mut status: u32 = 0 as u32;
    if (((!(!(rrk).is_null()))) || ((!(!(rik).is_null())))) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FILS rrk/rik NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_create_fils_rik\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (optional_data))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((2 as i32)) as u8);
    if ((((rrk_len) as i32)) <= ((0 as i32))) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid r_rk length %d\0".as_ptr()) as *const u8), ((b"wlan_crypto_create_fils_rik\0".as_ptr()) as *const u8), ((rrk_len) as i32));
        return (((16 as i32)) as u32);
    }
    wlan_crypto_put_be16((((((((&raw mut (optional_data))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8), ((rrk_len) as u16));
    status = qdf_default_hmac_sha256_kdf(rrk, ((rrk_len) as u32), (((&raw mut (label))) as *mut u8), (((&raw mut (optional_data))) as *mut u8), (((3u64)) as u32), rik, ((rrk_len) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to create rik\0".as_ptr()) as *const u8), ((b"wlan_crypto_create_fils_rik\0".as_ptr()) as *const u8));
        return status;
    }
    (*(rik_len)) = ((rrk_len) as u32);
    return (0 as u32);
}

// source line 5081
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_set_ltf_keyseed(mut psoc: *mut wlan_objmgr_psoc, mut data: *mut wlan_crypto_ltf_keyseed_data) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_set_ltf_keyseed\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(tx_ops)).crypto_tx_ops).set_ltf_keyseed).is_some() {
        status = ((((*(tx_ops)).crypto_tx_ops).set_ltf_keyseed).unwrap_unchecked())(psoc, data);
    }
    return status;
}

// source line 5101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_vdev_set_param(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut param_id: u32, mut param_value: u32) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_vdev_set_param\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(tx_ops)).crypto_tx_ops).set_vdev_param).is_some() {
        status = ((((*(tx_ops)).crypto_tx_ops).set_vdev_param).unwrap_unchecked())(psoc, vdev_id, param_id, param_value);
    }
    return status;
}

