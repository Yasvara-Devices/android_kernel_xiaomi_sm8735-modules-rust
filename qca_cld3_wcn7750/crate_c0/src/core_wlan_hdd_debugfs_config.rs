// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_debugfs_config
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_debugfs_config.c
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
    pub static fops_config_debugfs: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(wlan_hdd_read_config_debugfs);
__init.open = Some(wlan_hdd_open_config_debugfs);
__init.release = Some(wlan_hdd_release_config_debugfs);
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.llseek = Some(default_llseek);
__init } };
}
use __globals::fops_config_debugfs;

// source line 55
unsafe extern "C" fn wlan_hdd_config_update(mut buf: *mut u8, mut count: u64, mut pos: *mut i64, mut ini_config: *mut ini_config_buf) -> i64 {
    let mut ret_cnt: i64 = simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, pos, (((((&raw mut (*(ini_config)).result)) as *mut u8)) as *const core::ffi::c_void), (((*(ini_config)).len) as u64));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"ini config read req: count: %zu, pos: %lld\0".as_ptr()) as *const u8), count, (*(pos)));
    return ret_cnt;
}

// source line 75
unsafe extern "C" fn wlan_hdd_config_get(mut hdd_ctx: *mut hdd_context, mut ini_config: *mut ini_config_buf) -> i32 {
    let mut status: u32 = ucfg_cfg_ini_config_print((*(hdd_ctx)).psoc, (((&raw mut (*(ini_config)).result)) as *mut u8), (((&raw mut (*(ini_config)).len)) as *mut i64), (((32768 as i32)) as i64));
    return qdf_status_to_os_return(status);
}

// source line 95
unsafe extern "C" fn __wlan_hdd_read_config_debugfs(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut pos: *mut i64) -> i64 {
    let mut ini_config: *mut ini_config_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ini_config_buf);
    let mut err_size: i64 = 0 as i64;
    ini_config = (((*(file)).private_data) as *mut ini_config_buf);
    if (!(!(ini_config).is_null())) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    err_size = wlan_hdd_config_update(buf, count, pos, ini_config);
    return err_size;
}

// source line 120
unsafe extern "C" fn wlan_hdd_read_config_debugfs(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut pos: *mut i64) -> i64 {
    let mut hdd_ctx: *mut hdd_context = (((*(file_inode(((file) as *const file)))).i_private) as *mut hdd_context);
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut err_size: i64 = ((__wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_read_config_debugfs\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = ((__osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_read_config_debugfs\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __wlan_hdd_read_config_debugfs(file, buf, count, pos);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_read_config_debugfs\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 151
unsafe extern "C" fn __wlan_hdd_open_config_debugfs(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (((*(file_inode(((file) as *const file)))).i_private) as *mut hdd_context);
    let mut ini_config: *mut ini_config_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ini_config_buf);
    let mut errno: i64 = 0 as i64;
    let mut buf: *mut core::ffi::c_void = __qdf_mem_malloc((32776u64), ((b"__wlan_hdd_open_config_debugfs\0".as_ptr()) as *const u8), (((159 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    ini_config = ((buf) as *mut ini_config_buf);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"WLAN configuration written to debug log\0".as_ptr()) as *const u8));
    ucfg_cfg_store_print((*(hdd_ctx)).psoc);
    errno = ((wlan_hdd_config_get(hdd_ctx, ini_config)) as i64);
    if (errno) != 0 {
        __qdf_mem_free(buf);
        return ((errno) as i32);
    }
    (*(file)).private_data = buf;
    return (0 as i32);
}

// source line 183
unsafe extern "C" fn wlan_hdd_open_config_debugfs(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (((*(file_inode(((file) as *const file)))).i_private) as *mut hdd_context);
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i64 = ((__wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_open_config_debugfs\0".as_ptr()) as *const u8))) as i64);
    if (errno) != 0 {
        return ((errno) as i32);
    }
    errno = ((__osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_open_config_debugfs\0".as_ptr()) as *const u8))) as i64);
    if (errno) != 0 {
        return ((errno) as i32);
    }
    errno = ((__wlan_hdd_open_config_debugfs(inode, file)) as i64);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_open_config_debugfs\0".as_ptr()) as *const u8));
    return ((errno) as i32);
}

// source line 211
unsafe extern "C" fn wlan_hdd_release_config_debugfs(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __qdf_mem_free((*(file)).private_data);
    (*(file)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_debugfs_ini_config_init(mut hdd_ctx: *mut hdd_context) -> i32 {
    if (!(!(debugfs_create_file_full(((b"ini_config\0".as_ptr()) as *const u8), (((292 as i32)) as u16), qdf_debugfs_get_root(), ((hdd_ctx) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (fops_config_debugfs))) as *const file_operations))).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 237
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_debugfs_ini_config_deinit(mut hdd_ctx: *mut hdd_context) {
}

