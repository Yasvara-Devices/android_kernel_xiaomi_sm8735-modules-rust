// ===========================================================================
// LAYER 1: Module Core Logic — lim_process_fils
// Source: qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_process_fils.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 51
unsafe extern "C" fn lim_fils_data_dump(mut r#type: *mut u8, mut data: *mut u8, mut len: u32) {
}

// source line 61
unsafe extern "C" fn lim_get_crypto_digest_len(mut r#type: *mut u8) -> i32 {
    if (!((strcmp(((r#type) as *const u8), ((b"hmac(sha384)\0".as_ptr()) as *const u8))) != 0)) {
        return (48 as i32);
    } else {
        if (!((strcmp(((r#type) as *const u8), ((b"hmac(sha256)\0".as_ptr()) as *const u8))) != 0)) {
            return (32 as i32);
        }
    }
    return (0 as i32);
}

// source line 78
unsafe extern "C" fn lim_get_auth_tag_len(mut crypto_suite: u32) -> i32 {
    match ((crypto_suite) as i128) {
        1 => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
        2 => '__kf_sw_1: {
            return (16 as i32);
        },
        3 => '__kf_sw_1: {
            return (32 as i32);
        },
        _ => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 99
unsafe extern "C" fn lim_get_hash_crypto_type(mut akm: u8) -> *mut u8 {
    match ((((akm) as i32)) as i128) {
        19 | 21 => '__kf_sw_1: {
            return ((b"sha384\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"sha256\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 124
unsafe extern "C" fn lim_get_hmac_crypto_type(mut akm: u8) -> *mut u8 {
    match ((((akm) as i32)) as i128) {
        19 | 21 => '__kf_sw_1: {
            return ((b"hmac(sha384)\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"hmac(sha256)\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 151
unsafe extern "C" fn lim_get_Q_length(mut akm_type: i32) -> u8 {
    match ((akm_type) as i128) {
        20 => '__kf_sw_1: {
            return (((32 as i32)) as u8);
        },
        21 => '__kf_sw_1: {
            return (((48 as i32)) as u8);
        },
        _ => '__kf_sw_1: {
            return (0 as u8);
        },
    }
    0 as u8
}

// source line 169
unsafe extern "C" fn lim_get_pmk_length(mut akm_type: i32) -> u8 {
    match ((akm_type) as i128) {
        18 | 20 => '__kf_sw_1: {
            return (((32 as i32)) as u8);
        },
        19 | 21 => '__kf_sw_1: {
            return (((48 as i32)) as u8);
        },
        _ => '__kf_sw_1: {
            return (((32 as i32)) as u8);
        },
    }
    0 as u8
}

// source line 191
unsafe extern "C" fn lim_get_fils_ft_length(mut akm_type: i32) -> u8 {
    match ((akm_type) as i128) {
        20 => '__kf_sw_1: {
            return (((32 as i32)) as u8);
        },
        21 => '__kf_sw_1: {
            return (((48 as i32)) as u8);
        },
        _ => '__kf_sw_1: {
            return (0 as u8);
        },
    }
    0 as u8
}

// source line 209
unsafe extern "C" fn lim_get_kek_len(mut akm: u8) -> u8 {
    match ((((akm) as i32)) as i128) {
        19 | 21 => '__kf_sw_1: {
            return (((64 as i32)) as u8);
        },
        18 | 20 => '__kf_sw_1: {
            return (((32 as i32)) as u8);
        },
        _ => '__kf_sw_1: {
            return (((32 as i32)) as u8);
        },
    }
    0 as u8
}

// source line 229
unsafe extern "C" fn lim_get_tk_len(mut cypher_suite: i32) -> u8 {
    match ((cypher_suite) as i128) {
        3 => '__kf_sw_1: {
            return (((32 as i32)) as u8);
        },
        4 => '__kf_sw_1: {
            return (((16 as i32)) as u8);
        },
        6 => '__kf_sw_1: {
            return (((32 as i32)) as u8);
        },
        _ => '__kf_sw_1: {
            return (0 as u8);
        },
    }
    0 as u8
}

// source line 249
unsafe extern "C" fn lim_get_ick_len(mut akm: u8) -> i32 {
    match ((((akm) as i32)) as i128) {
        19 | 21 => '__kf_sw_1: {
            return (48 as i32);
        },
        _ => '__kf_sw_1: {
            return (32 as i32);
        },
    }
    0 as i32
}

// source line 276
unsafe extern "C" fn lim_get_key_from_prf(mut r#type: *mut u8, mut secret: *mut u8, mut secret_len: u32, mut label: *mut u8, mut optional_data: *mut u8, mut optional_data_len: u32, mut key: *mut u8, mut keylen: u32) -> u32 {
    let mut count: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    let mut addr: [*mut u8; 4] = core::mem::zeroed::<[*mut u8; 4]>();
    let mut len: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut key_bit_length: u16 = ((((keylen).wrapping_mul((((8 as i32)) as u32)))) as u16);
    let mut key_length: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    let mut i: u32 = (0 as u32);
    let mut remain_len: u32 = 0 as u32;
    let mut iteration: u16 = 0 as u16;
    let mut crypto_digest_len: u8 = ((lim_get_crypto_digest_len(r#type)) as u8);
    let mut tmp_hash: [u8; 48] = { let mut __init: [u8; 48] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if (!((crypto_digest_len) != 0)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Incorrect crypto length\0".as_ptr()) as *const u8), ((b"lim_get_key_from_prf\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (addr))) as *mut *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((&raw mut (count))) as *mut u8);
    (*((((&raw mut (len))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((2u64)) as u32);
    (*((((&raw mut (addr))) as *mut *mut u8)).wrapping_offset(((1 as i32)) as isize)) = label;
    (*((((&raw mut (len))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((strlen(((label) as *const u8))) as u32);
    (*((((&raw mut (addr))) as *mut *mut u8)).wrapping_offset(((2 as i32)) as isize)) = optional_data;
    (*((((&raw mut (len))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = optional_data_len;
    qdf_mem_copy((((((&raw mut (key_length))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (key_bit_length))) as *mut u16)) as *const core::ffi::c_void), (((2u64)) as u32));
    (*((((&raw mut (addr))) as *mut *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((&raw mut (key_length))) as *mut u8);
    (*((((&raw mut (len))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (((2u64)) as u32);
    {
        iteration = (((1 as i32)) as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = iteration; let __nv = (__old).wrapping_add(1); iteration = __nv; __old }; }
            if !(((i) < (keylen))) { break '__kf_loop_1; }
            remain_len = ((keylen).wrapping_sub(i));
            qdf_mem_copy((((((&raw mut (count))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (iteration))) as *mut u16)) as *const core::ffi::c_void), (((2u64)) as u32));
            if ((remain_len) >= (((crypto_digest_len) as u32))) {
                remain_len = ((crypto_digest_len) as u32);
            }
            if ((qdf_get_hmac_hash(r#type, secret, secret_len, (((4 as i32)) as u8), (((&raw mut (addr))) as *mut *mut u8), (((&raw mut (len))) as *mut u32), (((((&raw mut (tmp_hash))) as *mut u8)) as *mut i8))) < ((0 as i32))) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: qdf_get_hmac_hash failed\0".as_ptr()) as *const u8), ((b"lim_get_key_from_prf\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            qdf_mem_copy(((((((key).wrapping_offset((i) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (tmp_hash))) as *mut u8)) as *const core::ffi::c_void), remain_len);
            { let __old = i; let __nv = __old.wrapping_add(((crypto_digest_len) as u32)); i = __nv; __nv };
        }
    }
    return (0 as u32);
}

// source line 335
unsafe extern "C" fn lim_process_fils_eap_tlv(mut pe_session: *mut pe_session, mut wrapped_data: *mut u8, mut data_len: u32) -> u32 {
    let mut tlv: *mut fils_eap_tlv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fils_eap_tlv);
    let mut auth_info: *mut fils_auth_rsp_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fils_auth_rsp_info);
    let mut auth_tag_len: u8 = 0 as u8;
    auth_info = (((&raw mut (*((*(pe_session)).fils_info)).auth_info)) as *mut fils_auth_rsp_info);
    auth_tag_len = ((lim_get_auth_tag_len((((2 as i32)) as u32))) as u8);
    '__kf_loop_1: while ((data_len) > (((((((auth_tag_len) as i32)).wrapping_add((1 as i32)))) as u32))) {
        tlv = ((wrapped_data) as *mut fils_eap_tlv);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"tlv type %x len %u total %u\0".as_ptr()) as *const u8), (((*(tlv)).r#type) as i32), (((*(tlv)).length) as i32), data_len);
        if (((((*(tlv)).length) as u32)) > (((data_len).wrapping_sub((((2 as i32)) as u32))))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tlv len %d greater data_len %d\0".as_ptr()) as *const u8), ((b"lim_process_fils_eap_tlv\0".as_ptr()) as *const u8), (((*(tlv)).length) as i32), data_len);
            return (0 as u32);
        }
        match (((((*(tlv)).r#type) as i32)) as i128) {
            1 => '__kf_sw_2: {
                (*(auth_info)).keyname = ((__qdf_mem_malloc((((*(tlv)).length) as u64), ((b"lim_process_fils_eap_tlv\0".as_ptr()) as *const u8), (((360 as i32)) as u32))) as *mut u8);
                if (!(!((*(auth_info)).keyname).is_null())) {
                    return (0 as u32);
                }
                qdf_mem_copy((((*(auth_info)).keyname) as *mut core::ffi::c_void), (((((&raw mut (*(tlv)).data)) as *mut u8)) as *const core::ffi::c_void), (((*(tlv)).length) as u32));
                (*(auth_info)).keylength = (*(tlv)).length;
                { let __old = data_len; let __nv = __old.wrapping_sub((((((((*(tlv)).length) as i32)).wrapping_add((2 as i32)))) as u32)); data_len = __nv; __nv };
                { let __old = wrapped_data; let __nv = __old.wrapping_offset(((((((*(tlv)).length) as i32)).wrapping_add((2 as i32)))) as isize); wrapped_data = __nv; __nv };
                break '__kf_sw_2;
            },
            2 => '__kf_sw_2: {
                (*(auth_info)).r_rk_lifetime = lim_get_u32((((&raw mut (*(tlv)).data)) as *mut u8));
                { let __old = data_len; let __nv = __old.wrapping_sub((((((((*(tlv)).length) as i32)).wrapping_add((2 as i32)))) as u32)); data_len = __nv; __nv };
                { let __old = wrapped_data; let __nv = __old.wrapping_offset(((((((*(tlv)).length) as i32)).wrapping_add((2 as i32)))) as isize); wrapped_data = __nv; __nv };
                break '__kf_sw_2;
            },
            3 => '__kf_sw_2: {
                (*(auth_info)).r_msk_lifetime = lim_get_u32((((&raw mut (*(tlv)).data)) as *mut u8));
                { let __old = data_len; let __nv = __old.wrapping_sub((((((((*(tlv)).length) as i32)).wrapping_add((2 as i32)))) as u32)); data_len = __nv; __nv };
                { let __old = wrapped_data; let __nv = __old.wrapping_offset(((((((*(tlv)).length) as i32)).wrapping_add((2 as i32)))) as isize); wrapped_data = __nv; __nv };
                break '__kf_sw_2;
            },
            4 => '__kf_sw_2: {
                (*(auth_info)).domain_name = ((__qdf_mem_malloc((((*(tlv)).length) as u64), ((b"lim_process_fils_eap_tlv\0".as_ptr()) as *const u8), (((383 as i32)) as u32))) as *mut u8);
                if (!(!((*(auth_info)).domain_name).is_null())) {
                    return (0 as u32);
                }
                qdf_mem_copy((((*(auth_info)).domain_name) as *mut core::ffi::c_void), (((((&raw mut (*(tlv)).data)) as *mut u8)) as *const core::ffi::c_void), (((*(tlv)).length) as u32));
                (*(auth_info)).domain_len = (*(tlv)).length;
                { let __old = data_len; let __nv = __old.wrapping_sub((((((((*(tlv)).length) as i32)).wrapping_add((2 as i32)))) as u32)); data_len = __nv; __nv };
                { let __old = wrapped_data; let __nv = __old.wrapping_offset(((((((*(tlv)).length) as i32)).wrapping_add((2 as i32)))) as isize); wrapped_data = __nv; __nv };
                break '__kf_sw_2;
            },
            5 | 6 => '__kf_sw_2: {
                { let __old = data_len; let __nv = __old.wrapping_sub((((((((*(tlv)).length) as i32)).wrapping_add((2 as i32)))) as u32)); data_len = __nv; __nv };
                { let __old = wrapped_data; let __nv = __old.wrapping_offset(((((((*(tlv)).length) as i32)).wrapping_add((2 as i32)))) as isize); wrapped_data = __nv; __nv };
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"Unknown type\0".as_ptr()) as *const u8));
                return data_len;
            },
        }
    }
    return data_len;
}

// source line 420
unsafe extern "C" fn lim_generate_key_data(mut fils_info: *mut pe_fils_session, mut key_label: *mut u8, mut data: *mut u8, mut data_len: u32, mut key_data: *mut u8, mut key_data_len: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    if (!(!(fils_info).is_null())) {
        return (((16 as i32)) as u32);
    }
    status = lim_get_key_from_prf(lim_get_hmac_crypto_type((*(fils_info)).akm), (*(fils_info)).fils_pmk, (((*(fils_info)).fils_pmk_len) as u32), key_label, data, data_len, key_data, key_data_len);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to generate keydata\0".as_ptr()) as *const u8), ((b"lim_generate_key_data\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 447
unsafe extern "C" fn lim_generate_ap_key_auth(mut pe_session: *mut pe_session, mut peer_mac_addr: *mut u8) -> u32 {
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut addr: [*mut u8; 1] = core::mem::zeroed::<[*mut u8; 1]>();
    let mut len: u32 = 0 as u32;
    let mut fils_info: *mut pe_fils_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_fils_session);
    let mut data: [u8; 44] = { let mut __init: [u8; 44] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    fils_info = lim_get_fils_info(pe_session, peer_mac_addr);
    if (!(!(fils_info).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fils_info\0".as_ptr()) as *const u8), ((b"lim_generate_ap_key_auth\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    len = (((44 as i32)) as u32);
    (*((((&raw mut (addr))) as *mut *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((&raw mut (data))) as *mut u8);
    buf = (((&raw mut (data))) as *mut u8);
    if (((*(pe_session)).limSystemRole) == ((((1 as i32)) as u32))) {
        qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).fils_nonce)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
        { let __old = buf; let __nv = __old.wrapping_offset(((16 as i32)) as isize); buf = __nv; __nv };
        qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut ((*(fils_info)).auth_info).fils_nonce)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
    } else {
        qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut ((*(fils_info)).auth_info).fils_nonce)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
        { let __old = buf; let __nv = __old.wrapping_offset(((16 as i32)) as isize); buf = __nv; __nv };
        qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).fils_nonce)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
    }
    { let __old = buf; let __nv = __old.wrapping_offset(((16 as i32)) as isize); buf = __nv; __nv };
    qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut (*(pe_session)).bssId)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    { let __old = buf; let __nv = __old.wrapping_offset(((6 as i32)) as isize); buf = __nv; __nv };
    if (((*(pe_session)).limSystemRole) == ((((1 as i32)) as u32))) {
        qdf_mem_copy(((buf) as *mut core::ffi::c_void), ((peer_mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    } else {
        qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut (*(pe_session)).self_mac_addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    }
    { let __old = buf; let __nv = __old.wrapping_offset(((6 as i32)) as isize); buf = __nv; __nv };
    if ((qdf_get_hmac_hash(lim_get_hmac_crypto_type((*(fils_info)).akm), (((&raw mut (*(fils_info)).ick)) as *mut u8), (((*(fils_info)).ick_len) as u32), (((1 as i32)) as u8), (((((((&raw mut (addr))) as *mut *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut *mut u8), (((&raw mut (len))) as *mut u32), (((((&raw mut (*(fils_info)).ap_key_auth_data)) as *mut u8)) as *mut i8))) < ((0 as i32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to generate PMK id\0".as_ptr()) as *const u8), ((b"lim_generate_ap_key_auth\0".as_ptr()) as *const u8));
    }
    (*(fils_info)).ap_key_auth_len = ((lim_get_crypto_digest_len(lim_get_hmac_crypto_type((*(fils_info)).akm))) as u8);
    lim_fils_data_dump(((b"AP Key Auth\0".as_ptr()) as *mut u8), (((&raw mut (*(fils_info)).ap_key_auth_data)) as *mut u8), (((*(fils_info)).ap_key_auth_len) as u32));
    return (0 as u32);
}

// source line 511
unsafe extern "C" fn lim_generate_key_auth(mut pe_session: *mut pe_session, mut peer_mac_addr: *mut u8) -> u32 {
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut addr: [*mut u8; 1] = core::mem::zeroed::<[*mut u8; 1]>();
    let mut len: u32 = 0 as u32;
    let mut fils_info: *mut pe_fils_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_fils_session);
    let mut data: [u8; 44] = { let mut __init: [u8; 44] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    fils_info = lim_get_fils_info(pe_session, peer_mac_addr);
    if (!(!(fils_info).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fils_info\0".as_ptr()) as *const u8), ((b"lim_generate_key_auth\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    len = (((44 as i32)) as u32);
    (*((((&raw mut (addr))) as *mut *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((&raw mut (data))) as *mut u8);
    buf = (((&raw mut (data))) as *mut u8);
    if (((*(pe_session)).limSystemRole) == ((((1 as i32)) as u32))) {
        qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut ((*(fils_info)).auth_info).fils_nonce)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
        { let __old = buf; let __nv = __old.wrapping_offset(((16 as i32)) as isize); buf = __nv; __nv };
        qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).fils_nonce)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
        { let __old = buf; let __nv = __old.wrapping_offset(((16 as i32)) as isize); buf = __nv; __nv };
        qdf_mem_copy(((buf) as *mut core::ffi::c_void), ((peer_mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
        { let __old = buf; let __nv = __old.wrapping_offset(((6 as i32)) as isize); buf = __nv; __nv };
    } else {
        qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).fils_nonce)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
        { let __old = buf; let __nv = __old.wrapping_offset(((16 as i32)) as isize); buf = __nv; __nv };
        qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut ((*(fils_info)).auth_info).fils_nonce)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
        { let __old = buf; let __nv = __old.wrapping_offset(((16 as i32)) as isize); buf = __nv; __nv };
        qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut (*(pe_session)).self_mac_addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        { let __old = buf; let __nv = __old.wrapping_offset(((6 as i32)) as isize); buf = __nv; __nv };
    }
    qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut (*(pe_session)).bssId)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    { let __old = buf; let __nv = __old.wrapping_offset(((6 as i32)) as isize); buf = __nv; __nv };
    if ((qdf_get_hmac_hash(lim_get_hmac_crypto_type((*(fils_info)).akm), (((&raw mut (*(fils_info)).ick)) as *mut u8), (((*(fils_info)).ick_len) as u32), (((1 as i32)) as u8), (((((((&raw mut (addr))) as *mut *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut *mut u8), (((&raw mut (len))) as *mut u32), (((((&raw mut (*(fils_info)).key_auth)) as *mut u8)) as *mut i8))) < ((0 as i32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to generate key auth\0".as_ptr()) as *const u8), ((b"lim_generate_key_auth\0".as_ptr()) as *const u8));
    }
    (*(fils_info)).key_auth_len = ((lim_get_crypto_digest_len(lim_get_hmac_crypto_type((*(fils_info)).akm))) as u8);
    lim_fils_data_dump(((b"STA Key Auth\0".as_ptr()) as *mut u8), (((&raw mut (*(fils_info)).key_auth)) as *mut u8), (((*(fils_info)).key_auth_len) as u32));
    return (0 as u32);
}

// source line 576
unsafe extern "C" fn lim_get_keys(mut mac_ctx: *mut mac_context, mut pe_session: *mut pe_session, mut peer_mac_addr: *mut u8) -> u32 {
    let mut key_label: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut data_len: u8 = 0 as u8;
    let mut fils_info: *mut pe_fils_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_fils_session);
    let mut key_data: [u8; 192] = core::mem::zeroed::<[u8; 192]>();
    let mut key_data_len: u8 = 0 as u8;
    let mut ick_len: u8 = 0 as u8;
    let mut kek_len: u8 = 0 as u8;
    let mut fils_ft_len: u8 = 0 as u8;
    let mut tk_len: u8 = 0 as u8;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut status: u32 = 0 as u32;
    let mut ucast_cipher: i32 = 0 as i32;
    let mut encryptType: u32 = 0 as u32;
    '__lbl_free_data: {
        key_label = [70u8, 73u8, 76u8, 83u8, 32u8, 80u8, 84u8, 75u8, 32u8, 68u8, 101u8, 114u8, 105u8, 118u8, 97u8, 116u8, 105u8, 111u8, 110u8, 0u8];
        key_data = { let mut __init: [u8; 192] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        fils_ft_len = (0 as u8);
        fils_info = lim_get_fils_info(pe_session, peer_mac_addr);
        if (!(!(fils_info).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fils_info\0".as_ptr()) as *const u8), ((b"lim_get_keys\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        if (((!(!((*(fils_info)).fils_pmk).is_null()))) || ((!(((*(fils_info)).fils_pmk_len) != 0)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FILS PMK is not available\0".as_ptr()) as *const u8), ((b"lim_get_keys\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        if (((*(pe_session)).limSystemRole) == ((((1 as i32)) as u32))) {
            ucast_cipher = wlan_crypto_get_param((*(pe_session)).vdev, (((1 as i32)) as u32));
            encryptType = lim_get_encrypt_ed_type(ucast_cipher);
        } else {
            encryptType = (*(pe_session)).encryptType;
        }
        tk_len = lim_get_tk_len(((encryptType) as i32));
        ick_len = ((lim_get_ick_len((*(fils_info)).akm)) as u8);
        kek_len = lim_get_kek_len((*(fils_info)).akm);
        if (*(pe_session)).is11Rconnection {
            fils_ft_len = lim_get_fils_ft_length((((*(fils_info)).akm) as i32));
        }
        key_data_len = ((((((((((ick_len) as i32)).wrapping_add(((kek_len) as i32)))).wrapping_add(((tk_len) as i32)))).wrapping_add(((fils_ft_len) as i32)))) as u8);
        data_len = (((44 as i32)) as u8);
        data = ((__qdf_mem_malloc(((data_len) as u64), ((b"lim_get_keys\0".as_ptr()) as *const u8), (((638 as i32)) as u32))) as *mut u8);
        if (!(!(data).is_null())) {
            return (((2 as i32)) as u32);
        }
        buf = data;
        if (((*(pe_session)).limSystemRole) == ((((1 as i32)) as u32))) {
            qdf_mem_copy(((buf) as *mut core::ffi::c_void), ((peer_mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
        } else {
            qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut (*(pe_session)).self_mac_addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        }
        { let __old = buf; let __nv = __old.wrapping_offset(((6 as i32)) as isize); buf = __nv; __nv };
        qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut (*(pe_session)).bssId)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        { let __old = buf; let __nv = __old.wrapping_offset(((6 as i32)) as isize); buf = __nv; __nv };
        if (((*(pe_session)).limSystemRole) == ((((1 as i32)) as u32))) {
            qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut ((*(fils_info)).auth_info).fils_nonce)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
            { let __old = buf; let __nv = __old.wrapping_offset(((16 as i32)) as isize); buf = __nv; __nv };
            qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).fils_nonce)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
        } else {
            qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).fils_nonce)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
            { let __old = buf; let __nv = __old.wrapping_offset(((16 as i32)) as isize); buf = __nv; __nv };
            qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut ((*(fils_info)).auth_info).fils_nonce)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
        }
        status = lim_generate_key_data(fils_info, (((&raw mut (key_label))) as *mut u8), data, ((data_len) as u32), (((&raw mut (key_data))) as *mut u8), ((key_data_len) as u32));
        if (((0 as u32)) != (status)) {
            break '__lbl_free_data;
        }
        buf = (((&raw mut (key_data))) as *mut u8);
        qdf_mem_copy((((((&raw mut (*(fils_info)).ick)) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((ick_len) as u32));
        (*(fils_info)).ick_len = ick_len;
        { let __old = buf; let __nv = __old.wrapping_offset((((ick_len) as i32)) as isize); buf = __nv; __nv };
        qdf_mem_copy((((((&raw mut (*(fils_info)).kek)) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((kek_len) as u32));
        (*(fils_info)).kek_len = kek_len;
        { let __old = buf; let __nv = __old.wrapping_offset((((kek_len) as i32)) as isize); buf = __nv; __nv };
        qdf_mem_copy((((((&raw mut (*(fils_info)).tk)) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((tk_len) as u32));
        (*(fils_info)).tk_len = tk_len;
        { let __old = buf; let __nv = __old.wrapping_offset((((tk_len) as i32)) as isize); buf = __nv; __nv };
        if ((((((*(pe_session)).is11Rconnection) as i32)) != 0) && ((((fils_ft_len) as i32)) != 0)) {
            qdf_mem_copy((((((&raw mut (*(fils_info)).fils_ft)) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((fils_ft_len) as u32));
            (*(fils_info)).fils_ft_len = fils_ft_len;
            status = wlan_cm_update_fils_ft((*(mac_ctx)).psoc, pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session)), (((&raw mut (*(fils_info)).fils_ft)) as *mut u8), fils_ft_len);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to update FILS FT to mlme\0".as_ptr()) as *const u8), ((b"lim_get_keys\0".as_ptr()) as *const u8));
            }
        }
    } // label: free_data
    qdf_mem_zero(((data) as *mut core::ffi::c_void), ((data_len) as u32));
    __qdf_mem_free(((data) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 921
unsafe extern "C" fn lim_generate_pmkid(mut pe_session: *mut pe_session) {
    let mut hash: [u8; 48] = core::mem::zeroed::<[u8; 48]>();
    let mut fils_info: *mut pe_fils_session = (*(pe_session)).fils_info;
    if (!(!(fils_info).is_null())) {
        return;
    }
    qdf_get_hash(lim_get_hash_crypto_type((*(fils_info)).akm), (((1 as i32)) as u8), (((&raw mut (*(fils_info)).fils_erp_reauth_pkt)) as *mut *mut u8), (((&raw mut (*(fils_info)).fils_erp_reauth_pkt_len)) as *mut u32), (((((&raw mut (hash))) as *mut u8)) as *mut i8));
    qdf_mem_copy((((((&raw mut (*(fils_info)).fils_pmkid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (hash))) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
    lim_fils_data_dump(((b"PMKID\0".as_ptr()) as *mut u8), (((&raw mut (*(fils_info)).fils_pmkid)) as *mut u8), (((16 as i32)) as u32));
}

// source line 944
unsafe extern "C" fn lim_generate_pmk(mut pe_session: *mut pe_session) {
    let mut nonce: [u8; 32] = { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut nonce_len: u8 = (((32 as i32)) as u8);
    let mut addr: [*mut u8; 1] = core::mem::zeroed::<[*mut u8; 1]>();
    let mut len: [u32; 1] = core::mem::zeroed::<[u32; 1]>();
    let mut fils_info: *mut pe_fils_session = (*(pe_session)).fils_info;
    if (!(!(fils_info).is_null())) {
        return;
    }
    qdf_mem_copy((((((&raw mut (nonce))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*((*(pe_session)).fils_info)).fils_nonce)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
    qdf_mem_copy(((((((&raw mut (nonce))) as *mut u8)).wrapping_offset(((16 as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut ((*((*(pe_session)).fils_info)).auth_info).fils_nonce)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
    (*(fils_info)).fils_pmk_len = lim_get_pmk_length((((*(fils_info)).akm) as i32));
    if !((*(fils_info)).fils_pmk).is_null() {
        __qdf_mem_free((((*(fils_info)).fils_pmk) as *mut core::ffi::c_void));
    }
    (*(fils_info)).fils_pmk = ((__qdf_mem_malloc((((*(fils_info)).fils_pmk_len) as u64), ((b"lim_generate_pmk\0".as_ptr()) as *const u8), (((967 as i32)) as u32))) as *mut u8);
    if (!(!((*(fils_info)).fils_pmk).is_null())) {
        return;
    }
    (*((((&raw mut (addr))) as *mut *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*(fils_info)).fils_rmsk;
    (*((((&raw mut (len))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((*(fils_info)).fils_rmsk_len) as u32);
    lim_fils_data_dump(((b"Nonce\0".as_ptr()) as *mut u8), (((&raw mut (nonce))) as *mut u8), ((nonce_len) as u32));
    if ((qdf_get_hmac_hash(lim_get_hmac_crypto_type((*(fils_info)).akm), (((&raw mut (nonce))) as *mut u8), ((nonce_len) as u32), (((1 as i32)) as u8), (((((((&raw mut (addr))) as *mut *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut *mut u8), (((((((&raw mut (len))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((*(fils_info)).fils_pmk) as *mut i8))) < ((0 as i32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to generate PMK\0".as_ptr()) as *const u8), ((b"lim_generate_pmk\0".as_ptr()) as *const u8));
    }
}

// source line 987
unsafe extern "C" fn lim_generate_rmsk_data(mut pe_session: *mut pe_session) {
    let mut optional_data: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut rmsk_label: [u8; 46] = [82u8, 101u8, 45u8, 97u8, 117u8, 116u8, 104u8, 101u8, 110u8, 116u8, 105u8, 99u8, 97u8, 116u8, 105u8, 111u8, 110u8, 32u8, 77u8, 97u8, 115u8, 116u8, 101u8, 114u8, 32u8, 83u8, 101u8, 115u8, 115u8, 105u8, 111u8, 110u8, 32u8, 75u8, 101u8, 121u8, 64u8, 105u8, 101u8, 116u8, 102u8, 46u8, 111u8, 114u8, 103u8, 0u8];
    let mut fils_info: *mut pe_fils_session = (*(pe_session)).fils_info;
    let mut auth_info: *mut fils_auth_rsp_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fils_auth_rsp_info);
    if (!(!(fils_info).is_null())) {
        return;
    }
    auth_info = (((&raw mut (*((*(pe_session)).fils_info)).auth_info)) as *mut fils_auth_rsp_info);
    (*(fils_info)).fils_rmsk_len = (*(fils_info)).fils_rrk_len;
    (*(fils_info)).fils_rmsk = ((__qdf_mem_malloc((((*(fils_info)).fils_rrk_len) as u64), ((b"lim_generate_rmsk_data\0".as_ptr()) as *const u8), (((999 as i32)) as u32))) as *mut u8);
    if (!(!((*(fils_info)).fils_rmsk).is_null())) {
        return;
    }
    lim_copy_u16_be((((((((&raw mut (optional_data))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (*(fils_info)).sequence_number);
    lim_copy_u16_be((((((((&raw mut (optional_data))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8), (((*(fils_info)).fils_rrk_len) as u16));
    qdf_default_hmac_sha256_kdf((*(fils_info)).fils_rrk, (((*(fils_info)).fils_rrk_len) as u32), (((&raw mut (rmsk_label))) as *mut u8), (((&raw mut (optional_data))) as *mut u8), (((4u64)) as u32), (*(fils_info)).fils_rmsk, (((*(fils_info)).fils_rmsk_len) as u32));
}

// source line 1024
unsafe extern "C" fn lim_process_auth_wrapped_data(mut pe_session: *mut pe_session, mut wrapped_data: *mut u8, mut data_len: u32) -> u32 {
    let mut code: u8 = 0 as u8;
    let mut identifier: u8 = 0 as u8;
    let mut length: u16 = 0 as u16;
    let mut r#type: u8 = 0 as u8;
    let mut flags: u64 = 0 as u64;
    let mut fils_info: *mut pe_fils_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_fils_session);
    let mut hash: [u8; 32] = { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut crypto: u8 = 0 as u8;
    let mut remaining_len: u32 = data_len;
    let mut new_len: u32 = 0 as u32;
    let mut input_data: [*mut u8; 1] = core::mem::zeroed::<[*mut u8; 1]>();
    let mut input_len: [u32; 1] = core::mem::zeroed::<[u32; 1]>();
    let mut auth_tag_len: i32 = 0 as i32;
    fils_info = (*(pe_session)).fils_info;
    (*((((&raw mut (input_data))) as *mut *mut u8)).wrapping_offset(((0 as i32)) as isize)) = wrapped_data;
    (*((((&raw mut (input_len))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = data_len;
    if (!(!(fils_info).is_null())) {
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"trying to process the wrappped data\0".as_ptr()) as *const u8));
    code = (*(wrapped_data));
    { let __old = wrapped_data; let __nv = (__old).wrapping_offset(1); wrapped_data = __nv; __old };
    { let __old = remaining_len; let __nv = (__old).wrapping_sub(1); remaining_len = __nv; __old };
    identifier = (*(wrapped_data));
    { let __old = wrapped_data; let __nv = (__old).wrapping_offset(1); wrapped_data = __nv; __old };
    { let __old = remaining_len; let __nv = (__old).wrapping_sub(1); remaining_len = __nv; __old };
    length = lim_get_u16(wrapped_data);
    { let __old = wrapped_data; let __nv = __old.wrapping_offset(((2u64)) as isize); wrapped_data = __nv; __nv };
    { let __old = remaining_len; let __nv = __old.wrapping_sub((((2u64)) as u32)); remaining_len = __nv; __nv };
    r#type = (*(wrapped_data));
    { let __old = wrapped_data; let __nv = (__old).wrapping_offset(1); wrapped_data = __nv; __old };
    { let __old = remaining_len; let __nv = (__old).wrapping_sub(1); remaining_len = __nv; __old };
    flags = (((*(wrapped_data))) as u64);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (flags))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut (flags))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut (flags))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: R bit is set in flag, error\0".as_ptr()) as *const u8), ((b"lim_process_auth_wrapped_data\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    { let __old = wrapped_data; let __nv = (__old).wrapping_offset(1); wrapped_data = __nv; __old };
    { let __old = remaining_len; let __nv = (__old).wrapping_sub(1); remaining_len = __nv; __old };
    ((*(fils_info)).auth_info).sequence = lim_get_u16_be(wrapped_data);
    { let __old = wrapped_data; let __nv = __old.wrapping_offset(((2u64)) as isize); wrapped_data = __nv; __nv };
    { let __old = remaining_len; let __nv = __old.wrapping_sub((((2u64)) as u32)); remaining_len = __nv; __nv };
    if ((((((*(fils_info)).auth_info).sequence) as i32)) < ((((*(fils_info)).sequence_number) as i32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sequence EAP-finish:%d is less than EAP-init:%d\0".as_ptr()) as *const u8), ((b"lim_process_auth_wrapped_data\0".as_ptr()) as *const u8), ((((*(fils_info)).auth_info).sequence) as i32), (((*(fils_info)).sequence_number) as i32));
        return (((16 as i32)) as u32);
    }
    new_len = lim_process_fils_eap_tlv(pe_session, wrapped_data, remaining_len);
    { let __old = wrapped_data; let __nv = __old.wrapping_offset((((remaining_len).wrapping_sub(new_len))) as isize); wrapped_data = __nv; __nv };
    remaining_len = new_len;
    crypto = (*(wrapped_data));
    { let __old = wrapped_data; let __nv = (__old).wrapping_offset(1); wrapped_data = __nv; __old };
    { let __old = remaining_len; let __nv = (__old).wrapping_sub(1); remaining_len = __nv; __old };
    auth_tag_len = lim_get_auth_tag_len(((crypto) as u32));
    if ((((auth_tag_len) < ((0 as i32)))) || (((((auth_tag_len) as u32)) > (remaining_len)))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid auth tag len %d remaining %u\0".as_ptr()) as *const u8), ((b"lim_process_auth_wrapped_data\0".as_ptr()) as *const u8), auth_tag_len, remaining_len);
        return (((4 as i32)) as u32);
    }
    { let __lp = ((((((&raw mut (input_len))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(((auth_tag_len) as u32)); *__lp = __nv; __nv };
    if ((remaining_len) == (((auth_tag_len) as u32))) {
        qdf_get_hmac_hash(((b"hmac(sha256)\0".as_ptr()) as *mut u8), (*(fils_info)).fils_rik, (*(fils_info)).fils_rik_len, (((1 as i32)) as u8), (((&raw mut (input_data))) as *mut *mut u8), (((&raw mut (input_len))) as *mut u32), (((((&raw mut (hash))) as *mut u8)) as *mut i8));
    } else {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid remaining len %d\0".as_ptr()) as *const u8), ((b"lim_process_auth_wrapped_data\0".as_ptr()) as *const u8), remaining_len);
    }
    if (qdf_mem_cmp(((wrapped_data) as *const core::ffi::c_void), (((((&raw mut (hash))) as *mut u8)) as *const core::ffi::c_void), ((auth_tag_len) as u64))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: integratity check failed for auth, crypto %d\0".as_ptr()) as *const u8), ((b"lim_process_auth_wrapped_data\0".as_ptr()) as *const u8), ((crypto) as i32));
        return (((16 as i32)) as u32);
    }
    lim_generate_rmsk_data(pe_session);
    lim_generate_pmk(pe_session);
    lim_generate_pmkid(pe_session);
    return (0 as u32);
}

// source line 1132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_is_valid_fils_auth_frame(mut mac_ctx: *mut mac_context, mut pe_session: *mut pe_session, mut rx_auth_frm_body: *mut sSirMacAuthFrameBody) -> bool {
    if (!(!((*(pe_session)).fils_info).is_null())) {
        return ((1 as i32)) != 0;
    }
    if (((((*((*(pe_session)).fils_info)).is_fils_connection) as i32)) == ((0 as i32))) {
        return ((1 as i32)) != 0;
    }
    if (qdf_mem_cmp((((((&raw mut (*(rx_auth_frm_body)).session)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*((*(pe_session)).fils_info)).fils_session)) as *mut u8)) as *const core::ffi::c_void), (((8 as i32)) as u64))) != 0 {
        lim_fils_data_dump(((b"Current FILS session\0".as_ptr()) as *mut u8), (((&raw mut (*((*(pe_session)).fils_info)).fils_session)) as *mut u8), (((8 as i32)) as u32));
        lim_fils_data_dump(((b"FILS Session in pkt\0".as_ptr()) as *mut u8), (((&raw mut (*(rx_auth_frm_body)).session)) as *mut u8), (((8 as i32)) as u32));
        return ((0 as i32)) != 0;
    }
    qdf_mem_copy((((((&raw mut ((*((*(pe_session)).fils_info)).auth_info).fils_nonce)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(rx_auth_frm_body)).nonce)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
    ((*((*(pe_session)).fils_info)).auth_info).assoc_delay = core::ptr::read_unaligned(((&raw mut (*(rx_auth_frm_body)).assoc_delay_info)) as *const u8);
    return ((1 as i32)) != 0;
}

// source line 1167
unsafe extern "C" fn lim_create_fils_wrapper_data(mut fils_info: *mut pe_fils_session) -> i32 {
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut auth_tag: [u8; 32] = { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut length: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    let mut buf_len: i32 = 0 as i32;
    if (!(!(fils_info).is_null())) {
        return (0 as i32);
    }
    if (((!(((*(fils_info)).keyname_nai_length) != 0))) || ((!(((*(fils_info)).fils_rrk_len) != 0)))) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"FILS_PMKSA: NO keyname nai/RRK configured. Use PMKSA caching\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    buf_len = (((((((((10 as u64)).wrapping_add((((*(fils_info)).keyname_nai_length) as u64)))).wrapping_add((1u64)))).wrapping_add(((lim_get_auth_tag_len((((2 as i32)) as u32))) as u64)))) as i32);
    (*(fils_info)).fils_erp_reauth_pkt = ((__qdf_mem_malloc(((buf_len) as u64), ((b"lim_create_fils_wrapper_data\0".as_ptr()) as *const u8), (((1197 as i32)) as u32))) as *mut u8);
    if (!(!((*(fils_info)).fils_erp_reauth_pkt).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    buf = (*(fils_info)).fils_erp_reauth_pkt;
    (*(buf)) = (((5 as i32)) as u8);
    { let __old = buf; let __nv = (__old).wrapping_offset(1); buf = __nv; __old };
    (*(buf)) = (0 as u8);
    { let __old = buf; let __nv = (__old).wrapping_offset(1); buf = __nv; __old };
    lim_copy_u16_be(buf, ((buf_len) as u16));
    { let __old = buf; let __nv = __old.wrapping_offset(((2u64)) as isize); buf = __nv; __nv };
    (*(buf)) = (((2 as i32)) as u8);
    { let __old = buf; let __nv = (__old).wrapping_offset(1); buf = __nv; __old };
    (*(buf)) = (((32 as i32)) as u8);
    { let __old = buf; let __nv = (__old).wrapping_offset(1); buf = __nv; __old };
    lim_copy_u16_be(buf, (*(fils_info)).sequence_number);
    { let __old = buf; let __nv = __old.wrapping_offset(((2u64)) as isize); buf = __nv; __nv };
    (*(buf)) = (((1 as i32)) as u8);
    { let __old = buf; let __nv = (__old).wrapping_offset(1); buf = __nv; __old };
    (*(buf)) = (*(fils_info)).keyname_nai_length;
    { let __old = buf; let __nv = (__old).wrapping_offset(1); buf = __nv; __old };
    qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((*(fils_info)).keyname_nai_data) as *const core::ffi::c_void), (((*(fils_info)).keyname_nai_length) as u32));
    { let __old = buf; let __nv = __old.wrapping_offset(((((*(fils_info)).keyname_nai_length) as i32)) as isize); buf = __nv; __nv };
    (*(buf)) = (((2 as i32)) as u8);
    { let __old = buf; let __nv = (__old).wrapping_offset(1); buf = __nv; __old };
    (*(fils_info)).fils_rik = ((__qdf_mem_malloc((((*(fils_info)).fils_rrk_len) as u64), ((b"lim_create_fils_wrapper_data\0".as_ptr()) as *const u8), (((1247 as i32)) as u32))) as *mut u8);
    if (!(!((*(fils_info)).fils_rik).is_null())) {
        __qdf_mem_free((((*(fils_info)).fils_erp_reauth_pkt) as *mut core::ffi::c_void));
        (*(fils_info)).fils_erp_reauth_pkt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        return ((22 as i32)).wrapping_neg();
    }
    status = wlan_crypto_create_fils_rik((*(fils_info)).fils_rrk, (*(fils_info)).fils_rrk_len, (*(fils_info)).fils_rik, (((&raw mut (*(fils_info)).fils_rik_len)) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RIK create fails\0".as_ptr()) as *const u8), ((b"lim_create_fils_wrapper_data\0".as_ptr()) as *const u8));
        __qdf_mem_free((((*(fils_info)).fils_erp_reauth_pkt) as *mut core::ffi::c_void));
        __qdf_mem_free((((*(fils_info)).fils_rik) as *mut core::ffi::c_void));
        (*(fils_info)).fils_erp_reauth_pkt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (*(fils_info)).fils_rik = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        return ((22 as i32)).wrapping_neg();
    }
    (*(fils_info)).fils_erp_reauth_pkt_len = ((buf_len) as u32);
    length = (((*(fils_info)).fils_erp_reauth_pkt_len).wrapping_sub(((lim_get_auth_tag_len((((2 as i32)) as u32))) as u32)));
    qdf_get_hmac_hash(((b"hmac(sha256)\0".as_ptr()) as *mut u8), (*(fils_info)).fils_rik, (*(fils_info)).fils_rik_len, (((1 as i32)) as u8), (((&raw mut (*(fils_info)).fils_erp_reauth_pkt)) as *mut *mut u8), (((&raw mut (length))) as *mut u32), (((((&raw mut (auth_tag))) as *mut u8)) as *mut i8));
    lim_fils_data_dump(((b"Auth tag\0".as_ptr()) as *mut u8), (((&raw mut (auth_tag))) as *mut u8), ((lim_get_auth_tag_len((((2 as i32)) as u32))) as u32));
    lim_fils_data_dump(((b"EAP init pkt\0".as_ptr()) as *mut u8), (*(fils_info)).fils_erp_reauth_pkt, (*(fils_info)).fils_erp_reauth_pkt_len);
    qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut (auth_tag))) as *mut u8)) as *const core::ffi::c_void), ((lim_get_auth_tag_len((((2 as i32)) as u32))) as u32));
    { let __old = buf; let __nv = __old.wrapping_offset((lim_get_auth_tag_len((((2 as i32)) as u32))) as isize); buf = __nv; __nv };
    return buf_len;
}

// source line 1297
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_add_fils_data_to_auth_frame(mut session: *mut pe_session, mut body: *mut u8) {
    let mut fils_info: *mut pe_fils_session = (*(session)).fils_info;
    if (!(!(fils_info).is_null())) {
        return;
    }
    qdf_mem_copy(((body) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).rsn_ie)) as *mut u8)) as *const core::ffi::c_void), (((*(fils_info)).rsn_ie_len) as u32));
    { let __old = body; let __nv = __old.wrapping_offset(((((*(fils_info)).rsn_ie_len) as i32)) as isize); body = __nv; __nv };
    lim_fils_data_dump(((b"FILS RSN\0".as_ptr()) as *mut u8), (((&raw mut (*(fils_info)).rsn_ie)) as *mut u8), (((*(fils_info)).rsn_ie_len) as u32));
    if (*(session)).is11Rconnection {
        let mut bss_desc: *mut bss_description = (((&raw mut (*((*(session)).lim_join_req)).bssDescription)) as *mut bss_description);
        if ((*(bss_desc)).mdiePresent) != 0 {
            (*(body)) = (((54 as i32)) as u8);
            { let __old = body; let __nv = (__old).wrapping_offset(1); body = __nv; __old };
            (*(body)) = (((3 as i32)) as u8);
            { let __old = body; let __nv = (__old).wrapping_offset(1); body = __nv; __old };
            qdf_mem_copy(((body) as *mut core::ffi::c_void), (((((((((&raw mut (*(bss_desc)).mdie)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
            __qdf_trace_noop((((53 as i32)) as u32), ((b"FILS: mdie = %02x %02x %02x\0".as_ptr()) as *const u8), (((*((((&raw mut (*(bss_desc)).mdie)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(bss_desc)).mdie)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(bss_desc)).mdie)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32));
            { let __old = body; let __nv = __old.wrapping_offset(((3 as i32)) as isize); body = __nv; __nv };
        } else {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FT-FILS: MDIE not advertised by AP\0".as_ptr()) as *const u8), ((b"lim_add_fils_data_to_auth_frame\0".as_ptr()) as *const u8));
        }
    }
    (*(body)) = (((255 as i32)) as u8);
    { let __old = body; let __nv = (__old).wrapping_offset(1); body = __nv; __old };
    (*(body)) = (((17 as i32)) as u8);
    { let __old = body; let __nv = (__old).wrapping_offset(1); body = __nv; __old };
    (*(body)) = (((13 as i32)) as u8);
    { let __old = body; let __nv = (__old).wrapping_offset(1); body = __nv; __old };
    qdf_get_random_bytes((((((&raw mut (*(fils_info)).fils_nonce)) as *mut u8)) as *mut core::ffi::c_void), (16 as i32));
    qdf_mem_copy(((body) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).fils_nonce)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
    body = (body).wrapping_offset(((16 as i32)) as isize);
    lim_fils_data_dump(((b"fils anonce\0".as_ptr()) as *mut u8), (((&raw mut (*(fils_info)).fils_nonce)) as *mut u8), (((16 as i32)) as u32));
    (*(body)) = (((255 as i32)) as u8);
    { let __old = body; let __nv = (__old).wrapping_offset(1); body = __nv; __old };
    (*(body)) = (((9 as i32)) as u8);
    { let __old = body; let __nv = (__old).wrapping_offset(1); body = __nv; __old };
    (*(body)) = (((4 as i32)) as u8);
    { let __old = body; let __nv = (__old).wrapping_offset(1); body = __nv; __old };
    qdf_get_random_bytes((((((&raw mut (*(fils_info)).fils_session)) as *mut u8)) as *mut core::ffi::c_void), (8 as i32));
    qdf_mem_copy(((body) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).fils_session)) as *mut u8)) as *const core::ffi::c_void), (((8 as i32)) as u32));
    body = (body).wrapping_offset(((8 as i32)) as isize);
    lim_fils_data_dump(((b"Fils Session\0".as_ptr()) as *mut u8), (((&raw mut (*(fils_info)).fils_session)) as *mut u8), (((8 as i32)) as u32));
    if (((!(!((*(fils_info)).fils_erp_reauth_pkt).is_null()))) || ((!(((*(fils_info)).fils_erp_reauth_pkt_len) != 0)))) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"FILS: No ERP data. Dont add auth wrapped data\0".as_ptr()) as *const u8));
        return;
    }
    (*(body)) = (((255 as i32)) as u8);
    { let __old = body; let __nv = (__old).wrapping_offset(1); body = __nv; __old };
    (*(body)) = (((((*(fils_info)).fils_erp_reauth_pkt_len).wrapping_add((((1 as i32)) as u32)))) as u8);
    { let __old = body; let __nv = (__old).wrapping_offset(1); body = __nv; __old };
    (*(body)) = (((8 as i32)) as u8);
    { let __old = body; let __nv = (__old).wrapping_offset(1); body = __nv; __old };
    qdf_mem_copy(((body) as *mut core::ffi::c_void), (((*(fils_info)).fils_erp_reauth_pkt) as *const core::ffi::c_void), (*(fils_info)).fils_erp_reauth_pkt_len);
    lim_fils_data_dump(((b"Fils ERP reauth Pkt\0".as_ptr()) as *mut u8), (*(fils_info)).fils_erp_reauth_pkt, (*(fils_info)).fils_erp_reauth_pkt_len);
    body = (body).wrapping_offset(((*(fils_info)).fils_erp_reauth_pkt_len) as isize);
}

// source line 1477
unsafe extern "C" fn lim_generate_fils_pmkr0(mut pe_session: *mut pe_session) -> u32 {
    let mut key_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut data_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut key_label: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut key_data_len: u8 = 0 as u8;
    let mut ssid_length: u8 = 0 as u8;
    let mut r0kh_len: u8 = 0 as u8;
    let mut mdid_len: u8 = 0 as u8;
    let mut r0_key_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut hash: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut r0_key_data_len: u8 = 0 as u8;
    let mut pmkr0_len: u8 = 0 as u8;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pmkr0_name_salt: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut scatter_list: [*mut u8; 2] = core::mem::zeroed::<[*mut u8; 2]>();
    let mut len: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut data_buf_len: u16 = 0 as u16;
    let mut status: u32 = 0 as u32;
    let mut fils_info: *mut pe_fils_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_fils_session);
    let mut bss_desc: *mut bss_description = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bss_description);
    '__lbl_free_buf: {
        key_label = [70u8, 84u8, 45u8, 82u8, 48u8, 0u8];
        status = (0 as u32);
        fils_info = (*(pe_session)).fils_info;
        bss_desc = (((&raw mut (*((*(pe_session)).lim_join_req)).bssDescription)) as *mut bss_description);
        if (!(!(fils_info).is_null())) {
            return (((16 as i32)) as u32);
        }
        ssid_length = core::ptr::read_unaligned(((&raw mut ((*(pe_session)).ssId).length)) as *const u8);
        r0kh_len = ((*(fils_info)).ft_ie).r0kh_id_len;
        mdid_len = (((2 as i32)) as u8);
        pmkr0_len = lim_get_Q_length((((*(fils_info)).akm) as i32));
        r0_key_data_len = ((((((pmkr0_len) as i32)).wrapping_add((16 as i32)))) as u8);
        key_data_len = (((((((((((((1 as i32)).wrapping_add(((ssid_length) as i32)))).wrapping_add(((mdid_len) as i32)))).wrapping_add((1 as i32)))).wrapping_add(((r0kh_len) as i32)))).wrapping_add((6 as i32)))) as u8);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"FT-FILS: ssid_length:%d MDID len:%d R0KH len:%d key_data len:%d\0".as_ptr()) as *const u8), ((ssid_length) as i32), ((mdid_len) as i32), ((r0kh_len) as i32), ((key_data_len) as i32));
        data_buf_len = ((((((((key_data_len) as i32)).wrapping_add((64 as i32)))).wrapping_add((48 as i32)))) as u16);
        data_buf = ((__qdf_mem_malloc(((data_buf_len) as u64), ((b"lim_generate_fils_pmkr0\0".as_ptr()) as *const u8), (((1519 as i32)) as u32))) as *mut u8);
        if (!(!(data_buf).is_null())) {
            return (((2 as i32)) as u32);
        }
        key_data = ((((data_buf).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
        r0_key_data = ((((data_buf).wrapping_offset((key_data_len) as isize))) as *mut u8);
        hash = ((((data_buf).wrapping_offset((((((key_data_len) as i32)).wrapping_add((64 as i32)))) as isize))) as *mut u8);
        buf = key_data;
        (*(key_data)) = core::ptr::read_unaligned(((&raw mut ((*(pe_session)).ssId).length)) as *const u8);
        { let __old = key_data; let __nv = __old.wrapping_offset(((1 as i32)) as isize); key_data = __nv; __nv };
        qdf_mem_copy(((key_data) as *mut core::ffi::c_void), (((((&raw mut ((*(pe_session)).ssId).ssId)) as *mut u8)) as *const core::ffi::c_void), ((ssid_length) as u32));
        { let __old = key_data; let __nv = __old.wrapping_offset((((ssid_length) as i32)) as isize); key_data = __nv; __nv };
        qdf_mem_copy(((key_data) as *mut core::ffi::c_void), (((((&raw mut (*(bss_desc)).mdie)) as *mut u8)) as *const core::ffi::c_void), ((mdid_len) as u32));
        { let __old = key_data; let __nv = __old.wrapping_offset((((mdid_len) as i32)) as isize); key_data = __nv; __nv };
        (*(key_data)) = r0kh_len;
        { let __old = key_data; let __nv = __old.wrapping_offset(((1 as i32)) as isize); key_data = __nv; __nv };
        qdf_mem_copy(((key_data) as *mut core::ffi::c_void), (((((&raw mut ((*(fils_info)).ft_ie).r0kh_id)) as *mut u8)) as *const core::ffi::c_void), ((r0kh_len) as u32));
        { let __old = key_data; let __nv = __old.wrapping_offset((((r0kh_len) as i32)) as isize); key_data = __nv; __nv };
        qdf_mem_copy(((key_data) as *mut core::ffi::c_void), (((((&raw mut (*(pe_session)).self_mac_addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        __qdf_trace_noop((((53 as i32)) as u32), ((b"FT-FILS: Derive R0-Key-Data\0".as_ptr()) as *const u8));
        status = lim_get_key_from_prf(lim_get_hmac_crypto_type((*(fils_info)).akm), (((&raw mut (*(fils_info)).fils_ft)) as *mut u8), (((*(fils_info)).fils_ft_len) as u32), (((&raw mut (key_label))) as *mut u8), buf, ((key_data_len) as u32), r0_key_data, ((r0_key_data_len) as u32));
        if (((0 as u32)) != (status)) {
            break '__lbl_free_buf;
        }
        qdf_mem_copy((((((&raw mut (*(fils_info)).pmkr0)) as *mut u8)) as *mut core::ffi::c_void), ((r0_key_data) as *const core::ffi::c_void), ((pmkr0_len) as u32));
        (*(fils_info)).pmkr0_len = pmkr0_len;
        pmkr0_name_salt = (r0_key_data).wrapping_offset((((pmkr0_len) as i32)) as isize);
        (*((((&raw mut (scatter_list))) as *mut *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((b"FT-R0N\0".as_ptr()) as *mut u8);
        (*((((&raw mut (len))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((6 as i32)) as u32);
        (*((((&raw mut (scatter_list))) as *mut *mut u8)).wrapping_offset(((1 as i32)) as isize)) = pmkr0_name_salt;
        (*((((&raw mut (len))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((16 as i32)) as u32);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"FT-FILS: Derive PMK-R0 Name\0".as_ptr()) as *const u8));
        if ((qdf_get_hash(lim_get_hash_crypto_type((*(fils_info)).akm), (((2 as i32)) as u8), (((&raw mut (scatter_list))) as *mut *mut u8), (((&raw mut (len))) as *mut u32), ((hash) as *mut i8))) < ((0 as i32))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FT-FILS: PMK-R0Name derivation failed\0".as_ptr()) as *const u8), ((b"lim_generate_fils_pmkr0\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_free_buf;
        }
        qdf_mem_copy((((((&raw mut (*(fils_info)).pmkr0_name)) as *mut u8)) as *mut core::ffi::c_void), ((hash) as *const core::ffi::c_void), (((16 as i32)) as u32));
    } // label: free_buf
    qdf_mem_zero(((data_buf) as *mut core::ffi::c_void), ((data_buf_len) as u32));
    __qdf_mem_free(((data_buf) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 1606
unsafe extern "C" fn lim_generate_fils_pmkr1_name(mut mac_ctx: *mut mac_context, mut pe_session: *mut pe_session) -> u32 {
    let mut hash: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut scatter_list: [*mut u8; 4] = core::mem::zeroed::<[*mut u8; 4]>();
    let mut len: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut gp_mgmt_cipher_suite: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ret: u32 = 0 as u32;
    let mut dot11f_ie_rsn: sDot11fIERSN = { let mut __init: sDot11fIERSN = core::mem::zeroed();
__init.present = (0 as u8);
__init };
    let mut fils_info: *mut pe_fils_session = (*(pe_session)).fils_info;
    if (!(!(fils_info).is_null())) {
        return (((16 as i32)) as u32);
    }
    hash = ((__qdf_mem_malloc((((48 as i32)) as u64), ((b"lim_generate_fils_pmkr1_name\0".as_ptr()) as *const u8), (((1621 as i32)) as u32))) as *mut u8);
    if (!(!(hash).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*((((&raw mut (scatter_list))) as *mut *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((b"FT-R1N\0".as_ptr()) as *mut u8);
    (*((((&raw mut (len))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((6 as i32)) as u32);
    (*((((&raw mut (scatter_list))) as *mut *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((&raw mut (*(fils_info)).pmkr0_name)) as *mut u8);
    (*((((&raw mut (len))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((16 as i32)) as u32);
    (*((((&raw mut (scatter_list))) as *mut *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((&raw mut ((*(fils_info)).ft_ie).r1kh_id)) as *mut u8);
    (*((((&raw mut (len))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((6 as i32)) as u32);
    (*((((&raw mut (scatter_list))) as *mut *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((&raw mut (*(pe_session)).self_mac_addr)) as *mut u8);
    (*((((&raw mut (len))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (((6 as i32)) as u32);
    if ((qdf_get_hash(lim_get_hash_crypto_type((*(fils_info)).akm), (((4 as i32)) as u8), (((&raw mut (scatter_list))) as *mut *mut u8), (((&raw mut (len))) as *mut u32), ((hash) as *mut i8))) < ((0 as i32))) {
        qdf_mem_zero(((hash) as *mut core::ffi::c_void), (((48 as i32)) as u32));
        __qdf_mem_free(((hash) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut (*(fils_info)).pmkr1_name)) as *mut u8)) as *mut core::ffi::c_void), ((hash) as *const core::ffi::c_void), (((16 as i32)) as u32));
    qdf_mem_zero(((hash) as *mut core::ffi::c_void), (((48 as i32)) as u32));
    __qdf_mem_free(((hash) as *mut core::ffi::c_void));
    if (!(((*(fils_info)).rsn_ie_len) != 0)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FT-FILS: RSN IE not present\0".as_ptr()) as *const u8), ((b"lim_generate_fils_pmkr1_name\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ret = dot11f_unpack_ie_rsn(((mac_ctx) as *mut core::ffi::c_void), ((((&raw mut (*(fils_info)).rsn_ie)) as *mut u8)).wrapping_offset(((2 as i32)) as isize), (((((((*(fils_info)).rsn_ie_len) as i32)).wrapping_sub((2 as i32)))) as u8), (((&raw mut (dot11f_ie_rsn))) as *mut sDot11fIERSN), ((0 as i32)) != 0);
    if (!(((ret) == ((0 as u32))))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unpack RSN IE failed, ret: %d\0".as_ptr()) as *const u8), ((b"lim_generate_fils_pmkr1_name\0".as_ptr()) as *const u8), ret);
        return (((16 as i32)) as u32);
    }
    buf = ((((&raw mut (*(fils_info)).rsn_ie)) as *mut u8)).wrapping_offset(((((*(fils_info)).rsn_ie_len) as i32)) as isize);
    if (*(fils_info)).group_mgmt_cipher_present {
        { let __old = buf; let __nv = __old.wrapping_offset((((4 as i32)) as isize).wrapping_neg()); buf = __nv; __nv };
        { let __lp = ((((((&raw mut (*(fils_info)).rsn_ie)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_sub((((4 as i32)) as u8)); *__lp = __nv; __nv };
        qdf_mem_copy((((((&raw mut (gp_mgmt_cipher_suite))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), (((4 as i32)) as u32));
    }
    if ((((((dot11f_ie_rsn).pmkid_count) as i32)) != 0) || (((((*(fils_info)).group_mgmt_cipher_present) as i32)) != 0)) {
        { let __old = buf; let __nv = __old.wrapping_offset((((((((((dot11f_ie_rsn).pmkid_count) as i32)).wrapping_mul((16 as i32)))).wrapping_add((2 as i32)))) as isize).wrapping_neg()); buf = __nv; __nv };
        { let __lp = ((((((&raw mut (*(fils_info)).rsn_ie)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_sub((((((((((dot11f_ie_rsn).pmkid_count) as i32)).wrapping_mul((16 as i32)))).wrapping_add((2 as i32)))) as u8)); *__lp = __nv; __nv };
        qdf_mem_zero(((buf) as *mut core::ffi::c_void), (((((((((dot11f_ie_rsn).pmkid_count) as i32)).wrapping_mul((16 as i32)))).wrapping_add((2 as i32)))) as u32));
    }
    (*(buf)) = (((1 as i32)) as u8);
    { let __old = buf; let __nv = __old.wrapping_offset(((2 as i32)) as isize); buf = __nv; __nv };
    qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).pmkr1_name)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
    { let __old = buf; let __nv = __old.wrapping_offset(((16 as i32)) as isize); buf = __nv; __nv };
    { let __lp = ((((((&raw mut (*(fils_info)).rsn_ie)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((18 as i32)) as u8)); *__lp = __nv; __nv };
    if (*(fils_info)).group_mgmt_cipher_present {
        qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((((&raw mut (gp_mgmt_cipher_suite))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
        { let __lp = ((((((&raw mut (*(fils_info)).rsn_ie)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((4 as i32)) as u8)); *__lp = __nv; __nv };
    }
    (*(fils_info)).rsn_ie_len = (((((((*((((&raw mut (*(fils_info)).rsn_ie)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u8);
    __qdf_trace_noop((((53 as i32)) as u32), ((b"FT-FILS: Final RSN length:%d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(fils_info)).rsn_ie)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32));
    qdf_trace_hex_dump((((53 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut (*(fils_info)).rsn_ie)) as *mut u8)) as *mut core::ffi::c_void), (((*(fils_info)).rsn_ie_len) as i32));
    if !((*(pe_session)).lim_join_req).is_null() {
        qdf_mem_zero((((((&raw mut ((*((*(pe_session)).lim_join_req)).rsnIE).rsnIEdata)) as *mut u8)) as *mut core::ffi::c_void), (((257 as i32)) as u32));
        ((*((*(pe_session)).lim_join_req)).rsnIE).length = (((((((*((((&raw mut (*(fils_info)).rsn_ie)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u16);
        qdf_mem_copy((((((&raw mut ((*((*(pe_session)).lim_join_req)).rsnIE).rsnIEdata)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).rsn_ie)) as *mut u8)) as *const core::ffi::c_void), ((((*((*(pe_session)).lim_join_req)).rsnIE).length) as u32));
    } else {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"FT-FILS: Join req is NULL\0".as_ptr()) as *const u8));
    }
    return (0 as u32);
}

// source line 1738
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_process_fils_auth_frame2(mut mac_ctx: *mut mac_context, mut pe_session: *mut pe_session, mut rx_auth_frm_body: *mut sSirMacAuthFrameBody) -> bool {
    let mut i: i32 = 0 as i32;
    let mut ret: u32 = 0 as u32;
    let mut pmkid_found: bool = ((0 as i32)) != 0;
    let mut dot11f_ie_rsn: sDot11fIERSN = { let mut __init: sDot11fIERSN = core::mem::zeroed();
__init.present = (0 as u8);
__init };
    let mut status: u32 = 0 as u32;
    if (!(!((*(pe_session)).fils_info).is_null())) {
        return ((0 as i32)) != 0;
    }
    if ((((core::ptr::read_unaligned(((&raw mut (*(rx_auth_frm_body)).authAlgoNumber)) as *const u16)) as i32)) != ((4 as i32))) {
        return ((0 as i32)) != 0;
    }
    ret = dot11f_unpack_ie_rsn(((mac_ctx) as *mut core::ffi::c_void), (((((((&raw mut (*(((&raw mut (*(rx_auth_frm_body)).rsn_ie)) as *mut sSirMacWpaInfo)).info)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(rx_auth_frm_body)).rsn_ie)) as *mut sSirMacWpaInfo)).length)) as *const u8), (((&raw mut (dot11f_ie_rsn))) as *mut sDot11fIERSN), ((0 as i32)) != 0);
    if (!(((ret) == ((0 as u32))))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unpack failed, ret: %d\0".as_ptr()) as *const u8), ((b"lim_process_fils_auth_frame2\0".as_ptr()) as *const u8), ret);
        return ((0 as i32)) != 0;
    }
    if ((((((*(pe_session)).is11Rconnection) as i32)) != 0) && (!((*(pe_session)).fils_info).is_null())) {
        (*((*(pe_session)).fils_info)).ft_ie = sSirMacAuthFrameBody::__fld_get_ft_ie(((rx_auth_frm_body) as *const sSirMacAuthFrameBody));
        if (!(((*((*(pe_session)).fils_info)).ft_ie).present)) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FT-FILS: NO FTIE in auth response\0".as_ptr()) as *const u8), ((b"lim_process_fils_auth_frame2\0".as_ptr()) as *const u8));
        }
    }
    if ((!((*((*(pe_session)).fils_info)).fils_pmk).is_null()) && (((((*((*(pe_session)).fils_info)).fils_pmk_len) as i32)) != 0)) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((dot11f_ie_rsn).pmkid_count) as i32)))) { break '__kf_loop_1; }
                if ((qdf_mem_cmp((((((((((&raw mut (dot11f_ie_rsn).pmkid)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*((*(pe_session)).fils_info)).fils_pmkid)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u64))) == ((0 as i32))) {
                    pmkid_found = ((1 as i32)) != 0;
                    __qdf_trace_noop((((53 as i32)) as u32), ((b"pmkid match in rsn ie total_count %d\0".as_ptr()) as *const u8), (((dot11f_ie_rsn).pmkid_count) as i32));
                    break '__kf_loop_1;
                }
            }
        }
    }
    if (!(pmkid_found)) {
        if (((0 as u32)) != (lim_process_auth_wrapped_data(pe_session, (((&raw mut (*(rx_auth_frm_body)).wrapped_data)) as *mut u8), ((core::ptr::read_unaligned(((&raw mut (*(rx_auth_frm_body)).wrapped_data_len)) as *const u8)) as u32)))) {
            return ((0 as i32)) != 0;
        }
    }
    status = lim_get_keys(mac_ctx, pe_session, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
    if (((0 as u32)) != (status)) {
        return ((0 as i32)) != 0;
    }
    if (*(pe_session)).is11Rconnection {
        status = lim_generate_fils_pmkr0(pe_session);
        if (((0 as u32)) != (status)) {
            return ((0 as i32)) != 0;
        }
        status = lim_generate_fils_pmkr1_name(mac_ctx, pe_session);
        if (((0 as u32)) != (status)) {
            return ((0 as i32)) != 0;
        }
    }
    status = lim_generate_key_auth(pe_session, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
    if (((0 as u32)) != (status)) {
        return ((0 as i32)) != 0;
    }
    status = lim_generate_ap_key_auth(pe_session, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
    if (((0 as u32)) != (status)) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1816
unsafe extern "C" fn lim_get_auth_type(mut auth_type: u8) -> u32 {
    match ((((auth_type) as i32)) as i128) {
        0 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((2147483647 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 1830
unsafe extern "C" fn lim_get_akm_type(mut vdev: *mut wlan_objmgr_vdev) -> u8 {
    let mut akm: i32 = wlan_crypto_get_param(vdev, (((7 as i32)) as u32));
    if (((akm) & ((2097152 as i32)))) != 0 {
        return (((21 as i32)) as u8);
    } else {
        if (((akm) & ((1048576 as i32)))) != 0 {
            return (((20 as i32)) as u8);
        } else {
            if (((akm) & ((524288 as i32)))) != 0 {
                return (((19 as i32)) as u8);
            } else {
                return (((18 as i32)) as u8);
            }
        }
    }
    0 as u8
}

// source line 1980
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_update_fils_config(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut join_req: *mut cm_vdev_join_req) {
    let mut pe_fils_info: *mut pe_fils_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_fils_session);
    let mut fils_info: *mut wlan_fils_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fils_connection_info);
    let mut dot11f_ie_rsn: sDot11fIERSN = { let mut __init: sDot11fIERSN = core::mem::zeroed();
__init.present = (0 as u8);
__init };
    let mut ret: u32 = 0 as u32;
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl((*(session)).vdev);
    if (!(!(mlme_priv).is_null())) {
        return;
    }
    fils_info = ((*(mlme_priv)).connect_info).fils_con_info;
    if (!(!(fils_info).is_null())) {
        return;
    }
    pe_fils_info = (*(session)).fils_info;
    if (!(!(pe_fils_info).is_null())) {
        return;
    }
    if (!((*(fils_info)).is_fils_connection)) {
        return;
    }
    (*(pe_fils_info)).is_fils_connection = (*(fils_info)).is_fils_connection;
    (*(pe_fils_info)).keyname_nai_length = (((*(fils_info)).key_nai_length) as u8);
    (*(pe_fils_info)).fils_rrk_len = (((*(fils_info)).r_rk_length) as u8);
    (*(pe_fils_info)).akm = lim_get_akm_type((*(session)).vdev);
    (*(pe_fils_info)).auth = ((lim_get_auth_type((*(fils_info)).auth_type)) as u8);
    (*(pe_fils_info)).sequence_number = (((*(fils_info)).erp_sequence_number) as u16);
    if (((*(fils_info)).key_nai_length) > ((((253 as i32)) as u32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Restricting the key_nai_length of %d to max %d\0".as_ptr()) as *const u8), ((b"lim_update_fils_config\0".as_ptr()) as *const u8), (*(fils_info)).key_nai_length, (253 as i32));
        (*(fils_info)).key_nai_length = (((253 as i32)) as u32);
    }
    if ((*(fils_info)).key_nai_length) != 0 {
        (*(pe_fils_info)).keyname_nai_data = ((__qdf_mem_malloc((((*(fils_info)).key_nai_length) as u64), ((b"lim_update_fils_config\0".as_ptr()) as *const u8), (((2019 as i32)) as u32))) as *mut u8);
        if (!(!((*(pe_fils_info)).keyname_nai_data).is_null())) {
            return;
        }
        qdf_mem_copy((((*(pe_fils_info)).keyname_nai_data) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).keyname_nai)) as *mut u8)) as *const core::ffi::c_void), (*(fils_info)).key_nai_length);
    }
    if ((*(fils_info)).r_rk_length) != 0 {
        (*(pe_fils_info)).fils_rrk = ((__qdf_mem_malloc((((*(fils_info)).r_rk_length) as u64), ((b"lim_update_fils_config\0".as_ptr()) as *const u8), (((2030 as i32)) as u32))) as *mut u8);
        if (!(!((*(pe_fils_info)).fils_rrk).is_null())) {
            __qdf_mem_free((((*(pe_fils_info)).keyname_nai_data) as *mut core::ffi::c_void));
            return;
        }
        if (((*(fils_info)).r_rk_length) <= ((((64 as i32)) as u32))) {
            qdf_mem_copy((((*(pe_fils_info)).fils_rrk) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).r_rk)) as *mut u8)) as *const core::ffi::c_void), (*(fils_info)).r_rk_length);
        }
    }
    qdf_mem_copy((((((&raw mut (*(pe_fils_info)).fils_pmkid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).pmkid)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
    (*(pe_fils_info)).rsn_ie_len = ((((*((*(session)).lim_join_req)).rsnIE).length) as u8);
    qdf_mem_copy((((((&raw mut (*(pe_fils_info)).rsn_ie)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*((*(session)).lim_join_req)).rsnIE).rsnIEdata)) as *mut u8)) as *const core::ffi::c_void), ((((*((*(session)).lim_join_req)).rsnIE).length) as u32));
    ret = dot11f_unpack_ie_rsn(((mac_ctx) as *mut core::ffi::c_void), ((((&raw mut (*(pe_fils_info)).rsn_ie)) as *mut u8)).wrapping_offset(((2 as i32)) as isize), (((((((*(pe_fils_info)).rsn_ie_len) as i32)).wrapping_sub((2 as i32)))) as u8), (((&raw mut (dot11f_ie_rsn))) as *mut sDot11fIERSN), ((0 as i32)) != 0);
    if ((ret) == ((0 as u32))) {
        (*(pe_fils_info)).group_mgmt_cipher_present = ((dot11f_ie_rsn).gp_mgmt_cipher_suite_present) != 0;
    } else {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FT-FILS: Invalid RSN IE\0".as_ptr()) as *const u8), ((b"lim_update_fils_config\0".as_ptr()) as *const u8));
    }
    (*(pe_fils_info)).fils_pmk_len = (*(fils_info)).pmk_len;
    if ((*(fils_info)).pmk_len) != 0 {
        (*(pe_fils_info)).fils_pmk = ((__qdf_mem_malloc((((*(fils_info)).pmk_len) as u64), ((b"lim_update_fils_config\0".as_ptr()) as *const u8), (((2072 as i32)) as u32))) as *mut u8);
        if (!(!((*(pe_fils_info)).fils_pmk).is_null())) {
            __qdf_mem_free((((*(pe_fils_info)).keyname_nai_data) as *mut core::ffi::c_void));
            __qdf_mem_free((((*(pe_fils_info)).fils_rrk) as *mut core::ffi::c_void));
            return;
        }
        qdf_mem_copy((((*(pe_fils_info)).fils_pmk) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).pmk)) as *mut u8)) as *const core::ffi::c_void), (((*(fils_info)).pmk_len) as u32));
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"FILS: fils=%d nai-len=%d rrk_len=%d akm=%d auth=%d pmk_len=%d rsn_len:%d\0".as_ptr()) as *const u8), (((*(fils_info)).is_fils_connection) as i32), (*(fils_info)).key_nai_length, (*(fils_info)).r_rk_length, (((*(fils_info)).akm_type) as i32), (((*(fils_info)).auth_type) as i32), (((*(fils_info)).pmk_len) as i32), (((*(pe_fils_info)).rsn_ie_len) as i32));
}

// source line 2101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_create_fils_auth_data(mut mac_ctx: *mut mac_context, mut auth_frame: *mut sSirMacAuthFrameBody, mut session: *mut pe_session, mut frame_len: *mut u32, mut peer_mac_addr: *mut u8) -> u32 {
    let mut frm_len: u16 = (0 as u16);
    let mut wrapped_data_len: i32 = 0 as i32;
    let mut fils_info: *mut pe_fils_session = lim_get_fils_info(session, peer_mac_addr);
    if (!(!(fils_info).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fils_info\0".as_ptr()) as *const u8), ((b"lim_create_fils_auth_data\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if !((*(fils_info)).fils_rik).is_null() {
        __qdf_mem_free((((*(fils_info)).fils_rik) as *mut core::ffi::c_void));
        (*(fils_info)).fils_rik = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if !((*(fils_info)).fils_erp_reauth_pkt).is_null() {
        __qdf_mem_free((((*(fils_info)).fils_erp_reauth_pkt) as *mut core::ffi::c_void));
        (*(fils_info)).fils_erp_reauth_pkt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if ((((core::ptr::read_unaligned(((&raw mut (*(auth_frame)).authAlgoNumber)) as *const u16)) as i32)) == ((4 as i32))) {
        { let __old = frm_len; let __nv = __old.wrapping_add((((((*(fils_info)).rsn_ie_len) as i32)) as u16)); frm_len = __nv; __nv };
        { let __old = frm_len; let __nv = __old.wrapping_add((((19 as i32)) as u16)); frm_len = __nv; __nv };
        { let __old = frm_len; let __nv = __old.wrapping_add((((11 as i32)) as u16)); frm_len = __nv; __nv };
        wrapped_data_len = lim_create_fils_wrapper_data(fils_info);
        if ((wrapped_data_len) < ((0 as i32))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate wrapped data\0".as_ptr()) as *const u8), ((b"lim_create_fils_auth_data\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        if (wrapped_data_len) != 0 {
            { let __old = frm_len; let __nv = __old.wrapping_add(((((wrapped_data_len).wrapping_add((3 as i32)))) as u16)); frm_len = __nv; __nv };
        }
    }
    { let __lp = (frame_len) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((frm_len) as u32)); *__lp = __nv; __nv };
    return (0 as u32);
}

// source line 2152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_fils_connect_params(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut connect_rsp: *mut wlan_cm_connect_resp) {
    let mut fils_info: *mut pe_fils_session = (*(session)).fils_info;
    let mut fils_ie: *mut fils_connect_rsp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fils_connect_rsp_params);
    if (!(lim_is_fils_connection(session))) {
        return;
    }
    if (((((((((!(((*(fils_info)).fils_pmk_len) != 0))) || ((!(((*(fils_info)).tk_len) != 0))))) || ((!(((*(fils_info)).gtk_len) != 0))))) || ((!(!((*(fils_info)).fils_pmk).is_null()))))) || ((!(((*(fils_info)).kek_len) != 0)))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid FILS info pmk len %d kek len %d tk len %d gtk len %d\0".as_ptr()) as *const u8), ((b"populate_fils_connect_params\0".as_ptr()) as *const u8), (((*(fils_info)).fils_pmk_len) as i32), (((*(fils_info)).kek_len) as i32), (((*(fils_info)).tk_len) as i32), (((*(fils_info)).gtk_len) as i32));
        return;
    }
    ((*(connect_rsp)).connect_ies).fils_ie = ((__qdf_mem_malloc((2448u64), ((b"populate_fils_connect_params\0".as_ptr()) as *const u8), (((2171 as i32)) as u32))) as *mut fils_connect_rsp_params);
    if (!(!(((*(connect_rsp)).connect_ies).fils_ie).is_null())) {
        pe_delete_fils_info(session);
        return;
    }
    fils_ie = ((*(connect_rsp)).connect_ies).fils_ie;
    (*(fils_ie)).fils_pmk = ((__qdf_mem_malloc((((*(fils_info)).fils_pmk_len) as u64), ((b"populate_fils_connect_params\0".as_ptr()) as *const u8), (((2178 as i32)) as u32))) as *mut u8);
    if (!(!((*(fils_ie)).fils_pmk).is_null())) {
        __qdf_mem_free(((fils_ie) as *mut core::ffi::c_void));
        ((*(connect_rsp)).connect_ies).fils_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fils_connect_rsp_params);
        pe_delete_fils_info(session);
        return;
    }
    (*(fils_ie)).fils_seq_num = (*(fils_info)).sequence_number;
    (*(fils_ie)).fils_pmk_len = (*(fils_info)).fils_pmk_len;
    qdf_mem_copy((((*(fils_ie)).fils_pmk) as *mut core::ffi::c_void), (((*(fils_info)).fils_pmk) as *const core::ffi::c_void), (((*(fils_info)).fils_pmk_len) as u32));
    qdf_mem_copy((((((&raw mut (*(fils_ie)).fils_pmkid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).fils_pmkid)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
    (*(fils_ie)).kek_len = (*(fils_info)).kek_len;
    qdf_mem_copy((((((&raw mut (*(fils_ie)).kek)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).kek)) as *mut u8)) as *const core::ffi::c_void), (((*(fils_info)).kek_len) as u32));
    (*(fils_ie)).tk_len = (*(fils_info)).tk_len;
    qdf_mem_copy((((((&raw mut (*(fils_ie)).tk)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).tk)) as *mut u8)) as *const core::ffi::c_void), (((*(fils_info)).tk_len) as u32));
    (*(fils_ie)).gtk_len = (*(fils_info)).gtk_len;
    qdf_mem_copy((((((&raw mut (*(fils_ie)).gtk)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).gtk)) as *mut u8)) as *const core::ffi::c_void), (((*(fils_info)).gtk_len) as u32));
    cds_copy_hlp_info((((&raw mut (*(fils_info)).dst_mac)) as *mut qdf_mac_addr), (((&raw mut (*(fils_info)).src_mac)) as *mut qdf_mac_addr), (*(fils_info)).hlp_data_len, (*(fils_info)).hlp_data, (((&raw mut (*(fils_ie)).dst_mac)) as *mut qdf_mac_addr), (((&raw mut (*(fils_ie)).src_mac)) as *mut qdf_mac_addr), (((&raw mut (*(fils_ie)).hlp_data_len)) as *mut u16), (((&raw mut (*(fils_ie)).hlp_data)) as *mut u8));
    __qdf_trace_noop((((53 as i32)) as u32), ((b"FILS connect params copied lim\0".as_ptr()) as *const u8));
}

// source line 2233
unsafe extern "C" fn lim_parse_kde_elements(mut mac_ctx: *mut mac_context, mut fils_info: *mut pe_fils_session, mut kde_list: *mut u8, mut kde_list_len: u8) -> u32 {
    let mut rem_len: u8 = kde_list_len;
    let mut temp_ie: *mut u8 = kde_list;
    let mut elem_id: u8 = 0 as u8;
    let mut data_type: u8 = 0 as u8;
    let mut data_len: u8 = 0 as u8;
    let mut ie_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut current_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut elem_len: u16 = 0 as u16;
    if (((!((kde_list_len) != 0))) || ((!(!(kde_list).is_null())))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: kde_list NULL or kde_list_len %d\0".as_ptr()) as *const u8), ((b"lim_parse_kde_elements\0".as_ptr()) as *const u8), ((kde_list_len) as i32));
        return (((16 as i32)) as u32);
    }
    '__kf_loop_1: while ((((rem_len) as i32)) >= ((2 as i32))) {
        current_ie = temp_ie;
        elem_id = (*({ let __old = temp_ie; let __nv = (__old).wrapping_offset(1); temp_ie = __nv; __old }));
        elem_len = (((*({ let __old = temp_ie; let __nv = (__old).wrapping_offset(1); temp_ie = __nv; __old }))) as u16);
        { let __old = rem_len; let __nv = __old.wrapping_sub((((2 as i32)) as u8)); rem_len = __nv; __nv };
        if ((((((rem_len) as i32)) < (((elem_len) as i32)))) || (((((elem_len) as i32)) > (((kde_list_len) as i32))))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid elem_len %d rem_len %d list_len %d\0".as_ptr()) as *const u8), ((b"lim_parse_kde_elements\0".as_ptr()) as *const u8), ((elem_len) as i32), ((rem_len) as i32), ((kde_list_len) as i32));
            return (((16 as i32)) as u32);
        }
        if ((((elem_len) as i32)) < ((4 as i32))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not enough len to parse elem_len %d\0".as_ptr()) as *const u8), ((b"lim_parse_kde_elements\0".as_ptr()) as *const u8), ((elem_len) as i32));
            return (((16 as i32)) as u32);
        }
        if lim_check_if_vendor_oui_match(mac_ctx, ((b"\x00\x0f\xef\xbf\xbd\0".as_ptr()) as *mut u8), (((3 as i32)) as u8), current_ie, ((elem_len) as u8)) {
            data_type = (*((temp_ie).wrapping_offset(((3 as i32)) as isize)));
            ie_data = (temp_ie).wrapping_offset(((4 as i32)) as isize);
            data_len = ((((((elem_len) as i32)).wrapping_sub((4 as i32)))) as u8);
            match ((((data_type) as i32)) as i128) {
                1 => '__kf_sw_2: {
                    if ((((data_len) as i32)) < ((2 as i32))) {
                        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid KDE data_len %d\0".as_ptr()) as *const u8), ((b"lim_parse_kde_elements\0".as_ptr()) as *const u8), ((data_len) as i32));
                        return (((16 as i32)) as u32);
                    }
                    qdf_mem_copy((((((&raw mut (*(fils_info)).gtk)) as *mut u8)) as *mut core::ffi::c_void), (((ie_data).wrapping_offset(((2 as i32)) as isize)) as *const core::ffi::c_void), ((((((data_len) as i32)).wrapping_sub((2 as i32)))) as u32));
                    (*(fils_info)).gtk_len = ((((((data_len) as i32)).wrapping_sub((2 as i32)))) as u8);
                    break '__kf_sw_2;
                },
                9 => '__kf_sw_2: {
                    if ((((data_len) as i32)) < ((8 as i32))) {
                        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid KDE data_len %d\0".as_ptr()) as *const u8), ((b"lim_parse_kde_elements\0".as_ptr()) as *const u8), ((data_len) as i32));
                        return (((16 as i32)) as u32);
                    }
                    (*(fils_info)).igtk_len = ((((((data_len) as i32)).wrapping_sub((8 as i32)))) as u8);
                    qdf_mem_copy((((((&raw mut (*(fils_info)).igtk)) as *mut u8)) as *mut core::ffi::c_void), (((ie_data).wrapping_offset(((8 as i32)) as isize)) as *const core::ffi::c_void), ((((((data_len) as i32)).wrapping_sub((8 as i32)))) as u32));
                    qdf_mem_copy((((((&raw mut (*(fils_info)).ipn)) as *mut u8)) as *mut core::ffi::c_void), (((ie_data).wrapping_offset(((2 as i32)) as isize)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unknown KDE data type %x\0".as_ptr()) as *const u8), ((b"lim_parse_kde_elements\0".as_ptr()) as *const u8), ((data_type) as i32));
                    break '__kf_sw_2;
                },
            }
        }
        { let __old = temp_ie; let __nv = __old.wrapping_offset((((elem_len) as i32)) as isize); temp_ie = __nv; __nv };
        { let __old = rem_len; let __nv = __old.wrapping_sub(((((elem_len) as i32)) as u8)); rem_len = __nv; __nv };
        ie_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if (!(((*(fils_info)).gtk_len) != 0)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: GTK not found in KDE\0".as_ptr()) as *const u8), ((b"lim_parse_kde_elements\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2319
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_update_fils_hlp_data(mut hlp_frm_src_mac: *mut qdf_mac_addr, mut hlp_frm_dest_mac: *mut qdf_mac_addr, mut frm_hlp_len: u16, mut frm_hlp_data: *mut u8, mut pe_session: *mut pe_session) {
    let mut pe_fils_info: *mut pe_fils_session = (*(pe_session)).fils_info;
    if (!(!(pe_fils_info).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not a fils connection\0".as_ptr()) as *const u8), ((b"lim_update_fils_hlp_data\0".as_ptr()) as *const u8));
        return;
    }
    if ((!(frm_hlp_data).is_null()) && ((((frm_hlp_len) as i32)) != 0)) {
        __qdf_mem_free((((*(pe_fils_info)).hlp_data) as *mut core::ffi::c_void));
        (*(pe_fils_info)).hlp_data = ((__qdf_mem_malloc(((frm_hlp_len) as u64), ((b"lim_update_fils_hlp_data\0".as_ptr()) as *const u8), (((2333 as i32)) as u32))) as *mut u8);
        if (!(!((*(pe_fils_info)).hlp_data).is_null())) {
            return;
        }
        __qdf_trace_noop((((53 as i32)) as u32), ((b"FILS: hlp_data_len:%d\0".as_ptr()) as *const u8), ((frm_hlp_len) as i32));
        cds_copy_hlp_info(hlp_frm_dest_mac, hlp_frm_src_mac, frm_hlp_len, frm_hlp_data, (((&raw mut (*(pe_fils_info)).dst_mac)) as *mut qdf_mac_addr), (((&raw mut (*(pe_fils_info)).src_mac)) as *mut qdf_mac_addr), (((&raw mut (*(pe_fils_info)).hlp_data_len)) as *mut u16), (*(pe_fils_info)).hlp_data);
    }
}

// source line 2347
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_verify_fils_params_assoc_rsp(mut mac_ctx: *mut mac_context, mut session_entry: *mut pe_session, mut assoc_rsp: *mut sSirAssocRsp, mut assoc_cnf: *mut sLimMlmAssocCnf) -> bool {
    let mut fils_info: *mut pe_fils_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_fils_session);
    let mut fils_session: sDot11fIEfils_session = core::mem::zeroed::<sDot11fIEfils_session>();
    let mut fils_key_auth: *mut sDot11fIEfils_key_confirmation = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fIEfils_key_confirmation);
    let mut status: u32 = 0 as u32;
    '__lbl_verify_fils_params_fails: {
        fils_info = (*(session_entry)).fils_info;
        fils_session = (*(assoc_rsp)).fils_session;
        if (!(lim_is_fils_connection(session_entry))) {
            return ((1 as i32)) != 0;
        }
        if (!(!(fils_info).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FILS Info not present\0".as_ptr()) as *const u8), ((b"lim_verify_fils_params_assoc_rsp\0".as_ptr()) as *const u8));
            break '__lbl_verify_fils_params_fails;
        }
        if (!((((*(assoc_rsp)).fils_session).present) != 0)) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FILS IE not present\0".as_ptr()) as *const u8), ((b"lim_verify_fils_params_assoc_rsp\0".as_ptr()) as *const u8));
            break '__lbl_verify_fils_params_fails;
        }
        if (qdf_mem_cmp((((((&raw mut (*(fils_info)).fils_session)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (fils_session).session)) as *mut u8)) as *const core::ffi::c_void), (((8 as i32)) as u64))) != 0 {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FILS session mismatch\0".as_ptr()) as *const u8), ((b"lim_verify_fils_params_assoc_rsp\0".as_ptr()) as *const u8));
            break '__lbl_verify_fils_params_fails;
        }
        fils_key_auth = ((__qdf_mem_malloc((257u64), ((b"lim_verify_fils_params_assoc_rsp\0".as_ptr()) as *const u8), (((2377 as i32)) as u32))) as *mut sDot11fIEfils_key_confirmation);
        if (!(!(fils_key_auth).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed for fils_key_auth\0".as_ptr()) as *const u8), ((b"lim_verify_fils_params_assoc_rsp\0".as_ptr()) as *const u8));
            break '__lbl_verify_fils_params_fails;
        }
        (*(fils_key_auth)) = (*(assoc_rsp)).fils_key_auth;
        if (((((((*(fils_key_auth)).num_key_auth) as i32)) != ((((*(fils_info)).key_auth_len) as i32)))) || ((qdf_mem_cmp((((((&raw mut (*(fils_info)).ap_key_auth_data)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*(fils_key_auth)).key_auth)) as *mut u8)) as *const core::ffi::c_void), (((*(fils_info)).ap_key_auth_len) as u64))) != 0)) {
            lim_fils_data_dump(((b"session keyauth\0".as_ptr()) as *mut u8), (((&raw mut (*(fils_info)).ap_key_auth_data)) as *mut u8), (((*(fils_info)).ap_key_auth_len) as u32));
            lim_fils_data_dump(((b"Pkt keyauth\0".as_ptr()) as *mut u8), (((&raw mut (*(fils_key_auth)).key_auth)) as *mut u8), (((*(fils_key_auth)).num_key_auth) as u32));
            __qdf_mem_free(((fils_key_auth) as *mut core::ffi::c_void));
            break '__lbl_verify_fils_params_fails;
        }
        __qdf_mem_free(((fils_key_auth) as *mut core::ffi::c_void));
        if (!((((*(assoc_rsp)).fils_kde).num_kde_list) != 0)) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FILS KDE list absent\0".as_ptr()) as *const u8), ((b"lim_verify_fils_params_assoc_rsp\0".as_ptr()) as *const u8));
            break '__lbl_verify_fils_params_fails;
        }
        status = lim_parse_kde_elements(mac_ctx, fils_info, (((&raw mut ((*(assoc_rsp)).fils_kde).kde_list)) as *mut u8), ((*(assoc_rsp)).fils_kde).num_kde_list);
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: KDE parsing fails\0".as_ptr()) as *const u8), ((b"lim_verify_fils_params_assoc_rsp\0".as_ptr()) as *const u8));
            break '__lbl_verify_fils_params_fails;
        }
        lim_update_fils_hlp_data((((&raw mut (*(assoc_rsp)).dst_mac)) as *mut qdf_mac_addr), (((&raw mut (*(assoc_rsp)).src_mac)) as *mut qdf_mac_addr), (*(assoc_rsp)).hlp_data_len, (((&raw mut (*(assoc_rsp)).hlp_data)) as *mut u8), session_entry);
        return ((1 as i32)) != 0;
    } // label: verify_fils_params_fails
    (*(assoc_cnf)).resultCode = (((516 as i32)) as u32);
    (*(assoc_cnf)).protStatusCode = (((1 as i32)) as u16);
    return ((0 as i32)) != 0;
    false
}

// source line 2509
unsafe extern "C" fn find_ie_data_after_fils_session_ie(mut mac_ctx: *mut mac_context, mut buf: *mut u8, mut buf_len: u32, mut ie: *mut *mut u8, mut ie_len: *mut u32) -> u32 {
    let mut left: u32 = buf_len;
    let mut ptr: *mut u8 = buf;
    let mut elem_id: u8 = 0 as u8;
    let mut elem_len: u8 = 0 as u8;
    if (((!(!(buf).is_null()))) || ((((0 as u32)) == (buf_len)))) {
        return (((16 as i32)) as u32);
    }
    '__kf_loop_1: while ((left) >= ((((2 as i32)) as u32))) {
        elem_id = (*(ptr).wrapping_offset(((0 as i32)) as isize));
        elem_len = (*(ptr).wrapping_offset(((1 as i32)) as isize));
        { let __old = left; let __nv = __old.wrapping_sub((((2 as i32)) as u32)); left = __nv; __nv };
        if ((((elem_len) as u32)) > (left)) {
            return (((16 as i32)) as u32);
        }
        if ((((((elem_id) as i32)) == ((255 as i32)))) && (((((left) >= ((((3 as i32)) as u32)))) && ((((((*(ptr).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((4 as i32))))))) {
            (*(ie)) = ((((((ptr).wrapping_offset(((1 as i32)) as isize))) as *mut u8)).wrapping_offset(((((*(ptr).wrapping_offset(((1 as i32)) as isize))) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize);
            (*(ie_len)) = ((left).wrapping_sub(((elem_len) as u32)));
            return (0 as u32);
        }
        { let __old = left; let __nv = __old.wrapping_sub(((elem_len) as u32)); left = __nv; __nv };
        { let __old = ptr; let __nv = __old.wrapping_offset((((((elem_len) as i32)).wrapping_add((2 as i32)))) as isize); ptr = __nv; __nv };
    }
    return (((16 as i32)) as u32);
}

// source line 2560
unsafe extern "C" fn fils_aead_encrypt(mut kek: *const u8, mut kek_len: u32, mut own_mac: *const u8, mut bssid: *const u8, mut snonce: *const u8, mut anonce: *const u8, mut data: *const u8, mut data_len: u64, mut plain_text: *mut u8, mut plain_text_len: u64, mut out: *mut u8) -> i32 {
    let mut v: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut aad: [*const u8; 6] = core::mem::zeroed::<[*const u8; 6]>();
    let mut aad_len: [u64; 6] = core::mem::zeroed::<[u64; 6]>();
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        if ((((((kek_len) != ((((32 as i32)) as u32)))) && (((kek_len) != ((((48 as i32)) as u32)))))) && (((kek_len) != ((((64 as i32)) as u32))))) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid key length: %u\0".as_ptr()) as *const u8), ((b"fils_aead_encrypt\0".as_ptr()) as *const u8), kek_len);
            return ((22 as i32)).wrapping_neg();
        }
        if (((((((((((((!(!(own_mac).is_null()))) || ((!(!(bssid).is_null()))))) || ((!(!(snonce).is_null()))))) || ((!(!(anonce).is_null()))))) || (((data_len) == ((0 as u64)))))) || (((plain_text_len) == ((0 as u64)))))) || ((!(!(out).is_null())))) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error missing params mac:%pK bssid:%pK snonce:%pK anonce:%pK data_len:%zu plain_text_len:%zu out:%pK\0".as_ptr()) as *const u8), ((b"fils_aead_encrypt\0".as_ptr()) as *const u8), own_mac, bssid, snonce, anonce, data_len, plain_text_len, out);
            return ((22 as i32)).wrapping_neg();
        }
        if ((plain_text) == (out)) {
            buf = ((__qdf_mem_malloc(plain_text_len, ((b"fils_aead_encrypt\0".as_ptr()) as *const u8), (((2591 as i32)) as u32))) as *mut u8);
            if (!(!(buf).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            qdf_mem_copy(((buf) as *mut core::ffi::c_void), ((plain_text) as *const core::ffi::c_void), ((plain_text_len) as u32));
        } else {
            buf = plain_text;
        }
        (*((((&raw mut (aad))) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)) = own_mac;
        (*((((&raw mut (aad_len))) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = (((6 as i32)) as u64);
        (*((((&raw mut (aad))) as *mut *const u8)).wrapping_offset(((1 as i32)) as isize)) = bssid;
        (*((((&raw mut (aad_len))) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = (((6 as i32)) as u64);
        (*((((&raw mut (aad))) as *mut *const u8)).wrapping_offset(((2 as i32)) as isize)) = snonce;
        (*((((&raw mut (aad_len))) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = (((16 as i32)) as u64);
        (*((((&raw mut (aad))) as *mut *const u8)).wrapping_offset(((3 as i32)) as isize)) = anonce;
        (*((((&raw mut (aad_len))) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = (((16 as i32)) as u64);
        (*((((&raw mut (aad))) as *mut *const u8)).wrapping_offset(((4 as i32)) as isize)) = data;
        (*((((&raw mut (aad_len))) as *mut u64)).wrapping_offset(((4 as i32)) as isize)) = data_len;
        (*((((&raw mut (aad))) as *mut *const u8)).wrapping_offset(((5 as i32)) as isize)) = ((buf) as *const u8);
        (*((((&raw mut (aad_len))) as *mut u64)).wrapping_offset(((5 as i32)) as isize)) = plain_text_len;
        ret = qdf_aes_s2v(kek, { let __a: u32 = kek_len; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, (((&raw mut (aad))) as *mut *const u8), (((&raw mut (aad_len))) as *mut u64), (((6 as i32)) as u64), (((&raw mut (v))) as *mut u8));
        if (ret) != 0 {
            break '__lbl_error;
        }
        qdf_mem_copy(((out) as *mut core::ffi::c_void), (((((&raw mut (v))) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
        { let __lp = ((((((&raw mut (v))) as *mut u8)).wrapping_offset(((12 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old & ((((127 as i32)) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (v))) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old & ((((127 as i32)) as u8))); *__lp = __nv; __nv };
        ret = qdf_aes_ctr((kek).wrapping_offset(({ let __a: u32 = kek_len; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize), { let __a: u32 = kek_len; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, (((&raw mut (v))) as *mut u8), ((buf) as *const u8), plain_text_len, (out).wrapping_offset(((16 as i32)) as isize), ((1 as i32)) != 0);
    } // label: error
    if ((plain_text) == (out)) {
        __qdf_mem_free(((buf) as *mut core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 2637
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aead_encrypt_assoc_req(mut mac_ctx: *mut mac_context, mut pe_session: *mut pe_session, mut frm: *mut u8, mut frm_len: *mut u32) -> u32 {
    let mut plain_text: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut plain_text_len: u32 = (0 as u32);
    let mut data_len: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut fils_info: *mut pe_fils_session = (*(pe_session)).fils_info;
    data = (frm).wrapping_offset(((24u64)) as isize);
    status = find_ie_data_after_fils_session_ie(mac_ctx, (data).wrapping_offset(((4 as i32)) as isize), (((*(frm_len))).wrapping_sub((((4 as i32)) as u32))), (((&raw mut (plain_text))) as *mut *mut u8), (((&raw mut (plain_text_len))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not find FILS session IE\0".as_ptr()) as *const u8), ((b"aead_encrypt_assoc_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    data_len = (((*(frm_len))).wrapping_sub(plain_text_len));
    lim_fils_data_dump(((b"Plain text: \0".as_ptr()) as *mut u8), plain_text, plain_text_len);
    if (fils_aead_encrypt((((((&raw mut (*(fils_info)).kek)) as *mut u8)) as *const u8), (((*(fils_info)).kek_len) as u32), (((((&raw mut (*(pe_session)).self_mac_addr)) as *mut u8)) as *const u8), (((((&raw mut (*(pe_session)).bssId)) as *mut u8)) as *const u8), (((((&raw mut (*(fils_info)).fils_nonce)) as *mut u8)) as *const u8), (((((&raw mut ((*(fils_info)).auth_info).fils_nonce)) as *mut u8)) as *const u8), ((data) as *const u8), ((data_len) as u64), plain_text, ((plain_text_len) as u64), plain_text)) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AEAD Encryption fails!\0".as_ptr()) as *const u8), ((b"aead_encrypt_assoc_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    { let __lp = (frm_len) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((16 as i32)) as u32)); *__lp = __nv; __nv };
    return (0 as u32);
}

// source line 2774
unsafe extern "C" fn fils_aead_decrypt(mut kek: *const u8, mut kek_len: u32, mut own_mac: *const u8, mut bssid: *const u8, mut snonce: *const u8, mut anonce: *const u8, mut data: *const u8, mut data_len: u64, mut ciphered_text: *mut u8, mut ciphered_text_len: u64, mut plain_text: *mut u8) -> i32 {
    let mut aad: [*const u8; 6] = core::mem::zeroed::<[*const u8; 6]>();
    let mut aad_len: [u64; 6] = core::mem::zeroed::<[u64; 6]>();
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_len: u64 = 0 as u64;
    let mut v: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut siv: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        if ((((((kek_len) != ((((32 as i32)) as u32)))) && (((kek_len) != ((((48 as i32)) as u32)))))) && (((kek_len) != ((((64 as i32)) as u32))))) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid key length: %u\0".as_ptr()) as *const u8), ((b"fils_aead_decrypt\0".as_ptr()) as *const u8), kek_len);
            return ((22 as i32)).wrapping_neg();
        }
        if (((((((((((((!(!(own_mac).is_null()))) || ((!(!(bssid).is_null()))))) || ((!(!(snonce).is_null()))))) || ((!(!(anonce).is_null()))))) || (((data_len) == ((0 as u64)))))) || (((ciphered_text_len) < ((((16 as i32)) as u64)))))) || ((!(!(plain_text).is_null())))) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error missing params mac:%pK bssid:%pK snonce:%pK anonce:%pK data_len:%zu ciphered_text_len:%zu plain_text:%pK\0".as_ptr()) as *const u8), ((b"fils_aead_decrypt\0".as_ptr()) as *const u8), own_mac, bssid, snonce, anonce, data_len, ciphered_text_len, plain_text);
            return ((22 as i32)).wrapping_neg();
        }
        qdf_mem_copy((((((&raw mut (v))) as *mut u8)) as *mut core::ffi::c_void), ((ciphered_text) as *const core::ffi::c_void), (((16 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (siv))) as *mut u8)) as *mut core::ffi::c_void), ((ciphered_text) as *const core::ffi::c_void), (((16 as i32)) as u32));
        { let __lp = ((((((&raw mut (v))) as *mut u8)).wrapping_offset(((12 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old & ((((127 as i32)) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (v))) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old & ((((127 as i32)) as u8))); *__lp = __nv; __nv };
        buf_len = ((ciphered_text_len).wrapping_sub((((16 as i32)) as u64)));
        if ((ciphered_text) == (plain_text)) {
            buf = ((__qdf_mem_malloc(buf_len, ((b"fils_aead_decrypt\0".as_ptr()) as *const u8), (((2814 as i32)) as u32))) as *mut u8);
            if (!(!(buf).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            qdf_mem_copy(((buf) as *mut core::ffi::c_void), (((ciphered_text).wrapping_offset(((16 as i32)) as isize)) as *const core::ffi::c_void), ((buf_len) as u32));
        } else {
            buf = (ciphered_text).wrapping_offset(((16 as i32)) as isize);
        }
        ret = qdf_aes_ctr((kek).wrapping_offset(({ let __a: u32 = kek_len; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize), { let __a: u32 = kek_len; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, (((&raw mut (v))) as *mut u8), ((buf) as *const u8), buf_len, plain_text, ((0 as i32)) != 0);
        if (ret) != 0 {
            break '__lbl_error;
        }
        (*((((&raw mut (aad))) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)) = bssid;
        (*((((&raw mut (aad_len))) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = (((6 as i32)) as u64);
        (*((((&raw mut (aad))) as *mut *const u8)).wrapping_offset(((1 as i32)) as isize)) = own_mac;
        (*((((&raw mut (aad_len))) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = (((6 as i32)) as u64);
        (*((((&raw mut (aad))) as *mut *const u8)).wrapping_offset(((2 as i32)) as isize)) = anonce;
        (*((((&raw mut (aad_len))) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = (((16 as i32)) as u64);
        (*((((&raw mut (aad))) as *mut *const u8)).wrapping_offset(((3 as i32)) as isize)) = snonce;
        (*((((&raw mut (aad_len))) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = (((16 as i32)) as u64);
        (*((((&raw mut (aad))) as *mut *const u8)).wrapping_offset(((4 as i32)) as isize)) = data;
        (*((((&raw mut (aad_len))) as *mut u64)).wrapping_offset(((4 as i32)) as isize)) = data_len;
        (*((((&raw mut (aad))) as *mut *const u8)).wrapping_offset(((5 as i32)) as isize)) = ((plain_text) as *const u8);
        (*((((&raw mut (aad_len))) as *mut u64)).wrapping_offset(((5 as i32)) as isize)) = buf_len;
        ret = qdf_aes_s2v(kek, { let __a: u32 = kek_len; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, (((&raw mut (aad))) as *mut *const u8), (((&raw mut (aad_len))) as *mut u64), (((6 as i32)) as u64), (((&raw mut (v))) as *mut u8));
        if (ret) != 0 {
            break '__lbl_error;
        }
        if ((memcmp((((((&raw mut (v))) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (siv))) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u64))) != ((0 as i32))) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: siv not same as frame siv\0".as_ptr()) as *const u8), ((b"fils_aead_decrypt\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
        }
    } // label: error
    if ((ciphered_text) == (plain_text)) {
        __qdf_mem_free(((buf) as *mut core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 2861
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aead_decrypt_assoc_rsp(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut ar: *mut sDot11fAssocResponse, mut p_frame: *mut u8, mut n_frame: *mut u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut data_len: u32 = 0 as u32;
    let mut fils_ies_len: u32 = 0 as u32;
    let mut fils_ies: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut fils_info: *mut pe_fils_session = (*(session)).fils_info;
    if (((*(n_frame))) < ((((6 as i32)) as u32))) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"payload len is less than ASSOC RES offset\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = find_ie_data_after_fils_session_ie(mac_ctx, (p_frame).wrapping_offset(((6 as i32)) as isize), (((*(n_frame))).wrapping_sub((((6 as i32)) as u32))), (((&raw mut (fils_ies))) as *mut *mut u8), (((&raw mut (fils_ies_len))) as *mut u32));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FILS session IE not present\0".as_ptr()) as *const u8), ((b"aead_decrypt_assoc_rsp\0".as_ptr()) as *const u8));
        return status;
    }
    data_len = (((*(n_frame))).wrapping_sub(fils_ies_len));
    if (fils_aead_decrypt((((((&raw mut (*(fils_info)).kek)) as *mut u8)) as *const u8), (((*(fils_info)).kek_len) as u32), (((((&raw mut (*(session)).self_mac_addr)) as *mut u8)) as *const u8), (((((&raw mut (*(session)).bssId)) as *mut u8)) as *const u8), (((((&raw mut (*(fils_info)).fils_nonce)) as *mut u8)) as *const u8), (((((&raw mut ((*(fils_info)).auth_info).fils_nonce)) as *mut u8)) as *const u8), ((p_frame) as *const u8), ((data_len) as u64), fils_ies, ((fils_ies_len) as u64), fils_ies)) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AEAD decryption fails\0".as_ptr()) as *const u8), ((b"aead_decrypt_assoc_rsp\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    lim_fils_data_dump(((b"Plain text: \0".as_ptr()) as *mut u8), fils_ies, ((fils_ies_len).wrapping_sub((((16 as i32)) as u32))));
    { let __lp = (n_frame) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((((16 as i32)) as u32)); *__lp = __nv; __nv };
    return status;
}

