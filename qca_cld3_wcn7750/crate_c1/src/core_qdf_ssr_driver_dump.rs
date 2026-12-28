// ===========================================================================
// LAYER 1: Module Core Logic — qdf_ssr_driver_dump
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/qdf_ssr_driver_dump.c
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
    pub static mut region_list_mutex: qdf_lock_s = unsafe { core::mem::zeroed() };
    pub static mut dump_entry_list: [cnss_ssr_driver_dump_entry; 114] = [unsafe { core::mem::zeroed() }; 114];
    pub static mut num_of_regions_registered: u64 = 0 as u64;
}
use __globals::region_list_mutex;
use __globals::dump_entry_list;
use __globals::num_of_regions_registered;

// source line 34
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_ssr_driver_dump_init() -> u32 {
    let mut status: u32 = qdf_mutex_create((((&raw mut (region_list_mutex))) as *mut qdf_lock_s), ((b"qdf_ssr_driver_dump_init\0".as_ptr()) as *const u8), (38 as i32));
    if (((0 as u32)) != (status)) {
        return status;
    }
    num_of_regions_registered = (0 as u64);
    qdf_mem_zero((((((&raw mut (dump_entry_list))) as *mut cnss_ssr_driver_dump_entry)) as *mut core::ffi::c_void), (((5472u64)) as u32));
    return status;
}

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_ssr_driver_dump_deinit() -> u32 {
    let mut status: u32 = qdf_mutex_destroy((((&raw mut (region_list_mutex))) as *mut qdf_lock_s));
    if (((0 as u32)) != (status)) {
        return status;
    }
    if ((num_of_regions_registered) > ((0 as u64))) {
        qdf_trace_msg((((56 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: deiniting with regions still registered\0".as_ptr()) as *const u8), ((b"qdf_ssr_driver_dump_deinit\0".as_ptr()) as *const u8));
    }
    num_of_regions_registered = (0 as u64);
    return status;
}

// source line 61
unsafe extern "C" fn qdf_ssr_driver_dump_find_next_free_entry() -> *mut cnss_ssr_driver_dump_entry {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((114 as i32)))) { break '__kf_loop_1; }
            if (!(!(((*((((&raw mut (dump_entry_list))) as *mut cnss_ssr_driver_dump_entry)).wrapping_offset((i) as isize))).buffer_pointer).is_null())) {
                return (((((((&raw mut (dump_entry_list))) as *mut cnss_ssr_driver_dump_entry)).wrapping_offset((i) as isize))) as *mut cnss_ssr_driver_dump_entry);
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_ssr_driver_dump_entry);
}

// source line 73
unsafe extern "C" fn qdf_ssr_driver_dump_find_entry_by_name(mut region_name: *mut u8) -> *mut cnss_ssr_driver_dump_entry {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((114 as i32)))) { break '__kf_loop_1; }
            if (((((qdf_str_eq((((((&raw mut ((*((((&raw mut (dump_entry_list))) as *mut cnss_ssr_driver_dump_entry)).wrapping_offset((i) as isize))).region_name)) as *mut u8)) as *const u8), ((region_name) as *const u8))) as i32)) != 0) && (!(((*((((&raw mut (dump_entry_list))) as *mut cnss_ssr_driver_dump_entry)).wrapping_offset((i) as isize))).buffer_pointer).is_null())) {
                return (((((((&raw mut (dump_entry_list))) as *mut cnss_ssr_driver_dump_entry)).wrapping_offset((i) as isize))) as *mut cnss_ssr_driver_dump_entry);
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_ssr_driver_dump_entry);
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_ssr_driver_dump_register_region(mut region_name: *mut u8, mut region_buffer: *mut core::ffi::c_void, mut region_size: u64) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut entry: *mut cnss_ssr_driver_dump_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_ssr_driver_dump_entry);
    '__lbl_ret: {
        if (((!(!(region_buffer).is_null()))) || ((!(!(region_name).is_null())))) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null region pointer or region_name\0".as_ptr()) as *const u8), ((b"qdf_ssr_driver_dump_register_region\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        status = qdf_mutex_acquire((((&raw mut (region_list_mutex))) as *mut qdf_lock_s));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: couldn't acquire lock\0".as_ptr()) as *const u8), ((b"qdf_ssr_driver_dump_register_region\0".as_ptr()) as *const u8));
            return (((1 as i32)) as u32);
        }
        entry = qdf_ssr_driver_dump_find_entry_by_name(region_name);
        if !(entry).is_null() {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: duplicate registration of %s\0".as_ptr()) as *const u8), ((b"qdf_ssr_driver_dump_register_region\0".as_ptr()) as *const u8), region_name);
            status = (((4 as i32)) as u32);
            break '__lbl_ret;
        }
        entry = qdf_ssr_driver_dump_find_next_free_entry();
        if (!(!(entry).is_null())) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: too many entries: %zu, cannot insert %s\0".as_ptr()) as *const u8), ((b"qdf_ssr_driver_dump_register_region\0".as_ptr()) as *const u8), num_of_regions_registered, region_name);
            status = (((2 as i32)) as u32);
            break '__lbl_ret;
        }
        (*(entry)).buffer_pointer = region_buffer;
        (*(entry)).buffer_size = region_size;
        qdf_str_lcopy((((&raw mut (*(entry)).region_name)) as *mut u8), ((region_name) as *const u8), (((32u64)) as u32));
        { let __old = num_of_regions_registered; let __nv = (__old).wrapping_add(1); num_of_regions_registered = __nv; __old };
        break '__lbl_ret;
    } // label: ret
    if (((0 as u32)) != (qdf_mutex_release((((&raw mut (region_list_mutex))) as *mut qdf_lock_s)))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: error releasing lock\0".as_ptr()) as *const u8), ((b"qdf_ssr_driver_dump_register_region\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u32);
    }
    return status;
    0 as u32
}

// source line 135
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_ssr_driver_dump_unregister_region(mut region_name: *mut u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut entry: *mut cnss_ssr_driver_dump_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_ssr_driver_dump_entry);
    '__lbl_ret: {
        if (!(!(region_name).is_null())) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null region_name\0".as_ptr()) as *const u8), ((b"qdf_ssr_driver_dump_unregister_region\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        status = qdf_mutex_acquire((((&raw mut (region_list_mutex))) as *mut qdf_lock_s));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: couldn't acquire lock\0".as_ptr()) as *const u8), ((b"qdf_ssr_driver_dump_unregister_region\0".as_ptr()) as *const u8));
            return (((1 as i32)) as u32);
        }
        entry = qdf_ssr_driver_dump_find_entry_by_name(region_name);
        if (!(!(entry).is_null())) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: couldn't find entry: %s\0".as_ptr()) as *const u8), ((b"qdf_ssr_driver_dump_unregister_region\0".as_ptr()) as *const u8), region_name);
            status = (((4 as i32)) as u32);
            break '__lbl_ret;
        }
        (*(entry)).buffer_pointer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        { let __old = num_of_regions_registered; let __nv = (__old).wrapping_sub(1); num_of_regions_registered = __nv; __old };
    } // label: ret
    if (((0 as u32)) != (qdf_mutex_release((((&raw mut (region_list_mutex))) as *mut qdf_lock_s)))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: error releasing lock\0".as_ptr()) as *const u8), ((b"qdf_ssr_driver_dump_unregister_region\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u32);
    }
    return status;
    0 as u32
}

// source line 170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_ssr_driver_dump_retrieve_regions(mut input_array: *mut cnss_ssr_driver_dump_entry, mut num_entries_loaded: *mut u64) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut input_index: u64 = 0 as u64;
    '__lbl_ret: {
        input_index = (0 as u64);
        if (((!(!(input_array).is_null()))) || ((!(!(num_entries_loaded).is_null())))) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null input_array or num_entries_loaded\0".as_ptr()) as *const u8), ((b"qdf_ssr_driver_dump_retrieve_regions\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        status = qdf_mutex_acquire((((&raw mut (region_list_mutex))) as *mut qdf_lock_s));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: couldn't acquire lock\0".as_ptr()) as *const u8), ((b"qdf_ssr_driver_dump_retrieve_regions\0".as_ptr()) as *const u8));
            return (((1 as i32)) as u32);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((114 as i32)))) { break '__kf_loop_1; }
                if !(((*((((&raw mut (dump_entry_list))) as *mut cnss_ssr_driver_dump_entry)).wrapping_offset((i) as isize))).buffer_pointer).is_null() {
                    qdf_mem_copy(((((((input_array).wrapping_offset((input_index) as isize))) as *mut cnss_ssr_driver_dump_entry)) as *mut core::ffi::c_void), (((((((((&raw mut (dump_entry_list))) as *mut cnss_ssr_driver_dump_entry)).wrapping_offset((i) as isize))) as *mut cnss_ssr_driver_dump_entry)) as *const core::ffi::c_void), (((48u64)) as u32));
                    { let __old = input_index; let __nv = (__old).wrapping_add(1); input_index = __nv; __old };
                }
            }
        }
        if ((input_index) != (num_of_regions_registered)) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num entries mismatch index:%zu num reg registered:%zu\0".as_ptr()) as *const u8), ((b"qdf_ssr_driver_dump_retrieve_regions\0".as_ptr()) as *const u8), input_index, num_of_regions_registered);
            status = (((4 as i32)) as u32);
            break '__lbl_ret;
        }
        (*(num_entries_loaded)) = input_index;
    } // label: ret
    if (((0 as u32)) != (qdf_mutex_release((((&raw mut (region_list_mutex))) as *mut qdf_lock_s)))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: error releasing lock\0".as_ptr()) as *const u8), ((b"qdf_ssr_driver_dump_retrieve_regions\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u32);
    }
    return status;
    0 as u32
}

