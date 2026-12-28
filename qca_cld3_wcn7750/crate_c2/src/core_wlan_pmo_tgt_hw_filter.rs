// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_tgt_hw_filter
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/src/wlan_pmo_tgt_hw_filter.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 28
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_conf_hw_filter(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut pmo_hw_filter_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    '__lbl_exit_with_status: {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        __qdf_trace_noop((((77 as i32)) as u32), ((b"Send %s hw filter mode 0x%X for vdev_id %u\0".as_ptr()) as *const u8), (if ((((*(req)).enable) as i32)) != 0 { ((b"Enable\0".as_ptr()) as *mut u8) } else { ((b"Disable\0".as_ptr()) as *mut u8) }), (*(req)).mode_bitmap, (((*(req)).vdev_id) as i32));
        ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((ops).send_conf_hw_filter_req).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_conf_hw_filter_req is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_conf_hw_filter\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_exit_with_status;
        }
        status = (((ops).send_conf_hw_filter_req).unwrap_unchecked())(psoc, req);
    } // label: exit_with_status
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

