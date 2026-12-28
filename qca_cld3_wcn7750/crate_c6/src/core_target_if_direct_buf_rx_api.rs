// ===========================================================================
// LAYER 1: Module Core Logic — target_if_direct_buf_rx_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/direct_buf_rx/src/target_if_direct_buf_rx_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_direct_buf_rx_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad direct_buf_rx_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_direct_buf_rx_deinit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad direct_buf_rx_deinit ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_target_if_direct_buf_rx_register_tx_ops: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad target_if_direct_buf_rx_register_tx_ops ; .previous");

// source line 53
#[inline(always)]
unsafe extern "C" fn target_if_direct_buf_rx_debugfs_init() {
}

// source line 58
#[inline(always)]
unsafe extern "C" fn target_if_direct_buf_rx_debugfs_deinit() {
}

// source line 63
#[unsafe(no_mangle)]
pub unsafe extern "C" fn direct_buf_rx_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_dbr_unreg_psoc_create: {
        '__lbl_dbr_unreg_psoc_destroy: {
            '__lbl_dbr_unreg_pdev_create: {
                status = wlan_objmgr_register_psoc_create_handler((((8 as i32)) as u32), Some(target_if_direct_buf_rx_psoc_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register psoc create handler\0".as_ptr()) as *const u8), ((b"direct_buf_rx_init\0".as_ptr()) as *const u8));
                    return status;
                }
                status = wlan_objmgr_register_psoc_destroy_handler((((8 as i32)) as u32), Some(target_if_direct_buf_rx_psoc_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register psoc destroy handler\0".as_ptr()) as *const u8), ((b"direct_buf_rx_init\0".as_ptr()) as *const u8));
                    break '__lbl_dbr_unreg_psoc_create;
                }
                status = wlan_objmgr_register_pdev_create_handler((((8 as i32)) as u32), Some(target_if_direct_buf_rx_pdev_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register pdev create handler\0".as_ptr()) as *const u8), ((b"direct_buf_rx_init\0".as_ptr()) as *const u8));
                    break '__lbl_dbr_unreg_psoc_destroy;
                }
                status = wlan_objmgr_register_pdev_destroy_handler((((8 as i32)) as u32), Some(target_if_direct_buf_rx_pdev_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register pdev destroy handler\0".as_ptr()) as *const u8), ((b"direct_buf_rx_init\0".as_ptr()) as *const u8));
                    break '__lbl_dbr_unreg_pdev_create;
                }
                target_if_direct_buf_rx_debugfs_init();
                qdf_trace_msg((((91 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Direct Buffer RX pdev,psoc create and destroy handlers registered\0".as_ptr()) as *const u8), ((b"direct_buf_rx_init\0".as_ptr()) as *const u8));
                return (0 as u32);
            } // label: dbr_unreg_pdev_create
            status = wlan_objmgr_unregister_pdev_create_handler((((8 as i32)) as u32), Some(target_if_direct_buf_rx_pdev_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        } // label: dbr_unreg_psoc_destroy
        status = wlan_objmgr_unregister_psoc_destroy_handler((((8 as i32)) as u32), Some(target_if_direct_buf_rx_psoc_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: dbr_unreg_psoc_create
    status = wlan_objmgr_unregister_psoc_create_handler((((8 as i32)) as u32), Some(target_if_direct_buf_rx_psoc_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 135
#[unsafe(no_mangle)]
pub unsafe extern "C" fn direct_buf_rx_deinit() -> u32 {
    let mut status: u32 = 0 as u32;
    target_if_direct_buf_rx_debugfs_deinit();
    status = wlan_objmgr_unregister_pdev_destroy_handler((((8 as i32)) as u32), Some(target_if_direct_buf_rx_pdev_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister pdev destroy handler\0".as_ptr()) as *const u8), ((b"direct_buf_rx_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_pdev_create_handler((((8 as i32)) as u32), Some(target_if_direct_buf_rx_pdev_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister pdev create handler\0".as_ptr()) as *const u8), ((b"direct_buf_rx_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_psoc_destroy_handler((((8 as i32)) as u32), Some(target_if_direct_buf_rx_psoc_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister psoc destroy handler\0".as_ptr()) as *const u8), ((b"direct_buf_rx_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_psoc_create_handler((((8 as i32)) as u32), Some(target_if_direct_buf_rx_psoc_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister psoc create handler\0".as_ptr()) as *const u8), ((b"direct_buf_rx_deinit\0".as_ptr()) as *const u8));
    }
    __qdf_trace_noop((((91 as i32)) as u32), ((b"Direct Buffer RX pdev,psoc create and destroy handlers unregistered\0".as_ptr()) as *const u8));
    return status;
}

// source line 179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn direct_buf_rx_target_attach(mut psoc: *mut wlan_objmgr_psoc, mut hal_soc: *mut core::ffi::c_void, mut osdev: *mut __qdf_device) -> u32 {
    let mut dbr_psoc_obj: *mut direct_buf_rx_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_psoc_obj);
    if (((!(!(hal_soc).is_null()))) || ((!(!(osdev).is_null())))) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hal soc or osdev is null\0".as_ptr()) as *const u8), ((b"direct_buf_rx_target_attach\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dbr_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((8 as i32)) as u32))) as *mut direct_buf_rx_psoc_obj);
    __qdf_trace_noop((((91 as i32)) as u32), ((b"Dbr psoc obj %pK\0".as_ptr()) as *const u8), dbr_psoc_obj);
    if (!(!(dbr_psoc_obj).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx psoc obj is null\0".as_ptr()) as *const u8), ((b"direct_buf_rx_target_attach\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(dbr_psoc_obj)).hal_soc = hal_soc;
    (*(dbr_psoc_obj)).osdev = osdev;
    return (0 as u32);
}

// source line 221
#[inline(always)]
unsafe extern "C" fn target_if_direct_buf_rx_debug_register_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
}

// source line 227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_direct_buf_rx_register_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
    ((*(tx_ops)).dbr_tx_ops).direct_buf_rx_module_register = Some(target_if_direct_buf_rx_module_register);
    ((*(tx_ops)).dbr_tx_ops).direct_buf_rx_module_unregister = Some(target_if_direct_buf_rx_module_unregister);
    ((*(tx_ops)).dbr_tx_ops).direct_buf_rx_register_events = Some(target_if_direct_buf_rx_register_events);
    ((*(tx_ops)).dbr_tx_ops).direct_buf_rx_unregister_events = Some(target_if_direct_buf_rx_unregister_events);
    ((*(tx_ops)).dbr_tx_ops).direct_buf_rx_print_ring_stat = Some(target_if_direct_buf_rx_print_ring_stat);
    ((*(tx_ops)).dbr_tx_ops).direct_buf_rx_get_ring_params = Some(target_if_direct_buf_rx_get_ring_params);
    target_if_direct_buf_rx_debug_register_tx_ops(tx_ops);
}

// source line 245
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_dbr_update_pdev_for_hw_mode_change(mut pdev: *mut wlan_objmgr_pdev, mut phy_idx: i32) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dbr_psoc_obj: *mut direct_buf_rx_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_psoc_obj);
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_dbr_update_pdev_for_hw_mode_change\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    dbr_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((8 as i32)) as u32))) as *mut direct_buf_rx_psoc_obj);
    if (!(!(dbr_psoc_obj).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx psoc object is null\0".as_ptr()) as *const u8), ((b"target_if_dbr_update_pdev_for_hw_mode_change\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*((((&raw mut (*(pdev)).pdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset(((8 as i32)) as isize)) = (((*((((&raw mut (*(dbr_psoc_obj)).dbr_pdev_obj)) as *mut *mut direct_buf_rx_pdev_obj)).wrapping_offset((phy_idx) as isize))) as *mut core::ffi::c_void);
    return (0 as u32);
}

// source line 271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_dbr_set_event_handler_ctx(mut psoc: *mut wlan_objmgr_psoc, mut event_handler_ctx: u32) -> u32 {
    let mut dbr_psoc_obj: *mut direct_buf_rx_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut direct_buf_rx_psoc_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_dbr_set_event_handler_ctx\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if ((((event_handler_ctx) != ((((1 as i32)) as u32)))) && (((event_handler_ctx) != ((0 as u32))))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DBR handler context: Invalid context\0".as_ptr()) as *const u8), ((b"target_if_dbr_set_event_handler_ctx\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dbr_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((8 as i32)) as u32))) as *mut direct_buf_rx_psoc_obj);
    if (!(!(dbr_psoc_obj).is_null())) {
        qdf_trace_msg((((91 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dir buf rx psoc object is null\0".as_ptr()) as *const u8), ((b"target_if_dbr_set_event_handler_ctx\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(dbr_psoc_obj)).handler_ctx = event_handler_ctx;
    qdf_trace_msg((((91 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: DBR handler context: %d\0".as_ptr()) as *const u8), ((b"target_if_dbr_set_event_handler_ctx\0".as_ptr()) as *const u8), (*(dbr_psoc_obj)).handler_ctx);
    return (0 as u32);
}

