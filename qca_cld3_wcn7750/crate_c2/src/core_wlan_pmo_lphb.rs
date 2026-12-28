// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_lphb
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/core/src/wlan_pmo_lphb.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 37
unsafe extern "C" fn pmo_core_send_lphb_enable(mut psoc: *mut wlan_objmgr_psoc, mut psoc_ctx: *mut pmo_psoc_priv_obj, mut lphb_conf_req: *mut pmo_lphb_req, mut by_user: bool) -> u32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut ts_lphb_enable: *mut pmo_lphb_enable_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_lphb_enable_req);
    let mut i: i32 = 0 as i32;
    '__lbl_out: {
        qdf_status = (0 as u32);
        if (!(!(lphb_conf_req).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LPHB configuration is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_send_lphb_enable\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        ts_lphb_enable = (((&raw mut ((*(lphb_conf_req)).params).lphb_enable_req)) as *mut pmo_lphb_enable_req);
        qdf_status = pmo_tgt_send_lphb_enable(psoc, ts_lphb_enable);
        if ((qdf_status) != ((0 as u32))) {
            break '__lbl_out;
        }
        if (!(by_user)) {
            qdf_status = (0 as u32);
            break '__lbl_out;
        }
        if ((((((*(ts_lphb_enable)).enable) as i32)) != 0) && ((((((*(ts_lphb_enable)).item) as i32)) > ((0 as i32))))) {
            i = (((((*(ts_lphb_enable)).item) as i32)).wrapping_sub((1 as i32)));
            qdf_spin_lock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock), ((b"pmo_core_send_lphb_enable\0".as_ptr()) as *const u8));
            ((*((((&raw mut ((*(psoc_ctx)).wow).lphb_cache)) as *mut pmo_lphb_req)).wrapping_offset((i) as isize))).cmd = (0 as u16);
            ((((*((((&raw mut ((*(psoc_ctx)).wow).lphb_cache)) as *mut pmo_lphb_req)).wrapping_offset((i) as isize))).params).lphb_enable_req).enable = (*(ts_lphb_enable)).enable;
            ((((*((((&raw mut ((*(psoc_ctx)).wow).lphb_cache)) as *mut pmo_lphb_req)).wrapping_offset((i) as isize))).params).lphb_enable_req).item = (*(ts_lphb_enable)).item;
            ((((*((((&raw mut ((*(psoc_ctx)).wow).lphb_cache)) as *mut pmo_lphb_req)).wrapping_offset((i) as isize))).params).lphb_enable_req).session = (*(ts_lphb_enable)).session;
            qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock));
            __qdf_trace_noop((((77 as i32)) as u32), ((b"cached LPHB status in WMA context for item %d\0".as_ptr()) as *const u8), i);
        } else {
            qdf_spin_lock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock), ((b"pmo_core_send_lphb_enable\0".as_ptr()) as *const u8));
            qdf_mem_zero((((((&raw mut ((*(psoc_ctx)).wow).lphb_cache)) as *mut [pmo_lphb_req; 2])) as *mut core::ffi::c_void), (((144u64)) as u32));
            qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock));
            __qdf_trace_noop((((77 as i32)) as u32), ((b"cleared all cached LPHB status in WMA context\0".as_ptr()) as *const u8));
        }
    } // label: out
    return qdf_status;
    0 as u32
}

// source line 95
unsafe extern "C" fn pmo_core_send_lphb_tcp_params(mut psoc: *mut wlan_objmgr_psoc, mut lphb_conf_req: *mut pmo_lphb_req) -> u32 {
    return pmo_tgt_send_lphb_tcp_params(psoc, (((&raw mut ((*(lphb_conf_req)).params).lphb_tcp_params)) as *mut pmo_lphb_tcp_params));
}

// source line 111
unsafe extern "C" fn pmo_core_send_lphb_tcp_pkt_filter(mut psoc: *mut wlan_objmgr_psoc, mut lphb_conf_req: *mut pmo_lphb_req) -> u32 {
    return pmo_tgt_send_lphb_tcp_pkt_filter(psoc, (((&raw mut ((*(lphb_conf_req)).params).lphb_tcp_filter_req)) as *mut pmo_lphb_tcp_filter_req));
}

// source line 126
unsafe extern "C" fn pmo_core_send_lphb_udp_params(mut psoc: *mut wlan_objmgr_psoc, mut lphb_conf_req: *mut pmo_lphb_req) -> u32 {
    return pmo_tgt_send_lphb_udp_params(psoc, (((&raw mut ((*(lphb_conf_req)).params).lphb_udp_params)) as *mut pmo_lphb_udp_params));
}

// source line 141
unsafe extern "C" fn pmo_core_send_lphb_udp_pkt_filter(mut psoc: *mut wlan_objmgr_psoc, mut lphb_conf_req: *mut pmo_lphb_req) -> u32 {
    return pmo_tgt_send_lphb_udp_pkt_filter(psoc, (((&raw mut ((*(lphb_conf_req)).params).lphb_udp_filter_req)) as *mut pmo_lphb_udp_filter_req));
}

// source line 156
unsafe extern "C" fn pmo_process_lphb_conf_req(mut psoc: *mut wlan_objmgr_psoc, mut psoc_ctx: *mut pmo_psoc_priv_obj, mut lphb_conf_req: *mut pmo_lphb_req) -> u32 {
    let mut status: u32 = (0 as u32);
    __qdf_trace_noop((((77 as i32)) as u32), ((b"LPHB configuration cmd id is %d\0".as_ptr()) as *const u8), (((*(lphb_conf_req)).cmd) as i32));
    match (((((*(lphb_conf_req)).cmd) as i32)) as i128) {
        0 => '__kf_sw_1: {
            status = pmo_core_send_lphb_enable(psoc, psoc_ctx, lphb_conf_req, ((1 as i32)) != 0);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            status = pmo_core_send_lphb_tcp_params(psoc, lphb_conf_req);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            status = pmo_core_send_lphb_tcp_pkt_filter(psoc, lphb_conf_req);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            status = pmo_core_send_lphb_udp_params(psoc, lphb_conf_req);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            status = pmo_core_send_lphb_udp_pkt_filter(psoc, lphb_conf_req);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_apply_lphb(mut psoc: *mut wlan_objmgr_psoc) {
    let mut i: i32 = 0 as i32;
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    __qdf_trace_noop((((77 as i32)) as u32), ((b"checking LPHB cache\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut ((*(psoc_ctx)).wow).lphb_cache)) as *mut pmo_lphb_req)).wrapping_offset((i) as isize))).params).lphb_enable_req).enable) != 0 {
                __qdf_trace_noop((((77 as i32)) as u32), ((b"LPHB cache for item %d is marked as enable\0".as_ptr()) as *const u8), ((i).wrapping_add((1 as i32))));
                pmo_core_send_lphb_enable(psoc, psoc_ctx, (((((((&raw mut ((*(psoc_ctx)).wow).lphb_cache)) as *mut pmo_lphb_req)).wrapping_offset((i) as isize))) as *mut pmo_lphb_req), ((0 as i32)) != 0);
            }
        }
    }
}

// source line 211
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_lphb_config_req(mut psoc: *mut wlan_objmgr_psoc, mut lphb_req: *mut pmo_lphb_req, mut lphb_cb_ctx: *mut core::ffi::c_void, mut callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut pmo_lphb_rsp)>) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    if (!(!(lphb_req).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LPHB configuration is NULL\0".as_ptr()) as *const u8), ((b"pmo_core_lphb_config_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    psoc_ctx = pmo_psoc_get_priv(psoc);
    if (((0 as i32)) == ((((*(lphb_req)).cmd) as i32))) {
        if (!(!(lphb_cb_ctx).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lphb callback context is null\0".as_ptr()) as *const u8), ((b"pmo_core_lphb_config_req\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        if (!((callback).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lphb callback function is null\0".as_ptr()) as *const u8), ((b"pmo_core_lphb_config_req\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        qdf_spin_lock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock), ((b"pmo_core_lphb_config_req\0".as_ptr()) as *const u8));
        ((*(psoc_ctx)).wow).lphb_cb_ctx = lphb_cb_ctx;
        ((*(psoc_ctx)).wow).lphb_cb = callback;
        qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock));
    }
    return pmo_process_lphb_conf_req(psoc, psoc_ctx, lphb_req);
}

