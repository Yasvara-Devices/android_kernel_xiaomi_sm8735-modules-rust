// ===========================================================================
// LAYER 1: Module Core Logic — qdf_parse
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/src/qdf_parse.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_ini_parse: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_ini_parse ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_ini_section_parse: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_ini_section_parse ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_valid_ini_check: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_valid_ini_check ; .previous");

// source line 34
unsafe extern "C" fn qdf_ini_read_values(mut main_cursor: *mut *mut u8, mut read_key: *mut *mut u8, mut read_value: *mut *mut u8, mut section_item: *mut bool) -> u32 {
    let mut cursor: *mut u8 = (*(main_cursor));
    '__kf_loop_1: while (((((*(cursor))) as i32)) != ((0 as i32))) {
        let mut key: *mut u8 = cursor;
        let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        let mut comment: bool = ((0 as i32)) != 0;
        let mut eol: bool = ((0 as i32)) != 0;
        '__kf_loop_2: while (!(eol)) {
            let __kf_sw_s_3: usize = match (((((*(cursor))) as i32)) as i128) {
                13 => 0,
                10 => 1,
                0 => 2,
                61 => 3,
                35 => 4,
                _ => 5,
            };
            '__kf_sw_3: {
                if __kf_sw_s_3 <= 1 {
                    (*(cursor)) = (0 as u8);
                    { let __old = cursor; let __nv = (__old).wrapping_offset(1); cursor = __nv; __old };
                }
                if __kf_sw_s_3 <= 2 {
                    eol = ((1 as i32)) != 0;
                    break '__kf_sw_3;
                }
                if __kf_sw_s_3 <= 3 {
                    if (((!(!(value).is_null()))) && ((!(comment)))) {
                        value = (cursor).wrapping_offset(((1 as i32)) as isize);
                        (*(cursor)) = (0 as u8);
                    }
                    { let __old = cursor; let __nv = (__old).wrapping_offset(1); cursor = __nv; __old };
                    break '__kf_sw_3;
                }
                if __kf_sw_s_3 <= 4 {
                    comment = ((1 as i32)) != 0;
                    (*(cursor)) = (0 as u8);
                }
                if __kf_sw_s_3 <= 5 {
                    { let __old = cursor; let __nv = (__old).wrapping_offset(1); cursor = __nv; __old };
                    break '__kf_sw_3;
                }
            }
        }
        key = qdf_str_trim(key);
        if !(value).is_null() {
            (*(read_key)) = key;
            (*(read_value)) = value;
            (*(section_item)) = ((0 as i32)) != 0;
            (*(main_cursor)) = cursor;
            return (0 as u32);
        } else {
            if (((((*(key).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((91 as i32))) {
                let mut len: u64 = qdf_str_len(((key) as *const u8));
                if (((((*(key).wrapping_offset((((len).wrapping_sub((((1 as i32)) as u64)))) as isize))) as i32)) != ((93 as i32))) {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid *.ini syntax '%s'\0".as_ptr()) as *const u8), ((b"qdf_ini_read_values\0".as_ptr()) as *const u8), key);
                    return (((4 as i32)) as u32);
                } else {
                    (*(key).wrapping_offset((((len).wrapping_sub((((1 as i32)) as u64)))) as isize)) = (0 as u8);
                    (*(read_key)) = (key).wrapping_offset(((1 as i32)) as isize);
                    (*(section_item)) = ((1 as i32)) != 0;
                    (*(main_cursor)) = cursor;
                    return (0 as u32);
                }
            } else {
                if (((((*(key).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((0 as i32))) {
                    if (!((strcmp(((key) as *const u8), ((b"END\0".as_ptr()) as *const u8))) != 0)) {
                        (*(key).wrapping_offset(((3 as i32)) as isize)) = (0 as u8);
                        (*(section_item)) = ((0 as i32)) != 0;
                        (*(main_cursor)) = cursor;
                        (*(read_key)) = key;
                        return (0 as u32);
                    }
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid *.ini syntax '%s'\0".as_ptr()) as *const u8), ((b"qdf_ini_read_values\0".as_ptr()) as *const u8), key);
                    return (((4 as i32)) as u32);
                }
            }
        }
        '__kf_loop_4: while (((((((*(cursor))) as i32)) == ((10 as i32)))) || ((((((*(cursor))) as i32)) == ((13 as i32))))) {
            { let __old = cursor; let __nv = (__old).wrapping_offset(1); cursor = __nv; __old };
        }
    }
    return (((16 as i32)) as u32);
}

// source line 135
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_ini_parse(mut ini_path: *const u8, mut context: *mut core::ffi::c_void, mut item_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, *const u8) -> u32>, mut section_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8) -> u32>) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut read_key: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut read_value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut section_item: bool = false;
    let mut ini_read_count: i32 = (0 as i32);
    let mut fbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cursor: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if qdf_str_eq(((b"wifi_module_param.ini\0".as_ptr()) as *const u8), ini_path) {
        status = qdf_module_param_file_read(ini_path, (((&raw mut (fbuf))) as *mut *mut u8));
    } else {
        status = qdf_file_read(ini_path, (((&raw mut (fbuf))) as *mut *mut u8));
    }
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to read *.ini file @ %s\0".as_ptr()) as *const u8), ((b"qdf_ini_parse\0".as_ptr()) as *const u8), ini_path);
        return status;
    }
    cursor = fbuf;
    '__kf_loop_1: while ((qdf_ini_read_values((((&raw mut (cursor))) as *mut *mut u8), (((&raw mut (read_key))) as *mut *mut u8), (((&raw mut (read_value))) as *mut *mut u8), (((&raw mut (section_item))) as *mut bool))) == ((0 as u32))) {
        if (!((strcmp(((read_key) as *const u8), ((b"END\0".as_ptr()) as *const u8))) != 0)) {
            break '__kf_loop_1;
        }
        if (!(section_item)) {
            status = ((item_cb).unwrap_unchecked())(context, ((read_key) as *const u8), ((read_value) as *const u8));
            if (((0 as u32)) != (status)) {
                break '__kf_loop_1;
            } else {
                { let __old = ini_read_count; let __nv = (__old).wrapping_add(1); ini_read_count = __nv; __old };
            }
        } else {
            __qdf_trace_noop((((56 as i32)) as u32), ((b"Section started in global file\0".as_ptr()) as *const u8));
            continue '__kf_loop_1;
        }
    }
    qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: INI values read: %d\0".as_ptr()) as *const u8), ((b"qdf_ini_parse\0".as_ptr()) as *const u8), ini_read_count);
    if ((ini_read_count) != ((0 as i32))) {
        qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: INI file parse successful\0".as_ptr()) as *const u8), ((b"qdf_ini_parse\0".as_ptr()) as *const u8));
        status = (0 as u32);
    } else {
        qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: INI file parse fail: invalid file format\0".as_ptr()) as *const u8), ((b"qdf_ini_parse\0".as_ptr()) as *const u8));
        status = (((4 as i32)) as u32);
    }
    if qdf_str_eq(((b"wifi_module_param.ini\0".as_ptr()) as *const u8), ini_path) {
        qdf_module_param_file_free(fbuf);
    } else {
        qdf_file_buf_free(fbuf);
    }
    return status;
}

// source line 199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_ini_section_parse(mut ini_path: *const u8, mut context: *mut core::ffi::c_void, mut item_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, *const u8) -> u32>, mut section_name: *const u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut read_key: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut read_value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut section_item: bool = false;
    let mut section_found: bool = ((0 as i32)) != 0;
    let mut section_complete: bool = ((0 as i32)) != 0;
    let mut ini_read_count: i32 = (0 as i32);
    let mut fbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cursor: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if qdf_str_eq(((b"wifi_module_param.ini\0".as_ptr()) as *const u8), ini_path) {
        status = qdf_module_param_file_read(ini_path, (((&raw mut (fbuf))) as *mut *mut u8));
    } else {
        status = qdf_file_read(ini_path, (((&raw mut (fbuf))) as *mut *mut u8));
    }
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to read *.ini file @ %s\0".as_ptr()) as *const u8), ((b"qdf_ini_section_parse\0".as_ptr()) as *const u8), ini_path);
        return status;
    }
    cursor = fbuf;
    '__kf_loop_1: while ((qdf_ini_read_values((((&raw mut (cursor))) as *mut *mut u8), (((&raw mut (read_key))) as *mut *mut u8), (((&raw mut (read_value))) as *mut *mut u8), (((&raw mut (section_item))) as *mut bool))) == ((0 as u32))) {
        if (!((strcmp(((read_key) as *const u8), ((b"END\0".as_ptr()) as *const u8))) != 0)) {
            break '__kf_loop_1;
        }
        if section_item {
            if ((qdf_str_cmp(((read_key) as *const u8), section_name)) == ((0 as i32))) {
                section_found = ((1 as i32)) != 0;
                section_complete = ((0 as i32)) != 0;
            } else {
                if ((((section_found) as i32)) == ((1 as i32))) {
                    section_complete = ((1 as i32)) != 0;
                }
                section_found = ((0 as i32)) != 0;
            }
        } else {
            if section_found {
                status = ((item_cb).unwrap_unchecked())(context, ((read_key) as *const u8), ((read_value) as *const u8));
                if (((0 as u32)) != (status)) {
                    break '__kf_loop_1;
                } else {
                    { let __old = ini_read_count; let __nv = (__old).wrapping_add(1); ini_read_count = __nv; __old };
                }
            } else {
                if section_complete {
                    break '__kf_loop_1;
                }
            }
        }
    }
    qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: INI values parse successful read: %d from section %s\0".as_ptr()) as *const u8), ((b"qdf_ini_section_parse\0".as_ptr()) as *const u8), ini_read_count, section_name);
    if ((ini_read_count) != ((0 as i32))) {
        status = (0 as u32);
    } else {
        __qdf_trace_noop((((56 as i32)) as u32), ((b"INI file parse fail: Section not found %s\0".as_ptr()) as *const u8), section_name);
        status = (0 as u32);
    }
    if qdf_str_eq(((b"wifi_module_param.ini\0".as_ptr()) as *const u8), ini_path) {
        qdf_module_param_file_free(fbuf);
    } else {
        qdf_file_buf_free(fbuf);
    }
    return status;
}

// source line 277
unsafe extern "C" fn qdf_validate_key(mut key: *mut u8) -> u32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !((((((*(key).wrapping_offset((i) as isize))) as i32)) != ((0 as i32)))) { break '__kf_loop_1; }
            if (((((((((((((*(key).wrapping_offset((i) as isize))) as i32)) >= ((97 as i32)))) && ((((((*(key).wrapping_offset((i) as isize))) as i32)) <= ((122 as i32)))))) || ((((((((*(key).wrapping_offset((i) as isize))) as i32)) >= ((65 as i32)))) && ((((((*(key).wrapping_offset((i) as isize))) as i32)) <= ((90 as i32)))))))) || ((((((((*(key).wrapping_offset((i) as isize))) as i32)) >= ((48 as i32)))) && ((((((*(key).wrapping_offset((i) as isize))) as i32)) <= ((57 as i32)))))))) || ((((((*(key).wrapping_offset((i) as isize))) as i32)) == ((95 as i32))))) {
                continue '__kf_loop_1;
            } else {
                return (((4 as i32)) as u32);
            }
        }
    }
    return (0 as u32);
}

// source line 299
unsafe extern "C" fn qdf_validate_value(mut value: *mut u8) -> u32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !((((((*(value).wrapping_offset((i) as isize))) as i32)) != ((0 as i32)))) { break '__kf_loop_1; }
            if (((((((((((((((((((*(value).wrapping_offset((i) as isize))) as i32)) >= ((48 as i32)))) && ((((((*(value).wrapping_offset((i) as isize))) as i32)) <= ((57 as i32)))))) || ((((((((*(value).wrapping_offset((i) as isize))) as i32)) >= ((65 as i32)))) && ((((((*(value).wrapping_offset((i) as isize))) as i32)) <= ((90 as i32)))))))) || ((((((((*(value).wrapping_offset((i) as isize))) as i32)) >= ((97 as i32)))) && ((((((*(value).wrapping_offset((i) as isize))) as i32)) <= ((122 as i32)))))))) || ((((((*(value).wrapping_offset((i) as isize))) as i32)) == ((44 as i32)))))) || ((((((*(value).wrapping_offset((i) as isize))) as i32)) == ((58 as i32)))))) || ((((((*(value).wrapping_offset((i) as isize))) as i32)) == ((45 as i32)))))) || ((((((*(value).wrapping_offset((i) as isize))) as i32)) == ((43 as i32))))) {
                continue '__kf_loop_1;
            } else {
                return (((4 as i32)) as u32);
            }
        }
    }
    return (0 as u32);
}

// source line 322
unsafe extern "C" fn qdf_check_ini_validity(mut main_cursor: *mut *mut u8) -> bool {
    let mut cursor: *mut u8 = (*(main_cursor));
    let mut read_key: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut read_value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut section_item: bool = false;
    let mut status: u32 = (0 as u32);
    '__kf_loop_1: while (((((*(cursor))) as i32)) != ((0 as i32))) {
        let mut val: *mut u8 = cursor;
        match (((((*(cursor))) as i32)) as i128) {
            13 | 10 => '__kf_sw_2: {
                { let __old = cursor; let __nv = (__old).wrapping_offset(1); cursor = __nv; __old };
                break '__kf_sw_2;
            },
            0 => '__kf_sw_2: {
                break '__kf_sw_2;
            },
            61 | 35 | 93 | 91 | 95 | 45 | 32 | 58 | 44 => '__kf_sw_2: {
                { let __old = cursor; let __nv = (__old).wrapping_offset(1); cursor = __nv; __old };
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                if (!((((((((*((((&raw const (_ctype))) as *const u8)).wrapping_offset(((((*(val))) as i32)) as isize))) as i32)) & ((7 as i32)))) != ((0 as i32))))) {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Found invalid character %c\0".as_ptr()) as *const u8), ((b"qdf_check_ini_validity\0".as_ptr()) as *const u8), (((*(cursor))) as i32));
                    return ((0 as i32)) != 0;
                }
                { let __old = cursor; let __nv = (__old).wrapping_offset(1); cursor = __nv; __old };
                break '__kf_sw_2;
            },
        }
    }
    cursor = (*(main_cursor));
    '__kf_loop_3: while (({ let __v: u32 = qdf_ini_read_values(main_cursor, (((&raw mut (read_key))) as *mut *mut u8), (((&raw mut (read_value))) as *mut *mut u8), (((&raw mut (section_item))) as *mut bool)); status = __v; __v }) == ((0 as u32))) {
        if (!(section_item)) {
            if (!((strcmp(((read_key) as *const u8), ((b"END\0".as_ptr()) as *const u8))) != 0)) {
                return ((1 as i32)) != 0;
            }
            status = qdf_validate_key(read_key);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid INI: %s\0".as_ptr()) as *const u8), ((b"qdf_check_ini_validity\0".as_ptr()) as *const u8), read_key);
                return ((0 as i32)) != 0;
            }
            status = qdf_validate_value(read_value);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid INI value: %s\0".as_ptr()) as *const u8), ((b"qdf_check_ini_validity\0".as_ptr()) as *const u8), read_value);
                return ((0 as i32)) != 0;
            }
        }
    }
    if ((status) == ((((16 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 393
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_valid_ini_check(mut ini_path: *const u8) -> bool {
    let mut status: u32 = 0 as u32;
    let mut fbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cursor: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut is_valid: bool = ((0 as i32)) != 0;
    if qdf_str_eq(((b"wifi_module_param.ini\0".as_ptr()) as *const u8), ini_path) {
        status = qdf_module_param_file_read(ini_path, (((&raw mut (fbuf))) as *mut *mut u8));
    } else {
        status = qdf_file_read(ini_path, (((&raw mut (fbuf))) as *mut *mut u8));
    }
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to read *.ini file @ %s\0".as_ptr()) as *const u8), ((b"qdf_valid_ini_check\0".as_ptr()) as *const u8), ini_path);
        return ((0 as i32)) != 0;
    }
    cursor = fbuf;
    is_valid = qdf_check_ini_validity((((&raw mut (cursor))) as *mut *mut u8));
    if qdf_str_eq(((b"wifi_module_param.ini\0".as_ptr()) as *const u8), ini_path) {
        qdf_module_param_file_free(fbuf);
    } else {
        qdf_file_buf_free(fbuf);
    }
    return is_valid;
}

