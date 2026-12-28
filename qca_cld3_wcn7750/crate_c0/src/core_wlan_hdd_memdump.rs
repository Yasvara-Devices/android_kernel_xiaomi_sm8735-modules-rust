// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_memdump
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_memdump.c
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
    pub static mut proc_file_driver: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut proc_dir_driver: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static driver_dump_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(hdd_driver_memdump_read);
__init.proc_lseek = Some(default_llseek);
__init } };
}
use __globals::proc_file_driver;
use __globals::proc_dir_driver;
use __globals::driver_dump_fops;

// source line 59
unsafe extern "C" fn memdump_get_file_data(mut file: *mut file) -> *mut core::ffi::c_void {
    let mut hdd_ctx: *mut core::ffi::c_void = pde_data(((file_inode(((file) as *const file))) as *const inode));
    return hdd_ctx;
}

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_driver_mem_cleanup() {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_driver_mem_cleanup\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        return;
    }
    if !((*(hdd_ctx)).driver_dump_mem).is_null() {
        __qdf_mem_free((((*(hdd_ctx)).driver_dump_mem) as *mut core::ffi::c_void));
        (*(hdd_ctx)).driver_dump_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
}

// source line 96
unsafe extern "C" fn __hdd_driver_memdump_read(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut pos: *mut i64) -> i64 {
    let mut status: i32 = 0 as i32;
    let mut qdf_status: u32 = 0 as u32;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut no_of_bytes_read: u64 = (0 as u64);
    hdd_ctx = ((memdump_get_file_data(file)) as *mut hdd_context);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Read req for size:%zu pos:%llu\0".as_ptr()) as *const u8), count, (*(pos)));
    status = __wlan_hdd_validate_context(hdd_ctx, ((b"__hdd_driver_memdump_read\0".as_ptr()) as *const u8));
    if ((status) != ((0 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    mutex_lock((((&raw mut (*(hdd_ctx)).memdump_lock)) as *mut mutex));
    if (((*(pos))) < ((0 as i64))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid start offset for memdump read\0".as_ptr()) as *const u8), ((b"__hdd_driver_memdump_read\0".as_ptr()) as *const u8));
        mutex_unlock((((&raw mut (*(hdd_ctx)).memdump_lock)) as *mut mutex));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((!((count) != 0))) || (((((((*(hdd_ctx)).driver_dump_size) as i32)) != 0) && ((((*(pos))) >= ((((*(hdd_ctx)).driver_dump_size) as i64))))))) {
        mutex_unlock((((&raw mut (*(hdd_ctx)).memdump_lock)) as *mut mutex));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"No more data to copy\0".as_ptr()) as *const u8));
        return (0 as i64);
    }
    if (((((*(pos))) == ((0 as i64)))) || ((!(!((*(hdd_ctx)).driver_dump_mem).is_null())))) {
        if (!(!((*(hdd_ctx)).driver_dump_mem).is_null())) {
            (*(hdd_ctx)).driver_dump_mem = ((__qdf_mem_malloc((((4096 as i32)) as u64), ((b"__hdd_driver_memdump_read\0".as_ptr()) as *const u8), (((129 as i32)) as u32))) as *mut u8);
            if (!(!((*(hdd_ctx)).driver_dump_mem).is_null())) {
                mutex_unlock((((&raw mut (*(hdd_ctx)).memdump_lock)) as *mut mutex));
                return ((((12 as i32)).wrapping_neg()) as i64);
            }
        }
        qdf_status = qdf_state_info_dump_all((*(hdd_ctx)).driver_dump_mem, (((4096 as i32)) as u16), (((&raw mut (*(hdd_ctx)).driver_dump_size)) as *mut u16));
        if ((qdf_status) != ((0 as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error in dump driver information, status %d\0".as_ptr()) as *const u8), ((b"__hdd_driver_memdump_read\0".as_ptr()) as *const u8), qdf_status);
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"driver_dump_size: %d\0".as_ptr()) as *const u8), (((*(hdd_ctx)).driver_dump_size) as i32));
    }
    if (((*(pos))) >= ((((*(hdd_ctx)).driver_dump_size) as i64))) {
        mutex_unlock((((&raw mut (*(hdd_ctx)).memdump_lock)) as *mut mutex));
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid POS pointer\0".as_ptr()) as *const u8), ((b"__hdd_driver_memdump_read\0".as_ptr()) as *const u8));
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if ((count) > ((((((((*(hdd_ctx)).driver_dump_size) as i64)).wrapping_sub((*(pos))))) as u64))) {
        no_of_bytes_read = (((((((*(hdd_ctx)).driver_dump_size) as i64)).wrapping_sub((*(pos))))) as u64);
    } else {
        no_of_bytes_read = count;
    }
    if (copy_to_user(((buf) as *mut core::ffi::c_void), ((((*(hdd_ctx)).driver_dump_mem).wrapping_offset(((*(pos))) as isize)) as *const core::ffi::c_void), no_of_bytes_read)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: copy to user space failed\0".as_ptr()) as *const u8), ((b"__hdd_driver_memdump_read\0".as_ptr()) as *const u8));
        mutex_unlock((((&raw mut (*(hdd_ctx)).memdump_lock)) as *mut mutex));
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (pos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((no_of_bytes_read) as i64)); *__lp = __nv; __nv };
    if (((*(pos))) >= ((((*(hdd_ctx)).driver_dump_size) as i64))) {
        hdd_driver_mem_cleanup();
    }
    mutex_unlock((((&raw mut (*(hdd_ctx)).memdump_lock)) as *mut mutex));
    return ((no_of_bytes_read) as i64);
}

// source line 195
unsafe extern "C" fn hdd_driver_memdump_read(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut pos: *mut i64) -> i64 {
    let mut driver_sync: *mut osif_driver_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_driver_sync);
    let mut err_size: i64 = ((__osif_driver_sync_op_start((((&raw mut (driver_sync))) as *mut *mut osif_driver_sync), ((b"hdd_driver_memdump_read\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __hdd_driver_memdump_read(file, buf, count, pos);
    __osif_driver_sync_op_stop(driver_sync, ((b"hdd_driver_memdump_read\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 232
unsafe extern "C" fn hdd_driver_memdump_procfs_init(mut hdd_ctx: *mut hdd_context) -> i32 {
    proc_dir_driver = proc_mkdir(((b"debugdriver\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
    if (!(!(proc_dir_driver).is_null())) {
        (0 as i32);
        return ((12 as i32)).wrapping_neg();
    }
    proc_file_driver = proc_create_data(((b"driverdump\0".as_ptr()) as *const u8), (((292 as i32)) as u16), proc_dir_driver, (((&raw const (driver_dump_fops))) as *const proc_ops), ((hdd_ctx) as *mut core::ffi::c_void));
    if (!(!(proc_file_driver).is_null())) {
        remove_proc_entry(((b"driverdump\0".as_ptr()) as *const u8), proc_dir_driver);
        (0 as i32);
        return ((12 as i32)).wrapping_neg();
    }
    (0 as i32);
    return (0 as i32);
}

// source line 265
unsafe extern "C" fn hdd_driver_memdump_procfs_remove() {
    if (!(!(proc_file_driver).is_null())) {
        return;
    }
    remove_proc_entry(((b"driverdump\0".as_ptr()) as *const u8), proc_dir_driver);
    (0 as i32);
    remove_proc_entry(((b"debugdriver\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
    (0 as i32);
}

// source line 284
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_driver_memdump_init() -> i32 {
    let mut status: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_driver_memdump_init\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(hdd_ctx)).memdump_lock)) as *mut mutex), ((b"&hdd_ctx->memdump_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    status = hdd_driver_memdump_procfs_init(hdd_ctx);
    if (status) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create proc file\0".as_ptr()) as *const u8), ((b"hdd_driver_memdump_init\0".as_ptr()) as *const u8));
        return status;
    }
    return (0 as i32);
}

// source line 311
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_driver_memdump_deinit() {
    hdd_driver_memdump_procfs_remove();
}

