// ===========================================================================
// LAYER 1: Module Core Logic — qdf_debugfs
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/qdf_debugfs.c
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
    pub static mut qdf_debugfs_root: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    pub static __qdf_debugfs_seq_ops: seq_operations = unsafe { { let mut __init: seq_operations = core::mem::zeroed();
__init.start = Some(qdf_debugfs_seq_start);
__init.next = Some(qdf_debugfs_seq_next);
__init.stop = Some(qdf_debugfs_seq_stop);
__init.show = Some(qdf_debugfs_seq_show);
__init } };
    pub static __qdf_debugfs_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(qdf_seq_open);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init.release = Some(seq_release);
__init.write = Some(qdf_seq_write);
__init } };
    pub static qdf_string_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(qdf_debugfs_string_open);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init.release = Some(single_release);
__init } };
    pub static qdf_debugfs_fops_simple: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(qdf_debugfs_single_open);
__init.release = Some(single_release);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init } };
}
use __globals::qdf_debugfs_root;
use __globals::__qdf_debugfs_seq_ops;
use __globals::__qdf_debugfs_fops;
use __globals::qdf_string_fops;
use __globals::qdf_debugfs_fops_simple;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_debugfs_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_debugfs_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_debugfs_exit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_debugfs_exit ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_debugfs_get_root: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_debugfs_get_root ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_debugfs_printf: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_debugfs_printf ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_debugfs_hexdump: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_debugfs_hexdump ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_debugfs_overflow: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_debugfs_overflow ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_debugfs_create_dir: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_debugfs_create_dir ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_debugfs_create_file: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_debugfs_create_file ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_debugfs_create_u16: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_debugfs_create_u16 ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_debugfs_create_u32: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_debugfs_create_u32 ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_debugfs_create_u64: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_debugfs_create_u64 ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_debugfs_create_atomic: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_debugfs_create_atomic ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_debugfs_create_string: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_debugfs_create_string ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_debugfs_remove_dir_recursive: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_debugfs_remove_dir_recursive ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_debugfs_remove_dir: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_debugfs_remove_dir ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_debugfs_remove_file: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_debugfs_remove_file ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_debugfs_create_file_simplified: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_debugfs_create_file_simplified ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_debugfs_printer: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_debugfs_printer ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_debugfs_create_blob: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_debugfs_create_blob ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_debugfs_create_entry: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_debugfs_create_entry ; .previous");

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_debugfs_init() -> u32 {
    qdf_debugfs_root = debugfs_create_dir(((b"qca_cld3_wcn7750\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
    if (!(!(qdf_debugfs_root).is_null())) {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 50
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_debugfs_exit() {
    if (!(!(qdf_debugfs_root).is_null())) {
        return;
    }
    debugfs_remove(qdf_debugfs_root);
    qdf_debugfs_root = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
}

// source line 60
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_debugfs_get_root() -> *mut dentry {
    return qdf_debugfs_root;
}

// source line 66
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_debugfs_get_filemode(mut mode: u16) -> u16 {
    let mut ret: u16 = (0 as u16);
    if (((((mode) as i32)) & ((256 as i32)))) != 0 {
        { let __old = ret; let __nv = (__old | ((((256 as i32)) as u16))); ret = __nv; __nv };
    }
    if (((((mode) as i32)) & ((128 as i32)))) != 0 {
        { let __old = ret; let __nv = (__old | ((((128 as i32)) as u16))); ret = __nv; __nv };
    }
    if (((((mode) as i32)) & ((32 as i32)))) != 0 {
        { let __old = ret; let __nv = (__old | ((((32 as i32)) as u16))); ret = __nv; __nv };
    }
    if (((((mode) as i32)) & ((16 as i32)))) != 0 {
        { let __old = ret; let __nv = (__old | ((((16 as i32)) as u16))); ret = __nv; __nv };
    }
    if (((((mode) as i32)) & ((4 as i32)))) != 0 {
        { let __old = ret; let __nv = (__old | ((((4 as i32)) as u16))); ret = __nv; __nv };
    }
    if (((((mode) as i32)) & ((2 as i32)))) != 0 {
        { let __old = ret; let __nv = (__old | ((((2 as i32)) as u16))); ret = __nv; __nv };
    }
    return ret;
}

// source line 106
unsafe extern "C" fn qdf_debugfs_seq_start(mut seq: *mut seq_file, mut pos: *mut i64) -> *mut core::ffi::c_void {
    let mut r#priv: *mut qdf_debugfs_seq_priv = ((__qdf_mem_malloc((1u64), ((b"qdf_debugfs_seq_start\0".as_ptr()) as *const u8), (((110 as i32)) as u32))) as *mut qdf_debugfs_seq_priv);
    if (!(!(r#priv).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    (*(r#priv)).stop = ((0 as i32)) != 0;
    return ((r#priv) as *mut core::ffi::c_void);
}

// source line 120
unsafe extern "C" fn qdf_debugfs_seq_next(mut seq: *mut seq_file, mut v: *mut core::ffi::c_void, mut pos: *mut i64) -> *mut core::ffi::c_void {
    let mut r#priv: *mut qdf_debugfs_seq_priv = ((v) as *mut qdf_debugfs_seq_priv);
    if !(r#priv).is_null() {
        { let __lp = (pos) as *mut i64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    }
    if ((!(r#priv).is_null()) && (((((*(r#priv)).stop) as i32)) != 0)) {
        __qdf_mem_free(((r#priv) as *mut core::ffi::c_void));
        r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_debugfs_seq_priv);
    }
    return ((r#priv) as *mut core::ffi::c_void);
}

// source line 136
unsafe extern "C" fn qdf_debugfs_seq_stop(mut seq: *mut seq_file, mut v: *mut core::ffi::c_void) {
    __qdf_mem_free(v);
}

// source line 142
unsafe extern "C" fn qdf_debugfs_seq_show(mut seq: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    let mut r#priv: *mut qdf_debugfs_seq_priv = ((v) as *mut qdf_debugfs_seq_priv);
    let mut fops: *mut qdf_debugfs_fops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_debugfs_fops);
    let mut status: u32 = 0 as u32;
    fops = (((*(seq)).private) as *mut qdf_debugfs_fops);
    if ((!(fops).is_null()) && (((*(fops)).show).is_some())) {
        status = (((*(fops)).show).unwrap_unchecked())(seq, (*(fops)).r#priv);
        if ((!(r#priv).is_null()) && (((status) != ((((3 as i32)) as u32))))) {
            (*(r#priv)).stop = ((1 as i32)) != 0;
        }
    }
    return (0 as i32);
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_debugfs_printf(mut file: *mut seq_file, mut f: *const u8, mut __kforge_va: ...) {
    let mut args: __va_list = core::mem::zeroed::<__va_list>();
    { let __dst = ((&raw mut (args))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    seq_vprintf(file, f, args);
    ();
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_debugfs_hexdump(mut file: *mut seq_file, mut buf: *const u8, mut len: u64, mut rowsize: i32, mut groupsize: i32) {
    seq_hex_dump(file, ((b"\0".as_ptr()) as *const u8), (2 as i32), rowsize, groupsize, ((buf) as *const core::ffi::c_void), len, ((0 as i32)) != 0);
}

// source line 211
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_debugfs_overflow(mut file: *mut seq_file) -> bool {
    return seq_has_overflowed(file);
}

// source line 218
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_debugfs_write(mut file: *mut seq_file, mut buf: *const u8, mut len: u64) {
    seq_write(file, ((buf) as *const core::ffi::c_void), len);
}

// source line 233
unsafe extern "C" fn qdf_seq_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut private: *mut core::ffi::c_void = (*(inode)).i_private;
    let mut seq: *mut seq_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut seq_file);
    let mut rc: i32 = seq_open(file, (((&raw const (__qdf_debugfs_seq_ops))) as *const seq_operations));
    if ((rc) == ((0 as i32))) {
        seq = (((*(file)).private_data) as *mut seq_file);
        (*(seq)).private = private;
    }
    return rc;
}

// source line 255
unsafe extern "C" fn qdf_seq_write(mut filp: *mut file, mut ubuf: *const u8, mut len: u64, mut ppos: *mut i64) -> i64 {
    let mut fops: *mut qdf_debugfs_fops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_debugfs_fops);
    let mut seq: *mut seq_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut seq_file);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rc: i64 = (0 as i64);
    if ((len) == ((0 as u64))) {
        return (0 as i64);
    }
    seq = (((*(filp)).private_data) as *mut seq_file);
    fops = (((*(seq)).private) as *mut qdf_debugfs_fops);
    if ((!(fops).is_null()) && (((*(fops)).write).is_some())) {
        buf = ((__qdf_mem_malloc(((len).wrapping_add((((1 as i32)) as u64))), ((b"qdf_seq_write\0".as_ptr()) as *const u8), (((269 as i32)) as u32))) as *mut u8);
        if !(buf).is_null() {
            (*(buf).wrapping_offset((len) as isize)) = (0 as u8);
            rc = simple_write_to_buffer(((buf) as *mut core::ffi::c_void), len, ppos, ((ubuf) as *const core::ffi::c_void), len);
            (((*(fops)).write).unwrap_unchecked())((*(fops)).r#priv, ((buf) as *const u8), ((len).wrapping_add((((1 as i32)) as u64))));
            __qdf_mem_free(((buf) as *mut core::ffi::c_void));
        }
    }
    return rc;
}

// source line 291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_debugfs_create_dir(mut name: *const u8, mut parent: *mut dentry) -> *mut dentry {
    let mut dir: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    if (!(!(name).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    }
    if (!(!(parent).is_null())) {
        parent = qdf_debugfs_get_root();
    }
    dir = debugfs_create_dir(name, parent);
    if IS_ERR_OR_NULL(((dir) as *const core::ffi::c_void)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s creation failed\0".as_ptr()) as *const u8), name);
        dir = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    }
    return dir;
}

// source line 312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_debugfs_create_file(mut name: *const u8, mut mode: u16, mut parent: *mut dentry, mut fops: *mut qdf_debugfs_fops) -> *mut dentry {
    let mut file: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut filemode: u16 = 0 as u16;
    if (((!(!(name).is_null()))) || ((!(!(fops).is_null())))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    }
    if (!(!(parent).is_null())) {
        parent = qdf_debugfs_get_root();
    }
    filemode = qdf_debugfs_get_filemode(mode);
    file = debugfs_create_file_full(name, filemode, parent, ((fops) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (__qdf_debugfs_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s creation failed 0x%pK\0".as_ptr()) as *const u8), name, file);
        file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    }
    return file;
}

// source line 339
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_debugfs_create_u8(mut name: *const u8, mut mode: u16, mut parent: *mut dentry, mut value: *mut u8) {
    let mut filemode: u16 = 0 as u16;
    if (!(!(name).is_null())) {
        return;
    }
    if (!(!(parent).is_null())) {
        parent = qdf_debugfs_get_root();
    }
    filemode = qdf_debugfs_get_filemode(mode);
    debugfs_create_u8(name, filemode, parent, value);
}

// source line 354
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_debugfs_create_u16(mut name: *const u8, mut mode: u16, mut parent: *mut dentry, mut value: *mut u16) {
    let mut filemode: u16 = 0 as u16;
    if (!(!(name).is_null())) {
        return;
    }
    if (!(!(parent).is_null())) {
        parent = qdf_debugfs_get_root();
    }
    filemode = qdf_debugfs_get_filemode(mode);
    debugfs_create_u16(name, filemode, parent, value);
}

// source line 371
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_debugfs_create_u32(mut name: *const u8, mut mode: u16, mut parent: *mut dentry, mut value: *mut u32) {
    let mut filemode: u16 = 0 as u16;
    if (!(!(name).is_null())) {
        return;
    }
    if (!(!(parent).is_null())) {
        parent = qdf_debugfs_get_root();
    }
    filemode = qdf_debugfs_get_filemode(mode);
    debugfs_create_u32(name, filemode, parent, value);
}

// source line 389
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_debugfs_create_u64(mut name: *const u8, mut mode: u16, mut parent: *mut dentry, mut value: *mut u64) {
    let mut filemode: u16 = 0 as u16;
    if (!(!(name).is_null())) {
        return;
    }
    if (!(!(parent).is_null())) {
        parent = qdf_debugfs_get_root();
    }
    filemode = qdf_debugfs_get_filemode(mode);
    debugfs_create_u64(name, filemode, parent, value);
}

// source line 406
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_debugfs_create_atomic(mut name: *const u8, mut mode: u16, mut parent: *mut dentry, mut value: *mut atomic_t) {
    let mut filemode: u16 = 0 as u16;
    if (!(!(name).is_null())) {
        return;
    }
    if (!(!(parent).is_null())) {
        parent = qdf_debugfs_get_root();
    }
    filemode = qdf_debugfs_get_filemode(mode);
    debugfs_create_atomic_t(name, filemode, parent, value);
}

// source line 423
unsafe extern "C" fn qdf_debugfs_string_show(mut seq: *mut seq_file, mut pos: *mut core::ffi::c_void) -> i32 {
    let mut str: *mut u8 = (((*(seq)).private) as *mut u8);
    seq_puts(seq, ((str) as *const u8));
    seq_putc(seq, (((10 as i32)) as u8));
    return (0 as i32);
}

// source line 433
unsafe extern "C" fn qdf_debugfs_string_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(qdf_debugfs_string_show), (*(inode)).i_private);
}

// source line 446
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_debugfs_create_string(mut name: *const u8, mut mode: u16, mut parent: *mut dentry, mut str: *mut u8) -> *mut dentry {
    let mut filemode: u16 = 0 as u16;
    if (!(!(name).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    }
    if (!(!(parent).is_null())) {
        parent = qdf_debugfs_get_root();
    }
    filemode = qdf_debugfs_get_filemode(mode);
    return debugfs_create_file_full(name, filemode, parent, ((str) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (qdf_string_fops))) as *const file_operations));
}

// source line 463
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_debugfs_remove_dir_recursive(mut d: *mut dentry) {
    debugfs_remove(d);
}

// source line 469
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_debugfs_remove_dir(mut d: *mut dentry) {
    debugfs_remove(d);
}

// source line 475
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_debugfs_remove_file(mut d: *mut dentry) {
    debugfs_remove(d);
}

// source line 481
unsafe extern "C" fn qdf_debugfs_single_show(mut seq: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    let mut fops: *mut qdf_debugfs_fops = (((*(seq)).private) as *mut qdf_debugfs_fops);
    if ((!(fops).is_null()) && (((*(fops)).show).is_some())) {
        (((*(fops)).show).unwrap_unchecked())(seq, (*(fops)).r#priv);
    }
    return (0 as i32);
}

// source line 492
unsafe extern "C" fn qdf_debugfs_single_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(qdf_debugfs_single_show), (*(inode)).i_private);
}

// source line 507
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_debugfs_create_file_simplified(mut name: *const u8, mut mode: u16, mut parent: *mut dentry, mut fops: *mut qdf_debugfs_fops) -> *mut dentry {
    let mut file: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut filemode: u16 = 0 as u16;
    if (((!(!(name).is_null()))) || ((!(!(fops).is_null())))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    }
    if (!(!(parent).is_null())) {
        parent = qdf_debugfs_get_root();
    }
    filemode = qdf_debugfs_get_filemode(mode);
    file = debugfs_create_file_full(name, filemode, parent, ((fops) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (qdf_debugfs_fops_simple))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s creation failed 0x%pK\0".as_ptr()) as *const u8), name, file);
        file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    }
    return file;
}

// source line 534
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_debugfs_printer(mut r#priv: *mut core::ffi::c_void, mut fmt: *const u8, mut __kforge_va: ...) -> i32 {
    let mut file: *mut seq_file = ((r#priv) as *mut seq_file);
    let mut args: __va_list = core::mem::zeroed::<__va_list>();
    { let __dst = ((&raw mut (args))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    seq_vprintf(file, fmt, args);
    seq_puts(file, ((b"\n\0".as_ptr()) as *const u8));
    ();
    return (0 as i32);
}

// source line 548
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_debugfs_create_blob(mut name: *const u8, mut mode: u16, mut parent: *mut dentry, mut blob: *mut debugfs_blob_wrapper) -> *mut dentry {
    return debugfs_create_blob(name, mode, parent, blob);
}

// source line 557
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_debugfs_create_entry(mut name: *const u8, mut mode: u16, mut parent: *mut dentry, mut data: *mut core::ffi::c_void, mut fops: *const file_operations) -> *mut dentry {
    let mut file: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut filemode: u16 = 0 as u16;
    if (((!(!(name).is_null()))) || ((!(!(fops).is_null())))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    }
    if (!(!(parent).is_null())) {
        parent = qdf_debugfs_get_root();
    }
    filemode = qdf_debugfs_get_filemode(mode);
    file = debugfs_create_file_full(name, filemode, parent, data, (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), fops);
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s creation failed 0x%pK\0".as_ptr()) as *const u8), name, file);
        file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    }
    return file;
}

