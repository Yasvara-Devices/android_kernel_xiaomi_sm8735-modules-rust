// ===========================================================================
// LAYER 1: Module Core Logic — wlan_spectral_tgt_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/spectral/dispatcher/src/wlan_spectral_tgt_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_get_pdev_target_handle(mut pdev: *mut wlan_objmgr_pdev) -> *mut core::ffi::c_void {
    let mut ps: *mut pdev_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_spectral);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL!\0".as_ptr()) as *const u8), ((b"tgt_get_pdev_target_handle\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    ps = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((19 as i32)) as u32))) as *mut pdev_spectral);
    if (!(!(ps).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV SPECTRAL object is NULL!\0".as_ptr()) as *const u8), ((b"tgt_get_pdev_target_handle\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    return (*(ps)).psptrl_target_handle;
}

// source line 51
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_get_psoc_target_handle(mut psoc: *mut wlan_objmgr_psoc) -> *mut core::ffi::c_void {
    let mut sc: *mut spectral_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_context);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL!\0".as_ptr()) as *const u8), ((b"tgt_get_psoc_target_handle\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    sc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((19 as i32)) as u32))) as *mut spectral_context);
    if (!(!(sc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc Spectral object is NULL!\0".as_ptr()) as *const u8), ((b"tgt_get_psoc_target_handle\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    return (*(sc)).psoc_target_handle;
}

// source line 71
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_spectral_control(mut pdev: *mut wlan_objmgr_pdev, mut sscan_req: *mut spectral_cp_request) -> u32 {
    let mut sc: *mut spectral_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_context);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL!\0".as_ptr()) as *const u8), ((b"tgt_spectral_control\0".as_ptr()) as *const u8));
        return ((((1 as i32)).wrapping_neg()) as u32);
    }
    sc = spectral_get_spectral_ctx_from_pdev(pdev);
    if (!(!(sc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral context is NULL!\0".as_ptr()) as *const u8), ((b"tgt_spectral_control\0".as_ptr()) as *const u8));
        return ((((1 as i32)).wrapping_neg()) as u32);
    }
    return spectral_control_cmn(pdev, sscan_req);
}

// source line 90
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_pdev_spectral_init(mut pdev: *mut wlan_objmgr_pdev) -> *mut core::ffi::c_void {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_pdev_spectral_init\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    return ((((*(tx_ops)).sptrl_tx_ops).sptrlto_pdev_spectral_init).unwrap_unchecked())(pdev);
}

// source line 106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_pdev_spectral_deinit(mut pdev: *mut wlan_objmgr_pdev) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_pdev_spectral_deinit\0".as_ptr()) as *const u8));
        return;
    }
    ((((*(tx_ops)).sptrl_tx_ops).sptrlto_pdev_spectral_deinit).unwrap_unchecked())(pdev);
}

// source line 122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_psoc_spectral_init(mut psoc: *mut wlan_objmgr_psoc) -> *mut core::ffi::c_void {
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"tgt_psoc_spectral_init\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_psoc_spectral_init\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    return ((((*(tx_ops)).sptrl_tx_ops).sptrlto_psoc_spectral_init).unwrap_unchecked())(psoc);
}

// source line 141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_psoc_spectral_deinit(mut psoc: *mut wlan_objmgr_psoc) {
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"tgt_psoc_spectral_deinit\0".as_ptr()) as *const u8));
        return;
    }
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_psoc_spectral_deinit\0".as_ptr()) as *const u8));
        return;
    }
    ((((*(tx_ops)).sptrl_tx_ops).sptrlto_psoc_spectral_deinit).unwrap_unchecked())(psoc);
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_set_spectral_config(mut pdev: *mut wlan_objmgr_pdev, mut param: *const spectral_cp_param, mut smode: u32, mut err: *mut u32) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_set_spectral_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return ((((*(tx_ops)).sptrl_tx_ops).sptrlto_set_spectral_config).unwrap_unchecked())(pdev, param, smode, err);
}

// source line 180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_get_spectral_config(mut pdev: *mut wlan_objmgr_pdev, mut sptrl_config: *mut spectral_config, mut smode: u32) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_get_spectral_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return ((((*(tx_ops)).sptrl_tx_ops).sptrlto_get_spectral_config).unwrap_unchecked())(pdev, sptrl_config, smode);
}

// source line 200
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_start_spectral_scan(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut smode: u32, mut err: *mut u32) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_start_spectral_scan\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return ((((*(tx_ops)).sptrl_tx_ops).sptrlto_start_spectral_scan).unwrap_unchecked())(pdev, vdev_id, smode, err);
}

// source line 220
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_stop_spectral_scan(mut pdev: *mut wlan_objmgr_pdev, mut smode: u32, mut err: *mut u32) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_stop_spectral_scan\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return ((((*(tx_ops)).sptrl_tx_ops).sptrlto_stop_spectral_scan).unwrap_unchecked())(pdev, smode, err);
}

// source line 239
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_is_spectral_active(mut pdev: *mut wlan_objmgr_pdev, mut smode: u32) -> bool {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_is_spectral_active\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((((*(tx_ops)).sptrl_tx_ops).sptrlto_is_spectral_active).unwrap_unchecked())(pdev, smode);
}

// source line 256
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_is_spectral_enabled(mut pdev: *mut wlan_objmgr_pdev, mut smode: u32) -> bool {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_is_spectral_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((((*(tx_ops)).sptrl_tx_ops).sptrlto_is_spectral_enabled).unwrap_unchecked())(pdev, smode);
}

// source line 273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_set_debug_level(mut pdev: *mut wlan_objmgr_pdev, mut debug_level: u32) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_set_debug_level\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return ((((*(tx_ops)).sptrl_tx_ops).sptrlto_set_debug_level).unwrap_unchecked())(pdev, debug_level);
}

// source line 289
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_get_debug_level(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_get_debug_level\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    return ((((*(tx_ops)).sptrl_tx_ops).sptrlto_get_debug_level).unwrap_unchecked())(pdev);
}

// source line 305
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_get_spectral_capinfo(mut pdev: *mut wlan_objmgr_pdev, mut scaps: *mut spectral_caps) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_get_spectral_capinfo\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return ((((*(tx_ops)).sptrl_tx_ops).sptrlto_get_spectral_capinfo).unwrap_unchecked())(pdev, scaps);
}

// source line 322
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_get_spectral_diagstats(mut pdev: *mut wlan_objmgr_pdev, mut stats: *mut spectral_diag_stats) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_get_spectral_diagstats\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return ((((*(tx_ops)).sptrl_tx_ops).sptrlto_get_spectral_diagstats).unwrap_unchecked())(pdev, stats);
}

// source line 339
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_register_spectral_wmi_ops(mut psoc: *mut wlan_objmgr_psoc, mut wmi_ops: *mut spectral_wmi_ops) -> u32 {
    let mut psptrl_tx_ops: *mut wlan_lmac_if_sptrl_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_sptrl_tx_ops);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"tgt_register_spectral_wmi_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(wmi_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI operations table is null\0".as_ptr()) as *const u8), ((b"tgt_register_spectral_wmi_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_register_spectral_wmi_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psptrl_tx_ops = (((&raw mut (*(tx_ops)).sptrl_tx_ops)) as *mut wlan_lmac_if_sptrl_tx_ops);
    return (((*(psptrl_tx_ops)).sptrlto_register_spectral_wmi_ops).unwrap_unchecked())(psoc, wmi_ops);
}

// source line 367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_register_spectral_tgt_ops(mut psoc: *mut wlan_objmgr_psoc, mut tgt_ops: *mut spectral_tgt_ops) -> u32 {
    let mut psptrl_tx_ops: *mut wlan_lmac_if_sptrl_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_sptrl_tx_ops);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"tgt_register_spectral_tgt_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(tgt_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Target operations table is null\0".as_ptr()) as *const u8), ((b"tgt_register_spectral_tgt_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_register_spectral_tgt_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psptrl_tx_ops = (((&raw mut (*(tx_ops)).sptrl_tx_ops)) as *mut wlan_lmac_if_sptrl_tx_ops);
    return (((*(psptrl_tx_ops)).sptrlto_register_spectral_tgt_ops).unwrap_unchecked())(psoc, tgt_ops);
}

// source line 395
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_spectral_register_buffer_cb(mut pdev: *mut wlan_objmgr_pdev, mut spectral_buf_cb: *mut spectral_buffer_cb) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut psptrl_tx_ops: *mut wlan_lmac_if_sptrl_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_sptrl_tx_ops);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL!\0".as_ptr()) as *const u8), ((b"tgt_spectral_register_buffer_cb\0".as_ptr()) as *const u8));
        return;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_spectral_register_buffer_cb\0".as_ptr()) as *const u8));
        return;
    }
    psptrl_tx_ops = (((&raw mut (*(tx_ops)).sptrl_tx_ops)) as *mut wlan_lmac_if_sptrl_tx_ops);
    (((*(psptrl_tx_ops)).sptrlto_register_buffer_cb).unwrap_unchecked())(pdev, spectral_buf_cb);
    return;
}

// source line 420
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_spectral_use_broadcast(mut pdev: *mut wlan_objmgr_pdev, mut use_bcast: bool) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut psptrl_tx_ops: *mut wlan_lmac_if_sptrl_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_sptrl_tx_ops);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_spectral_use_broadcast\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    psptrl_tx_ops = (((&raw mut (*(tx_ops)).sptrl_tx_ops)) as *mut wlan_lmac_if_sptrl_tx_ops);
    return (((*(psptrl_tx_ops)).sptrlto_use_broadcast).unwrap_unchecked())(pdev, use_bcast);
}

// source line 438
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_spectral_deregister_buffer_cb(mut pdev: *mut wlan_objmgr_pdev) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut psptrl_tx_ops: *mut wlan_lmac_if_sptrl_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_sptrl_tx_ops);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL!\0".as_ptr()) as *const u8), ((b"tgt_spectral_deregister_buffer_cb\0".as_ptr()) as *const u8));
        return;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_spectral_deregister_buffer_cb\0".as_ptr()) as *const u8));
        return;
    }
    psptrl_tx_ops = (((&raw mut (*(tx_ops)).sptrl_tx_ops)) as *mut wlan_lmac_if_sptrl_tx_ops);
    (((*(psptrl_tx_ops)).sptrlto_deregister_buffer_cb).unwrap_unchecked())(pdev);
}

// source line 461
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_spectral_process_report(mut pdev: *mut wlan_objmgr_pdev, mut payload: *mut core::ffi::c_void) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut psptrl_tx_ops: *mut wlan_lmac_if_sptrl_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_sptrl_tx_ops);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_spectral_process_report\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psptrl_tx_ops = (((&raw mut (*(tx_ops)).sptrl_tx_ops)) as *mut wlan_lmac_if_sptrl_tx_ops);
    return (((*(psptrl_tx_ops)).sptrlto_process_spectral_report).unwrap_unchecked())(pdev, payload);
}

// source line 481
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_spectral_get_target_type(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut target_type: u32 = (0 as u32);
    let mut target_type_tx_ops: *mut wlan_lmac_if_target_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_target_tx_ops);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_spectral_get_target_type\0".as_ptr()) as *const u8));
        return target_type;
    }
    target_type_tx_ops = (((&raw mut (*(tx_ops)).target_tx_ops)) as *mut wlan_lmac_if_target_tx_ops);
    if ((*(target_type_tx_ops)).tgt_get_tgt_type).is_some() {
        target_type = (((*(target_type_tx_ops)).tgt_get_tgt_type).unwrap_unchecked())(psoc);
    }
    return target_type;
}

// source line 503
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_spectral_register_to_dbr(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dbr_tx_ops: *mut wlan_lmac_if_direct_buf_rx_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_direct_buf_rx_tx_ops);
    let mut sptrl_tx_ops: *mut wlan_lmac_if_sptrl_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_sptrl_tx_ops);
    let mut dbr_config: dbr_module_config = { let mut __init: dbr_module_config = core::mem::zeroed();
__init.num_resp_per_event = (0 as u32);
__init };
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_spectral_register_to_dbr\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    dbr_tx_ops = (((&raw mut (*(tx_ops)).dbr_tx_ops)) as *mut wlan_lmac_if_direct_buf_rx_tx_ops);
    sptrl_tx_ops = (((&raw mut (*(tx_ops)).sptrl_tx_ops)) as *mut wlan_lmac_if_sptrl_tx_ops);
    (dbr_config).num_resp_per_event = (((2 as i32)) as u32);
    (dbr_config).event_timeout_in_ms = (((1 as i32)) as u32);
    if ((((*(sptrl_tx_ops)).sptrlto_direct_dma_support).is_some()) && (((((((*(sptrl_tx_ops)).sptrlto_direct_dma_support).unwrap_unchecked())(pdev)) as i32)) != 0)) {
        if ((*(sptrl_tx_ops)).sptrlto_check_and_do_dbr_buff_debug).is_some() {
            (((*(sptrl_tx_ops)).sptrlto_check_and_do_dbr_buff_debug).unwrap_unchecked())(pdev);
        }
        if ((*(dbr_tx_ops)).direct_buf_rx_module_register).is_some() {
            (((*(dbr_tx_ops)).direct_buf_rx_module_register).unwrap_unchecked())(pdev, (0 as u8), (((&raw mut (dbr_config))) as *mut dbr_module_config), Some(spectral_dbr_event_handler));
        }
        if ((*(sptrl_tx_ops)).sptrlto_check_and_do_dbr_ring_debug).is_some() {
            (((*(sptrl_tx_ops)).sptrlto_check_and_do_dbr_ring_debug).unwrap_unchecked())(pdev);
        }
    }
    return (0 as u32);
}

// source line 539
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_spectral_unregister_to_dbr(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dbr_tx_ops: *mut wlan_lmac_if_direct_buf_rx_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_direct_buf_rx_tx_ops);
    let mut sptrl_tx_ops: *mut wlan_lmac_if_sptrl_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_sptrl_tx_ops);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_spectral_unregister_to_dbr\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    dbr_tx_ops = (((&raw mut (*(tx_ops)).dbr_tx_ops)) as *mut wlan_lmac_if_direct_buf_rx_tx_ops);
    sptrl_tx_ops = (((&raw mut (*(tx_ops)).sptrl_tx_ops)) as *mut wlan_lmac_if_sptrl_tx_ops);
    if ((((*(sptrl_tx_ops)).sptrlto_direct_dma_support).is_some()) && (((((((*(sptrl_tx_ops)).sptrlto_direct_dma_support).unwrap_unchecked())(pdev)) as i32)) != 0)) {
        if ((*(dbr_tx_ops)).direct_buf_rx_stop_ring_debug).is_some() {
            (((*(dbr_tx_ops)).direct_buf_rx_stop_ring_debug).unwrap_unchecked())(pdev, (0 as u8));
        }
        if ((*(dbr_tx_ops)).direct_buf_rx_stop_buffer_poisoning).is_some() {
            (((*(dbr_tx_ops)).direct_buf_rx_stop_buffer_poisoning).unwrap_unchecked())(pdev, (0 as u8));
        }
        if ((*(dbr_tx_ops)).direct_buf_rx_module_unregister).is_some() {
            (((*(dbr_tx_ops)).direct_buf_rx_module_unregister).unwrap_unchecked())(pdev, (0 as u8));
        }
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 613
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_set_spectral_dma_debug(mut pdev: *mut wlan_objmgr_pdev, mut dma_debug_type: u32, mut dma_debug_enable: bool) -> u32 {
    return (0 as u32);
}

// source line 622
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_spectral_register_events(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    let mut psptrl_tx_ops: *mut wlan_lmac_if_sptrl_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_sptrl_tx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"tgt_spectral_register_events\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_spectral_register_events\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psptrl_tx_ops = (((&raw mut (*(tx_ops)).sptrl_tx_ops)) as *mut wlan_lmac_if_sptrl_tx_ops);
    return (((*(psptrl_tx_ops)).sptrlto_register_events).unwrap_unchecked())(psoc);
}

// source line 644
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_spectral_unregister_events(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    let mut psptrl_tx_ops: *mut wlan_lmac_if_sptrl_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_sptrl_tx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"tgt_spectral_unregister_events\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_spectral_unregister_events\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psptrl_tx_ops = (((&raw mut (*(tx_ops)).sptrl_tx_ops)) as *mut wlan_lmac_if_sptrl_tx_ops);
    return (((*(psptrl_tx_ops)).sptrlto_unregister_events).unwrap_unchecked())(psoc);
}

// source line 666
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_spectral_init_pdev_feature_caps(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut spectral_tx_ops: *mut wlan_lmac_if_sptrl_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_sptrl_tx_ops);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL!\0".as_ptr()) as *const u8), ((b"tgt_spectral_init_pdev_feature_caps\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    spectral_tx_ops = wlan_spectral_pdev_get_lmac_if_txops(pdev);
    if (!(!(spectral_tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral txops is null\0".as_ptr()) as *const u8), ((b"tgt_spectral_init_pdev_feature_caps\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (((*(spectral_tx_ops)).sptrlto_init_pdev_feature_caps).unwrap_unchecked())(pdev);
}

// source line 685
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_spectral_scan_complete_event(mut pdev: *mut wlan_objmgr_pdev, mut sptrl_event: *mut spectral_scan_event) -> u32 {
    let mut sc: *mut spectral_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_context);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL!\0".as_ptr()) as *const u8), ((b"tgt_spectral_scan_complete_event\0".as_ptr()) as *const u8));
        return ((((1 as i32)).wrapping_neg()) as u32);
    }
    sc = spectral_get_spectral_ctx_from_pdev(pdev);
    if (!(!(sc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral context is NULL!\0".as_ptr()) as *const u8), ((b"tgt_spectral_scan_complete_event\0".as_ptr()) as *const u8));
        return ((((1 as i32)).wrapping_neg()) as u32);
    }
    return (((*(sc)).sptrlc_scan_complete_event).unwrap_unchecked())(pdev, sptrl_event);
}

