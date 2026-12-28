// ===========================================================================
// LAYER 1: Module Core Logic — synx_debugfs
// Source: qcom/opensource/synx-kernel/msm/synx/synx_debugfs.c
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
    pub static mut my_direc: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    #[unsafe(no_mangle)]
    pub static mut lower_handle_id: u32 = (((1048577 as i32)) as u32);
    #[unsafe(no_mangle)]
    pub static mut upper_handle_id: u32 = (((1048577 as i32)) as u32);
    #[unsafe(no_mangle)]
    pub static mut synx_columns: i64 = (((540170 as i32)) as i64);
    #[unsafe(no_mangle)]
    pub static mut synx_debug: i32 = (7 as i32);
    pub static synx_table_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.read = Some(synx_table_read);
__init.write = Some(synx_table_write);
__init.open = Some(simple_open);
__init } };
    pub static synx_help_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.read = Some(synx_help_read);
__init } };
}
pub use __globals::my_direc;
pub use __globals::lower_handle_id;
pub use __globals::upper_handle_id;
pub use __globals::synx_columns;
pub use __globals::synx_debug;
use __globals::synx_table_fops;
use __globals::synx_help_fops;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_columns: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_columns ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_debug: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_debug ; .previous");

// source line 36
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_bound_rows(mut row: *mut synx_coredata, mut cur: *mut u8, mut end: *mut u8) {
    let mut j: i32 = 0 as i32;
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as u32)) < ((*(row)).num_bound_synxs))) { break '__kf_loop_1; }
            if ((((((((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tID: %llu\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                { let __old = cur; let __nv = __old.wrapping_offset((scnprintf(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tID: %llu\0".as_ptr()) as *const u8), (((*((((&raw mut (*(row)).bound_synxs)) as *mut synx_bind_desc)).wrapping_offset((j) as isize))).external_desc).id)) as isize); cur = __nv; __nv };
            }
        }
    }
}

// source line 46
unsafe extern "C" fn synx_table_read(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut dev: *mut synx_device = (((*(file)).private_data) as *mut synx_device);
    let mut err_node: *mut error_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut error_node);
    let mut err_node_tmp: *mut error_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut error_node);
    let mut dbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cur: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut end: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: i64 = (0 as i64);
    dbuf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((65536 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((65536 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(dbuf).is_null())) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    cur = dbuf;
    end = (cur).wrapping_offset(((65536 as i32)) as isize);
    {
        if ((((((((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tHandle ID start value : %d\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __old = cur; let __nv = __old.wrapping_offset((scnprintf(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tHandle ID start value : %d\0".as_ptr()) as *const u8), lower_handle_id)) as isize); cur = __nv; __nv };
        }
    }
    {
        if ((((((((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tHandle ID end value : %d\n\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
            { let __old = cur; let __nv = __old.wrapping_offset((scnprintf(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tHandle ID end value : %d\n\0".as_ptr()) as *const u8), upper_handle_id)) as isize); cur = __nv; __nv };
        }
    }
    if (((synx_columns) & ((((131072 as i32)) as i64)))) != 0 {
        synx_debugfs_util_print_hash_table((((&raw mut (cur))) as *mut *mut u8), (((&raw mut (end))) as *mut *mut u8), ((1 as i32)) != 0);
    }
    if (((synx_columns) & ((((65536 as i32)) as i64)))) != 0 {
        synx_debugfs_util_print_hash_table((((&raw mut (cur))) as *mut *mut u8), (((&raw mut (end))) as *mut *mut u8), ((0 as i32)) != 0);
    }
    if (((synx_columns) & ((((262144 as i32)) as i64)))) != 0 {
        synx_debugfs_util_print_client_table((((&raw mut (cur))) as *mut *mut u8), (((&raw mut (end))) as *mut *mut u8));
    }
    if (((synx_columns) & ((((524288 as i32)) as i64)))) != 0 {
        synx_debugfs_util_print_global_shared_memory((((&raw mut (cur))) as *mut *mut u8), (((&raw mut (end))) as *mut *mut u8));
    }
    if (((synx_columns) & ((((1048576 as i32)) as i64)))) != 0 {
        synx_debugfs_util_print_dma_fence((((&raw mut (cur))) as *mut *mut u8), (((&raw mut (end))) as *mut *mut u8));
    }
    if (((((synx_columns) & ((((32768 as i32)) as i64)))) != 0) && ((!((list_empty((((((&raw mut (*(dev)).error_list)) as *mut list_head)) as *const list_head))) != 0)))) {
        {
            if ((((((((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\nError(s): \0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                { let __old = cur; let __nv = __old.wrapping_offset((scnprintf(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\nError(s): \0".as_ptr()) as *const u8))) as isize); cur = __nv; __nv };
            }
        }
        mutex_lock((((&raw mut (*(dev)).error_lock)) as *mut mutex));
        {
            { { let __v: *mut error_node = { {
}
((((((((*((((&raw mut (*(dev)).error_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut error_node) }; err_node = __v; __v }; { let __v: *mut error_node = { {
}
(((((((((*(err_node)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut error_node) }; err_node_tmp = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut error_node = err_node_tmp; err_node = __v; __v }; { let __v: *mut error_node = { {
}
(((((((((*(err_node_tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut error_node) }; err_node_tmp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(err_node)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(dev)).error_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                {
                    if ((((((((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"\n\tTime: %s - \0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                        { let __old = cur; let __nv = __old.wrapping_offset((scnprintf(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"\n\tTime: %s - \0".as_ptr()) as *const u8), (((&raw mut (*(err_node)).timestamp)) as *mut u8))) as isize); cur = __nv; __nv };
                    }
                }
                {
                    if ((((((((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"ID: %d - \0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                        { let __old = cur; let __nv = __old.wrapping_offset((scnprintf(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"ID: %d - \0".as_ptr()) as *const u8), (*(err_node)).h_synx)) as isize); cur = __nv; __nv };
                    }
                }
                {
                    if ((((((((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)).wrapping_mul((8u64)))).wrapping_sub(strlen(((b"Code: %d\0".as_ptr()) as *const u8))))) > ((((4 as i32)) as u64))) {
                        { let __old = cur; let __nv = __old.wrapping_offset((scnprintf(cur, ((((((((end) as usize as isize).wrapping_sub((cur) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), ((b"Code: %d\0".as_ptr()) as *const u8), (*(err_node)).error_code)) as isize); cur = __nv; __nv };
                    }
                }
                list_del((((&raw mut (*(err_node)).node)) as *mut list_head));
                kfree(((err_node) as *const core::ffi::c_void));
            }
        }
        mutex_unlock((((&raw mut (*(dev)).error_lock)) as *mut mutex));
    }
    len = simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, ppos, ((dbuf) as *const core::ffi::c_void), ((((((((cur) as usize as isize).wrapping_sub((dbuf) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64));
    kfree(((dbuf) as *const core::ffi::c_void));
    return len;
}

// source line 98
unsafe extern "C" fn synx_table_write(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut stat: u32 = ((((1 as i32)).wrapping_neg()) as u32);
    let mut i: u32 = (0 as u32);
    let mut base: u32 = (((10 as i32)) as u32);
    let mut num: u32 = (0 as u32);
    let mut invalid_val: bool = ((0 as i32)) != 0;
    let mut kbuffer: *mut u8 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((16 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((16 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(kbuffer).is_null())) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    stat = ((copy_from_user(((kbuffer) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), (((16 as i32)) as u64))) as u32);
    if ((stat) != ((0 as u32))) {
        kfree(((kbuffer) as *const core::ffi::c_void));
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (((((((*(kbuffer).wrapping_offset((i) as isize))) as i32)) == ((48 as i32)))) && ((((((((*(kbuffer).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) as i32)) == ((120 as i32)))) || ((((((*(kbuffer).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) as i32)) == ((88 as i32))))))) {
        base = (((16 as i32)) as u32);
        { let __old = i; let __nv = __old.wrapping_add((((2 as i32)) as u32)); i = __nv; __nv };
    }
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) < ((((8 as i32)) as u32)))) && ((((((*(kbuffer).wrapping_offset((i) as isize))) as i32)) != ((45 as i32)))))) && ((((((*(kbuffer).wrapping_offset((i) as isize))) as i32)) != ((10 as i32)))))) { break '__kf_loop_1; }
            if (((((((*(kbuffer).wrapping_offset((i) as isize))) as i32)) >= ((48 as i32)))) && ((((((*(kbuffer).wrapping_offset((i) as isize))) as i32)) <= ((57 as i32))))) {
                num = ((((num).wrapping_mul(base))).wrapping_add((((((((*(kbuffer).wrapping_offset((i) as isize))) as i32)).wrapping_sub((48 as i32)))) as u32)));
            } else {
                if (((((((*(kbuffer).wrapping_offset((i) as isize))) as i32)) >= ((97 as i32)))) && ((((((*(kbuffer).wrapping_offset((i) as isize))) as i32)) <= ((102 as i32))))) {
                    num = ((((num).wrapping_mul(base))).wrapping_add((((((((((*(kbuffer).wrapping_offset((i) as isize))) as i32)).wrapping_sub((97 as i32)))).wrapping_add((10 as i32)))) as u32)));
                } else {
                    if (((((((*(kbuffer).wrapping_offset((i) as isize))) as i32)) >= ((65 as i32)))) && ((((((*(kbuffer).wrapping_offset((i) as isize))) as i32)) <= ((70 as i32))))) {
                        num = ((((num).wrapping_mul(base))).wrapping_add((((((((((*(kbuffer).wrapping_offset((i) as isize))) as i32)).wrapping_sub((65 as i32)))).wrapping_add((10 as i32)))) as u32)));
                    } else {
                        invalid_val = ((1 as i32)) != 0;
                    }
                }
            }
        }
    }
    if (!(invalid_val)) {
        lower_handle_id = num;
    }
    if (((((*(kbuffer).wrapping_offset((i) as isize))) as i32)) == ((45 as i32))) {
        num = (0 as u32);
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        {
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) < ((((16 as i32)) as u32)))) && ((((((*(kbuffer).wrapping_offset((i) as isize))) as i32)) != ((10 as i32)))))) { break '__kf_loop_2; }
                if (((((((*(kbuffer).wrapping_offset((i) as isize))) as i32)) >= ((48 as i32)))) && ((((((*(kbuffer).wrapping_offset((i) as isize))) as i32)) <= ((57 as i32))))) {
                    num = ((((num).wrapping_mul(base))).wrapping_add((((((((*(kbuffer).wrapping_offset((i) as isize))) as i32)).wrapping_sub((48 as i32)))) as u32)));
                } else {
                    if (((((((*(kbuffer).wrapping_offset((i) as isize))) as i32)) >= ((97 as i32)))) && ((((((*(kbuffer).wrapping_offset((i) as isize))) as i32)) <= ((102 as i32))))) {
                        num = ((((num).wrapping_mul(base))).wrapping_add((((((((((*(kbuffer).wrapping_offset((i) as isize))) as i32)).wrapping_sub((97 as i32)))).wrapping_add((10 as i32)))) as u32)));
                    } else {
                        if (((((((*(kbuffer).wrapping_offset((i) as isize))) as i32)) >= ((65 as i32)))) && ((((((*(kbuffer).wrapping_offset((i) as isize))) as i32)) <= ((70 as i32))))) {
                            num = ((((num).wrapping_mul(base))).wrapping_add((((((((((*(kbuffer).wrapping_offset((i) as isize))) as i32)).wrapping_sub((65 as i32)))).wrapping_add((10 as i32)))) as u32)));
                        } else {
                            invalid_val = ((1 as i32)) != 0;
                        }
                    }
                }
            }
        }
        if (!(invalid_val)) {
            upper_handle_id = num;
        }
    } else {
        if (((((*(kbuffer).wrapping_offset((i) as isize))) as i32)) == ((10 as i32))) {
            upper_handle_id = lower_handle_id;
        }
    }
    kfree(((kbuffer) as *const core::ffi::c_void));
    return ((count) as i64);
}

// source line 145
unsafe extern "C" fn synx_help_read(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut dbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cur: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut end: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: i64 = (0 as i64);
    dbuf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(dbuf).is_null())) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    cur = dbuf;
    end = (cur).wrapping_offset(((4096 as i32)) as isize);
    synx_debugfs_util_load_help_content((((&raw mut (cur))) as *mut *mut u8), (((&raw mut (end))) as *mut *mut u8));
    len = simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, ppos, ((dbuf) as *const core::ffi::c_void), ((((((((cur) as usize as isize).wrapping_sub((dbuf) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64));
    kfree(((dbuf) as *const core::ffi::c_void));
    return len;
}

// source line 170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_init_debugfs_dir(mut dev: *mut synx_device) -> *mut dentry {
    let mut dir: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    dir = debugfs_create_dir(((b"synx_debug\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
    if (!(!(dir).is_null())) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: Failed to create debugfs for synx\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_init_debugfs_dir\0".as_ptr()) as *const u8), (175 as i32)) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    }
    debugfs_create_u32(((b"debug_level\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((((&raw mut (synx_debug))) as *mut i32)) as *mut u32));
    debugfs_create_ulong(((b"column_level\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((((&raw mut (synx_columns))) as *mut i64)) as *mut u64));
    if (!(!(debugfs_create_file_full(((b"synx_table\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((dev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (synx_table_fops))) as *const file_operations))).is_null())) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: Failed to create debugfs file for synx\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_init_debugfs_dir\0".as_ptr()) as *const u8), (183 as i32)) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    }
    if (!(!(debugfs_create_file_full(((b"help\0".as_ptr()) as *const u8), (((292 as i32)) as u16), dir, ((dev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (synx_help_fops))) as *const file_operations))).is_null())) {
        {
            if (((synx_debug) & ((1 as i32)))) != 0 {
                { {
}
_printk(((b"\x016synx: %4s: %s: %d: Failed to create debugfs help file for synx\n\0".as_ptr()) as *const u8), synx_debug_str((1 as i32)), ((b"synx_init_debugfs_dir\0".as_ptr()) as *const u8), (189 as i32)) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    }
    return dir;
}

// source line 195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_remove_debugfs_dir(mut dev: *mut synx_device) {
    debugfs_remove((*(dev)).debugfs_root);
}

