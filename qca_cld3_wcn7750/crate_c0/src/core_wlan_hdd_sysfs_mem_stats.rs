// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs_mem_stats
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs_mem_stats.c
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
    pub static mut mem_stats_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"wlan_mem_stats\0".as_ptr()) as *const u8);
__init.attr.mode = (((288 as i32)) as u16);
__init.show = Some(hdd_wlan_mem_stats_show);
__init.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>::None);
__init } };
    pub static mut mem_dp_stats_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"wlan_dp_mem_stats\0".as_ptr()) as *const u8);
__init.attr.mode = (((288 as i32)) as u16);
__init.show = Some(hdd_wlan_dp_mem_stats_show);
__init.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>::None);
__init } };
}
use __globals::mem_stats_attribute;
use __globals::mem_dp_stats_attribute;

// source line 32
unsafe extern "C" fn __hdd_wlan_mem_stats_show(mut buf: *mut u8) -> i64 {
    return ((scnprintf(buf, (4096 as u64), ((b"DMA = %d HEAP = %d SKB = %d SKB_MAX = %d\n\0".as_ptr()) as *const u8), qdf_dma_mem_stats_read(), qdf_heap_mem_stats_read(), qdf_skb_total_mem_stats_read(), qdf_skb_max_mem_stats_read())) as i64);
}

// source line 42
unsafe extern "C" fn __hdd_wlan_dp_mem_stats_show(mut buf: *mut u8) -> i64 {
    let mut len: i32 = (0 as i32);
    { let __old = len; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((len) as isize), (4096 as u64), ((b"TX_NBUF_MEM = %d MAX_TX_NBUF_MEM = %d RX_NBUF_MEM = %d MAX_RX_NBUF_MEM = %d TX_NBUF_CNT = %d MAX_TX_NBUF_CNT = %d RX_NBUF_CNT = %d MAX_RX_NBUF_CNT = %d PENDING_TX_DESCS = %d MAX_PENDING_TX_DESCS = %d\n\0".as_ptr()) as *const u8), qdf_dp_tx_skb_mem_stats_read(), qdf_dp_tx_skb_max_mem_stats_read(), qdf_dp_rx_skb_mem_stats_read(), qdf_dp_rx_skb_max_mem_stats_read(), qdf_mem_dp_tx_skb_cnt_read(), qdf_mem_dp_tx_skb_max_cnt_read(), qdf_mem_dp_rx_skb_cnt_read(), qdf_mem_dp_rx_skb_max_cnt_read(), qdf_mem_tx_desc_cnt_read(), qdf_mem_tx_desc_max_read())); len = __nv; __nv };
    return ((len) as i64);
}

// source line 65
unsafe extern "C" fn hdd_wlan_mem_stats_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_wlan_mem_stats_show\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut length: i64 = 0 as i64;
    let mut errno: i32 = __wlan_hdd_validate_context(hdd_ctx, ((b"hdd_wlan_mem_stats_show\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return ((errno) as i64);
    }
    errno = __osif_psoc_sync_op_start((*(hdd_ctx)).parent_dev, (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"hdd_wlan_mem_stats_show\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return ((errno) as i64);
    }
    length = __hdd_wlan_mem_stats_show(buf);
    if !(psoc_sync).is_null() {
        __osif_psoc_sync_op_stop(psoc_sync, ((b"hdd_wlan_mem_stats_show\0".as_ptr()) as *const u8));
    }
    return length;
}

// source line 89
unsafe extern "C" fn hdd_wlan_dp_mem_stats_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_wlan_dp_mem_stats_show\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut length: i64 = 0 as i64;
    let mut errno: i32 = __wlan_hdd_validate_context(hdd_ctx, ((b"hdd_wlan_dp_mem_stats_show\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return ((errno) as i64);
    }
    errno = __osif_psoc_sync_op_start((*(hdd_ctx)).parent_dev, (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"hdd_wlan_dp_mem_stats_show\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return ((errno) as i64);
    }
    length = __hdd_wlan_dp_mem_stats_show(buf);
    if !(psoc_sync).is_null() {
        __osif_psoc_sync_op_stop(psoc_sync, ((b"hdd_wlan_dp_mem_stats_show\0".as_ptr()) as *const u8));
    }
    return length;
}

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_mem_stats_create(mut wlan_kobject: *mut kobject) -> i32 {
    let mut error: i32 = 0 as i32;
    if (!(!(wlan_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not get wlan kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_mem_stats_create\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    error = sysfs_create_file(wlan_kobject, (((((&raw mut (mem_stats_attribute).attr)) as *mut attribute)) as *const attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create sysfs file wlan_mem_stats\0".as_ptr()) as *const u8), ((b"hdd_sysfs_mem_stats_create\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    error = sysfs_create_file(wlan_kobject, (((((&raw mut (mem_dp_stats_attribute).attr)) as *mut attribute)) as *const attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create sysfs file wlan_dp_mem_stats\0".as_ptr()) as *const u8), ((b"hdd_sysfs_mem_stats_create\0".as_ptr()) as *const u8));
        sysfs_remove_file(wlan_kobject, (((((&raw mut (mem_stats_attribute).attr)) as *mut attribute)) as *const attribute));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mem_stats_init();
    return error;
}

// source line 144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_mem_stats_destroy(mut wlan_kobject: *mut kobject) {
    if (!(!(wlan_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not get wlan kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_mem_stats_destroy\0".as_ptr()) as *const u8));
        return;
    }
    sysfs_remove_file(wlan_kobject, (((((&raw mut (mem_dp_stats_attribute).attr)) as *mut attribute)) as *const attribute));
    sysfs_remove_file(wlan_kobject, (((((&raw mut (mem_stats_attribute).attr)) as *mut attribute)) as *const attribute));
}

