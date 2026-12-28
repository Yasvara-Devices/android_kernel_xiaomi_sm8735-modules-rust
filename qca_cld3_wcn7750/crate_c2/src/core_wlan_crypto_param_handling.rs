// ===========================================================================
// LAYER 1: Module Core Logic — wlan_crypto_param_handling
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/src/wlan_crypto_param_handling.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 40
unsafe extern "C" fn cipher2cap(mut cipher: i32) -> u32 {
    match ((cipher) as i128) {
        0 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        15 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        16 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((11 as i32)) as u32);
        },
        13 => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
        14 => '__kf_sw_1: {
            return (((16 as i32)) as u32);
        },
        _ => {}
    }
    return (0 as u32);
}

// source line 60
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_set_authmode(mut crypto_params: *mut wlan_crypto_params, mut authmode: u32) -> u32 {
    (*(crypto_params)).authmodeset = authmode;
    return (0 as u32);
}

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_authmode(mut crypto_params: *mut wlan_crypto_params) -> i32 {
    return (((*(crypto_params)).authmodeset) as i32);
}

// source line 72
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_set_mcastcipher(mut crypto_params: *mut wlan_crypto_params, mut cipher: u32) -> u32 {
    let mut i: u16 = 0 as u16;
    let mut cap: u32 = 0 as u32;
    let mut status: u32 = (((4 as i32)) as u32);
    (*(crypto_params)).mcastcipherset = (0 as u32);
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((18 as i32)))) { break '__kf_loop_1; }
            if (((cipher) & ((((((1 as i32)) << ((((i) as i32)) as u32))) as u32)))) != 0 {
                cap = cipher2cap(((i) as i32));
                if (((cap) != 0) && (((((*(crypto_params)).cipher_caps) & ((((((1 as i32)) << ((cap) as u32))) as u32)))) != 0)) {
                    { let __lp = ((&raw mut (*(crypto_params)).mcastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((i) as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                    status = (0 as u32);
                }
            }
            { let __old = cipher; let __nv = (__old & ((((!((((1 as i32)) << ((((i) as i32)) as u32))))) as u32))); cipher = __nv; __nv };
        }
    }
    return status;
}

// source line 94
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_mcastcipher(mut crypto_params: *mut wlan_crypto_params) -> i32 {
    return (((*(crypto_params)).mcastcipherset) as i32);
}

// source line 99
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_set_ucastciphers(mut crypto_params: *mut wlan_crypto_params, mut cipher: u32) -> u32 {
    let mut i: u16 = 0 as u16;
    let mut cap: u32 = 0 as u32;
    let mut status: u32 = (((4 as i32)) as u32);
    (*(crypto_params)).ucastcipherset = (0 as u32);
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((18 as i32)))) { break '__kf_loop_1; }
            if (((cipher) & ((((((1 as i32)) << ((((i) as i32)) as u32))) as u32)))) != 0 {
                cap = cipher2cap(((i) as i32));
                if (((cap) != 0) && (((((*(crypto_params)).cipher_caps) & ((((((1 as i32)) << ((cap) as u32))) as u32)))) != 0)) {
                    { let __lp = ((&raw mut (*(crypto_params)).ucastcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((i) as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                    status = (0 as u32);
                }
            }
            { let __old = cipher; let __nv = (__old & ((((!((((1 as i32)) << ((((i) as i32)) as u32))))) as u32))); cipher = __nv; __nv };
        }
    }
    return status;
}

// source line 123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_ucastciphers(mut crypto_params: *mut wlan_crypto_params) -> i32 {
    return (((*(crypto_params)).ucastcipherset) as i32);
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_set_mgmtcipher(mut crypto_params: *mut wlan_crypto_params, mut ciphers: u32) -> u32 {
    let mut i: u16 = 0 as u16;
    (*(crypto_params)).mgmtcipherset = (0 as u32);
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((18 as i32)))) { break '__kf_loop_1; }
            if (((((ciphers) & ((((((1 as i32)) << ((((i) as i32)) as u32))) as u32)))) != 0) && (((((((((((i) as i32)) == ((6 as i32)))) || (((((i) as i32)) == ((8 as i32)))))) || (((((i) as i32)) == ((11 as i32)))))) || (((((i) as i32)) == ((12 as i32))))))) {
                { let __lp = ((&raw mut (*(crypto_params)).mgmtcipherset)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((i) as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
        }
    }
    return (0 as u32);
}

// source line 144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_mgmtciphers(mut crypto_params: *mut wlan_crypto_params) -> i32 {
    return (((*(crypto_params)).mgmtcipherset) as i32);
}

// source line 149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_set_cipher_cap(mut crypto_params: *mut wlan_crypto_params, mut value: u32) -> u32 {
    (*(crypto_params)).cipher_caps = value;
    return (0 as u32);
}

// source line 158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_cipher_cap(mut crypto_params: *mut wlan_crypto_params) -> i32 {
    return (((*(crypto_params)).cipher_caps) as i32);
}

// source line 163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_set_rsn_cap(mut crypto_params: *mut wlan_crypto_params, mut value: u32) -> u32 {
    (*(crypto_params)).rsn_caps = ((value) as u16);
    return (0 as u32);
}

// source line 172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_set_rsnx_cap(mut crypto_params: *mut wlan_crypto_params, mut value: u32) -> u32 {
    (*(crypto_params)).rsnx_caps = value;
    return (0 as u32);
}

// source line 181
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_rsn_cap(mut crypto_params: *mut wlan_crypto_params) -> i32 {
    return (((*(crypto_params)).rsn_caps) as i32);
}

// source line 186
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_set_key_mgmt(mut crypto_params: *mut wlan_crypto_params, mut value: u32) -> u32 {
    (*(crypto_params)).key_mgmt = value;
    return (0 as u32);
}

// source line 195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_key_mgmt(mut crypto_params: *mut wlan_crypto_params) -> i32 {
    return (((*(crypto_params)).key_mgmt) as i32);
}

// source line 200
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_set_random_pmkid(mut crypto_params: *mut wlan_crypto_params, mut value: u32) -> u32 {
    (*(crypto_params)).random_pmkid_cnt = ((value) as u8);
    return (0 as u32);
}

// source line 209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_get_random_pmkid(mut crypto_params: *mut wlan_crypto_params) -> i32 {
    return (((*(crypto_params)).random_pmkid_cnt) as i32);
}

