// ===========================================================================
// LAYER 1: Module Core Logic — qdf_types
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/src/qdf_types.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_int32_parse: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_int32_parse ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_uint8_parse: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_uint8_parse ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_uint16_parse: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_uint16_parse ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_uint32_parse: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_uint32_parse ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_int64_parse: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_int64_parse ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_uint64_parse: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_uint64_parse ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_bool_parse: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_bool_parse ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_mac_parse: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_mac_parse ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_ipv4_parse: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_ipv4_parse ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_ipv6_parse: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_ipv6_parse ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_int32_array_parse: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_int32_array_parse ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_uint32_array_parse: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_uint32_array_parse ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_uint16_array_parse: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_uint16_array_parse ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_uint8_array_parse: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_uint8_array_parse ; .previous");

// source line 27
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_opmode_str(mut opmode: u32) -> *const u8 {
    match ((opmode) as i128) {
        0 => '__kf_sw_1: {
            return ((b"STA\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"SAP\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"P2P Client\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"P2P GO\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"FTM\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"IBSS\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"Monitor\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"P2P Device\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"OCB\0".as_ptr()) as *const u8);
        },
        9 => '__kf_sw_1: {
            return ((b"EPPing\0".as_ptr()) as *const u8);
        },
        10 => '__kf_sw_1: {
            return ((b"QVIT\0".as_ptr()) as *const u8);
        },
        11 => '__kf_sw_1: {
            return ((b"NDI\0".as_ptr()) as *const u8);
        },
        12 => '__kf_sw_1: {
            return ((b"WDS\0".as_ptr()) as *const u8);
        },
        13 => '__kf_sw_1: {
            return ((b"BTAMP\0".as_ptr()) as *const u8);
        },
        14 => '__kf_sw_1: {
            return ((b"AHDEMO\0".as_ptr()) as *const u8);
        },
        15 => '__kf_sw_1: {
            return ((b"TDLS\0".as_ptr()) as *const u8);
        },
        16 => '__kf_sw_1: {
            return ((b"NAN\0".as_ptr()) as *const u8);
        },
        17 => '__kf_sw_1: {
            return ((b"PASSTHRU\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Invalid operating mode\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 71
unsafe extern "C" fn qdf_consume_char(mut str: *mut *const u8, mut c: u8) -> u32 {
    if (((((*((*(str))).wrapping_offset(((0 as i32)) as isize))) as i32)) != (((c) as i32))) {
        return (((16 as i32)) as u32);
    }
    { let __lp = (str) as *mut *const u8; let __old = *__lp; let __nv = (__old).wrapping_offset(1); *__lp = __nv; __old };
    return (0 as u32);
}

// source line 81
unsafe extern "C" fn qdf_consume_dec(mut str: *mut *const u8, mut out_digit: *mut u8) -> u32 {
    let mut c: u8 = (*((*(str))).wrapping_offset(((0 as i32)) as isize));
    if ((((((c) as i32)) >= ((48 as i32)))) && (((((c) as i32)) <= ((57 as i32))))) {
        (*(out_digit)) = ((((((c) as i32)).wrapping_sub((48 as i32)))) as u8);
    } else {
        return (((16 as i32)) as u32);
    }
    { let __lp = (str) as *mut *const u8; let __old = *__lp; let __nv = (__old).wrapping_offset(1); *__lp = __nv; __old };
    return (0 as u32);
}

// source line 95
unsafe extern "C" fn qdf_consume_hex(mut str: *mut *const u8, mut out_nibble: *mut u8) -> u32 {
    let mut c: u8 = (*((*(str))).wrapping_offset(((0 as i32)) as isize));
    if ((((((c) as i32)) >= ((48 as i32)))) && (((((c) as i32)) <= ((57 as i32))))) {
        (*(out_nibble)) = ((((((c) as i32)).wrapping_sub((48 as i32)))) as u8);
    } else {
        if ((((((c) as i32)) >= ((97 as i32)))) && (((((c) as i32)) <= ((102 as i32))))) {
            (*(out_nibble)) = ((((((((c) as i32)).wrapping_sub((97 as i32)))).wrapping_add((10 as i32)))) as u8);
        } else {
            if ((((((c) as i32)) >= ((65 as i32)))) && (((((c) as i32)) <= ((70 as i32))))) {
                (*(out_nibble)) = ((((((((c) as i32)).wrapping_sub((65 as i32)))).wrapping_add((10 as i32)))) as u8);
            } else {
                return (((16 as i32)) as u32);
            }
        }
    }
    { let __lp = (str) as *mut *const u8; let __old = *__lp; let __nv = (__old).wrapping_offset(1); *__lp = __nv; __old };
    return (0 as u32);
}

// source line 113
unsafe extern "C" fn qdf_consume_octet_dec(mut str: *mut *const u8, mut out_octet: *mut u8) -> u32 {
    let mut len: u8 = (0 as u8);
    let mut octet: u16 = (0 as u16);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            let mut digit: u8 = 0 as u8;
            if (((0 as u32)) != (qdf_consume_dec(str, (((&raw mut (digit))) as *mut u8)))) {
                break '__kf_loop_1;
            }
            { let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old };
            octet = ((((((((octet) as i32)).wrapping_mul((10 as i32)))).wrapping_add(((digit) as i32)))) as u16);
        }
    }
    if (!((len) != 0)) {
        return (((16 as i32)) as u32);
    }
    if ((((octet) as i32)) > ((255 as i32))) {
        { let __lp = (str) as *mut *const u8; let __old = *__lp; let __nv = __old.wrapping_offset(((((len) as i32)) as isize).wrapping_neg()); *__lp = __nv; __nv };
        return (((16 as i32)) as u32);
    }
    (*(out_octet)) = ((octet) as u8);
    return (0 as u32);
}

// source line 144
unsafe extern "C" fn qdf_consume_hex_pair(mut str: *mut *const u8, mut out_byte: *mut u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut hi: u8 = 0 as u8;
    let mut low: u8 = 0 as u8;
    status = qdf_consume_hex(str, (((&raw mut (hi))) as *mut u8));
    if (((0 as u32)) != (status)) {
        return status;
    }
    status = qdf_consume_hex(str, (((&raw mut (low))) as *mut u8));
    if (((0 as u32)) != (status)) {
        { let __lp = (str) as *mut *const u8; let __old = *__lp; let __nv = (__old).wrapping_offset(-1); *__lp = __nv; __old };
        return status;
    }
    (*(out_byte)) = ((((((((hi) as i32)) << (((4 as i32)) as u32))) | (((low) as i32)))) as u8);
    return (0 as u32);
}

// source line 164
unsafe extern "C" fn qdf_consume_hextet(mut str: *mut *const u8, mut out_hextet: *mut u16) -> u32 {
    let mut len: u8 = (0 as u8);
    let mut hextet: u16 = (0 as u16);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            let mut digit: u8 = 0 as u8;
            if (((0 as u32)) != (qdf_consume_hex(str, (((&raw mut (digit))) as *mut u8)))) {
                break '__kf_loop_1;
            }
            { let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old };
            hextet = ((((((((hextet) as i32)) << (((4 as i32)) as u32))).wrapping_add(((digit) as i32)))) as u16);
        }
    }
    if (!((len) != 0)) {
        return (((16 as i32)) as u32);
    }
    (*(out_hextet)) = hextet;
    return (0 as u32);
}

// source line 192
unsafe extern "C" fn qdf_consume_radix(mut str: *mut *const u8, mut out_radix: *mut u8) -> u32 {
    if (((((*((*(str))).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((48 as i32))) {
        match (((((*((*(str))).wrapping_offset(((1 as i32)) as isize))) as i32)) as i128) {
            98 => '__kf_sw_1: {
                (*(out_radix)) = (((2 as i32)) as u8);
                { let __lp = (str) as *mut *const u8; let __old = *__lp; let __nv = __old.wrapping_offset(((2 as i32)) as isize); *__lp = __nv; __nv };
                break '__kf_sw_1;
            },
            111 => '__kf_sw_1: {
                (*(out_radix)) = (((8 as i32)) as u8);
                { let __lp = (str) as *mut *const u8; let __old = *__lp; let __nv = __old.wrapping_offset(((2 as i32)) as isize); *__lp = __nv; __nv };
                break '__kf_sw_1;
            },
            120 => '__kf_sw_1: {
                (*(out_radix)) = (((16 as i32)) as u8);
                { let __lp = (str) as *mut *const u8; let __old = *__lp; let __nv = __old.wrapping_offset(((2 as i32)) as isize); *__lp = __nv; __nv };
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                (*(out_radix)) = (((10 as i32)) as u8);
                break '__kf_sw_1;
            },
        }
        return (0 as u32);
    }
    if (((((((*((*(str).wrapping_offset(((0 as i32)) as isize))))) as i32)) >= ((48 as i32)))) && ((((((*((*(str).wrapping_offset(((0 as i32)) as isize))))) as i32)) <= ((57 as i32))))) {
        (*(out_radix)) = (((10 as i32)) as u8);
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 225
unsafe extern "C" fn __qdf_int_parse_lazy(mut int_str: *mut *const u8, mut out_int: *mut u64, mut out_negate: *mut bool) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut negate: bool = ((0 as i32)) != 0;
    let mut radix: u8 = 0 as u8;
    let mut digit: u8 = 0 as u8;
    let mut value: u64 = (0 as u64);
    let mut next_value: u64 = 0 as u64;
    let mut str: *const u8 = (*(int_str));
    str = qdf_str_left_trim(str);
    status = qdf_consume_char((((&raw mut (str))) as *mut *const u8), (((45 as i32)) as u8));
    if (((0 as u32)) == (status)) {
        negate = ((1 as i32)) != 0;
    } else {
        qdf_consume_char((((&raw mut (str))) as *mut *const u8), (((43 as i32)) as u8));
    }
    status = qdf_consume_radix((((&raw mut (str))) as *mut *const u8), (((&raw mut (radix))) as *mut u8));
    if (((0 as u32)) != (status)) {
        return status;
    }
    '__kf_loop_1: while (((0 as u32)) == (qdf_consume_hex((((&raw mut (str))) as *mut *const u8), (((&raw mut (digit))) as *mut u8)))) {
        if ((((digit) as i32)) >= (((radix) as i32))) {
            return (((16 as i32)) as u32);
        }
        next_value = ((((value).wrapping_mul(((radix) as u64)))).wrapping_add(((digit) as u64)));
        if ((next_value) < (value)) {
            return (((46 as i32)) as u32);
        }
        value = next_value;
    }
    (*(int_str)) = str;
    (*(out_negate)) = negate;
    (*(out_int)) = value;
    return (0 as u32);
}

// source line 266
unsafe extern "C" fn qdf_int_parse(mut int_str: *const u8, mut out_int: *mut u64, mut out_negate: *mut bool) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut negate: bool = false;
    let mut value: u64 = 0 as u64;
    {
        if (!(!(int_str).is_null())) {
        }
    }
    if (!(!(int_str).is_null())) {
        return (((4 as i32)) as u32);
    }
    {
        if (!(!(out_int).is_null())) {
        }
    }
    if (!(!(out_int).is_null())) {
        return (((4 as i32)) as u32);
    }
    status = __qdf_int_parse_lazy((((&raw mut (int_str))) as *mut *const u8), (((&raw mut (value))) as *mut u64), (((&raw mut (negate))) as *mut bool));
    if (((0 as u32)) != (status)) {
        return status;
    }
    int_str = qdf_str_left_trim(int_str);
    if (((((*(int_str).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((0 as i32))) {
        return (((16 as i32)) as u32);
    }
    (*(out_negate)) = negate;
    (*(out_int)) = value;
    return (0 as u32);
}

// source line 294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_int32_parse(mut int_str: *const u8, mut out_int: *mut i32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut value: i64 = 0 as i64;
    status = qdf_int64_parse(int_str, (((&raw mut (value))) as *mut i64));
    if (((0 as u32)) != (status)) {
        return status;
    }
    if ((((((value) as i32)) as i64)) != (value)) {
        return (((46 as i32)) as u32);
    }
    (*(out_int)) = ((value) as i32);
    return (0 as u32);
}

// source line 312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_uint8_parse(mut int_str: *const u8, mut out_int: *mut u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut value: u64 = 0 as u64;
    status = qdf_uint64_parse(int_str, (((&raw mut (value))) as *mut u64));
    if (((0 as u32)) != (status)) {
        return status;
    }
    if ((((((value) as u8)) as u64)) != (value)) {
        return (((46 as i32)) as u32);
    }
    (*(out_int)) = ((value) as u8);
    return (0 as u32);
}

// source line 331
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_uint16_parse(mut int_str: *const u8, mut out_int: *mut u16) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut value: u64 = 0 as u64;
    status = qdf_uint64_parse(int_str, (((&raw mut (value))) as *mut u64));
    if (((0 as u32)) != (status)) {
        return status;
    }
    if ((((((value) as u16)) as u64)) != (value)) {
        return (((46 as i32)) as u32);
    }
    (*(out_int)) = ((value) as u16);
    return (0 as u32);
}

// source line 350
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_uint32_parse(mut int_str: *const u8, mut out_int: *mut u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut value: u64 = 0 as u64;
    status = qdf_uint64_parse(int_str, (((&raw mut (value))) as *mut u64));
    if (((0 as u32)) != (status)) {
        return status;
    }
    if ((((((value) as u32)) as u64)) != (value)) {
        return (((46 as i32)) as u32);
    }
    (*(out_int)) = ((value) as u32);
    return (0 as u32);
}

// source line 368
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_int64_parse(mut int_str: *const u8, mut out_int: *mut i64) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut negate: bool = ((0 as i32)) != 0;
    let mut value: u64 = (0 as u64);
    let mut signed_value: i64 = 0 as i64;
    status = qdf_int_parse(int_str, (((&raw mut (value))) as *mut u64), (((&raw mut (negate))) as *mut bool));
    if (((0 as u32)) != (status)) {
        return status;
    }
    if negate {
        signed_value = (((value).wrapping_neg()) as i64);
        if ((signed_value) > ((0 as i64))) {
            return (((46 as i32)) as u32);
        }
    } else {
        signed_value = ((value) as i64);
        if ((signed_value) < ((0 as i64))) {
            return (((46 as i32)) as u32);
        }
    }
    (*(out_int)) = signed_value;
    return (0 as u32);
}

// source line 395
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_uint64_parse(mut int_str: *const u8, mut out_int: *mut u64) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut negate: bool = ((0 as i32)) != 0;
    let mut value: u64 = (0 as u64);
    status = qdf_int_parse(int_str, (((&raw mut (value))) as *mut u64), (((&raw mut (negate))) as *mut bool));
    if (((0 as u32)) != (status)) {
        return status;
    }
    if negate {
        return (((46 as i32)) as u32);
    }
    (*(out_int)) = value;
    return (0 as u32);
}

// source line 414
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_bool_parse(mut bool_str: *const u8, mut out_bool: *mut bool) -> u32 {
    let mut value: bool = false;
    {
        if (!(!(bool_str).is_null())) {
        }
    }
    if (!(!(bool_str).is_null())) {
        return (((4 as i32)) as u32);
    }
    {
        if (!(!(out_bool).is_null())) {
        }
    }
    if (!(!(out_bool).is_null())) {
        return (((4 as i32)) as u32);
    }
    bool_str = qdf_str_left_trim(bool_str);
    match (((((*(bool_str).wrapping_offset(((0 as i32)) as isize))) as i32)) as i128) {
        49 | 121 | 89 => '__kf_sw_1: {
            value = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        48 | 110 | 78 => '__kf_sw_1: {
            value = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return (((16 as i32)) as u32);
        },
    }
    { let __old = bool_str; let __nv = (__old).wrapping_offset(1); bool_str = __nv; __old };
    bool_str = qdf_str_left_trim(bool_str);
    if (((((*(bool_str).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((0 as i32))) {
        return (((16 as i32)) as u32);
    }
    (*(out_bool)) = value;
    return (0 as u32);
}

// source line 454
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_mac_parse(mut mac_str: *const u8, mut out_addr: *mut qdf_mac_addr) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut colons: bool = false;
    let mut i: i32 = 0 as i32;
    {
        if (!(!(mac_str).is_null())) {
        }
    }
    if (!(!(mac_str).is_null())) {
        return (((4 as i32)) as u32);
    }
    {
        if (!(!(out_addr).is_null())) {
        }
    }
    if (!(!(out_addr).is_null())) {
        return (((4 as i32)) as u32);
    }
    mac_str = qdf_str_left_trim(mac_str);
    status = qdf_consume_hex_pair((((&raw mut (mac_str))) as *mut *const u8), (((((((&raw mut (addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
    if (((0 as u32)) != (status)) {
        return status;
    }
    colons = (((((*(mac_str).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((58 as i32)));
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            if colons {
                status = qdf_consume_char((((&raw mut (mac_str))) as *mut *const u8), (((58 as i32)) as u8));
                if (((0 as u32)) != (status)) {
                    return status;
                }
            }
            status = qdf_consume_hex_pair((((&raw mut (mac_str))) as *mut *const u8), (((((((&raw mut (addr).bytes)) as *mut u8)).wrapping_offset((i) as isize))) as *mut u8));
            if (((0 as u32)) != (status)) {
                return status;
            }
        }
    }
    mac_str = qdf_str_left_trim(mac_str);
    if (((((*(mac_str).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((0 as i32))) {
        return (((16 as i32)) as u32);
    }
    (*(out_addr)) = addr;
    return (0 as u32);
}

// source line 503
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_ipv4_parse(mut ipv4_str: *const u8, mut out_addr: *mut qdf_ipv4_addr) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut addr: qdf_ipv4_addr = core::mem::zeroed::<qdf_ipv4_addr>();
    let mut i: i32 = 0 as i32;
    {
        if (!(!(ipv4_str).is_null())) {
        }
    }
    if (!(!(ipv4_str).is_null())) {
        return (((4 as i32)) as u32);
    }
    {
        if (!(!(out_addr).is_null())) {
        }
    }
    if (!(!(out_addr).is_null())) {
        return (((4 as i32)) as u32);
    }
    ipv4_str = qdf_str_left_trim(ipv4_str);
    status = qdf_consume_octet_dec((((&raw mut (ipv4_str))) as *mut *const u8), (((((((&raw mut (addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
    if (((0 as u32)) != (status)) {
        return status;
    }
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            status = qdf_consume_char((((&raw mut (ipv4_str))) as *mut *const u8), (((46 as i32)) as u8));
            if (((0 as u32)) != (status)) {
                return status;
            }
            status = qdf_consume_octet_dec((((&raw mut (ipv4_str))) as *mut *const u8), (((((((&raw mut (addr).bytes)) as *mut u8)).wrapping_offset((i) as isize))) as *mut u8));
            if (((0 as u32)) != (status)) {
                return status;
            }
        }
    }
    ipv4_str = qdf_str_left_trim(ipv4_str);
    if (((((*(ipv4_str).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((0 as i32))) {
        return (((16 as i32)) as u32);
    }
    (*(out_addr)) = addr;
    return (0 as u32);
}

// source line 546
#[inline(always)]
unsafe extern "C" fn qdf_ipv6_apply_zero_comp(mut addr: *mut qdf_ipv6_addr, mut hextets: u8, mut zero_comp_index: u8) {
    let mut zero_comp_size: u64 = (((((((8 as i32)).wrapping_sub(((hextets) as i32)))).wrapping_mul((2 as i32)))) as u64);
    let mut bytes_to_move: u64 = ((((((((hextets) as i32)).wrapping_sub(((zero_comp_index) as i32)))).wrapping_mul((2 as i32)))) as u64);
    let mut from: *mut u8 = (((((((&raw mut (*(addr)).bytes)) as *mut u8)).wrapping_offset((((((zero_comp_index) as i32)).wrapping_mul((2 as i32)))) as isize))) as *mut u8);
    let mut to: *mut u8 = (from).wrapping_offset((zero_comp_size) as isize);
    if (bytes_to_move) != 0 {
        qdf_mem_move(((to) as *mut core::ffi::c_void), ((from) as *const core::ffi::c_void), ((bytes_to_move) as u32));
    }
    qdf_mem_zero(((from) as *mut core::ffi::c_void), ((((((((to) as usize as isize).wrapping_sub((from) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u32));
}

// source line 580
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_ipv6_parse(mut ipv6_str: *const u8, mut out_addr: *mut qdf_ipv6_addr) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut addr: qdf_ipv6_addr = core::mem::zeroed::<qdf_ipv6_addr>();
    let mut zero_comp: i8 = ((((1 as i32)).wrapping_neg()) as i8);
    let mut hextets_found: u8 = (0 as u8);
    {
        if (!(!(ipv6_str).is_null())) {
        }
    }
    if (!(!(ipv6_str).is_null())) {
        return (((4 as i32)) as u32);
    }
    {
        if (!(!(out_addr).is_null())) {
        }
    }
    if (!(!(out_addr).is_null())) {
        return (((4 as i32)) as u32);
    }
    ipv6_str = qdf_str_left_trim(ipv6_str);
    status = qdf_consume_char((((&raw mut (ipv6_str))) as *mut *const u8), (((58 as i32)) as u8));
    if (((0 as u32)) == (status)) {
        status = qdf_consume_char((((&raw mut (ipv6_str))) as *mut *const u8), (((58 as i32)) as u8));
        if (((0 as u32)) == (status)) {
            zero_comp = (0 as i8);
        } else {
            return (((16 as i32)) as u32);
        }
    }
    '__kf_loop_1: while ((((hextets_found) as i32)) < ((8 as i32))) {
        let mut hextet: u16 = 0 as u16;
        status = qdf_consume_hextet((((&raw mut (ipv6_str))) as *mut *const u8), (((&raw mut (hextet))) as *mut u16));
        if (((0 as u32)) != (status)) {
            if ((((hextets_found) as i32)) != (((zero_comp) as i32))) {
                return (((16 as i32)) as u32);
            }
            break '__kf_loop_1;
        }
        (*((((&raw mut (addr).bytes)) as *mut u8)).wrapping_offset((((((hextets_found) as i32)).wrapping_mul((2 as i32)))) as isize)) = ((((((hextet) as i32)) >> (((8 as i32)) as u32))) as u8);
        (*((((&raw mut (addr).bytes)) as *mut u8)).wrapping_offset((((((((hextets_found) as i32)).wrapping_mul((2 as i32)))).wrapping_add((1 as i32)))) as isize)) = ((hextet) as u8);
        { let __old = hextets_found; let __nv = (__old).wrapping_add(1); hextets_found = __nv; __old };
        status = qdf_consume_char((((&raw mut (ipv6_str))) as *mut *const u8), (((58 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            break '__kf_loop_1;
        }
        status = qdf_consume_char((((&raw mut (ipv6_str))) as *mut *const u8), (((58 as i32)) as u8));
        if (((0 as u32)) == (status)) {
            if ((((zero_comp) as i32)) >= ((0 as i32))) {
                return (((16 as i32)) as u32);
            }
            zero_comp = ((hextets_found) as i8);
        }
    }
    ipv6_str = qdf_str_left_trim(ipv6_str);
    if (((((*(ipv6_str).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((0 as i32))) {
        return (((16 as i32)) as u32);
    }
    if ((((hextets_found) as i32)) < ((8 as i32))) {
        if ((((zero_comp) as i32)) < ((0 as i32))) {
            return (((16 as i32)) as u32);
        }
        qdf_ipv6_apply_zero_comp((((&raw mut (addr))) as *mut qdf_ipv6_addr), hextets_found, ((zero_comp) as u8));
    } else {
        if ((((zero_comp) as i32)) > (((1 as i32)).wrapping_neg())) {
            return (((16 as i32)) as u32);
        }
    }
    (*(out_addr)) = addr;
    return (0 as u32);
}

// source line 660
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_int32_array_parse(mut in_str: *const u8, mut out_array: *mut i32, mut array_size: u64, mut out_size: *mut u64) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut size: u64 = (0 as u64);
    let mut negate: bool = false;
    let mut value: u64 = 0 as u64;
    let mut signed_value: i64 = 0 as i64;
    {
        if (!(!(in_str).is_null())) {
        }
    }
    if (!(!(in_str).is_null())) {
        return (((4 as i32)) as u32);
    }
    {
        if (!(!(out_array).is_null())) {
        }
    }
    if (!(!(out_array).is_null())) {
        return (((4 as i32)) as u32);
    }
    {
        if (!(!(out_size).is_null())) {
        }
    }
    if (!(!(out_size).is_null())) {
        return (((4 as i32)) as u32);
    }
    '__kf_loop_1: while ((size) < (array_size)) {
        status = __qdf_int_parse_lazy((((&raw mut (in_str))) as *mut *const u8), (((&raw mut (value))) as *mut u64), (((&raw mut (negate))) as *mut bool));
        if (((0 as u32)) != (status)) {
            return status;
        }
        if negate {
            signed_value = (((value).wrapping_neg()) as i64);
            if ((signed_value) > ((0 as i64))) {
                return (((46 as i32)) as u32);
            }
        } else {
            signed_value = ((value) as i64);
            if ((signed_value) < ((0 as i64))) {
                return (((46 as i32)) as u32);
            }
        }
        in_str = qdf_str_left_trim(in_str);
        match (((((*(in_str).wrapping_offset(((0 as i32)) as isize))) as i32)) as i128) {
            44 => '__kf_sw_2: {
                (*(out_array).wrapping_offset(({ let __old = size; let __nv = (__old).wrapping_add(1); size = __nv; __old }) as isize)) = ((signed_value) as i32);
                { let __old = in_str; let __nv = (__old).wrapping_offset(1); in_str = __nv; __old };
                break '__kf_sw_2;
            },
            0 => '__kf_sw_2: {
                (*(out_array).wrapping_offset(({ let __old = size; let __nv = (__old).wrapping_add(1); size = __nv; __old }) as isize)) = ((signed_value) as i32);
                (*(out_size)) = size;
                return (0 as u32);
            },
            _ => '__kf_sw_2: {
                return (((16 as i32)) as u32);
            },
        }
    }
    return (((16 as i32)) as u32);
}

// source line 717
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_uint32_array_parse(mut in_str: *const u8, mut out_array: *mut u32, mut array_size: u64, mut out_size: *mut u64) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut negate: bool = false;
    let mut size: u64 = (0 as u64);
    let mut value: u64 = 0 as u64;
    {
        if (!(!(in_str).is_null())) {
        }
    }
    if (!(!(in_str).is_null())) {
        return (((4 as i32)) as u32);
    }
    {
        if (!(!(out_array).is_null())) {
        }
    }
    if (!(!(out_array).is_null())) {
        return (((4 as i32)) as u32);
    }
    {
        if (!(!(out_size).is_null())) {
        }
    }
    if (!(!(out_size).is_null())) {
        return (((4 as i32)) as u32);
    }
    '__kf_loop_1: while ((size) < (array_size)) {
        status = __qdf_int_parse_lazy((((&raw mut (in_str))) as *mut *const u8), (((&raw mut (value))) as *mut u64), (((&raw mut (negate))) as *mut bool));
        if (((0 as u32)) != (status)) {
            return status;
        }
        if ((((((((value) as u32)) as u64)) != (value))) || ((((negate) as i32)) != 0)) {
            return (((46 as i32)) as u32);
        }
        in_str = qdf_str_left_trim(in_str);
        match (((((*(in_str).wrapping_offset(((0 as i32)) as isize))) as i32)) as i128) {
            44 => '__kf_sw_2: {
                (*(out_array).wrapping_offset(({ let __old = size; let __nv = (__old).wrapping_add(1); size = __nv; __old }) as isize)) = ((value) as u32);
                { let __old = in_str; let __nv = (__old).wrapping_offset(1); in_str = __nv; __old };
                break '__kf_sw_2;
            },
            0 => '__kf_sw_2: {
                (*(out_array).wrapping_offset(({ let __old = size; let __nv = (__old).wrapping_add(1); size = __nv; __old }) as isize)) = ((value) as u32);
                (*(out_size)) = size;
                return (0 as u32);
            },
            _ => '__kf_sw_2: {
                return (((16 as i32)) as u32);
            },
        }
    }
    return (((16 as i32)) as u32);
}

// source line 766
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_uint16_array_parse(mut in_str: *const u8, mut out_array: *mut u16, mut array_size: u64, mut out_size: *mut u64) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut negate: bool = false;
    let mut size: u64 = (0 as u64);
    let mut value: u64 = 0 as u64;
    {
        if (!(!(in_str).is_null())) {
        }
    }
    if (!(!(in_str).is_null())) {
        return (((4 as i32)) as u32);
    }
    {
        if (!(!(out_array).is_null())) {
        }
    }
    if (!(!(out_array).is_null())) {
        return (((4 as i32)) as u32);
    }
    {
        if (!(!(out_size).is_null())) {
        }
    }
    if (!(!(out_size).is_null())) {
        return (((4 as i32)) as u32);
    }
    '__kf_loop_1: while ((size) < (array_size)) {
        status = __qdf_int_parse_lazy((((&raw mut (in_str))) as *mut *const u8), (((&raw mut (value))) as *mut u64), (((&raw mut (negate))) as *mut bool));
        if (((0 as u32)) != (status)) {
            return status;
        }
        if ((((((((value) as u16)) as u64)) != (value))) || ((((negate) as i32)) != 0)) {
            return (((46 as i32)) as u32);
        }
        in_str = qdf_str_left_trim(in_str);
        match (((((*(in_str).wrapping_offset(((0 as i32)) as isize))) as i32)) as i128) {
            44 => '__kf_sw_2: {
                (*(out_array).wrapping_offset(({ let __old = size; let __nv = (__old).wrapping_add(1); size = __nv; __old }) as isize)) = ((value) as u16);
                { let __old = in_str; let __nv = (__old).wrapping_offset(1); in_str = __nv; __old };
                break '__kf_sw_2;
            },
            0 => '__kf_sw_2: {
                (*(out_array).wrapping_offset(({ let __old = size; let __nv = (__old).wrapping_add(1); size = __nv; __old }) as isize)) = ((value) as u16);
                (*(out_size)) = size;
                return (0 as u32);
            },
            _ => '__kf_sw_2: {
                return (((16 as i32)) as u32);
            },
        }
    }
    return (((16 as i32)) as u32);
}

// source line 815
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_uint8_array_parse(mut in_str: *const u8, mut out_array: *mut u8, mut array_size: u64, mut out_size: *mut u64) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut negate: bool = false;
    let mut size: u64 = (0 as u64);
    let mut value: u64 = 0 as u64;
    {
        if (!(!(in_str).is_null())) {
        }
    }
    if (!(!(in_str).is_null())) {
        return (((4 as i32)) as u32);
    }
    {
        if (!(!(out_array).is_null())) {
        }
    }
    if (!(!(out_array).is_null())) {
        return (((4 as i32)) as u32);
    }
    {
        if (!(!(out_size).is_null())) {
        }
    }
    if (!(!(out_size).is_null())) {
        return (((4 as i32)) as u32);
    }
    '__kf_loop_1: while ((size) < (array_size)) {
        status = __qdf_int_parse_lazy((((&raw mut (in_str))) as *mut *const u8), (((&raw mut (value))) as *mut u64), (((&raw mut (negate))) as *mut bool));
        if (((0 as u32)) != (status)) {
            return status;
        }
        if ((((((((value) as u8)) as u64)) != (value))) || ((((negate) as i32)) != 0)) {
            return (((46 as i32)) as u32);
        }
        in_str = qdf_str_left_trim(in_str);
        match (((((*(in_str).wrapping_offset(((0 as i32)) as isize))) as i32)) as i128) {
            44 => '__kf_sw_2: {
                (*(out_array).wrapping_offset(({ let __old = size; let __nv = (__old).wrapping_add(1); size = __nv; __old }) as isize)) = ((value) as u8);
                { let __old = in_str; let __nv = (__old).wrapping_offset(1); in_str = __nv; __old };
                break '__kf_sw_2;
            },
            0 => '__kf_sw_2: {
                (*(out_array).wrapping_offset(({ let __old = size; let __nv = (__old).wrapping_add(1); size = __nv; __old }) as isize)) = ((value) as u8);
                (*(out_size)) = size;
                return (0 as u32);
            },
            _ => '__kf_sw_2: {
                return (((16 as i32)) as u32);
            },
        }
    }
    return (((16 as i32)) as u32);
}

