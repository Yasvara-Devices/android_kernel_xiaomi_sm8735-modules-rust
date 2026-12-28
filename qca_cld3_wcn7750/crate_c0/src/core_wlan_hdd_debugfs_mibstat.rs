// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_debugfs_mibstat
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_debugfs_mibstat.c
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
    pub static mut mib_stats: mib_stats_buf = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut mibstats_lock: qdf_lock_s = unsafe { core::mem::zeroed() };
    pub static fops_mib_stats: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(wlan_hdd_read_mib_stats_debugfs);
__init.open = Some(wlan_hdd_open_mib_stats_debugfs);
__init.release = Some(wlan_hdd_release_mib_stats_debugfs);
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.llseek = Some(default_llseek);
__init } };
}
use __globals::mib_stats;
pub use __globals::mibstats_lock;
use __globals::fops_mib_stats;

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_debugfs_process_mib_stats(mut adapter: *mut hdd_adapter, mut stats: *mut stats_event) {
    let mut len: i64 = (0 as i64);
    let mut buffer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    qdf_mutex_acquire((((&raw mut (mibstats_lock))) as *mut qdf_lock_s));
    if (!(!((mib_stats).result).is_null())) {
        qdf_mutex_release((((&raw mut (mibstats_lock))) as *mut qdf_lock_s));
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MIB statistics buffer is NULL\0".as_ptr()) as *const u8), ((b"hdd_debugfs_process_mib_stats\0".as_ptr()) as *const u8));
        return;
    }
    buffer = (mib_stats).result;
    { let __old = buffer; let __nv = __old.wrapping_offset(((mib_stats).len) as isize); buffer = __nv; __nv };
    len = ((scnprintf(buffer, (((((((4096 as i32)) as i64)).wrapping_sub((mib_stats).len))) as u64), ((b"dot11RTSSuccessCount %d \ndot11RTSFailureCount %d \ndot11QosFailedCount %d \ndot11QosRetryCount %d \ndot11QosTransmittedFrameCount %d \ndot11QosMPDUsReceivedCount %d \ndot11TransmittedAMPDUCount %d \ndot11QosACKFailureCount %d\0".as_ptr()) as *const u8), ((*((*(stats)).mib_stats)).mib_mac_statistics).rts_success_cnt, ((*((*(stats)).mib_stats)).mib_mac_statistics).rts_fail_cnt, ((*((*(stats)).mib_stats)).mib_qos_counters).qos_failed_cnt, ((*((*(stats)).mib_stats)).mib_qos_counters).qos_retry_cnt, ((*((*(stats)).mib_stats)).mib_qos_counters).qos_tx_frame_cnt, ((*((*(stats)).mib_stats)).mib_qos_counters).qos_mpdu_rx_cnt, ((*((*(stats)).mib_stats)).mib_counters_group3).tx_ampdu_cnt, ((*((*(stats)).mib_stats)).mib_qos_counters).tx_qos_ack_fail_cnt_up)) as i64);
    { let __old = buffer; let __nv = __old.wrapping_offset((len) as isize); buffer = __nv; __nv };
    { let __lp = ((&raw mut (mib_stats).len)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
    qdf_mutex_release((((&raw mut (mibstats_lock))) as *mut qdf_lock_s));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 86
#[inline(always)]
unsafe extern "C" fn wlan_hdd_mibstats_free_buf() {
    qdf_mutex_acquire((((&raw mut (mibstats_lock))) as *mut qdf_lock_s));
    __qdf_mem_free((((mib_stats).result) as *mut core::ffi::c_void));
    (mib_stats).result = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (mib_stats).len = (0 as i64);
    qdf_mutex_release((((&raw mut (mibstats_lock))) as *mut qdf_lock_s));
}

// source line 95
unsafe extern "C" fn wlan_hdd_mibstats_alloc_buf() -> i32 {
    qdf_mutex_acquire((((&raw mut (mibstats_lock))) as *mut qdf_lock_s));
    if !((mib_stats).result).is_null() {
        qdf_mutex_release((((&raw mut (mibstats_lock))) as *mut qdf_lock_s));
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Buffer is already allocated\0".as_ptr()) as *const u8), ((b"wlan_hdd_mibstats_alloc_buf\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    (mib_stats).len = (0 as i64);
    (mib_stats).result = ((__qdf_mem_malloc((((4096 as i32)) as u64), ((b"wlan_hdd_mibstats_alloc_buf\0".as_ptr()) as *const u8), (((104 as i32)) as u32))) as *mut u8);
    if (!(!((mib_stats).result).is_null())) {
        qdf_mutex_release((((&raw mut (mibstats_lock))) as *mut qdf_lock_s));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mutex_release((((&raw mut (mibstats_lock))) as *mut qdf_lock_s));
    return (0 as i32);
}

// source line 124
unsafe extern "C" fn hdd_debugfs_mib_stats_update(mut buf: *mut u8, mut count: u64, mut pos: *mut i64) -> i64 {
    let mut ret_cnt: i64 = 0 as i64;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    qdf_mutex_acquire((((&raw mut (mibstats_lock))) as *mut qdf_lock_s));
    if (!(!((mib_stats).result).is_null())) {
        qdf_mutex_release((((&raw mut (mibstats_lock))) as *mut qdf_lock_s));
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Trying to read from NULL buffer\0".as_ptr()) as *const u8), ((b"hdd_debugfs_mib_stats_update\0".as_ptr()) as *const u8));
        return (0 as i64);
    }
    ret_cnt = simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, pos, (((mib_stats).result) as *const core::ffi::c_void), (((mib_stats).len) as u64));
    qdf_mutex_release((((&raw mut (mibstats_lock))) as *mut qdf_lock_s));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"mib stats read req: count: %zu, pos: %lld\0".as_ptr()) as *const u8), count, (*(pos)));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret_cnt;
}

// source line 154
unsafe extern "C" fn __wlan_hdd_release_mib_stats_debugfs(mut net_dev: *mut net_device) -> i32 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut errno: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(net_dev)).name)) as *mut u8));
    hdd_ctx = (*(adapter)).hdd_ctx;
    errno = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_release_mib_stats_debugfs\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    wlan_hdd_mibstats_free_buf();
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 183
unsafe extern "C" fn wlan_hdd_release_mib_stats_debugfs(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut net_dev: *mut net_device = (((*(file_inode(((file) as *const file)))).i_private) as *mut net_device);
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_release_mib_stats_debugfs\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_release_mib_stats_debugfs(net_dev);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_release_mib_stats_debugfs\0".as_ptr()) as *const u8));
    return errno;
}

// source line 210
unsafe extern "C" fn __wlan_hdd_read_mib_stats_debugfs(mut net_dev: *mut net_device, mut buf: *mut u8, mut count: u64, mut pos: *mut i64) -> i64 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut ret: i64 = 0 as i64;
    '__lbl_free_buf: {
        adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(net_dev)).name)) as *mut u8));
        hdd_ctx = (*(adapter)).hdd_ctx;
        ret = ((__wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_read_mib_stats_debugfs\0".as_ptr()) as *const u8))) as i64);
        if (ret) != 0 {
            break '__lbl_free_buf;
        }
        if (((*(pos))) == ((0 as i64))) {
            ret = ((wlan_hdd_get_mib_stats(adapter)) as i64);
            if (ret) != 0 {
                break '__lbl_free_buf;
            }
        }
        ret = hdd_debugfs_mib_stats_update(buf, count, pos);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"%zu characters written into debugfs\0".as_ptr()) as *const u8), ret);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
        return ret;
    } // label: free_buf
    wlan_hdd_mibstats_free_buf();
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret;
    0 as i64
}

// source line 258
unsafe extern "C" fn wlan_hdd_read_mib_stats_debugfs(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut pos: *mut i64) -> i64 {
    let mut net_dev: *mut net_device = (((*(file_inode(((file) as *const file)))).i_private) as *mut net_device);
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut err_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_read_mib_stats_debugfs\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __wlan_hdd_read_mib_stats_debugfs(net_dev, buf, count, pos);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_read_mib_stats_debugfs\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 284
unsafe extern "C" fn __wlan_hdd_open_mib_stats_debugfs(mut net_dev: *mut net_device) -> i32 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut errno: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(net_dev)).name)) as *mut u8));
    errno = __hdd_validate_adapter(adapter, ((b"__wlan_hdd_open_mib_stats_debugfs\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    errno = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_open_mib_stats_debugfs\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = wlan_hdd_mibstats_alloc_buf();
    if (errno) != 0 {
        return errno;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 318
unsafe extern "C" fn wlan_hdd_open_mib_stats_debugfs(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut net_dev: *mut net_device = (((*(inode)).i_private) as *mut net_device);
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_open_mib_stats_debugfs\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_open_mib_stats_debugfs(net_dev);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_open_mib_stats_debugfs\0".as_ptr()) as *const u8));
    return errno;
}

// source line 344
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_create_mib_stats_file(mut adapter: *mut hdd_adapter) -> i32 {
    if (!(!(debugfs_create_file_full(((b"mib_stats\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (*(adapter)).debugfs_phy, (((*(adapter)).dev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (fops_mib_stats))) as *const file_operations))).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 353
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_create_mib_stats_lock() {
    if (((0 as u32)) != (qdf_mutex_create((((&raw mut (mibstats_lock))) as *mut qdf_lock_s), ((b"wlan_hdd_create_mib_stats_lock\0".as_ptr()) as *const u8), (356 as i32)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mibstats lock init failed!\0".as_ptr()) as *const u8), ((b"wlan_hdd_create_mib_stats_lock\0".as_ptr()) as *const u8));
    }
}

// source line 360
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_destroy_mib_stats_lock() {
    qdf_mutex_destroy((((&raw mut (mibstats_lock))) as *mut qdf_lock_s));
}

