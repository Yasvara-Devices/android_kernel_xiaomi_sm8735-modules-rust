// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs_stats
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs_stats.c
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
    pub static mut stats_id: i32 = ((1 as i32)).wrapping_neg();
    pub static mut dev_attr_stats: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"stats\0".as_ptr()) as *const u8);
__init.attr.mode = (((288 as i32)) as u16);
__init.show = Some(hdd_sysfs_stats_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_dump_stats: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"dump_stats\0".as_ptr()) as *const u8);
__init.attr.mode = (((432 as i32)) as u16);
__init.show = Some(wlan_hdd_sysfs_dump_stats_show);
__init.store = Some(wlan_hdd_sysfs_dump_stats_store);
__init } };
    pub static mut dev_attr_clear_stats: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"clear_stats\0".as_ptr()) as *const u8);
__init.attr.mode = (((144 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(wlan_hdd_sysfs_clear_stats_store);
__init } };
}
use __globals::stats_id;
use __globals::dev_attr_stats;
use __globals::dev_attr_dump_stats;
use __globals::dev_attr_clear_stats;

// source line 38
unsafe extern "C" fn hdd_sysfs_get_stats(mut adapter: *mut hdd_adapter, mut length: *mut i64, mut buffer: *mut u8, mut buf_len: u64) {
    let mut stats: *mut hdd_tx_rx_stats = (((&raw mut ((*((*(adapter)).deflink)).hdd_stats).tx_rx_stats)) as *mut hdd_tx_rx_stats);
    let mut dp_stats: *mut dp_tx_rx_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_rx_stats);
    let mut len: u32 = (0 as u32);
    let mut total_rx_pkt: u32 = (0 as u32);
    let mut total_rx_dropped: u32 = (0 as u32);
    let mut total_rx_delv: u32 = (0 as u32);
    let mut total_rx_refused: u32 = (0 as u32);
    let mut total_tx_pkt: u32 = (0 as u32);
    let mut total_tx_dropped: u32 = (0 as u32);
    let mut total_tx_orphaned: u32 = (0 as u32);
    let mut total_tx_classified_ac: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut total_tx_dropped_ac: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut i: i32 = (0 as i32);
    let mut ac: u8 = 0 as u8;
    let mut rx_ol_con: u8 = (0 as u8);
    let mut rx_ol_low_tput: u8 = (0 as u8);
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut vdev: *mut wlan_objmgr_vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((97 as i32)) as u32), ((b"hdd_sysfs_get_stats\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return;
    }
    dp_stats = ((__qdf_mem_malloc((2488u64), ((b"hdd_sysfs_get_stats\0".as_ptr()) as *const u8), (((61 as i32)) as u32))) as *mut dp_tx_rx_stats);
    if (!(!(dp_stats).is_null())) {
        __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"hdd_sysfs_get_stats\0".as_ptr()) as *const u8));
        return;
    }
    if (ucfg_dp_get_txrx_stats(vdev, dp_stats)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get stats from DP component\0".as_ptr()) as *const u8), ((b"hdd_sysfs_get_stats\0".as_ptr()) as *const u8));
        __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"hdd_sysfs_get_stats\0".as_ptr()) as *const u8));
        __qdf_mem_free(((dp_stats) as *mut core::ffi::c_void));
        return;
    }
    __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"hdd_sysfs_get_stats\0".as_ptr()) as *const u8));
    ucfg_dp_get_disable_rx_ol_val((*(hdd_ctx)).psoc, (((&raw mut (rx_ol_con))) as *mut u8), (((&raw mut (rx_ol_low_tput))) as *mut u8));
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
            { let __old = total_rx_pkt; let __nv = __old.wrapping_add(((*((((&raw mut (*(dp_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_packets); total_rx_pkt = __nv; __nv };
            { let __old = total_rx_dropped; let __nv = __old.wrapping_add(((*((((&raw mut (*(dp_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_dropped); total_rx_dropped = __nv; __nv };
            { let __old = total_rx_delv; let __nv = __old.wrapping_add(((*((((&raw mut (*(dp_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_delivered); total_rx_delv = __nv; __nv };
            { let __old = total_rx_refused; let __nv = __old.wrapping_add(((*((((&raw mut (*(dp_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_refused); total_rx_refused = __nv; __nv };
            { let __old = total_tx_pkt; let __nv = __old.wrapping_add(((*((((&raw mut (*(dp_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).tx_called); total_tx_pkt = __nv; __nv };
            { let __old = total_tx_dropped; let __nv = __old.wrapping_add(((*((((&raw mut (*(dp_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).tx_dropped); total_tx_dropped = __nv; __nv };
            { let __old = total_tx_orphaned; let __nv = __old.wrapping_add(((*((((&raw mut (*(dp_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).tx_orphaned); total_tx_orphaned = __nv; __nv };
            {
                ac = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = ac; let __nv = (__old).wrapping_add(1); ac = __nv; __old }; }
                    if !(((((ac) as i32)) < ((4 as i32)))) { break '__kf_loop_2; }
                    { let __lp = ((((((&raw mut (total_tx_classified_ac))) as *mut u32)).wrapping_offset((ac) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_5b43dc72e974)).wrapping_offset((i) as isize))).tx_classified_ac)) as *mut u32)).wrapping_offset((ac) as isize))); *__lp = __nv; __nv };
                    { let __lp = ((((((&raw mut (total_tx_dropped_ac))) as *mut u32)).wrapping_offset((ac) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_5b43dc72e974)).wrapping_offset((i) as isize))).tx_dropped_ac)) as *mut u32)).wrapping_offset((ac) as isize))); *__lp = __nv; __nv };
                }
            }
        }
    }
    len = ((scnprintf(buffer, buf_len, ((b"\nTransmit[%lu] - called %u, dropped %u orphan %u,\n[dropped]    BK %u, BE %u, VI %u, VO %u\n[classified] BK %u, BE %u, VI %u, VO %u\n\nReceive[%lu] - packets %u, dropped %u, unsolict_arp_n_mcast_drp %u, delivered %u, refused %u\nGRO - agg %u non-agg %u flush_skip %u low_tput_flush %u disabled(conc %u low-tput %u)\n\0".as_ptr()) as *const u8), qdf_system_ticks(), total_tx_pkt, total_tx_dropped, total_tx_orphaned, (*((((&raw mut (total_tx_dropped_ac))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (total_tx_dropped_ac))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (total_tx_dropped_ac))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (total_tx_dropped_ac))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (total_tx_classified_ac))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (total_tx_classified_ac))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (total_tx_classified_ac))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (total_tx_classified_ac))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), qdf_system_ticks(), total_rx_pkt, total_rx_dropped, qdf_atomic_read((((&raw mut (*(dp_stats)).rx_usolict_arp_n_mcast_drp)) as *mut atomic_t)), total_rx_delv, total_rx_refused, (*(dp_stats)).rx_aggregated, (*(dp_stats)).rx_non_aggregated, (*(dp_stats)).rx_gro_flush_skip, (*(dp_stats)).rx_gro_low_tput_flush, ((rx_ol_con) as i32), ((rx_ol_low_tput) as i32))) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_3; }
            if ((((*((((&raw mut (*(dp_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_packets) == ((0 as u32))) {
                continue '__kf_loop_3;
            }
            { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buffer).wrapping_offset((len) as isize), ((buf_len).wrapping_sub(((len) as u64))), ((b"Rx CPU[%d]:packets %u, dropped %u, delivered %u, refused %u\n\0".as_ptr()) as *const u8), i, ((*((((&raw mut (*(dp_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_packets, ((*((((&raw mut (*(dp_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_dropped, ((*((((&raw mut (*(dp_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_delivered, ((*((((&raw mut (*(dp_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_refused)) as u32)); len = __nv; __nv };
        }
    }
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buffer).wrapping_offset((len) as isize), ((buf_len).wrapping_sub(((len) as u64))), ((b"\nTX_FLOW\nCurrent status: %s\ntx-flow timer start count %u\npause count %u, unpause count %u\0".as_ptr()) as *const u8), (if (((((*(stats)).is_txflow_paused) as i32)) == ((1 as i32))) { ((b"PAUSED\0".as_ptr()) as *mut u8) } else { ((b"UNPAUSED\0".as_ptr()) as *mut u8) }), (*(stats)).txflow_timer_cnt, (*(stats)).txflow_pause_cnt, (*(stats)).txflow_unpause_cnt)) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((cdp_stats(((__cds_get_context((((71 as i32)) as u32), ((b"hdd_sysfs_get_stats\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), (*((*(adapter)).deflink)).vdev_id, ((((buffer).wrapping_offset((len) as isize))) as *mut u8), ((((buf_len).wrapping_sub(((len) as u64)))) as u32))) as u32)); len = __nv; __nv };
    (*(length)) = ((((len).wrapping_add((((1 as i32)) as u32)))) as i64);
    __qdf_mem_free(((dp_stats) as *mut core::ffi::c_void));
}

// source line 155
unsafe extern "C" fn __hdd_sysfs_stats_show(mut net_dev: *mut net_device, mut buf: *mut u8) -> i64 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    let mut length: i64 = (0 as i64);
    if (__hdd_validate_adapter(adapter, ((b"__hdd_sysfs_stats_show\0".as_ptr()) as *const u8))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__hdd_sysfs_stats_show\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    if (!(wlan_hdd_validate_modules_state(hdd_ctx))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    hdd_sysfs_get_stats(adapter, (((&raw mut (length))) as *mut i64), buf, (4096 as u64));
    return length;
}

// source line 179
unsafe extern "C" fn hdd_sysfs_stats_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut net_dev: *mut net_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1536 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut net_device) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut err_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_sysfs_stats_show\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __hdd_sysfs_stats_show(net_dev, buf);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_sysfs_stats_show\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 202
unsafe extern "C" fn __wlan_hdd_sysfs_dump_stats_store(mut net_dev: *mut net_device, mut buf: *const u8, mut count: u64) -> i64 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut buf_local: [u8; 33] = core::mem::zeroed::<[u8; 33]>();
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut value: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    if (__hdd_validate_adapter(adapter, ((b"__wlan_hdd_sysfs_dump_stats_store\0".as_ptr()) as *const u8))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_sysfs_dump_stats_store\0".as_ptr()) as *const u8));
    if ((ret) != ((0 as i32))) {
        return ((ret) as i64);
    }
    if (!(wlan_hdd_validate_modules_state(hdd_ctx))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = hdd_sysfs_validate_and_copy_buf((((&raw mut (buf_local))) as *mut u8), (33u64), buf, count);
    if (ret) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid input\0".as_ptr()) as *const u8), ((b"__wlan_hdd_sysfs_dump_stats_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((ret) as i64);
    }
    sptr = (((&raw mut (buf_local))) as *mut u8);
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((((&raw mut (value))) as *mut i32)) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"dump_stats %d\0".as_ptr()) as *const u8), value);
    stats_id = value;
    return ((count) as i64);
}

// source line 243
unsafe extern "C" fn wlan_hdd_sysfs_dump_stats_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut net_dev: *mut net_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1536 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut net_device) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut err_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_sysfs_dump_stats_store\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __wlan_hdd_sysfs_dump_stats_store(net_dev, buf, count);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_sysfs_dump_stats_store\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 263
unsafe extern "C" fn __wlan_hdd_sysfs_dump_stats_show(mut net_dev: *mut net_device, mut buf: *mut u8) -> i64 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    if (__hdd_validate_adapter(adapter, ((b"__wlan_hdd_sysfs_dump_stats_show\0".as_ptr()) as *const u8))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_sysfs_dump_stats_show\0".as_ptr()) as *const u8));
    if ((ret) != ((0 as i32))) {
        return ((ret) as i64);
    }
    if (!(wlan_hdd_validate_modules_state(hdd_ctx))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = hdd_wlan_dump_stats(adapter, stats_id);
    return ((ret) as i64);
}

// source line 285
unsafe extern "C" fn wlan_hdd_sysfs_dump_stats_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut net_dev: *mut net_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1536 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut net_device) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut err_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_sysfs_dump_stats_show\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __wlan_hdd_sysfs_dump_stats_show(net_dev, buf);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_sysfs_dump_stats_show\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 308
unsafe extern "C" fn __wlan_hdd_sysfs_clear_stats_store(mut net_dev: *mut net_device, mut buf: *const u8, mut count: u64) -> i64 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut buf_local: [u8; 33] = core::mem::zeroed::<[u8; 33]>();
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut value: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    if (__hdd_validate_adapter(adapter, ((b"__wlan_hdd_sysfs_clear_stats_store\0".as_ptr()) as *const u8))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_sysfs_clear_stats_store\0".as_ptr()) as *const u8));
    if ((ret) != ((0 as i32))) {
        return ((ret) as i64);
    }
    if (!(wlan_hdd_validate_modules_state(hdd_ctx))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = hdd_sysfs_validate_and_copy_buf((((&raw mut (buf_local))) as *mut u8), (33u64), buf, count);
    if (ret) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid input\0".as_ptr()) as *const u8), ((b"__wlan_hdd_sysfs_clear_stats_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((ret) as i64);
    }
    sptr = (((&raw mut (buf_local))) as *mut u8);
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((((&raw mut (value))) as *mut i32)) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"clear_stats %d\0".as_ptr()) as *const u8), value);
    ret = hdd_wlan_clear_stats(adapter, value);
    if (ret) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to clear stats\0".as_ptr()) as *const u8), ((b"__wlan_hdd_sysfs_clear_stats_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((ret) as i64);
    }
    return ((count) as i64);
}

// source line 353
unsafe extern "C" fn wlan_hdd_sysfs_clear_stats_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut net_dev: *mut net_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1536 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut net_device) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut err_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_sysfs_clear_stats_store\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __wlan_hdd_sysfs_clear_stats_store(net_dev, buf, count);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_sysfs_clear_stats_store\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 375
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_stats_create(mut adapter: *mut hdd_adapter) -> i32 {
    let mut error: i32 = device_create_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_dump_stats))) as *mut device_attribute)) as *const device_attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create dump_stats sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_stats_create\0".as_ptr()) as *const u8));
    }
    error = device_create_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_clear_stats))) as *mut device_attribute)) as *const device_attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create clear_stats sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_stats_create\0".as_ptr()) as *const u8));
    }
    error = device_create_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_stats))) as *mut device_attribute)) as *const device_attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create stats sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_stats_create\0".as_ptr()) as *const u8));
    }
    return error;
}

// source line 394
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_stats_destroy(mut adapter: *mut hdd_adapter) {
    device_remove_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_dump_stats))) as *mut device_attribute)) as *const device_attribute));
    device_remove_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_clear_stats))) as *mut device_attribute)) as *const device_attribute));
    device_remove_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_stats))) as *mut device_attribute)) as *const device_attribute));
}

