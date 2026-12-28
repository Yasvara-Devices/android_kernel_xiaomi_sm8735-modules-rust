// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cfr_tgt_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cfr/dispatcher/src/wlan_cfr_tgt_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_cfr_info_send(mut pdev: *mut wlan_objmgr_pdev, mut head: *mut core::ffi::c_void, mut hlen: u64, mut data: *mut core::ffi::c_void, mut dlen: u64, mut tail: *mut core::ffi::c_void, mut tlen: u64) -> u32 {
    let mut pa: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut status: u32 = 0 as u32;
    let mut total_len: u32 = 0 as u32;
    let mut nl_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    pa = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if ((pa) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev_cfr is NULL\n\0".as_ptr()) as *const u8), ((b"tgt_cfr_info_send\0".as_ptr()) as *const u8));
        return ((((1 as i32)).wrapping_neg()) as u32);
    }
    if (((*(pa)).nl_cb).cfr_nl_cb).is_some() {
        total_len = ((((((hlen).wrapping_add(dlen))).wrapping_add(tlen))) as u32);
        nl_data = ((__qdf_mem_malloc(((total_len) as u64), ((b"tgt_cfr_info_send\0".as_ptr()) as *const u8), (((49 as i32)) as u32))) as *mut u8);
        if (!(!(nl_data).is_null())) {
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to alloc memory, len %d, vdev_id %d\0".as_ptr()) as *const u8), ((b"tgt_cfr_info_send\0".as_ptr()) as *const u8), total_len, ((((*(pa)).nl_cb).vdev_id) as i32));
            return (((16 as i32)) as u32);
        }
        if (hlen) != 0 {
            qdf_mem_copy(((nl_data) as *mut core::ffi::c_void), ((head) as *const core::ffi::c_void), ((hlen) as u32));
        }
        if (dlen) != 0 {
            qdf_mem_copy((((nl_data).wrapping_offset((hlen) as isize)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), ((dlen) as u32));
        }
        if (tlen) != 0 {
            qdf_mem_copy(((((nl_data).wrapping_offset((hlen) as isize)).wrapping_offset((dlen) as isize)) as *mut core::ffi::c_void), ((tail) as *const core::ffi::c_void), ((tlen) as u32));
        }
        ((((*(pa)).nl_cb).cfr_nl_cb).unwrap_unchecked())(((*(pa)).nl_cb).vdev_id, ((*(pa)).nl_cb).pid, ((nl_data) as *const core::ffi::c_void), total_len);
        __qdf_mem_free(((nl_data) as *mut core::ffi::c_void));
        return (0 as u32);
    }
    if !(head).is_null() {
        status = cfr_streamfs_write(pa, ((head) as *const core::ffi::c_void), hlen);
    }
    if !(data).is_null() {
        status = cfr_streamfs_write(pa, ((data) as *const core::ffi::c_void), dlen);
    }
    if !(tail).is_null() {
        status = cfr_streamfs_write(pa, ((tail) as *const core::ffi::c_void), tlen);
    }
    status = cfr_streamfs_flush(pa);
    return status;
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_cfr_support_set(mut psoc: *mut wlan_objmgr_psoc, mut value: u32) {
    let mut cfr_sc: *mut psoc_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_cfr);
    if ((psoc) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc))) {
        return;
    }
    cfr_sc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((30 as i32)) as u32))) as *mut psoc_cfr);
    if ((cfr_sc) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_cfr))) {
        return;
    }
    (*(cfr_sc)).is_cfr_capable = (((!((!((value) != 0))))) as u8);
    __qdf_trace_noop((((106 as i32)) as u32), ((b"CFR: FW support advert=%d\0".as_ptr()) as *const u8), (((*(cfr_sc)).is_cfr_capable) as i32));
}

// source line 105
#[inline(always)]
unsafe extern "C" fn wlan_psoc_get_cfr_txops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_cfr_tx_ops {
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_psoc_get_cfr_txops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cfr_tx_ops);
    }
    return (((&raw mut (*(tx_ops)).cfr_tx_ops)) as *mut wlan_lmac_if_cfr_tx_ops);
}

// source line 117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_cfr_get_target_type(mut psoc: *mut wlan_objmgr_psoc) -> i32 {
    let mut target_type: u32 = (0 as u32);
    let mut target_type_tx_ops: *mut wlan_lmac_if_target_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_target_tx_ops);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"tgt_cfr_get_target_type\0".as_ptr()) as *const u8));
        return ((target_type) as i32);
    }
    target_type_tx_ops = (((&raw mut (*(tx_ops)).target_tx_ops)) as *mut wlan_lmac_if_target_tx_ops);
    if ((*(target_type_tx_ops)).tgt_get_tgt_type).is_some() {
        target_type = (((*(target_type_tx_ops)).tgt_get_tgt_type).unwrap_unchecked())(psoc);
    }
    return ((target_type) as i32);
}

// source line 136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_cfr_validate_period(mut psoc: *mut wlan_objmgr_psoc, mut period: u32) -> i32 {
    let mut target_type: u32 = ((tgt_cfr_get_target_type(psoc)) as u32);
    let mut status: i32 = (0 as i32);
    if ((target_type) == ((0 as u32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfr period validation fail due to invalid target type\0".as_ptr()) as *const u8), ((b"tgt_cfr_validate_period\0".as_ptr()) as *const u8));
        return status;
    }
    if ((period) > ((((600000 as i32)) as u32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid period value: %d\n\0".as_ptr()) as *const u8), ((b"tgt_cfr_validate_period\0".as_ptr()) as *const u8), period);
        return status;
    }
    if ((((((((((((((target_type) == ((((26 as i32)) as u32)))) || (((target_type) == ((((25 as i32)) as u32)))))) || (((target_type) == ((((24 as i32)) as u32)))))) || (((target_type) == ((((29 as i32)) as u32)))))) || (((target_type) == ((((35 as i32)) as u32)))))) || (((target_type) == ((((32 as i32)) as u32)))))) || (((target_type) == ((((39 as i32)) as u32))))) {
        status = (1 as i32);
    } else {
        if (!(({ let __a: u32 = period; let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
            status = (1 as i32);
        } else {
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid period value. Value must be mod of %d\0".as_ptr()) as *const u8), ((b"tgt_cfr_validate_period\0".as_ptr()) as *const u8), (10 as i32));
        }
    }
    return status;
}

// source line 172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_cfr_init_pdev(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut cfr_tx_ops: *mut wlan_lmac_if_cfr_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cfr_tx_ops);
    let mut status: u32 = (0 as u32);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    cfr_tx_ops = wlan_psoc_get_cfr_txops(psoc);
    if ((*(cfr_tx_ops)).cfr_init_pdev).is_some() {
        status = (((*(cfr_tx_ops)).cfr_init_pdev).unwrap_unchecked())(psoc, pdev);
    }
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error occurred with exit code %d\n\0".as_ptr()) as *const u8), ((b"tgt_cfr_init_pdev\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_cfr_deinit_pdev(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut cfr_tx_ops: *mut wlan_lmac_if_cfr_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cfr_tx_ops);
    let mut status: u32 = (0 as u32);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    cfr_tx_ops = wlan_psoc_get_cfr_txops(psoc);
    if ((*(cfr_tx_ops)).cfr_deinit_pdev).is_some() {
        status = (((*(cfr_tx_ops)).cfr_deinit_pdev).unwrap_unchecked())(psoc, pdev);
    }
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error occurred with exit code %d\n\0".as_ptr()) as *const u8), ((b"tgt_cfr_deinit_pdev\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_cfr_start_capture(mut pdev: *mut wlan_objmgr_pdev, mut peer: *mut wlan_objmgr_peer, mut cfr_params: *mut cfr_capture_params) -> i32 {
    let mut cfr_tx_ops: *mut wlan_lmac_if_cfr_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cfr_tx_ops);
    let mut status: i32 = (0 as i32);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    cfr_tx_ops = wlan_psoc_get_cfr_txops(psoc);
    if ((*(cfr_tx_ops)).cfr_start_capture).is_some() {
        status = (((*(cfr_tx_ops)).cfr_start_capture).unwrap_unchecked())(pdev, peer, cfr_params);
    }
    if ((status) != ((0 as i32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error occurred with exit code %d\n\0".as_ptr()) as *const u8), ((b"tgt_cfr_start_capture\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_cfr_stop_capture(mut pdev: *mut wlan_objmgr_pdev, mut peer: *mut wlan_objmgr_peer) -> i32 {
    let mut cfr_tx_ops: *mut wlan_lmac_if_cfr_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cfr_tx_ops);
    let mut status: i32 = (0 as i32);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    cfr_tx_ops = wlan_psoc_get_cfr_txops(psoc);
    if ((*(cfr_tx_ops)).cfr_stop_capture).is_some() {
        status = (((*(cfr_tx_ops)).cfr_stop_capture).unwrap_unchecked())(pdev, peer);
    }
    if ((status) != ((0 as i32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error occurred with exit code %d\n\0".as_ptr()) as *const u8), ((b"tgt_cfr_stop_capture\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 244
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_cfr_enable_cfr_timer(mut pdev: *mut wlan_objmgr_pdev, mut cfr_timer: u32) -> i32 {
    let mut status: i32 = (0 as i32);
    let mut cfr_tx_ops: *mut wlan_lmac_if_cfr_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cfr_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    cfr_tx_ops = wlan_psoc_get_cfr_txops(psoc);
    if ((*(cfr_tx_ops)).cfr_enable_cfr_timer).is_some() {
        status = (((*(cfr_tx_ops)).cfr_enable_cfr_timer).unwrap_unchecked())(pdev, cfr_timer);
    }
    if ((status) != ((0 as i32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error occurred with exit code %d\n\0".as_ptr()) as *const u8), ((b"tgt_cfr_enable_cfr_timer\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 263
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_cfr_config_rcc(mut pdev: *mut wlan_objmgr_pdev, mut rcc_param: *mut cfr_rcc_param) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut cfr_tx_ops: *mut wlan_lmac_if_cfr_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cfr_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    cfr_tx_ops = wlan_psoc_get_cfr_txops(psoc);
    if ((*(cfr_tx_ops)).cfr_config_rcc).is_some() {
        status = (((*(cfr_tx_ops)).cfr_config_rcc).unwrap_unchecked())(pdev, rcc_param);
    }
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error occurred with exit code %d\n\0".as_ptr()) as *const u8), ((b"tgt_cfr_config_rcc\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_cfr_start_lut_age_timer(mut pdev: *mut wlan_objmgr_pdev) {
    let mut cfr_tx_ops: *mut wlan_lmac_if_cfr_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cfr_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PSOC: Flush LUT Timer cannot be started\n\0".as_ptr()) as *const u8), ((b"tgt_cfr_start_lut_age_timer\0".as_ptr()) as *const u8));
        return;
    }
    cfr_tx_ops = wlan_psoc_get_cfr_txops(psoc);
    if ((*(cfr_tx_ops)).cfr_start_lut_timer).is_some() {
        (((*(cfr_tx_ops)).cfr_start_lut_timer).unwrap_unchecked())(pdev);
    }
}

// source line 297
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_cfr_stop_lut_age_timer(mut pdev: *mut wlan_objmgr_pdev) {
    let mut cfr_tx_ops: *mut wlan_lmac_if_cfr_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cfr_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PSOC: Flush LUT Timer cannot be stopped\n\0".as_ptr()) as *const u8), ((b"tgt_cfr_stop_lut_age_timer\0".as_ptr()) as *const u8));
        return;
    }
    cfr_tx_ops = wlan_psoc_get_cfr_txops(psoc);
    if ((*(cfr_tx_ops)).cfr_stop_lut_timer).is_some() {
        (((*(cfr_tx_ops)).cfr_stop_lut_timer).unwrap_unchecked())(pdev);
    }
}

// source line 313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_cfr_default_ta_ra_cfg(mut pdev: *mut wlan_objmgr_pdev, mut rcc_param: *mut cfr_rcc_param, mut allvalid: bool, mut reset_cfg: u16) {
    let mut cfr_tx_ops: *mut wlan_lmac_if_cfr_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cfr_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    cfr_tx_ops = wlan_psoc_get_cfr_txops(psoc);
    if ((*(cfr_tx_ops)).cfr_default_ta_ra_cfg).is_some() {
        (((*(cfr_tx_ops)).cfr_default_ta_ra_cfg).unwrap_unchecked())(rcc_param, allvalid, reset_cfg);
    }
}

// source line 327
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_cfr_dump_lut_enh(mut pdev: *mut wlan_objmgr_pdev) {
    let mut cfr_tx_ops: *mut wlan_lmac_if_cfr_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cfr_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    cfr_tx_ops = wlan_psoc_get_cfr_txops(psoc);
    if ((*(cfr_tx_ops)).cfr_dump_lut_enh).is_some() {
        (((*(cfr_tx_ops)).cfr_dump_lut_enh).unwrap_unchecked())(pdev);
    }
}

// source line 338
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_cfr_rx_tlv_process(mut pdev: *mut wlan_objmgr_pdev, mut nbuf: *mut core::ffi::c_void) {
    let mut cfr_tx_ops: *mut wlan_lmac_if_cfr_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cfr_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    cfr_tx_ops = wlan_psoc_get_cfr_txops(psoc);
    if ((*(cfr_tx_ops)).cfr_rx_tlv_process).is_some() {
        (((*(cfr_tx_ops)).cfr_rx_tlv_process).unwrap_unchecked())(pdev, nbuf);
    }
}

// source line 349
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_cfr_update_global_cfg(mut pdev: *mut wlan_objmgr_pdev) {
    let mut cfr_tx_ops: *mut wlan_lmac_if_cfr_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cfr_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PSOC:Cannot update global config.\n\0".as_ptr()) as *const u8), ((b"tgt_cfr_update_global_cfg\0".as_ptr()) as *const u8));
        return;
    }
    cfr_tx_ops = wlan_psoc_get_cfr_txops(psoc);
    if ((*(cfr_tx_ops)).cfr_update_global_cfg).is_some() {
        (((*(cfr_tx_ops)).cfr_update_global_cfg).unwrap_unchecked())(pdev);
    }
}

// source line 365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_cfr_subscribe_ppdu_desc(mut pdev: *mut wlan_objmgr_pdev, mut is_subscribe: bool) -> u32 {
    let mut cfr_tx_ops: *mut wlan_lmac_if_cfr_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cfr_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc\n\0".as_ptr()) as *const u8), ((b"tgt_cfr_subscribe_ppdu_desc\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    cfr_tx_ops = wlan_psoc_get_cfr_txops(psoc);
    if ((*(cfr_tx_ops)).cfr_subscribe_ppdu_desc).is_some() {
        return (((*(cfr_tx_ops)).cfr_subscribe_ppdu_desc).unwrap_unchecked())(pdev, is_subscribe);
    }
    return (0 as u32);
}

// source line 386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_cfr_capture_count_support_set(mut psoc: *mut wlan_objmgr_psoc, mut value: u32) -> u32 {
    let mut cfr_sc: *mut psoc_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_cfr);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CFR: NULL PSOC!!\0".as_ptr()) as *const u8), ((b"tgt_cfr_capture_count_support_set\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    cfr_sc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((30 as i32)) as u32))) as *mut psoc_cfr);
    if (!(!(cfr_sc).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get CFR component priv obj!!\0".as_ptr()) as *const u8), ((b"tgt_cfr_capture_count_support_set\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(cfr_sc)).is_cap_interval_mode_sel_support = (((!((!((value) != 0))))) as u8);
    __qdf_trace_noop((((106 as i32)) as u32), ((b"CFR: cap_interval_mode_sel_support is %s\n\0".as_ptr()) as *const u8), (if ((((*(cfr_sc)).is_cap_interval_mode_sel_support) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
    return (0 as u32);
}

// source line 414
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_cfr_mo_marking_support_set(mut psoc: *mut wlan_objmgr_psoc, mut value: u32) -> u32 {
    let mut cfr_sc: *mut psoc_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_cfr);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CFR: NULL PSOC!!\0".as_ptr()) as *const u8), ((b"tgt_cfr_mo_marking_support_set\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    cfr_sc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((30 as i32)) as u32))) as *mut psoc_cfr);
    if (!(!(cfr_sc).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get CFR component priv obj!!\0".as_ptr()) as *const u8), ((b"tgt_cfr_mo_marking_support_set\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(cfr_sc)).is_mo_marking_support = (((!((!((value) != 0))))) as u8);
    __qdf_trace_noop((((106 as i32)) as u32), ((b"CFR: mo_marking_support is %s\n\0".as_ptr()) as *const u8), (if ((((*(cfr_sc)).is_mo_marking_support) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
    return (0 as u32);
}

// source line 438
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_cfr_aoa_for_rcc_support_set(mut psoc: *mut wlan_objmgr_psoc, mut value: u32) -> u32 {
    let mut cfr_sc: *mut psoc_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_cfr);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CFR: NULL PSOC!!\0".as_ptr()) as *const u8), ((b"tgt_cfr_aoa_for_rcc_support_set\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    cfr_sc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((30 as i32)) as u32))) as *mut psoc_cfr);
    if (!(!(cfr_sc).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get CFR component priv obj!!\0".as_ptr()) as *const u8), ((b"tgt_cfr_aoa_for_rcc_support_set\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(cfr_sc)).is_aoa_for_rcc_support = (((!((!((value) != 0))))) as u8);
    __qdf_trace_noop((((106 as i32)) as u32), ((b"CFR: aoa_for_rcc_support is %s\n\0".as_ptr()) as *const u8), (if ((((*(cfr_sc)).is_aoa_for_rcc_support) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
    return (0 as u32);
}

