// ===========================================================================
// LAYER 1: Module Core Logic — init_deinit_lmac
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/src/init_deinit_lmac.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lmac_get_tgt_type: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lmac_get_tgt_type ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lmac_get_pdev_target_type: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lmac_get_pdev_target_type ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lmac_get_tgt_version: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lmac_get_tgt_version ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lmac_get_tgt_revision: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lmac_get_tgt_revision ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lmac_is_target_ar900b: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lmac_is_target_ar900b ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lmac_get_wmi_hdl: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lmac_get_wmi_hdl ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lmac_get_wmi_unified_hdl: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lmac_get_wmi_unified_hdl ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lmac_get_htc_hdl: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lmac_get_htc_hdl ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lmac_get_hif_hdl: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lmac_get_hif_hdl ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lmac_get_ol_hif_hdl: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lmac_get_ol_hif_hdl ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lmac_get_pdev_wmi_handle: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lmac_get_pdev_wmi_handle ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lmac_get_num_radios: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lmac_get_num_radios ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lmac_get_psoc_feature_ptr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lmac_get_psoc_feature_ptr ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lmac_get_pdev_feature_ptr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lmac_get_pdev_feature_ptr ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lmac_get_preferred_hw_mode: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lmac_get_preferred_hw_mode ; .previous");

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_get_target_cap(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_psoc_target_capability_info {
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"lmac_get_target_cap\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_target_capability_info);
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"lmac_get_target_cap\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_target_capability_info);
    }
    return target_psoc_get_target_caps(tgt_hdl);
}

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_get_tgt_res_cfg(mut psoc: *mut wlan_objmgr_psoc) -> *mut target_resource_config {
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"lmac_get_tgt_res_cfg\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_resource_config);
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"lmac_get_tgt_res_cfg\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_resource_config);
    }
    return target_psoc_get_wlan_res_cfg(tgt_hdl);
}

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_get_pdev_idx(mut pdev: *mut wlan_objmgr_pdev) -> i32 {
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"lmac_get_pdev_idx\0".as_ptr()) as *const u8));
        return (((4294967295 as u32)) as i32);
    }
    return ((wlan_objmgr_pdev_get_pdev_id(pdev)) as i32);
}

// source line 80
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_get_tgt_type(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"lmac_get_tgt_type\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"lmac_get_tgt_type\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return target_psoc_get_target_type(tgt_hdl);
}

// source line 99
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_get_pdev_target_type(mut pdev: *mut wlan_objmgr_pdev, mut target_type: *mut u32) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"lmac_get_pdev_target_type\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(target_type)) = lmac_get_tgt_type(psoc);
    return (0 as u32);
}

// source line 115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_get_tgt_version(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"lmac_get_tgt_version\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"lmac_get_tgt_version\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    return target_psoc_get_target_ver(tgt_hdl);
}

// source line 134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_get_tgt_revision(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"lmac_get_tgt_revision\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"lmac_get_tgt_revision\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    return target_psoc_get_target_rev(tgt_hdl);
}

// source line 153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_is_target_ar900b(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut target_type: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\n\0".as_ptr()) as *const u8), ((b"lmac_is_target_ar900b\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"lmac_is_target_ar900b\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    target_type = ((*(tgt_hdl)).info).target_type;
    match ((target_type) as i128) {
        9 | 15 | 17 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    return ((0 as i32)) != 0;
}

// source line 182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_get_wmi_hdl(mut psoc: *mut wlan_objmgr_psoc) -> *mut wmi_unified {
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"lmac_get_wmi_hdl\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"lmac_get_wmi_hdl\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    }
    return target_psoc_get_wmi_hdl(tgt_hdl);
}

// source line 201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_get_wmi_unified_hdl(mut psoc: *mut wlan_objmgr_psoc) -> *mut wmi_unified {
    return lmac_get_wmi_hdl(psoc);
}

// source line 207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_get_htc_hdl(mut psoc: *mut wlan_objmgr_psoc) -> *mut opaque_htc_handle {
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"lmac_get_htc_hdl\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_htc_handle);
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"lmac_get_htc_hdl\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_htc_handle);
    }
    return target_psoc_get_htc_hdl(tgt_hdl);
}

// source line 226
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_set_htc_hdl(mut psoc: *mut wlan_objmgr_psoc, mut htc_hdl: *mut opaque_htc_handle) {
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"lmac_set_htc_hdl\0".as_ptr()) as *const u8));
        return;
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"lmac_set_htc_hdl\0".as_ptr()) as *const u8));
        return;
    }
    target_psoc_set_htc_hdl(tgt_hdl, htc_hdl);
}

// source line 244
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_get_hif_hdl(mut psoc: *mut wlan_objmgr_psoc) -> *mut hif_opaque_softc {
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"lmac_get_hif_hdl\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_opaque_softc);
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"lmac_get_hif_hdl\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_opaque_softc);
    }
    return target_psoc_get_hif_hdl(tgt_hdl);
}

// source line 263
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_get_ol_hif_hdl(mut psoc: *mut wlan_objmgr_psoc) -> *mut hif_opaque_softc {
    return lmac_get_hif_hdl(psoc);
}

// source line 269
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_get_pdev_wmi_handle(mut pdev: *mut wlan_objmgr_pdev) -> *mut wmi_unified {
    let mut tgt_hdl: *mut target_pdev_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_pdev_info);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"lmac_get_pdev_wmi_handle\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    }
    tgt_hdl = wlan_pdev_get_tgt_if_handle(pdev);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_pdev_info is null\0".as_ptr()) as *const u8), ((b"lmac_get_pdev_wmi_handle\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    }
    return target_pdev_get_wmi_handle(tgt_hdl);
}

// source line 290
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_get_pdev_wmi_unified_handle(mut pdev: *mut wlan_objmgr_pdev) -> *mut wmi_unified {
    return lmac_get_pdev_wmi_handle(pdev);
}

// source line 295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_get_num_radios(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"lmac_get_num_radios\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"lmac_get_num_radios\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return ((target_psoc_get_num_radios(tgt_hdl)) as u32);
}

// source line 313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_get_psoc_feature_ptr(mut psoc: *mut wlan_objmgr_psoc) -> *mut core::ffi::c_void {
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"lmac_get_psoc_feature_ptr\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"lmac_get_psoc_feature_ptr\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    return target_psoc_get_feature_ptr(tgt_hdl);
}

// source line 331
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_get_pdev_feature_ptr(mut pdev: *mut wlan_objmgr_pdev) -> *mut core::ffi::c_void {
    let mut tgt_hdl: *mut target_pdev_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_pdev_info);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"lmac_get_pdev_feature_ptr\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    tgt_hdl = wlan_pdev_get_tgt_if_handle(pdev);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_pdev_info is null\0".as_ptr()) as *const u8), ((b"lmac_get_pdev_feature_ptr\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    return target_pdev_get_feature_ptr(tgt_hdl);
}

// source line 349
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_get_preferred_hw_mode(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"lmac_get_preferred_hw_mode\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"lmac_get_preferred_hw_mode\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    return target_psoc_get_preferred_hw_mode(tgt_hdl);
}

