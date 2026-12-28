// ===========================================================================
// LAYER 1: Module Core Logic — goodix_ts_utils
// Source: qcom/opensource/touch-drivers/goodix_berlin_driver/goodix_ts_utils.c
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
    pub static mut debug_log_flag: bool = ((0 as i32)) != 0;
}
pub use __globals::debug_log_flag;

// source line 36
#[unsafe(no_mangle)]
pub unsafe extern "C" fn goodix_append_checksum(mut data: *mut u8, mut len: i32, mut mode: i32) -> u32 {
    let mut checksum: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    checksum = (0 as u32);
    if ((mode) == ((0 as i32))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (len))) { break '__kf_loop_1; }
                { let __old = checksum; let __nv = __old.wrapping_add((((*(data).wrapping_offset((i) as isize))) as u32)); checksum = __nv; __nv };
            }
        }
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = __old.wrapping_add((2 as i32)); i = __nv; __nv }; }
                if !(((i) < (len))) { break '__kf_loop_2; }
                { let __old = checksum; let __nv = __old.wrapping_add((((((((*(data).wrapping_offset((i) as isize))) as i32)).wrapping_add((((((*(data).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32)); checksum = __nv; __nv };
            }
        }
    }
    if ((mode) == ((0 as i32))) {
        (*(data).wrapping_offset((len) as isize)) = ((((checksum) & ((((255 as i32)) as u32)))) as u8);
        (*(data).wrapping_offset((((len).wrapping_add((1 as i32)))) as isize)) = ((((((checksum) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        return (((((65535 as i32)) as u32)) & (checksum));
    }
    (*(data).wrapping_offset((len) as isize)) = ((((checksum) & ((((255 as i32)) as u32)))) as u8);
    (*(data).wrapping_offset((((len).wrapping_add((1 as i32)))) as isize)) = ((((((checksum) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*(data).wrapping_offset((((len).wrapping_add((2 as i32)))) as isize)) = ((((((checksum) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*(data).wrapping_offset((((len).wrapping_add((3 as i32)))) as isize)) = ((((((checksum) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    return checksum;
}

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn checksum_cmp(mut data: *const u8, mut size: i32, mut mode: i32) -> i32 {
    let mut cal_checksum: u32 = (0 as u32);
    let mut r_checksum: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    if ((((((((mode) == ((0 as i32)))) && (((size) < ((2 as i32)))))) || (((((mode) == ((1 as i32)))) && (((size) < ((4 as i32)))))))) || (((((mode) == ((1 as i32)))) && ((({ let __a: i32 = size; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != ((0 as i32))))))) {
        return (1 as i32);
    }
    if ((mode) == ((0 as i32))) {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((((size).wrapping_sub((2 as i32)))) as u32)))) { break '__kf_loop_1; }
                { let __old = cal_checksum; let __nv = __old.wrapping_add((((*(data).wrapping_offset((i) as isize))) as u32)); cal_checksum = __nv; __nv };
            }
        }
        { let __old = r_checksum; let __nv = __old.wrapping_add((((*(data).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize))) as u32)); r_checksum = __nv; __nv };
        { let __old = r_checksum; let __nv = __old.wrapping_add((((((((*(data).wrapping_offset((i) as isize))) as i32)) << (((8 as i32)) as u32))) as u32)); r_checksum = __nv; __nv };
        return (if ((((cal_checksum) & ((((65535 as i32)) as u32)))) == (r_checksum)) { (0 as i32) } else { (1 as i32) });
    }
    if ((mode) == ((1 as i32))) {
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((2 as i32)) as u32)); i = __nv; __nv }; }
                if !(((i) < (((((size).wrapping_sub((4 as i32)))) as u32)))) { break '__kf_loop_2; }
                { let __old = cal_checksum; let __nv = __old.wrapping_add((((((((*(data).wrapping_offset((i) as isize))) as i32)).wrapping_add((((((*(data).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32)); cal_checksum = __nv; __nv };
            }
        }
        { let __old = r_checksum; let __nv = __old.wrapping_add((((*(data).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize))) as u32)); r_checksum = __nv; __nv };
        { let __old = r_checksum; let __nv = __old.wrapping_add((((((((*(data).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize))) as i32)) << (((8 as i32)) as u32))) as u32)); r_checksum = __nv; __nv };
        { let __old = r_checksum; let __nv = __old.wrapping_add((((((((*(data).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize))) as i32)) << (((16 as i32)) as u32))) as u32)); r_checksum = __nv; __nv };
        { let __old = r_checksum; let __nv = __old.wrapping_add((((((((*(data).wrapping_offset((i) as isize))) as i32)) << (((24 as i32)) as u32))) as u32)); r_checksum = __nv; __nv };
        return (if ((cal_checksum) == (r_checksum)) { (0 as i32) } else { (1 as i32) });
    }
    return (1 as i32);
}

// source line 102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_risk_data(mut data: *const u8, mut size: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut zero_count: i32 = (0 as i32);
    let mut ff_count: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size))) { break '__kf_loop_1; }
            if (((((*(data).wrapping_offset((i) as isize))) as i32)) == ((0 as i32))) {
                { let __old = zero_count; let __nv = (__old).wrapping_add(1); zero_count = __nv; __old };
            } else {
                if (((((*(data).wrapping_offset((i) as isize))) as i32)) == ((255 as i32))) {
                    { let __old = ff_count; let __nv = (__old).wrapping_add(1); ff_count = __nv; __old };
                }
            }
        }
    }
    if ((((zero_count) == (size))) || (((ff_count) == (size)))) {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] warning data is all %s\n\n\0".as_ptr()) as *const u8), ((b"is_risk_data\0".as_ptr()) as *const u8), (116 as i32), (if ((zero_count) == (size)) { ((b"zero\0".as_ptr()) as *mut u8) } else { ((b"0xff\0".as_ptr()) as *mut u8) })) };
        return (1 as i32);
    }
    return (0 as i32);
}

// source line 125
#[unsafe(no_mangle)]
pub unsafe extern "C" fn goodix_get_file_config_id(mut ic_config: *mut u8) -> u32 {
    if (!(!(ic_config).is_null())) {
        return (0 as u32);
    }
    return __le32_to_cpup(((((((((ic_config).wrapping_offset(((30 as i32)) as isize))) as *mut u8)) as *mut u32)) as *const u32));
}

// source line 133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn goodix_rotate_abcd2cbad(mut tx: i32, mut rx: i32, mut data: *mut i16) {
    let mut temp_buf: *mut i16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
    let mut size: i32 = ((tx).wrapping_mul(rx));
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut col: i32 = 0 as i32;
    temp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((size) as u64), (2u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((size) as u64), (2u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i16);
    if (!(!(temp_buf).is_null())) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] malloc failed\n\0".as_ptr()) as *const u8), ((b"goodix_rotate_abcd2cbad\0".as_ptr()) as *const u8), (143 as i32)) };
        return;
    }
    {
        { { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } }; { let __v: i32 = (0 as i32); col = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size))) { break '__kf_loop_1; }
            (*(temp_buf).wrapping_offset((i) as isize)) = (*(data).wrapping_offset(((((({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }).wrapping_mul(rx))).wrapping_add(col))) as isize));
            if ((j) == (tx)) {
                j = (0 as i32);
                { let __old = col; let __nv = (__old).wrapping_add(1); col = __nv; __old };
            }
        }
    }
    memcpy(((data) as *mut core::ffi::c_void), ((temp_buf) as *const core::ffi::c_void), ((((size) as u64)).wrapping_mul((2u64))));
    kfree(((temp_buf) as *const core::ffi::c_void));
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn goodix_get_ic_type(mut node: *mut device_node) -> i32 {
    let mut name_tmp: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ret: i32 = of_property_read_string(((node) as *const device_node), ((b"compatible\0".as_ptr()) as *const u8), (((&raw mut (name_tmp))) as *mut *const u8));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] get compatible failed\n\0".as_ptr()) as *const u8), ((b"goodix_get_ic_type\0".as_ptr()) as *const u8), (167 as i32)) };
        return ret;
    }
    if !(strstr(name_tmp, ((b"9897\0".as_ptr()) as *const u8))).is_null() {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] ic type is BerlinA\n\0".as_ptr()) as *const u8), ((b"goodix_get_ic_type\0".as_ptr()) as *const u8), (172 as i32)) };
        ret = (4 as i32);
    } else {
        if ((!(strstr(name_tmp, ((b"9966\0".as_ptr()) as *const u8))).is_null()) || (!(strstr(name_tmp, ((b"7986\0".as_ptr()) as *const u8))).is_null())) {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] ic type is BerlinB\n\0".as_ptr()) as *const u8), ((b"goodix_get_ic_type\0".as_ptr()) as *const u8), (175 as i32)) };
            ret = (5 as i32);
        } else {
            if !(strstr(name_tmp, ((b"9916\0".as_ptr()) as *const u8))).is_null() {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] ic type is BerlinD\n\0".as_ptr()) as *const u8), ((b"goodix_get_ic_type\0".as_ptr()) as *const u8), (178 as i32)) };
                ret = (6 as i32);
            } else {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] can't find valid ic_type\n\0".as_ptr()) as *const u8), ((b"goodix_get_ic_type\0".as_ptr()) as *const u8), (181 as i32)) };
                ret = ((22 as i32)).wrapping_neg();
            }
        }
    }
    return ret;
}

// source line 189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn goodix_get_touch_type(mut node: *mut device_node) -> i32 {
    let mut touch_type: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ret: i32 = of_property_read_string(((node) as *const device_node), ((b"goodix,touch-type\0".as_ptr()) as *const u8), (((&raw mut (touch_type))) as *mut *const u8));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] No touch type found\n\n\0".as_ptr()) as *const u8), ((b"goodix_get_touch_type\0".as_ptr()) as *const u8), (196 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((strcmp(touch_type, ((b"primary\0".as_ptr()) as *const u8))) != 0)) {
        ret = (0 as i32);
    } else {
        if (!((strcmp(touch_type, ((b"secondary\0".as_ptr()) as *const u8))) != 0)) {
            ret = (1 as i32);
        } else {
            ret = ((22 as i32)).wrapping_neg();
        }
    }
    return ret;
}

