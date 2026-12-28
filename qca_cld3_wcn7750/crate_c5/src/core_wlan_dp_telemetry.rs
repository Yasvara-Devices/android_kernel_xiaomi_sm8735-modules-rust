// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_telemetry
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_telemetry.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 35
unsafe extern "C" fn dp_telemetry_opm_stats_work_handler(mut context: *mut core::ffi::c_void) {
    let mut dp_intf: *mut wlan_dp_intf = ((context) as *mut wlan_dp_intf);
    let mut pdev_id: u8 = (0 as u8);
    if (!(!(dp_intf).is_null())) {
        return;
    }
    pdev_id = wlan_objmgr_pdev_get_pdev_id((*((*(dp_intf)).dp_ctx)).pdev);
    if (((*((*(dp_intf)).dp_ctx)).sb_ops).dp_send_opm_stats_cmd).is_some() {
        ((((*((*(dp_intf)).dp_ctx)).sb_ops).dp_send_opm_stats_cmd).unwrap_unchecked())((*((*(dp_intf)).dp_ctx)).psoc, pdev_id);
    }
}

// source line 51
unsafe extern "C" fn dp_telemetry_opm_stats_create_work(mut dp_intf: *mut wlan_dp_intf) -> u32 {
    return __qdf_periodic_work_create((((&raw mut (*(dp_intf)).opm_stats_work)) as *mut qdf_periodic_work), Some(dp_telemetry_opm_stats_work_handler), ((dp_intf) as *mut core::ffi::c_void), ((b"dp_telemetry_opm_stats_create_work\0".as_ptr()) as *const u8), (((55 as i32)) as u32));
}

// source line 59
unsafe extern "C" fn dp_telemetry_opm_stats_destroy_work(mut dp_intf: *mut wlan_dp_intf) {
    __qdf_periodic_work_destroy((((&raw mut (*(dp_intf)).opm_stats_work)) as *mut qdf_periodic_work), ((b"dp_telemetry_opm_stats_destroy_work\0".as_ptr()) as *const u8), (((61 as i32)) as u32));
}

// source line 65
unsafe extern "C" fn dp_telemetry_opm_stats_start_work(mut dp_intf: *mut wlan_dp_intf, mut periodicity: u32) -> bool {
    return qdf_periodic_work_start((((&raw mut (*(dp_intf)).opm_stats_work)) as *mut qdf_periodic_work), periodicity);
}

// source line 73
unsafe extern "C" fn dp_telemetry_opm_stats_stop_work(mut dp_intf: *mut wlan_dp_intf) -> bool {
    return qdf_periodic_work_stop_sync((((&raw mut (*(dp_intf)).opm_stats_work)) as *mut qdf_periodic_work));
}

// source line 104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_telemetry_init(mut dp_intf: *mut wlan_dp_intf) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut mode: u32 = (*(dp_intf)).device_mode;
    if ((mode) != ((0 as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: stats not supported in device mode: %d\0".as_ptr()) as *const u8), ((b"dp_telemetry_init\0".as_ptr()) as *const u8), mode);
        return (((4 as i32)) as u32);
    }
    status = dp_telemetry_opm_stats_create_work(dp_intf);
    return status;
}

// source line 120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_telemetry_deinit(mut dp_intf: *mut wlan_dp_intf) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut mode: u32 = (*(dp_intf)).device_mode;
    if ((mode) != ((0 as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: stats not supported in device mode: %d\0".as_ptr()) as *const u8), ((b"dp_telemetry_deinit\0".as_ptr()) as *const u8), mode);
        return (((4 as i32)) as u32);
    }
    dp_telemetry_opm_stats_destroy_work(dp_intf);
    return status;
}

// source line 136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_telemetry_start_opm_stats(mut dp_intf: *mut wlan_dp_intf, mut periodicity: u32) -> u32 {
    let mut status: bool = dp_telemetry_opm_stats_start_work(dp_intf, periodicity);
    return (((if (((status) as i32)) != 0 { (0 as i32) } else { (16 as i32) })) as u32);
}

// source line 146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_telemetry_stop_opm_stats(mut dp_intf: *mut wlan_dp_intf) -> u32 {
    let mut status: bool = dp_telemetry_opm_stats_stop_work(dp_intf);
    return (((if (((status) as i32)) != 0 { (0 as i32) } else { (16 as i32) })) as u32);
}

