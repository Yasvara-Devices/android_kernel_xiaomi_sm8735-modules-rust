// ===========================================================================
// LAYER 1: Module Core Logic — wbuff
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wbuff/src/wbuff.c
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
    pub static mut wbuff: wbuff_holder = unsafe { core::mem::zeroed() };
    pub static wbuff_stats_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(wbuff_stats_debugfs_open);
__init.release = Some(single_release);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init } };
}
pub use __globals::wbuff;
use __globals::wbuff_stats_fops;

// source line 44
unsafe extern "C" fn wbuff_get_pool_slot_from_len(mut r#mod: *mut wbuff_module, mut len: u16) -> u8 {
    let mut pool: *mut wbuff_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wbuff_pool);
    let mut prev_buf_size: u16 = (0 as u16);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
            pool = (((((((&raw mut (*(r#mod)).wbuff_pool)) as *mut wbuff_pool)).wrapping_offset((i) as isize))) as *mut wbuff_pool);
            if (!((*(pool)).initialized)) {
                continue '__kf_loop_1;
            }
            if ((((((len) as i32)) > (((prev_buf_size) as i32)))) && (((((len) as i32)) <= ((((*(pool)).buffer_size) as i32))))) {
                break '__kf_loop_1;
            }
            prev_buf_size = ((*((((&raw mut (*(r#mod)).wbuff_pool)) as *mut wbuff_pool)).wrapping_offset((i) as isize))).buffer_size;
        }
    }
    return ((i) as u8);
}

// source line 74
unsafe extern "C" fn wbuff_is_valid_alloc_req(mut req: *mut wbuff_alloc_request, mut num: u8) -> bool {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((num) as i32)))) { break '__kf_loop_1; }
            if ((((((*(req).wrapping_offset((i) as isize))).pool_id) as i32)) >= ((16 as i32))) {
                return ((0 as i32)) != 0;
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 97
unsafe extern "C" fn wbuff_prepare_nbuf(mut module_id: u8, mut pool_id: u8, mut len: u32, mut reserve: i32, mut align: i32) -> *mut sk_buff {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut dev_scratch: u64 = (0 as u64);
    let mut r#mod: *mut wbuff_module = (((((((&raw mut (wbuff).r#mod)) as *mut wbuff_module)).wrapping_offset((module_id) as isize))) as *mut wbuff_module);
    let mut wbuff_pool: *mut wbuff_pool = (((((((&raw mut (*(r#mod)).wbuff_pool)) as *mut wbuff_pool)).wrapping_offset((pool_id) as isize))) as *mut wbuff_pool);
    buf = qdf_nbuf_page_frag_alloc_fl((core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device), ((len) as u64), reserve, align, (((&raw mut (wbuff).pf_cache)) as *mut page_frag_cache), ((b"wbuff_prepare_nbuf\0".as_ptr()) as *const u8), (((106 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    dev_scratch = ((module_id) as u64);
    { let __old = dev_scratch; let __nv = (__old << (((4 as i32)) as u32)); dev_scratch = __nv; __nv };
    { let __old = dev_scratch; let __nv = (__old | (((((((((pool_id) as i32)) << (((1 as i32)) as u32))) | ((1 as i32)))) as u64))); dev_scratch = __nv; __nv };
    qdf_nbuf_set_dev_scratch(buf, dev_scratch);
    { let __lp = ((&raw mut (*(wbuff_pool)).mem_alloc)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(qdf_nbuf_get_allocsize(buf)); *__lp = __nv; __nv };
    return buf;
}

// source line 126
unsafe extern "C" fn wbuff_is_valid_handle(mut handle: *mut wbuff_handle) -> bool {
    if ((((!(handle).is_null()) && ((((((*(handle)).id) as i32)) < ((2 as i32)))))) && ((((((*((((&raw mut (wbuff).r#mod)) as *mut wbuff_module)).wrapping_offset(((*(handle)).id) as isize))).registered) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 135
unsafe extern "C" fn wbuff_get_mod_name(mut module_id: u32) -> *mut u8 {
    let mut str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    match ((module_id) as i128) {
        0 => '__kf_sw_1: {
            str = ((b"WBUFF_MODULE_WMI_TX\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            str = ((b"WBUFF_MODULE_CE_RX\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            str = ((b"Invalid Module ID\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
    }
    return str;
}

// source line 154
unsafe extern "C" fn wbuff_debugfs_print(mut file: *mut seq_file, mut fmt: *const u8, mut __kforge_va: ...) {
    let mut args: __va_list = core::mem::zeroed::<__va_list>();
    { let __dst = ((&raw mut (args))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    seq_vprintf(file, fmt, args);
    ();
}

// source line 163
unsafe extern "C" fn wbuff_stats_debugfs_show(mut file: *mut seq_file, mut data: *mut core::ffi::c_void) -> i32 {
    let mut r#mod: *mut wbuff_module = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wbuff_module);
    let mut wbuff_pool: *mut wbuff_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wbuff_pool);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    wbuff_debugfs_print(file, ((b"WBUFF POOL STATS:\n\0".as_ptr()) as *const u8));
    wbuff_debugfs_print(file, ((b"=================\n\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            r#mod = (((((((&raw mut (wbuff).r#mod)) as *mut wbuff_module)).wrapping_offset((i) as isize))) as *mut wbuff_module);
            if (!((*(r#mod)).registered)) {
                continue '__kf_loop_1;
            }
            wbuff_debugfs_print(file, ((b"Module (%d) : %s\n\0".as_ptr()) as *const u8), i, wbuff_get_mod_name(((i) as u32)));
            wbuff_debugfs_print(file, ((b"%s %25s %20s %20s\n\0".as_ptr()) as *const u8), ((b"Pool ID\0".as_ptr()) as *mut u8), ((b"Mem Allocated (In Bytes)\0".as_ptr()) as *mut u8), ((b"Wbuff Success Count\0".as_ptr()) as *mut u8), ((b"Wbuff Fail Count\0".as_ptr()) as *mut u8));
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((16 as i32)))) { break '__kf_loop_2; }
                    wbuff_pool = (((((((&raw mut (*(r#mod)).wbuff_pool)) as *mut wbuff_pool)).wrapping_offset((j) as isize))) as *mut wbuff_pool);
                    if (!((*(wbuff_pool)).initialized)) {
                        continue '__kf_loop_2;
                    }
                    wbuff_debugfs_print(file, ((b"%d %30llu %20llu %20llu\n\0".as_ptr()) as *const u8), j, (*(wbuff_pool)).mem_alloc, (*(wbuff_pool)).alloc_success, (*(wbuff_pool)).alloc_fail);
                }
            }
            wbuff_debugfs_print(file, ((b"\n\0".as_ptr()) as *const u8));
        }
    }
    return (0 as i32);
}

// source line 203
unsafe extern "C" fn wbuff_stats_debugfs_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(wbuff_stats_debugfs_show), (*(inode)).i_private);
}

// source line 217
unsafe extern "C" fn wbuff_debugfs_init() -> u32 {
    (wbuff).wbuff_debugfs_dir = qdf_debugfs_create_dir(((b"wbuff\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
    if (!(!((wbuff).wbuff_debugfs_dir).is_null())) {
        return (((16 as i32)) as u32);
    }
    (wbuff).wbuff_stats_dentry = qdf_debugfs_create_entry(((b"wbuff_stats\0".as_ptr()) as *const u8), (((256 as i32)) as u16), (wbuff).wbuff_debugfs_dir, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw const (wbuff_stats_fops))) as *const file_operations));
    if (!(!((wbuff).wbuff_stats_dentry).is_null())) {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 235
unsafe extern "C" fn wbuff_debugfs_exit() {
    if (!(!((wbuff).wbuff_debugfs_dir).is_null())) {
        return;
    }
    debugfs_remove((wbuff).wbuff_debugfs_dir);
    (wbuff).wbuff_debugfs_dir = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
}

// source line 244
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wbuff_module_init() -> u32 {
    let mut r#mod: *mut wbuff_module = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wbuff_module);
    let mut module_id: u8 = (0 as u8);
    let mut pool_id: u8 = (0 as u8);
    if (!(qdf_nbuf_is_dev_scratch_supported())) {
        (wbuff).initialized = ((0 as i32)) != 0;
        return (((11 as i32)) as u32);
    }
    {
        module_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = module_id; let __nv = (__old).wrapping_add(1); module_id = __nv; __old }; }
            if !(((((module_id) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            r#mod = (((((((&raw mut (wbuff).r#mod)) as *mut wbuff_module)).wrapping_offset((module_id) as isize))) as *mut wbuff_module);
            qdf_spinlock_create((((&raw mut (*(r#mod)).lock)) as *mut qdf_spinlock), ((b"wbuff_module_init\0".as_ptr()) as *const u8), (256 as i32));
            {
                pool_id = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = pool_id; let __nv = (__old).wrapping_add(1); pool_id = __nv; __old }; }
                    if !(((((pool_id) as i32)) < ((16 as i32)))) { break '__kf_loop_2; }
                    ((*((((&raw mut (*(r#mod)).wbuff_pool)) as *mut wbuff_pool)).wrapping_offset((pool_id) as isize))).pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                }
            }
            (*(r#mod)).registered = ((0 as i32)) != 0;
        }
    }
    wbuff_debugfs_init();
    (wbuff).initialized = ((1 as i32)) != 0;
    return (0 as u32);
}

// source line 269
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wbuff_module_deinit() -> u32 {
    let mut r#mod: *mut wbuff_module = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wbuff_module);
    let mut module_id: u8 = (0 as u8);
    if (!((wbuff).initialized)) {
        return (((4 as i32)) as u32);
    }
    (wbuff).initialized = ((0 as i32)) != 0;
    wbuff_debugfs_exit();
    {
        module_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = module_id; let __nv = (__old).wrapping_add(1); module_id = __nv; __old }; }
            if !(((((module_id) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            r#mod = (((((((&raw mut (wbuff).r#mod)) as *mut wbuff_module)).wrapping_offset((module_id) as isize))) as *mut wbuff_module);
            if (*(r#mod)).registered {
                wbuff_module_deregister((((((&raw mut (*(r#mod)).handle)) as *mut wbuff_handle)) as *mut wbuff_mod_handle));
            }
            qdf_spinlock_destroy((((&raw mut (*(r#mod)).lock)) as *mut qdf_spinlock));
        }
    }
    qdf_frag_cache_drain((((&raw mut (wbuff).pf_cache)) as *mut page_frag_cache));
    return (0 as u32);
}

// source line 294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wbuff_module_register(mut req: *mut wbuff_alloc_request, mut num_pools: u8, mut reserve: i32, mut align: i32, mut module_id: u32) -> *mut wbuff_mod_handle {
    let mut r#mod: *mut wbuff_module = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wbuff_module);
    let mut wbuff_pool: *mut wbuff_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wbuff_pool);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = 0 as u32;
    let mut pool_size: u16 = 0 as u16;
    let mut pool_id: u8 = 0 as u8;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    if (!((wbuff).initialized)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wbuff_mod_handle);
    }
    if ((((((num_pools) as i32)) == ((0 as i32)))) || (((((num_pools) as i32)) > ((16 as i32))))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wbuff_mod_handle);
    }
    if ((module_id) >= ((((2 as i32)) as u32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wbuff_mod_handle);
    }
    if (!(wbuff_is_valid_alloc_req(req, num_pools))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wbuff_mod_handle);
    }
    r#mod = (((((((&raw mut (wbuff).r#mod)) as *mut wbuff_module)).wrapping_offset((module_id) as isize))) as *mut wbuff_module);
    if (*(r#mod)).registered {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wbuff_mod_handle);
    }
    ((*(r#mod)).handle).id = ((module_id) as u8);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((num_pools) as i32)))) { break '__kf_loop_1; }
            pool_id = ((*(req).wrapping_offset((i) as isize))).pool_id;
            pool_size = ((*(req).wrapping_offset((i) as isize))).pool_size;
            len = ((((*(req).wrapping_offset((i) as isize))).buffer_size) as u32);
            wbuff_pool = (((((((&raw mut (*(r#mod)).wbuff_pool)) as *mut wbuff_pool)).wrapping_offset((pool_id) as isize))) as *mut wbuff_pool);
            if (!((pool_size) != 0)) {
                continue '__kf_loop_1;
            }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (((pool_size) as i32)))) { break '__kf_loop_2; }
                    buf = wbuff_prepare_nbuf(((module_id) as u8), pool_id, len, reserve, align);
                    if (!(!(buf).is_null())) {
                        continue '__kf_loop_2;
                    }
                    if (!(!((*(wbuff_pool)).pool).is_null())) {
                        qdf_nbuf_set_next(buf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
                    } else {
                        qdf_nbuf_set_next(buf, (*(wbuff_pool)).pool);
                    }
                    (*(wbuff_pool)).pool = buf;
                }
            }
            (*(wbuff_pool)).pool_id = pool_id;
            (*(wbuff_pool)).buffer_size = ((len) as u16);
            (*(wbuff_pool)).initialized = ((1 as i32)) != 0;
        }
    }
    (*(r#mod)).reserve = reserve;
    (*(r#mod)).align = align;
    (*(r#mod)).registered = ((1 as i32)) != 0;
    return (((((&raw mut (*(r#mod)).handle)) as *mut wbuff_handle)) as *mut wbuff_mod_handle);
}

// source line 364
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wbuff_module_deregister(mut hdl: *mut wbuff_mod_handle) -> u32 {
    let mut handle: *mut wbuff_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wbuff_handle);
    let mut r#mod: *mut wbuff_module = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wbuff_module);
    let mut module_id: u8 = (0 as u8);
    let mut pool_id: u8 = (0 as u8);
    let mut first: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut wbuff_pool: *mut wbuff_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wbuff_pool);
    handle = ((hdl) as *mut wbuff_handle);
    if (((!((wbuff).initialized))) || ((!(wbuff_is_valid_handle(handle))))) {
        return (((4 as i32)) as u32);
    }
    module_id = (*(handle)).id;
    if ((((module_id) as i32)) >= ((2 as i32))) {
        return (((4 as i32)) as u32);
    }
    r#mod = (((((((&raw mut (wbuff).r#mod)) as *mut wbuff_module)).wrapping_offset((module_id) as isize))) as *mut wbuff_module);
    qdf_spin_lock_bh((((&raw mut (*(r#mod)).lock)) as *mut qdf_spinlock), ((b"wbuff_module_deregister\0".as_ptr()) as *const u8));
    {
        pool_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pool_id; let __nv = (__old).wrapping_add(1); pool_id = __nv; __old }; }
            if !(((((pool_id) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
            wbuff_pool = (((((((&raw mut (*(r#mod)).wbuff_pool)) as *mut wbuff_pool)).wrapping_offset((pool_id) as isize))) as *mut wbuff_pool);
            if (!((*(wbuff_pool)).initialized)) {
                continue '__kf_loop_1;
            }
            first = (*(wbuff_pool)).pool;
            '__kf_loop_2: while !(first).is_null() {
                buf = first;
                first = qdf_nbuf_next(buf);
                qdf_nbuf_free(buf);
            }
            (*(wbuff_pool)).mem_alloc = (0 as u64);
            (*(wbuff_pool)).alloc_success = (0 as u64);
            (*(wbuff_pool)).alloc_fail = (0 as u64);
        }
    }
    (*(r#mod)).registered = ((0 as i32)) != 0;
    qdf_spin_unlock_bh((((&raw mut (*(r#mod)).lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 410
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wbuff_buff_get(mut hdl: *mut wbuff_mod_handle, mut pool_id: u8, mut len: u32, mut func_name: *const u8, mut line_num: u32) -> *mut sk_buff {
    let mut handle: *mut wbuff_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wbuff_handle);
    let mut r#mod: *mut wbuff_module = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wbuff_module);
    let mut wbuff_pool: *mut wbuff_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wbuff_pool);
    let mut module_id: u8 = (0 as u8);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    handle = ((hdl) as *mut wbuff_handle);
    if (((((!((wbuff).initialized))) || ((!(wbuff_is_valid_handle(handle)))))) || (((((((pool_id) as i32)) >= ((16 as i32)))) && ((!((len) != 0)))))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    module_id = (*(handle)).id;
    if ((((module_id) as i32)) >= ((2 as i32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    r#mod = (((((((&raw mut (wbuff).r#mod)) as *mut wbuff_module)).wrapping_offset((module_id) as isize))) as *mut wbuff_module);
    if ((((((pool_id) as i32)) == ((16 as i32)))) && ((len) != 0)) {
        pool_id = wbuff_get_pool_slot_from_len(r#mod, ((len) as u16));
    }
    if ((((pool_id) as i32)) >= ((16 as i32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    wbuff_pool = (((((((&raw mut (*(r#mod)).wbuff_pool)) as *mut wbuff_pool)).wrapping_offset((pool_id) as isize))) as *mut wbuff_pool);
    if (!((*(wbuff_pool)).initialized)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    qdf_spin_lock_bh((((&raw mut (*(r#mod)).lock)) as *mut qdf_spinlock), ((b"wbuff_buff_get\0".as_ptr()) as *const u8));
    if !((*(wbuff_pool)).pool).is_null() {
        buf = (*(wbuff_pool)).pool;
        (*(wbuff_pool)).pool = qdf_nbuf_next(buf);
        { let __lp = ((&raw mut (*(r#mod)).pending_returns)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    qdf_spin_unlock_bh((((&raw mut (*(r#mod)).lock)) as *mut qdf_spinlock));
    if !(buf).is_null() {
        qdf_nbuf_set_next(buf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
        qdf_net_buf_debug_update_node(buf, func_name, line_num);
        { let __lp = ((&raw mut (*(wbuff_pool)).alloc_success)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        { let __lp = ((&raw mut (*(wbuff_pool)).alloc_fail)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    return buf;
}

// source line 461
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wbuff_buff_put(mut buf: *mut sk_buff) -> *mut sk_buff {
    let mut buffer: *mut sk_buff = buf;
    let mut pool_info: u64 = (0 as u64);
    let mut module_id: u8 = (0 as u8);
    let mut pool_id: u8 = (0 as u8);
    let mut wbuff_pool: *mut wbuff_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wbuff_pool);
    if ((qdf_nbuf_get_users(buffer)) > ((1 as i32))) {
        return buffer;
    }
    if (!((wbuff).initialized)) {
        return buffer;
    }
    pool_info = qdf_nbuf_get_dev_scratch(buf);
    if (!((pool_info) != 0)) {
        return buffer;
    }
    module_id = ((((((pool_info) & ((((240 as i32)) as u64)))) >> (((4 as i32)) as u32))) as u8);
    pool_id = ((((((pool_info) & ((((14 as i32)) as u64)))) >> (((1 as i32)) as u32))) as u8);
    if ((((((module_id) as i32)) >= ((2 as i32)))) || (((((pool_id) as i32)) >= ((16 as i32))))) {
        return buffer;
    }
    wbuff_pool = (((((((&raw mut ((*((((&raw mut (wbuff).r#mod)) as *mut wbuff_module)).wrapping_offset((module_id) as isize))).wbuff_pool)) as *mut wbuff_pool)).wrapping_offset((pool_id) as isize))) as *mut wbuff_pool);
    if (!((*(wbuff_pool)).initialized)) {
        return buffer;
    }
    qdf_nbuf_reset(buffer, ((*((((&raw mut (wbuff).r#mod)) as *mut wbuff_module)).wrapping_offset((module_id) as isize))).reserve, ((*((((&raw mut (wbuff).r#mod)) as *mut wbuff_module)).wrapping_offset((module_id) as isize))).align);
    qdf_spin_lock_bh((((&raw mut ((*((((&raw mut (wbuff).r#mod)) as *mut wbuff_module)).wrapping_offset((module_id) as isize))).lock)) as *mut qdf_spinlock), ((b"wbuff_buff_put\0".as_ptr()) as *const u8));
    if ((*((((&raw mut (wbuff).r#mod)) as *mut wbuff_module)).wrapping_offset((module_id) as isize))).registered {
        qdf_nbuf_set_next(buffer, (*(wbuff_pool)).pool);
        (*(wbuff_pool)).pool = buffer;
        { let __lp = ((&raw mut ((*((((&raw mut (wbuff).r#mod)) as *mut wbuff_module)).wrapping_offset((module_id) as isize))).pending_returns)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    qdf_spin_unlock_bh((((&raw mut ((*((((&raw mut (wbuff).r#mod)) as *mut wbuff_module)).wrapping_offset((module_id) as isize))).lock)) as *mut qdf_spinlock));
    return buffer;
}

