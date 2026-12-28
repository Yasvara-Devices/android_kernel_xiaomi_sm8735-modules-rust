// ===========================================================================
// LAYER 1: Module Core Logic — wlan_spectral_utils_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/spectral/dispatcher/src/wlan_spectral_utils_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_spectral_register_legacy_cb: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad spectral_register_legacy_cb ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_register_spectral_wmi_ops: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_register_spectral_wmi_ops ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_register_spectral_tgt_ops: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_register_spectral_tgt_ops ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_spectral_register_dbr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad spectral_register_dbr ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_spectral_unregister_dbr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad spectral_unregister_dbr ; .previous");

// source line 27
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_spectral_is_mode_disabled_pdev(mut pdev: *mut wlan_objmgr_pdev, mut smode: u32) -> bool {
    let mut spectral_mode_disable: bool = false;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL!\0".as_ptr()) as *const u8), ((b"wlan_spectral_is_mode_disabled_pdev\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    match ((smode) as i128) {
        0 => '__kf_sw_1: {
            spectral_mode_disable = (wlan_pdev_nif_feat_ext_cap_get(pdev, (((16 as i32)) as u32))) != 0;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            spectral_mode_disable = (((((((((wlan_pdev_nif_feat_ext_cap_get(pdev, (((32 as i32)) as u32))) as i32)) != 0) && ((((wlan_pdev_nif_feat_ext_cap_get(pdev, (((64 as i32)) as u32))) as i32)) != 0))) && ((((wlan_pdev_nif_feat_ext_cap_get(pdev, (((128 as i32)) as u32))) as i32)) != 0))) && ((((wlan_pdev_nif_feat_ext_cap_get(pdev, (((256 as i32)) as u32))) as i32)) != 0));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral scan mode %d\0".as_ptr()) as *const u8), ((b"wlan_spectral_is_mode_disabled_pdev\0".as_ptr()) as *const u8), smode);
            spectral_mode_disable = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return spectral_mode_disable;
}

// source line 64
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_spectral_is_feature_disabled_ini(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL!\0".as_ptr()) as *const u8), ((b"wlan_spectral_is_feature_disabled_ini\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    return (wlan_psoc_nif_feat_cap_get(psoc, (((8388608 as i32)) as u32))) != 0;
}

// source line 76
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_spectral_is_feature_disabled_psoc(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL!\0".as_ptr()) as *const u8), ((b"wlan_spectral_is_feature_disabled_psoc\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    return wlan_spectral_is_feature_disabled_ini(psoc);
}

// source line 87
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_spectral_is_feature_disabled_pdev(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut smode: u32 = 0 as u32;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL!\0".as_ptr()) as *const u8), ((b"wlan_spectral_is_feature_disabled_pdev\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    smode = (0 as u32);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = smode; let __nv = (__old).wrapping_add(1); smode = __nv; __old }; }
            if !(((smode) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            if (!(wlan_spectral_is_mode_disabled_pdev(pdev, smode))) {
                return ((0 as i32)) != 0;
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_spectral_init_pdev_feature_caps(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return tgt_spectral_init_pdev_feature_caps(pdev);
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_spectral_init_psoc_feature_cap(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL!\0".as_ptr()) as *const u8), ((b"wlan_spectral_init_psoc_feature_cap\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (*(cfg_psoc_get_values(psoc))).__CFG_SPECTRAL_DISABLE_internal {
        wlan_psoc_nif_feat_cap_set(psoc, (((8388608 as i32)) as u32));
    } else {
        wlan_psoc_nif_feat_cap_clear(psoc, (((8388608 as i32)) as u32));
    }
    return (0 as u32);
}

// source line 129
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_spectral_init() -> u32 {
    if ((wlan_objmgr_register_psoc_create_handler((((19 as i32)) as u32), Some(wlan_spectral_psoc_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_register_psoc_destroy_handler((((19 as i32)) as u32), Some(wlan_spectral_psoc_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_register_pdev_create_handler((((19 as i32)) as u32), Some(wlan_spectral_pdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_register_pdev_destroy_handler((((19 as i32)) as u32), Some(wlan_spectral_pdev_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 164
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_spectral_deinit() -> u32 {
    if ((wlan_objmgr_unregister_psoc_create_handler((((19 as i32)) as u32), Some(wlan_spectral_psoc_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_unregister_psoc_destroy_handler((((19 as i32)) as u32), Some(wlan_spectral_psoc_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_unregister_pdev_create_handler((((19 as i32)) as u32), Some(wlan_spectral_pdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_unregister_pdev_destroy_handler((((19 as i32)) as u32), Some(wlan_spectral_pdev_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spectral_register_legacy_cb(mut psoc: *mut wlan_objmgr_psoc, mut legacy_cbacks: *mut spectral_legacy_cbacks) -> u32 {
    let mut sc: *mut spectral_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_context);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"spectral_register_legacy_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if wlan_spectral_is_feature_disabled_psoc(psoc) {
        qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Spectral feature is disabled\0".as_ptr()) as *const u8), ((b"spectral_register_legacy_cb\0".as_ptr()) as *const u8));
        return (((39 as i32)) as u32);
    }
    sc = spectral_get_spectral_ctx_from_psoc(psoc);
    if (!(!(sc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"spectral_register_legacy_cb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ((*(sc)).legacy_cbacks).vdev_get_chan_freq = (*(legacy_cbacks)).vdev_get_chan_freq;
    ((*(sc)).legacy_cbacks).vdev_get_chan_freq_seg2 = (*(legacy_cbacks)).vdev_get_chan_freq_seg2;
    ((*(sc)).legacy_cbacks).vdev_get_ch_width = (*(legacy_cbacks)).vdev_get_ch_width;
    ((*(sc)).legacy_cbacks).vdev_get_sec20chan_freq_mhz = (*(legacy_cbacks)).vdev_get_sec20chan_freq_mhz;
    return (0 as u32);
}

// source line 232
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spectral_vdev_get_chan_freq(mut vdev: *mut wlan_objmgr_vdev) -> i16 {
    let mut sc: *mut spectral_context = spectral_get_spectral_ctx_from_vdev(vdev);
    if (!(!(sc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral context is Null\0".as_ptr()) as *const u8), ((b"spectral_vdev_get_chan_freq\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as i16);
    }
    if (!((((*(sc)).legacy_cbacks).vdev_get_chan_freq).is_some())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_get_chan_freq is not supported\0".as_ptr()) as *const u8), ((b"spectral_vdev_get_chan_freq\0".as_ptr()) as *const u8));
        return ((((524 as i32)).wrapping_neg()) as i16);
    }
    return ((((*(sc)).legacy_cbacks).vdev_get_chan_freq).unwrap_unchecked())(vdev);
}

// source line 251
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spectral_vdev_get_chan_freq_seg2(mut vdev: *mut wlan_objmgr_vdev) -> i16 {
    let mut sc: *mut spectral_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_context);
    let mut des_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    sc = spectral_get_spectral_ctx_from_vdev(vdev);
    if (!(!(sc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral context is null\0".as_ptr()) as *const u8), ((b"spectral_vdev_get_chan_freq_seg2\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as i16);
    }
    if (!((((*(sc)).legacy_cbacks).vdev_get_chan_freq_seg2).is_some())) {
        des_chan = wlan_vdev_mlme_get_des_chan(vdev);
        if (((*(des_chan)).ch_width) == ((((4 as i32)) as u32))) {
            return (((*(des_chan)).ch_freq_seg2) as i16);
        } else {
            return (0 as i16);
        }
    }
    return ((((*(sc)).legacy_cbacks).vdev_get_chan_freq_seg2).unwrap_unchecked())(vdev);
}

// source line 274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spectral_vdev_get_ch_width(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut sc: *mut spectral_context = spectral_get_spectral_ctx_from_vdev(vdev);
    if (!(!(sc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral context is Null\0".as_ptr()) as *const u8), ((b"spectral_vdev_get_ch_width\0".as_ptr()) as *const u8));
        return (((8 as i32)) as u32);
    }
    if (!((((*(sc)).legacy_cbacks).vdev_get_ch_width).is_some())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_get_ch_width is not supported\0".as_ptr()) as *const u8), ((b"spectral_vdev_get_ch_width\0".as_ptr()) as *const u8));
        return ((((524 as i32)).wrapping_neg()) as u32);
    }
    return ((((*(sc)).legacy_cbacks).vdev_get_ch_width).unwrap_unchecked())(vdev);
}

// source line 293
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spectral_vdev_get_sec20chan_freq_mhz(mut vdev: *mut wlan_objmgr_vdev, mut sec20chan_freq: *mut u16) -> i32 {
    let mut sc: *mut spectral_context = spectral_get_spectral_ctx_from_vdev(vdev);
    if (!(!(sc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral context is Null\0".as_ptr()) as *const u8), ((b"spectral_vdev_get_sec20chan_freq_mhz\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((*(sc)).legacy_cbacks).vdev_get_sec20chan_freq_mhz).is_some())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_get_sec20chan_freq_mhz is not supported\0".as_ptr()) as *const u8), ((b"spectral_vdev_get_sec20chan_freq_mhz\0".as_ptr()) as *const u8));
        return ((524 as i32)).wrapping_neg();
    }
    return ((((*(sc)).legacy_cbacks).vdev_get_sec20chan_freq_mhz).unwrap_unchecked())(vdev, sec20chan_freq);
}

// source line 314
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_lmac_if_sptrl_register_rx_ops(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    let mut sptrl_rx_ops: *mut wlan_lmac_if_sptrl_rx_ops = (((&raw mut (*(rx_ops)).sptrl_rx_ops)) as *mut wlan_lmac_if_sptrl_rx_ops);
    (*(sptrl_rx_ops)).sptrlro_get_pdev_target_handle = Some(tgt_get_pdev_target_handle);
    (*(sptrl_rx_ops)).sptrlro_get_psoc_target_handle = Some(tgt_get_psoc_target_handle);
    (*(sptrl_rx_ops)).sptrlro_vdev_get_chan_freq = Some(spectral_vdev_get_chan_freq);
    (*(sptrl_rx_ops)).sptrlro_vdev_get_chan_freq_seg2 = Some(spectral_vdev_get_chan_freq_seg2);
    (*(sptrl_rx_ops)).sptrlro_vdev_get_ch_width = Some(spectral_vdev_get_ch_width);
    (*(sptrl_rx_ops)).sptrlro_vdev_get_sec20chan_freq_mhz = Some(spectral_vdev_get_sec20chan_freq_mhz);
    (*(sptrl_rx_ops)).sptrlro_spectral_is_feature_disabled_pdev = Some(wlan_spectral_is_feature_disabled_pdev);
    (*(sptrl_rx_ops)).sptrlro_spectral_is_feature_disabled_psoc = Some(wlan_spectral_is_feature_disabled_psoc);
    (*(sptrl_rx_ops)).sptrlro_scan_complete_event = Some(tgt_spectral_scan_complete_event);
}

// source line 338
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_register_spectral_wmi_ops(mut psoc: *mut wlan_objmgr_psoc, mut wmi_ops: *mut spectral_wmi_ops) -> u32 {
    let mut sc: *mut spectral_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_context);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL!\0".as_ptr()) as *const u8), ((b"wlan_register_spectral_wmi_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if wlan_spectral_is_feature_disabled_psoc(psoc) {
        qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Spectral feature is disabled\0".as_ptr()) as *const u8), ((b"wlan_register_spectral_wmi_ops\0".as_ptr()) as *const u8));
        return (((39 as i32)) as u32);
    }
    sc = spectral_get_spectral_ctx_from_psoc(psoc);
    if (!(!(sc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral context is NULL!\0".as_ptr()) as *const u8), ((b"wlan_register_spectral_wmi_ops\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (((*(sc)).sptrlc_register_spectral_wmi_ops).unwrap_unchecked())(psoc, wmi_ops);
}

// source line 365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_register_spectral_tgt_ops(mut psoc: *mut wlan_objmgr_psoc, mut tgt_ops: *mut spectral_tgt_ops) -> u32 {
    let mut sc: *mut spectral_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_context);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL!\0".as_ptr()) as *const u8), ((b"wlan_register_spectral_tgt_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if wlan_spectral_is_feature_disabled_psoc(psoc) {
        qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Spectral feature is disabled\0".as_ptr()) as *const u8), ((b"wlan_register_spectral_tgt_ops\0".as_ptr()) as *const u8));
        return (((39 as i32)) as u32);
    }
    sc = spectral_get_spectral_ctx_from_psoc(psoc);
    if (!(!(sc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral context is NULL!\0".as_ptr()) as *const u8), ((b"wlan_register_spectral_tgt_ops\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (((*(sc)).sptrlc_register_spectral_tgt_ops).unwrap_unchecked())(psoc, tgt_ops);
}

// source line 401
unsafe extern "C" fn wlan_spectral_psoc_target_attach(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut sc: *mut spectral_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_context);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_spectral_psoc_target_attach\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    sc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((19 as i32)) as u32))) as *mut spectral_context);
    if (!(!(sc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral context is null\0".as_ptr()) as *const u8), ((b"wlan_spectral_psoc_target_attach\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    if ((*(sc)).sptrlc_psoc_spectral_init).is_some() {
        let mut target_handle: *mut core::ffi::c_void = (((*(sc)).sptrlc_psoc_spectral_init).unwrap_unchecked())(psoc);
        if (!(!(target_handle).is_null())) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral psoc lmac object is NULL!\0".as_ptr()) as *const u8), ((b"wlan_spectral_psoc_target_attach\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        (*(sc)).psoc_target_handle = target_handle;
    }
    return (0 as u32);
}

// source line 441
unsafe extern "C" fn wlan_spectral_psoc_target_detach(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut sc: *mut spectral_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_context);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_spectral_psoc_target_detach\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    sc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((19 as i32)) as u32))) as *mut spectral_context);
    if (!(!(sc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral context is null\0".as_ptr()) as *const u8), ((b"wlan_spectral_psoc_target_detach\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((*(sc)).sptrlc_psoc_spectral_deinit).is_some() {
        (((*(sc)).sptrlc_psoc_spectral_deinit).unwrap_unchecked())(psoc);
    }
    (*(sc)).psoc_target_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return (0 as u32);
}

// source line 465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spectral_dbr_event_handler(mut pdev: *mut wlan_objmgr_pdev, mut payload: *mut direct_buf_rx_data) -> bool {
    let mut sc: *mut spectral_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_context);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL!\0".as_ptr()) as *const u8), ((b"spectral_dbr_event_handler\0".as_ptr()) as *const u8));
        return (((22 as i32)).wrapping_neg()) != 0;
    }
    sc = spectral_get_spectral_ctx_from_pdev(pdev);
    if (!(!(sc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral context is NULL!\0".as_ptr()) as *const u8), ((b"spectral_dbr_event_handler\0".as_ptr()) as *const u8));
        return (((22 as i32)).wrapping_neg()) != 0;
    }
    (((*(sc)).sptrlc_process_spectral_report).unwrap_unchecked())(pdev, ((payload) as *mut core::ffi::c_void));
    return ((1 as i32)) != 0;
}

// source line 486
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spectral_pdev_open(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    psoc = wlan_pdev_get_psoc(pdev);
    if wlan_spectral_is_feature_disabled_pdev(pdev) {
        qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Spectral feature is disabled\0".as_ptr()) as *const u8), ((b"spectral_pdev_open\0".as_ptr()) as *const u8));
        return (((39 as i32)) as u32);
    }
    if (*(cfg_psoc_get_values(psoc))).__CFG_SPECTRAL_POISON_BUFS_internal {
        tgt_set_spectral_dma_debug(pdev, (((1 as i32)) as u32), ((1 as i32)) != 0);
    }
    status = spectral_register_dbr(pdev);
    return status;
}

// source line 505
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spectral_register_dbr(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    if wlan_spectral_is_feature_disabled_pdev(pdev) {
        qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: spectral feature is disabled\0".as_ptr()) as *const u8), ((b"spectral_register_dbr\0".as_ptr()) as *const u8));
        return (((39 as i32)) as u32);
    }
    return tgt_spectral_register_to_dbr(pdev);
}

// source line 517
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spectral_unregister_dbr(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut status: u32 = 0 as u32;
    if wlan_spectral_is_feature_disabled_pdev(pdev) {
        qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: spectral feature is disabled\0".as_ptr()) as *const u8), ((b"spectral_unregister_dbr\0".as_ptr()) as *const u8));
        return (((39 as i32)) as u32);
    }
    status = tgt_spectral_unregister_to_dbr(pdev);
    return status;
}

// source line 532
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_spectral_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_spectral_psoc_open\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if wlan_spectral_is_feature_disabled_psoc(psoc) {
        qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Spectral feature is disabled\0".as_ptr()) as *const u8), ((b"wlan_spectral_psoc_open\0".as_ptr()) as *const u8));
        return (((39 as i32)) as u32);
    }
    return wlan_spectral_psoc_target_attach(psoc);
}

// source line 547
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_spectral_psoc_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_spectral_psoc_close\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if wlan_spectral_is_feature_disabled_psoc(psoc) {
        qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Spectral feature is disabled\0".as_ptr()) as *const u8), ((b"wlan_spectral_psoc_close\0".as_ptr()) as *const u8));
        return (((39 as i32)) as u32);
    }
    return wlan_spectral_psoc_target_detach(psoc);
}

// source line 562
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_spectral_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_spectral_psoc_enable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if wlan_spectral_is_feature_disabled_psoc(psoc) {
        qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Spectral feature is disabled\0".as_ptr()) as *const u8), ((b"wlan_spectral_psoc_enable\0".as_ptr()) as *const u8));
        return (((39 as i32)) as u32);
    }
    return tgt_spectral_register_events(psoc);
}

// source line 577
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_spectral_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_spectral_psoc_disable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if wlan_spectral_is_feature_disabled_psoc(psoc) {
        qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Spectral feature is disabled\0".as_ptr()) as *const u8), ((b"wlan_spectral_psoc_disable\0".as_ptr()) as *const u8));
        return (((39 as i32)) as u32);
    }
    return tgt_spectral_unregister_events(psoc);
}

// source line 593
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_spectral_pdev_get_lmac_if_txops(mut pdev: *mut wlan_objmgr_pdev) -> *mut wlan_lmac_if_sptrl_tx_ops {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL!\0".as_ptr()) as *const u8), ((b"wlan_spectral_pdev_get_lmac_if_txops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_sptrl_tx_ops);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL!\0".as_ptr()) as *const u8), ((b"wlan_spectral_pdev_get_lmac_if_txops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_sptrl_tx_ops);
    }
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_spectral_pdev_get_lmac_if_txops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_sptrl_tx_ops);
    }
    return (((&raw mut (*(tx_ops)).sptrl_tx_ops)) as *mut wlan_lmac_if_sptrl_tx_ops);
}

