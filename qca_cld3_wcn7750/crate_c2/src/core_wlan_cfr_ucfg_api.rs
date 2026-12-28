// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cfr_ucfg_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cfr/dispatcher/src/wlan_cfr_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_cfr_set_timer: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_cfr_set_timer ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_cfr_get_timer: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_cfr_get_timer ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ucfg_cfr_get_capture_status: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ucfg_cfr_get_capture_status ; .previous");

// source line 32
unsafe extern "C" fn cfr_is_filter_enabled(mut rcc_param: *mut cfr_rcc_param) -> bool {
    if (((((((((((((cfr_rcc_param::__bf_get_m_directed_ftm(((rcc_param) as *const cfr_rcc_param))) as i32)) != 0) || ((((cfr_rcc_param::__bf_get_m_all_ftm_ack(((rcc_param) as *const cfr_rcc_param))) as i32)) != 0))) || ((((cfr_rcc_param::__bf_get_m_ndpa_ndp_directed(((rcc_param) as *const cfr_rcc_param))) as i32)) != 0))) || ((((cfr_rcc_param::__bf_get_m_ndpa_ndp_all(((rcc_param) as *const cfr_rcc_param))) as i32)) != 0))) || ((((cfr_rcc_param::__bf_get_m_ta_ra_filter(((rcc_param) as *const cfr_rcc_param))) as i32)) != 0))) || ((((cfr_rcc_param::__bf_get_m_all_packet(((rcc_param) as *const cfr_rcc_param))) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 45
unsafe extern "C" fn cfr_is_rcc_enabled(mut pa: *mut pdev_cfr) -> bool {
    if ((((((*(pa)).is_cfr_rcc_capable) as i32)) != 0) && ((((cfr_is_filter_enabled((((&raw mut (*(pa)).rcc_param)) as *mut cfr_rcc_param))) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_start_capture(mut pdev: *mut wlan_objmgr_pdev, mut peer: *mut wlan_objmgr_peer, mut params: *mut cfr_capture_params) -> i32 {
    let mut status: i32 = 0 as i32;
    let mut pa: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut pe: *mut peer_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cfr);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    pa = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr)) == (pa)) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV cfr object is NULL!\0".as_ptr()) as *const u8), ((b"ucfg_cfr_start_capture\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(pa)).is_cfr_capable) != 0)) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfr is not supported on this chip\0".as_ptr()) as *const u8), ((b"ucfg_cfr_start_capture\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    pe = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((30 as i32)) as u32))) as *mut peer_cfr);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cfr)) == (pe)) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PEER cfr object is NULL!\0".as_ptr()) as *const u8), ((b"ucfg_cfr_start_capture\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null!\0".as_ptr()) as *const u8), ((b"ucfg_cfr_start_capture\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((tgt_cfr_validate_period(psoc, (*(params)).period)) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(((*(params)).period) != 0))) && (((((*(pa)).cfr_timer_enable) as i32)) != 0)) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Single shot capture is not allowed during periodic capture\0".as_ptr()) as *const u8), ((b"ucfg_cfr_start_capture\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*(params)).period) != 0) && ((!(((*(pa)).cfr_timer_enable) != 0)))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Global periodic timer is not enabled, configure global cfr timer\0".as_ptr()) as *const u8), ((b"ucfg_cfr_start_capture\0".as_ptr()) as *const u8));
    }
    if ((*(params)).period) != 0 {
        if (((((*(pa)).cfr_current_sta_count) as i32)) == ((((*(pa)).cfr_max_sta_count) as i32))) {
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: max periodic cfr clients reached\0".as_ptr()) as *const u8), ((b"ucfg_cfr_start_capture\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (!(((*(pe)).request) != 0)) {
            { let __lp = ((&raw mut (*(pa)).cfr_current_sta_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    }
    if cfr_is_rcc_enabled(pa) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: This is not allowed since RCC is enabled\0".as_ptr()) as *const u8), ((b"ucfg_cfr_start_capture\0".as_ptr()) as *const u8));
        (*(pa)).cfr_timer_enable = (0 as u8);
        return ((22 as i32)).wrapping_neg();
    }
    status = tgt_cfr_start_capture(pdev, peer, params);
    if ((status) == ((0 as i32))) {
        (*(pe)).bandwidth = (*(params)).bandwidth;
        (*(pe)).period = (*(params)).period;
        (*(pe)).capture_method = (*(params)).method;
        (*(pe)).request = (((1 as i32)) as u8);
    } else {
        { let __lp = ((&raw mut (*(pa)).cfr_current_sta_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    return status;
}

// source line 132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_start_capture_probe_req(mut pdev: *mut wlan_objmgr_pdev, mut unassoc_mac: *mut qdf_mac_addr, mut params: *mut cfr_capture_params) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut idx_to_insert: i32 = ((1 as i32)).wrapping_neg();
    let mut pa: *mut pdev_cfr = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if (!(!(pa).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pdev cfr object is null!\0".as_ptr()) as *const u8), ((b"ucfg_cfr_start_capture_probe_req\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(pa)).is_cfr_capable) != 0)) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CFR is not supported on this chip\0".as_ptr()) as *const u8), ((b"ucfg_cfr_start_capture_probe_req\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(pa)).cfr_current_sta_count) as i32)) == ((((*(pa)).cfr_max_sta_count) as i32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: max cfr client reached\0".as_ptr()) as *const u8), ((b"ucfg_cfr_start_capture_probe_req\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((10 as i32)))) { break '__kf_loop_1; }
            if ((idx_to_insert) < ((0 as i32))) {
                if ((((((*((((&raw mut (*(pa)).unassoc_pool)) as *mut unassoc_pool_entry)).wrapping_offset((idx) as isize))).is_valid) as i32)) != ((1 as i32))) {
                    idx_to_insert = idx;
                }
            }
            if ((qdf_mem_cmp((((((&raw mut ((*((((&raw mut (*(pa)).unassoc_pool)) as *mut unassoc_pool_entry)).wrapping_offset((idx) as isize))).mac)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), ((unassoc_mac) as *const core::ffi::c_void), (6u64))) == ((0 as i32))) {
                qdf_trace_msg((((106 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Node already present. Updating params\0".as_ptr()) as *const u8), ((b"ucfg_cfr_start_capture_probe_req\0".as_ptr()) as *const u8));
                qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(pa)).unassoc_pool)) as *mut unassoc_pool_entry)).wrapping_offset((idx) as isize))).cfr_params)) as *mut cfr_capture_params)) as *mut core::ffi::c_void), ((params) as *const core::ffi::c_void), (((12u64)) as u32));
                ((*((((&raw mut (*(pa)).unassoc_pool)) as *mut unassoc_pool_entry)).wrapping_offset((idx) as isize))).is_valid = ((1 as i32)) != 0;
                return (0 as i32);
            }
        }
    }
    if ((idx_to_insert) < ((0 as i32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Maximum client capacity reached\0".as_ptr()) as *const u8), ((b"ucfg_cfr_start_capture_probe_req\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(pa)).unassoc_pool)) as *mut unassoc_pool_entry)).wrapping_offset((idx_to_insert) as isize))).mac)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), ((unassoc_mac) as *const core::ffi::c_void), (((6u64)) as u32));
    qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(pa)).unassoc_pool)) as *mut unassoc_pool_entry)).wrapping_offset((idx_to_insert) as isize))).cfr_params)) as *mut cfr_capture_params)) as *mut core::ffi::c_void), ((params) as *const core::ffi::c_void), (((12u64)) as u32));
    ((*((((&raw mut (*(pa)).unassoc_pool)) as *mut unassoc_pool_entry)).wrapping_offset((idx_to_insert) as isize))).is_valid = ((1 as i32)) != 0;
    { let __lp = ((&raw mut (*(pa)).cfr_current_sta_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as i32);
}

// source line 201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_stop_capture_probe_req(mut pdev: *mut wlan_objmgr_pdev, mut unassoc_mac: *mut qdf_mac_addr) -> i32 {
    let mut pa: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut idx: i32 = 0 as i32;
    pa = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if (!(!(pa).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pdev cfr object is NULL!\0".as_ptr()) as *const u8), ((b"ucfg_cfr_stop_capture_probe_req\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(pa)).is_cfr_capable) != 0)) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CFR is not supported on this chip\0".as_ptr()) as *const u8), ((b"ucfg_cfr_stop_capture_probe_req\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((10 as i32)))) { break '__kf_loop_1; }
            if ((qdf_mem_cmp((((((&raw mut ((*((((&raw mut (*(pa)).unassoc_pool)) as *mut unassoc_pool_entry)).wrapping_offset((idx) as isize))).mac)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), ((unassoc_mac) as *const core::ffi::c_void), (6u64))) == ((0 as i32))) {
                qdf_mem_zero((((((((((&raw mut (*(pa)).unassoc_pool)) as *mut unassoc_pool_entry)).wrapping_offset((idx) as isize))) as *mut unassoc_pool_entry)) as *mut core::ffi::c_void), (((24u64)) as u32));
                { let __lp = ((&raw mut (*(pa)).cfr_current_sta_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                return (0 as i32);
            }
        }
    }
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Trying to delete mac not present in pool. Ignoring request.\0".as_ptr()) as *const u8), ((b"ucfg_cfr_stop_capture_probe_req\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 237
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_set_timer(mut pdev: *mut wlan_objmgr_pdev, mut value: u32) -> i32 {
    let mut pa: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    if wlan_cfr_is_feature_disabled(pdev) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfr is disabled\0".as_ptr()) as *const u8), ((b"ucfg_cfr_set_timer\0".as_ptr()) as *const u8));
        return (11 as i32);
    }
    pa = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if ((pa) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV cfr object is NULL!\0".as_ptr()) as *const u8), ((b"ucfg_cfr_set_timer\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(pa)).is_cfr_capable) != 0)) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfr is not supported on this chip\0".as_ptr()) as *const u8), ((b"ucfg_cfr_set_timer\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return tgt_cfr_enable_cfr_timer(pdev, value);
}

// source line 261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_get_timer(mut pdev: *mut wlan_objmgr_pdev) -> i32 {
    let mut pa: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    if wlan_cfr_is_feature_disabled(pdev) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfr is disabled\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_timer\0".as_ptr()) as *const u8));
        return (11 as i32);
    }
    pa = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if ((pa) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV cfr object is NULL!\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_timer\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(pa)).is_cfr_capable) != 0)) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfr is not supported on this chip\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_timer\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (((*(pa)).cfr_timer_enable) as i32);
}

// source line 285
unsafe extern "C" fn cfr_iter_peer_handler(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut peer: *mut wlan_objmgr_peer = ((object) as *mut wlan_objmgr_peer);
    let mut pe: *mut peer_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cfr);
    let mut cfr_capt_status: *mut i32 = ((arg) as *mut i32);
    if (((*(cfr_capt_status))) == ((1 as i32))) {
        return;
    }
    if (((!(!(peer).is_null()))) || ((!(!(pdev).is_null())))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer or pdev object is NULL\0".as_ptr()) as *const u8), ((b"cfr_iter_peer_handler\0".as_ptr()) as *const u8));
        return;
    }
    if ((wlan_vdev_get_selfpeer(((*(peer)).peer_objmgr).vdev)) == (peer)) {
        return;
    }
    pe = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((30 as i32)) as u32))) as *mut peer_cfr);
    if (!(!(pe).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PEER cfr object is NULL!\0".as_ptr()) as *const u8), ((b"cfr_iter_peer_handler\0".as_ptr()) as *const u8));
        return;
    }
    if ((((*(pe)).period) != 0) && ((((((*(pe)).request) as i32)) == ((1 as i32))))) {
        (*(cfr_capt_status)) = (((*(pe)).request) as i32);
        __qdf_trace_noop((((106 as i32)) as u32), ((b"CFR capture running for peer %pM\0".as_ptr()) as *const u8), (((&raw mut (*(peer)).macaddr)) as *mut u8));
    }
}

// source line 317
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_get_capture_status(mut pdev: *mut wlan_objmgr_pdev, mut status: *mut u32) {
    (*(status)) = (0 as u32);
    wlan_objmgr_pdev_iterate_obj_list(pdev, (((3 as i32)) as u32), Some(cfr_iter_peer_handler), ((status) as *mut core::ffi::c_void), (((1 as i32)) as u8), (((48 as i32)) as u32));
}

// source line 328
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_stop_capture(mut pdev: *mut wlan_objmgr_pdev, mut peer: *mut wlan_objmgr_peer) -> i32 {
    let mut status: i32 = 0 as i32;
    let mut pe: *mut peer_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cfr);
    let mut pa: *mut pdev_cfr = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if ((pa) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV cfr object is NULL!\0".as_ptr()) as *const u8), ((b"ucfg_cfr_stop_capture\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(pa)).is_cfr_capable) != 0)) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfr is not supported on this chip\0".as_ptr()) as *const u8), ((b"ucfg_cfr_stop_capture\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    pe = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((30 as i32)) as u32))) as *mut peer_cfr);
    if ((pe) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cfr))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PEER cfr object is NULL!\0".as_ptr()) as *const u8), ((b"ucfg_cfr_stop_capture\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*(pe)).period) != 0) && (((((*(pe)).request) as i32)) != 0)) {
        status = tgt_cfr_stop_capture(pdev, peer);
    } else {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: periodic cfr not started for the client\0".as_ptr()) as *const u8), ((b"ucfg_cfr_stop_capture\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((status) == ((0 as i32))) {
        (*(pe)).request = (0 as u8);
        { let __lp = ((&raw mut (*(pa)).cfr_current_sta_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    return status;
}

// source line 367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_list_peers(mut pdev: *mut wlan_objmgr_pdev) -> i32 {
    return (0 as i32);
}

// source line 372
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_stop_indication(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null vdev\0".as_ptr()) as *const u8), ((b"ucfg_cfr_stop_indication\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return cfr_stop_indication(vdev);
}

// source line 472
unsafe extern "C" fn dev_sanity_check(mut vdev: *mut wlan_objmgr_vdev, mut ppdev: *mut *mut wlan_objmgr_pdev, mut ppcfr: *mut *mut pdev_cfr) -> u32 {
    let mut status: u32 = (0 as u32);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"dev_sanity_check\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(ppdev)) = wlan_vdev_get_pdev(vdev);
    if (!(!((*(ppdev))).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"dev_sanity_check\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = wlan_objmgr_pdev_try_get_ref((*(ppdev)), (((48 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get pdev reference\0".as_ptr()) as *const u8), ((b"dev_sanity_check\0".as_ptr()) as *const u8));
        return status;
    }
    (*(ppcfr)) = ((wlan_objmgr_pdev_get_comp_private_obj((*(ppdev)), (((30 as i32)) as u32))) as *mut pdev_cfr);
    if (!(!((*(ppcfr))).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev object for CFR is null\0".as_ptr()) as *const u8), ((b"dev_sanity_check\0".as_ptr()) as *const u8));
        wlan_objmgr_pdev_release_ref((*(ppdev)), (((48 as i32)) as u32));
        return (((29 as i32)) as u32);
    }
    if (!(((*((*(ppcfr)))).is_cfr_rcc_capable) != 0)) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfr is not supported on this chip\0".as_ptr()) as *const u8), ((b"dev_sanity_check\0".as_ptr()) as *const u8));
        wlan_objmgr_pdev_release_ref((*(ppdev)), (((48 as i32)) as u32));
        return (((11 as i32)) as u32);
    }
    return status;
}

// source line 526
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_set_reset_bitmap(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut cfr_wlanconfig_param) -> u32 {
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = (0 as u32);
    status = dev_sanity_check(vdev, (((&raw mut (pdev))) as *mut *mut wlan_objmgr_pdev), (((&raw mut (pcfr))) as *mut *mut pdev_cfr));
    if ((status) != ((0 as u32))) {
        return status;
    }
    { let __lp = ((((((&raw mut ((*(pcfr)).rcc_param).modified_in_curr_session)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old | (((cfr_wlanconfig_param::__bf_get_reset_cfg(((params) as *const cfr_wlanconfig_param))) as u64))); *__lp = __nv; __nv };
    tgt_cfr_default_ta_ra_cfg(pdev, (((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param), ((1 as i32)) != 0, ((cfr_wlanconfig_param::__bf_get_reset_cfg(((params) as *const cfr_wlanconfig_param))) as u16));
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
    return status;
}

// source line 559
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_set_en_bitmap(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut cfr_wlanconfig_param) -> u32 {
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = (0 as u32);
    status = dev_sanity_check(vdev, (((&raw mut (pdev))) as *mut *mut wlan_objmgr_pdev), (((&raw mut (pcfr))) as *mut *mut pdev_cfr));
    if ((status) != ((0 as u32))) {
        return status;
    }
    ((*(pcfr)).rcc_param).filter_group_bitmap = ((cfr_wlanconfig_param::__bf_get_en_cfg(((params) as *const cfr_wlanconfig_param))) as u16);
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
    return status;
}

// source line 583
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_set_ul_mu_user_mask(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut cfr_wlanconfig_param) -> u32 {
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = (0 as u32);
    status = dev_sanity_check(vdev, (((&raw mut (pdev))) as *mut *mut wlan_objmgr_pdev), (((&raw mut (pcfr))) as *mut *mut pdev_cfr));
    if ((status) != ((0 as u32))) {
        return status;
    }
    ((*(pcfr)).rcc_param).ul_mu_user_mask_lower = (*(params)).ul_mu_user_mask_lower;
    ((*(pcfr)).rcc_param).ul_mu_user_mask_upper = (*(params)).ul_mu_user_mask_upper;
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
    return status;
}

// source line 614
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_set_freeze_tlv_delay_cnt(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut cfr_wlanconfig_param) -> u32 {
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = (0 as u32);
    status = dev_sanity_check(vdev, (((&raw mut (pdev))) as *mut *mut wlan_objmgr_pdev), (((&raw mut (pcfr))) as *mut *mut pdev_cfr));
    if ((status) != ((0 as u32))) {
        return status;
    }
    cfr_rcc_param::__bf_set_freeze_tlv_delay_cnt_en((((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param), ((cfr_wlanconfig_param::__bf_get_freeze_tlv_delay_cnt_en(((params) as *const cfr_wlanconfig_param))) as u16));
    cfr_rcc_param::__bf_set_freeze_tlv_delay_cnt_thr((((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param), ((cfr_wlanconfig_param::__bf_get_freeze_tlv_delay_cnt_thr(((params) as *const cfr_wlanconfig_param))) as u16));
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
    return status;
}

// source line 641
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_set_tara_filterin_as_fp(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut cfr_wlanconfig_param) -> u32 {
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = (0 as u32);
    status = dev_sanity_check(vdev, (((&raw mut (pdev))) as *mut *mut wlan_objmgr_pdev), (((&raw mut (pcfr))) as *mut *mut pdev_cfr));
    if ((status) != ((0 as u32))) {
        return status;
    }
    if (!(((*(pcfr)).is_mo_marking_support) != 0)) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MO marking support not available to filter as FP/MO\0".as_ptr()) as *const u8), ((b"ucfg_cfr_set_tara_filterin_as_fp\0".as_ptr()) as *const u8));
        status = (((11 as i32)) as u32);
    } else {
        cfr_rcc_param::__bf_set_en_ta_ra_filter_in_as_fp((((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param), ((cfr_wlanconfig_param::__bf_get_en_ta_ra_filter_in_as_fp(((params) as *const cfr_wlanconfig_param))) as u8));
    }
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
    return status;
}

// source line 669
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_set_capture_count(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut cfr_wlanconfig_param) -> u32 {
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = (0 as u32);
    status = dev_sanity_check(vdev, (((&raw mut (pdev))) as *mut *mut wlan_objmgr_pdev), (((&raw mut (pcfr))) as *mut *mut pdev_cfr));
    if ((status) != ((0 as u32))) {
        return status;
    }
    if (!(((*(pcfr)).is_cap_interval_mode_sel_support) != 0)) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Capture count support not enabled\0".as_ptr()) as *const u8), ((b"ucfg_cfr_set_capture_count\0".as_ptr()) as *const u8));
        status = (((11 as i32)) as u32);
    } else {
        cfr_rcc_param::__bf_set_capture_count((((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param), cfr_wlanconfig_param::__bf_get_cap_count(((params) as *const cfr_wlanconfig_param)));
    }
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
    return status;
}

// source line 696
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_set_capture_interval_mode_sel(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut cfr_wlanconfig_param) -> u32 {
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = (0 as u32);
    status = dev_sanity_check(vdev, (((&raw mut (pdev))) as *mut *mut wlan_objmgr_pdev), (((&raw mut (pcfr))) as *mut *mut pdev_cfr));
    if ((status) != ((0 as u32))) {
        return status;
    }
    if (!(((*(pcfr)).is_cap_interval_mode_sel_support) != 0)) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Capture count support not enabled\0".as_ptr()) as *const u8), ((b"ucfg_cfr_set_capture_interval_mode_sel\0".as_ptr()) as *const u8));
        status = (((11 as i32)) as u32);
    } else {
        cfr_rcc_param::__bf_set_capture_intval_mode_sel((((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param), cfr_wlanconfig_param::__bf_get_cap_intval_mode_sel(((params) as *const cfr_wlanconfig_param)));
    }
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
    return status;
}

// source line 725
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_set_capture_interval(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut cfr_wlanconfig_param) -> u32 {
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = (0 as u32);
    status = dev_sanity_check(vdev, (((&raw mut (pdev))) as *mut *mut wlan_objmgr_pdev), (((&raw mut (pcfr))) as *mut *mut pdev_cfr));
    if ((status) != ((0 as u32))) {
        return status;
    }
    if ((((*(pcfr)).rcc_param).capture_duration) > (cfr_wlanconfig_param::__bf_get_cap_intvl(((params) as *const cfr_wlanconfig_param)))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Capture interval should be more than capture duration\0".as_ptr()) as *const u8), ((b"ucfg_cfr_set_capture_interval\0".as_ptr()) as *const u8));
        status = (((4 as i32)) as u32);
    } else {
        ((*(pcfr)).rcc_param).capture_interval = cfr_wlanconfig_param::__bf_get_cap_intvl(((params) as *const cfr_wlanconfig_param));
    }
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
    return status;
}

// source line 754
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_set_capture_duration(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut cfr_wlanconfig_param) -> u32 {
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = (0 as u32);
    status = dev_sanity_check(vdev, (((&raw mut (pdev))) as *mut *mut wlan_objmgr_pdev), (((&raw mut (pcfr))) as *mut *mut pdev_cfr));
    if ((status) != ((0 as u32))) {
        return status;
    }
    if (((((*(pcfr)).rcc_param).capture_interval) != 0) && (((cfr_wlanconfig_param::__bf_get_cap_dur(((params) as *const cfr_wlanconfig_param))) > (((*(pcfr)).rcc_param).capture_interval)))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Capture duration is exceeding capture interval\0".as_ptr()) as *const u8), ((b"ucfg_cfr_set_capture_duration\0".as_ptr()) as *const u8));
        status = (((4 as i32)) as u32);
    } else {
        ((*(pcfr)).rcc_param).capture_duration = cfr_wlanconfig_param::__bf_get_cap_dur(((params) as *const cfr_wlanconfig_param));
    }
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
    return status;
}

// source line 786
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_set_frame_type_subtype(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut cfr_wlanconfig_param) -> u32 {
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut curr_cfg: *mut ta_ra_cfr_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ta_ra_cfr_cfg);
    let mut status: u32 = (0 as u32);
    status = dev_sanity_check(vdev, (((&raw mut (pdev))) as *mut *mut wlan_objmgr_pdev), (((&raw mut (pcfr))) as *mut *mut pdev_cfr));
    if ((status) != ((0 as u32))) {
        return status;
    }
    if ((((cfr_wlanconfig_param::__bf_get_grp_id(((params) as *const cfr_wlanconfig_param))) as i32)) >= ((16 as i32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: err parameter grp_id, value=%u, max=%u\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_set_frame_type_subtype\0".as_ptr()) as *const u8), ((cfr_wlanconfig_param::__bf_get_grp_id(((params) as *const cfr_wlanconfig_param))) as i32), (16 as i32));
        wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    curr_cfg = (((((((&raw mut ((*(pcfr)).rcc_param).curr)) as *mut ta_ra_cfr_cfg)).wrapping_offset((cfr_wlanconfig_param::__bf_get_grp_id(((params) as *const cfr_wlanconfig_param))) as isize))) as *mut ta_ra_cfr_cfg);
    core::ptr::write_unaligned(((&raw mut (*(curr_cfg)).mgmt_subtype_filter)) as *mut u16, ((cfr_wlanconfig_param::__bf_get_expected_mgmt_subtype(((params) as *const cfr_wlanconfig_param))) as u16));
    core::ptr::write_unaligned(((&raw mut (*(curr_cfg)).ctrl_subtype_filter)) as *mut u16, ((cfr_wlanconfig_param::__bf_get_expected_ctrl_subtype(((params) as *const cfr_wlanconfig_param))) as u16));
    core::ptr::write_unaligned(((&raw mut (*(curr_cfg)).data_subtype_filter)) as *mut u16, ((cfr_wlanconfig_param::__bf_get_expected_data_subtype(((params) as *const cfr_wlanconfig_param))) as u16));
    ta_ra_cfr_cfg::__bf_set_valid_mgmt_subtype(((curr_cfg) as *mut ta_ra_cfr_cfg), (((1 as i32)) as u16));
    ta_ra_cfr_cfg::__bf_set_valid_ctrl_subtype(((curr_cfg) as *mut ta_ra_cfr_cfg), (((1 as i32)) as u16));
    ta_ra_cfr_cfg::__bf_set_valid_data_subtype(((curr_cfg) as *mut ta_ra_cfr_cfg), (((1 as i32)) as u16));
    qdf_atomic_set_bit(((cfr_wlanconfig_param::__bf_get_grp_id(((params) as *const cfr_wlanconfig_param))) as i32), (((((&raw mut ((*(pcfr)).rcc_param).modified_in_curr_session)) as *mut u64)) as *mut u64));
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
    return status;
}

// source line 831
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_set_bw_nss(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut cfr_wlanconfig_param) -> u32 {
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut curr_cfg: *mut ta_ra_cfr_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ta_ra_cfr_cfg);
    let mut status: u32 = (0 as u32);
    status = dev_sanity_check(vdev, (((&raw mut (pdev))) as *mut *mut wlan_objmgr_pdev), (((&raw mut (pcfr))) as *mut *mut pdev_cfr));
    if ((status) != ((0 as u32))) {
        return status;
    }
    if ((((cfr_wlanconfig_param::__bf_get_grp_id(((params) as *const cfr_wlanconfig_param))) as i32)) >= ((16 as i32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: err parameter grp_id, value=%u, max=%u\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_set_bw_nss\0".as_ptr()) as *const u8), ((cfr_wlanconfig_param::__bf_get_grp_id(((params) as *const cfr_wlanconfig_param))) as i32), (16 as i32));
        wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    curr_cfg = (((((((&raw mut ((*(pcfr)).rcc_param).curr)) as *mut ta_ra_cfr_cfg)).wrapping_offset((cfr_wlanconfig_param::__bf_get_grp_id(((params) as *const cfr_wlanconfig_param))) as isize))) as *mut ta_ra_cfr_cfg);
    ta_ra_cfr_cfg::__bf_set_bw(((curr_cfg) as *mut ta_ra_cfr_cfg), ((cfr_wlanconfig_param::__bf_get_bw(((params) as *const cfr_wlanconfig_param))) as u16));
    ta_ra_cfr_cfg::__bf_set_nss(((curr_cfg) as *mut ta_ra_cfr_cfg), ((cfr_wlanconfig_param::__bf_get_nss(((params) as *const cfr_wlanconfig_param))) as u16));
    ta_ra_cfr_cfg::__bf_set_valid_bw_mask(((curr_cfg) as *mut ta_ra_cfr_cfg), (((1 as i32)) as u16));
    ta_ra_cfr_cfg::__bf_set_valid_nss_mask(((curr_cfg) as *mut ta_ra_cfr_cfg), (((1 as i32)) as u16));
    qdf_atomic_set_bit(((cfr_wlanconfig_param::__bf_get_grp_id(((params) as *const cfr_wlanconfig_param))) as i32), (((((&raw mut ((*(pcfr)).rcc_param).modified_in_curr_session)) as *mut u64)) as *mut u64));
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
    return status;
}

// source line 874
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_set_tara_config(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut cfr_wlanconfig_param) -> u32 {
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut curr_cfg: *mut ta_ra_cfr_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ta_ra_cfr_cfg);
    let mut status: u32 = (0 as u32);
    status = dev_sanity_check(vdev, (((&raw mut (pdev))) as *mut *mut wlan_objmgr_pdev), (((&raw mut (pcfr))) as *mut *mut pdev_cfr));
    if ((status) != ((0 as u32))) {
        return status;
    }
    if ((((cfr_wlanconfig_param::__bf_get_grp_id(((params) as *const cfr_wlanconfig_param))) as i32)) >= ((16 as i32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: err parameter grp_id, value=%u, max=%u\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_set_tara_config\0".as_ptr()) as *const u8), ((cfr_wlanconfig_param::__bf_get_grp_id(((params) as *const cfr_wlanconfig_param))) as i32), (16 as i32));
        wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    curr_cfg = (((((((&raw mut ((*(pcfr)).rcc_param).curr)) as *mut ta_ra_cfr_cfg)).wrapping_offset((cfr_wlanconfig_param::__bf_get_grp_id(((params) as *const cfr_wlanconfig_param))) as isize))) as *mut ta_ra_cfr_cfg);
    qdf_mem_copy((((((&raw mut (*(curr_cfg)).tx_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(params)).ta)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (*(curr_cfg)).rx_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(params)).ra)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (*(curr_cfg)).tx_addr_mask)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(params)).ta_mask)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (*(curr_cfg)).rx_addr_mask)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(params)).ra_mask)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    ta_ra_cfr_cfg::__bf_set_valid_ta(((curr_cfg) as *mut ta_ra_cfr_cfg), (((1 as i32)) as u16));
    ta_ra_cfr_cfg::__bf_set_valid_ta_mask(((curr_cfg) as *mut ta_ra_cfr_cfg), (((1 as i32)) as u16));
    ta_ra_cfr_cfg::__bf_set_valid_ra(((curr_cfg) as *mut ta_ra_cfr_cfg), (((1 as i32)) as u16));
    ta_ra_cfr_cfg::__bf_set_valid_ra_mask(((curr_cfg) as *mut ta_ra_cfr_cfg), (((1 as i32)) as u16));
    qdf_atomic_set_bit(((cfr_wlanconfig_param::__bf_get_grp_id(((params) as *const cfr_wlanconfig_param))) as i32), (((((&raw mut ((*(pcfr)).rcc_param).modified_in_curr_session)) as *mut u64)) as *mut u64));
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
    return status;
}

// source line 915
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_get_cfg(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut glbl_cfg: *mut ta_ra_cfr_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ta_ra_cfr_cfg);
    let mut status: u32 = (0 as u32);
    let mut grp_id: u8 = 0 as u8;
    status = dev_sanity_check(vdev, (((&raw mut (pdev))) as *mut *mut wlan_objmgr_pdev), (((&raw mut (pcfr))) as *mut *mut pdev_cfr));
    if ((status) != ((0 as u32))) {
        return status;
    }
    if (!(cfr_is_filter_enabled((((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param)))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  All RCC modes are disabled\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8));
        wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
        return status;
    }
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CAPTURE MODE:\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8));
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: m_directed_ftm is : %s\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), (if (((cfr_rcc_param::__bf_get_m_directed_ftm((((&raw mut (*(pcfr)).rcc_param)) as *const cfr_rcc_param))) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: m_all_ftm_ack is : %s\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), (if (((cfr_rcc_param::__bf_get_m_all_ftm_ack((((&raw mut (*(pcfr)).rcc_param)) as *const cfr_rcc_param))) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: m_ndpa_ndp_directed is: %s\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), (if (((cfr_rcc_param::__bf_get_m_ndpa_ndp_directed((((&raw mut (*(pcfr)).rcc_param)) as *const cfr_rcc_param))) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: m_ndpa_ndp_all is : %s\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), (if (((cfr_rcc_param::__bf_get_m_ndpa_ndp_all((((&raw mut (*(pcfr)).rcc_param)) as *const cfr_rcc_param))) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: m_ta_ra_filter is : %s\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), (if (((cfr_rcc_param::__bf_get_m_ta_ra_filter((((&raw mut (*(pcfr)).rcc_param)) as *const cfr_rcc_param))) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: m_all_packet is : %s\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), (if (((cfr_rcc_param::__bf_get_m_all_packet((((&raw mut (*(pcfr)).rcc_param)) as *const cfr_rcc_param))) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: capture duration : %u usec\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), ((*(pcfr)).rcc_param).capture_duration);
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: capture interval : %u usec\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), ((*(pcfr)).rcc_param).capture_interval);
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: capture count : %u\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), ((cfr_rcc_param::__bf_get_capture_count((((&raw mut (*(pcfr)).rcc_param)) as *const cfr_rcc_param))) as i32));
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: capture interval mode sel : %u\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), ((cfr_rcc_param::__bf_get_capture_intval_mode_sel((((&raw mut (*(pcfr)).rcc_param)) as *const cfr_rcc_param))) as i32));
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: UL MU User mask lower : %u\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), ((*(pcfr)).rcc_param).ul_mu_user_mask_lower);
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: UL MU User mask upper : %u\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), ((*(pcfr)).rcc_param).ul_mu_user_mask_upper);
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Freeze TLV delay count is : %s\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), (if (((cfr_rcc_param::__bf_get_freeze_tlv_delay_cnt_en((((&raw mut (*(pcfr)).rcc_param)) as *const cfr_rcc_param))) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Freeze TLV delay count threshold : %u\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), ((cfr_rcc_param::__bf_get_freeze_tlv_delay_cnt_thr((((&raw mut (*(pcfr)).rcc_param)) as *const cfr_rcc_param))) as i32));
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Enabled CFG id bitmap : 0x%x\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), ((((*(pcfr)).rcc_param).filter_group_bitmap) as i32));
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  Modified cfg id bitmap : %lu\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), (*((((&raw mut ((*(pcfr)).rcc_param).modified_in_curr_session)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)));
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TARA_CONFIG details:\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8));
    {
        grp_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = grp_id; let __nv = (__old).wrapping_add(1); grp_id = __nv; __old }; }
            if !(((((grp_id) as i32)) < ((16 as i32)))) { break '__kf_loop_1; }
            glbl_cfg = (((((((&raw mut (*(pcfr)).global)) as *mut ta_ra_cfr_cfg)).wrapping_offset((grp_id) as isize))) as *mut ta_ra_cfr_cfg);
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Config ID: %d\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), ((grp_id) as i32));
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Bandwidth :0x%x\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), ((ta_ra_cfr_cfg::__bf_get_bw(((glbl_cfg) as *const ta_ra_cfr_cfg))) as i32));
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NSS : 0x%x\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), ((ta_ra_cfr_cfg::__bf_get_nss(((glbl_cfg) as *const ta_ra_cfr_cfg))) as i32));
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: valid_ta: %d\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), ((ta_ra_cfr_cfg::__bf_get_valid_ta(((glbl_cfg) as *const ta_ra_cfr_cfg))) as i32));
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: valid_ta_mask: %d\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), ((ta_ra_cfr_cfg::__bf_get_valid_ta_mask(((glbl_cfg) as *const ta_ra_cfr_cfg))) as i32));
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: valid_ra: %d\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), ((ta_ra_cfr_cfg::__bf_get_valid_ra(((glbl_cfg) as *const ta_ra_cfr_cfg))) as i32));
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: valid_ra_mask: %d\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), ((ta_ra_cfr_cfg::__bf_get_valid_ra_mask(((glbl_cfg) as *const ta_ra_cfr_cfg))) as i32));
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: valid_bw_mask: %d\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), ((ta_ra_cfr_cfg::__bf_get_valid_bw_mask(((glbl_cfg) as *const ta_ra_cfr_cfg))) as i32));
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: valid_nss_mask: %d\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), ((ta_ra_cfr_cfg::__bf_get_valid_nss_mask(((glbl_cfg) as *const ta_ra_cfr_cfg))) as i32));
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: valid_mgmt_subtype: %d\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), ((ta_ra_cfr_cfg::__bf_get_valid_mgmt_subtype(((glbl_cfg) as *const ta_ra_cfr_cfg))) as i32));
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: valid_ctrl_subtype: %d\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), ((ta_ra_cfr_cfg::__bf_get_valid_ctrl_subtype(((glbl_cfg) as *const ta_ra_cfr_cfg))) as i32));
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: valid_data_subtype: %d\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), ((ta_ra_cfr_cfg::__bf_get_valid_data_subtype(((glbl_cfg) as *const ta_ra_cfr_cfg))) as i32));
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mgmt subtype : 0x%x\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(glbl_cfg)).mgmt_subtype_filter)) as *const u16)) as i32));
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CTRL subtype : 0x%x\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(glbl_cfg)).ctrl_subtype_filter)) as *const u16)) as i32));
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Data subtype : 0x%x\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(glbl_cfg)).data_subtype_filter)) as *const u16)) as i32));
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TX Addr: %pM\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), (((&raw mut (*(glbl_cfg)).tx_addr)) as *mut u8));
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TX Addr Mask: %pM\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), (((&raw mut (*(glbl_cfg)).tx_addr_mask)) as *mut u8));
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RX Addr: %pM\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), (((&raw mut (*(glbl_cfg)).rx_addr)) as *mut u8));
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RX Addr Mask: %pM\0".as_ptr()) as *const u8), ((b"ucfg_cfr_get_cfg\0".as_ptr()) as *const u8), (((&raw mut (*(glbl_cfg)).rx_addr_mask)) as *mut u8));
        }
    }
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
    return status;
}

// source line 1016
unsafe extern "C" fn chan_capture_status_to_str(mut r#type: u32) -> *const u8 {
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"CAPTURE_IDLE\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"CAPTURE_BUSY\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"CAPTURE_ACTIVE\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"CAPTURE_NO_BUFFER\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"INVALID\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 1033
unsafe extern "C" fn mac_freeze_reason_to_str(mut r#type: u32) -> *const u8 {
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"FREEZE_REASON_TM\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"FREEZE_REASON_FTM\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"FREEZE_REASON_ACK_RESP_TO_TM_FTM\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"FREEZE_REASON_TA_RA_TYPE_FILTER\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"FREEZE_REASON_NDPA_NDP\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"FREEZE_REASON_ALL_PACKET\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"INVALID\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 1053
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_rcc_dump_dbg_counters(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut cfr_rcc_stats: *mut cdp_cfr_rcc_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_cfr_rcc_stats);
    let mut stats_cnt: u8 = 0 as u8;
    let mut status: u32 = (0 as u32);
    status = dev_sanity_check(vdev, (((&raw mut (pdev))) as *mut *mut wlan_objmgr_pdev), (((&raw mut (pcfr))) as *mut *mut pdev_cfr));
    if ((status) != ((0 as u32))) {
        return status;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null!\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_dbg_counters\0".as_ptr()) as *const u8));
        wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
        return (((29 as i32)) as u32);
    }
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: total_tx_evt_cnt = %llu\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_dbg_counters\0".as_ptr()) as *const u8), (*(pcfr)).total_tx_evt_cnt);
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dbr_evt_cnt = %llu\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_dbg_counters\0".as_ptr()) as *const u8), (*(pcfr)).dbr_evt_cnt);
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_tlv_evt_cnt = %llu\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_dbg_counters\0".as_ptr()) as *const u8), (*(pcfr)).rx_tlv_evt_cnt);
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: release_cnt = %llu\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_dbg_counters\0".as_ptr()) as *const u8), (*(pcfr)).release_cnt);
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error cnt:\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_dbg_counters\0".as_ptr()) as *const u8));
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: flush_dbr_cnt = %llu\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_dbg_counters\0".as_ptr()) as *const u8), (*(pcfr)).flush_dbr_cnt);
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid_dma_length_cnt = %llu\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_dbg_counters\0".as_ptr()) as *const u8), (*(pcfr)).invalid_dma_length_cnt);
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: flush_timeout_dbr_cnt = %llu\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_dbg_counters\0".as_ptr()) as *const u8), (*(pcfr)).flush_timeout_dbr_cnt);
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_peer_status_cfr_fail = %llu\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_dbg_counters\0".as_ptr()) as *const u8), (*(pcfr)).tx_peer_status_cfr_fail);
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_evt_status_cfr_fail = %llu\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_dbg_counters\0".as_ptr()) as *const u8), (*(pcfr)).tx_evt_status_cfr_fail);
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_dbr_cookie_lookup_fail = %llu\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_dbg_counters\0".as_ptr()) as *const u8), (*(pcfr)).tx_dbr_cookie_lookup_fail);
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PPDU id mismatch for same cookie:\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_dbg_counters\0".as_ptr()) as *const u8));
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: clear_txrx_event = %llu\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_dbg_counters\0".as_ptr()) as *const u8), (*(pcfr)).clear_txrx_event);
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfr_dma_aborts = %llu\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_dbg_counters\0".as_ptr()) as *const u8), (*(pcfr)).cfr_dma_aborts);
    cfr_rcc_stats = ((__qdf_mem_malloc((104u64), ((b"ucfg_cfr_rcc_dump_dbg_counters\0".as_ptr()) as *const u8), (((1100 as i32)) as u32))) as *mut cdp_cfr_rcc_stats);
    if (!(!(cfr_rcc_stats).is_null())) {
        wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
        return (((2 as i32)) as u32);
    }
    cdp_get_cfr_dbg_stats(((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t), wlan_objmgr_pdev_get_pdev_id(pdev), cfr_rcc_stats);
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: bb_captured_channel_cnt: %llu\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_dbg_counters\0".as_ptr()) as *const u8), (*(cfr_rcc_stats)).bb_captured_channel_cnt);
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: bb_captured_timeout_cnt: %llu\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_dbg_counters\0".as_ptr()) as *const u8), (*(cfr_rcc_stats)).bb_captured_timeout_cnt);
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_loc_info_valid_cnt: %llu\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_dbg_counters\0".as_ptr()) as *const u8), (*(cfr_rcc_stats)).rx_loc_info_valid_cnt);
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Channel capture status:\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_dbg_counters\0".as_ptr()) as *const u8));
    {
        stats_cnt = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = stats_cnt; let __nv = (__old).wrapping_add(1); stats_cnt = __nv; __old }; }
            if !(((((stats_cnt) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s = %llu\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_dbg_counters\0".as_ptr()) as *const u8), chan_capture_status_to_str(((stats_cnt) as u32)), (*((((&raw mut (*(cfr_rcc_stats)).chan_capture_status)) as *mut u64)).wrapping_offset((stats_cnt) as isize)));
        }
    }
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Freeze reason:\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_dbg_counters\0".as_ptr()) as *const u8));
    {
        stats_cnt = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = stats_cnt; let __nv = (__old).wrapping_add(1); stats_cnt = __nv; __old }; }
            if !(((((stats_cnt) as i32)) < ((6 as i32)))) { break '__kf_loop_2; }
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s = %llu\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_dbg_counters\0".as_ptr()) as *const u8), mac_freeze_reason_to_str(((stats_cnt) as u32)), (*((((&raw mut (*(cfr_rcc_stats)).reason_cnt)) as *mut u64)).wrapping_offset((stats_cnt) as isize)));
        }
    }
    __qdf_mem_free(((cfr_rcc_stats) as *mut core::ffi::c_void));
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
    return status;
}

// source line 1137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_rcc_clr_dbg_counters(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = (0 as u32);
    status = dev_sanity_check(vdev, (((&raw mut (pdev))) as *mut *mut wlan_objmgr_pdev), (((&raw mut (pcfr))) as *mut *mut pdev_cfr));
    if ((status) != ((0 as u32))) {
        return status;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null!\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_clr_dbg_counters\0".as_ptr()) as *const u8));
        wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
        return (((29 as i32)) as u32);
    }
    cdp_cfr_clr_dbg_stats(((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t), wlan_objmgr_pdev_get_pdev_id(pdev));
    (*(pcfr)).dbr_evt_cnt = (0 as u64);
    (*(pcfr)).release_cnt = (0 as u64);
    (*(pcfr)).total_tx_evt_cnt = (0 as u64);
    (*(pcfr)).rx_tlv_evt_cnt = (0 as u64);
    (*(pcfr)).flush_dbr_cnt = (0 as u64);
    (*(pcfr)).flush_timeout_dbr_cnt = (0 as u64);
    (*(pcfr)).invalid_dma_length_cnt = (0 as u64);
    (*(pcfr)).clear_txrx_event = (0 as u64);
    (*(pcfr)).cfr_dma_aborts = (0 as u64);
    (*(pcfr)).tx_peer_status_cfr_fail = (0 as u64);
    (*(pcfr)).tx_evt_status_cfr_fail = (0 as u64);
    (*(pcfr)).tx_dbr_cookie_lookup_fail = (0 as u64);
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
    return status;
}

// source line 1174
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_rcc_dump_lut(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = (0 as u32);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_lut\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_lut\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((wlan_objmgr_pdev_try_get_ref(pdev, (((48 as i32)) as u32))) != ((0 as u32))) {
        return (((4 as i32)) as u32);
    }
    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LUT table:\0".as_ptr()) as *const u8), ((b"ucfg_cfr_rcc_dump_lut\0".as_ptr()) as *const u8));
    tgt_cfr_dump_lut_enh(pdev);
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
    return status;
}

// source line 1202
unsafe extern "C" fn cfr_set_filter(mut pdev: *mut wlan_objmgr_pdev, mut enable: bool, mut filter_val: *mut cdp_monitor_filter, mut cfr_enable_monitor_mode: bool) {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    qdf_trace_msg((((106 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: pdev_id=%d\n\0".as_ptr()) as *const u8), ((b"cfr_set_filter\0".as_ptr()) as *const u8), ((wlan_objmgr_pdev_get_pdev_id(pdev)) as i32));
    cdp_cfr_filter(((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t), wlan_objmgr_pdev_get_pdev_id(pdev), enable, filter_val, cfr_enable_monitor_mode);
}

// source line 1231
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_committed_rcc_config(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = (0 as u32);
    let mut filter_val: cdp_monitor_filter = { let mut __init: cdp_monitor_filter = core::mem::zeroed();
__init.mode = (0 as u16);
__init };
    let mut cfr_enable_monitor_mode: bool = ((0 as i32)) != 0;
    status = dev_sanity_check(vdev, (((&raw mut (pdev))) as *mut *mut wlan_objmgr_pdev), (((&raw mut (pcfr))) as *mut *mut pdev_cfr));
    if ((status) != ((0 as u32))) {
        return status;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null!\0".as_ptr()) as *const u8), ((b"ucfg_cfr_committed_rcc_config\0".as_ptr()) as *const u8));
        wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
        return (((29 as i32)) as u32);
    }
    ((*(pcfr)).rcc_param).vdev_id = wlan_vdev_get_id(vdev);
    if wlan_vdev_mlme_is_special_vdev(vdev) {
        cfr_enable_monitor_mode = ((1 as i32)) != 0;
    }
    if cfr_is_filter_enabled((((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param)) {
        if ((*(pcfr)).cfr_timer_enable) != 0 {
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not allowed: Periodic capture is enabled.\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_committed_rcc_config\0".as_ptr()) as *const u8));
            wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
            return (((11 as i32)) as u32);
        }
        if (cfr_rcc_param::__bf_get_m_all_ftm_ack((((&raw mut (*(pcfr)).rcc_param)) as *const cfr_rcc_param))) != 0 {
            { let __lp = ((&raw mut (filter_val).mode)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((3 as i32)) as u16))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (filter_val).fp_mgmt)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((8192 as i32)) as u16))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (filter_val).mo_mgmt)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((8192 as i32)) as u16))); *__lp = __nv; __nv };
        }
        if (cfr_rcc_param::__bf_get_m_ndpa_ndp_all((((&raw mut (*(pcfr)).rcc_param)) as *const cfr_rcc_param))) != 0 {
            { let __lp = ((&raw mut (filter_val).mode)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((3 as i32)) as u16))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (filter_val).fp_ctrl)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u16))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (filter_val).mo_ctrl)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u16))); *__lp = __nv; __nv };
        }
        if (cfr_rcc_param::__bf_get_m_all_packet((((&raw mut (*(pcfr)).rcc_param)) as *const cfr_rcc_param))) != 0 {
            { let __lp = ((&raw mut (filter_val).mode)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((3 as i32)) as u16))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (filter_val).fp_mgmt)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((65535 as i32)) as u16))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (filter_val).mo_mgmt)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((65535 as i32)) as u16))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (filter_val).fp_ctrl)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((65535 as i32)) as u16))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (filter_val).mo_ctrl)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((65535 as i32)) as u16))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (filter_val).fp_data)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((65535 as i32)) as u16))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (filter_val).mo_data)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((65535 as i32)) as u16))); *__lp = __nv; __nv };
        }
        if (cfr_rcc_param::__bf_get_m_ta_ra_filter((((&raw mut (*(pcfr)).rcc_param)) as *const cfr_rcc_param))) != 0 {
            { let __lp = ((&raw mut (filter_val).mode)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((3 as i32)) as u16))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (filter_val).fp_mgmt)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((65535 as i32)) as u16))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (filter_val).mo_mgmt)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((65535 as i32)) as u16))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (filter_val).fp_ctrl)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((65535 as i32)) as u16))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (filter_val).mo_ctrl)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((65535 as i32)) as u16))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (filter_val).fp_data)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((65535 as i32)) as u16))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (filter_val).mo_data)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((65535 as i32)) as u16))); *__lp = __nv; __nv };
        }
        if (cfr_rcc_param::__bf_get_m_directed_ftm((((&raw mut (*(pcfr)).rcc_param)) as *const cfr_rcc_param))) != 0 {
            { let __lp = ((&raw mut (filter_val).mode)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u16))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (filter_val).fp_mgmt)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((8192 as i32)) as u16))); *__lp = __nv; __nv };
        }
        if (cfr_rcc_param::__bf_get_m_ndpa_ndp_directed((((&raw mut (*(pcfr)).rcc_param)) as *const cfr_rcc_param))) != 0 {
            { let __lp = ((&raw mut (filter_val).mode)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u16))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (filter_val).fp_ctrl)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u16))); *__lp = __nv; __nv };
        }
        if (!(cdp_get_cfr_rcc(((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t), wlan_objmgr_pdev_get_pdev_id(pdev)))) {
            tgt_cfr_start_lut_age_timer(pdev);
        }
        cfr_set_filter(pdev, ((1 as i32)) != 0, (((&raw mut (filter_val))) as *mut cdp_monitor_filter), cfr_enable_monitor_mode);
    } else {
        if cdp_get_cfr_rcc(((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t), wlan_objmgr_pdev_get_pdev_id(pdev)) {
            tgt_cfr_stop_lut_age_timer(pdev);
        }
        cfr_set_filter(pdev, ((0 as i32)) != 0, (((&raw mut (filter_val))) as *mut cdp_monitor_filter), cfr_enable_monitor_mode);
    }
    status = tgt_cfr_config_rcc(pdev, (((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param));
    if ((status) == ((0 as u32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: CFR commit done\n\0".as_ptr()) as *const u8), ((b"ucfg_cfr_committed_rcc_config\0".as_ptr()) as *const u8));
        tgt_cfr_update_global_cfg(pdev);
        tgt_cfr_default_ta_ra_cfg(pdev, (((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param), ((0 as i32)) != 0, (((65535 as i32)) as u16));
    } else {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CFR commit failed\0".as_ptr()) as *const u8), ((b"ucfg_cfr_committed_rcc_config\0".as_ptr()) as *const u8));
    }
    ((*(pcfr)).rcc_param).num_grp_tlvs = (0 as u8);
    (*((((&raw mut ((*(pcfr)).rcc_param).modified_in_curr_session)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = (0 as u64);
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
    return status;
}

// source line 1360
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_suspend(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut pcfr: *mut pdev_cfr = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if (!(!(pcfr).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pcfr\0".as_ptr()) as *const u8), ((b"ucfg_cfr_suspend\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return cfr_allow_suspend(pcfr);
}

// source line 1375
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_resume(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut pcfr: *mut pdev_cfr = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if (!(!(pcfr).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pcfr\0".as_ptr()) as *const u8), ((b"ucfg_cfr_resume\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return cfr_prevent_suspend(pcfr);
}

// source line 1394
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_set_rcc_mode(mut vdev: *mut wlan_objmgr_vdev, mut mode: u32, mut value: u8) -> u32 {
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = (0 as u32);
    status = dev_sanity_check(vdev, (((&raw mut (pdev))) as *mut *mut wlan_objmgr_pdev), (((&raw mut (pcfr))) as *mut *mut pdev_cfr));
    if ((status) != ((0 as u32))) {
        return status;
    }
    match ((mode) as i128) {
        0 => '__kf_sw_1: {
            cfr_rcc_param::__bf_set_m_directed_ftm((((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param), value);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            cfr_rcc_param::__bf_set_m_all_ftm_ack((((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param), value);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            cfr_rcc_param::__bf_set_m_ndpa_ndp_directed((((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param), value);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            cfr_rcc_param::__bf_set_m_ndpa_ndp_all((((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param), value);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            cfr_rcc_param::__bf_set_m_ta_ra_filter((((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param), value);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            cfr_rcc_param::__bf_set_m_all_packet((((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param), value);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            cfr_rcc_param::__bf_set_m_directed_ftm((((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param), value);
            cfr_rcc_param::__bf_set_m_all_ftm_ack((((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param), value);
            cfr_rcc_param::__bf_set_m_ndpa_ndp_directed((((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param), value);
            cfr_rcc_param::__bf_set_m_ndpa_ndp_all((((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param), value);
            cfr_rcc_param::__bf_set_m_ta_ra_filter((((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param), value);
            cfr_rcc_param::__bf_set_m_all_packet((((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param), value);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    __qdf_trace_noop((((106 as i32)) as u32), ((b"<CFR_UMAC> Capture mode set by user: 0x%x\n\0".as_ptr()) as *const u8), ((value) as i32));
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
    return status;
}

// source line 1444
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_get_rcc_enabled(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = (0 as u32);
    let mut rcc_enabled: bool = ((0 as i32)) != 0;
    status = dev_sanity_check(vdev, (((&raw mut (pdev))) as *mut *mut wlan_objmgr_pdev), (((&raw mut (pcfr))) as *mut *mut pdev_cfr));
    if ((status) != ((0 as u32))) {
        return ((0 as i32)) != 0;
    }
    if ((((((((*(pcfr)).rcc_param).vdev_id) as i32)) != ((255 as i32)))) && (((((((*(pcfr)).rcc_param).vdev_id) as i32)) != (((wlan_vdev_get_id(vdev)) as i32))))) {
        __qdf_trace_noop((((106 as i32)) as u32), ((b"vdev id mismatch, input %d, pcfr %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((((*(pcfr)).rcc_param).vdev_id) as i32));
        wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
        return ((0 as i32)) != 0;
    }
    rcc_enabled = cfr_is_filter_enabled((((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param));
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
    return rcc_enabled;
}

// source line 1471
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_cfr_subscribe_ppdu_desc(mut pdev: *mut wlan_objmgr_pdev, mut is_subscribe: bool) -> u32 {
    return tgt_cfr_subscribe_ppdu_desc(pdev, is_subscribe);
}

