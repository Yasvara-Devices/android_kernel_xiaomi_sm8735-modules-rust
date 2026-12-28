// ===========================================================================
// LAYER 1: Module Core Logic — os_if_telemetry
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/telemetry/src/os_if_telemetry.c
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
    #[unsafe(no_mangle)]
    pub static stats_service_policy: [nla_policy; 4] = unsafe { { let mut __init: [nla_policy; 4] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init[2].r#type = (((1 as i32)) as u8);
__init[3].r#type = (((3 as i32)) as u8);
__init } };
}
pub use __globals::stats_service_policy;

// source line 36
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_telemetry_stats_service(mut vdev: *mut wlan_objmgr_vdev, mut data: *const core::ffi::c_void, mut data_len: i32) -> u32 {
    let mut tb: [*mut nlattr; 4] = core::mem::zeroed::<[*mut nlattr; 4]>();
    let mut status: u32 = 0 as u32;
    let mut spt: u8 = 0 as u8;
    let mut action: u8 = 0 as u8;
    let mut periodicity: u32 = 0 as u32;
    '__lbl_error: {
        status = (0 as u32);
        if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (3 as i32), ((data) as *const nlattr), data_len, (((&raw const (stats_service_policy))) as *const nla_policy))) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid attr\0".as_ptr()) as *const u8), ((b"os_if_telemetry_stats_service\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        spt = (0 as u8);
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null() {
            spt = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
            if ((((((((spt) as i32)) != ((1 as i32)))) && (((((spt) as i32)) != ((2 as i32)))))) && (((((spt) as i32)) != ((0 as i32))))) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid stats policy type: %d\0".as_ptr()) as *const u8), ((b"os_if_telemetry_stats_service\0".as_ptr()) as *const u8), ((spt) as i32));
                break '__lbl_error;
            }
        }
        action = (0 as u8);
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null() {
            action = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr));
            if ((((((action) as i32)) != ((0 as i32)))) && (((((action) as i32)) != ((1 as i32))))) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid action: %d expected: %d or %d\0".as_ptr()) as *const u8), ((b"os_if_telemetry_stats_service\0".as_ptr()) as *const u8), ((action) as i32), (0 as i32), (1 as i32));
                break '__lbl_error;
            }
        }
        periodicity = (0 as u32);
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null() {
            periodicity = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))) as *const nlattr));
            if ((periodicity) == ((0 as u32))) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid periodicity: %u\0".as_ptr()) as *const u8), ((b"os_if_telemetry_stats_service\0".as_ptr()) as *const u8), periodicity);
                break '__lbl_error;
            }
        } else {
            if ((((spt) as i32)) == ((0 as i32))) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Periodicity field (Mandatory) missing\0".as_ptr()) as *const u8), ((b"os_if_telemetry_stats_service\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"spt: %d action: %d periodicity: %u\0".as_ptr()) as *const u8), ((spt) as i32), ((action) as i32), periodicity);
        match ((((spt) as i32)) as i128) {
            1 | 2 => '__kf_sw_1: {
                ucfg_dp_flow_stats_policy(((spt) as u32), ((action) as u32));
                break '__kf_sw_1;
            },
            0 => '__kf_sw_1: {
                if ((((action) as i32)) == ((0 as i32))) {
                    ucfg_telemetry_start_opm_stats(vdev, periodicity);
                } else {
                    ucfg_telemetry_stop_opm_stats(vdev);
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((72 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Unsupported stats type: %d\0".as_ptr()) as *const u8), ((b"os_if_telemetry_stats_service\0".as_ptr()) as *const u8), ((spt) as i32));
                break '__kf_sw_1;
            },
        }
        return status;
    } // label: error
    status = (((4 as i32)) as u32);
    return status;
    0 as u32
}

