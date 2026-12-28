// ===========================================================================
// LAYER 1: Module Core Logic — epping_tx
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/utils/epping/src/epping_tx.c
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
    pub static mut enb_tx_dump: bool = false;
}
use __globals::enb_tx_dump;

// source line 50
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epping_tx_dup_pkt(mut adapter: *mut epping_adapter_s, mut eid: i32, mut skb: *mut sk_buff) {
    let mut cookie: *mut epping_cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_cookie);
    let mut skb_len: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut new_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    cookie = epping_alloc_cookie((*(adapter)).pEpping_ctx);
    if (!(!(cookie).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: epping_alloc_cookie returns no resource\n\0".as_ptr()) as *const u8), ((b"epping_tx_dup_pkt\0".as_ptr()) as *const u8));
        return;
    }
    new_skb = qdf_nbuf_copy(skb);
    if (!(!(new_skb).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: qdf_nbuf_copy returns no resource\n\0".as_ptr()) as *const u8), ((b"epping_tx_dup_pkt\0".as_ptr()) as *const u8));
        epping_free_cookie((*(adapter)).pEpping_ctx, cookie);
        return;
    }
    {
        (*((((&raw mut (*(cookie)).HtcPkt)) as *mut _HTC_PACKET))).pPktContext = ((cookie) as *mut core::ffi::c_void);
        (*((((&raw mut (*(cookie)).HtcPkt)) as *mut _HTC_PACKET))).pBuffer = qdf_nbuf_data(skb);
        (*((((&raw mut (*(cookie)).HtcPkt)) as *mut _HTC_PACKET))).ActualLength = ((qdf_nbuf_len(new_skb)) as u32);
        (*((((&raw mut (*(cookie)).HtcPkt)) as *mut _HTC_PACKET))).Endpoint = eid;
        (((*((((&raw mut (*(cookie)).HtcPkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).Tag = (0 as u16);
        (((*((((&raw mut (*(cookie)).HtcPkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).Flags = (0 as u32);
        (((*((((&raw mut (*(cookie)).HtcPkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).SendFlags = (0 as u8);
    }
    {
        (*((((&raw mut (*(cookie)).HtcPkt)) as *mut _HTC_PACKET))).pNetBufContext = ((new_skb) as *mut core::ffi::c_void);
    }
    skb_len = ((qdf_nbuf_len(new_skb)) as i32);
    ret = ((htc_send_pkt((*((*(adapter)).pEpping_ctx)).HTCHandle, (((&raw mut (*(cookie)).HtcPkt)) as *mut _HTC_PACKET))) as i32);
    if ((ret) != ((0 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: htc_send_pkt failed, ret = %d\n\0".as_ptr()) as *const u8), ((b"epping_tx_dup_pkt\0".as_ptr()) as *const u8), ret);
        epping_free_cookie((*(adapter)).pEpping_ctx, cookie);
        qdf_nbuf_free(new_skb);
        return;
    }
    { let __lp = ((&raw mut ((*(adapter)).stats).tx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((skb_len) as u64)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((*(adapter)).stats).tx_packets)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    if (((({ let __a: u64 = ((((*(adapter)).stats).tx_packets).wrapping_add(((*(adapter)).stats).tx_dropped)); let __b: u64 = (((50000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u64)))) && ((((((*(adapter)).stats).tx_packets) != 0) || ((((*(adapter)).stats).tx_dropped) != 0)))) {
        epping_log_stats(adapter, ((b"epping_tx_dup_pkt\0".as_ptr()) as *const u8));
    }
}

// source line 94
unsafe extern "C" fn epping_tx_send_int(mut skb: *mut sk_buff, mut adapter: *mut epping_adapter_s) -> i32 {
    let mut eppingHdr: *mut EPPING_HEADER = ((qdf_nbuf_data(skb)) as *mut EPPING_HEADER);
    let mut eid: i32 = ((-1i128) as i32);
    let mut cookie: *mut epping_cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_cookie);
    let mut ac: u8 = (0 as u8);
    let mut ret: u32 = (0 as u32);
    let mut skb_len: i32 = 0 as i32;
    let mut tmpHdr: EPPING_HEADER = (*(eppingHdr));
    cookie = epping_alloc_cookie((*(adapter)).pEpping_ctx);
    if (!(!(cookie).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: epping_alloc_cookie returns no resource\n\0".as_ptr()) as *const u8), ((b"epping_tx_send_int\0".as_ptr()) as *const u8));
        return ((-1i128) as i32);
    }
    if enb_tx_dump {
        epping_hex_dump(((eppingHdr) as *mut core::ffi::c_void), (((*(skb)).len) as i32), ((b"epping_tx_send_int\0".as_ptr()) as *const u8));
    }
    ac = core::ptr::read_unaligned(((&raw mut (*(eppingHdr)).StreamNo_h)) as *const u8);
    eid = (*((((&raw mut (*((*(adapter)).pEpping_ctx)).EppingEndpoint)) as *mut i32)).wrapping_offset((ac) as isize));
    if ((((eid) < ((0 as i32)))) || (((eid) >= ((4 as i32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: invalid eid = %d, ac = %d\n\0".as_ptr()) as *const u8), ((b"epping_tx_send_int\0".as_ptr()) as *const u8), eid, ((ac) as i32));
        return ((-1i128) as i32);
    }
    if ((((((core::ptr::read_unaligned(((&raw mut (tmpHdr).Cmd_h)) as *const u16)) as i32)) == ((2 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (tmpHdr).Cmd_h)) as *const u16)) as i32)) == ((5 as i32))))) {
        epping_set_kperf_flag(adapter, eid, (*((((&raw mut (tmpHdr).CmdBuffer_t)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)));
    }
    {
        (*((((&raw mut (*(cookie)).HtcPkt)) as *mut _HTC_PACKET))).pPktContext = ((cookie) as *mut core::ffi::c_void);
        (*((((&raw mut (*(cookie)).HtcPkt)) as *mut _HTC_PACKET))).pBuffer = qdf_nbuf_data(skb);
        (*((((&raw mut (*(cookie)).HtcPkt)) as *mut _HTC_PACKET))).ActualLength = ((qdf_nbuf_len(skb)) as u32);
        (*((((&raw mut (*(cookie)).HtcPkt)) as *mut _HTC_PACKET))).Endpoint = eid;
        (((*((((&raw mut (*(cookie)).HtcPkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).Tag = (0 as u16);
        (((*((((&raw mut (*(cookie)).HtcPkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).Flags = (0 as u32);
        (((*((((&raw mut (*(cookie)).HtcPkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).SendFlags = (0 as u8);
    }
    {
        (*((((&raw mut (*(cookie)).HtcPkt)) as *mut _HTC_PACKET))).pNetBufContext = ((skb) as *mut core::ffi::c_void);
    }
    skb_len = (((*(skb)).len) as i32);
    ret = htc_send_pkt((*((*(adapter)).pEpping_ctx)).HTCHandle, (((&raw mut (*(cookie)).HtcPkt)) as *mut _HTC_PACKET));
    epping_log_packet(adapter, (((&raw mut (tmpHdr))) as *mut EPPING_HEADER), ((ret) as i32), ((b"epping_tx_send_int\0".as_ptr()) as *const u8));
    if ((ret) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: htc_send_pkt failed, status = %d\n\0".as_ptr()) as *const u8), ((b"epping_tx_send_int\0".as_ptr()) as *const u8), ret);
        epping_free_cookie((*(adapter)).pEpping_ctx, cookie);
        return ((-1i128) as i32);
    }
    { let __lp = ((&raw mut ((*(adapter)).stats).tx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((skb_len) as u64)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((*(adapter)).stats).tx_packets)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    if (((({ let __a: u64 = ((((*(adapter)).stats).tx_packets).wrapping_add(((*(adapter)).stats).tx_dropped)); let __b: u64 = (((50000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u64)))) && ((((((*(adapter)).stats).tx_packets) != 0) || ((((*(adapter)).stats).tx_dropped) != 0)))) {
        epping_log_stats(adapter, ((b"epping_tx_send_int\0".as_ptr()) as *const u8));
    }
    return (0 as i32);
}

// source line 163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epping_tx_timer_expire(mut adapter: *mut epping_adapter_s) {
    let mut nodrop_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: queue len: %d\n\0".as_ptr()) as *const u8), ((b"epping_tx_timer_expire\0".as_ptr()) as *const u8), qdf_nbuf_queue_len((((&raw mut (*(adapter)).nodrop_queue)) as *mut __qdf_nbuf_qhead)));
    if (!((qdf_nbuf_queue_len((((&raw mut (*(adapter)).nodrop_queue)) as *mut __qdf_nbuf_qhead))) != 0)) {
        (*(adapter)).epping_timer_state = (0 as u32);
        return;
    }
    '__kf_loop_1: while !({ let __v: *mut sk_buff = qdf_nbuf_queue_remove((((&raw mut (*(adapter)).nodrop_queue)) as *mut __qdf_nbuf_qhead)); nodrop_skb = __v; __v }).is_null() {
        htc_set_nodrop_pkt((*((*(adapter)).pEpping_ctx)).HTCHandle, ((1 as i32)) != 0);
        if (epping_tx_send_int(nodrop_skb, adapter)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: nodrop: %pK xmit fail in timer\n\0".as_ptr()) as *const u8), ((b"epping_tx_timer_expire\0".as_ptr()) as *const u8), nodrop_skb);
            qdf_nbuf_queue_insert_head((((&raw mut (*(adapter)).nodrop_queue)) as *mut __qdf_nbuf_qhead), nodrop_skb);
            break '__kf_loop_1;
        } else {
            htc_set_nodrop_pkt((*((*(adapter)).pEpping_ctx)).HTCHandle, ((0 as i32)) != 0);
            qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: nodrop: %pK xmit ok in timer\n\0".as_ptr()) as *const u8), ((b"epping_tx_timer_expire\0".as_ptr()) as *const u8), nodrop_skb);
        }
    }
    if !(nodrop_skb).is_null() {
        qdf_spin_lock_bh((((&raw mut (*(adapter)).data_lock)) as *mut qdf_spinlock), ((b"epping_tx_timer_expire\0".as_ptr()) as *const u8));
        if (((*(adapter)).epping_timer_state) != ((((1 as i32)) as u32))) {
            (*(adapter)).epping_timer_state = (((1 as i32)) as u32);
            qdf_timer_mod((((&raw mut (*(adapter)).epping_timer)) as *mut __qdf_timer_t), (1 as i32));
        }
        qdf_spin_unlock_bh((((&raw mut (*(adapter)).data_lock)) as *mut qdf_spinlock));
    } else {
        (*(adapter)).epping_timer_state = (0 as u32);
    }
}

// source line 210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epping_tx_send(mut skb: *mut sk_buff, mut adapter: *mut epping_adapter_s) -> i32 {
    let mut nodrop_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut eppingHdr: *mut EPPING_HEADER = (core::ptr::null_mut::<core::ffi::c_void>() as *mut EPPING_HEADER);
    let mut ac: u8 = 0 as u8;
    '__lbl_tx_fail: {
        ac = (0 as u8);
        eppingHdr = ((qdf_nbuf_data(skb)) as *mut EPPING_HEADER);
        if (!((((((((((((*((((&raw mut (*(eppingHdr)).Magic_h)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((170 as i32)))) && ((((((*((((&raw mut (*(eppingHdr)).Magic_h)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((85 as i32)))))) && ((((((*((((&raw mut (*(eppingHdr)).Magic_h)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((206 as i32)))))) && ((((((*((((&raw mut (*(eppingHdr)).Magic_h)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((236 as i32))))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Received non endpoint ping packets\n\0".as_ptr()) as *const u8), ((b"epping_tx_send\0".as_ptr()) as *const u8));
            qdf_nbuf_free(skb);
            return ((12 as i32)).wrapping_neg();
        }
        ac = core::ptr::read_unaligned(((&raw mut (*(eppingHdr)).StreamNo_h)) as *const u8);
        if ((((((ac) as i32)) != ((0 as i32)))) && (((((ac) as i32)) != ((1 as i32))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: ac %d is not mapped to mboxping service\n\0".as_ptr()) as *const u8), ((b"epping_tx_send\0".as_ptr()) as *const u8), ((ac) as i32));
            qdf_nbuf_free(skb);
            return ((12 as i32)).wrapping_neg();
        }
        '__kf_loop_1: while !({ let __v: *mut sk_buff = qdf_nbuf_queue_remove((((&raw mut (*(adapter)).nodrop_queue)) as *mut __qdf_nbuf_qhead)); nodrop_skb = __v; __v }).is_null() {
            htc_set_nodrop_pkt((*((*(adapter)).pEpping_ctx)).HTCHandle, ((1 as i32)) != 0);
            if (epping_tx_send_int(nodrop_skb, adapter)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: nodrop: %pK xmit fail\n\0".as_ptr()) as *const u8), ((b"epping_tx_send\0".as_ptr()) as *const u8), nodrop_skb);
                qdf_nbuf_queue_insert_head((((&raw mut (*(adapter)).nodrop_queue)) as *mut __qdf_nbuf_qhead), nodrop_skb);
                break '__lbl_tx_fail;
            } else {
                htc_set_nodrop_pkt((*((*(adapter)).pEpping_ctx)).HTCHandle, ((0 as i32)) != 0);
                qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: nodrop: %pK xmit ok\n\0".as_ptr()) as *const u8), ((b"epping_tx_send\0".as_ptr()) as *const u8), nodrop_skb);
            }
        }
        if (epping_tx_send_int(skb, adapter)) != 0 {
            break '__lbl_tx_fail;
        }
        return (0 as i32);
    } // label: tx_fail
    if (!((((((core::ptr::read_unaligned(((&raw mut (*(eppingHdr)).CmdFlags_h)) as *const u16)) as i32)) & ((4 as i32)))) != 0)) {
        qdf_nbuf_free(skb);
        { let __lp = ((&raw mut ((*(adapter)).stats).tx_dropped)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Tx skb %pK dropped, stats.tx_dropped = %ld\n\0".as_ptr()) as *const u8), ((b"epping_tx_send\0".as_ptr()) as *const u8), skb, ((*(adapter)).stats).tx_dropped);
        return ((12 as i32)).wrapping_neg();
    } else {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: nodrop: %pK queued\n\0".as_ptr()) as *const u8), ((b"epping_tx_send\0".as_ptr()) as *const u8), skb);
        qdf_nbuf_queue_add((((&raw mut (*(adapter)).nodrop_queue)) as *mut __qdf_nbuf_qhead), skb);
        qdf_spin_lock_bh((((&raw mut (*(adapter)).data_lock)) as *mut qdf_spinlock), ((b"epping_tx_send\0".as_ptr()) as *const u8));
        if (((*(adapter)).epping_timer_state) != ((((1 as i32)) as u32))) {
            (*(adapter)).epping_timer_state = (((1 as i32)) as u32);
            qdf_timer_mod((((&raw mut (*(adapter)).epping_timer)) as *mut __qdf_timer_t), (1 as i32));
        }
        qdf_spin_unlock_bh((((&raw mut (*(adapter)).data_lock)) as *mut qdf_spinlock));
    }
    return (0 as i32);
    0 as i32
}

// source line 310
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epping_tx_complete(mut ctx: *mut core::ffi::c_void, mut htc_pkt: *mut _HTC_PACKET) {
    let mut pEpping_ctx: *mut epping_context = ((ctx) as *mut epping_context);
    let mut adapter: *mut epping_adapter_s = (((*(pEpping_ctx)).epping_adapter) as *mut epping_adapter_s);
    let mut dev: *mut net_device = (*(adapter)).dev;
    let mut status: u32 = 0 as u32;
    let mut eid: i32 = 0 as i32;
    let mut pktSkb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cookie: *mut epping_cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_cookie);
    let mut flushing: bool = ((0 as i32)) != 0;
    let mut skb_queue: __qdf_nbuf_qhead = core::mem::zeroed::<__qdf_nbuf_qhead>();
    if (!(!(htc_pkt).is_null())) {
        return;
    }
    qdf_nbuf_queue_init((((&raw mut (skb_queue))) as *mut __qdf_nbuf_qhead));
    qdf_spin_lock_bh((((&raw mut (*(adapter)).data_lock)) as *mut qdf_spinlock), ((b"epping_tx_complete\0".as_ptr()) as *const u8));
    status = (*(htc_pkt)).Status;
    eid = (*(htc_pkt)).Endpoint;
    pktSkb = (((*(htc_pkt)).pNetBufContext) as *mut sk_buff);
    cookie = (((*(htc_pkt)).pPktContext) as *mut epping_cookie);
    if (!(!(pktSkb).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL skb from hc packet\0".as_ptr()) as *const u8), ((b"epping_tx_complete\0".as_ptr()) as *const u8));
        {
            {
            }
        }
    } else {
        if (((*(htc_pkt)).pBuffer) != (qdf_nbuf_data(pktSkb))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: htc_pkt buffer not equal to skb->data\0".as_ptr()) as *const u8), ((b"epping_tx_complete\0".as_ptr()) as *const u8));
            {
                {
                }
            }
        }
        qdf_nbuf_queue_add((((&raw mut (skb_queue))) as *mut __qdf_nbuf_qhead), pktSkb);
        if (((0 as u32)) == (status)) {
            if (((((*(htc_pkt)).ActualLength) as u64)) != (qdf_nbuf_len(pktSkb))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: htc_pkt length not equal to skb->len\0".as_ptr()) as *const u8), ((b"epping_tx_complete\0".as_ptr()) as *const u8));
                {
                    {
                    }
                }
            }
        }
    }
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s skb=%pK data=%pK len=0x%x eid=%d \0".as_ptr()) as *const u8), ((b"epping_tx_complete\0".as_ptr()) as *const u8), pktSkb, (*(htc_pkt)).pBuffer, (*(htc_pkt)).ActualLength, eid);
    if (((0 as u32)) != (status)) {
        if ((status) == ((((9 as i32)) as u32))) {
            flushing = ((1 as i32)) != 0;
        }
        if ((status) != ((((1 as i32)) as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s() -TX ERROR, status: 0x%x\0".as_ptr()) as *const u8), ((b"epping_tx_complete\0".as_ptr()) as *const u8), status);
        }
    } else {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: OK\n\0".as_ptr()) as *const u8), ((b"epping_tx_complete\0".as_ptr()) as *const u8));
        flushing = ((0 as i32)) != 0;
    }
    epping_free_cookie((*(adapter)).pEpping_ctx, cookie);
    qdf_spin_unlock_bh((((&raw mut (*(adapter)).data_lock)) as *mut qdf_spinlock));
    '__kf_loop_1: while (qdf_nbuf_queue_len((((&raw mut (skb_queue))) as *mut __qdf_nbuf_qhead))) != 0 {
        pktSkb = qdf_nbuf_queue_remove((((&raw mut (skb_queue))) as *mut __qdf_nbuf_qhead));
        if (!(!(pktSkb).is_null())) {
            break '__kf_loop_1;
        }
        qdf_nbuf_tx_free(pktSkb, (1 as i32));
        { let __lp = ((&raw mut (*(pEpping_ctx)).total_tx_acks)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    if (!(flushing)) {
        netif_wake_queue(dev);
    }
}

