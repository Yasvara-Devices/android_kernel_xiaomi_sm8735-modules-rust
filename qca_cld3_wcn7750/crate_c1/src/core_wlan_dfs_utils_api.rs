// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dfs_utils_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/src/wlan_dfs_utils_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_cac_valid_reset_for_freq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_cac_valid_reset_for_freq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_reset_precaclists: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_reset_precaclists ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_unmark_precac_nol_for_freq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_unmark_precac_nol_for_freq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_cancel_precac_timer: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_cancel_precac_timer ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_cancel_cac_timer: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_cancel_cac_timer ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_start_cac_timer: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_start_cac_timer ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_cac_stop: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_cac_stop ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_stacac_stop: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_stacac_stop ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_get_usenol: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_get_usenol ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_radar_disable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_radar_disable ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_set_update_nol_flag: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_set_update_nol_flag ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_get_update_nol_flag: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_get_update_nol_flag ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_get_dfs_use_nol: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_get_dfs_use_nol ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_get_nol_timeout: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_get_nol_timeout ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_nol_addchan: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_nol_addchan ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_nol_update: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_nol_update ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_bw_reduce: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_bw_reduce ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_set_cac_timer_running: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_set_cac_timer_running ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_get_nol_chfreq_and_chwidth: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_get_nol_chfreq_and_chwidth ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_get_vdev_random_channel_for_freq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_get_vdev_random_channel_for_freq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_get_random_channel_for_freq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_get_random_channel_for_freq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_bw_reduced_channel_for_freq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_bw_reduced_channel_for_freq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_init_nol: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_init_nol ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_save_nol: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_save_nol ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_print_nol_channels: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_print_nol_channels ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_clear_nol_channels: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_clear_nol_channels ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_reg_update_nol_chan_for_freq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_reg_update_nol_chan_for_freq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_freq_to_chan: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_freq_to_chan ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_chan_to_freq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_chan_to_freq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_dfs_mark_leaking_chan_for_freq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_dfs_mark_leaking_chan_for_freq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_utils_is_dfs_cfreq2_ch: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad utils_is_dfs_cfreq2_ch ; .previous");

// source line 48
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_reset(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    dfs_reset(dfs);
    dfs_nol_update(dfs);
    dfs_reset_precaclists(dfs);
    dfs_init_chan_state_array(pdev);
    if ((((((*(dfs)).dfs_use_puncture) as i32)) != 0) && ((!((*(dfs)).dfs_is_stadfs_enabled)))) {
        dfs_punc_sm_stop_all(dfs);
    }
    return (0 as u32);
}

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_is_freq_in_nol(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return ((0 as i32)) != 0;
    }
    return dfs_is_freq_in_nol(dfs, freq);
}

// source line 79
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_cac_valid_reset_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut prevchan_freq: u16, mut prevchan_flags: u32) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    dfs_cac_valid_reset_for_freq(dfs, prevchan_freq, prevchan_flags);
    return (0 as u32);
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_reset_precaclists(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    dfs_reset_precaclists(dfs);
    return (0 as u32);
}

// source line 112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_unmark_precac_nol_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut chan_freq: u16) {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return;
    }
    dfs_unmark_precac_nol_for_freq(dfs, chan_freq);
}

// source line 127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_cancel_precac_timer(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    dfs_cancel_precac_timer(dfs);
    return (0 as u32);
}

// source line 142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_start_precac_timer(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: NULL dfs\0".as_ptr()) as *const u8), ((b"utils_dfs_start_precac_timer\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    if (!(((*(dfs)).dfs_precac_secondary_freq_mhz) != 0)) {
        return (((16 as i32)) as u32);
    }
    dfs_start_precac_timer_for_freq(dfs, (*(dfs)).dfs_precac_secondary_freq_mhz);
    return (0 as u32);
}

// source line 180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_cancel_cac_timer(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    dfs_cancel_cac_timer(dfs);
    return (0 as u32);
}

// source line 194
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_start_cac_timer(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    dfs_start_cac_timer(dfs);
    return (0 as u32);
}

// source line 208
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_deliver_cac_state_events(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    dfs_deliver_cac_state_events(dfs);
    return (0 as u32);
}

// source line 222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_deliver_cac_state_events_for_prevchan(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    dfs_deliver_cac_state_events_for_prevchan(dfs);
    return (0 as u32);
}

// source line 235
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_cac_stop(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    dfs_cac_stop(dfs);
    return (0 as u32);
}

// source line 256
unsafe extern "C" fn dfs_fill_chan_info(mut chan: *mut dfs_channel, mut wlan_chan: *mut wlan_channel) {
    (*(chan)).dfs_ch_freq = (*(wlan_chan)).ch_freq;
    (*(chan)).dfs_ch_flags = (*(wlan_chan)).ch_flags;
    (*(chan)).dfs_ch_flagext = (*(wlan_chan)).ch_flagext;
    (*(chan)).dfs_ch_ieee = (*(wlan_chan)).ch_ieee;
    (*(chan)).dfs_ch_vhtop_ch_freq_seg1 = (*(wlan_chan)).ch_freq_seg1;
    (*(chan)).dfs_ch_vhtop_ch_freq_seg2 = (*(wlan_chan)).ch_freq_seg2;
    (*(chan)).dfs_ch_mhz_freq_seg1 = (((*(wlan_chan)).ch_cfreq1) as u16);
    (*(chan)).dfs_ch_mhz_freq_seg2 = (((*(wlan_chan)).ch_cfreq2) as u16);
}

// source line 270
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_is_precac_done(mut pdev: *mut wlan_objmgr_pdev, mut wlan_chan: *mut wlan_channel) -> bool {
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    let mut chan: dfs_channel = core::mem::zeroed::<dfs_channel>();
    dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return ((0 as i32)) != 0;
    }
    dfs_fill_chan_info((((&raw mut (chan))) as *mut dfs_channel), wlan_chan);
    return dfs_is_precac_done(dfs, (((&raw mut (chan))) as *mut dfs_channel));
}

// source line 285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_is_cac_required(mut pdev: *mut wlan_objmgr_pdev, mut cur_chan: *mut wlan_channel, mut prev_chan: *mut wlan_channel, mut continue_current_cac: *mut bool) -> bool {
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    let mut cur_channel: dfs_channel = core::mem::zeroed::<dfs_channel>();
    let mut prev_channel: dfs_channel = core::mem::zeroed::<dfs_channel>();
    dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return ((0 as i32)) != 0;
    }
    dfs_fill_chan_info((((&raw mut (cur_channel))) as *mut dfs_channel), cur_chan);
    dfs_fill_chan_info((((&raw mut (prev_channel))) as *mut dfs_channel), prev_chan);
    return dfs_is_cac_required(dfs, (((&raw mut (cur_channel))) as *mut dfs_channel), (((&raw mut (prev_channel))) as *mut dfs_channel), continue_current_cac, ((1 as i32)) != 0);
}

// source line 308
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_is_cac_required_on_dfs_curchan(mut pdev: *mut wlan_objmgr_pdev, mut continue_current_cac: *mut bool, mut is_vap_restart: bool) -> bool {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return ((0 as i32)) != 0;
    }
    return dfs_is_cac_required(dfs, (*(dfs)).dfs_curchan, (*(dfs)).dfs_prevchan, continue_current_cac, is_vap_restart);
}

// source line 325
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_stacac_stop(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    dfs_stacac_stop(dfs);
    return (0 as u32);
}

// source line 339
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_get_usenol(mut pdev: *mut wlan_objmgr_pdev, mut usenol: *mut u16) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(usenol)) = ((dfs_get_use_nol(dfs)) as u16);
    return (0 as u32);
}

// source line 353
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_is_spruce_spur_war_applicable(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    let mut target_type: u32 = 0 as u32;
    let mut tgt_tx_ops: *mut wlan_lmac_if_target_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_target_tx_ops);
    let mut cur_freq: u32 = 0 as u32;
    dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return ((0 as i32)) != 0;
    }
    psoc = (*((*(dfs)).dfs_soc_obj)).psoc;
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"utils_dfs_is_spruce_spur_war_applicable\0".as_ptr()) as *const u8));
            }
        }
        return ((0 as i32)) != 0;
    }
    tgt_tx_ops = (((&raw mut (*(tx_ops)).target_tx_ops)) as *mut wlan_lmac_if_target_tx_ops);
    target_type = lmac_get_target_type((*(dfs)).dfs_pdev_obj);
    if (((!(((*(tgt_tx_ops)).tgt_is_tgt_type_qcn6122).is_some()))) || ((!(((*(tgt_tx_ops)).tgt_is_tgt_type_qcn9160).is_some())))) {
        return ((0 as i32)) != 0;
    }
    if (((!((((*(tgt_tx_ops)).tgt_is_tgt_type_qcn6122).unwrap_unchecked())(target_type)))) || ((!((((*(tgt_tx_ops)).tgt_is_tgt_type_qcn9160).unwrap_unchecked())(target_type))))) {
        return ((0 as i32)) != 0;
    }
    cur_freq = (((*((*(dfs)).dfs_curchan)).dfs_ch_freq) as u32);
    if (((((((((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((8388864 as i32)) as u64)))) == ((((8388864 as i32)) as u64)))) || ((((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((8589934848 as i64)) as u64)))) == ((((8589934848 as i64)) as u64)))) || ((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((77309411328 as i64)) as u64)))) == ((((77309411328 as i64)) as u64)))))))) || ((((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((549755814144 as i64)) as u64)))) == ((((549755814144 as i64)) as u64)))) || ((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((618475290624 as i64)) as u64)))) == ((((618475290624 as i64)) as u64)))))))) || ((((((((((((((((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((2097408 as i32)) as u64)))) == ((((2097408 as i32)) as u64)))) || ((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((4194560 as i32)) as u64)))) == ((((4194560 as i32)) as u64)))))) || ((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((131328 as i32)) as u64)))) == ((((131328 as i32)) as u64)))))) || ((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((262400 as i32)) as u64)))) == ((((262400 as i32)) as u64)))))) || ((((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((536871168 as i32)) as u64)))) == ((((536871168 as i32)) as u64)))) || ((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((69256347648 as i64)) as u64)))) == ((((69256347648 as i64)) as u64)))))))) || ((((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((1073742080 as i32)) as u64)))) == ((((1073742080 as i32)) as u64)))) || ((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((69793218560 as i64)) as u64)))) == ((((69793218560 as i64)) as u64)))))))) || ((((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((137438953728 as i64)) as u64)))) == ((((137438953728 as i64)) as u64)))) || ((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((206158430208 as i64)) as u64)))) == ((((206158430208 as i64)) as u64)))))))) || ((((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((274877907200 as i64)) as u64)))) == ((((274877907200 as i64)) as u64)))) || ((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((343597383680 as i64)) as u64)))) == ((((343597383680 as i64)) as u64)))))))))) || ((((((((((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((320 as i32)) as u64)))) == ((((320 as i32)) as u64)))) || ((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((65792 as i32)) as u64)))) == ((((65792 as i32)) as u64)))))) || ((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((1048832 as i32)) as u64)))) == ((((1048832 as i32)) as u64)))))) || ((((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((268435712 as i32)) as u64)))) == ((((268435712 as i32)) as u64)))) || ((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((68987912192 as i64)) as u64)))) == ((((68987912192 as i64)) as u64)))))))) || ((((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((68719476992 as i64)) as u64)))) == ((((68719476992 as i64)) as u64)))) || ((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((68719476736 as i64)) as u64)))) == ((((68719476736 as i64)) as u64))))))))) {
        let mut is_chan_spur_80mhzfreq: bool = ((((cur_freq) >= ((((5260 as i32)) as u32)))) && (((cur_freq) <= ((((5320 as i32)) as u32)))));
        if is_chan_spur_80mhzfreq {
            return ((1 as i32)) != 0;
        }
        return ((0 as i32)) != 0;
    }
    if (((((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((67109120 as i32)) as u64)))) == ((((67109120 as i32)) as u64)))) || ((((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((17179869440 as i64)) as u64)))) == ((((17179869440 as i64)) as u64)))) || ((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((85899345920 as i64)) as u64)))) == ((((85899345920 as i64)) as u64)))))))) || ((((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((1099511628032 as i64)) as u64)))) == ((((1099511628032 as i64)) as u64)))) || ((((((*((*(dfs)).dfs_curchan)).dfs_ch_flags) & ((((1168231104512 as i64)) as u64)))) == ((((1168231104512 as i64)) as u64))))))) {
        let mut is_chan_spur_160mhz_freq: bool = ((((((cur_freq) >= ((((5180 as i32)) as u32)))) && (((cur_freq) <= ((((5320 as i32)) as u32)))))) && (((cur_freq) != ((((5200 as i32)) as u32)))));
        if is_chan_spur_160mhz_freq {
            return ((1 as i32)) != 0;
        }
        return ((0 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 413
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_radar_disable(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    dfs_radar_disable(dfs);
    return (0 as u32);
}

// source line 427
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_set_update_nol_flag(mut pdev: *mut wlan_objmgr_pdev, mut val: bool) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    dfs_set_update_nol_flag(dfs, val);
    return (0 as u32);
}

// source line 442
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_get_update_nol_flag(mut pdev: *mut wlan_objmgr_pdev, mut nol_flag: *mut bool) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(nol_flag)) = dfs_get_update_nol_flag(dfs);
    return (0 as u32);
}

// source line 457
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_get_dfs_use_nol(mut pdev: *mut wlan_objmgr_pdev, mut dfs_use_nol: *mut i32) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(dfs_use_nol)) = dfs_get_use_nol(dfs);
    return (0 as u32);
}

// source line 472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_get_nol_timeout(mut pdev: *mut wlan_objmgr_pdev, mut dfs_nol_timeout: *mut i32) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(dfs_nol_timeout)) = dfs_get_nol_timeout(dfs);
    return (0 as u32);
}

// source line 487
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_nol_addchan(mut pdev: *mut wlan_objmgr_pdev, mut freq: u16, mut dfs_nol_timeout: u32) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    {
        qdf_spin_lock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock), ((b"utils_dfs_nol_addchan\0".as_ptr()) as *const u8));
        dfs_nol_addchan(dfs, freq, dfs_nol_timeout);
        qdf_spin_unlock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock));
    }
    return (0 as u32);
}

// source line 503
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_nol_update(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    dfs_nol_update(dfs);
    return (0 as u32);
}

// source line 517
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_second_segment_radar_disable(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    dfs_second_segment_radar_disable(dfs);
    return (0 as u32);
}

// source line 530
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_bw_reduce(mut pdev: *mut wlan_objmgr_pdev, mut bw_reduce: bool) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(dfs)).dfs_bw_reduced = bw_reduce;
    return (0 as u32);
}

// source line 545
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_is_bw_reduce(mut pdev: *mut wlan_objmgr_pdev, mut bw_reduce: *mut bool) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(bw_reduce)) = (*(dfs)).dfs_bw_reduced;
    return (0 as u32);
}

// source line 559
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_fetch_nol_ie_info(mut pdev: *mut wlan_objmgr_pdev, mut nol_ie_bandwidth: *mut u8, mut nol_ie_startfreq: *mut u16, mut nol_ie_bitmap: *mut u8) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    dfs_fetch_nol_ie_info(dfs, nol_ie_bandwidth, nol_ie_startfreq, nol_ie_bitmap);
    return (0 as u32);
}

// source line 576
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_set_rcsa_flags(mut pdev: *mut wlan_objmgr_pdev, mut is_rcsa_ie_sent: bool, mut is_nol_ie_sent: bool) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    dfs_set_rcsa_flags(dfs, is_rcsa_ie_sent, is_nol_ie_sent);
    return (0 as u32);
}

// source line 591
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_get_rcsa_flags(mut pdev: *mut wlan_objmgr_pdev, mut is_rcsa_ie_sent: *mut bool, mut is_nol_ie_sent: *mut bool) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    dfs_get_rcsa_flags(dfs, is_rcsa_ie_sent, is_nol_ie_sent);
    return (0 as u32);
}

// source line 605
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_process_nol_ie_bitmap(mut pdev: *mut wlan_objmgr_pdev, mut nol_ie_bandwidth: u8, mut nol_ie_startfreq: u16, mut nol_ie_bitmap: u8) -> bool {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return ((0 as i32)) != 0;
    }
    return dfs_process_nol_ie_bitmap(dfs, nol_ie_bandwidth, nol_ie_startfreq, nol_ie_bitmap);
}

// source line 620
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_set_cac_timer_running(mut pdev: *mut wlan_objmgr_pdev, mut val: i32) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    wlan_dfs::__bf_set_dfs_cac_timer_running(((dfs) as *mut wlan_dfs), ((val) as u8));
    return (0 as u32);
}

// source line 635
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_get_nol_chfreq_and_chwidth(mut pdev: *mut wlan_objmgr_pdev, mut nollist: *mut core::ffi::c_void, mut nol_chfreq: *mut u32, mut nol_chwidth: *mut u32, mut index: i32) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    dfs_get_nol_chfreq_and_chwidth(((nollist) as *mut dfsreq_nolelem), nol_chfreq, nol_chwidth, index);
    return (0 as u32);
}

// source line 653
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_update_cur_chan_flags(mut pdev: *mut wlan_objmgr_pdev, mut flags: u64, mut flagext: u16) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    dfs_update_cur_chan_flags(dfs, flags, flagext);
    return (0 as u32);
}

// source line 668
unsafe extern "C" fn utils_dfs_get_max_phy_mode(mut pdev: *mut wlan_objmgr_pdev, mut phy_mode: *mut u32) {
    return;
}

// source line 674
unsafe extern "C" fn utils_dfs_get_max_sup_width(mut pdev: *mut wlan_objmgr_pdev, mut ch_width: *mut u8) {
    return;
}

// source line 823
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_get_nol_history_chan_list(mut pdev: *mut wlan_objmgr_pdev, mut clist: *mut core::ffi::c_void, mut num_chan: *mut u32) {
    utils_dfs_get_chan_list(pdev, clist, num_chan);
}

// source line 829
unsafe extern "C" fn utils_dfs_get_channel_list(mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut chan_list: *mut dfs_channel, mut num_chan: *mut u32) {
    let mut pcl_ch: [u32; 102] = { let mut __init: [u32; 102] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut weight_list: [u8; 102] = { let mut __init: [u8; 102] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut len: u32 = 0 as u32;
    let mut weight_len: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut conn_count: u32 = (0 as u32);
    let mut mode: u32 = 0 as u32;
    let mut vdev_id: u8 = (((255 as i32)) as u8);
    let mut op_mode: u32 = 0 as u32;
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        (*(num_chan)) = (0 as u32);
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: null psoc\0".as_ptr()) as *const u8), ((b"utils_dfs_get_channel_list\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    len = (((102 as u64)) as u32);
    weight_len = (((102 as u64)) as u32);
    if !(vdev).is_null() {
        vdev_id = wlan_vdev_get_id(vdev);
        op_mode = wlan_vdev_mlme_get_opmode(vdev);
        mode = policy_mgr_qdf_opmode_to_pm_con_mode(psoc, op_mode, vdev_id);
    } else {
        mode = (((1 as i32)) as u32);
    }
    conn_count = policy_mgr_mode_specific_connection_count(psoc, mode, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    if (((0 as u32)) == (conn_count)) {
        policy_mgr_get_pcl(psoc, mode, (((&raw mut (pcl_ch))) as *mut u32), (((&raw mut (len))) as *mut u32), (((&raw mut (weight_list))) as *mut u8), weight_len, vdev_id);
    } else {
        policy_mgr_get_pcl_for_scc_in_same_mode(psoc, mode, (((&raw mut (pcl_ch))) as *mut u32), (((&raw mut (len))) as *mut u32), (((&raw mut (weight_list))) as *mut u8), weight_len, vdev_id);
    }
    if (((*(num_chan))) < (len)) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Invalid len src=%d, dst=%d\0".as_ptr()) as *const u8), ((b"utils_dfs_get_channel_list\0".as_ptr()) as *const u8), (*(num_chan)), len);
            }
        }
        (*(num_chan)) = (0 as u32);
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (len))) { break '__kf_loop_1; }
            ((*(chan_list).wrapping_offset((i) as isize))).dfs_ch_ieee = wlan_reg_freq_to_chan(pdev, (*((((&raw mut (pcl_ch))) as *mut u32)).wrapping_offset((i) as isize)));
            ((*(chan_list).wrapping_offset((i) as isize))).dfs_ch_freq = (((*((((&raw mut (pcl_ch))) as *mut u32)).wrapping_offset((i) as isize))) as u16);
            if wlan_reg_is_dfs_for_freq(pdev, (*((((&raw mut (pcl_ch))) as *mut u32)).wrapping_offset((i) as isize))) {
                { let __lp = ((&raw mut ((*(chan_list).wrapping_offset((i) as isize))).dfs_ch_flagext)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u16))); *__lp = __nv; __nv };
            }
        }
    }
    (*(num_chan)) = i;
    {
        {
            qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: num channels %d\0".as_ptr()) as *const u8), ((b"utils_dfs_get_channel_list\0".as_ptr()) as *const u8), i);
        }
    }
}

// source line 892
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_get_chan_list(mut pdev: *mut wlan_objmgr_pdev, mut clist: *mut core::ffi::c_void, mut num_chan: *mut u32) {
    utils_dfs_get_channel_list(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev), ((clist) as *mut dfs_channel), num_chan);
}

// source line 899
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_can_ignore_radar_event(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    return policy_mgr_get_can_skip_radar_event(wlan_pdev_get_psoc(pdev), (((255 as i32)) as u8));
}

// source line 907
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_get_vdev_random_channel_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut flags: u16, mut chan_params: *mut ch_params, mut hw_mode: *mut u32, mut target_chan_freq: *mut u16, mut acs_info: *mut dfs_acs_info) -> u32 {
    let mut dfs_reg: u32 = 0 as u32;
    let mut num_chan: u32 = 0 as u32;
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut chan_list: *mut dfs_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_channel);
    let mut status: u32 = 0 as u32;
    '__lbl_random_chan_error: {
        num_chan = (((102 as i32)) as u32);
        dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
        chan_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_channel);
        status = (((16 as i32)) as u32);
        (*(target_chan_freq)) = (0 as u16);
        psoc = wlan_pdev_get_psoc(pdev);
        if (!(!(psoc).is_null())) {
            {
                if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                    qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: null psoc\0".as_ptr()) as *const u8), ((b"utils_dfs_get_vdev_random_channel_for_freq\0".as_ptr()) as *const u8));
                }
            }
            break '__lbl_random_chan_error;
        }
        dfs = wlan_pdev_get_dfs_obj(pdev);
        if (!(!(dfs).is_null())) {
            {
                if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                    qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: null dfs\0".as_ptr()) as *const u8), ((b"utils_dfs_get_vdev_random_channel_for_freq\0".as_ptr()) as *const u8));
                }
            }
            break '__lbl_random_chan_error;
        }
        wlan_reg_get_dfs_region(pdev, (((&raw mut (dfs_reg))) as *mut u32));
        chan_list = ((__qdf_mem_malloc(((((num_chan) as u64)).wrapping_mul((32u64))), ((b"utils_dfs_get_vdev_random_channel_for_freq\0".as_ptr()) as *const u8), (((933 as i32)) as u32))) as *mut dfs_channel);
        if (!(!(chan_list).is_null())) {
            break '__lbl_random_chan_error;
        }
        utils_dfs_get_channel_list(pdev, vdev, chan_list, (((&raw mut (num_chan))) as *mut u32));
        if (!((num_chan) != 0)) {
            {
                if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                    qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: zero channels\0".as_ptr()) as *const u8), ((b"utils_dfs_get_vdev_random_channel_for_freq\0".as_ptr()) as *const u8));
                }
            }
            break '__lbl_random_chan_error;
        }
        if (!(((*(chan_params)).ch_width) != 0)) {
            utils_dfs_get_max_sup_width(pdev, (((((&raw mut (*(chan_params)).ch_width)) as *mut u32)) as *mut u8));
        }
        (*(target_chan_freq)) = dfs_prepare_random_channel_for_freq(dfs, chan_list, num_chan, ((flags) as u32), chan_params, ((dfs_reg) as u8), acs_info);
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: input width=%d\0".as_ptr()) as *const u8), ((b"utils_dfs_get_vdev_random_channel_for_freq\0".as_ptr()) as *const u8), (*(chan_params)).ch_width);
            }
        }
        if ((*(target_chan_freq))) != 0 {
            wlan_reg_set_channel_params_for_pwrmode(pdev, (((*(target_chan_freq))) as u32), (0 as u32), chan_params, (0 as i32));
            utils_dfs_get_max_phy_mode(pdev, hw_mode);
            status = (0 as u32);
        }
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: ch=%d, seg0=%d, seg1=%d, width=%d\0".as_ptr()) as *const u8), ((b"utils_dfs_get_vdev_random_channel_for_freq\0".as_ptr()) as *const u8), (((*(target_chan_freq))) as i32), (((*(chan_params)).center_freq_seg0) as i32), (((*(chan_params)).center_freq_seg1) as i32), (*(chan_params)).ch_width);
            }
        }
    } // label: random_chan_error
    __qdf_mem_free(((chan_list) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 978
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_get_random_channel_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut flags: u16, mut ch_params: *mut ch_params, mut hw_mode: *mut u32, mut target_chan_freq: *mut u16, mut acs_info: *mut dfs_acs_info) -> u32 {
    return utils_dfs_get_vdev_random_channel_for_freq(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev), flags, ch_params, hw_mode, target_chan_freq, acs_info);
}

// source line 996
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_bw_reduced_channel_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut chan_params: *mut ch_params, mut hw_mode: *mut u32, mut target_chan_freq: *mut u16) -> u32 {
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut ch_state: u32 = 0 as u32;
    let mut status: u32 = (((16 as i32)) as u32);
    let mut dfs_curchan: *mut dfs_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_channel);
    (*(target_chan_freq)) = (0 as u16);
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: null psoc\0".as_ptr()) as *const u8), ((b"utils_dfs_bw_reduced_channel_for_freq\0".as_ptr()) as *const u8));
            }
        }
        return status;
    }
    dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: null dfs\0".as_ptr()) as *const u8), ((b"utils_dfs_bw_reduced_channel_for_freq\0".as_ptr()) as *const u8));
            }
        }
        return status;
    }
    dfs_curchan = (*(dfs)).dfs_curchan;
    ch_state = wlan_reg_get_channel_state_for_pwrmode(pdev, (((*(dfs_curchan)).dfs_ch_freq) as u32), (0 as i32));
    if ((((ch_state) == ((((2 as i32)) as u32)))) || (((ch_state) == ((((3 as i32)) as u32))))) {
        if (((*(chan_params)).ch_width) == ((((4 as i32)) as u32))) {
            (*(chan_params)).ch_width = (((2 as i32)) as u32);
        }
        (*(chan_params)).mhz_freq_seg0 = (((*(dfs_curchan)).dfs_ch_mhz_freq_seg1) as u32);
        (*(chan_params)).mhz_freq_seg1 = (((*(dfs_curchan)).dfs_ch_mhz_freq_seg2) as u32);
        wlan_reg_set_channel_params_for_pwrmode(pdev, (((*(dfs_curchan)).dfs_ch_freq) as u32), (0 as u32), chan_params, (0 as i32));
        (*(target_chan_freq)) = (*(dfs_curchan)).dfs_ch_freq;
        utils_dfs_get_max_phy_mode(pdev, hw_mode);
        return (0 as u32);
    }
    return status;
}

// source line 1060
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_init_nol(mut pdev: *mut wlan_objmgr_pdev) {
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut qdf_dev: *mut __qdf_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device);
    let mut dfs_nolinfo: *mut dfs_nol_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_nol_info);
    let mut len: i32 = 0 as i32;
    dfs = wlan_pdev_get_dfs_obj(pdev);
    psoc = wlan_pdev_get_psoc(pdev);
    if (((!(!(dfs).is_null()))) || ((!(!(psoc).is_null())))) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs %pK, psoc %pK\0".as_ptr()) as *const u8), ((b"utils_dfs_init_nol\0".as_ptr()) as *const u8), dfs, psoc);
            }
        }
        return;
    }
    qdf_dev = ((*(psoc)).soc_objmgr).qdf_dev;
    if (!(!((*(qdf_dev)).dev).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: null device\0".as_ptr()) as *const u8), ((b"utils_dfs_init_nol\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    dfs_nolinfo = ((__qdf_mem_malloc((1928u64), ((b"utils_dfs_init_nol\0".as_ptr()) as *const u8), (((1082 as i32)) as u32))) as *mut dfs_nol_info);
    if (!(!(dfs_nolinfo).is_null())) {
        return;
    }
    qdf_mem_zero(((dfs_nolinfo) as *mut core::ffi::c_void), (((1928u64)) as u32));
    len = pld_wlan_get_dfs_nol((*(qdf_dev)).dev, ((dfs_nolinfo) as *mut core::ffi::c_void), (((1928u64)) as u16));
    if ((len) > ((0 as i32))) {
        dfs_set_nol(dfs, (((&raw mut (*(dfs_nolinfo)).dfs_nol)) as *mut dfsreq_nolelem), (((*(dfs_nolinfo)).num_chans) as i32));
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: nol channels in pld\0".as_ptr()) as *const u8), ((b"utils_dfs_init_nol\0".as_ptr()) as *const u8));
            }
        }
        {
            qdf_spin_lock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock), ((b"utils_dfs_init_nol\0".as_ptr()) as *const u8));
            dfs_print_nol(dfs);
            qdf_spin_unlock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock));
        }
    } else {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: no nol in pld\0".as_ptr()) as *const u8), ((b"utils_dfs_init_nol\0".as_ptr()) as *const u8));
            }
        }
    }
    __qdf_mem_free(((dfs_nolinfo) as *mut core::ffi::c_void));
}

// source line 1101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_retrieve_nol(mut pdev: *mut wlan_objmgr_pdev) {
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    let mut dfs_persistent_nol: *mut dfsreq_nolinfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfsreq_nolinfo);
    let mut cc: u16 = (0 as u16);
    dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: null dfs\0".as_ptr()) as *const u8), ((b"utils_dfs_retrieve_nol\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    if (!((*(dfs)).is_retain_nol_cfg_enabled)) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((8192 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_NOL : %s: Store NOL cfg disabled\0".as_ptr()) as *const u8), ((b"utils_dfs_retrieve_nol\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    dfs_persistent_nol = (*(dfs)).dfs_mm_nolinfo;
    if (!(!(dfs_persistent_nol).is_null())) {
        return;
    }
    if ((*(dfs_persistent_nol)).dfs_ch_nchans) != 0 {
        if ((global_dfs_to_mlme).mlme_dfs_get_cc).is_some() {
            (((global_dfs_to_mlme).mlme_dfs_get_cc).unwrap_unchecked())(pdev, (((&raw mut (cc))) as *mut u16));
        }
        if (((((cc) as i32)) != 0) && (((((cc) as i32)) == ((((*(dfs_persistent_nol)).cc) as i32))))) {
            {
                if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((8192 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                    qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_NOL : %s: Initialising stored NOL chans %pK cc %d\0".as_ptr()) as *const u8), ((b"utils_dfs_retrieve_nol\0".as_ptr()) as *const u8), dfs_persistent_nol, (((*(dfs_persistent_nol)).cc) as i32));
                }
            }
            dfs_set_nol(dfs, (((&raw mut (*(dfs_persistent_nol)).dfs_nol)) as *mut dfsreq_nolelem), (((*(dfs_persistent_nol)).dfs_ch_nchans) as i32));
            {
                qdf_spin_lock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock), ((b"utils_dfs_retrieve_nol\0".as_ptr()) as *const u8));
                dfs_print_nol(dfs);
                qdf_spin_unlock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock));
            }
        } else {
            {
                if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((8192 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                    qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_NOL : %s: CC Mismatch. Current CC %d CC in NOL %d\0".as_ptr()) as *const u8), ((b"utils_dfs_retrieve_nol\0".as_ptr()) as *const u8), ((cc) as i32), (((*(dfs_persistent_nol)).cc) as i32));
                }
            }
        }
    } else {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((8192 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_NOL : %s: No NOL Channels\0".as_ptr()) as *const u8), ((b"utils_dfs_retrieve_nol\0".as_ptr()) as *const u8));
            }
        }
    }
}

// source line 1183
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_save_nol(mut pdev: *mut wlan_objmgr_pdev) {
    let mut dfs_nolinfo: *mut dfs_nol_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_nol_info);
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut qdf_dev: *mut __qdf_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device);
    let mut num_chans: i32 = (0 as i32);
    dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: null dfs\0".as_ptr()) as *const u8), ((b"utils_dfs_save_nol\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: null psoc\0".as_ptr()) as *const u8), ((b"utils_dfs_save_nol\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    qdf_dev = ((*(psoc)).soc_objmgr).qdf_dev;
    if (!(!((*(qdf_dev)).dev).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: null device\0".as_ptr()) as *const u8), ((b"utils_dfs_save_nol\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    dfs_nolinfo = ((__qdf_mem_malloc((1928u64), ((b"utils_dfs_save_nol\0".as_ptr()) as *const u8), (((1209 as i32)) as u32))) as *mut dfs_nol_info);
    if (!(!(dfs_nolinfo).is_null())) {
        return;
    }
    qdf_mem_zero(((dfs_nolinfo) as *mut core::ffi::c_void), (((1928u64)) as u32));
    {
        qdf_spin_lock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock), ((b"utils_dfs_save_nol\0".as_ptr()) as *const u8));
        dfs_get_nol(dfs, (((&raw mut (*(dfs_nolinfo)).dfs_nol)) as *mut dfsreq_nolelem), (((&raw mut (num_chans))) as *mut i32));
        qdf_spin_unlock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock));
    }
    if ((num_chans) > ((80 as i32))) {
        (*(dfs_nolinfo)).num_chans = (((80 as i32)) as u16);
    } else {
        (*(dfs_nolinfo)).num_chans = ((num_chans) as u16);
    }
    pld_wlan_set_dfs_nol((*(qdf_dev)).dev, ((dfs_nolinfo) as *mut core::ffi::c_void), (((1928u64)) as u16));
    __qdf_mem_free(((dfs_nolinfo) as *mut core::ffi::c_void));
}

// source line 1228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_print_nol_channels(mut pdev: *mut wlan_objmgr_pdev) {
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: null dfs\0".as_ptr()) as *const u8), ((b"utils_dfs_print_nol_channels\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    {
        qdf_spin_lock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock), ((b"utils_dfs_print_nol_channels\0".as_ptr()) as *const u8));
        dfs_print_nol(dfs);
        qdf_spin_unlock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock));
    }
}

// source line 1242
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_clear_nol_channels(mut pdev: *mut wlan_objmgr_pdev) {
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: null dfs\0".as_ptr()) as *const u8), ((b"utils_dfs_clear_nol_channels\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    {
        qdf_spin_lock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock), ((b"utils_dfs_clear_nol_channels\0".as_ptr()) as *const u8));
        dfs_print_nol(dfs);
        qdf_spin_unlock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock));
    }
    dfs_nol_timer_cleanup(dfs);
    dfs_nol_update(dfs);
    utils_dfs_save_nol(pdev);
}

// source line 1268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_reg_update_nol_chan_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq_list: *mut u16, mut num_chan: u8, mut nol_chan: bool) {
    wlan_reg_update_nol_ch_for_freq(pdev, freq_list, num_chan, nol_chan);
}

// source line 1281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_reg_update_nol_history_chan_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq_list: *mut u16, mut num_chan: u8, mut nol_history_chan: bool) {
    wlan_reg_update_nol_history_ch_for_freq(pdev, freq_list, num_chan, nol_history_chan);
}

// source line 1291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_freq_to_chan(mut freq: u32) -> u8 {
    let mut chan: u8 = 0 as u8;
    if ((freq) == ((0 as u32))) {
        return (0 as u8);
    }
    if ((((freq) > ((((2407 as i32)) as u32)))) && (((freq) < ((((2484 as i32)) as u32))))) {
        chan = (({ let __a: u32 = ((freq).wrapping_sub((((2407 as i32)) as u32))); let __b: u32 = (((5 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u8);
    } else {
        if ((freq) == ((((2484 as i32)) as u32))) {
            chan = (((14 as i32)) as u8);
        } else {
            if ((((freq) > ((((2407 as i32)) as u32)))) && (((freq) < ((((5000 as i32)) as u32))))) {
                chan = (((({ let __a: u32 = ((freq).wrapping_sub((((2512 as i32)) as u32))); let __b: u32 = (((20 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((15 as i32)) as u32)))) as u8);
            } else {
                chan = (({ let __a: u32 = ((freq).wrapping_sub((((5000 as i32)) as u32))); let __b: u32 = (((5 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u8);
            }
        }
    }
    return chan;
}

// source line 1312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_chan_to_freq(mut chan: u8) -> u32 {
    if ((((chan) as i32)) == ((0 as i32))) {
        return (0 as u32);
    }
    if ((((chan) as i32)) < ((14 as i32))) {
        return (((((2407 as i32)).wrapping_add(((((chan) as i32)).wrapping_mul((5 as i32)))))) as u32);
    } else {
        if ((((chan) as i32)) == ((14 as i32))) {
            return (((2484 as i32)) as u32);
        } else {
            if ((((chan) as i32)) < ((27 as i32))) {
                return (((((2512 as i32)).wrapping_add(((((((chan) as i32)).wrapping_sub((15 as i32)))).wrapping_mul((20 as i32)))))) as u32);
            } else {
                if ((((chan) as i32)) == ((170 as i32))) {
                    return (((5852 as i32)) as u32);
                } else {
                    return (((((5000 as i32)).wrapping_add(((((chan) as i32)).wrapping_mul((5 as i32)))))) as u32);
                }
            }
        }
    }
    0 as u32
}

// source line 1334
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_mark_leaking_chan_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut ch_width: u32, mut temp_chan_lst_sz: u8, mut temp_freq_lst: *mut u16) -> u32 {
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: null dfs\0".as_ptr()) as *const u8), ((b"utils_dfs_mark_leaking_chan_for_freq\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    return dfs_mark_leaking_chan_for_freq(dfs, ch_width, temp_chan_lst_sz, temp_freq_lst);
}

// source line 1354
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_get_dfsdomain(mut pdev: *mut wlan_objmgr_pdev) -> i32 {
    let mut dfsdomain: u32 = 0 as u32;
    wlan_reg_get_dfs_region(pdev, (((&raw mut (dfsdomain))) as *mut u32));
    return ((dfsdomain) as i32);
}

// source line 1400
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_get_num_chans() -> i32 {
    return (102 as i32);
}

// source line 1428
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_is_dfs_cfreq2_ch(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((((((*((*(dfs)).dfs_curchan)).dfs_ch_flagext) as i32)) & ((12 as i32)))) == ((4 as i32)));
}

// source line 1441
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_deliver_event(mut pdev: *mut wlan_objmgr_pdev, mut freq: u16, mut event: u32) {
    if ((global_dfs_to_mlme).mlme_dfs_deliver_event).is_some() {
        (((global_dfs_to_mlme).mlme_dfs_deliver_event).unwrap_unchecked())(pdev, freq, event);
    }
}

// source line 1448
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_reset_dfs_prevchan(mut pdev: *mut wlan_objmgr_pdev) {
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    if (!(tgt_dfs_is_5ghz_supported_in_pdev(pdev))) {
        return;
    }
    dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs is null\0".as_ptr()) as *const u8), ((b"utils_dfs_reset_dfs_prevchan\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    dfs_reset_dfs_prevchan(dfs);
}

// source line 1702
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_radar_enable(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return tgt_dfs_radar_enable(pdev, (0 as i32), (0 as u32), ((1 as i32)) != 0);
}

// source line 1709
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_convert_wlan_phymode_to_chwidth(mut phymode: u32) -> u32 {
    match ((phymode) as i128) {
        5 | 6 | 11 | 12 | 21 | 22 | 32 | 31 => '__kf_sw_1: {
            return (0 as u32);
        },
        7 | 8 | 9 | 10 | 13 | 14 | 15 | 16 | 24 | 25 | 26 | 33 | 34 | 35 | 36 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        17 | 18 | 27 | 28 | 37 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        19 | 29 | 39 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        20 | 30 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        40 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 1818
#[unsafe(no_mangle)]
pub unsafe extern "C" fn utils_dfs_stop_punc_sm(mut pdev: *mut wlan_objmgr_pdev) {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return;
    }
    if (*(dfs)).dfs_use_puncture {
        dfs_punc_sm_stop_all(dfs);
    }
    return;
}

