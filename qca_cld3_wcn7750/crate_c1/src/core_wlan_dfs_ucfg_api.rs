// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dfs_ucfg_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/src/wlan_dfs_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_dfs_is_ap_cac_timer_running: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_dfs_is_ap_cac_timer_running ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_dfs_getnol: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_dfs_getnol ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_dfs_override_cac_timeout: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_dfs_override_cac_timeout ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_dfs_get_override_cac_timeout: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_dfs_get_override_cac_timeout ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_dfs_get_override_precac_timeout: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_dfs_get_override_precac_timeout ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_dfs_override_precac_timeout: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_dfs_override_precac_timeout ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_dfs_set_precac_enable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_dfs_set_precac_enable ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_dfs_get_agile_precac_enable: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_dfs_get_agile_precac_enable ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_dfs_set_nol_subchannel_marking: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_dfs_set_nol_subchannel_marking ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_dfs_get_nol_subchannel_marking: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_dfs_get_nol_subchannel_marking ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_dfs_update_config: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_dfs_update_config ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_dfs_reinit_timers: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_dfs_reinit_timers ; .previous");

// source line 34
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dfs_is_ap_cac_timer_running(mut pdev: *mut wlan_objmgr_pdev, mut is_ap_cac_timer_running: *mut i32) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(is_ap_cac_timer_running)) = dfs_is_ap_cac_timer_running(dfs);
    return (0 as u32);
}

// source line 49
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dfs_getnol(mut pdev: *mut wlan_objmgr_pdev, mut dfs_nolinfo: *mut core::ffi::c_void) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    dfs_getnol(dfs, dfs_nolinfo);
    return (0 as u32);
}

// source line 64
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dfs_override_cac_timeout(mut pdev: *mut wlan_objmgr_pdev, mut cac_timeout: i32, mut status: *mut i32) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(status)) = dfs_override_cac_timeout(dfs, cac_timeout);
    return (0 as u32);
}

// source line 80
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dfs_get_override_cac_timeout(mut pdev: *mut wlan_objmgr_pdev, mut cac_timeout: *mut i32, mut status: *mut i32) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(status)) = dfs_get_override_cac_timeout(dfs, cac_timeout);
    return (0 as u32);
}

// source line 96
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dfs_get_override_precac_timeout(mut pdev: *mut wlan_objmgr_pdev, mut precac_timeout: *mut i32) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    dfs_get_override_precac_timeout(dfs, precac_timeout);
    return (0 as u32);
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dfs_override_precac_timeout(mut pdev: *mut wlan_objmgr_pdev, mut precac_timeout: i32) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    dfs_override_precac_timeout(dfs, precac_timeout);
    return (0 as u32);
}

// source line 126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dfs_set_precac_enable(mut pdev: *mut wlan_objmgr_pdev, mut precac_en: bool) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: null dfs\0".as_ptr()) as *const u8), ((b"ucfg_dfs_set_precac_enable\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    dfs_set_precac_enable(dfs, precac_en);
    return (0 as u32);
}

// source line 143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dfs_get_agile_precac_enable(mut pdev: *mut wlan_objmgr_pdev, mut buff: *mut bool) -> u32 {
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    if (((!(!(pdev).is_null()))) || ((!(!(buff).is_null())))) {
        return (((16 as i32)) as u32);
    }
    if (!(tgt_dfs_is_5ghz_supported_in_pdev(pdev))) {
        (*(buff)) = ((0 as i32)) != 0;
        return (0 as u32);
    }
    dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: null dfs\0".as_ptr()) as *const u8), ((b"ucfg_dfs_get_agile_precac_enable\0".as_ptr()) as *const u8));
            }
        }
        (*(buff)) = ((0 as i32)) != 0;
        return (0 as u32);
    }
    (*(buff)) = dfs_is_agile_precac_enabled(dfs);
    return (0 as u32);
}

// source line 171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dfs_set_nol_subchannel_marking(mut pdev: *mut wlan_objmgr_pdev, mut nol_subchannel_marking: bool) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    dfs_set_nol_subchannel_marking(dfs, nol_subchannel_marking);
    return (0 as u32);
}

// source line 186
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dfs_get_nol_subchannel_marking(mut pdev: *mut wlan_objmgr_pdev, mut nol_subchannel_marking: *mut bool) -> u32 {
    let mut dfs: *mut wlan_dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        return (((16 as i32)) as u32);
    }
    dfs_get_nol_subchannel_marking(dfs, nol_subchannel_marking);
    return (0 as u32);
}

// source line 259
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dfs_update_config(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut dfs_user_config) -> u32 {
    let mut soc_obj: *mut dfs_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_soc_priv_obj);
    if (((!(!(psoc).is_null()))) || ((!(!(req).is_null())))) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: psoc: 0x%pK, req: 0x%pK\0".as_ptr()) as *const u8), ((b"ucfg_dfs_update_config\0".as_ptr()) as *const u8), psoc, req);
            }
        }
        return (((16 as i32)) as u32);
    }
    soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((16 as i32)) as u32))) as *mut dfs_soc_priv_obj);
    if (!(!(soc_obj).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Failed to get dfs psoc component\0".as_ptr()) as *const u8), ((b"ucfg_dfs_update_config\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    (*(soc_obj)).dfs_is_phyerr_filter_offload = (*(req)).dfs_is_phyerr_filter_offload;
    return (0 as u32);
}

// source line 389
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dfs_reinit_timers(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    if (!(tgt_dfs_is_5ghz_supported_in_pdev(pdev))) {
        return (0 as u32);
    }
    dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs is NULL\0".as_ptr()) as *const u8), ((b"ucfg_dfs_reinit_timers\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    dfs_reinit_timers(dfs);
    return (0 as u32);
}

