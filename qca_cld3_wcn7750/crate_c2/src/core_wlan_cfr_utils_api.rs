// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cfr_utils_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cfr/dispatcher/src/wlan_cfr_utils_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cfr_initialize_pdev: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cfr_initialize_pdev ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cfr_deinitialize_pdev: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cfr_deinitialize_pdev ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_count_set_bits: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad count_set_bits ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfr_rx_tlv_process: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfr_rx_tlv_process ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfr_is_feature_disabled: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfr_is_feature_disabled ; .previous");

// source line 27
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfr_init() -> u32 {
    if ((wlan_objmgr_register_psoc_create_handler((((30 as i32)) as u32), Some(wlan_cfr_psoc_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_register_psoc_destroy_handler((((30 as i32)) as u32), Some(wlan_cfr_psoc_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_register_pdev_create_handler((((30 as i32)) as u32), Some(wlan_cfr_pdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_register_pdev_destroy_handler((((30 as i32)) as u32), Some(wlan_cfr_pdev_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_register_peer_create_handler((((30 as i32)) as u32), Some(wlan_cfr_peer_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_register_peer_destroy_handler((((30 as i32)) as u32), Some(wlan_cfr_peer_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 63
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfr_deinit() -> u32 {
    if ((wlan_objmgr_unregister_psoc_create_handler((((30 as i32)) as u32), Some(wlan_cfr_psoc_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_unregister_psoc_destroy_handler((((30 as i32)) as u32), Some(wlan_cfr_psoc_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_unregister_pdev_create_handler((((30 as i32)) as u32), Some(wlan_cfr_pdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_unregister_pdev_destroy_handler((((30 as i32)) as u32), Some(wlan_cfr_pdev_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_unregister_peer_create_handler((((30 as i32)) as u32), Some(wlan_cfr_peer_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_unregister_peer_destroy_handler((((30 as i32)) as u32), Some(wlan_cfr_peer_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 98
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfr_pdev_open(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut status: u32 = 0 as u32;
    if wlan_cfr_is_feature_disabled(pdev) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfr is disabled\0".as_ptr()) as *const u8), ((b"wlan_cfr_pdev_open\0".as_ptr()) as *const u8));
        return (((39 as i32)) as u32);
    }
    status = tgt_cfr_init_pdev(pdev);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tgt_cfr_init_pdev failed with %d\n\0".as_ptr()) as *const u8), ((b"wlan_cfr_pdev_open\0".as_ptr()) as *const u8), status);
        return (0 as u32);
    }
    status = cfr_streamfs_init(pdev);
    if (((((0 as u32)) != (status))) && (((status) != ((((11 as i32)) as u32))))) {
        __qdf_trace_noop((((106 as i32)) as u32), ((b"cfr_streamfs_init failed with %d\n\0".as_ptr()) as *const u8), status);
        return (0 as u32);
    }
    return (0 as u32);
}

// source line 125
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfr_pdev_close(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut status: u32 = (0 as u32);
    if wlan_cfr_is_feature_disabled(pdev) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfr is disabled\0".as_ptr()) as *const u8), ((b"wlan_cfr_pdev_close\0".as_ptr()) as *const u8));
        return (((39 as i32)) as u32);
    }
    status = cfr_streamfs_remove(pdev);
    return status;
}

// source line 143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfr_initialize_pdev(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut status: u32 = (0 as u32);
    if wlan_cfr_is_feature_disabled(pdev) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfr is disabled\0".as_ptr()) as *const u8), ((b"cfr_initialize_pdev\0".as_ptr()) as *const u8));
        return (((39 as i32)) as u32);
    }
    status = tgt_cfr_init_pdev(pdev);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfr_initialize_pdev status=%d\n\0".as_ptr()) as *const u8), ((b"cfr_initialize_pdev\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfr_deinitialize_pdev(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut status: u32 = (0 as u32);
    if wlan_cfr_is_feature_disabled(pdev) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfr is disabled\0".as_ptr()) as *const u8), ((b"cfr_deinitialize_pdev\0".as_ptr()) as *const u8));
        return (((39 as i32)) as u32);
    }
    status = tgt_cfr_deinit_pdev(pdev);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfr_deinitialize_pdev status=%d\n\0".as_ptr()) as *const u8), ((b"cfr_deinitialize_pdev\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 183
#[unsafe(no_mangle)]
pub unsafe extern "C" fn count_set_bits(mut bitmap: *mut u64) -> u8 {
    let mut count: u8 = (0 as u8);
    let mut value: u64 = (*(bitmap).wrapping_offset(((0 as i32)) as isize));
    '__kf_loop_1: while (value) != 0 {
        { let __old = value; let __nv = (__old & (((value).wrapping_sub((((1 as i32)) as u64))))); value = __nv; __nv };
        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
    }
    return count;
}

// source line 199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfr_rx_tlv_process(mut pdev: *mut wlan_objmgr_pdev, mut nbuf: *mut core::ffi::c_void) {
    tgt_cfr_rx_tlv_process(pdev, nbuf);
}

// source line 207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfr_is_feature_disabled(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL!\0".as_ptr()) as *const u8), ((b"wlan_cfr_is_feature_disabled\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    return ((if (((wlan_pdev_nif_feat_ext_cap_get(pdev, (((1 as i32)) as u32))) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
}

