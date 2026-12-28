// ===========================================================================
// LAYER 1: Module Core Logic — qdf_crypto
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/qdf_crypto.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_get_keyed_hash: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_get_keyed_hash ; .previous");

// source line 45
unsafe extern "C" fn xor(mut a: *mut u8, mut b: *const u8, mut len: u64) {
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < (len))) { break '__kf_loop_1; }
            { let __lp = (((a).wrapping_offset((i) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old ^ ((((((*(b).wrapping_offset((i) as isize))) as i32)) as u8))); *__lp = __nv; __nv };
        }
    }
}

// source line 53
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_get_hash(mut r#type: *mut u8, mut element_cnt: u8, mut addr: *mut *mut u8, mut addr_len: *mut u32, mut hash: *mut i8) -> i32 {
    return qdf_get_hmac_hash(r#type, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (0 as u32), element_cnt, addr, addr_len, hash);
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_get_hmac_hash(mut r#type: *mut u8, mut key: *mut u8, mut keylen: u32, mut element_cnt: u8, mut addr: *mut *mut u8, mut addr_len: *mut u32, mut hash: *mut i8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut src_len: [u64; 10] = core::mem::zeroed::<[u64; 10]>();
    if ((((element_cnt) as i32)) > ((10 as i32))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid element count %d\0".as_ptr()) as *const u8), ((b"qdf_get_hmac_hash\0".as_ptr()) as *const u8), ((element_cnt) as i32));
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((element_cnt) as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (src_len))) as *mut u64)).wrapping_offset((i) as isize)) = (((*(addr_len).wrapping_offset((i) as isize))) as u64);
        }
    }
    return qdf_get_keyed_hash(((r#type) as *const u8), ((key) as *const u8), keylen, ((addr) as *mut *const u8), (((&raw mut (src_len))) as *mut u64), ((element_cnt) as u64), ((hash) as *mut u8));
}

// source line 83
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_default_hmac_sha256_kdf(mut secret: *mut u8, mut secret_len: u32, mut label: *mut u8, mut optional_data: *mut u8, mut optional_data_len: u32, mut key: *mut u8, mut keylen: u32) -> u32 {
    let mut tmp_hash: [u8; 32] = { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut count: u8 = (((1 as i32)) as u8);
    let mut addr: [*mut u8; 4] = core::mem::zeroed::<[*mut u8; 4]>();
    let mut len: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut current_position: u32 = (0 as u32);
    let mut remaining_data: u32 = (((32 as i32)) as u32);
    (*((((&raw mut (addr))) as *mut *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((&raw mut (tmp_hash))) as *mut u8);
    (*((((&raw mut (len))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((32 as i32)) as u32);
    (*((((&raw mut (addr))) as *mut *mut u8)).wrapping_offset(((1 as i32)) as isize)) = label;
    (*((((&raw mut (len))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((((strlen(((label) as *const u8))).wrapping_add((((1 as i32)) as u64)))) as u32);
    (*((((&raw mut (addr))) as *mut *mut u8)).wrapping_offset(((2 as i32)) as isize)) = optional_data;
    (*((((&raw mut (len))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = optional_data_len;
    (*((((&raw mut (addr))) as *mut *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((&raw mut (count))) as *mut u8);
    (*((((&raw mut (len))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (((1 as i32)) as u32);
    if ((((keylen) == ((0 as u32)))) || (((keylen) > ((((8160 as i32)) as u32))))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid key length %d\0".as_ptr()) as *const u8), ((b"qdf_default_hmac_sha256_kdf\0".as_ptr()) as *const u8), keylen);
        return (((16 as i32)) as u32);
    }
    if ((qdf_get_hmac_hash(((b"hmac(sha256)\0".as_ptr()) as *mut u8), secret, secret_len, (((3 as i32)) as u8), (((((((&raw mut (addr))) as *mut *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut *mut u8), (((((((&raw mut (len))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32), (((((&raw mut (tmp_hash))) as *mut u8)) as *mut i8))) < ((0 as i32))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get hmac hash\0".as_ptr()) as *const u8), ((b"qdf_default_hmac_sha256_kdf\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_mem_copy((((key).wrapping_offset((current_position) as isize)) as *mut core::ffi::c_void), (((((&raw mut (tmp_hash))) as *mut u8)) as *const core::ffi::c_void), remaining_data);
    { let __old = current_position; let __nv = __old.wrapping_add(remaining_data); current_position = __nv; __nv };
    {
        count = (((2 as i32)) as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
            if !(((current_position) < (keylen))) { break '__kf_loop_1; }
            remaining_data = ((keylen).wrapping_sub(current_position));
            if ((remaining_data) > ((((32 as i32)) as u32))) {
                remaining_data = (((32 as i32)) as u32);
            }
            if ((qdf_get_hmac_hash(((b"hmac(sha256)\0".as_ptr()) as *mut u8), secret, secret_len, (((4 as i32)) as u8), (((&raw mut (addr))) as *mut *mut u8), (((&raw mut (len))) as *mut u32), (((((&raw mut (tmp_hash))) as *mut u8)) as *mut i8))) < ((0 as i32))) {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get hmac hash\0".as_ptr()) as *const u8), ((b"qdf_default_hmac_sha256_kdf\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            qdf_mem_copy((((key).wrapping_offset((current_position) as isize)) as *mut core::ffi::c_void), (((((&raw mut (tmp_hash))) as *mut u8)) as *const core::ffi::c_void), remaining_data);
            { let __old = current_position; let __nv = __old.wrapping_add(remaining_data); current_position = __nv; __nv };
        }
    }
    return (0 as u32);
}

// source line 140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_update_dbl(mut d: *mut u8) {
    let mut i: i32 = 0 as i32;
    let mut msb: u8 = 0 as u8;
    let mut msb_prev: u8 = (0 as u8);
    {
        i = (15 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_1; }
            msb = (((((((*(d).wrapping_offset((i) as isize))) as i32)) & ((128 as i32)))) as u8);
            (*(d).wrapping_offset((i) as isize)) = (((((((*(d).wrapping_offset((i) as isize))) as i32)) << (((1 as i32)) as u32))) as u8);
            { let __lp = (((d).wrapping_offset((i) as isize))) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((if (((msb_prev) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u8)); *__lp = __nv; __nv };
            msb_prev = msb;
        }
    }
    if (msb) != 0 {
        { let __lp = (((d).wrapping_offset(((15 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old ^ ((((135 as i32)) as u8))); *__lp = __nv; __nv };
    }
}

// source line 157
#[inline(always)]
unsafe extern "C" fn xor_128(mut a: *const u8, mut b: *const u8, mut out: *mut u8) {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
            (*(out).wrapping_offset((i) as isize)) = (((((((*(a).wrapping_offset((i) as isize))) as i32)) ^ ((((*(b).wrapping_offset((i) as isize))) as i32)))) as u8);
        }
    }
}

// source line 165
#[inline(always)]
unsafe extern "C" fn leftshift_onebit(mut input: *const u8, mut output: *mut u8) {
    let mut i: i32 = 0 as i32;
    let mut overflow: i32 = (0 as i32);
    {
        i = (15 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_1; }
            (*(output).wrapping_offset((i) as isize)) = (((((((*(input).wrapping_offset((i) as isize))) as i32)) << (((1 as i32)) as u32))) as u8);
            { let __lp = (((output).wrapping_offset((i) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | (((overflow) as u8))); *__lp = __nv; __nv };
            overflow = (if ((((((*(input).wrapping_offset((i) as isize))) as i32)) & ((128 as i32)))) != 0 { (1 as i32) } else { (0 as i32) });
        }
    }
}

// source line 178
unsafe extern "C" fn generate_subkey(mut aes_ctx: *mut aes_enckey, mut k1: *mut u8, mut k2: *mut u8) {
    let mut l: [u8; 16] = { let mut __init: [u8; 16] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (0 as u8);
__init[2] = (0 as u8);
__init[3] = (0 as u8);
__init[4] = (0 as u8);
__init[5] = (0 as u8);
__init[6] = (0 as u8);
__init[7] = (0 as u8);
__init[8] = (0 as u8);
__init[9] = (0 as u8);
__init[10] = (0 as u8);
__init[11] = (0 as u8);
__init[12] = (0 as u8);
__init[13] = (0 as u8);
__init[14] = (0 as u8);
__init[15] = (0 as u8);
__init };
    let mut tmp: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut const_rb: [u8; 16] = { let mut __init: [u8; 16] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (0 as u8);
__init[2] = (0 as u8);
__init[3] = (0 as u8);
__init[4] = (0 as u8);
__init[5] = (0 as u8);
__init[6] = (0 as u8);
__init[7] = (0 as u8);
__init[8] = (0 as u8);
__init[9] = (0 as u8);
__init[10] = (0 as u8);
__init[11] = (0 as u8);
__init[12] = (0 as u8);
__init[13] = (0 as u8);
__init[14] = (0 as u8);
__init[15] = (((135 as i32)) as u8);
__init };
    let mut const_zero: [u8; 16] = { let mut __init: [u8; 16] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (0 as u8);
__init[2] = (0 as u8);
__init[3] = (0 as u8);
__init[4] = (0 as u8);
__init[5] = (0 as u8);
__init[6] = (0 as u8);
__init[7] = (0 as u8);
__init[8] = (0 as u8);
__init[9] = (0 as u8);
__init[10] = (0 as u8);
__init[11] = (0 as u8);
__init[12] = (0 as u8);
__init[13] = (0 as u8);
__init[14] = (0 as u8);
__init[15] = (0 as u8);
__init };
    aes_encrypt({ let mut __init: aes_encrypt_arg = core::mem::zeroed();
__init.enc_key = ((aes_ctx) as *const aes_enckey);
__init }, (((&raw mut (l))) as *mut u8), (((((&raw mut (const_zero))) as *const u8)) as *mut u8));
    if (((((((*((((&raw mut (l))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((128 as i32)))) == ((0 as i32))) {
        leftshift_onebit((((((&raw mut (l))) as *mut u8)) as *const u8), k1);
    } else {
        leftshift_onebit((((((&raw mut (l))) as *mut u8)) as *const u8), (((&raw mut (tmp))) as *mut u8));
        xor_128((((((&raw mut (tmp))) as *mut u8)) as *const u8), (((&raw mut (const_rb))) as *const u8), k1);
    }
    if (((((((*(k1).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((128 as i32)))) == ((0 as i32))) {
        leftshift_onebit(((k1) as *const u8), k2);
    } else {
        leftshift_onebit(((k1) as *const u8), (((&raw mut (tmp))) as *mut u8));
        xor_128((((((&raw mut (tmp))) as *mut u8)) as *const u8), (((&raw mut (const_rb))) as *const u8), k2);
    }
}

// source line 247
#[inline(always)]
unsafe extern "C" fn padding(mut lastb: *const u8, mut pad: *mut u8, mut length: u16) {
    let mut j: u8 = 0 as u8;
    {
        j = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
            if ((((j) as i32)) < (((length) as i32))) {
                (*(pad).wrapping_offset((j) as isize)) = (*(lastb).wrapping_offset((j) as isize));
            } else {
                if ((((j) as i32)) == (((length) as i32))) {
                    (*(pad).wrapping_offset((j) as isize)) = (((128 as i32)) as u8);
                } else {
                    (*(pad).wrapping_offset((j) as isize)) = (0 as u8);
                }
            }
        }
    }
}

// source line 263
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_crypto_aes_128_cmac(mut key: *const u8, mut data: *const u8, mut len: u16, mut mic: *mut u8) -> i32 {
    let mut x: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut y: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut m_last: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut padded: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut k1: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut k2: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut cmp_blk: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut num_block: i32 = { let __a: i32 = ((((len) as i32)).wrapping_add((15 as i32))); let __b: i32 = (16 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    let mut aes_ctx: aes_enckey = core::mem::zeroed::<aes_enckey>();
    let mut ret: i32 = aes_prepareenckey((((&raw mut (aes_ctx))) as *mut aes_enckey), key, (((16 as i32)) as u64));
    if (ret) != 0 {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: aes_expandkey failed (%d)\0".as_ptr()) as *const u8), ((b"qdf_crypto_aes_128_cmac\0".as_ptr()) as *const u8), ret);
        return ret;
    }
    generate_subkey((((&raw mut (aes_ctx))) as *mut aes_enckey), (((&raw mut (k1))) as *mut u8), (((&raw mut (k2))) as *mut u8));
    if ((num_block) == ((0 as i32))) {
        num_block = (1 as i32);
        cmp_blk = (0 as i32);
    } else {
        cmp_blk = (if (({ let __a: i32 = ((len) as i32); let __b: i32 = (16 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as i32))) { (1 as i32) } else { (0 as i32) });
    }
    if (cmp_blk) != 0 {
        xor_128(((((data).wrapping_offset(((((16 as i32)).wrapping_mul(((num_block).wrapping_sub((1 as i32)))))) as isize))) as *const u8), (((((&raw mut (k1))) as *mut u8)) as *const u8), (((&raw mut (m_last))) as *mut u8));
    } else {
        padding(((((data).wrapping_offset(((((16 as i32)).wrapping_mul(((num_block).wrapping_sub((1 as i32)))))) as isize))) as *const u8), (((&raw mut (padded))) as *mut u8), (({ let __a: i32 = ((len) as i32); let __b: i32 = (16 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u16));
        xor_128((((((&raw mut (padded))) as *mut u8)) as *const u8), (((((&raw mut (k2))) as *mut u8)) as *const u8), (((&raw mut (m_last))) as *mut u8));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (x))) as *mut u8)).wrapping_offset((i) as isize)) = (0 as u8);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((num_block).wrapping_sub((1 as i32)))))) { break '__kf_loop_2; }
            xor_128((((((&raw mut (x))) as *mut u8)) as *const u8), ((((data).wrapping_offset(((((16 as i32)).wrapping_mul(i))) as isize))) as *const u8), (((&raw mut (y))) as *mut u8));
            aes_encrypt({ let mut __init: aes_encrypt_arg = core::mem::zeroed();
__init.enc_key = (((((&raw mut (aes_ctx))) as *mut aes_enckey)) as *const aes_enckey);
__init }, (((&raw mut (x))) as *mut u8), (((&raw mut (y))) as *mut u8));
        }
    }
    xor_128((((((&raw mut (x))) as *mut u8)) as *const u8), (((((&raw mut (m_last))) as *mut u8)) as *const u8), (((&raw mut (y))) as *mut u8));
    aes_encrypt({ let mut __init: aes_encrypt_arg = core::mem::zeroed();
__init.enc_key = (((((&raw mut (aes_ctx))) as *mut aes_enckey)) as *const aes_enckey);
__init }, (((&raw mut (x))) as *mut u8), (((&raw mut (y))) as *mut u8));
    aes_zeroize_enckey((((&raw mut (aes_ctx))) as *mut aes_enckey));
    memcpy(((mic) as *mut core::ffi::c_void), (((((&raw mut (x))) as *mut u8)) as *const core::ffi::c_void), (((8 as i32)) as u64));
    return (0 as i32);
}

// source line 417
unsafe extern "C" fn set_desc_flags(mut desc: *mut shash_desc, mut tfm: *mut crypto_shash) {
}

// source line 422
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_get_keyed_hash(mut alg: *const u8, mut key: *const u8, mut key_len: u32, mut src: *mut *const u8, mut src_len: *mut u64, mut num_elements: u64, mut out: *mut u8) -> i32 {
    let mut tfm: *mut crypto_shash = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_shash);
    let mut ret: i32 = 0 as i32;
    let mut i: u64 = 0 as u64;
    let mut __desc_desc: [u8; 377] = core::mem::zeroed::<[u8; 377]>();
    let mut desc: *mut shash_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut shash_desc);
    '__lbl_error: {
        tfm = crypto_alloc_shash(alg, (0 as u32), (((128 as i32)) as u32));
        if __kforge_is_err(((tfm) as *const core::ffi::c_void)) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate transformation for %s: %ld\0".as_ptr()) as *const u8), ((b"qdf_get_keyed_hash\0".as_ptr()) as *const u8), alg, __kforge_ptr_err(((tfm) as *const core::ffi::c_void)));
            return ((22 as i32)).wrapping_neg();
        }
        if ((!(key).is_null()) && ((key_len) != 0)) {
            ret = crypto_shash_setkey(tfm, key, key_len);
            if (ret) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set key failed for %s, ret:%d\0".as_ptr()) as *const u8), ((b"qdf_get_keyed_hash\0".as_ptr()) as *const u8), alg, (ret).wrapping_neg());
                break '__lbl_error;
            }
        }
        {
            desc = (((((&raw mut (__desc_desc))) as *mut u8)) as *mut shash_desc);
            (*(desc)).tfm = tfm;
            set_desc_flags(desc, tfm);
            ret = crypto_shash_init(desc);
            if (ret) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to init hash for %s, ret:%d\0".as_ptr()) as *const u8), ((b"qdf_get_keyed_hash\0".as_ptr()) as *const u8), alg, (ret).wrapping_neg());
                break '__lbl_error;
            }
            {
                i = (0 as u64);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (num_elements))) { break '__kf_loop_1; }
                    ret = crypto_shash_update(desc, (*(src).wrapping_offset((i) as isize)), (((*(src_len).wrapping_offset((i) as isize))) as u32));
                    if (ret) != 0 {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to update hash for %s, ret:%d\0".as_ptr()) as *const u8), ((b"qdf_get_keyed_hash\0".as_ptr()) as *const u8), alg, (ret).wrapping_neg());
                        break '__lbl_error;
                    }
                }
            }
            ret = crypto_shash_final(desc, out);
            if (ret) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get digest for %s, ret:%d\0".as_ptr()) as *const u8), ((b"qdf_get_keyed_hash\0".as_ptr()) as *const u8), alg, (ret).wrapping_neg());
            }
        }
    } // label: error
    crypto_free_shash(tfm);
    return ret;
    0 as i32
}

// source line 488
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_aes_s2v(mut key: *const u8, mut key_len: u32, mut s: *mut *const u8, mut s_len: *mut u64, mut num_s: u64, mut out: *mut u8) -> i32 {
    let mut alg: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut d: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut buf: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut buf_len: u64 = 0 as u64;
    let mut a: [*const u8; 1] = core::mem::zeroed::<[*const u8; 1]>();
    let mut i: u32 = 0 as u32;
    let mut t: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut t_len: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        alg = ((b"cmac(aes)\0".as_ptr()) as *const u8);
        buf = { let mut __init: [u8; 16] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        buf_len = (((16 as i32)) as u64);
        t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        if ((num_s) == ((0 as u64))) {
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u8);
            (*((((&raw mut (a))) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)) = (((((&raw mut (buf))) as *mut u8)) as *const u8);
            ret = qdf_get_keyed_hash(alg, key, key_len, (((&raw mut (a))) as *mut *const u8), (((&raw mut (buf_len))) as *mut u64), (((1 as i32)) as u64), out);
            return ret;
        }
        (*((((&raw mut (a))) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)) = (((((&raw mut (buf))) as *mut u8)) as *const u8);
        ret = qdf_get_keyed_hash(alg, key, key_len, (((&raw mut (a))) as *mut *const u8), (((&raw mut (buf_len))) as *mut u64), (((1 as i32)) as u64), (((&raw mut (d))) as *mut u8));
        if (ret) != 0 {
            break '__lbl_error;
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < (((num_s).wrapping_sub((((1 as i32)) as u64)))))) { break '__kf_loop_1; }
                qdf_update_dbl((((&raw mut (d))) as *mut u8));
                ret = qdf_get_keyed_hash(alg, key, key_len, ((((s).wrapping_offset((i) as isize))) as *mut *const u8), ((((s_len).wrapping_offset((i) as isize))) as *mut u64), (((1 as i32)) as u64), (((&raw mut (buf))) as *mut u8));
                if (ret) != 0 {
                    break '__lbl_error;
                }
                xor((((&raw mut (d))) as *mut u8), (((((&raw mut (buf))) as *mut u8)) as *const u8), (((16 as i32)) as u64));
            }
        }
        if (((*(s_len).wrapping_offset((i) as isize))) >= ((((16 as i32)) as u64))) {
            t = ((__qdf_mem_malloc((*(s_len).wrapping_offset((i) as isize)), ((b"qdf_aes_s2v\0".as_ptr()) as *const u8), (((529 as i32)) as u32))) as *mut u8);
            if (!(!(t).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            qdf_mem_copy(((t) as *mut core::ffi::c_void), (((*(s).wrapping_offset((i) as isize))) as *const core::ffi::c_void), (((*(s_len).wrapping_offset((i) as isize))) as u32));
            xor(((t).wrapping_offset(((*(s_len).wrapping_offset((i) as isize))) as isize)).wrapping_offset((((16 as i32)) as isize).wrapping_neg()), (((((&raw mut (d))) as *mut u8)) as *const u8), (((16 as i32)) as u64));
            t_len = (*(s_len).wrapping_offset((i) as isize));
        } else {
            qdf_update_dbl((((&raw mut (d))) as *mut u8));
            qdf_mem_zero((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), (((16 as i32)) as u32));
            qdf_mem_copy((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), (((*(s).wrapping_offset((i) as isize))) as *const core::ffi::c_void), (((*(s_len).wrapping_offset((i) as isize))) as u32));
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((*(s_len).wrapping_offset((i) as isize))) as isize)) = (((128 as i32)) as u8);
            xor((((&raw mut (d))) as *mut u8), (*(s).wrapping_offset((i) as isize)), (((16 as i32)) as u64));
            t = (((&raw mut (d))) as *mut u8);
            t_len = (((16 as i32)) as u64);
        }
        (*((((&raw mut (a))) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)) = ((t) as *const u8);
        ret = qdf_get_keyed_hash(alg, key, key_len, (((&raw mut (a))) as *mut *const u8), (((&raw mut (t_len))) as *mut u64), (((1 as i32)) as u64), out);
    } // label: error
    if ((!(t).is_null()) && (((t) != ((((&raw mut (d))) as *mut u8))))) {
        __qdf_mem_free(((t) as *mut core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 558
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_aes_ctr(mut key: *const u8, mut key_len: u32, mut siv: *mut u8, mut src: *const u8, mut src_len: u64, mut dest: *mut u8, mut enc: bool) -> i32 {
    let mut tfm: *mut crypto_skcipher = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_skcipher);
    let mut req: *mut skcipher_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut skcipher_request);
    let mut sg_in: scatterlist = core::mem::zeroed::<scatterlist>();
    let mut sg_out: scatterlist = core::mem::zeroed::<scatterlist>();
    let mut ret: i32 = 0 as i32;
    if (!(((if ((((((key_len) == ((((16 as i32)) as u32)))) || (((key_len) == ((((32 as i32)) as u32)))))) || (((key_len) == ((((48 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid key length: %u\0".as_ptr()) as *const u8), ((b"qdf_aes_ctr\0".as_ptr()) as *const u8), key_len);
        return ((22 as i32)).wrapping_neg();
    }
    tfm = crypto_alloc_skcipher(((b"ctr(aes)\0".as_ptr()) as *const u8), (0 as u32), (((128 as i32)) as u32));
    if __kforge_is_err(((tfm) as *const core::ffi::c_void)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to alloc transformation for ctr(aes):%ld\0".as_ptr()) as *const u8), ((b"qdf_aes_ctr\0".as_ptr()) as *const u8), __kforge_ptr_err(((tfm) as *const core::ffi::c_void)));
        return ((11 as i32)).wrapping_neg();
    }
    req = { { let mut _res: *mut skcipher_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut skcipher_request);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = skcipher_request_alloc_noprof(tfm, (3264 as u32));
    {
    }
} else {
    _res = skcipher_request_alloc_noprof(tfm, (3264 as u32));
}
_res } };
    if (!(!(req).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate request for ctr(aes)\0".as_ptr()) as *const u8), ((b"qdf_aes_ctr\0".as_ptr()) as *const u8));
        crypto_free_skcipher(tfm);
        return ((11 as i32)).wrapping_neg();
    }
    ret = crypto_skcipher_setkey(tfm, key, key_len);
    if (ret) != 0 {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set key failed for ctr(aes), ret:%d\0".as_ptr()) as *const u8), ((b"qdf_aes_ctr\0".as_ptr()) as *const u8), (ret).wrapping_neg());
        skcipher_request_free(req);
        crypto_free_skcipher(tfm);
        return ret;
    }
    sg_init_one((((&raw mut (sg_in))) as *mut scatterlist), ((src) as *const core::ffi::c_void), ((src_len) as u32));
    sg_init_one((((&raw mut (sg_out))) as *mut scatterlist), ((dest) as *const core::ffi::c_void), ((src_len) as u32));
    skcipher_request_set_crypt(req, (((&raw mut (sg_in))) as *mut scatterlist), (((&raw mut (sg_out))) as *mut scatterlist), ((src_len) as u32), ((siv) as *mut core::ffi::c_void));
    if enc {
        ret = crypto_skcipher_encrypt(req);
    } else {
        ret = crypto_skcipher_decrypt(req);
    }
    if (ret) != 0 {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s failed for ctr(aes), ret:%d\0".as_ptr()) as *const u8), ((b"qdf_aes_ctr\0".as_ptr()) as *const u8), (if (((enc) as i32)) != 0 { ((b"Encryption\0".as_ptr()) as *mut u8) } else { ((b"Decryption\0".as_ptr()) as *mut u8) }), (ret).wrapping_neg());
    }
    skcipher_request_free(req);
    crypto_free_skcipher(tfm);
    return ret;
}

// source line 685
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_crypto_aes_gmac(mut key: *const u8, mut key_length: u16, mut iv: *mut u8, mut aad: *const u8, mut data: *const u8, mut data_len: u16, mut mic: *mut u8) -> i32 {
    let mut tfm: *mut crypto_aead = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_aead);
    let mut ret: i32 = 0 as i32;
    let mut sg: [scatterlist; 4] = core::mem::zeroed::<[scatterlist; 4]>();
    let mut req_size: u16 = 0 as u16;
    let mut req: *mut aead_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aead_request);
    let mut aad_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut input: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_err_tfm: {
        ret = (0 as i32);
        req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aead_request);
        tfm = crypto_alloc_aead(((b"gcm(aes)\0".as_ptr()) as *const u8), (0 as u32), (((128 as i32)) as u32));
        if __kforge_is_err(((tfm) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err(((tfm) as *const core::ffi::c_void))) as i32);
            tfm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_aead);
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_alloc_aead failed (%d)\0".as_ptr()) as *const u8), ((b"qdf_crypto_aes_gmac\0".as_ptr()) as *const u8), ret);
            break '__lbl_err_tfm;
        }
        ret = crypto_aead_setkey(tfm, key, ((key_length) as u32));
        if (ret) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"crypto_aead_setkey failed (%d)\0".as_ptr()) as *const u8), ret);
            break '__lbl_err_tfm;
        }
        ret = crypto_aead_setauthsize(tfm, (((16 as i32)) as u32));
        if (ret) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"crypto_aead_setauthsize failed (%d)\0".as_ptr()) as *const u8), ret);
            break '__lbl_err_tfm;
        }
        req_size = (((((((((80u64)).wrapping_add(((crypto_aead_reqsize(tfm)) as u64)))).wrapping_add((((16 as i32)) as u64)))).wrapping_add((((20 as i32)) as u64)))) as u16);
        req = ((__qdf_mem_malloc(((req_size) as u64), ((b"qdf_crypto_aes_gmac\0".as_ptr()) as *const u8), (((722 as i32)) as u32))) as *mut aead_request);
        if (!(!(req).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_err_tfm;
        }
        input = ((((req) as *mut u8)).wrapping_offset(((80u64)) as isize)).wrapping_offset((crypto_aead_reqsize(tfm)) as isize);
        aad_ptr = (input).wrapping_offset(((16 as i32)) as isize);
        qdf_mem_copy(((aad_ptr) as *mut core::ffi::c_void), ((aad) as *const core::ffi::c_void), (((20 as i32)) as u32));
        sg_init_table((((&raw mut (sg))) as *mut scatterlist), (((4 as i32)) as u32));
        sg_set_buf((((((((&raw mut (sg))) as *mut scatterlist)).wrapping_offset(((0 as i32)) as isize))) as *mut scatterlist), ((aad_ptr) as *const core::ffi::c_void), (((20 as i32)) as u32));
        sg_set_buf((((((((&raw mut (sg))) as *mut scatterlist)).wrapping_offset(((1 as i32)) as isize))) as *mut scatterlist), ((data) as *const core::ffi::c_void), ((data_len) as u32));
        sg_set_buf((((((((&raw mut (sg))) as *mut scatterlist)).wrapping_offset(((2 as i32)) as isize))) as *mut scatterlist), ((input) as *const core::ffi::c_void), (((16 as i32)) as u32));
        sg_set_buf((((((((&raw mut (sg))) as *mut scatterlist)).wrapping_offset(((3 as i32)) as isize))) as *mut scatterlist), ((mic) as *const core::ffi::c_void), (((16 as i32)) as u32));
        aead_request_set_tfm(req, tfm);
        aead_request_set_crypt(req, (((&raw mut (sg))) as *mut scatterlist), (((&raw mut (sg))) as *mut scatterlist), (0 as u32), iv);
        aead_request_set_ad(req, (((((((20 as i32)).wrapping_add(((data_len) as i32)))).wrapping_add((16 as i32)))) as u32));
        crypto_aead_encrypt(req);
    } // label: err_tfm
    if !(tfm).is_null() {
        crypto_free_aead(tfm);
    }
    if !(req).is_null() {
        __qdf_mem_free(((req) as *mut core::ffi::c_void));
    }
    return ret;
    0 as i32
}

