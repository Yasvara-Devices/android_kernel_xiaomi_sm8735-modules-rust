// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_connectivity_logging
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_connectivity_logging.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 130
unsafe extern "C" fn wlan_hdd_convert_con_fail_reason_to_diag_reason(mut reason: u32) -> u32 {
    match ((reason) as i128) {
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        11 => '__kf_sw_1: {
            return (((11 as i32)) as u32);
        },
        12 => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
        13 => '__kf_sw_1: {
            return (((13 as i32)) as u32);
        },
        14 => '__kf_sw_1: {
            return (((14 as i32)) as u32);
        },
        15 => '__kf_sw_1: {
            return (((15 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid connect fail reason code\0".as_ptr()) as *const u8), ((b"wlan_hdd_convert_con_fail_reason_to_diag_reason\0".as_ptr()) as *const u8));
        },
    }
    return (0 as u32);
}

// source line 172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_connectivity_fail_event(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) {
    let mut wlan_diag_event: wlan_diag_connect = core::mem::zeroed::<wlan_diag_connect>();
    qdf_mem_zero((((((&raw mut (wlan_diag_event))) as *mut wlan_diag_connect)) as *mut core::ffi::c_void), (((104u64)) as u32));
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
        return;
    }
    if (((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0) && ((((((wlan_vdev_mlme_is_mlo_link_switch_in_progress(vdev)) as i32)) != 0) || ((((wlan_vdev_mlme_is_mlo_link_vdev(vdev)) as i32)) != 0)))) {
        return;
    }
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).vdev_id)) as *mut u16, ((wlan_vdev_get_id(vdev)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).ktime_us)) as *mut u64, ((qdf_ktime_to_us(qdf_ktime_get())) as u64));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).subtype)) as *mut u32, (((1 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).bssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).version)) as *mut u8, (((1 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).freq)) as *mut u32, (*(rsp)).freq);
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).reason)) as *mut u16, ((wlan_hdd_convert_con_fail_reason_to_diag_reason((*(rsp)).reason)) as u16));
    {
        host_diag_event_report_payload((((3351 as i32)) as u16), (((104u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_connect)) as *mut core::ffi::c_void));
    }
}

