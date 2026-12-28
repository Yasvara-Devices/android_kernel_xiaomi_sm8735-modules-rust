// ===========================================================================
// LAYER 1: Module Core Logic — spectral_common
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/spectral/core/spectral_common.c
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
    pub static mut spectral_dir: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
}
pub use __globals::spectral_dir;

// source line 54
unsafe extern "C" fn spectral_get_vdev(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) -> *mut wlan_objmgr_vdev {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"spectral_get_vdev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    if ((((vdev_id) as i32)) == ((255 as i32))) {
        vdev = wlan_objmgr_pdev_get_first_vdev(pdev, (((27 as i32)) as u32));
    } else {
        vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((27 as i32)) as u32));
    }
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Unable to get first vdev of pdev\0".as_ptr()) as *const u8), ((b"spectral_get_vdev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    return vdev;
}

// source line 108
unsafe extern "C" fn spectral_register_cfg80211_handlers(mut pdev: *mut wlan_objmgr_pdev) {
}

// source line 114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spectral_control_cmn(mut pdev: *mut wlan_objmgr_pdev, mut sscan_req: *mut spectral_cp_request) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut temp_debug: i32 = 0 as i32;
    let mut sp_out: spectral_config = core::mem::zeroed::<spectral_config>();
    let mut sp_in: *mut spectral_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_config);
    let mut spectralparams: *mut spectral_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_config);
    let mut sc: *mut spectral_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_context);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_rxchainmask: u8 = 0 as u8;
    let mut smode: u32 = 0 as u32;
    let mut err: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ret: u32 = 0 as u32;
    let mut param: spectral_cp_param = core::mem::zeroed::<spectral_cp_param>();
    let mut caps: *mut spectral_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_caps);
    let mut diag: *mut spectral_diag_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_diag_stats);
    let mut chan_width: u32 = 0 as u32;
    '__lbl_bad: {
        status = (((16 as i32)) as u32);
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        vdev_rxchainmask = (0 as u8);
        smode = (*(sscan_req)).ss_mode;
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL!\0".as_ptr()) as *const u8), ((b"spectral_control_cmn\0".as_ptr()) as *const u8));
            break '__lbl_bad;
        }
        sc = spectral_get_spectral_ctx_from_pdev(pdev);
        if (!(!(sc).is_null())) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral context is NULL!\0".as_ptr()) as *const u8), ((b"spectral_control_cmn\0".as_ptr()) as *const u8));
            break '__lbl_bad;
        }
        match (((((*(sscan_req)).req_id) as i32)) as i128) {
            30 => '__kf_sw_1: {
                err = (((&raw mut ((*(sscan_req)).config_req).sscan_err_code)) as *mut u32);
                sp_in = (((&raw mut ((*(sscan_req)).config_req).sscan_config)) as *mut spectral_config);
                if (((((*(sp_in)).ss_count) as i32)) != ((65535 as i32))) {
                    (param).id = (((3 as i32)) as u32);
                    (param).value = (((*(sp_in)).ss_count) as u32);
                    ret = (((*(sc)).sptrlc_set_spectral_config).unwrap_unchecked())(pdev, (((((&raw mut (param))) as *mut spectral_cp_param)) as *const spectral_cp_param), smode, err);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                if (((((*(sp_in)).ss_fft_period) as i32)) != ((65535 as i32))) {
                    (param).id = (0 as u32);
                    (param).value = (((*(sp_in)).ss_fft_period) as u32);
                    ret = (((*(sc)).sptrlc_set_spectral_config).unwrap_unchecked())(pdev, (((((&raw mut (param))) as *mut spectral_cp_param)) as *const spectral_cp_param), smode, err);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                if (((((*(sp_in)).ss_period) as i32)) != ((65535 as i32))) {
                    (param).id = (((1 as i32)) as u32);
                    (param).value = (((*(sp_in)).ss_period) as u32);
                    ret = (((*(sc)).sptrlc_set_spectral_config).unwrap_unchecked())(pdev, (((((&raw mut (param))) as *mut spectral_cp_param)) as *const spectral_cp_param), smode, err);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                if (((((*(sp_in)).ss_recapture) as i32)) != ((65535 as i32))) {
                    (param).id = (((2 as i32)) as u32);
                    (param).value = (((*(sp_in)).ss_recapture) as u32);
                    ret = (((*(sc)).sptrlc_set_spectral_config).unwrap_unchecked())(pdev, (((((&raw mut (param))) as *mut spectral_cp_param)) as *const spectral_cp_param), smode, err);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                if (((((*(sp_in)).ss_short_report) as i32)) != ((65535 as i32))) {
                    (param).id = (((4 as i32)) as u32);
                    (param).value = (((if ((((*(sp_in)).ss_short_report) as u32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
                    ret = (((*(sc)).sptrlc_set_spectral_config).unwrap_unchecked())(pdev, (((((&raw mut (param))) as *mut spectral_cp_param)) as *const spectral_cp_param), smode, err);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                if (((((*(sp_in)).ss_spectral_pri) as i32)) != ((65535 as i32))) {
                    (param).id = (((5 as i32)) as u32);
                    (param).value = (((*(sp_in)).ss_spectral_pri) as u32);
                    ret = (((*(sc)).sptrlc_set_spectral_config).unwrap_unchecked())(pdev, (((((&raw mut (param))) as *mut spectral_cp_param)) as *const spectral_cp_param), smode, err);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                if (((((*(sp_in)).ss_fft_size) as i32)) != ((65535 as i32))) {
                    (param).id = (((6 as i32)) as u32);
                    (param).value = (((*(sp_in)).ss_fft_size) as u32);
                    ret = (((*(sc)).sptrlc_set_spectral_config).unwrap_unchecked())(pdev, (((((&raw mut (param))) as *mut spectral_cp_param)) as *const spectral_cp_param), smode, err);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                if (((((*(sp_in)).ss_gc_ena) as i32)) != ((65535 as i32))) {
                    (param).id = (((7 as i32)) as u32);
                    (param).value = (((*(sp_in)).ss_gc_ena) as u32);
                    ret = (((*(sc)).sptrlc_set_spectral_config).unwrap_unchecked())(pdev, (((((&raw mut (param))) as *mut spectral_cp_param)) as *const spectral_cp_param), smode, err);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                if (((((*(sp_in)).ss_restart_ena) as i32)) != ((65535 as i32))) {
                    (param).id = (((8 as i32)) as u32);
                    (param).value = (((*(sp_in)).ss_restart_ena) as u32);
                    ret = (((*(sc)).sptrlc_set_spectral_config).unwrap_unchecked())(pdev, (((((&raw mut (param))) as *mut spectral_cp_param)) as *const spectral_cp_param), smode, err);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                if (((((*(sp_in)).ss_noise_floor_ref) as i32)) != ((65535 as i32))) {
                    (param).id = (((9 as i32)) as u32);
                    (param).value = (((*(sp_in)).ss_noise_floor_ref) as u32);
                    ret = (((*(sc)).sptrlc_set_spectral_config).unwrap_unchecked())(pdev, (((((&raw mut (param))) as *mut spectral_cp_param)) as *const spectral_cp_param), smode, err);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                if (((((*(sp_in)).ss_init_delay) as i32)) != ((65535 as i32))) {
                    (param).id = (((10 as i32)) as u32);
                    (param).value = (((*(sp_in)).ss_init_delay) as u32);
                    ret = (((*(sc)).sptrlc_set_spectral_config).unwrap_unchecked())(pdev, (((((&raw mut (param))) as *mut spectral_cp_param)) as *const spectral_cp_param), smode, err);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                if (((((*(sp_in)).ss_nb_tone_thr) as i32)) != ((65535 as i32))) {
                    (param).id = (((11 as i32)) as u32);
                    (param).value = (((*(sp_in)).ss_nb_tone_thr) as u32);
                    ret = (((*(sc)).sptrlc_set_spectral_config).unwrap_unchecked())(pdev, (((((&raw mut (param))) as *mut spectral_cp_param)) as *const spectral_cp_param), smode, err);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                if (((((*(sp_in)).ss_str_bin_thr) as i32)) != ((65535 as i32))) {
                    (param).id = (((12 as i32)) as u32);
                    (param).value = (((*(sp_in)).ss_str_bin_thr) as u32);
                    ret = (((*(sc)).sptrlc_set_spectral_config).unwrap_unchecked())(pdev, (((((&raw mut (param))) as *mut spectral_cp_param)) as *const spectral_cp_param), smode, err);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                if (((((*(sp_in)).ss_wb_rpt_mode) as i32)) != ((65535 as i32))) {
                    (param).id = (((13 as i32)) as u32);
                    (param).value = (((*(sp_in)).ss_wb_rpt_mode) as u32);
                    ret = (((*(sc)).sptrlc_set_spectral_config).unwrap_unchecked())(pdev, (((((&raw mut (param))) as *mut spectral_cp_param)) as *const spectral_cp_param), smode, err);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                if (((((*(sp_in)).ss_rssi_rpt_mode) as i32)) != ((65535 as i32))) {
                    (param).id = (((14 as i32)) as u32);
                    (param).value = (((*(sp_in)).ss_rssi_rpt_mode) as u32);
                    ret = (((*(sc)).sptrlc_set_spectral_config).unwrap_unchecked())(pdev, (((((&raw mut (param))) as *mut spectral_cp_param)) as *const spectral_cp_param), smode, err);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                if (((((*(sp_in)).ss_rssi_thr) as i32)) != ((65535 as i32))) {
                    (param).id = (((15 as i32)) as u32);
                    (param).value = (((*(sp_in)).ss_rssi_thr) as u32);
                    ret = (((*(sc)).sptrlc_set_spectral_config).unwrap_unchecked())(pdev, (((((&raw mut (param))) as *mut spectral_cp_param)) as *const spectral_cp_param), smode, err);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                if (((((*(sp_in)).ss_pwr_format) as i32)) != ((65535 as i32))) {
                    (param).id = (((16 as i32)) as u32);
                    (param).value = (((*(sp_in)).ss_pwr_format) as u32);
                    ret = (((*(sc)).sptrlc_set_spectral_config).unwrap_unchecked())(pdev, (((((&raw mut (param))) as *mut spectral_cp_param)) as *const spectral_cp_param), smode, err);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                if (((((*(sp_in)).ss_rpt_mode) as i32)) != ((65535 as i32))) {
                    (param).id = (((17 as i32)) as u32);
                    (param).value = (((*(sp_in)).ss_rpt_mode) as u32);
                    ret = (((*(sc)).sptrlc_set_spectral_config).unwrap_unchecked())(pdev, (((((&raw mut (param))) as *mut spectral_cp_param)) as *const spectral_cp_param), smode, err);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                if (((((*(sp_in)).ss_bin_scale) as i32)) != ((65535 as i32))) {
                    (param).id = (((18 as i32)) as u32);
                    (param).value = (((*(sp_in)).ss_bin_scale) as u32);
                    ret = (((*(sc)).sptrlc_set_spectral_config).unwrap_unchecked())(pdev, (((((&raw mut (param))) as *mut spectral_cp_param)) as *const spectral_cp_param), smode, err);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                if (((((*(sp_in)).ss_dbm_adj) as i32)) != ((65535 as i32))) {
                    (param).id = (((19 as i32)) as u32);
                    (param).value = (((*(sp_in)).ss_dbm_adj) as u32);
                    ret = (((*(sc)).sptrlc_set_spectral_config).unwrap_unchecked())(pdev, (((((&raw mut (param))) as *mut spectral_cp_param)) as *const spectral_cp_param), smode, err);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                if (((((*(sp_in)).ss_chn_mask) as i32)) != ((65535 as i32))) {
                    vdev = spectral_get_vdev(pdev, (*(sscan_req)).vdev_id);
                    if (!(!(vdev).is_null())) {
                        break '__lbl_bad;
                    }
                    vdev_rxchainmask = wlan_vdev_mlme_get_rxchainmask(vdev);
                    wlan_objmgr_vdev_release_ref(vdev, (((27 as i32)) as u32));
                    if (!(((((((*(sp_in)).ss_chn_mask) as i32)) & (((vdev_rxchainmask) as i32)))) != 0)) {
                        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral Chainmask - Inactive Rx antenna chain cannot be an active spectral chain\0".as_ptr()) as *const u8), ((b"spectral_control_cmn\0".as_ptr()) as *const u8));
                        break '__lbl_bad;
                    } else {
                        (param).id = (((20 as i32)) as u32);
                        (param).value = (((*(sp_in)).ss_chn_mask) as u32);
                        ret = (((*(sc)).sptrlc_set_spectral_config).unwrap_unchecked())(pdev, (((((&raw mut (param))) as *mut spectral_cp_param)) as *const spectral_cp_param), smode, err);
                        if (((0 as u32)) != (ret)) {
                            break '__lbl_bad;
                        }
                    }
                }
                if ((((*(sp_in)).ss_frequency).cfreq1) != ((((65535 as i32)) as u32))) {
                    (param).id = (((24 as i32)) as u32);
                    core::ptr::write_unaligned(((&raw mut (*((spectral_cp_param::__fld_ptr_freq((((&raw mut (param))) as *mut spectral_cp_param))) as *mut spectral_config_frequency)).cfreq1)) as *mut u32, ((*(sp_in)).ss_frequency).cfreq1);
                    core::ptr::write_unaligned(((&raw mut (*((spectral_cp_param::__fld_ptr_freq((((&raw mut (param))) as *mut spectral_cp_param))) as *mut spectral_config_frequency)).cfreq2)) as *mut u32, ((*(sp_in)).ss_frequency).cfreq2);
                    ret = (((*(sc)).sptrlc_set_spectral_config).unwrap_unchecked())(pdev, (((((&raw mut (param))) as *mut spectral_cp_param)) as *const spectral_cp_param), smode, err);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                if (((((*(sp_in)).ss_bandwidth) as i32)) != ((65535 as i32))) {
                    (param).id = (((26 as i32)) as u32);
                    (param).value = (((*(sp_in)).ss_bandwidth) as u32);
                    ret = (((*(sc)).sptrlc_set_spectral_config).unwrap_unchecked())(pdev, (((((&raw mut (param))) as *mut spectral_cp_param)) as *const spectral_cp_param), smode, err);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                if (((*(sp_in)).ss_completion_timeout) != ((((65535 as i32)) as u32))) {
                    (param).id = (((27 as i32)) as u32);
                    (param).value = (*(sp_in)).ss_completion_timeout;
                    ret = (((*(sc)).sptrlc_set_spectral_config).unwrap_unchecked())(pdev, (((((&raw mut (param))) as *mut spectral_cp_param)) as *const spectral_cp_param), smode, err);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                break '__kf_sw_1;
            },
            31 => '__kf_sw_1: {
                (((*(sc)).sptrlc_get_spectral_config).unwrap_unchecked())(pdev, (((&raw mut (sp_out))) as *mut spectral_config), smode);
                spectralparams = (((&raw mut ((*(sscan_req)).config_req).sscan_config)) as *mut spectral_config);
                (*(spectralparams)).ss_fft_period = (sp_out).ss_fft_period;
                (*(spectralparams)).ss_period = (sp_out).ss_period;
                (*(spectralparams)).ss_recapture = (sp_out).ss_recapture;
                (*(spectralparams)).ss_count = (sp_out).ss_count;
                (*(spectralparams)).ss_short_report = (sp_out).ss_short_report;
                (*(spectralparams)).ss_spectral_pri = (sp_out).ss_spectral_pri;
                (*(spectralparams)).ss_fft_size = (sp_out).ss_fft_size;
                (*(spectralparams)).ss_gc_ena = (sp_out).ss_gc_ena;
                (*(spectralparams)).ss_restart_ena = (sp_out).ss_restart_ena;
                (*(spectralparams)).ss_noise_floor_ref = (sp_out).ss_noise_floor_ref;
                (*(spectralparams)).ss_init_delay = (sp_out).ss_init_delay;
                (*(spectralparams)).ss_nb_tone_thr = (sp_out).ss_nb_tone_thr;
                (*(spectralparams)).ss_str_bin_thr = (sp_out).ss_str_bin_thr;
                (*(spectralparams)).ss_wb_rpt_mode = (sp_out).ss_wb_rpt_mode;
                (*(spectralparams)).ss_rssi_rpt_mode = (sp_out).ss_rssi_rpt_mode;
                (*(spectralparams)).ss_rssi_thr = (sp_out).ss_rssi_thr;
                (*(spectralparams)).ss_pwr_format = (sp_out).ss_pwr_format;
                (*(spectralparams)).ss_rpt_mode = (sp_out).ss_rpt_mode;
                (*(spectralparams)).ss_bin_scale = (sp_out).ss_bin_scale;
                (*(spectralparams)).ss_dbm_adj = (sp_out).ss_dbm_adj;
                (*(spectralparams)).ss_chn_mask = (sp_out).ss_chn_mask;
                (*(spectralparams)).ss_frequency = (sp_out).ss_frequency;
                (*(spectralparams)).ss_bandwidth = (sp_out).ss_bandwidth;
                (*(spectralparams)).ss_completion_timeout = (sp_out).ss_completion_timeout;
                break '__kf_sw_1;
            },
            38 => '__kf_sw_1: {
                core::ptr::write_unaligned(((&raw mut (*((spectral_cp_request::__fld_ptr_status_req(((sscan_req) as *mut spectral_cp_request))) as *mut spectral_scan_get_status_request)).is_active)) as *mut bool, (((*(sc)).sptrlc_is_spectral_active).unwrap_unchecked())(pdev, smode));
                break '__kf_sw_1;
            },
            39 => '__kf_sw_1: {
                core::ptr::write_unaligned(((&raw mut (*((spectral_cp_request::__fld_ptr_status_req(((sscan_req) as *mut spectral_cp_request))) as *mut spectral_scan_get_status_request)).is_enabled)) as *mut bool, (((*(sc)).sptrlc_is_spectral_enabled).unwrap_unchecked())(pdev, smode));
                break '__kf_sw_1;
            },
            37 => '__kf_sw_1: {
                temp_debug = ((core::ptr::read_unaligned(((&raw mut (*((spectral_cp_request::__fld_ptr_debug_req(((sscan_req) as *mut spectral_cp_request))) as *mut spectral_scan_debug_request)).spectral_dbg_level)) as *const u32)) as i32);
                (((*(sc)).sptrlc_set_debug_level).unwrap_unchecked())(pdev, ((temp_debug) as u32));
                break '__kf_sw_1;
            },
            52 => '__kf_sw_1: {
                core::ptr::write_unaligned(((&raw mut (*((spectral_cp_request::__fld_ptr_debug_req(((sscan_req) as *mut spectral_cp_request))) as *mut spectral_scan_debug_request)).spectral_dbg_level)) as *mut u32, (((*(sc)).sptrlc_get_debug_level).unwrap_unchecked())(pdev));
                break '__kf_sw_1;
            },
            35 => '__kf_sw_1: {
                err = (((&raw mut (*((spectral_cp_request::__fld_ptr_action_req(((sscan_req) as *mut spectral_cp_request))) as *mut spectral_scan_action_request)).sscan_err_code)) as *mut u32);
                ret = (((*(sc)).sptrlc_start_spectral_scan).unwrap_unchecked())(pdev, (*(sscan_req)).vdev_id, smode, err);
                if (((0 as u32)) != (ret)) {
                    break '__lbl_bad;
                }
                break '__kf_sw_1;
            },
            36 => '__kf_sw_1: {
                err = (((&raw mut (*((spectral_cp_request::__fld_ptr_action_req(((sscan_req) as *mut spectral_cp_request))) as *mut spectral_scan_action_request)).sscan_err_code)) as *mut u32);
                ret = (((*(sc)).sptrlc_stop_spectral_scan).unwrap_unchecked())(pdev, smode, err);
                if (((0 as u32)) != (ret)) {
                    break '__lbl_bad;
                }
                break '__kf_sw_1;
            },
            45 => '__kf_sw_1: {
                {
                    caps = (((&raw mut (*((spectral_cp_request::__fld_ptr_caps_req(((sscan_req) as *mut spectral_cp_request))) as *mut spectral_scan_get_caps_request)).sscan_caps)) as *mut spectral_caps);
                    ret = (((*(sc)).sptrlc_get_spectral_capinfo).unwrap_unchecked())(pdev, caps);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                break '__kf_sw_1;
            },
            46 => '__kf_sw_1: {
                {
                    diag = (((&raw mut (*((spectral_cp_request::__fld_ptr_diag_req(((sscan_req) as *mut spectral_cp_request))) as *mut spectral_scan_get_diag_request)).sscan_diag)) as *mut spectral_diag_stats);
                    ret = (((*(sc)).sptrlc_get_spectral_diagstats).unwrap_unchecked())(pdev, diag);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_bad;
                    }
                }
                break '__kf_sw_1;
            },
            47 => '__kf_sw_1: {
                {
                    vdev = spectral_get_vdev(pdev, (*(sscan_req)).vdev_id);
                    if (!(!(vdev).is_null())) {
                        break '__lbl_bad;
                    }
                    chan_width = spectral_vdev_get_ch_width(vdev);
                    wlan_objmgr_vdev_release_ref(vdev, (((27 as i32)) as u32));
                    core::ptr::write_unaligned(((&raw mut (*((spectral_cp_request::__fld_ptr_chan_width_req(((sscan_req) as *mut spectral_cp_request))) as *mut spectral_scan_get_chan_width_request)).chan_width)) as *mut u32, chan_width);
                }
                break '__kf_sw_1;
            },
            53 => '__kf_sw_1: {
                if ((*(sc)).sptrlc_set_dma_debug).is_some() {
                    (((*(sc)).sptrlc_set_dma_debug).unwrap_unchecked())(pdev, core::ptr::read_unaligned(((&raw mut (*((spectral_cp_request::__fld_ptr_dma_debug_req(((sscan_req) as *mut spectral_cp_request))) as *mut spectral_scan_dma_debug_request)).dma_debug_type)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((spectral_cp_request::__fld_ptr_dma_debug_req(((sscan_req) as *mut spectral_cp_request))) as *mut spectral_scan_dma_debug_request)).dma_debug_enable)) as *const bool));
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__lbl_bad;
                break '__kf_sw_1;
            },
        }
        status = (0 as u32);
    } // label: bad
    return status;
    0 as u32
}

// source line 515
unsafe extern "C" fn spectral_ctx_deinit(mut sc: *mut spectral_context) {
    if !(sc).is_null() {
        (*(sc)).sptrlc_ucfg_phyerr_config = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> i32>::None);
        (*(sc)).sptrlc_pdev_spectral_init = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> *mut core::ffi::c_void>::None);
        (*(sc)).sptrlc_pdev_spectral_deinit = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev)>::None);
        (*(sc)).sptrlc_psoc_spectral_init = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> *mut core::ffi::c_void>::None);
        (*(sc)).sptrlc_psoc_spectral_deinit = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc)>::None);
        (*(sc)).sptrlc_set_spectral_config = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *const spectral_cp_param, u32, *mut u32) -> u32>::None);
        (*(sc)).sptrlc_get_spectral_config = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut spectral_config, u32) -> u32>::None);
        (*(sc)).sptrlc_start_spectral_scan = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u8, u32, *mut u32) -> u32>::None);
        (*(sc)).sptrlc_stop_spectral_scan = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u32, *mut u32) -> u32>::None);
        (*(sc)).sptrlc_is_spectral_active = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u32) -> bool>::None);
        (*(sc)).sptrlc_is_spectral_enabled = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u32) -> bool>::None);
        (*(sc)).sptrlc_set_debug_level = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u32) -> u32>::None);
        (*(sc)).sptrlc_get_debug_level = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> u32>::None);
        (*(sc)).sptrlc_get_spectral_capinfo = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut spectral_caps) -> u32>::None);
        (*(sc)).sptrlc_get_spectral_diagstats = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut spectral_diag_stats) -> u32>::None);
    }
}

// source line 537
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_spectral_psoc_obj_create_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut sc: *mut spectral_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_context);
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"wlan_spectral_psoc_obj_create_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wlan_spectral_init_psoc_feature_cap(psoc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to initialize spectral pdev feature caps\0".as_ptr()) as *const u8), ((b"wlan_spectral_psoc_obj_create_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if wlan_spectral_is_feature_disabled_psoc(psoc) {
        qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Spectral feature is disabled\0".as_ptr()) as *const u8), ((b"wlan_spectral_psoc_obj_create_handler\0".as_ptr()) as *const u8));
        return (((39 as i32)) as u32);
    }
    sc = ((__qdf_mem_malloc((240u64), ((b"wlan_spectral_psoc_obj_create_handler\0".as_ptr()) as *const u8), (((559 as i32)) as u32))) as *mut spectral_context);
    if (!(!(sc).is_null())) {
        return (((2 as i32)) as u32);
    }
    qdf_mem_zero(((sc) as *mut core::ffi::c_void), (((240u64)) as u32));
    (*(sc)).psoc_obj = psoc;
    if ((wlan_objmgr_psoc_get_dev_type(psoc)) == ((((1 as i32)) as u32))) {
        spectral_ctx_init_ol(sc);
    }
    wlan_objmgr_psoc_component_obj_attach(psoc, (((19 as i32)) as u32), ((sc) as *mut core::ffi::c_void), (0 as u32));
    return (0 as u32);
}

// source line 574
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_spectral_psoc_obj_destroy_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut sc: *mut spectral_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_context);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"wlan_spectral_psoc_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if wlan_spectral_is_feature_disabled_psoc(psoc) {
        qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Spectral feature is disabled\0".as_ptr()) as *const u8), ((b"wlan_spectral_psoc_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((39 as i32)) as u32);
    }
    sc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((19 as i32)) as u32))) as *mut spectral_context);
    if !(sc).is_null() {
        wlan_objmgr_psoc_component_obj_detach(psoc, (((19 as i32)) as u32), ((sc) as *mut core::ffi::c_void));
        spectral_ctx_deinit(sc);
        __qdf_mem_free(((sc) as *mut core::ffi::c_void));
    }
    return (0 as u32);
}

// source line 604
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_spectral_pdev_obj_create_handler(mut pdev: *mut wlan_objmgr_pdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut ps: *mut pdev_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_spectral);
    let mut sc: *mut spectral_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_context);
    let mut target_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    '__lbl_cleanup: {
        ps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_spectral);
        sc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_context);
        target_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL\0".as_ptr()) as *const u8), ((b"wlan_spectral_pdev_obj_create_handler\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        status = wlan_spectral_init_pdev_feature_caps(pdev);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to initialize spectral pdev feature caps\0".as_ptr()) as *const u8), ((b"wlan_spectral_pdev_obj_create_handler\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        if wlan_spectral_is_feature_disabled_pdev(pdev) {
            qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Spectral feature is disabled\0".as_ptr()) as *const u8), ((b"wlan_spectral_pdev_obj_create_handler\0".as_ptr()) as *const u8));
            return (((39 as i32)) as u32);
        }
        ps = ((__qdf_mem_malloc((56u64), ((b"wlan_spectral_pdev_obj_create_handler\0".as_ptr()) as *const u8), (((628 as i32)) as u32))) as *mut pdev_spectral);
        if (!(!(ps).is_null())) {
            return (((2 as i32)) as u32);
        }
        sc = spectral_get_spectral_ctx_from_pdev(pdev);
        if (!(!(sc).is_null())) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral context is NULL!\0".as_ptr()) as *const u8), ((b"wlan_spectral_pdev_obj_create_handler\0".as_ptr()) as *const u8));
            break '__lbl_cleanup;
        }
        qdf_mem_zero(((ps) as *mut core::ffi::c_void), (((56u64)) as u32));
        (*(ps)).psptrl_pdev = pdev;
        spectral_register_cfg80211_handlers(pdev);
        if ((*(sc)).sptrlc_pdev_spectral_init).is_some() {
            target_handle = (((*(sc)).sptrlc_pdev_spectral_init).unwrap_unchecked())(pdev);
            if (!(!(target_handle).is_null())) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral lmac object is NULL!\0".as_ptr()) as *const u8), ((b"wlan_spectral_pdev_obj_create_handler\0".as_ptr()) as *const u8));
                break '__lbl_cleanup;
            }
            (*(ps)).psptrl_target_handle = target_handle;
        }
        wlan_objmgr_pdev_component_obj_attach(pdev, (((19 as i32)) as u32), ((ps) as *mut core::ffi::c_void), (0 as u32));
        return (0 as u32);
    } // label: cleanup
    __qdf_mem_free(((ps) as *mut core::ffi::c_void));
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 660
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_spectral_pdev_obj_destroy_handler(mut pdev: *mut wlan_objmgr_pdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut ps: *mut pdev_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_spectral);
    let mut sc: *mut spectral_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_context);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL\0".as_ptr()) as *const u8), ((b"wlan_spectral_pdev_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if wlan_spectral_is_feature_disabled_pdev(pdev) {
        qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Spectral feature is disabled\0".as_ptr()) as *const u8), ((b"wlan_spectral_pdev_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((39 as i32)) as u32);
    }
    sc = spectral_get_spectral_ctx_from_pdev(pdev);
    if (!(!(sc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral context is NULL!\0".as_ptr()) as *const u8), ((b"wlan_spectral_pdev_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ps = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((19 as i32)) as u32))) as *mut pdev_spectral);
    if !(ps).is_null() {
        if ((*(sc)).sptrlc_pdev_spectral_deinit).is_some() {
            (((*(sc)).sptrlc_pdev_spectral_deinit).unwrap_unchecked())(pdev);
        }
        (*(ps)).psptrl_target_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        wlan_objmgr_pdev_component_obj_detach(pdev, (((19 as i32)) as u32), ((ps) as *mut core::ffi::c_void));
        __qdf_mem_free(((ps) as *mut core::ffi::c_void));
    }
    return (0 as u32);
}

// source line 696
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_spectral_directory() -> *mut dentry {
    return spectral_dir;
}

