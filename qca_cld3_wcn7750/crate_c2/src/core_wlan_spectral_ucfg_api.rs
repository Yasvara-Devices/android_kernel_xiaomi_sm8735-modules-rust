// ===========================================================================
// LAYER 1: Module Core Logic — wlan_spectral_ucfg_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/spectral/dispatcher/src/wlan_spectral_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_spectral_control: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_spectral_control ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_spectral_create_cp_req: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_spectral_create_cp_req ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_spectral_extract_response: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_spectral_extract_response ; .previous");

// source line 28
unsafe extern "C" fn ucfg_spectral_is_mode_specific_request(mut spectral_cp_request_id: u8) -> bool {
    let mut mode_specific_request: bool = false;
    match ((((spectral_cp_request_id) as i32)) as i128) {
        30 | 31 | 38 | 39 | 35 | 36 => '__kf_sw_1: {
            mode_specific_request = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        37 | 52 | 45 | 46 | 47 | 53 => '__kf_sw_1: {
            mode_specific_request = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid spectral cp request id %u\0".as_ptr()) as *const u8), ((b"ucfg_spectral_is_mode_specific_request\0".as_ptr()) as *const u8), ((spectral_cp_request_id) as i32));
            mode_specific_request = ((0 as i32)) != 0;
        },
    }
    return mode_specific_request;
}

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_spectral_control(mut pdev: *mut wlan_objmgr_pdev, mut sscan_req: *mut spectral_cp_request) -> u32 {
    let mut sc: *mut spectral_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_context);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL!\0".as_ptr()) as *const u8), ((b"ucfg_spectral_control\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if wlan_spectral_is_feature_disabled_pdev(pdev) {
        qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Spectral feature is disabled\0".as_ptr()) as *const u8), ((b"ucfg_spectral_control\0".as_ptr()) as *const u8));
        return (((39 as i32)) as u32);
    }
    if (((((ucfg_spectral_is_mode_specific_request((*(sscan_req)).req_id)) as i32)) != 0) && ((((wlan_spectral_is_mode_disabled_pdev(pdev, (*(sscan_req)).ss_mode)) as i32)) != 0)) {
        qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Spectral mode %d is disabled\0".as_ptr()) as *const u8), ((b"ucfg_spectral_control\0".as_ptr()) as *const u8), (*(sscan_req)).ss_mode);
        return (((11 as i32)) as u32);
    }
    sc = spectral_get_spectral_ctx_from_pdev(pdev);
    if (!(!(sc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral context is NULL!\0".as_ptr()) as *const u8), ((b"ucfg_spectral_control\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return (((*(sc)).sptrlc_spectral_control).unwrap_unchecked())(pdev, sscan_req);
}

// source line 94
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_spectral_scan_set_ppid(mut pdev: *mut wlan_objmgr_pdev, mut ppid: u32) {
    let mut ps: *mut pdev_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_spectral);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL!\0".as_ptr()) as *const u8), ((b"ucfg_spectral_scan_set_ppid\0".as_ptr()) as *const u8));
        return;
    }
    ps = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((19 as i32)) as u32))) as *mut pdev_spectral);
    if (!(!(ps).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral context is NULL!\0".as_ptr()) as *const u8), ((b"ucfg_spectral_scan_set_ppid\0".as_ptr()) as *const u8));
        return;
    }
    (*(ps)).spectral_pid = ppid;
    __qdf_trace_noop((((86 as i32)) as u32), ((b"spectral ppid: %d\0".as_ptr()) as *const u8), ppid);
    return;
}

// source line 114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_spectral_create_cp_req(mut sscan_req: *mut spectral_cp_request, mut indata: *mut core::ffi::c_void, mut insize: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_bad: {
        status = (0 as u32);
        match (((((*(sscan_req)).req_id) as i32)) as i128) {
            30 => '__kf_sw_1: {
                {
                    if ((((((insize) as u64)) < ((80u64)))) || ((!(!(indata).is_null())))) {
                        status = (((16 as i32)) as u32);
                        break '__lbl_bad;
                    }
                    qdf_mem_copy((((((&raw mut ((*(sscan_req)).config_req).sscan_config)) as *mut spectral_config)) as *mut core::ffi::c_void), ((indata) as *const core::ffi::c_void), (((80u64)) as u32));
                }
                break '__kf_sw_1;
            },
            37 => '__kf_sw_1: {
                {
                    if ((((((insize) as u64)) < ((4u64)))) || ((!(!(indata).is_null())))) {
                        status = (((16 as i32)) as u32);
                        break '__lbl_bad;
                    }
                    core::ptr::write_unaligned(((&raw mut (*((spectral_cp_request::__fld_ptr_debug_req(((sscan_req) as *mut spectral_cp_request))) as *mut spectral_scan_debug_request)).spectral_dbg_level)) as *mut u32, (*(((indata) as *mut u32))));
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
    } // label: bad
    return status;
    0 as u32
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_spectral_extract_response(mut sscan_req: *mut spectral_cp_request, mut outdata: *mut core::ffi::c_void, mut outsize: *mut u32) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_bad: {
        status = (0 as u32);
        match (((((*(sscan_req)).req_id) as i32)) as i128) {
            31 => '__kf_sw_1: {
                {
                    if (((((!(!(outdata).is_null()))) || ((!(!(outsize).is_null()))))) || ((((((*(outsize))) as u64)) < ((80u64))))) {
                        status = (((16 as i32)) as u32);
                        break '__lbl_bad;
                    }
                    (*(outsize)) = (((80u64)) as u32);
                    qdf_mem_copy(outdata, (((((&raw mut ((*(sscan_req)).config_req).sscan_config)) as *mut spectral_config)) as *const core::ffi::c_void), (((80u64)) as u32));
                }
                break '__kf_sw_1;
            },
            38 => '__kf_sw_1: {
                {
                    if (((((!(!(outdata).is_null()))) || ((!(!(outsize).is_null()))))) || ((((((*(outsize))) as u64)) < ((4u64))))) {
                        status = (((16 as i32)) as u32);
                        break '__lbl_bad;
                    }
                    (*(outsize)) = (((4u64)) as u32);
                    (*(((outdata) as *mut u32))) = ((core::ptr::read_unaligned(((&raw mut (*((spectral_cp_request::__fld_ptr_status_req(((sscan_req) as *mut spectral_cp_request))) as *mut spectral_scan_get_status_request)).is_active)) as *const bool)) as u32);
                }
                break '__kf_sw_1;
            },
            39 => '__kf_sw_1: {
                {
                    if (((((!(!(outdata).is_null()))) || ((!(!(outsize).is_null()))))) || ((((((*(outsize))) as u64)) < ((4u64))))) {
                        status = (((16 as i32)) as u32);
                        break '__lbl_bad;
                    }
                    (*(outsize)) = (((4u64)) as u32);
                    (*(((outdata) as *mut u32))) = ((core::ptr::read_unaligned(((&raw mut (*((spectral_cp_request::__fld_ptr_status_req(((sscan_req) as *mut spectral_cp_request))) as *mut spectral_scan_get_status_request)).is_enabled)) as *const bool)) as u32);
                }
                break '__kf_sw_1;
            },
            52 => '__kf_sw_1: {
                {
                    if (((((!(!(outdata).is_null()))) || ((!(!(outsize).is_null()))))) || ((((((*(outsize))) as u64)) < ((4u64))))) {
                        status = (((16 as i32)) as u32);
                        break '__lbl_bad;
                    }
                    (*(outsize)) = (((4u64)) as u32);
                    (*(((outdata) as *mut u32))) = core::ptr::read_unaligned(((&raw mut (*((spectral_cp_request::__fld_ptr_debug_req(((sscan_req) as *mut spectral_cp_request))) as *mut spectral_scan_debug_request)).spectral_dbg_level)) as *const u32);
                }
                break '__kf_sw_1;
            },
            45 => '__kf_sw_1: {
                {
                    if (((((!(!(outdata).is_null()))) || ((!(!(outsize).is_null()))))) || ((((((*(outsize))) as u64)) < ((48u64))))) {
                        status = (((16 as i32)) as u32);
                        break '__lbl_bad;
                    }
                    (*(outsize)) = (((48u64)) as u32);
                    qdf_mem_copy(outdata, (((((&raw mut (*((spectral_cp_request::__fld_ptr_caps_req(((sscan_req) as *mut spectral_cp_request))) as *mut spectral_scan_get_caps_request)).sscan_caps)) as *mut spectral_caps)) as *const core::ffi::c_void), (((48u64)) as u32));
                }
                break '__kf_sw_1;
            },
            46 => '__kf_sw_1: {
                {
                    if (((((!(!(outdata).is_null()))) || ((!(!(outsize).is_null()))))) || ((((((*(outsize))) as u64)) < ((48u64))))) {
                        status = (((16 as i32)) as u32);
                        break '__lbl_bad;
                    }
                    (*(outsize)) = (((48u64)) as u32);
                    qdf_mem_copy(outdata, (((((&raw mut (*((spectral_cp_request::__fld_ptr_diag_req(((sscan_req) as *mut spectral_cp_request))) as *mut spectral_scan_get_diag_request)).sscan_diag)) as *mut spectral_diag_stats)) as *const core::ffi::c_void), (((48u64)) as u32));
                }
                break '__kf_sw_1;
            },
            47 => '__kf_sw_1: {
                {
                    if (((((!(!(outdata).is_null()))) || ((!(!(outsize).is_null()))))) || ((((((*(outsize))) as u64)) < ((4u64))))) {
                        status = (((16 as i32)) as u32);
                        break '__lbl_bad;
                    }
                    (*(outsize)) = (((4u64)) as u32);
                    (*(((outdata) as *mut u32))) = core::ptr::read_unaligned(((&raw mut (*((spectral_cp_request::__fld_ptr_chan_width_req(((sscan_req) as *mut spectral_cp_request))) as *mut spectral_scan_get_chan_width_request)).chan_width)) as *const u32);
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
    } // label: bad
    return status;
    0 as u32
}

// source line 262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_spectral_register_to_dbr(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return spectral_pdev_open(pdev);
}

// source line 267
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_spectral_get_version(mut pdev: *mut wlan_objmgr_pdev, mut version: *mut u32, mut sub_version: *mut u32) -> u32 {
    if (((((!(!(pdev).is_null()))) || ((!(!(version).is_null()))))) || ((!(!(sub_version).is_null())))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid param\0".as_ptr()) as *const u8), ((b"ucfg_spectral_get_version\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(version)) = (((3 as i32)) as u32);
    (*(sub_version)) = (((1 as i32)) as u32);
    __qdf_trace_noop((((86 as i32)) as u32), ((b"Spectral get version %d:%d\0".as_ptr()) as *const u8), (*(version)), (*(sub_version)));
    return (0 as u32);
}

// source line 283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_spectral_get_spectral_directory() -> *mut dentry {
    return wlan_get_spectral_directory();
}

// source line 288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_spectral_scan_complete_event(mut pdev: *mut wlan_objmgr_pdev, mut sptrl_event: *mut spectral_scan_event) -> u32 {
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"ucfg_spectral_scan_complete_event\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wlan_cfg80211_spectral_scan_complete_event(pdev, sptrl_event);
}

