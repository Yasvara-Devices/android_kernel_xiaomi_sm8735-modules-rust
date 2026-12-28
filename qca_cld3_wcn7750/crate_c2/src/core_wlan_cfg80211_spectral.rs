// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cfg80211_spectral
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/spectral/src/wlan_cfg80211_spectral.c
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
    pub static spectral_scan_policy: [nla_policy; 35] = unsafe { { let mut __init: [nla_policy; 35] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[2].r#type = (((3 as i32)) as u8);
__init[3].r#type = (((3 as i32)) as u8);
__init[4].r#type = (((3 as i32)) as u8);
__init[5].r#type = (((3 as i32)) as u8);
__init[6].r#type = (((3 as i32)) as u8);
__init[7].r#type = (((3 as i32)) as u8);
__init[8].r#type = (((3 as i32)) as u8);
__init[9].r#type = (((3 as i32)) as u8);
__init[10].r#type = (((3 as i32)) as u8);
__init[11].r#type = (((3 as i32)) as u8);
__init[12].r#type = (((3 as i32)) as u8);
__init[13].r#type = (((3 as i32)) as u8);
__init[14].r#type = (((3 as i32)) as u8);
__init[15].r#type = (((3 as i32)) as u8);
__init[16].r#type = (((3 as i32)) as u8);
__init[17].r#type = (((3 as i32)) as u8);
__init[18].r#type = (((3 as i32)) as u8);
__init[23].r#type = (((3 as i32)) as u8);
__init[19].r#type = (((4 as i32)) as u8);
__init[20].r#type = (((3 as i32)) as u8);
__init[21].r#type = (((3 as i32)) as u8);
__init[22].r#type = (((3 as i32)) as u8);
__init[24].r#type = (((3 as i32)) as u8);
__init[29].r#type = (((3 as i32)) as u8);
__init[25].r#type = (((3 as i32)) as u8);
__init[27].r#type = (((1 as i32)) as u8);
__init[28].r#type = (((1 as i32)) as u8);
__init[30].r#type = (((1 as i32)) as u8);
__init[31].r#type = (((3 as i32)) as u8);
__init[33].r#type = (((3 as i32)) as u8);
__init[34].r#type = (((3 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static spectral_scan_get_status_policy: [nla_policy; 4] = unsafe { { let mut __init: [nla_policy; 4] = core::mem::zeroed();
__init[1].r#type = (((6 as i32)) as u8);
__init[2].r#type = (((6 as i32)) as u8);
__init[3].r#type = (((3 as i32)) as u8);
__init } };
}
pub use __globals::spectral_scan_policy;
pub use __globals::spectral_scan_get_status_policy;

// source line 116
unsafe extern "C" fn wlan_spectral_intit_config(mut config_req: *mut spectral_config) {
    (*(config_req)).ss_period = (((65535 as i32)) as u16);
    (*(config_req)).ss_recapture = (((65535 as i32)) as u16);
    (*(config_req)).ss_count = (((65535 as i32)) as u16);
    (*(config_req)).ss_fft_period = (((65535 as i32)) as u16);
    (*(config_req)).ss_short_report = (((65535 as i32)) as u16);
    (*(config_req)).ss_spectral_pri = (((65535 as i32)) as u16);
    (*(config_req)).ss_fft_size = (((65535 as i32)) as u16);
    (*(config_req)).ss_gc_ena = (((65535 as i32)) as u16);
    (*(config_req)).ss_restart_ena = (((65535 as i32)) as u16);
    (*(config_req)).ss_noise_floor_ref = (((65535 as i32)) as u16);
    (*(config_req)).ss_init_delay = (((65535 as i32)) as u16);
    (*(config_req)).ss_nb_tone_thr = (((65535 as i32)) as u16);
    (*(config_req)).ss_str_bin_thr = (((65535 as i32)) as u16);
    (*(config_req)).ss_wb_rpt_mode = (((65535 as i32)) as u16);
    (*(config_req)).ss_rssi_rpt_mode = (((65535 as i32)) as u16);
    (*(config_req)).ss_rssi_thr = (((65535 as i32)) as u16);
    (*(config_req)).ss_pwr_format = (((65535 as i32)) as u16);
    (*(config_req)).ss_rpt_mode = (((65535 as i32)) as u16);
    (*(config_req)).ss_bin_scale = (((65535 as i32)) as u16);
    (*(config_req)).ss_dbm_adj = (((65535 as i32)) as u16);
    (*(config_req)).ss_chn_mask = (((65535 as i32)) as u16);
    ((*(config_req)).ss_frequency).cfreq1 = (((65535 as i32)) as u32);
    ((*(config_req)).ss_frequency).cfreq2 = (((65535 as i32)) as u32);
    (*(config_req)).ss_bandwidth = (((65535 as i32)) as u16);
    (*(config_req)).ss_completion_timeout = (((65535 as i32)) as u32);
}

// source line 153
unsafe extern "C" fn convert_spectral_mode_nl_to_internal(mut nl_spectral_mode: u32, mut mode: *mut u32) -> u32 {
    match ((nl_spectral_mode) as i128) {
        0 => '__kf_sw_1: {
            (*(mode)) = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(mode)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid spectral mode %u\0".as_ptr()) as *const u8), ((b"convert_spectral_mode_nl_to_internal\0".as_ptr()) as *const u8), nl_spectral_mode);
            return (((16 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 182
unsafe extern "C" fn convert_spectral_err_code_internal_to_nl(mut spectral_err_code: u32, mut nl_err_code: *mut u32) -> u32 {
    match ((spectral_err_code) as i128) {
        1 => '__kf_sw_1: {
            (*(nl_err_code)) = (0 as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(nl_err_code)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(nl_err_code)) = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(nl_err_code)) = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid spectral error code %u\0".as_ptr()) as *const u8), ((b"convert_spectral_err_code_internal_to_nl\0".as_ptr()) as *const u8), spectral_err_code);
            return (((16 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 224
unsafe extern "C" fn convert_to_spectral_data_transport_mode_internal_to_nl(mut transport_mode: u32, mut nl_transport_mode: *mut u32) -> u32 {
    match ((transport_mode) as i128) {
        0 => '__kf_sw_1: {
            (*(nl_transport_mode)) = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(nl_transport_mode)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral transport mode %u\0".as_ptr()) as *const u8), ((b"convert_to_spectral_data_transport_mode_internal_to_nl\0".as_ptr()) as *const u8), transport_mode);
            return (((16 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 254
unsafe extern "C" fn convert_spectral_scan_completion_status_internal_to_nl(mut completion_status: u32, mut nl_cmpl_status: *mut u32) -> u32 {
    match ((completion_status) as i128) {
        0 => '__kf_sw_1: {
            (*(nl_cmpl_status)) = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(nl_cmpl_status)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral scan completion status %u\0".as_ptr()) as *const u8), ((b"convert_spectral_scan_completion_status_internal_to_nl\0".as_ptr()) as *const u8), completion_status);
            return (((16 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 319
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_spectral_scan_dma_debug_config(mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut tb: *mut *mut nlattr, mut sscan_mode: u32) -> u32 {
    return (0 as u32);
}

// source line 329
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_spectral_scan_config_and_start(mut wiphy: *mut wiphy, mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut tb: [*mut nlattr; 35] = core::mem::zeroed::<[*mut nlattr; 35]>();
    let mut config_req: spectral_config = core::mem::zeroed::<spectral_config>();
    let mut status: u32 = 0 as u32;
    let mut cookie: u64 = 0 as u64;
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut spectral_dbg_level: u32 = 0 as u32;
    let mut scan_req_type: u32 = 0 as u32;
    let mut sscan_req: spectral_cp_request = core::mem::zeroed::<spectral_cp_request>();
    let mut sscan_mode: u32 = 0 as u32;
    let mut skb_len: u16 = 0 as u16;
    let mut sscan_bw_nl: u8 = 0 as u8;
    let mut __UNIQUE_ID_x__1166: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__1167: u64 = 0 as u64;
    let mut spectral_nl_err_code: u32 = 0 as u32;
    let mut spectral_nl_err_code__1: u32 = 0 as u32;
    '__lbl_free_skb_return_os_status: {
        scan_req_type = (0 as u32);
        sscan_mode = (0 as u32);
        if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (34 as i32), ((data) as *const nlattr), data_len, (((&raw const (spectral_scan_policy))) as *const nla_policy))) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral Scan config ATTR\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_spectral_scan_config_and_start\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wlan_spectral_intit_config((((&raw mut (config_req))) as *mut spectral_config));
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null() {
            (config_req).ss_count = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as u16);
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null() {
            (config_req).ss_period = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as u16);
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((31 as i32)) as isize))).is_null() {
            (config_req).ss_recapture = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((31 as i32)) as isize))) as *const nlattr))) as u16);
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null() {
            (config_req).ss_spectral_pri = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))) as *const nlattr))) as u16);
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))).is_null() {
            (config_req).ss_fft_size = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))) as *const nlattr))) as u16);
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))).is_null() {
            (config_req).ss_gc_ena = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))) as *const nlattr))) as u16);
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((6 as i32)) as isize))).is_null() {
            (config_req).ss_restart_ena = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((6 as i32)) as isize))) as *const nlattr))) as u16);
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((7 as i32)) as isize))).is_null() {
            (config_req).ss_noise_floor_ref = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((7 as i32)) as isize))) as *const nlattr))) as u16);
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((8 as i32)) as isize))).is_null() {
            (config_req).ss_init_delay = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((8 as i32)) as isize))) as *const nlattr))) as u16);
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((9 as i32)) as isize))).is_null() {
            (config_req).ss_nb_tone_thr = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((9 as i32)) as isize))) as *const nlattr))) as u16);
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((10 as i32)) as isize))).is_null() {
            (config_req).ss_str_bin_thr = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((10 as i32)) as isize))) as *const nlattr))) as u16);
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((11 as i32)) as isize))).is_null() {
            (config_req).ss_wb_rpt_mode = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((11 as i32)) as isize))) as *const nlattr))) as u16);
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((12 as i32)) as isize))).is_null() {
            (config_req).ss_rssi_rpt_mode = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((12 as i32)) as isize))) as *const nlattr))) as u16);
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((13 as i32)) as isize))).is_null() {
            (config_req).ss_rssi_thr = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((13 as i32)) as isize))) as *const nlattr))) as u16);
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((14 as i32)) as isize))).is_null() {
            (config_req).ss_pwr_format = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((14 as i32)) as isize))) as *const nlattr))) as u16);
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((15 as i32)) as isize))).is_null() {
            (config_req).ss_rpt_mode = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((15 as i32)) as isize))) as *const nlattr))) as u16);
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((16 as i32)) as isize))).is_null() {
            (config_req).ss_bin_scale = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((16 as i32)) as isize))) as *const nlattr))) as u16);
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((17 as i32)) as isize))).is_null() {
            (config_req).ss_dbm_adj = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((17 as i32)) as isize))) as *const nlattr))) as u16);
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((18 as i32)) as isize))).is_null() {
            (config_req).ss_chn_mask = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((18 as i32)) as isize))) as *const nlattr))) as u16);
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((20 as i32)) as isize))).is_null() {
            (config_req).ss_fft_period = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((20 as i32)) as isize))) as *const nlattr))) as u16);
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((21 as i32)) as isize))).is_null() {
            (config_req).ss_short_report = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((21 as i32)) as isize))) as *const nlattr))) as u16);
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((24 as i32)) as isize))).is_null() {
            ((config_req).ss_frequency).cfreq1 = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((24 as i32)) as isize))) as *const nlattr));
        }
        ((config_req).ss_frequency).cfreq2 = (0 as u32);
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((29 as i32)) as isize))).is_null() {
            ((config_req).ss_frequency).cfreq2 = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((29 as i32)) as isize))) as *const nlattr));
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((30 as i32)) as isize))).is_null() {
            sscan_bw_nl = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((30 as i32)) as isize))) as *const nlattr));
            (config_req).ss_bandwidth = ((wlan_cfg80211_get_phy_ch_width(((sscan_bw_nl) as u32))) as u16);
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((25 as i32)) as isize))).is_null() {
            status = convert_spectral_mode_nl_to_internal(nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((25 as i32)) as isize))) as *const nlattr)), (((&raw mut (sscan_mode))) as *mut u32));
            if (((0 as u32)) != (status)) {
                return ((22 as i32)).wrapping_neg();
            }
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((34 as i32)) as isize))).is_null() {
            (config_req).ss_completion_timeout = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((34 as i32)) as isize))) as *const nlattr));
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((22 as i32)) as isize))).is_null() {
            spectral_dbg_level = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((22 as i32)) as isize))) as *const nlattr));
            (sscan_req).ss_mode = sscan_mode;
            core::ptr::write_unaligned(((&raw mut (*((spectral_cp_request::__fld_ptr_debug_req((((&raw mut (sscan_req))) as *mut spectral_cp_request))) as *mut spectral_scan_debug_request)).spectral_dbg_level)) as *mut u32, spectral_dbg_level);
            (sscan_req).req_id = (((37 as i32)) as u8);
            status = ucfg_spectral_control(pdev, (((&raw mut (sscan_req))) as *mut spectral_cp_request));
            if (((0 as u32)) != (status)) {
                return ((22 as i32)).wrapping_neg();
            }
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((23 as i32)) as isize))).is_null() {
            scan_req_type = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((23 as i32)) as isize))) as *const nlattr));
        }
        skb_len = (((((16 as u64)) as i32)) as u16);
        { let __old = skb_len; let __nv = __old.wrapping_add((((8 as u64)) as u16)); skb_len = __nv; __nv };
        { let __old = skb_len; let __nv = __old.wrapping_add((((12 as u64)) as u16)); skb_len = __nv; __nv };
        skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, ((skb_len) as i32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  reply skb alloc failed\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_spectral_scan_config_and_start\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        status = wlan_cfg80211_spectral_scan_dma_debug_config(pdev, vdev, (((&raw mut (tb))) as *mut *mut nlattr), sscan_mode);
        if (((0 as u32)) != (status)) {
            status = (((4 as i32)) as u32);
            break '__lbl_free_skb_return_os_status;
        }
        if !(vdev).is_null() {
            (sscan_req).vdev_id = wlan_vdev_get_id(vdev);
        } else {
            (sscan_req).vdev_id = (((255 as i32)) as u8);
        }
        if ((((scan_req_type) == ((0 as u32)))) || (((scan_req_type) == ((((2 as i32)) as u32))))) {
            (sscan_req).ss_mode = sscan_mode;
            (sscan_req).req_id = (((30 as i32)) as u8);
            qdf_mem_copy((((((&raw mut ((sscan_req).config_req).sscan_config)) as *mut spectral_config)) as *mut core::ffi::c_void), (((((&raw mut (config_req))) as *mut spectral_config)) as *const core::ffi::c_void), (({ let mut __UNIQUE_ID_x__1166: u64 = (80u64);
let mut __UNIQUE_ID_y__1167: u64 = (80u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1166) < (__UNIQUE_ID_y__1167)) { __UNIQUE_ID_x__1166 } else { __UNIQUE_ID_y__1167 }) }) as u32));
            status = ucfg_spectral_control(pdev, (((&raw mut (sscan_req))) as *mut spectral_cp_request));
            if (((0 as u32)) != (status)) {
                if ((((sscan_req).config_req).sscan_err_code) == ((0 as u32))) {
                    break '__lbl_free_skb_return_os_status;
                }
                status = convert_spectral_err_code_internal_to_nl(((sscan_req).config_req).sscan_err_code, (((&raw mut (spectral_nl_err_code))) as *mut u32));
                if (((0 as u32)) != (status)) {
                    status = (((4 as i32)) as u32);
                    break '__lbl_free_skb_return_os_status;
                }
                if (nla_put_u32(skb, (26 as i32), spectral_nl_err_code)) != 0 {
                    status = (((4 as i32)) as u32);
                    break '__lbl_free_skb_return_os_status;
                }
            }
        }
        if ((((scan_req_type) == ((0 as u32)))) || (((scan_req_type) == ((((1 as i32)) as u32))))) {
            (sscan_req).ss_mode = sscan_mode;
            (sscan_req).req_id = (((35 as i32)) as u8);
            status = ucfg_spectral_control(pdev, (((&raw mut (sscan_req))) as *mut spectral_cp_request));
            if (((0 as u32)) != (status)) {
                if ((core::ptr::read_unaligned(((&raw mut (*((spectral_cp_request::__fld_ptr_action_req((((&raw mut (sscan_req))) as *mut spectral_cp_request))) as *mut spectral_scan_action_request)).sscan_err_code)) as *const u32)) == ((0 as u32))) {
                    break '__lbl_free_skb_return_os_status;
                }
                status = convert_spectral_err_code_internal_to_nl(core::ptr::read_unaligned(((&raw mut (*((spectral_cp_request::__fld_ptr_action_req((((&raw mut (sscan_req))) as *mut spectral_cp_request))) as *mut spectral_scan_action_request)).sscan_err_code)) as *const u32), (((&raw mut (spectral_nl_err_code__1))) as *mut u32));
                if (((0 as u32)) != (status)) {
                    status = (((4 as i32)) as u32);
                    break '__lbl_free_skb_return_os_status;
                }
                if (nla_put_u32(skb, (26 as i32), spectral_nl_err_code__1)) != 0 {
                    status = (((4 as i32)) as u32);
                    break '__lbl_free_skb_return_os_status;
                }
            }
        }
        cookie = (0 as u64);
        if (wlan_cfg80211_nla_put_u64(skb, (19 as i32), cookie)) != 0 {
            status = (((4 as i32)) as u32);
            break '__lbl_free_skb_return_os_status;
        }
        wlan_cfg80211_qal_devcfg_send_response(skb);
        return (0 as i32);
    } // label: free_skb_return_os_status
    kfree_skb(skb);
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 593
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_spectral_scan_stop(mut wiphy: *mut wiphy, mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut tb: [*mut nlattr; 35] = core::mem::zeroed::<[*mut nlattr; 35]>();
    let mut status: u32 = 0 as u32;
    let mut sscan_req: spectral_cp_request = core::mem::zeroed::<spectral_cp_request>();
    let mut sscan_mode: u32 = (0 as u32);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (34 as i32), ((data) as *const nlattr), data_len, (((&raw const (spectral_scan_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral Scan stop ATTR\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_spectral_scan_stop\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((25 as i32)) as isize))).is_null() {
        status = convert_spectral_mode_nl_to_internal(nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((25 as i32)) as isize))) as *const nlattr)), (((&raw mut (sscan_mode))) as *mut u32));
        if (((0 as u32)) != (status)) {
            return ((22 as i32)).wrapping_neg();
        }
    }
    (sscan_req).ss_mode = sscan_mode;
    (sscan_req).req_id = (((36 as i32)) as u8);
    status = ucfg_spectral_control(pdev, (((&raw mut (sscan_req))) as *mut spectral_cp_request));
    if (((0 as u32)) != (status)) {
        let mut spectral_nl_err_code: u32 = 0 as u32;
        if ((core::ptr::read_unaligned(((&raw mut (*((spectral_cp_request::__fld_ptr_action_req((((&raw mut (sscan_req))) as *mut spectral_cp_request))) as *mut spectral_scan_action_request)).sscan_err_code)) as *const u32)) == ((0 as u32))) {
            return qdf_status_to_os_return(status);
        }
        status = convert_spectral_err_code_internal_to_nl(core::ptr::read_unaligned(((&raw mut (*((spectral_cp_request::__fld_ptr_action_req((((&raw mut (sscan_req))) as *mut spectral_cp_request))) as *mut spectral_scan_action_request)).sscan_err_code)) as *const u32), (((&raw mut (spectral_nl_err_code))) as *mut u32));
        if (((0 as u32)) != (status)) {
            return ((22 as i32)).wrapping_neg();
        }
        skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, (((24 as u64)) as i32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  reply skb alloc failed\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_spectral_scan_stop\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        if (nla_put_u32(skb, (26 as i32), spectral_nl_err_code)) != 0 {
            kfree_skb(skb);
            return ((22 as i32)).wrapping_neg();
        }
        wlan_cfg80211_qal_devcfg_send_response(skb);
    }
    return (0 as i32);
}

// source line 662
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_spectral_scan_get_config(mut wiphy: *mut wiphy, mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut tb: [*mut nlattr; 35] = core::mem::zeroed::<[*mut nlattr; 35]>();
    let mut sconfig: *mut spectral_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_config);
    let mut spectral_dbg_level: u32 = 0 as u32;
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut sscan_req: spectral_cp_request = core::mem::zeroed::<spectral_cp_request>();
    let mut sscan_mode: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut sscan_bw_nl: i32 = 0 as i32;
    let mut ps: *mut pdev_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_spectral);
    let mut nl_transport_mode: u32 = 0 as u32;
    '__lbl_fail: {
        sscan_mode = (0 as u32);
        if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (34 as i32), ((data) as *const nlattr), data_len, (((&raw const (spectral_scan_policy))) as *const nla_policy))) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral Scan config ATTR\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_spectral_scan_get_config\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((25 as i32)) as isize))).is_null() {
            status = convert_spectral_mode_nl_to_internal(nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((25 as i32)) as isize))) as *const nlattr)), (((&raw mut (sscan_mode))) as *mut u32));
            if (((0 as u32)) != (status)) {
                return ((22 as i32)).wrapping_neg();
            }
        }
        ps = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((19 as i32)) as u32))) as *mut pdev_spectral);
        if (!(!(ps).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV SPECTRAL object is NULL!\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_spectral_scan_get_config\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, (((288 as u64)) as i32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  reply skb alloc failed\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_spectral_scan_get_config\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        (sscan_req).ss_mode = sscan_mode;
        (sscan_req).req_id = (((31 as i32)) as u8);
        status = ucfg_spectral_control(pdev, (((&raw mut (sscan_req))) as *mut spectral_cp_request));
        sconfig = (((&raw mut ((sscan_req).config_req).sscan_config)) as *mut spectral_config);
        sscan_bw_nl = ((wlan_cfg80211_get_nl80211_chwidth((((*(sconfig)).ss_bandwidth) as u32))) as i32);
        if (((((((((((((((((((((((((((((((((((((((((((((((nla_put_u32(skb, (1 as i32), (((*(sconfig)).ss_count) as u32))) != 0) || ((nla_put_u32(skb, (2 as i32), (((*(sconfig)).ss_period) as u32))) != 0))) || ((nla_put_u32(skb, (3 as i32), (((*(sconfig)).ss_spectral_pri) as u32))) != 0))) || ((nla_put_u32(skb, (4 as i32), (((*(sconfig)).ss_fft_size) as u32))) != 0))) || ((nla_put_u32(skb, (5 as i32), (((*(sconfig)).ss_gc_ena) as u32))) != 0))) || ((nla_put_u32(skb, (6 as i32), (((*(sconfig)).ss_restart_ena) as u32))) != 0))) || ((nla_put_u32(skb, (7 as i32), (((*(sconfig)).ss_noise_floor_ref) as u32))) != 0))) || ((nla_put_u32(skb, (8 as i32), (((*(sconfig)).ss_init_delay) as u32))) != 0))) || ((nla_put_u32(skb, (9 as i32), (((*(sconfig)).ss_nb_tone_thr) as u32))) != 0))) || ((nla_put_u32(skb, (10 as i32), (((*(sconfig)).ss_str_bin_thr) as u32))) != 0))) || ((nla_put_u32(skb, (11 as i32), (((*(sconfig)).ss_wb_rpt_mode) as u32))) != 0))) || ((nla_put_u32(skb, (12 as i32), (((*(sconfig)).ss_rssi_rpt_mode) as u32))) != 0))) || ((nla_put_u32(skb, (13 as i32), (((*(sconfig)).ss_rssi_thr) as u32))) != 0))) || ((nla_put_u32(skb, (14 as i32), (((*(sconfig)).ss_pwr_format) as u32))) != 0))) || ((nla_put_u32(skb, (15 as i32), (((*(sconfig)).ss_rpt_mode) as u32))) != 0))) || ((nla_put_u32(skb, (16 as i32), (((*(sconfig)).ss_bin_scale) as u32))) != 0))) || ((nla_put_u32(skb, (17 as i32), (((*(sconfig)).ss_dbm_adj) as u32))) != 0))) || ((nla_put_u32(skb, (18 as i32), (((*(sconfig)).ss_chn_mask) as u32))) != 0))) || ((nla_put_u32(skb, (20 as i32), (((*(sconfig)).ss_fft_period) as u32))) != 0))) || ((nla_put_u32(skb, (21 as i32), (((*(sconfig)).ss_short_report) as u32))) != 0))) || ((nla_put_u32(skb, (24 as i32), ((*(sconfig)).ss_frequency).cfreq1)) != 0))) || ((nla_put_u32(skb, (29 as i32), ((*(sconfig)).ss_frequency).cfreq2)) != 0))) || ((nla_put_u8(skb, (30 as i32), ((sscan_bw_nl) as u8))) != 0))) || ((nla_put_u32(skb, (31 as i32), (((*(sconfig)).ss_recapture) as u32))) != 0)) {
            break '__lbl_fail;
        }
        status = convert_to_spectral_data_transport_mode_internal_to_nl((*(ps)).transport_mode, (((&raw mut (nl_transport_mode))) as *mut u32));
        if (((0 as u32)) != (status)) {
            break '__lbl_fail;
        }
        if (((nla_put_u32(skb, (33 as i32), nl_transport_mode)) != 0) || ((nla_put_u32(skb, (34 as i32), (*(sconfig)).ss_completion_timeout)) != 0)) {
            break '__lbl_fail;
        }
        (sscan_req).ss_mode = sscan_mode;
        (sscan_req).req_id = (((52 as i32)) as u8);
        status = ucfg_spectral_control(pdev, (((&raw mut (sscan_req))) as *mut spectral_cp_request));
        spectral_dbg_level = core::ptr::read_unaligned(((&raw mut (*((spectral_cp_request::__fld_ptr_debug_req((((&raw mut (sscan_req))) as *mut spectral_cp_request))) as *mut spectral_scan_debug_request)).spectral_dbg_level)) as *const u32);
        if (nla_put_u32(skb, (22 as i32), spectral_dbg_level)) != 0 {
            break '__lbl_fail;
        }
        wlan_cfg80211_qal_devcfg_send_response(skb);
        return (0 as i32);
    } // label: fail
    kfree_skb(skb);
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 830
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_spectral_scan_complete_event(mut pdev: *mut wlan_objmgr_pdev, mut sptrl_event: *mut spectral_scan_event) -> u32 {
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut osif_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut cmpl_event: *mut spectral_scan_complete_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_scan_complete_event);
    let mut status: u32 = 0 as u32;
    let mut nl_cmpl_status: u32 = 0 as u32;
    '__lbl_fail: {
        osif_priv = wlan_pdev_get_ospriv(pdev);
        if (!(!(osif_priv).is_null())) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV OS private structure is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_spectral_scan_complete_event\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        if (!(!(sptrl_event).is_null())) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral event is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_spectral_scan_complete_event\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        cmpl_event = (((&raw mut (*(sptrl_event)).complete_event)) as *mut spectral_scan_complete_event);
        vendor_event = cfg80211_vendor_event_alloc((*(osif_priv)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev), (((32 as u64)) as i32), (69 as i32), (2080 as u32));
        if (!(!(vendor_event).is_null())) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_spectral_scan_complete_event\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
        status = convert_spectral_scan_completion_status_internal_to_nl((*(cmpl_event)).completion_status, (((&raw mut (nl_cmpl_status))) as *mut u32));
        if (((0 as u32)) != (status)) {
            status = (((4 as i32)) as u32);
            break '__lbl_fail;
        }
        if (((nla_put_u32(vendor_event, (1 as i32), nl_cmpl_status)) != 0) || ((nla_put_u32(vendor_event, (2 as i32), (*(cmpl_event)).num_received_samples)) != 0)) {
            break '__lbl_fail;
        }
        cfg80211_vendor_event(vendor_event, (2080 as u32));
        return (0 as u32);
    } // label: fail
    kfree_skb(vendor_event);
    return status;
    0 as u32
}

// source line 895
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_spectral_scan_get_cap(mut wiphy: *mut wiphy, mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut scaps: *mut spectral_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_caps);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut sscan_req: spectral_cp_request = core::mem::zeroed::<spectral_cp_request>();
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut ret__1: i32 = 0 as i32;
    let mut ret__2: i32 = 0 as i32;
    let mut ret__3: i32 = 0 as i32;
    '__lbl_fail: {
        (sscan_req).req_id = (((45 as i32)) as u8);
        status = ucfg_spectral_control(pdev, (((&raw mut (sscan_req))) as *mut spectral_cp_request));
        if (((0 as u32)) != (status)) {
            return ((22 as i32)).wrapping_neg();
        }
        scaps = (((&raw mut (*((spectral_cp_request::__fld_ptr_caps_req((((&raw mut (sscan_req))) as *mut spectral_cp_request))) as *mut spectral_scan_get_caps_request)).sscan_caps)) as *mut spectral_caps);
        skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, (((176 as u64)) as i32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  reply skb alloc failed\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_spectral_scan_get_cap\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        if ((*(scaps)).phydiag_cap) != 0 {
            if (nla_put_flag(skb, (1 as i32))) != 0 {
                break '__lbl_fail;
            }
        }
        if ((*(scaps)).radar_cap) != 0 {
            if (nla_put_flag(skb, (2 as i32))) != 0 {
                break '__lbl_fail;
            }
        }
        if ((*(scaps)).spectral_cap) != 0 {
            if (nla_put_flag(skb, (3 as i32))) != 0 {
                break '__lbl_fail;
            }
        }
        if ((*(scaps)).advncd_spectral_cap) != 0 {
            if (nla_put_flag(skb, (4 as i32))) != 0 {
                break '__lbl_fail;
            }
        }
        if (nla_put_u32(skb, (5 as i32), (*(scaps)).hw_gen)) != 0 {
            break '__lbl_fail;
        }
        if (*(scaps)).is_scaling_params_populated {
            if (nla_put_u16(skb, (6 as i32), (*(scaps)).formula_id)) != 0 {
                break '__lbl_fail;
            }
            if (nla_put_u16(skb, (7 as i32), (((*(scaps)).low_level_offset) as u16))) != 0 {
                break '__lbl_fail;
            }
            if (nla_put_u16(skb, (8 as i32), (((*(scaps)).high_level_offset) as u16))) != 0 {
                break '__lbl_fail;
            }
            if (nla_put_u16(skb, (9 as i32), (((*(scaps)).rssi_thr) as u16))) != 0 {
                break '__lbl_fail;
            }
            if (nla_put_u8(skb, (10 as i32), (*(scaps)).default_agc_max_gain)) != 0 {
                break '__lbl_fail;
            }
        }
        if (*(scaps)).agile_spectral_cap {
            ret = nla_put_flag(skb, (11 as i32));
            if (ret) != 0 {
                break '__lbl_fail;
            }
        }
        if (*(scaps)).agile_spectral_cap_160 {
            ret__1 = nla_put_flag(skb, (12 as i32));
            if (ret__1) != 0 {
                break '__lbl_fail;
            }
        }
        if (*(scaps)).agile_spectral_cap_80p80 {
            ret__2 = nla_put_flag(skb, (13 as i32));
            if (ret__2) != 0 {
                break '__lbl_fail;
            }
        }
        if (*(scaps)).agile_spectral_cap_320 {
            ret__3 = nla_put_flag(skb, (19 as i32));
            if (ret__3) != 0 {
                break '__lbl_fail;
            }
        }
        if (nla_put_u32(skb, (14 as i32), (*(scaps)).num_detectors_20mhz)) != 0 {
            break '__lbl_fail;
        }
        if (nla_put_u32(skb, (15 as i32), (*(scaps)).num_detectors_40mhz)) != 0 {
            break '__lbl_fail;
        }
        if (nla_put_u32(skb, (16 as i32), (*(scaps)).num_detectors_80mhz)) != 0 {
            break '__lbl_fail;
        }
        if (nla_put_u32(skb, (17 as i32), (*(scaps)).num_detectors_160mhz)) != 0 {
            break '__lbl_fail;
        }
        if (nla_put_u32(skb, (18 as i32), (*(scaps)).num_detectors_80p80mhz)) != 0 {
            break '__lbl_fail;
        }
        if (nla_put_u32(skb, (20 as i32), (*(scaps)).num_detectors_320mhz)) != 0 {
            break '__lbl_fail;
        }
        wlan_cfg80211_qal_devcfg_send_response(skb);
        return (0 as i32);
    } // label: fail
    kfree_skb(skb);
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 1065
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_spectral_scan_get_diag_stats(mut wiphy: *mut wiphy, mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut spetcral_diag: *mut spectral_diag_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_diag_stats);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut sscan_req: spectral_cp_request = core::mem::zeroed::<spectral_cp_request>();
    let mut status: u32 = 0 as u32;
    (sscan_req).req_id = (((46 as i32)) as u8);
    status = ucfg_spectral_control(pdev, (((&raw mut (sscan_req))) as *mut spectral_cp_request));
    if (((0 as u32)) != (status)) {
        return ((22 as i32)).wrapping_neg();
    }
    spetcral_diag = (((&raw mut (*((spectral_cp_request::__fld_ptr_diag_req((((&raw mut (sscan_req))) as *mut spectral_cp_request))) as *mut spectral_scan_get_diag_request)).sscan_diag)) as *mut spectral_diag_stats);
    skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, (((76 as u64)) as i32));
    if (!(!(skb).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  reply skb alloc failed\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_spectral_scan_get_diag_stats\0".as_ptr()) as *const u8));
        return ((12 as i32)).wrapping_neg();
    }
    if (((((((((wlan_cfg80211_nla_put_u64(skb, (1 as i32), (*(spetcral_diag)).spectral_mismatch)) != 0) || ((wlan_cfg80211_nla_put_u64(skb, (2 as i32), (*(spetcral_diag)).spectral_sec80_sfft_insufflen)) != 0))) || ((wlan_cfg80211_nla_put_u64(skb, (3 as i32), (*(spetcral_diag)).spectral_no_sec80_sfft)) != 0))) || ((wlan_cfg80211_nla_put_u64(skb, (4 as i32), (*(spetcral_diag)).spectral_vhtseg1id_mismatch)) != 0))) || ((wlan_cfg80211_nla_put_u64(skb, (5 as i32), (*(spetcral_diag)).spectral_vhtseg2id_mismatch)) != 0)) {
        kfree_skb(skb);
        return ((22 as i32)).wrapping_neg();
    }
    wlan_cfg80211_qal_devcfg_send_response(skb);
    return (0 as i32);
}

// source line 1119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_spectral_scan_get_status(mut wiphy: *mut wiphy, mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut tb: [*mut nlattr; 4] = core::mem::zeroed::<[*mut nlattr; 4]>();
    let mut sscan_state: spectral_scan_state = core::mem::zeroed::<spectral_scan_state>();
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut sscan_req: spectral_cp_request = core::mem::zeroed::<spectral_cp_request>();
    let mut sscan_mode: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    '__lbl_fail: {
        sscan_state = { let mut __init: spectral_scan_state = core::mem::zeroed();
__init.is_active = (0 as u8);
__init };
        sscan_mode = (0 as u32);
        if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (3 as i32), ((data) as *const nlattr), data_len, (((&raw const (spectral_scan_get_status_policy))) as *const nla_policy))) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral Scan config ATTR\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_spectral_scan_get_status\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null() {
            status = convert_spectral_mode_nl_to_internal(nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))) as *const nlattr)), (((&raw mut (sscan_mode))) as *mut u32));
            if (((0 as u32)) != (status)) {
                return ((22 as i32)).wrapping_neg();
            }
        }
        (sscan_req).ss_mode = sscan_mode;
        (sscan_req).req_id = (((38 as i32)) as u8);
        status = ucfg_spectral_control(pdev, (((&raw mut (sscan_req))) as *mut spectral_cp_request));
        (sscan_state).is_active = ((core::ptr::read_unaligned(((&raw mut (*((spectral_cp_request::__fld_ptr_status_req((((&raw mut (sscan_req))) as *mut spectral_cp_request))) as *mut spectral_scan_get_status_request)).is_active)) as *const bool)) as u8);
        (sscan_req).ss_mode = sscan_mode;
        (sscan_req).req_id = (((39 as i32)) as u8);
        status = ucfg_spectral_control(pdev, (((&raw mut (sscan_req))) as *mut spectral_cp_request));
        (sscan_state).is_enabled = ((core::ptr::read_unaligned(((&raw mut (*((spectral_cp_request::__fld_ptr_status_req((((&raw mut (sscan_req))) as *mut spectral_cp_request))) as *mut spectral_scan_get_status_request)).is_enabled)) as *const bool)) as u8);
        skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, (((32 as u64)) as i32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  reply skb alloc failed\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_spectral_scan_get_status\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        if ((sscan_state).is_enabled) != 0 {
            if (nla_put_flag(skb, (1 as i32))) != 0 {
                break '__lbl_fail;
            }
        }
        if ((sscan_state).is_active) != 0 {
            if (nla_put_flag(skb, (2 as i32))) != 0 {
                break '__lbl_fail;
            }
        }
        wlan_cfg80211_qal_devcfg_send_response(skb);
        return (0 as i32);
    } // label: fail
    kfree_skb(skb);
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

