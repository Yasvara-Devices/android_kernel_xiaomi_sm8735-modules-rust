// ===========================================================================
// LAYER 1: Module Core Logic — wlan_qct_wma_legacy
// Source: qcom/opensource/wlan/qcacld-3.0/core/wma/src/wlan_qct_wma_legacy.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 48
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_post_ctrl_msg(mut mac: *mut mac_context, mut pMsg: *mut scheduler_msg) -> u32 {
    if (((0 as u32)) != (scheduler_post_message_debug((((54 as i32)) as u32), (((54 as i32)) as u32), (((54 as i32)) as u32), pMsg, (53 as i32), ((b"wma_post_ctrl_msg\0".as_ptr()) as *const u8)))) {
        return (((16 as i32)) as u32);
    } else {
        return (0 as u32);
    }
    0 as u32
}

// source line 76
#[unsafe(no_mangle)]
pub unsafe extern "C" fn u_mac_post_ctrl_msg(mut pSirGlobal: *mut core::ffi::c_void, mut pMb: *mut sSirMbMsg) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut status: u32 = (0 as u32);
    let mut mac: *mut mac_context = ((pSirGlobal) as *mut mac_context);
    (msg).r#type = (*(pMb)).r#type;
    (msg).bodyval = (0 as u32);
    (msg).bodyptr = ((pMb) as *mut core::ffi::c_void);
    match (((((((msg).r#type) as i32)) & ((65280 as i32)))) as i128) {
        4096 => '__kf_sw_1: {
            status = wma_post_ctrl_msg(mac, (((&raw mut (msg))) as *mut scheduler_msg));
            break '__kf_sw_1;
        },
        4864 => '__kf_sw_1: {
            status = lim_post_msg_api(mac, (((&raw mut (msg))) as *mut scheduler_msg));
            break '__kf_sw_1;
        },
        5120 => '__kf_sw_1: {
            status = sme_post_pe_message(mac, (((&raw mut (msg))) as *mut scheduler_msg));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Unknown message type = 0x%X\0".as_ptr()) as *const u8), (((msg).r#type) as i32));
            __qdf_mem_free((msg).bodyptr);
            return (((16 as i32)) as u32);
        },
    }
    if ((status) != ((0 as u32))) {
        __qdf_mem_free((msg).bodyptr);
    }
    return status;
}

// source line 112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn umac_send_mb_message_to_mac(mut msg: *mut core::ffi::c_void) -> u32 {
    let mut mac_handle: *mut core::ffi::c_void = __cds_get_context((((52 as i32)) as u32), ((b"umac_send_mb_message_to_mac\0".as_ptr()) as *const u8));
    if (!(!(mac_handle).is_null())) {
        __qdf_mem_free(msg);
        return (((16 as i32)) as u32);
    }
    return u_mac_post_ctrl_msg(mac_handle, ((msg) as *mut sSirMbMsg));
}

