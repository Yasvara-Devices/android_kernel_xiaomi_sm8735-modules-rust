// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_tgt_lphb
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/src/wlan_pmo_tgt_lphb.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_send_lphb_enable(mut psoc: *mut wlan_objmgr_psoc, mut ts_lphb_enable: *mut pmo_lphb_enable_req) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    '__lbl_out: {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((pmo_tx_ops).send_lphb_enable).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_lphb_enable is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_send_lphb_enable\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        status = (((pmo_tx_ops).send_lphb_enable).unwrap_unchecked())(psoc, ts_lphb_enable);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send lphb enable\0".as_ptr()) as *const u8), ((b"pmo_tgt_send_lphb_enable\0".as_ptr()) as *const u8));
        }
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 51
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_send_lphb_tcp_params(mut psoc: *mut wlan_objmgr_psoc, mut ts_lphb_tcp_param: *mut pmo_lphb_tcp_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    '__lbl_out: {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((pmo_tx_ops).send_lphb_tcp_params).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_lphb_tcp_params is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_send_lphb_tcp_params\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        status = (((pmo_tx_ops).send_lphb_tcp_params).unwrap_unchecked())(psoc, ts_lphb_tcp_param);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send lphb tcp params\0".as_ptr()) as *const u8), ((b"pmo_tgt_send_lphb_tcp_params\0".as_ptr()) as *const u8));
        }
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_send_lphb_tcp_pkt_filter(mut psoc: *mut wlan_objmgr_psoc, mut ts_lphb_tcp_filter: *mut pmo_lphb_tcp_filter_req) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    '__lbl_out: {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((pmo_tx_ops).send_lphb_tcp_filter_req).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_lphb_tcp_filter_req is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_send_lphb_tcp_pkt_filter\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        status = (((pmo_tx_ops).send_lphb_tcp_filter_req).unwrap_unchecked())(psoc, ts_lphb_tcp_filter);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send lphb tcp filter req\0".as_ptr()) as *const u8), ((b"pmo_tgt_send_lphb_tcp_pkt_filter\0".as_ptr()) as *const u8));
        }
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 95
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_send_lphb_udp_params(mut psoc: *mut wlan_objmgr_psoc, mut ts_lphb_udp_param: *mut pmo_lphb_udp_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    '__lbl_out: {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((pmo_tx_ops).send_lphb_upd_params).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_lphb_upd_params is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_send_lphb_udp_params\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        status = (((pmo_tx_ops).send_lphb_upd_params).unwrap_unchecked())(psoc, ts_lphb_udp_param);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send lphb udp param\0".as_ptr()) as *const u8), ((b"pmo_tgt_send_lphb_udp_params\0".as_ptr()) as *const u8));
        }
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_send_lphb_udp_pkt_filter(mut psoc: *mut wlan_objmgr_psoc, mut ts_lphb_udp_filter: *mut pmo_lphb_udp_filter_req) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    '__lbl_out: {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((pmo_tx_ops).send_lphb_udp_filter_req).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_lphb_udp_filter_req is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_send_lphb_udp_pkt_filter\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        status = (((pmo_tx_ops).send_lphb_udp_filter_req).unwrap_unchecked())(psoc, ts_lphb_udp_filter);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send lphb udp filter req\0".as_ptr()) as *const u8), ((b"pmo_tgt_send_lphb_udp_pkt_filter\0".as_ptr()) as *const u8));
        }
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_lphb_rsp_evt(mut psoc: *mut wlan_objmgr_psoc, mut rsp_param: *mut pmo_lphb_rsp) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    if (((((*(psoc_ctx)).wow).lphb_cb).is_some()) && (!(((*(psoc_ctx)).wow).lphb_cb_ctx).is_null())) {
        ((((*(psoc_ctx)).wow).lphb_cb).unwrap_unchecked())(((*(psoc_ctx)).wow).lphb_cb_ctx, rsp_param);
    } else {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lphb rsp callback/context is null for psoc %pK\0".as_ptr()) as *const u8), ((b"pmo_tgt_lphb_rsp_evt\0".as_ptr()) as *const u8), psoc);
    }
    return (0 as u32);
}

