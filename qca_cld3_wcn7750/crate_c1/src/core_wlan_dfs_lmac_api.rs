// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dfs_lmac_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/src/wlan_dfs_lmac_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_get_caps(mut pdev: *mut wlan_objmgr_pdev, mut dfs_caps: *mut wlan_dfs_caps) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dfs_tx_ops: *mut wlan_lmac_if_dfs_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dfs_tx_ops);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: tx_ops is null\0".as_ptr()) as *const u8), ((b"lmac_get_caps\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    dfs_tx_ops = (((&raw mut (*(tx_ops)).dfs_tx_ops)) as *mut wlan_lmac_if_dfs_tx_ops);
    if ((*(dfs_tx_ops)).dfs_get_caps).is_some() {
        (((*(dfs_tx_ops)).dfs_get_caps).unwrap_unchecked())(pdev, dfs_caps);
    }
}

// source line 49
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_get_tsf64(mut pdev: *mut wlan_objmgr_pdev) -> u64 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dfs_tx_ops: *mut wlan_lmac_if_dfs_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dfs_tx_ops);
    let mut tsf64: u64 = (0 as u64);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: tx_ops is null\0".as_ptr()) as *const u8), ((b"lmac_get_tsf64\0".as_ptr()) as *const u8));
            }
        }
        return tsf64;
    }
    dfs_tx_ops = (((&raw mut (*(tx_ops)).dfs_tx_ops)) as *mut wlan_lmac_if_dfs_tx_ops);
    if ((*(dfs_tx_ops)).dfs_gettsf64).is_some() {
        (((*(dfs_tx_ops)).dfs_gettsf64).unwrap_unchecked())(pdev, (((&raw mut (tsf64))) as *mut u64));
    }
    return tsf64;
}

// source line 71
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_dfs_disable(mut pdev: *mut wlan_objmgr_pdev, mut no_cac: i32) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dfs_tx_ops: *mut wlan_lmac_if_dfs_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dfs_tx_ops);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: tx_ops is null\0".as_ptr()) as *const u8), ((b"lmac_dfs_disable\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    dfs_tx_ops = (((&raw mut (*(tx_ops)).dfs_tx_ops)) as *mut wlan_lmac_if_dfs_tx_ops);
    if ((*(dfs_tx_ops)).dfs_disable).is_some() {
        (((*(dfs_tx_ops)).dfs_disable).unwrap_unchecked())(pdev, no_cac);
    }
}

// source line 90
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_dfs_enable(mut pdev: *mut wlan_objmgr_pdev, mut is_fastclk: *mut i32, mut param: *mut wlan_dfs_phyerr_param, mut dfsdomain: i32) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dfs_tx_ops: *mut wlan_lmac_if_dfs_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dfs_tx_ops);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: tx_ops is null\0".as_ptr()) as *const u8), ((b"lmac_dfs_enable\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    dfs_tx_ops = (((&raw mut (*(tx_ops)).dfs_tx_ops)) as *mut wlan_lmac_if_dfs_tx_ops);
    if ((*(dfs_tx_ops)).dfs_enable).is_some() {
        (((*(dfs_tx_ops)).dfs_enable).unwrap_unchecked())(pdev, is_fastclk, param, ((dfsdomain) as u32));
    }
}

// source line 115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_dfs_get_thresholds(mut pdev: *mut wlan_objmgr_pdev, mut param: *mut wlan_dfs_phyerr_param) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dfs_tx_ops: *mut wlan_lmac_if_dfs_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dfs_tx_ops);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: tx_ops is null\0".as_ptr()) as *const u8), ((b"lmac_dfs_get_thresholds\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    dfs_tx_ops = (((&raw mut (*(tx_ops)).dfs_tx_ops)) as *mut wlan_lmac_if_dfs_tx_ops);
    if ((*(dfs_tx_ops)).dfs_get_thresholds).is_some() {
        (((*(dfs_tx_ops)).dfs_get_thresholds).unwrap_unchecked())(pdev, param);
    }
}

// source line 135
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_get_ah_devid(mut pdev: *mut wlan_objmgr_pdev) -> u16 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dfs_tx_ops: *mut wlan_lmac_if_dfs_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dfs_tx_ops);
    let mut devid: u16 = (0 as u16);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: tx_ops is null\0".as_ptr()) as *const u8), ((b"lmac_get_ah_devid\0".as_ptr()) as *const u8));
            }
        }
        return devid;
    }
    dfs_tx_ops = (((&raw mut (*(tx_ops)).dfs_tx_ops)) as *mut wlan_lmac_if_dfs_tx_ops);
    if ((*(dfs_tx_ops)).dfs_get_ah_devid).is_some() {
        (((*(dfs_tx_ops)).dfs_get_ah_devid).unwrap_unchecked())(pdev, (((&raw mut (devid))) as *mut u16));
    }
    return devid;
}

// source line 157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_get_ext_busy(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dfs_tx_ops: *mut wlan_lmac_if_dfs_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dfs_tx_ops);
    let mut ext_chan_busy: u32 = (0 as u32);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: tx_ops is null\0".as_ptr()) as *const u8), ((b"lmac_get_ext_busy\0".as_ptr()) as *const u8));
            }
        }
        return ext_chan_busy;
    }
    dfs_tx_ops = (((&raw mut (*(tx_ops)).dfs_tx_ops)) as *mut wlan_lmac_if_dfs_tx_ops);
    if ((*(dfs_tx_ops)).dfs_get_ext_busy).is_some() {
        (((*(dfs_tx_ops)).dfs_get_ext_busy).unwrap_unchecked())(pdev, (((((&raw mut (ext_chan_busy))) as *mut u32)) as *mut i32));
    }
    return ext_chan_busy;
}

// source line 179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_set_use_cac_prssi(mut pdev: *mut wlan_objmgr_pdev) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dfs_tx_ops: *mut wlan_lmac_if_dfs_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dfs_tx_ops);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: tx_ops is null\0".as_ptr()) as *const u8), ((b"lmac_set_use_cac_prssi\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    dfs_tx_ops = (((&raw mut (*(tx_ops)).dfs_tx_ops)) as *mut wlan_lmac_if_dfs_tx_ops);
    if ((*(dfs_tx_ops)).dfs_set_use_cac_prssi).is_some() {
        (((*(dfs_tx_ops)).dfs_set_use_cac_prssi).unwrap_unchecked())(pdev);
    }
}

// source line 198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_get_target_type(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dfs_tx_ops: *mut wlan_lmac_if_dfs_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dfs_tx_ops);
    let mut target_type: u32 = (0 as u32);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: tx_ops is null\0".as_ptr()) as *const u8), ((b"lmac_get_target_type\0".as_ptr()) as *const u8));
            }
        }
        return target_type;
    }
    dfs_tx_ops = (((&raw mut (*(tx_ops)).dfs_tx_ops)) as *mut wlan_lmac_if_dfs_tx_ops);
    if ((*(dfs_tx_ops)).dfs_get_target_type).is_some() {
        (((*(dfs_tx_ops)).dfs_get_target_type).unwrap_unchecked())(pdev, (((&raw mut (target_type))) as *mut u32));
    }
    return target_type;
}

// source line 220
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lmac_get_phymode_info(mut pdev: *mut wlan_objmgr_pdev, mut chan_mode: u32) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dfs_tx_ops: *mut wlan_lmac_if_dfs_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dfs_tx_ops);
    let mut mode_info: u32 = (0 as u32);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: tx_ops is null\0".as_ptr()) as *const u8), ((b"lmac_get_phymode_info\0".as_ptr()) as *const u8));
            }
        }
        return mode_info;
    }
    dfs_tx_ops = (((&raw mut (*(tx_ops)).dfs_tx_ops)) as *mut wlan_lmac_if_dfs_tx_ops);
    if ((*(dfs_tx_ops)).dfs_get_phymode_info).is_some() {
        (((*(dfs_tx_ops)).dfs_get_phymode_info).unwrap_unchecked())(pdev, chan_mode, (((&raw mut (mode_info))) as *mut u32), ((0 as i32)) != 0);
    }
    return mode_info;
}

