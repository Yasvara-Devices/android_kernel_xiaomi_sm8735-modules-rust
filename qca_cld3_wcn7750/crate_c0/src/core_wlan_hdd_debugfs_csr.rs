// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_debugfs_csr
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_debugfs_csr.c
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
    pub static fops_csr_debugfs: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(wlan_hdd_read_debugfs_csr);
__init.open = Some(wlan_hdd_open_debugfs_csr);
__init.release = Some(wlan_hdd_release_debugfs_csr);
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.llseek = Some(default_llseek);
__init } };
}
use __globals::fops_csr_debugfs;

// source line 37
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_current_time_info_debugfs(mut buf: *mut u8, mut buf_avail_len: i64) -> i64 {
    let mut length: i64 = 0 as i64;
    let mut time_buffer: [u8; 24] = core::mem::zeroed::<[u8; 24]>();
    let mut ret_val: i32 = 0 as i32;
    qdf_get_time_of_the_day_in_hr_min_sec_usec((((&raw mut (time_buffer))) as *mut u8), (((24u64)) as i32));
    ret_val = scnprintf(buf, ((buf_avail_len) as u64), ((b"\nTime at which this file generated = %s\n\0".as_ptr()) as *const u8), (((&raw mut (time_buffer))) as *mut u8));
    if ((ret_val) < ((0 as i32))) {
        return (0 as i64);
    }
    length = ((ret_val) as i64);
    return length;
}

// source line 67
unsafe extern "C" fn wlan_hdd_debugfs_update_csr(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter, mut id: u32, mut buf: *mut u8, mut buf_avail_len: i64) -> i64 {
    let mut len: i64 = (0 as i64);
    match ((id) as i128) {
        0 => '__kf_sw_1: {
            len = wlan_hdd_debugfs_update_roam_stats(hdd_ctx, adapter, buf, buf_avail_len);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            len = wlan_hdd_debugfs_update_filters_info(hdd_ctx, adapter, buf, buf_avail_len);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to fetch stats, unknown stats type\0".as_ptr()) as *const u8), ((b"wlan_hdd_debugfs_update_csr\0".as_ptr()) as *const u8));
        },
    }
    return len;
}

// source line 103
unsafe extern "C" fn __wlan_hdd_read_debugfs_csr(mut info: *mut wlan_hdd_debugfs_buffer_info, mut buf: *mut u8, mut count: u64, mut pos: *mut i64) -> i64 {
    let mut adapter: *mut hdd_adapter = (*(info)).adapter;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    let mut length: i64 = 0 as i64;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (((*(adapter)).magic) != ((((if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) { (1464615246 as i32) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32)) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32)))) } else { (((((((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32))) }) }) })) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid adapter or adapter has invalid magic\0".as_ptr()) as *const u8), ((b"__wlan_hdd_read_debugfs_csr\0".as_ptr()) as *const u8));
        return (0 as i64);
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_read_debugfs_csr\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return (0 as i64);
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Interface is not enabled\0".as_ptr()) as *const u8), ((b"__wlan_hdd_read_debugfs_csr\0".as_ptr()) as *const u8));
        return (0 as i64);
    }
    if (((*(pos))) == ((0 as i64))) {
        (*(info)).length = wlan_hdd_debugfs_update_csr(hdd_ctx, adapter, (*(info)).id, (*(info)).data, (*(info)).max_buf_len);
    }
    length = simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, pos, (((*(info)).data) as *const core::ffi::c_void), (((*(info)).length) as u64));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"length written = %zu, count: %zu, pos: %lld\0".as_ptr()) as *const u8), length, count, (*(pos)));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return length;
}

// source line 154
unsafe extern "C" fn wlan_hdd_read_debugfs_csr(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut pos: *mut i64) -> i64 {
    let mut info: *mut wlan_hdd_debugfs_buffer_info = (((*(file)).private_data) as *mut wlan_hdd_debugfs_buffer_info);
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut err_size: i64 = ((__osif_vdev_sync_op_start((*((*(info)).adapter)).dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_read_debugfs_csr\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __wlan_hdd_read_debugfs_csr(info, buf, count, pos);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_read_debugfs_csr\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 180
unsafe extern "C" fn __wlan_hdd_open_debugfs_csr(mut adapter: *mut hdd_adapter, mut csr: *mut hdd_debugfs_file_info, mut file: *mut file) -> i32 {
    let mut info: *mut wlan_hdd_debugfs_buffer_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_debugfs_buffer_info);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (((*(adapter)).magic) != ((((if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) { (1464615246 as i32) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32)) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32)))) } else { (((((((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32))) }) }) })) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid adapter or adapter has invalid magic\0".as_ptr()) as *const u8), ((b"__wlan_hdd_open_debugfs_csr\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_open_debugfs_csr\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Interface is not enabled\0".as_ptr()) as *const u8), ((b"__wlan_hdd_open_debugfs_csr\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    info = ((__qdf_mem_malloc((40u64), ((b"__wlan_hdd_open_debugfs_csr\0".as_ptr()) as *const u8), (((205 as i32)) as u32))) as *mut wlan_hdd_debugfs_buffer_info);
    if (!(!(info).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(info)).data = ((__qdf_mem_malloc((((*(csr)).buf_max_size) as u64), ((b"__wlan_hdd_open_debugfs_csr\0".as_ptr()) as *const u8), (((209 as i32)) as u32))) as *mut u8);
    if (!(!((*(info)).data).is_null())) {
        __qdf_mem_free(((info) as *mut core::ffi::c_void));
        return ((12 as i32)).wrapping_neg();
    }
    (*(info)).length = (0 as i64);
    (*(info)).max_buf_len = (*(csr)).buf_max_size;
    (*(info)).id = (*(csr)).id;
    (*(info)).adapter = adapter;
    (*(file)).private_data = ((info) as *mut core::ffi::c_void);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 233
unsafe extern "C" fn wlan_hdd_open_debugfs_csr(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut csr: *mut hdd_debugfs_file_info = (((*(inode)).i_private) as *mut hdd_debugfs_file_info);
    let mut adapter: *mut hdd_adapter = { {
}
(((((((csr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((52688 as u64)).wrapping_add((((((*(csr)).id) as u64)).wrapping_mul((48 as u64)))))) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdd_adapter) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start((*(adapter)).dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_open_debugfs_csr\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    hdd_debugfs_thread_increment();
    errno = __wlan_hdd_open_debugfs_csr(adapter, csr, file);
    if (errno) != 0 {
        hdd_debugfs_thread_decrement();
    }
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_open_debugfs_csr\0".as_ptr()) as *const u8));
    return errno;
}

// source line 263
unsafe extern "C" fn __wlan_hdd_release_debugfs_csr(mut file: *mut file) -> i32 {
    let mut info: *mut wlan_hdd_debugfs_buffer_info = (((*(file)).private_data) as *mut wlan_hdd_debugfs_buffer_info);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    (*(file)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    __qdf_mem_free((((*(info)).data) as *mut core::ffi::c_void));
    __qdf_mem_free(((info) as *mut core::ffi::c_void));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 286
unsafe extern "C" fn wlan_hdd_release_debugfs_csr(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut info: *mut wlan_hdd_debugfs_buffer_info = (((*(file)).private_data) as *mut wlan_hdd_debugfs_buffer_info);
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start((*((*(info)).adapter)).dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_release_debugfs_csr\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_release_debugfs_csr(file);
    hdd_debugfs_thread_decrement();
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_release_debugfs_csr\0".as_ptr()) as *const u8));
    return errno;
}

// source line 312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_debugfs_csr_init(mut adapter: *mut hdd_adapter) {
    let mut csr: *mut hdd_debugfs_file_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_debugfs_file_info);
    let mut max_len: u32 = (((24 as i32)) as u32);
    csr = (((((((&raw mut (*(adapter)).csr_file)) as *mut hdd_debugfs_file_info)).wrapping_offset(((1 as i32)) as isize))) as *mut hdd_debugfs_file_info);
    if (!(!((*(csr)).entry).is_null())) {
        sized_strscpy((((&raw mut (*(csr)).name)) as *mut u8), ((b"offload_info\0".as_ptr()) as *const u8), ((max_len) as u64));
        (*(csr)).id = (((1 as i32)) as u32);
        (*(csr)).buf_max_size = (((4096 as i32)) as i64);
        (*(csr)).entry = debugfs_create_file_full((((((&raw mut (*(csr)).name)) as *mut u8)) as *const u8), (((292 as i32)) as u16), (*(adapter)).debugfs_phy, ((csr) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (fops_csr_debugfs))) as *const file_operations));
        if (!(!((*(csr)).entry).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create generic_info debugfs file\0".as_ptr()) as *const u8), ((b"wlan_hdd_debugfs_csr_init\0".as_ptr()) as *const u8));
        }
    }
    csr = (((((((&raw mut (*(adapter)).csr_file)) as *mut hdd_debugfs_file_info)).wrapping_offset(((0 as i32)) as isize))) as *mut hdd_debugfs_file_info);
    if (!(!((*(csr)).entry).is_null())) {
        sized_strscpy((((&raw mut (*(csr)).name)) as *mut u8), ((b"roam_stats\0".as_ptr()) as *const u8), ((max_len) as u64));
        (*(csr)).id = (0 as u32);
        (*(csr)).buf_max_size = (((4096 as i32)) as i64);
        (*(csr)).entry = debugfs_create_file_full((((((&raw mut (*(csr)).name)) as *mut u8)) as *const u8), (((292 as i32)) as u16), (*(adapter)).debugfs_phy, ((csr) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (fops_csr_debugfs))) as *const file_operations));
        if (!(!((*(csr)).entry).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create generic_info debugfs file\0".as_ptr()) as *const u8), ((b"wlan_hdd_debugfs_csr_init\0".as_ptr()) as *const u8));
        }
    }
}

// source line 347
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_debugfs_csr_deinit(mut adapter: *mut hdd_adapter) {
    let mut i: u32 = 0 as u32;
    let mut entry: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            entry = ((*((((&raw mut (*(adapter)).csr_file)) as *mut hdd_debugfs_file_info)).wrapping_offset((i) as isize))).entry;
            if (!(!(entry).is_null())) {
                continue '__kf_loop_1;
            }
            ((*((((&raw mut (*(adapter)).csr_file)) as *mut hdd_debugfs_file_info)).wrapping_offset((i) as isize))).entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
            debugfs_remove(entry);
            entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        }
    }
}

