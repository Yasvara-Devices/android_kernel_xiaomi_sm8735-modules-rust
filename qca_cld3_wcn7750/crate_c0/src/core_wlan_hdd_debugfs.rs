// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_debugfs
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_debugfs.c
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
    pub static mut hdd_periodic_pattern_map: [bool; 6] = [false; 6];
    pub static mut debugfs_thread_count: atomic_t = unsafe { core::mem::zeroed() };
    pub static fops_wowpattern: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.write = Some(wcnss_wowpattern_write);
__init.open = Some(wcnss_debugfs_open);
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.llseek = Some(default_llseek);
__init } };
    pub static fops_patterngen: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.write = Some(wcnss_patterngen_write);
__init.open = Some(wcnss_debugfs_open);
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.llseek = Some(default_llseek);
__init } };
}
use __globals::hdd_periodic_pattern_map;
use __globals::debugfs_thread_count;
use __globals::fops_wowpattern;
use __globals::fops_patterngen;

// source line 51
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_debugfs_thread_increment() {
    qdf_atomic_inc((((&raw mut (debugfs_thread_count))) as *mut atomic_t));
}

// source line 56
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_debugfs_thread_decrement() {
    qdf_atomic_dec((((&raw mut (debugfs_thread_count))) as *mut atomic_t));
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_return_debugfs_threads_count() -> i32 {
    return qdf_atomic_read((((&raw mut (debugfs_thread_count))) as *mut atomic_t));
}

// source line 66
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_wait_for_debugfs_threads_completion() -> bool {
    let mut count: i32 = (20 as i32);
    let mut r: i32 = 0 as i32;
    '__kf_loop_1: while (count) != 0 {
        r = hdd_return_debugfs_threads_count();
        if (!((r) != 0)) {
            break '__kf_loop_1;
        }
        if ({ let __old = count; let __nv = (__old).wrapping_sub(1); count = __nv; __nv }) != 0 {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Waiting for %d debugfs threads to exit\0".as_ptr()) as *const u8), r);
            qdf_sleep((((100 as i32)) as u32));
        }
    }
    if (!((count) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Timed-out waiting for debugfs threads\0".as_ptr()) as *const u8), ((b"hdd_wait_for_debugfs_threads_completion\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 100
unsafe extern "C" fn __wcnss_wowpattern_write(mut net_dev: *mut net_device, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut cmd: [u8; 513] = core::mem::zeroed::<[u8; 513]>();
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pattern_idx: u8 = (0 as u8);
    let mut pattern_offset: u8 = (0 as u8);
    let mut pattern_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pattern_mask: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (((*(adapter)).magic) != ((((if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) { (1464615246 as i32) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32)) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32)))) } else { (((((((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32))) }) }) })) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid adapter or adapter has invalid magic\0".as_ptr()) as *const u8), ((b"__wcnss_wowpattern_write\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wcnss_wowpattern_write\0".as_ptr()) as *const u8));
    if (((0 as i32)) != (ret)) {
        return ((ret) as i64);
    }
    if (!(wlan_hdd_validate_modules_state(hdd_ctx))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (!(sme_is_feature_supported_by_fw((((22 as i32)) as u32)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wake-on-Wireless feature is not supported in firmware!\0".as_ptr()) as *const u8), ((b"__wcnss_wowpattern_write\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((count) > ((((512 as i32)) as u64))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command length is larger than %d bytes\0".as_ptr()) as *const u8), ((b"__wcnss_wowpattern_write\0".as_ptr()) as *const u8), (512 as i32));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (copy_from_user((((((&raw mut (cmd))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset((count) as isize)) = (0 as u8);
    sptr = (((&raw mut (cmd))) as *mut u8);
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou8(((token) as *const u8), (0 as u32), (((&raw mut (pattern_idx))) as *mut u8))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        hdd_del_wowl_ptrn_debugfs(adapter, pattern_idx);
        return ((count) as i64);
    }
    if (kstrtou8(((token) as *const u8), (0 as u32), (((&raw mut (pattern_offset))) as *mut u8))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    pattern_buf = token;
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    pattern_mask = token;
    (*(pattern_mask).wrapping_offset((((strlen(((pattern_mask) as *const u8))).wrapping_sub((((1 as i32)) as u64)))) as isize)) = (0 as u8);
    hdd_add_wowl_ptrn_debugfs(adapter, pattern_idx, pattern_offset, pattern_buf, pattern_mask);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ((count) as i64);
}

// source line 197
unsafe extern "C" fn wcnss_wowpattern_write(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut net_dev: *mut net_device = (((*(file_inode(((file) as *const file)))).i_private) as *mut net_device);
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut err_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wcnss_wowpattern_write\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __wcnss_wowpattern_write(net_dev, buf, count, ppos);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wcnss_wowpattern_write\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 225
unsafe extern "C" fn __wcnss_patterngen_write(mut net_dev: *mut net_device, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut addPeriodicTxPtrnParams: *mut sSirAddPeriodicTxPtrn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirAddPeriodicTxPtrn);
    let mut delPeriodicTxPtrnParams: *mut sSirDelPeriodicTxPtrn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirDelPeriodicTxPtrn);
    let mut cmd: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pattern_idx: u8 = 0 as u8;
    let mut pattern_duration: u8 = 0 as u8;
    let mut pattern_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pattern_len: u16 = 0 as u16;
    let mut i: u16 = 0 as u16;
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    '__lbl_failure: {
        adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
        pattern_idx = (0 as u8);
        pattern_duration = (0 as u8);
        pattern_len = (0 as u16);
        i = (0 as u16);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        if (((*(adapter)).magic) != ((((if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) { (1464615246 as i32) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32)) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32)))) } else { (((((((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32))) }) }) })) as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid adapter or adapter has invalid magic\0".as_ptr()) as *const u8), ((b"__wcnss_patterngen_write\0".as_ptr()) as *const u8));
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        hdd_ctx = (*(adapter)).hdd_ctx;
        ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wcnss_patterngen_write\0".as_ptr()) as *const u8));
        if (((0 as i32)) != (ret)) {
            return ((ret) as i64);
        }
        if (!(wlan_hdd_validate_modules_state(hdd_ctx))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (!(sme_is_feature_supported_by_fw((((28 as i32)) as u32)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Periodic Tx Pattern Offload feature is not supported in firmware!\0".as_ptr()) as *const u8), ((b"__wcnss_patterngen_write\0".as_ptr()) as *const u8));
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if ((count) <= ((((4096 as i32)) as u64))) {
            cmd = ((__qdf_mem_malloc(((count).wrapping_add((((1 as i32)) as u64))), ((b"__wcnss_patterngen_write\0".as_ptr()) as *const u8), (((265 as i32)) as u32))) as *mut u8);
        } else {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command length is larger than %d bytes\0".as_ptr()) as *const u8), ((b"__wcnss_patterngen_write\0".as_ptr()) as *const u8), (4096 as i32));
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (!(!(cmd).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Memory allocation for cmd failed!\0".as_ptr()) as *const u8), ((b"__wcnss_patterngen_write\0".as_ptr()) as *const u8));
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        if (copy_from_user(((cmd) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            __qdf_mem_free(((cmd) as *mut core::ffi::c_void));
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
        (*(cmd).wrapping_offset((count) as isize)) = (0 as u8);
        sptr = cmd;
        token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(token).is_null())) {
            break '__lbl_failure;
        }
        if (kstrtou8(((token) as *const u8), (0 as u32), (((&raw mut (pattern_idx))) as *mut u8))) != 0 {
            break '__lbl_failure;
        }
        if ((((pattern_idx) as i32)) > ((5 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pattern index: %d is not in the range (0 ~ %d)\0".as_ptr()) as *const u8), ((b"__wcnss_patterngen_write\0".as_ptr()) as *const u8), ((pattern_idx) as i32), (5 as i32));
            break '__lbl_failure;
        }
        token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(token).is_null())) {
            break '__lbl_failure;
        }
        if (kstrtou8(((token) as *const u8), (0 as u32), (((&raw mut (pattern_duration))) as *mut u8))) != 0 {
            break '__lbl_failure;
        }
        if (!((pattern_duration) != 0)) {
            if (!((*((((&raw mut (hdd_periodic_pattern_map))) as *mut bool)).wrapping_offset((pattern_idx) as isize)))) {
                __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"WoW pattern %d is not in the table.\0".as_ptr()) as *const u8), ((pattern_idx) as i32));
                __qdf_mem_free(((cmd) as *mut core::ffi::c_void));
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            delPeriodicTxPtrnParams = ((__qdf_mem_malloc((7u64), ((b"__wcnss_patterngen_write\0".as_ptr()) as *const u8), (((317 as i32)) as u32))) as *mut sSirDelPeriodicTxPtrn);
            if (!(!(delPeriodicTxPtrnParams).is_null())) {
                __qdf_mem_free(((cmd) as *mut core::ffi::c_void));
                return ((((12 as i32)).wrapping_neg()) as i64);
            }
            (*(delPeriodicTxPtrnParams)).ucPtrnId = pattern_idx;
            qdf_copy_macaddr((((&raw mut (*(delPeriodicTxPtrnParams)).mac_address)) as *mut qdf_mac_addr), (((((&raw mut (*(adapter)).mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            status = sme_del_periodic_tx_ptrn((*(hdd_ctx)).mac_handle, delPeriodicTxPtrnParams);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sme_del_periodic_tx_ptrn() failed!\0".as_ptr()) as *const u8), ((b"__wcnss_patterngen_write\0".as_ptr()) as *const u8));
                __qdf_mem_free(((delPeriodicTxPtrnParams) as *mut core::ffi::c_void));
                break '__lbl_failure;
            }
            (*((((&raw mut (hdd_periodic_pattern_map))) as *mut bool)).wrapping_offset((pattern_idx) as isize)) = ((0 as i32)) != 0;
            __qdf_mem_free(((cmd) as *mut core::ffi::c_void));
            __qdf_mem_free(((delPeriodicTxPtrnParams) as *mut core::ffi::c_void));
            return ((count) as i64);
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"device mode %d\0".as_ptr()) as *const u8), (*(adapter)).device_mode);
        if (((((0 as u32)) == ((*(adapter)).device_mode))) && ((!(hdd_cm_is_vdev_associated((*(adapter)).deflink))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not in Connected state!\0".as_ptr()) as *const u8), ((b"__wcnss_patterngen_write\0".as_ptr()) as *const u8));
            break '__lbl_failure;
        }
        token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(token).is_null())) {
            break '__lbl_failure;
        }
        pattern_buf = token;
        (*(pattern_buf).wrapping_offset((((strlen(((pattern_buf) as *const u8))).wrapping_sub((((1 as i32)) as u64)))) as isize)) = (0 as u8);
        pattern_len = ((strlen(((pattern_buf) as *const u8))) as u16);
        if ({ let __a: i32 = ((pattern_len) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Malformed pattern!\0".as_ptr()) as *const u8), ((b"__wcnss_patterngen_write\0".as_ptr()) as *const u8));
            break '__lbl_failure;
        } else {
            { let __old = pattern_len; let __nv = ((((__old) as i32) >> (((1 as i32)) as u32)) as u16); pattern_len = __nv; __nv };
        }
        if ((((((pattern_len) as i32)) < ((14 as i32)))) || (((((pattern_len) as i32)) > ((1536 as i32))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not an 802.3 frame!\0".as_ptr()) as *const u8), ((b"__wcnss_patterngen_write\0".as_ptr()) as *const u8));
            break '__lbl_failure;
        }
        addPeriodicTxPtrnParams = ((__qdf_mem_malloc((1552u64), ((b"__wcnss_patterngen_write\0".as_ptr()) as *const u8), (((379 as i32)) as u32))) as *mut sSirAddPeriodicTxPtrn);
        if (!(!(addPeriodicTxPtrnParams).is_null())) {
            __qdf_mem_free(((cmd) as *mut core::ffi::c_void));
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        (*(addPeriodicTxPtrnParams)).ucPtrnId = pattern_idx;
        (*(addPeriodicTxPtrnParams)).usPtrnIntervalMs = ((((((pattern_duration) as i32)).wrapping_mul((500 as i32)))) as u32);
        (*(addPeriodicTxPtrnParams)).ucPtrnSize = pattern_len;
        qdf_copy_macaddr((((&raw mut (*(addPeriodicTxPtrnParams)).mac_address)) as *mut qdf_mac_addr), (((((&raw mut (*(adapter)).mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        {
            i = (0 as u16);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((*(addPeriodicTxPtrnParams)).ucPtrnSize) as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (*(addPeriodicTxPtrnParams)).ucPattern)) as *mut u8)).wrapping_offset((i) as isize)) = ((((((hex_to_bin((*(pattern_buf).wrapping_offset(((0 as i32)) as isize)))) << (((4 as i32)) as u32))).wrapping_add(hex_to_bin((*(pattern_buf).wrapping_offset(((1 as i32)) as isize)))))) as u8);
                { let __old = pattern_buf; let __nv = __old.wrapping_offset(((2 as i32)) as isize); pattern_buf = __nv; __nv };
            }
        }
        status = sme_add_periodic_tx_ptrn((*(hdd_ctx)).mac_handle, addPeriodicTxPtrnParams);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sme_add_periodic_tx_ptrn() failed!\0".as_ptr()) as *const u8), ((b"__wcnss_patterngen_write\0".as_ptr()) as *const u8));
            __qdf_mem_free(((addPeriodicTxPtrnParams) as *mut core::ffi::c_void));
            break '__lbl_failure;
        }
        if (!((*((((&raw mut (hdd_periodic_pattern_map))) as *mut bool)).wrapping_offset((pattern_idx) as isize)))) {
            (*((((&raw mut (hdd_periodic_pattern_map))) as *mut bool)).wrapping_offset((pattern_idx) as isize)) = ((1 as i32)) != 0;
        }
        __qdf_mem_free(((cmd) as *mut core::ffi::c_void));
        __qdf_mem_free(((addPeriodicTxPtrnParams) as *mut core::ffi::c_void));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
        return ((count) as i64);
    } // label: failure
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input. Input format is: ptrn_idx duration pattern\0".as_ptr()) as *const u8), ((b"__wcnss_patterngen_write\0".as_ptr()) as *const u8));
    __qdf_mem_free(((cmd) as *mut core::ffi::c_void));
    return ((((22 as i32)).wrapping_neg()) as i64);
    0 as i64
}

// source line 434
unsafe extern "C" fn wcnss_patterngen_write(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut net_dev: *mut net_device = (((*(file_inode(((file) as *const file)))).i_private) as *mut net_device);
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut err_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wcnss_patterngen_write\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __wcnss_patterngen_write(net_dev, buf, count, ppos);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wcnss_patterngen_write\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 459
unsafe extern "C" fn __wcnss_debugfs_open(mut net_dev: *mut net_device) -> i32 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut errno: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (((*(adapter)).magic) != ((((if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) { (1464615246 as i32) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32)) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32)))) } else { (((((((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32))) }) }) })) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid adapter or adapter has invalid magic\0".as_ptr()) as *const u8), ((b"__wcnss_debugfs_open\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    errno = __wlan_hdd_validate_context(hdd_ctx, ((b"__wcnss_debugfs_open\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return errno;
}

// source line 487
unsafe extern "C" fn wcnss_debugfs_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut net_dev: *mut net_device = (((*(inode)).i_private) as *mut net_device);
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wcnss_debugfs_open\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wcnss_debugfs_open(net_dev);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wcnss_debugfs_open\0".as_ptr()) as *const u8));
    return errno;
}

// source line 530
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_debugfs_init(mut adapter: *mut hdd_adapter) -> u32 {
    let mut net_dev: *mut net_device = (*(adapter)).dev;
    (*(adapter)).debugfs_phy = debugfs_create_dir((((((&raw mut (*(net_dev)).name)) as *mut u8)) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
    if (!(!((*(adapter)).debugfs_phy).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: debugfs: create folder %s fail\0".as_ptr()) as *const u8), ((b"hdd_debugfs_init\0".as_ptr()) as *const u8), (((&raw mut (*(net_dev)).name)) as *mut u8));
        return (((16 as i32)) as u32);
    }
    if (!(!(debugfs_create_file_full(((b"wow_pattern\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(adapter)).debugfs_phy, ((net_dev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (fops_wowpattern))) as *const file_operations))).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (!(!(debugfs_create_file_full(((b"pattern_gen\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(adapter)).debugfs_phy, ((net_dev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (fops_patterngen))) as *const file_operations))).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (wlan_hdd_create_mib_stats_file(adapter)) != 0 {
        return (((16 as i32)) as u32);
    }
    if (wlan_hdd_create_ll_stats_file(adapter)) != 0 {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 568
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_debugfs_exit(mut adapter: *mut hdd_adapter) {
    debugfs_remove((*(adapter)).debugfs_phy);
}

