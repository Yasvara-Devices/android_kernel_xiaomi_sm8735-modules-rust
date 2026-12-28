// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs_bmiss
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs_bmiss.c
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
    pub static mut dev_attr_bmiss: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"bmiss\0".as_ptr()) as *const u8);
__init.attr.mode = (((288 as i32)) as u16);
__init.show = Some(hdd_sysfs_bmiss_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
}
use __globals::dev_attr_bmiss;

// source line 31
unsafe extern "C" fn wlan_hdd_get_bmiss(mut adapter: *mut hdd_adapter) -> *mut infra_cp_stats_event {
    let mut hdd_sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut peer_mac: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut errno: i32 = 0 as i32;
    hdd_sta_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).station)) as *mut hdd_station_ctx);
    if (!(!(hdd_sta_ctx).is_null())) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"hdd_sta_ctx received NULL\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event);
    }
    qdf_mem_copy((((((&raw mut (peer_mac))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*(hdd_sta_ctx)).conn_info).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    return wlan_cfg80211_mc_bmiss_get_infra_cp_stats((*((*(adapter)).deflink)).vdev, (((&raw mut (peer_mac))) as *mut u8), (((&raw mut (errno))) as *mut i32));
}

// source line 49
unsafe extern "C" fn __hdd_sysfs_bmiss_show(mut net_dev: *mut net_device, mut buf: *mut u8) -> i64 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut ev_ptr: *mut infra_cp_stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event);
    let mut ret: i64 = (0 as i64);
    let mut idx: i32 = (0 as i32);
    adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
    if (__hdd_validate_adapter(adapter, ((b"__hdd_sysfs_bmiss_show\0".as_ptr()) as *const u8))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    ret = ((__wlan_hdd_validate_context(hdd_ctx, ((b"__hdd_sysfs_bmiss_show\0".as_ptr()) as *const u8))) as i64);
    if (ret) != 0 {
        return ret;
    }
    if (!(wlan_hdd_validate_modules_state(hdd_ctx))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ev_ptr = wlan_hdd_get_bmiss(adapter);
    if (!(!(ev_ptr).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: GET_BMISS failed\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_bmiss_show\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ret;
    }
    ret = ((scnprintf(buf, (4096 as u64), ((b"num_pre_bmiss:%u\n\0".as_ptr()) as *const u8), (*((*(ev_ptr)).bmiss_infra_cp_stats)).num_pre_bmiss)) as i64);
    if ((ret) <= ((0 as i64))) {
        return ret;
    }
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((10 as i32)))) { break '__kf_loop_1; }
            if (((((4096 as u64)).wrapping_sub(((ret) as u64)))) <= ((0 as u64))) {
                return ret;
            }
            { let __old = ret; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((ret) as isize), (((4096 as u64)).wrapping_sub(((ret) as u64))), ((b"rssi_sample%d-rssi:%d\n\0".as_ptr()) as *const u8), idx, ((*((((&raw mut (*((*(ev_ptr)).bmiss_infra_cp_stats)).rssi_samples)) as *mut bmiss_stats_rssi_samples)).wrapping_offset((idx) as isize))).rssi)) as i64)); ret = __nv; __nv };
            if (((((4096 as u64)).wrapping_sub(((ret) as u64)))) <= ((0 as u64))) {
                return ret;
            }
            { let __old = ret; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((ret) as isize), (((4096 as u64)).wrapping_sub(((ret) as u64))), ((b"rssi_sample%d-sample_time:%u\n\0".as_ptr()) as *const u8), idx, ((*((((&raw mut (*((*(ev_ptr)).bmiss_infra_cp_stats)).rssi_samples)) as *mut bmiss_stats_rssi_samples)).wrapping_offset((idx) as isize))).sample_time)) as i64)); ret = __nv; __nv };
        }
    }
    if (((((4096 as u64)).wrapping_sub(((ret) as u64)))) <= ((0 as u64))) {
        return ret;
    }
    { let __old = ret; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((ret) as isize), (((4096 as u64)).wrapping_sub(((ret) as u64))), ((b"rssi_sample_curr_index:%u\nnum_first_bmiss:%u\nnum_final_bmiss:%u\nnum_null_sent_in_first_bmiss:%u\nnum_null_failed_in_first_bmiss:%u\nnum_null_sent_in_final_bmiss:%u\nnum_null_failed_in_final_bmiss:%u\ncons_bmiss_stats.num_of_bmiss_sequences:%u\ncons_bmiss_stats.num_bitmask_wraparound:%u\ncons_bmiss_stats.num_bcn_hist_lost:%u\n\0".as_ptr()) as *const u8), (*((*(ev_ptr)).bmiss_infra_cp_stats)).rssi_sample_curr_index, (*((*(ev_ptr)).bmiss_infra_cp_stats)).num_first_bmiss, (*((*(ev_ptr)).bmiss_infra_cp_stats)).num_final_bmiss, (*((*(ev_ptr)).bmiss_infra_cp_stats)).num_null_sent_in_first_bmiss, (*((*(ev_ptr)).bmiss_infra_cp_stats)).num_null_failed_in_first_bmiss, (*((*(ev_ptr)).bmiss_infra_cp_stats)).num_null_sent_in_final_bmiss, (*((*(ev_ptr)).bmiss_infra_cp_stats)).num_null_failed_in_final_bmiss, ((*((*(ev_ptr)).bmiss_infra_cp_stats)).cons_bmiss_stats).num_of_bmiss_sequences, ((*((*(ev_ptr)).bmiss_infra_cp_stats)).cons_bmiss_stats).num_bitmask_wraparound, ((*((*(ev_ptr)).bmiss_infra_cp_stats)).cons_bmiss_stats).num_bcn_hist_lost)) as i64)); ret = __nv; __nv };
    __qdf_mem_free((((*(ev_ptr)).bmiss_infra_cp_stats) as *mut core::ffi::c_void));
    __qdf_mem_free(((ev_ptr) as *mut core::ffi::c_void));
    return ret;
}

// source line 127
unsafe extern "C" fn hdd_sysfs_bmiss_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut net_dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut err_size: i64 = 0 as i64;
    net_dev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1536 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut net_device) };
    err_size = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_sysfs_bmiss_show\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __hdd_sysfs_bmiss_show(net_dev, buf);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_sysfs_bmiss_show\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_bmiss_create(mut adapter: *mut hdd_adapter) -> i32 {
    let mut error: i32 = device_create_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_bmiss))) as *mut device_attribute)) as *const device_attribute));
    if (!((error) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create bmiss sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_bmiss_create\0".as_ptr()) as *const u8));
    }
    return error;
}

// source line 157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_bmiss_destroy(mut adapter: *mut hdd_adapter) {
    device_remove_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_bmiss))) as *mut device_attribute)) as *const device_attribute));
}

