// ===========================================================================
// LAYER 1: Module Core Logic — epping_rx
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/utils/epping/src/epping_rx.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut enb_rx_dump: bool = false;
}
use __globals::enb_rx_dump;

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epping_rx(mut ctx: *mut core::ffi::c_void, mut pPacket: *mut _HTC_PACKET) {
    let mut pEpping_ctx: *mut epping_context = ((ctx) as *mut epping_context);
    let mut adapter: *mut epping_adapter_s = (((*(pEpping_ctx)).epping_adapter) as *mut epping_adapter_s);
    let mut dev: *mut net_device = (*(adapter)).dev;
    let mut status: u32 = (*(pPacket)).Status;
    let mut eid: i32 = (*(pPacket)).Endpoint;
    let mut pktSkb: *mut sk_buff = (((*(pPacket)).pPktContext) as *mut sk_buff);
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: adapter = 0x%pK eid=%d, skb=0x%pK, data=0x%pK, len=0x%x status:%d\0".as_ptr()) as *const u8), ((b"epping_rx\0".as_ptr()) as *const u8), adapter, eid, pktSkb, (*(pPacket)).pBuffer, (*(pPacket)).ActualLength, status);
    if ((status) != ((0 as u32))) {
        if ((status) != ((((9 as i32)) as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RX ERR (%d)\0".as_ptr()) as *const u8), ((b"epping_rx\0".as_ptr()) as *const u8), status);
        }
        qdf_nbuf_free(pktSkb);
        return;
    }
    if !(pktSkb).is_null() {
        if enb_rx_dump {
            epping_hex_dump(((qdf_nbuf_data(pktSkb)) as *mut core::ffi::c_void), (((*(pktSkb)).len) as i32), ((b"epping_rx\0".as_ptr()) as *const u8));
        }
        (*(pktSkb)).dev = dev;
        if (((((*((*(pktSkb)).dev)).flags) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))) {
            (*(pktSkb)).protocol = eth_type_trans(pktSkb, (*(pktSkb)).dev);
            { let __lp = ((&raw mut ((*(adapter)).stats).rx_packets)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(adapter)).stats).rx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(pktSkb)).len) as u64)); *__lp = __nv; __nv };
            qdf_net_buf_debug_release_skb(pktSkb);
            if (hdd_napi_enabled(((1 as i32)).wrapping_neg())) != 0 {
                netif_receive_skb(pktSkb);
            } else {
                netif_rx(pktSkb);
            }
            if (({ let __a: u64 = ((*(adapter)).stats).rx_packets; let __b: u64 = (((50000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u64))) {
                qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: total_rx_pkts = %lu\0".as_ptr()) as *const u8), ((b"epping_rx\0".as_ptr()) as *const u8), ((*(adapter)).stats).rx_packets);
            }
        } else {
            { let __lp = ((&raw mut ((*(adapter)).stats).rx_dropped)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            qdf_nbuf_free(pktSkb);
        }
    }
}

