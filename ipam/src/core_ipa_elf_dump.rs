// ===========================================================================
// LAYER 1: Module Core Logic — ipa_elf_dump
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_elf_dump.c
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
    pub static mut region_list_mutex: mutex = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut dmesg_buf: [*mut u8; 8] = [(core::ptr::null_mut::<core::ffi::c_void>() as *mut u8); 8];
    #[unsafe(no_mangle)]
    pub static mut ipc_buf: [*mut u8; 14] = [(core::ptr::null_mut::<core::ffi::c_void>() as *mut u8); 14];
    pub static mut dump_entry_list: [elf_ssr_driver_dump_entry; 150] = [unsafe { core::mem::zeroed() }; 150];
    pub static mut num_of_regions_registered: u64 = 0 as u64;
    #[unsafe(no_mangle)]
    pub static mut ipc_ctxt: *mut ipc_log_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipc_log_context);
}
use __globals::region_list_mutex;
pub use __globals::dmesg_buf;
pub use __globals::ipc_buf;
use __globals::dump_entry_list;
use __globals::num_of_regions_registered;
pub use __globals::ipc_ctxt;

// source line 28
unsafe extern "C" fn ipa_host_ramdump_dev_release(mut dev: *mut device) {
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d free host ramdump device\n\0".as_ptr()) as *const u8), ((b"ipa_host_ramdump_dev_release\0".as_ptr()) as *const u8), (30 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d free host ramdump device\n\0".as_ptr()) as *const u8), ((b"ipa_host_ramdump_dev_release\0".as_ptr()) as *const u8), (30 as i32));
                }
            }
        }
    }
    kfree(((dev) as *const core::ffi::c_void));
}

// source line 37
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_minidump_enabled() -> bool {
    let mut subsystem: *mut minidump_subsystem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut minidump_subsystem);
    let mut toc: *mut minidump_global_toc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut minidump_global_toc);
    let mut ret: i32 = 0 as i32;
    '__lbl_stop: {
        ret = (1 as i32);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Checking if minidump enabled\n\0".as_ptr()) as *const u8), ((b"ipa_minidump_enabled\0".as_ptr()) as *const u8), (43 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Checking if minidump enabled\n\0".as_ptr()) as *const u8), ((b"ipa_minidump_enabled\0".as_ptr()) as *const u8), (43 as i32));
                    }
                }
            }
        }
        if (!(dump_enabled())) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Dump not enabled\n\0".as_ptr()) as *const u8), ((b"ipa_minidump_enabled\0".as_ptr()) as *const u8), (45 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Dump not enabled\n\0".as_ptr()) as *const u8), ((b"ipa_minidump_enabled\0".as_ptr()) as *const u8), (45 as i32));
                        }
                    }
                }
            }
            return ((0 as i32)) != 0;
        }
        toc = ((qcom_smem_get(((((1 as i32)).wrapping_neg()) as u32), (((602 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64))) as *mut minidump_global_toc);
        if (((((__kforge_is_err(((toc) as *const core::ffi::c_void))) as i32)) != 0) || ((!(((*(toc)).status) != 0)))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Minidump TOC not found in SMEM\n\0".as_ptr()) as *const u8), ((b"ipa_minidump_enabled\0".as_ptr()) as *const u8), (54 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Minidump TOC not found in SMEM\n\0".as_ptr()) as *const u8), ((b"ipa_minidump_enabled\0".as_ptr()) as *const u8), (54 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Minidump TOC not found in SMEM\n\0".as_ptr()) as *const u8), ((b"ipa_minidump_enabled\0".as_ptr()) as *const u8), (54 as i32));
                        }
                    }
                }
            }
            ret = (0 as i32);
            break '__lbl_stop;
        }
        subsystem = (((((((&raw mut (*(toc)).subsystems)) as *mut minidump_subsystem)).wrapping_offset(((3 as i32)) as isize))) as *mut minidump_subsystem);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d baseptr: %llu, status: %d, enabled : %d, equal: %d\n\0".as_ptr()) as *const u8), ((b"ipa_minidump_enabled\0".as_ptr()) as *const u8), (69 as i32), (*(subsystem)).regions_baseptr, (*(subsystem)).status, (*(subsystem)).enabled, (((((*(subsystem)).enabled) == ((((1162756684 as i32)) as u32)))) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d baseptr: %llu, status: %d, enabled : %d, equal: %d\n\0".as_ptr()) as *const u8), ((b"ipa_minidump_enabled\0".as_ptr()) as *const u8), (69 as i32), (*(subsystem)).regions_baseptr, (*(subsystem)).status, (*(subsystem)).enabled, (((((*(subsystem)).enabled) == ((((1162756684 as i32)) as u32)))) as i32));
                    }
                }
            }
        }
        if (((((((*(subsystem)).regions_baseptr) == ((0 as u64)))) || ((((*(subsystem)).status) != ((((1 as i32)) as u32)))))) || ((((*(subsystem)).enabled) != ((((1162756684 as i32)) as u32))))) {
            return ((0 as i32)) != 0;
        }
    } // label: stop
    return (ret) != 0;
    false
}

// source line 85
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_ssr_driver_dump_init() -> i32 {
    let mut i: i32 = 0 as i32;
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (region_list_mutex))) as *mut mutex), ((b"&region_list_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    num_of_regions_registered = (0 as u64);
    memset((((((&raw mut (dump_entry_list))) as *mut elf_ssr_driver_dump_entry)) as *mut core::ffi::c_void), (0 as i32), (19200u64));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (dmesg_buf))) as *mut *mut u8)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((14 as i32)))) { break '__kf_loop_2; }
            (*((((&raw mut (ipc_buf))) as *mut *mut u8)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
    }
    return (0 as i32);
}

// source line 99
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_ssr_driver_dump_deinit() -> i32 {
    let mut i: i32 = 0 as i32;
    mutex_destroy((((&raw mut (region_list_mutex))) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            kfree((((*((((&raw mut (dmesg_buf))) as *mut *mut u8)).wrapping_offset((i) as isize))) as *const core::ffi::c_void));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((14 as i32)))) { break '__kf_loop_2; }
            kfree((((*((((&raw mut (ipc_buf))) as *mut *mut u8)).wrapping_offset((i) as isize))) as *const core::ffi::c_void));
        }
    }
    if ((num_of_regions_registered) > ((0 as u64))) {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d deiniting with regions still registered\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_deinit\0".as_ptr()) as *const u8), (109 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d deiniting with regions still registered\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_deinit\0".as_ptr()) as *const u8), (109 as i32));
                }
            }
        }
    }
    num_of_regions_registered = (0 as u64);
    return (0 as i32);
}

// source line 115
unsafe extern "C" fn ipa_ssr_driver_dump_find_next_free_entry() -> *mut elf_ssr_driver_dump_entry {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((150 as i32)))) { break '__kf_loop_1; }
            if (!(!(((*((((&raw mut (dump_entry_list))) as *mut elf_ssr_driver_dump_entry)).wrapping_offset((i) as isize))).buffer_pointer).is_null())) {
                return (((((((&raw mut (dump_entry_list))) as *mut elf_ssr_driver_dump_entry)).wrapping_offset((i) as isize))) as *mut elf_ssr_driver_dump_entry);
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut elf_ssr_driver_dump_entry);
}

// source line 127
unsafe extern "C" fn ipa_ssr_driver_dump_find_entry_by_name(mut region_name: *mut u8) -> *mut elf_ssr_driver_dump_entry {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((150 as i32)))) { break '__kf_loop_1; }
            if (((!((strcmp((((((&raw mut ((*((((&raw mut (dump_entry_list))) as *mut elf_ssr_driver_dump_entry)).wrapping_offset((i) as isize))).region_name)) as *mut u8)) as *const u8), ((region_name) as *const u8))) != 0))) && (!(((*((((&raw mut (dump_entry_list))) as *mut elf_ssr_driver_dump_entry)).wrapping_offset((i) as isize))).buffer_pointer).is_null())) {
                return (((((((&raw mut (dump_entry_list))) as *mut elf_ssr_driver_dump_entry)).wrapping_offset((i) as isize))) as *mut elf_ssr_driver_dump_entry);
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut elf_ssr_driver_dump_entry);
}

// source line 141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_ipc_logs_register_each_page(mut region_name: *mut u8) -> i32 {
    let mut status: i32 = (0 as i32);
    let mut entry: *mut elf_ssr_driver_dump_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut elf_ssr_driver_dump_entry);
    let mut total_size: i32 = (229376 as i32);
    let mut entry_num: i32 = (1 as i32);
    let mut len_out: i32 = (0 as i32);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            mutex_lock((((&raw mut (region_list_mutex))) as *mut mutex));
            entry = ipa_ssr_driver_dump_find_next_free_entry();
            if (!(!(entry).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d too many entries: %zu, cannot insert %s\0".as_ptr()) as *const u8), ((b"ipa_ipc_logs_register_each_page\0".as_ptr()) as *const u8), (154 as i32), num_of_regions_registered, region_name) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d too many entries: %zu, cannot insert %s\0".as_ptr()) as *const u8), ((b"ipa_ipc_logs_register_each_page\0".as_ptr()) as *const u8), (154 as i32), num_of_regions_registered, region_name);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d too many entries: %zu, cannot insert %s\0".as_ptr()) as *const u8), ((b"ipa_ipc_logs_register_each_page\0".as_ptr()) as *const u8), (154 as i32), num_of_regions_registered, region_name);
                            }
                        }
                    }
                }
                status = entry_num;
                mutex_unlock((((&raw mut (region_list_mutex))) as *mut mutex));
                return status;
            }
            if (!(!((*((((&raw mut (ipc_buf))) as *mut *mut u8)).wrapping_offset((((entry_num).wrapping_sub((1 as i32)))) as isize))).is_null())) {
                (*((((&raw mut (ipc_buf))) as *mut *mut u8)).wrapping_offset((((entry_num).wrapping_sub((1 as i32)))) as isize)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((((16384 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((((16384 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            }
            if !((*((((&raw mut (ipc_buf))) as *mut *mut u8)).wrapping_offset((((entry_num).wrapping_sub((1 as i32)))) as isize))).is_null() {
                len_out = ipc_log_extract(((ipc_ctxt) as *mut core::ffi::c_void), (*((((&raw mut (ipc_buf))) as *mut *mut u8)).wrapping_offset((((entry_num).wrapping_sub((1 as i32)))) as isize)), (16384 as i32));
                (*(entry)).buffer_pointer = (((*((((&raw mut (ipc_buf))) as *mut *mut u8)).wrapping_offset((((entry_num).wrapping_sub((1 as i32)))) as isize))) as *mut core::ffi::c_void);
                (*(entry)).buffer_size = ((len_out) as u64);
                sized_strscpy((((&raw mut (*(entry)).region_name)) as *mut u8), ((region_name) as *const u8), (100 as u64));
                (*(entry)).entry_num = (({ let __old = entry_num; let __nv = (__old).wrapping_add(1); entry_num = __nv; __old }) as u8);
                { let __old = num_of_regions_registered; let __nv = (__old).wrapping_add(1); num_of_regions_registered = __nv; __old };
                { let __old = total_size; let __nv = __old.wrapping_sub((16384 as i32)); total_size = __nv; __nv };
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Registered %s %zu %d\n\0".as_ptr()) as *const u8), ((b"ipa_ipc_logs_register_each_page\0".as_ptr()) as *const u8), (171 as i32), region_name, (*(entry)).buffer_size, (((*(entry)).entry_num) as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Registered %s %zu %d\n\0".as_ptr()) as *const u8), ((b"ipa_ipc_logs_register_each_page\0".as_ptr()) as *const u8), (171 as i32), region_name, (*(entry)).buffer_size, (((*(entry)).entry_num) as i32));
                            }
                        }
                    }
                }
            } else {
                status = entry_num;
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Unable to allocate memory entry_num:%d\n\0".as_ptr()) as *const u8), ((b"ipa_ipc_logs_register_each_page\0".as_ptr()) as *const u8), (174 as i32), entry_num) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unable to allocate memory entry_num:%d\n\0".as_ptr()) as *const u8), ((b"ipa_ipc_logs_register_each_page\0".as_ptr()) as *const u8), (174 as i32), entry_num);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unable to allocate memory entry_num:%d\n\0".as_ptr()) as *const u8), ((b"ipa_ipc_logs_register_each_page\0".as_ptr()) as *const u8), (174 as i32), entry_num);
                            }
                        }
                    }
                }
                mutex_unlock((((&raw mut (region_list_mutex))) as *mut mutex));
                return status;
            }
            mutex_unlock((((&raw mut (region_list_mutex))) as *mut mutex));
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d len_out: %d, total_size: %d\n\0".as_ptr()) as *const u8), ((b"ipa_ipc_logs_register_each_page\0".as_ptr()) as *const u8), (179 as i32), len_out, total_size);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d len_out: %d, total_size: %d\n\0".as_ptr()) as *const u8), ((b"ipa_ipc_logs_register_each_page\0".as_ptr()) as *const u8), (179 as i32), len_out, total_size);
                        }
                    }
                }
            }
        }
        if !(((((len_out) > ((0 as i32)))) && (((total_size) >= ((16384 as i32)))))) { break '__kf_loop_1; }
    }
    return status;
}

// source line 185
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_dmesg_logs_register_each_page(mut region_name: *mut u8) -> i32 {
    let mut status: i32 = (0 as i32);
    let mut entry: *mut elf_ssr_driver_dump_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut elf_ssr_driver_dump_entry);
    let mut total_size: i32 = (131072 as i32);
    let mut entry_num: i32 = (1 as i32);
    let mut len_out: u64 = (0 as u64);
    let mut index: i32 = (7 as i32);
    let mut dmesg_buf_len: [i32; 8] = core::mem::zeroed::<[i32; 8]>();
    let mut k_iter: kmsg_dump_iter = core::mem::zeroed::<kmsg_dump_iter>();
    kmsg_dump_rewind((((&raw mut (k_iter))) as *mut kmsg_dump_iter));
    '__kf_loop_1: while ((((index) >= ((0 as i32)))) && (((total_size) > ((0 as i32))))) {
        if (!(!((*((((&raw mut (dmesg_buf))) as *mut *mut u8)).wrapping_offset((index) as isize))).is_null())) {
            (*((((&raw mut (dmesg_buf))) as *mut *mut u8)).wrapping_offset((index) as isize)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((((16384 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((((16384 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        }
        if !((*((((&raw mut (dmesg_buf))) as *mut *mut u8)).wrapping_offset((index) as isize))).is_null() {
            if (!(kmsg_dump_get_buffer((((&raw mut (k_iter))) as *mut kmsg_dump_iter), ((0 as i32)) != 0, (*((((&raw mut (dmesg_buf))) as *mut *mut u8)).wrapping_offset((index) as isize)), (((16384 as i32)) as u64), (((&raw mut (len_out))) as *mut u64)))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d dmesg logs have stopped at this point. entry_num:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dmesg_logs_register_each_page\0".as_ptr()) as *const u8), (204 as i32), index) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d dmesg logs have stopped at this point. entry_num:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dmesg_logs_register_each_page\0".as_ptr()) as *const u8), (204 as i32), index);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d dmesg logs have stopped at this point. entry_num:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dmesg_logs_register_each_page\0".as_ptr()) as *const u8), (204 as i32), index);
                            }
                        }
                    }
                }
                status = index;
                break '__kf_loop_1;
            }
            if ((len_out) <= ((0 as u64))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d dmesg logs have stopped at this point. entry_num:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dmesg_logs_register_each_page\0".as_ptr()) as *const u8), (210 as i32), index) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d dmesg logs have stopped at this point. entry_num:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dmesg_logs_register_each_page\0".as_ptr()) as *const u8), (210 as i32), index);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d dmesg logs have stopped at this point. entry_num:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dmesg_logs_register_each_page\0".as_ptr()) as *const u8), (210 as i32), index);
                            }
                        }
                    }
                }
                break '__kf_loop_1;
            }
            (*((((&raw mut (dmesg_buf_len))) as *mut i32)).wrapping_offset((index) as isize)) = ((len_out) as i32);
            { let __old = total_size; let __nv = __old.wrapping_sub((16384 as i32)); total_size = __nv; __nv };
        } else {
            status = index;
            {
                { {
}
_printk(((b"\x013ipa %s:%d Unable to allocate memory index:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dmesg_logs_register_each_page\0".as_ptr()) as *const u8), (217 as i32), index) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unable to allocate memory index:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dmesg_logs_register_each_page\0".as_ptr()) as *const u8), (217 as i32), index);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unable to allocate memory index:%d\n\0".as_ptr()) as *const u8), ((b"ipa_dmesg_logs_register_each_page\0".as_ptr()) as *const u8), (217 as i32), index);
                        }
                    }
                }
            }
            mutex_unlock((((&raw mut (region_list_mutex))) as *mut mutex));
            return status;
        }
        { let __old = index; let __nv = (__old).wrapping_sub(1); index = __nv; __old };
    }
    { let __old = index; let __nv = __old.wrapping_add((1 as i32)); index = __nv; __nv };
    if ((index) < ((0 as i32))) {
        index = (0 as i32);
    }
    '__kf_loop_2: while ((index) < ((7 as i32))) {
        mutex_lock((((&raw mut (region_list_mutex))) as *mut mutex));
        entry = ipa_ssr_driver_dump_find_next_free_entry();
        if (!(!(entry).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d too many entries: %zu, cannot insert %s\0".as_ptr()) as *const u8), ((b"ipa_dmesg_logs_register_each_page\0".as_ptr()) as *const u8), (232 as i32), num_of_regions_registered, region_name) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d too many entries: %zu, cannot insert %s\0".as_ptr()) as *const u8), ((b"ipa_dmesg_logs_register_each_page\0".as_ptr()) as *const u8), (232 as i32), num_of_regions_registered, region_name);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d too many entries: %zu, cannot insert %s\0".as_ptr()) as *const u8), ((b"ipa_dmesg_logs_register_each_page\0".as_ptr()) as *const u8), (232 as i32), num_of_regions_registered, region_name);
                        }
                    }
                }
            }
            status = entry_num;
            mutex_unlock((((&raw mut (region_list_mutex))) as *mut mutex));
            return status;
        }
        if (!(((!((*((((&raw mut (dmesg_buf))) as *mut *mut u8)).wrapping_offset((index) as isize))).is_null()) && ((((*((((&raw mut (dmesg_buf_len))) as *mut i32)).wrapping_offset((index) as isize))) > ((0 as i32))))))) {
            { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
            mutex_unlock((((&raw mut (region_list_mutex))) as *mut mutex));
            continue '__kf_loop_2;
        }
        (*(entry)).buffer_pointer = (((*((((&raw mut (dmesg_buf))) as *mut *mut u8)).wrapping_offset((index) as isize))) as *mut core::ffi::c_void);
        (*(entry)).buffer_size = (((*((((&raw mut (dmesg_buf_len))) as *mut i32)).wrapping_offset((index) as isize))) as u64);
        sized_strscpy((((&raw mut (*(entry)).region_name)) as *mut u8), ((region_name) as *const u8), (100 as u64));
        (*(entry)).entry_num = (({ let __old = entry_num; let __nv = (__old).wrapping_add(1); entry_num = __nv; __old }) as u8);
        { let __old = num_of_regions_registered; let __nv = (__old).wrapping_add(1); num_of_regions_registered = __nv; __old };
        { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Registered %s %zu %d\n\0".as_ptr()) as *const u8), ((b"ipa_dmesg_logs_register_each_page\0".as_ptr()) as *const u8), (250 as i32), region_name, (*(entry)).buffer_size, (((*(entry)).entry_num) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Registered %s %zu %d\n\0".as_ptr()) as *const u8), ((b"ipa_dmesg_logs_register_each_page\0".as_ptr()) as *const u8), (250 as i32), region_name, (*(entry)).buffer_size, (((*(entry)).entry_num) as i32));
                    }
                }
            }
        }
        mutex_unlock((((&raw mut (region_list_mutex))) as *mut mutex));
    }
    return status;
}

// source line 257
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_ssr_driver_dump_register_region(mut region_name: *mut u8, mut region_buffer: *mut core::ffi::c_void, mut region_size: u64) -> i32 {
    let mut status: i32 = 0 as i32;
    let mut entry: *mut elf_ssr_driver_dump_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut elf_ssr_driver_dump_entry);
    '__lbl_ret: {
        status = (0 as i32);
        if (((!(!(region_buffer).is_null()))) || ((!(!(region_name).is_null())))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d null region pointer or region_name\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_register_region\0".as_ptr()) as *const u8), (264 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d null region pointer or region_name\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_register_region\0".as_ptr()) as *const u8), (264 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d null region pointer or region_name\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_register_region\0".as_ptr()) as *const u8), (264 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if ((strcmp(((b"ipc_logs\0".as_ptr()) as *const u8), ((region_name) as *const u8))) == ((0 as i32))) {
            ipc_ctxt = ((region_buffer) as *mut ipc_log_context);
            return (0 as i32);
        }
        mutex_lock((((&raw mut (region_list_mutex))) as *mut mutex));
        entry = ipa_ssr_driver_dump_find_entry_by_name(region_name);
        if !(entry).is_null() {
            {
                { {
}
_printk(((b"\x013ipa %s:%d duplicate registration of %s\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_register_region\0".as_ptr()) as *const u8), (275 as i32), region_name) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d duplicate registration of %s\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_register_region\0".as_ptr()) as *const u8), (275 as i32), region_name);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d duplicate registration of %s\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_register_region\0".as_ptr()) as *const u8), (275 as i32), region_name);
                        }
                    }
                }
            }
            status = ((14 as i32)).wrapping_neg();
            break '__lbl_ret;
        }
        entry = ipa_ssr_driver_dump_find_next_free_entry();
        if (!(!(entry).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d too many entries: %zu, cannot insert %s\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_register_region\0".as_ptr()) as *const u8), (283 as i32), num_of_regions_registered, region_name) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d too many entries: %zu, cannot insert %s\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_register_region\0".as_ptr()) as *const u8), (283 as i32), num_of_regions_registered, region_name);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d too many entries: %zu, cannot insert %s\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_register_region\0".as_ptr()) as *const u8), (283 as i32), num_of_regions_registered, region_name);
                        }
                    }
                }
            }
            status = ((14 as i32)).wrapping_neg();
            break '__lbl_ret;
        }
        (*(entry)).buffer_pointer = region_buffer;
        (*(entry)).buffer_size = region_size;
        sized_strscpy((((&raw mut (*(entry)).region_name)) as *mut u8), ((region_name) as *const u8), (100 as u64));
        { let __old = num_of_regions_registered; let __nv = (__old).wrapping_add(1); num_of_regions_registered = __nv; __old };
    } // label: ret
    mutex_unlock((((&raw mut (region_list_mutex))) as *mut mutex));
    return status;
    0 as i32
}

// source line 298
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_ssr_driver_dump_unregister_region(mut region_name: *mut u8) -> i32 {
    let mut status: i32 = 0 as i32;
    let mut entry: *mut elf_ssr_driver_dump_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut elf_ssr_driver_dump_entry);
    '__lbl_ret: {
        status = (0 as i32);
        if (!(!(region_name).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d null region_name\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_unregister_region\0".as_ptr()) as *const u8), (304 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d null region_name\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_unregister_region\0".as_ptr()) as *const u8), (304 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d null region_name\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_unregister_region\0".as_ptr()) as *const u8), (304 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (region_list_mutex))) as *mut mutex));
        entry = ipa_ssr_driver_dump_find_entry_by_name(region_name);
        if (!(!(entry).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d couldn't find entry: %s\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_unregister_region\0".as_ptr()) as *const u8), (312 as i32), region_name) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d couldn't find entry: %s\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_unregister_region\0".as_ptr()) as *const u8), (312 as i32), region_name);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d couldn't find entry: %s\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_unregister_region\0".as_ptr()) as *const u8), (312 as i32), region_name);
                        }
                    }
                }
            }
            status = ((14 as i32)).wrapping_neg();
            break '__lbl_ret;
        }
        (*(entry)).buffer_pointer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        { let __old = num_of_regions_registered; let __nv = (__old).wrapping_sub(1); num_of_regions_registered = __nv; __old };
    } // label: ret
    mutex_unlock((((&raw mut (region_list_mutex))) as *mut mutex));
    return status;
    0 as i32
}

// source line 325
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_ipc_and_dmesg_logs() -> i32 {
    ipa_dmesg_logs_register_each_page(((b"dmesg_logs\0".as_ptr()) as *mut u8));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got Dmesg logs\n\0".as_ptr()) as *const u8), ((b"get_ipc_and_dmesg_logs\0".as_ptr()) as *const u8), (328 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got Dmesg logs\n\0".as_ptr()) as *const u8), ((b"get_ipc_and_dmesg_logs\0".as_ptr()) as *const u8), (328 as i32));
                }
            }
        }
    }
    ipa_ipc_logs_register_each_page(((b"ipc_logs\0".as_ptr()) as *mut u8));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got IPC logs\n\0".as_ptr()) as *const u8), ((b"get_ipc_and_dmesg_logs\0".as_ptr()) as *const u8), (331 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got IPC logs\n\0".as_ptr()) as *const u8), ((b"get_ipc_and_dmesg_logs\0".as_ptr()) as *const u8), (331 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 336
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_ssr_driver_dump_retrieve_regions(mut input_array: *mut elf_ssr_driver_dump_entry, mut num_entries_loaded: *mut u64) -> i32 {
    let mut status: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut input_index: i32 = (0 as i32);
    if (((!(!(input_array).is_null()))) || ((!(!(num_entries_loaded).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d null input_array or num_entries_loaded\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_retrieve_regions\0".as_ptr()) as *const u8), (344 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d null input_array or num_entries_loaded\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_retrieve_regions\0".as_ptr()) as *const u8), (344 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d null input_array or num_entries_loaded\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_retrieve_regions\0".as_ptr()) as *const u8), (344 as i32));
                    }
                }
            }
        }
        status = ((14 as i32)).wrapping_neg();
        return status;
    }
    mutex_lock((((&raw mut (region_list_mutex))) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((150 as i32)))) { break '__kf_loop_1; }
            if !(((*((((&raw mut (dump_entry_list))) as *mut elf_ssr_driver_dump_entry)).wrapping_offset((i) as isize))).buffer_pointer).is_null() {
                memcpy(((((((input_array).wrapping_offset((input_index) as isize))) as *mut elf_ssr_driver_dump_entry)) as *mut core::ffi::c_void), (((((((((&raw mut (dump_entry_list))) as *mut elf_ssr_driver_dump_entry)).wrapping_offset((i) as isize))) as *mut elf_ssr_driver_dump_entry)) as *const core::ffi::c_void), (128u64));
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d input index %d, region name: %s, entry_num: %d\n\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_retrieve_regions\0".as_ptr()) as *const u8), (357 as i32), input_index, (((&raw mut ((*(input_array).wrapping_offset((input_index) as isize))).region_name)) as *mut u8), ((((*(input_array).wrapping_offset((input_index) as isize))).entry_num) as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d input index %d, region name: %s, entry_num: %d\n\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_retrieve_regions\0".as_ptr()) as *const u8), (357 as i32), input_index, (((&raw mut ((*(input_array).wrapping_offset((input_index) as isize))).region_name)) as *mut u8), ((((*(input_array).wrapping_offset((input_index) as isize))).entry_num) as i32));
                            }
                        }
                    }
                }
                { let __old = input_index; let __nv = (__old).wrapping_add(1); input_index = __nv; __old };
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d input index %d, no of regions registered:%zu\n\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_retrieve_regions\0".as_ptr()) as *const u8), (363 as i32), input_index, num_of_regions_registered);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d input index %d, no of regions registered:%zu\n\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_retrieve_regions\0".as_ptr()) as *const u8), (363 as i32), input_index, num_of_regions_registered);
                }
            }
        }
    }
    if ((((((input_index) as u64)).wrapping_sub(num_of_regions_registered))) > ((0 as u64))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d num entries mismatch index:%d num reg registered:%zu\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_retrieve_regions\0".as_ptr()) as *const u8), (367 as i32), input_index, num_of_regions_registered) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d num entries mismatch index:%d num reg registered:%zu\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_retrieve_regions\0".as_ptr()) as *const u8), (367 as i32), input_index, num_of_regions_registered);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d num entries mismatch index:%d num reg registered:%zu\0".as_ptr()) as *const u8), ((b"ipa_ssr_driver_dump_retrieve_regions\0".as_ptr()) as *const u8), (367 as i32), input_index, num_of_regions_registered);
                    }
                }
            }
        }
        status = ((14 as i32)).wrapping_neg();
        mutex_unlock((((&raw mut (region_list_mutex))) as *mut mutex));
        return status;
    }
    (*(num_entries_loaded)) = ((input_index) as u64);
    mutex_unlock((((&raw mut (region_list_mutex))) as *mut mutex));
    return status;
}

// source line 379
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_do_host_ramdump(mut ssr_entry: *mut elf_ssr_driver_dump_entry, mut num_entries_loaded: u64) -> i32 {
    let mut seg: *mut ipa_qcom_dump_segment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_qcom_dump_segment);
    let mut meta_info: *mut ipa_host_dump_meta_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_host_dump_meta_info);
    let mut head: list_head = core::mem::zeroed::<list_head>();
    let mut dev_ret: i32 = 0 as i32;
    let mut new_device: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut j: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut ipa_str: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"ipa_ctx\0".as_ptr()) as *const u8);
__init[1] = ((b"gsi_ctx\0".as_ptr()) as *const u8);
__init[2] = ((b"ipc_logs\0".as_ptr()) as *const u8);
__init[3] = ((b"dmesg_logs\0".as_ptr()) as *const u8);
__init } };
    '__lbl_put_device: {
        '__lbl_skip_host_dump: {
            dev_ret = (0 as i32);
            ret = (0 as i32);
            meta_info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((1 as i32)) as u64), (1816u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((1 as i32)) as u64), (1816u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_host_dump_meta_info);
            if (!(!(meta_info).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Failed to alloc memory for meta info\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (399 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to alloc memory for meta info\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (399 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to alloc memory for meta info\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (399 as i32));
                            }
                        }
                    }
                }
                return ((12 as i32)).wrapping_neg();
            }
            memset(((meta_info) as *mut core::ffi::c_void), (0 as i32), (1816u64));
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d In host ramdump\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (403 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d In host ramdump\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (403 as i32));
                        }
                    }
                }
            }
            new_device = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof((((1 as i32)) as u64), (824u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof((((1 as i32)) as u64), (824u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut device);
            if (!(!(new_device).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Failed to alloc device mem\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (406 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to alloc device mem\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (406 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to alloc device mem\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (406 as i32));
                            }
                        }
                    }
                }
                return ((12 as i32)).wrapping_neg();
            }
            (*(new_device)).release = Some(ipa_host_ramdump_dev_release);
            device_initialize(new_device);
            dev_set_name(new_device, ((b"ipa_driver\0".as_ptr()) as *const u8));
            dev_ret = device_add(new_device);
            if (dev_ret) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Failed to add new device\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (415 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to add new device\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (415 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to add new device\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (415 as i32));
                            }
                        }
                    }
                }
                break '__lbl_put_device;
            }
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d new device added\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (418 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d new device added\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (418 as i32));
                        }
                    }
                }
            }
            INIT_LIST_HEAD((((&raw mut (head))) as *mut list_head));
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u64)) < (num_entries_loaded))) { break '__kf_loop_1; }
                    ((*((((&raw mut (*(meta_info)).entry)) as *mut ipa_dump_entry)).wrapping_offset((i) as isize))).r#type = ((1 as i32)).wrapping_neg();
                    seg = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kmalloc_array_noprof((((1 as i32)) as u64), (40u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kmalloc_array_noprof((((1 as i32)) as u64), (40u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut ipa_qcom_dump_segment);
                    if (!(!(seg).is_null())) {
                        seg = (({ { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = _kmalloc_array_noprof((((1 as i32)) as u64), (40u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__5 = _kmalloc_array_noprof((((1 as i32)) as u64), (40u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__5 } }) as *mut ipa_qcom_dump_segment);
                        if (!(!(seg).is_null())) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d Failed to alloc seg entry %d\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (426 as i32), i) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to alloc seg entry %d\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (426 as i32), i);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to alloc seg entry %d\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (426 as i32), i);
                                        }
                                    }
                                }
                            }
                            break '__lbl_skip_host_dump;
                        }
                    }
                    (*(seg)).va = ((*(ssr_entry).wrapping_offset((i) as isize))).buffer_pointer;
                    (*(seg)).da = ((((*(ssr_entry).wrapping_offset((i) as isize))).buffer_pointer) as u64);
                    (*(seg)).size = ((*(ssr_entry).wrapping_offset((i) as isize))).buffer_size;
                    {
                        j = (0 as u32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < ((((4 as i32)) as u32)))) { break '__kf_loop_2; }
                            if ((strcmp((((((&raw mut ((*(ssr_entry).wrapping_offset((i) as isize))).region_name)) as *mut u8)) as *const u8), (*((((&raw mut (ipa_str))) as *const *const u8)).wrapping_offset((j) as isize)))) == ((0 as i32))) {
                                ((*((((&raw mut (*(meta_info)).entry)) as *mut ipa_dump_entry)).wrapping_offset((i) as isize))).r#type = ((j) as i32);
                            }
                        }
                    }
                    ((*((((&raw mut (*(meta_info)).entry)) as *mut ipa_dump_entry)).wrapping_offset((i) as isize))).entry_start = ((((i).wrapping_add((1 as i32)))) as u32);
                    ((*((((&raw mut (*(meta_info)).entry)) as *mut ipa_dump_entry)).wrapping_offset((i) as isize))).entry_num = ((((*(ssr_entry).wrapping_offset((i) as isize))).entry_num) as u32);
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d meta_info.entry[%d].type:%d, size:%zu, entry_num %d\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (442 as i32), i, ((*((((&raw mut (*(meta_info)).entry)) as *mut ipa_dump_entry)).wrapping_offset((i) as isize))).r#type, ((*(ssr_entry).wrapping_offset((i) as isize))).buffer_size, ((*((((&raw mut (*(meta_info)).entry)) as *mut ipa_dump_entry)).wrapping_offset((i) as isize))).entry_num);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d meta_info.entry[%d].type:%d, size:%zu, entry_num %d\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (442 as i32), i, ((*((((&raw mut (*(meta_info)).entry)) as *mut ipa_dump_entry)).wrapping_offset((i) as isize))).r#type, ((*(ssr_entry).wrapping_offset((i) as isize))).buffer_size, ((*((((&raw mut (*(meta_info)).entry)) as *mut ipa_dump_entry)).wrapping_offset((i) as isize))).entry_num);
                                }
                            }
                        }
                    }
                    list_add_tail((((&raw mut (*(seg)).node)) as *mut list_head), (((&raw mut (head))) as *mut list_head));
                }
            }
            seg = (({ { let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__7 = _kmalloc_array_noprof((((1 as i32)) as u64), (40u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__7 = _kmalloc_array_noprof((((1 as i32)) as u64), (40u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__7 } }) as *mut ipa_qcom_dump_segment);
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Segment list prepared\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (447 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Segment list prepared\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (447 as i32));
                        }
                    }
                }
            }
            if (!(!(seg).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Failed to allocate mem for host dump seg\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (450 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to allocate mem for host dump seg\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (450 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to allocate mem for host dump seg\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (450 as i32));
                            }
                        }
                    }
                }
                break '__lbl_skip_host_dump;
            }
            (*(meta_info)).magic = (((4804673 as i32)) as u32);
            (*(meta_info)).version = (0 as u32);
            (*(meta_info)).chipset = (((3728 as i32)) as u32);
            (*(meta_info)).total_entries = ((num_entries_loaded) as u32);
            (*(seg)).va = ((meta_info) as *mut core::ffi::c_void);
            (*(seg)).da = ((meta_info) as u64);
            (*(seg)).size = (1816u64);
            list_add((((&raw mut (*(seg)).node)) as *mut list_head), (((&raw mut (head))) as *mut list_head));
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d before elf dump\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (462 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d before elf dump\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (462 as i32));
                        }
                    }
                }
            }
            ret = qcom_elf_dump((((&raw mut (head))) as *mut list_head), new_device, (((2 as i32)) as u8));
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d after elf dump\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (464 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d after elf dump\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (464 as i32));
                        }
                    }
                }
            }
        } // label: skip_host_dump
        '__kf_loop_3: while (!((list_empty((((((&raw mut (head))) as *mut list_head)) as *const list_head))) != 0)) {
            seg = { {
}
((((((((*((((&raw mut (head))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_qcom_dump_segment) };
            list_del((((&raw mut (*(seg)).node)) as *mut list_head));
            kfree(((seg) as *const core::ffi::c_void));
        }
        kfree(((meta_info) as *const core::ffi::c_void));
        device_del(new_device);
    } // label: put_device
    put_device(new_device);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d host ramdump result %d\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (475 as i32), ret);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d host ramdump result %d\n\0".as_ptr()) as *const u8), ((b"ipa_do_host_ramdump\0".as_ptr()) as *const u8), (475 as i32), ret);
                }
            }
        }
    }
    return ret;
    0 as i32
}

// source line 480
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_retrieve_and_dump() -> i32 {
    let mut num_entries_loaded: u64 = 0 as u64;
    let mut ssr_entry: *mut elf_ssr_driver_dump_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut elf_ssr_driver_dump_entry);
    let mut status: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_ret: {
        status = (0 as i32);
        get_ipc_and_dmesg_logs();
        ssr_entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((((num_of_regions_registered).wrapping_add((((1 as i32)) as u64)))).wrapping_mul((128u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((((num_of_regions_registered).wrapping_add((((1 as i32)) as u64)))).wrapping_mul((128u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut elf_ssr_driver_dump_entry);
        if (!(!(ssr_entry).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Memory not allocated\n\0".as_ptr()) as *const u8), ((b"ipa_retrieve_and_dump\0".as_ptr()) as *const u8), (489 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Memory not allocated\n\0".as_ptr()) as *const u8), ((b"ipa_retrieve_and_dump\0".as_ptr()) as *const u8), (489 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Memory not allocated\n\0".as_ptr()) as *const u8), ((b"ipa_retrieve_and_dump\0".as_ptr()) as *const u8), (489 as i32));
                        }
                    }
                }
            }
            status = ((1 as i32)).wrapping_neg();
            break '__lbl_ret;
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ELF DUMP\n\0".as_ptr()) as *const u8), ((b"ipa_retrieve_and_dump\0".as_ptr()) as *const u8), (493 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ELF DUMP\n\0".as_ptr()) as *const u8), ((b"ipa_retrieve_and_dump\0".as_ptr()) as *const u8), (493 as i32));
                    }
                }
            }
        }
        if (ipa_ssr_driver_dump_retrieve_regions(ssr_entry, (((&raw mut (num_entries_loaded))) as *mut u64))) != 0 {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error retrieving the regions\n\0".as_ptr()) as *const u8), ((b"ipa_retrieve_and_dump\0".as_ptr()) as *const u8), (495 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error retrieving the regions\n\0".as_ptr()) as *const u8), ((b"ipa_retrieve_and_dump\0".as_ptr()) as *const u8), (495 as i32));
                        }
                    }
                }
            }
            status = ((1 as i32)).wrapping_neg();
            break '__lbl_ret;
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ELF regions retrieved %zu\n\0".as_ptr()) as *const u8), ((b"ipa_retrieve_and_dump\0".as_ptr()) as *const u8), (499 as i32), num_entries_loaded);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ELF regions retrieved %zu\n\0".as_ptr()) as *const u8), ((b"ipa_retrieve_and_dump\0".as_ptr()) as *const u8), (499 as i32), num_entries_loaded);
                    }
                }
            }
        }
        ipa_do_host_ramdump(ssr_entry, num_entries_loaded);
        status = (0 as i32);
    } // label: ret
    kfree(((ssr_entry) as *const core::ffi::c_void));
    return status;
    0 as i32
}

