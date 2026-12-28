// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_tgt_icmp
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/src/wlan_pmo_tgt_icmp.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 26
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_config_icmp_offload_req(mut psoc: *mut wlan_objmgr_psoc, mut pmo_icmp_req: *mut pmo_icmp_offload) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    __qdf_trace_noop((((77 as i32)) as u32), ((b"vdev_id: %d: ICMP offload %d\0".as_ptr()) as *const u8), (((*(pmo_icmp_req)).vdev_id) as i32), (((*(pmo_icmp_req)).enable) as i32));
    pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
    if (!(((pmo_tx_ops).send_icmp_offload_req).is_some())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_icmp_offload_req is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_config_icmp_offload_req\0".as_ptr()) as *const u8));
        status = (((29 as i32)) as u32);
        return status;
    }
    status = (((pmo_tx_ops).send_icmp_offload_req).unwrap_unchecked())(psoc, pmo_icmp_req);
    return status;
}

