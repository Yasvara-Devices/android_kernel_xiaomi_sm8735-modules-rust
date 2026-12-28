// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_telemetry_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/src/wlan_dp_telemetry_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 23
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_telemetry_start_opm_stats(mut vdev: *mut wlan_objmgr_vdev, mut periodicity: u32) -> u32 {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_telemetry_start_opm_stats\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dp_intf = (*(dp_link)).dp_intf;
    if core::hint::unlikely((!(!(dp_intf).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP interface not found\0".as_ptr()) as *const u8), ((b"ucfg_telemetry_start_opm_stats\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    return dp_telemetry_start_opm_stats(dp_intf, periodicity);
}

// source line 45
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_telemetry_stop_opm_stats(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_telemetry_stop_opm_stats\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dp_intf = (*(dp_link)).dp_intf;
    if core::hint::unlikely((!(!(dp_intf).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP interface not found\0".as_ptr()) as *const u8), ((b"ucfg_telemetry_stop_opm_stats\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    return dp_telemetry_stop_opm_stats(dp_intf);
}

