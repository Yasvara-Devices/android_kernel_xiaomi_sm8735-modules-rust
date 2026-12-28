// ===========================================================================
// LAYER 1: Module Core Logic — wlan_nl_to_crypto_params
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/crypto/src/wlan_nl_to_crypto_params.c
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
    pub static osif_auth_type_crypto_mapping: [u32; 11] = unsafe { { let mut __init: [u32; 11] = core::mem::zeroed();
__init[10] = (((4 as i32)) as u32);
__init[0] = (((1 as i32)) as u32);
__init[2] = (((1 as i32)) as u32);
__init[1] = (((2 as i32)) as u32);
__init[3] = (((3 as i32)) as u32);
__init[5] = (((10 as i32)) as u32);
__init[4] = (((9 as i32)) as u32);
__init } };
    pub static osif_akm_type_crypto_mapping: [osif_akm_type_crypto_mapping; 20] = unsafe { { let mut __init: [osif_akm_type_crypto_mapping; 20] = core::mem::zeroed();
__init[0].akm_suite = (((1027073 as i32)) as u32);
__init[0].akm_type_crypto = (0 as u32);
__init[1].akm_suite = (((1027074 as i32)) as u32);
__init[1].akm_type_crypto = (((1 as i32)) as u32);
__init[2].akm_suite = (((1027077 as i32)) as u32);
__init[2].akm_type_crypto = (((7 as i32)) as u32);
__init[3].akm_suite = (((1027078 as i32)) as u32);
__init[3].akm_type_crypto = (((8 as i32)) as u32);
__init[4].akm_suite = (((1027080 as i32)) as u32);
__init[4].akm_type_crypto = (((10 as i32)) as u32);
__init[5].akm_suite = (((1027081 as i32)) as u32);
__init[5].akm_type_crypto = (((11 as i32)) as u32);
__init[6].akm_suite = (((1027075 as i32)) as u32);
__init[6].akm_type_crypto = (((5 as i32)) as u32);
__init[7].akm_suite = (((1027076 as i32)) as u32);
__init[7].akm_type_crypto = (((6 as i32)) as u32);
__init[8].akm_suite = (((4232704 as i32)) as u32);
__init[8].akm_type_crypto = (((14 as i32)) as u32);
__init[9].akm_suite = (((1349491201 as i32)) as u32);
__init[9].akm_type_crypto = (((15 as i32)) as u32);
__init[10].akm_suite = (((1027083 as i32)) as u32);
__init[10].akm_type_crypto = (((16 as i32)) as u32);
__init[11].akm_suite = (((1027084 as i32)) as u32);
__init[11].akm_type_crypto = (((17 as i32)) as u32);
__init[12].akm_suite = (((1027086 as i32)) as u32);
__init[12].akm_type_crypto = (((18 as i32)) as u32);
__init[13].akm_suite = (((1027087 as i32)) as u32);
__init[13].akm_type_crypto = (((19 as i32)) as u32);
__init[14].akm_suite = (((1027088 as i32)) as u32);
__init[14].akm_type_crypto = (((20 as i32)) as u32);
__init[15].akm_suite = (((1027089 as i32)) as u32);
__init[15].akm_type_crypto = (((21 as i32)) as u32);
__init[16].akm_suite = (((1027090 as i32)) as u32);
__init[16].akm_type_crypto = (((22 as i32)) as u32);
__init[17].akm_suite = (((1349491202 as i32)) as u32);
__init[17].akm_type_crypto = (((23 as i32)) as u32);
__init[18].akm_suite = (((1027096 as i32)) as u32);
__init[18].akm_type_crypto = (((27 as i32)) as u32);
__init[19].akm_suite = (((1027097 as i32)) as u32);
__init[19].akm_type_crypto = (((28 as i32)) as u32);
__init } };
    pub static osif_cipher_crypto_mapping: [osif_cipher_crypto_mapping; 13] = unsafe { { let mut __init: [osif_cipher_crypto_mapping; 13] = core::mem::zeroed();
__init[0].cipher_suite = (((1 as i32)) as u32);
__init[0].cipher_crypto = (((17 as i32)) as u32);
__init[0].cipher_len = (0 as u32);
__init[1].cipher_suite = (((1027073 as i32)) as u32);
__init[1].cipher_crypto = (((15 as i32)) as u32);
__init[1].cipher_len = (((5 as i32)) as u32);
__init[2].cipher_suite = (((1027074 as i32)) as u32);
__init[2].cipher_crypto = (((1 as i32)) as u32);
__init[2].cipher_len = (((32 as i32)) as u32);
__init[3].cipher_suite = (((1027076 as i32)) as u32);
__init[3].cipher_crypto = (((3 as i32)) as u32);
__init[3].cipher_len = (((16 as i32)) as u32);
__init[4].cipher_suite = (((1027077 as i32)) as u32);
__init[4].cipher_crypto = (((16 as i32)) as u32);
__init[4].cipher_len = (((13 as i32)) as u32);
__init[5].cipher_suite = (((1027080 as i32)) as u32);
__init[5].cipher_crypto = (((9 as i32)) as u32);
__init[5].cipher_len = (((16 as i32)) as u32);
__init[6].cipher_suite = (((1027081 as i32)) as u32);
__init[6].cipher_crypto = (((10 as i32)) as u32);
__init[6].cipher_len = (((32 as i32)) as u32);
__init[7].cipher_suite = (((1027082 as i32)) as u32);
__init[7].cipher_crypto = (((7 as i32)) as u32);
__init[7].cipher_len = (((32 as i32)) as u32);
__init[8].cipher_suite = (((1027078 as i32)) as u32);
__init[8].cipher_crypto = (((6 as i32)) as u32);
__init[8].cipher_len = (((16 as i32)) as u32);
__init[9].cipher_suite = (((1027083 as i32)) as u32);
__init[9].cipher_crypto = (((11 as i32)) as u32);
__init[9].cipher_len = (((16 as i32)) as u32);
__init[10].cipher_suite = (((1027084 as i32)) as u32);
__init[10].cipher_crypto = (((12 as i32)) as u32);
__init[10].cipher_len = (((32 as i32)) as u32);
__init[11].cipher_suite = (((1027085 as i32)) as u32);
__init[11].cipher_crypto = (((8 as i32)) as u32);
__init[11].cipher_len = (((32 as i32)) as u32);
__init[12].cipher_suite = (((1339905 as i32)) as u32);
__init[12].cipher_crypto = (((4 as i32)) as u32);
__init[12].cipher_len = (((32 as i32)) as u32);
__init } };
}
use __globals::osif_auth_type_crypto_mapping;
use __globals::osif_akm_type_crypto_mapping;
use __globals::osif_cipher_crypto_mapping;

// source line 295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_nl_to_crypto_auth_type(mut auth_type: u32) -> u32 {
    let mut crypto_auth_type: u32 = (0 as u32);
    if ((((auth_type) < ((0 as u32)))) || (((((auth_type) as u64)) >= ((11 as u64))))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unknown type: %d\0".as_ptr()) as *const u8), ((b"osif_nl_to_crypto_auth_type\0".as_ptr()) as *const u8), auth_type);
        return crypto_auth_type;
    }
    crypto_auth_type = (*((((&raw const (osif_auth_type_crypto_mapping))) as *const u32)).wrapping_offset((auth_type) as isize));
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Auth type, NL: %d, crypto: %d\0".as_ptr()) as *const u8), auth_type, crypto_auth_type);
    return crypto_auth_type;
}

// source line 313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_nl_to_crypto_akm_type(mut key_mgmt: u32) -> u32 {
    let mut index: u8 = 0 as u8;
    let mut crypto_akm_type: u32 = (((2 as i32)) as u32);
    let mut akm_type_crypto_exist: bool = ((0 as i32)) != 0;
    {
        index = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((((index) as u64)) < ((20 as u64)))) { break '__kf_loop_1; }
            if ((((*((((&raw const (osif_akm_type_crypto_mapping))) as *const osif_akm_type_crypto_mapping)).wrapping_offset((index) as isize))).akm_suite) == (key_mgmt)) {
                crypto_akm_type = ((*((((&raw const (osif_akm_type_crypto_mapping))) as *const osif_akm_type_crypto_mapping)).wrapping_offset((index) as isize))).akm_type_crypto;
                akm_type_crypto_exist = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(akm_type_crypto_exist)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unknown type: %d\0".as_ptr()) as *const u8), ((b"osif_nl_to_crypto_akm_type\0".as_ptr()) as *const u8), key_mgmt);
    } else {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Akm suite, NL: %d, crypto: %d\0".as_ptr()) as *const u8), key_mgmt, crypto_akm_type);
    }
    return crypto_akm_type;
}

// source line 338
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_nl_to_crypto_cipher_type(mut cipher: u32) -> u32 {
    let mut index: u8 = 0 as u8;
    let mut cipher_crypto_exist: bool = ((0 as i32)) != 0;
    let mut crypto_cipher_type: u32 = (((17 as i32)) as u32);
    {
        index = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((((index) as u64)) < ((13 as u64)))) { break '__kf_loop_1; }
            if ((((*((((&raw const (osif_cipher_crypto_mapping))) as *const osif_cipher_crypto_mapping)).wrapping_offset((index) as isize))).cipher_suite) == (cipher)) {
                crypto_cipher_type = ((*((((&raw const (osif_cipher_crypto_mapping))) as *const osif_cipher_crypto_mapping)).wrapping_offset((index) as isize))).cipher_crypto;
                cipher_crypto_exist = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(cipher_crypto_exist)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unknown type: %d\0".as_ptr()) as *const u8), ((b"osif_nl_to_crypto_cipher_type\0".as_ptr()) as *const u8), cipher);
        return (((19 as i32)) as u32);
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Cipher suite, NL: %d, crypto: %d\0".as_ptr()) as *const u8), cipher, crypto_cipher_type);
    return crypto_cipher_type;
}

// source line 364
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_nl_to_crypto_cipher_len(mut cipher: u32) -> i32 {
    let mut index: u8 = 0 as u8;
    {
        index = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((((index) as u64)) < ((13 as u64)))) { break '__kf_loop_1; }
            if ((((*((((&raw const (osif_cipher_crypto_mapping))) as *const osif_cipher_crypto_mapping)).wrapping_offset((index) as isize))).cipher_suite) == (cipher)) {
                return ((((*((((&raw const (osif_cipher_crypto_mapping))) as *const osif_cipher_crypto_mapping)).wrapping_offset((index) as isize))).cipher_len) as i32);
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

