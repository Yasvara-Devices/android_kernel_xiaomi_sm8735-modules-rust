// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs_txrx_stats
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs_txrx_stats.c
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
    pub static mut dev_attr_txrx_stats: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"txrx_stats\0".as_ptr()) as *const u8);
__init.attr.mode = (((144 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(hdd_sysfs_txrx_stats_store);
__init } };
}
use __globals::dev_attr_txrx_stats;

// source line 34
unsafe extern "C" fn __hdd_sysfs_txrx_stats_store(mut net_dev: *mut net_device, mut buf: *const u8, mut count: u64) -> i64 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
    let mut buf_local: [u8; 33] = core::mem::zeroed::<[u8; 33]>();
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"__hdd_sysfs_txrx_stats_store\0".as_ptr()) as *const u8));
    let mut mac_addr: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (0 as u8);
__init.bytes[1] = (0 as u8);
__init.bytes[2] = (0 as u8);
__init.bytes[3] = (0 as u8);
__init.bytes[4] = (0 as u8);
__init.bytes[5] = (0 as u8);
__init };
    let mut req: cdp_txrx_stats_req = { let mut __init: cdp_txrx_stats_req = core::mem::zeroed();
__init.stats = (0 as u32);
__init };
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut val1: u32 = 0 as u32;
    let mut val2: u8 = 0 as u8;
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    if (__hdd_validate_adapter(adapter, ((b"__hdd_sysfs_txrx_stats_store\0".as_ptr()) as *const u8))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__hdd_sysfs_txrx_stats_store\0".as_ptr()) as *const u8));
    if ((ret) != ((0 as i32))) {
        return ((ret) as i64);
    }
    sta_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).station)) as *mut hdd_station_ctx);
    if (!(wlan_hdd_validate_modules_state(hdd_ctx))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = hdd_sysfs_validate_and_copy_buf((((&raw mut (buf_local))) as *mut u8), (33u64), buf, count);
    if (ret) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid input\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_txrx_stats_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((ret) as i64);
    }
    sptr = (((&raw mut (buf_local))) as *mut u8);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"txrx_stats: count %zu buf_local:(%s) net_devname %s\0".as_ptr()) as *const u8), count, (((&raw mut (buf_local))) as *mut u8), (((&raw mut (*(net_dev)).name)) as *mut u8));
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (val1))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou8(((token) as *const u8), (0 as u32), (((&raw mut (val2))) as *mut u8))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (req).stats = val1;
    (req).mac_id = val2;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"WE_SET_TXRX_STATS stats cmd: %d mac_id: %d\0".as_ptr()) as *const u8), (req).stats, (((req).mac_id) as i32));
    if core::hint::unlikely((!(!(soc).is_null()))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((((val1) == ((((28 as i32)) as u32)))) || (((val1) == ((((11 as i32)) as u32))))) {
        token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
        if !(token).is_null() {
            status = qdf_mac_parse(((token) as *const u8), (((&raw mut (mac_addr))) as *mut qdf_mac_addr));
            if (((0 as u32)) != (status)) {
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            (req).peer_addr = (((((&raw mut (mac_addr))) as *mut qdf_mac_addr)) as *mut u8);
            __qdf_trace_noop((((51 as i32)) as u32), ((b"mac addr:%pM\0".as_ptr()) as *const u8), (req).peer_addr);
        } else {
            if (((*(sta_ctx)).conn_info).is_authenticated) != 0 {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"ap mac addr:%pM\0".as_ptr()) as *const u8), (((((((&raw mut (((*(sta_ctx)).conn_info).bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
                (req).peer_addr = (((((&raw mut ((*(sta_ctx)).conn_info).bssid)) as *mut qdf_mac_addr)) as *mut u8);
            }
        }
    }
    ret = cdp_txrx_stats_request(((soc) as *mut cdp_soc_t), (*((*(adapter)).deflink)).vdev_id, (((&raw mut (req))) as *mut cdp_txrx_stats_req));
    if (ret) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set txrx stats: %d\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_txrx_stats_store\0".as_ptr()) as *const u8), ret);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((ret) as i64);
    }
    return ((count) as i64);
}

// source line 125
unsafe extern "C" fn hdd_sysfs_txrx_stats_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut net_dev: *mut net_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1536 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut net_device) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_sysfs_txrx_stats_store\0".as_ptr()) as *const u8))) as i64);
    if (errno_size) != 0 {
        return errno_size;
    }
    errno_size = __hdd_sysfs_txrx_stats_store(net_dev, buf, count);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_sysfs_txrx_stats_store\0".as_ptr()) as *const u8));
    return errno_size;
}

// source line 147
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_txrx_stats_create(mut adapter: *mut hdd_adapter) -> i32 {
    let mut error: i32 = device_create_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_txrx_stats))) as *mut device_attribute)) as *const device_attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create txrx_stats sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_txrx_stats_create\0".as_ptr()) as *const u8));
    }
    return error;
}

// source line 158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_txrx_stats_destroy(mut adapter: *mut hdd_adapter) {
    device_remove_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_txrx_stats))) as *mut device_attribute)) as *const device_attribute));
}

