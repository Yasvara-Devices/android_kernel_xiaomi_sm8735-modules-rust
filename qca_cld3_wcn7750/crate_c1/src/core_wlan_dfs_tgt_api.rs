// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dfs_tgt_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/src/wlan_dfs_tgt_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_psoc_get_dfs_txops: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_psoc_get_dfs_txops ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_tgt_dfs_set_current_channel_for_freq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad tgt_dfs_set_current_channel_for_freq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_tgt_dfs_radar_enable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad tgt_dfs_radar_enable ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_tgt_dfs_is_radar_enabled: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad tgt_dfs_is_radar_enabled ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_tgt_dfs_process_phyerr_filter_offload: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad tgt_dfs_process_phyerr_filter_offload ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_tgt_dfs_is_phyerr_filter_offload: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad tgt_dfs_is_phyerr_filter_offload ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_tgt_dfs_is_precac_timer_running: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad tgt_dfs_is_precac_timer_running ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_tgt_dfs_get_radars: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad tgt_dfs_get_radars ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_tgt_dfs_destroy_object: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad tgt_dfs_destroy_object ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_tgt_dfs_set_tx_leakage_threshold: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad tgt_dfs_set_tx_leakage_threshold ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_tgt_dfs_control: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad tgt_dfs_control ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_tgt_dfs_agile_precac_start: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad tgt_dfs_agile_precac_start ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_tgt_dfs_set_agile_precac_state: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad tgt_dfs_set_agile_precac_state ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_tgt_dfs_ocac_complete: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad tgt_dfs_ocac_complete ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_tgt_dfs_process_radar_ind: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad tgt_dfs_process_radar_ind ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_tgt_dfs_cac_complete: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad tgt_dfs_cac_complete ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_tgt_dfs_reg_ev_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad tgt_dfs_reg_ev_handler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_tgt_dfs_stop: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad tgt_dfs_stop ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_tgt_dfs_process_emulate_bang_radar_cmd: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad tgt_dfs_process_emulate_bang_radar_cmd ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_tgt_dfs_set_phyerr_filter_offload: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad tgt_dfs_set_phyerr_filter_offload ; .previous");

// source line 42
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_psoc_get_dfs_txops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_dfs_tx_ops {
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: tx_ops is null\0".as_ptr()) as *const u8), ((b"wlan_psoc_get_dfs_txops\0".as_ptr()) as *const u8));
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dfs_tx_ops);
    }
    return (((&raw mut (*(tx_ops)).dfs_tx_ops)) as *mut wlan_lmac_if_dfs_tx_ops);
}

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_dfs_is_5ghz_supported_in_pdev(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut dfs_tx_ops: *mut wlan_lmac_if_dfs_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dfs_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut is_5ghz: bool = ((0 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    let mut is_6ghz_only_pdev: bool = false;
    let mut low_5g: u32 = (0 as u32);
    let mut high_5g: u32 = (0 as u32);
    wlan_reg_get_freq_range(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (((&raw mut (low_5g))) as *mut u32), (((&raw mut (high_5g))) as *mut u32));
    is_6ghz_only_pdev = wlan_reg_is_range_only6g(low_5g, high_5g);
    if is_6ghz_only_pdev {
        return ((0 as i32)) != 0;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: null psoc\0".as_ptr()) as *const u8), ((b"tgt_dfs_is_5ghz_supported_in_pdev\0".as_ptr()) as *const u8));
            }
        }
        return ((0 as i32)) != 0;
    }
    dfs_tx_ops = wlan_psoc_get_dfs_txops(psoc);
    if (!(((!(dfs_tx_ops).is_null()) && (((*(dfs_tx_ops)).dfs_is_pdev_5ghz).is_some())))) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs_tx_ops is null\0".as_ptr()) as *const u8), ((b"tgt_dfs_is_5ghz_supported_in_pdev\0".as_ptr()) as *const u8));
            }
        }
        return ((0 as i32)) != 0;
    }
    status = (((*(dfs_tx_ops)).dfs_is_pdev_5ghz).unwrap_unchecked())(pdev, (((&raw mut (is_5ghz))) as *mut bool));
    if (((0 as u32)) != (status)) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Failed to get is_5ghz value\0".as_ptr()) as *const u8), ((b"tgt_dfs_is_5ghz_supported_in_pdev\0".as_ptr()) as *const u8));
            }
        }
        return ((0 as i32)) != 0;
    }
    return is_5ghz;
}

// source line 96
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_dfs_set_current_channel_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut dfs_chan_freq: u16, mut dfs_chan_flags: u64, mut dfs_chan_flagext: u16, mut dfs_chan_ieee: u8, mut dfs_chan_vhtop_freq_seg1: u8, mut dfs_chan_vhtop_freq_seg2: u8, mut dfs_chan_mhz_freq_seg1: u16, mut dfs_chan_mhz_freq_seg2: u16, mut dfs_chan_punc_pattern: u16, mut is_channel_updated: *mut bool) -> u32 {
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    if (!(tgt_dfs_is_5ghz_supported_in_pdev(pdev))) {
        return (0 as u32);
    }
    dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs is NULL\0".as_ptr()) as *const u8), ((b"tgt_dfs_set_current_channel_for_freq\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    dfs_set_current_channel_for_freq(dfs, dfs_chan_freq, dfs_chan_flags, dfs_chan_flagext, dfs_chan_ieee, dfs_chan_vhtop_freq_seg1, dfs_chan_vhtop_freq_seg2, dfs_chan_mhz_freq_seg1, dfs_chan_mhz_freq_seg2, dfs_chan_punc_pattern, is_channel_updated);
    return (0 as u32);
}

// source line 137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_dfs_radar_enable(mut pdev: *mut wlan_objmgr_pdev, mut no_cac: i32, mut opmode: u32, mut enable: bool) -> u32 {
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    let mut dfs_tx_ops: *mut wlan_lmac_if_dfs_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dfs_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs is NULL\0".as_ptr()) as *const u8), ((b"tgt_dfs_radar_enable\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    if (!((*(dfs)).dfs_is_offload_enabled)) {
        if enable {
            dfs_radar_enable(dfs, no_cac, opmode);
            return (0 as u32);
        } else {
            {
                if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                    qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Disabling dfs not allowed for non-offload chips\0".as_ptr()) as *const u8), ((b"tgt_dfs_radar_enable\0".as_ptr()) as *const u8));
                }
            }
            return (((16 as i32)) as u32);
        }
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: psoc is null\0".as_ptr()) as *const u8), ((b"tgt_dfs_radar_enable\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    dfs_tx_ops = wlan_psoc_get_dfs_txops(psoc);
    if (!(!(dfs_tx_ops).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs_tx_ops is null\0".as_ptr()) as *const u8), ((b"tgt_dfs_radar_enable\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    status = (((*(dfs_tx_ops)).dfs_send_offload_enable_cmd).unwrap_unchecked())(pdev, enable);
    if (((0 as u32)) != (status)) {
        if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
            qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Failed to enable dfs offload, pdev_id: %d\0".as_ptr()) as *const u8), ((b"tgt_dfs_radar_enable\0".as_ptr()) as *const u8), ((wlan_objmgr_pdev_get_pdev_id(pdev)) as i32));
        }
    }
    return status;
}

// source line 184
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_dfs_is_radar_enabled(mut pdev: *mut wlan_objmgr_pdev, mut ignore_dfs: *mut i32) {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs is NULL\0".as_ptr()) as *const u8), ((b"tgt_dfs_is_radar_enabled\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    dfs_is_radar_enabled(dfs, ignore_dfs);
}

// source line 230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_dfs_process_phyerr_filter_offload(mut pdev: *mut wlan_objmgr_pdev, mut wlan_radar_event: *mut radar_event_info) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs is NULL\0".as_ptr()) as *const u8), ((b"tgt_dfs_process_phyerr_filter_offload\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    if (!((*(dfs)).dfs_is_offload_enabled)) {
        dfs_process_phyerr_filter_offload(dfs, wlan_radar_event);
    } else {
        if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
            qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Unexpected phyerror as DFS is offloaded, pdev_id: %d\0".as_ptr()) as *const u8), ((b"tgt_dfs_process_phyerr_filter_offload\0".as_ptr()) as *const u8), ((wlan_objmgr_pdev_get_pdev_id(pdev)) as i32));
        }
    }
    return (0 as u32);
}

// source line 252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_dfs_is_phyerr_filter_offload(mut psoc: *mut wlan_objmgr_psoc, mut is_phyerr_filter_offload: *mut bool) -> u32 {
    let mut soc_obj: *mut dfs_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_soc_priv_obj);
    if (!(!(psoc).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: psoc is null\0".as_ptr()) as *const u8), ((b"tgt_dfs_is_phyerr_filter_offload\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((16 as i32)) as u32))) as *mut dfs_soc_priv_obj);
    if (!(!(soc_obj).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Failed to get dfs psoc component\0".as_ptr()) as *const u8), ((b"tgt_dfs_is_phyerr_filter_offload\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    (*(is_phyerr_filter_offload)) = (*(soc_obj)).dfs_is_phyerr_filter_offload;
    return (0 as u32);
}

// source line 290
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_dfs_is_precac_timer_running(mut pdev: *mut wlan_objmgr_pdev, mut is_precac_timer_running: *mut bool) -> u32 {
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    if (!(tgt_dfs_is_5ghz_supported_in_pdev(pdev))) {
        return (0 as u32);
    }
    dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs is NULL\0".as_ptr()) as *const u8), ((b"tgt_dfs_is_precac_timer_running\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    (*(is_precac_timer_running)) = dfs_is_precac_timer_running(dfs);
    return (0 as u32);
}

// source line 310
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_dfs_get_radars(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    if (!(tgt_dfs_is_5ghz_supported_in_pdev(pdev))) {
        return (0 as u32);
    }
    dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs is NULL\0".as_ptr()) as *const u8), ((b"tgt_dfs_get_radars\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    if (!((*(dfs)).dfs_is_offload_enabled)) {
        dfs_get_radars(dfs);
    }
    return (0 as u32);
}

// source line 330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_dfs_destroy_object(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs is NULL\0".as_ptr()) as *const u8), ((b"tgt_dfs_destroy_object\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    dfs_destroy_object(dfs);
    return (0 as u32);
}

// source line 347
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_dfs_set_tx_leakage_threshold(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    let mut tx_leakage_threshold: u32 = (0 as u32);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: psoc is null\0".as_ptr()) as *const u8), ((b"tgt_dfs_set_tx_leakage_threshold\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs is NULL\0".as_ptr()) as *const u8), ((b"tgt_dfs_set_tx_leakage_threshold\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    ucfg_mlme_get_sap_tx_leakage_threshold(psoc, (((&raw mut (tx_leakage_threshold))) as *mut u32));
    (*(dfs)).tx_leakage_threshold = ((tx_leakage_threshold) as u16);
    {
        if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
            qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs tx_leakage_threshold = %d\0".as_ptr()) as *const u8), ((b"tgt_dfs_set_tx_leakage_threshold\0".as_ptr()) as *const u8), (((*(dfs)).tx_leakage_threshold) as i32));
        }
    }
    return (0 as u32);
}

// source line 376
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_dfs_control(mut pdev: *mut wlan_objmgr_pdev, mut id: u32, mut indata: *mut core::ffi::c_void, mut insize: u32, mut outdata: *mut core::ffi::c_void, mut outsize: *mut u32, mut error: *mut i32) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs is NULL\0".as_ptr()) as *const u8), ((b"tgt_dfs_control\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    (*(error)) = dfs_control(dfs, id, indata, insize, outdata, outsize);
    return (0 as u32);
}

// source line 414
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_dfs_agile_precac_start(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return (0 as u32);
}

// source line 470
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_dfs_set_agile_precac_state(mut pdev: *mut wlan_objmgr_pdev, mut agile_precac_state: i32) -> u32 {
    return (0 as u32);
}

// source line 504
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_dfs_ocac_complete(mut pdev: *mut wlan_objmgr_pdev, mut adfs_status: *mut vdev_adfs_complete_status) -> u32 {
    return (0 as u32);
}

// source line 512
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_dfs_process_radar_ind(mut pdev: *mut wlan_objmgr_pdev, mut radar_found: *mut radar_found_info) -> u32 {
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    let mut status: u32 = (((16 as i32)) as u32);
    if (!(!(pdev).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: null pdev\0".as_ptr()) as *const u8), ((b"tgt_dfs_process_radar_ind\0".as_ptr()) as *const u8));
            }
        }
        return status;
    }
    dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs is null\0".as_ptr()) as *const u8), ((b"tgt_dfs_process_radar_ind\0".as_ptr()) as *const u8));
            }
        }
        return status;
    }
    dfs_translate_radar_params(dfs, radar_found);
    status = dfs_process_radar_ind(dfs, radar_found);
    dfs_inc_num_radar(dfs);
    return status;
}

// source line 543
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_dfs_cac_complete(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u32) -> u32 {
    dfs_mlme_proc_cac(pdev, vdev_id);
    return (0 as u32);
}

// source line 552
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_dfs_reg_ev_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut dfs_tx_ops: *mut wlan_lmac_if_dfs_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dfs_tx_ops);
    if (!(!(psoc).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: null psoc\0".as_ptr()) as *const u8), ((b"tgt_dfs_reg_ev_handler\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    dfs_tx_ops = wlan_psoc_get_dfs_txops(psoc);
    if (!(!(dfs_tx_ops).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: null dfs_tx_ops\0".as_ptr()) as *const u8), ((b"tgt_dfs_reg_ev_handler\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    if ((*(dfs_tx_ops)).dfs_reg_ev_handler).is_some() {
        return (((*(dfs_tx_ops)).dfs_reg_ev_handler).unwrap_unchecked())(psoc);
    }
    return (((16 as i32)) as u32);
}

// source line 574
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_dfs_stop(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    if (!(tgt_dfs_is_5ghz_supported_in_pdev(pdev))) {
        return (0 as u32);
    }
    dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs is NULL\0".as_ptr()) as *const u8), ((b"tgt_dfs_stop\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    dfs_stop(dfs);
    return (0 as u32);
}

// source line 593
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_dfs_process_emulate_bang_radar_cmd(mut pdev: *mut wlan_objmgr_pdev, mut dfs_unit_test: *mut dfs_emulate_bang_radar_test_cmd) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dfs_tx_ops: *mut wlan_lmac_if_dfs_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dfs_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: psoc is null\0".as_ptr()) as *const u8), ((b"tgt_dfs_process_emulate_bang_radar_cmd\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    dfs_tx_ops = wlan_psoc_get_dfs_txops(psoc);
    if ((!(dfs_tx_ops).is_null()) && (((*(dfs_tx_ops)).dfs_process_emulate_bang_radar_cmd).is_some())) {
        return (((*(dfs_tx_ops)).dfs_process_emulate_bang_radar_cmd).unwrap_unchecked())(pdev, dfs_unit_test);
    } else {
        {
            qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs_tx_ops=%pK\0".as_ptr()) as *const u8), ((b"tgt_dfs_process_emulate_bang_radar_cmd\0".as_ptr()) as *const u8), dfs_tx_ops);
        }
    }
    return (((16 as i32)) as u32);
}

// source line 618
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_dfs_set_phyerr_filter_offload(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dfs_tx_ops: *mut wlan_lmac_if_dfs_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dfs_tx_ops);
    let mut soc_obj: *mut dfs_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_soc_priv_obj);
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: psoc is null\0".as_ptr()) as *const u8), ((b"tgt_dfs_set_phyerr_filter_offload\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((16 as i32)) as u32))) as *mut dfs_soc_priv_obj);
    if (!(!(soc_obj).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Failed to get dfs psoc component\0".as_ptr()) as *const u8), ((b"tgt_dfs_set_phyerr_filter_offload\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    dfs_tx_ops = wlan_psoc_get_dfs_txops(psoc);
    if ((!(dfs_tx_ops).is_null()) && (((*(dfs_tx_ops)).dfs_set_phyerr_filter_offload).is_some())) {
        return (((*(dfs_tx_ops)).dfs_set_phyerr_filter_offload).unwrap_unchecked())(pdev, (*(soc_obj)).dfs_is_phyerr_filter_offload);
    } else {
        {
            qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs_tx_ops=%pK\0".as_ptr()) as *const u8), ((b"tgt_dfs_set_phyerr_filter_offload\0".as_ptr()) as *const u8), dfs_tx_ops);
        }
    }
    return (((16 as i32)) as u32);
}

