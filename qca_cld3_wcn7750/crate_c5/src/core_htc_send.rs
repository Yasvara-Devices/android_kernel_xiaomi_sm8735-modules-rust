// ===========================================================================
// LAYER 1: Module Core Logic — htc_send
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/htc/htc_send.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_htc_get_tx_queue_depth: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad htc_get_tx_queue_depth ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_htc_send_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad htc_send_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_htc_send_data_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad htc_send_data_pkt ; .previous");

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_dump_counter_info(mut HTCHandle: *mut opaque_htc_handle) {
    let mut target: *mut _HTC_TARGET = ((HTCHandle) as *mut _HTC_TARGET);
    if (!(!(target).is_null())) {
        return;
    }
    {
        if ((((debug_htc).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: \n%s: ce_send_cnt = %d, TX_comp_cnt = %d\n\0".as_ptr()) as *const u8), ((b"htc_dump_counter_info\0".as_ptr()) as *const u8), ((b"htc_dump_counter_info\0".as_ptr()) as *const u8), (*(target)).ce_send_cnt, (*(target)).TX_comp_cnt);
        }
    }
}

// source line 82
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_get_tx_queue_depth(mut htc_handle: *mut opaque_htc_handle, mut endpoint_id: i32) -> i32 {
    let mut target: *mut _HTC_TARGET = ((htc_handle) as *mut _HTC_TARGET);
    let mut endpoint: *mut _HTC_ENDPOINT = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset((endpoint_id) as isize))) as *mut _HTC_ENDPOINT);
    return (*((((&raw mut (*(endpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).Depth;
}

// source line 91
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_get_control_endpoint_tx_host_credits(mut HTCHandle: *mut opaque_htc_handle, mut credits: *mut i32) {
    let mut target: *mut _HTC_TARGET = ((HTCHandle) as *mut _HTC_TARGET);
    let mut pEndpoint: *mut _HTC_ENDPOINT = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_ENDPOINT);
    let mut i: i32 = 0 as i32;
    if (((!(!(credits).is_null()))) || ((!(!(target).is_null())))) {
        {
            if ((((debug_htc).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: invalid args\0".as_ptr()) as *const u8), ((b"htc_get_control_endpoint_tx_host_credits\0".as_ptr()) as *const u8), ((b"htc_get_control_endpoint_tx_host_credits\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    (*(credits)) = (0 as i32);
    qdf_spin_lock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock), ((b"htc_get_control_endpoint_tx_host_credits\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
            pEndpoint = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset((i) as isize))) as *mut _HTC_ENDPOINT);
            if (((((*(pEndpoint)).service_id) as i32)) == ((256 as i32))) {
                (*(credits)) = (*(pEndpoint)).TxCredits;
                break '__kf_loop_1;
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
}

// source line 115
#[inline(always)]
unsafe extern "C" fn restore_tx_packet(mut target: *mut _HTC_TARGET, mut pPacket: *mut _HTC_PACKET) {
    let mut netbuf: *mut sk_buff = (((*(pPacket)).pNetBufContext) as *mut sk_buff);
    if ((((((*(pPacket)).PktInfo).AsTx).Flags) & ((((1 as i32)) as u32)))) != 0 {
        qdf_nbuf_unmap((*(target)).osdev, netbuf, (((1 as i32)) as u32));
        { let __lp = ((&raw mut (((*(pPacket)).PktInfo).AsTx).Flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u32))); *__lp = __nv; __nv };
    }
    if ((((((*(pPacket)).PktInfo).AsTx).Flags) & ((((2 as i32)) as u32)))) != 0 {
        qdf_nbuf_pull_head(netbuf, (8u64));
        { let __lp = ((&raw mut (((*(pPacket)).PktInfo).AsTx).Flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u32))); *__lp = __nv; __nv };
    }
}

// source line 131
unsafe extern "C" fn send_packet_completion(mut target: *mut _HTC_TARGET, mut pPacket: *mut _HTC_PACKET) {
    let mut pEndpoint: *mut _HTC_ENDPOINT = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset(((*(pPacket)).Endpoint) as isize))) as *mut _HTC_ENDPOINT);
    let mut EpTxComplete: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut _HTC_PACKET)> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut _HTC_PACKET)>::None);
    if ((((((((*(pPacket)).PktInfo).AsTx).Flags) & ((((1 as i32)) as u32)))) != 0) && ((!((*(pEndpoint)).TxCreditFlowEnabled)))) {
        { let __lp = ((&raw mut (*(target)).nbuf_nfc_unmap_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    restore_tx_packet(target, pPacket);
    if ((!((*(target)).hif_dev).is_null()) && ((hif_get_target_status((*(target)).hif_dev)) != 0)) {
        htc_free_control_tx_packet(target, pPacket);
        return;
    }
    {
        if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HTC calling ep %d send complete callback on packet %pK\n\0".as_ptr()) as *const u8), ((b"send_packet_completion\0".as_ptr()) as *const u8), (*(pEndpoint)).Id, pPacket);
        }
    }
    EpTxComplete = ((*(pEndpoint)).EpCallBacks).EpTxComplete;
    if (EpTxComplete).is_some() {
        ((EpTxComplete).unwrap_unchecked())(((*(pEndpoint)).EpCallBacks).pContext, pPacket);
    } else {
        qdf_nbuf_free((((*(pPacket)).pPktContext) as *mut sk_buff));
    }
}

// source line 174
unsafe extern "C" fn log_packet_info(mut target: *mut _HTC_TARGET, mut pPacket: *mut _HTC_PACKET) {
    let mut pEndpoint: *mut _HTC_ENDPOINT = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset(((*(pPacket)).Endpoint) as isize))) as *mut _HTC_ENDPOINT);
    let mut ep_log_pkt: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut _HTC_PACKET)> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut _HTC_PACKET)>::None);
    let mut netbuf: *mut sk_buff = (((*(pPacket)).pNetBufContext) as *mut sk_buff);
    ep_log_pkt = ((*(pEndpoint)).EpCallBacks).ep_log_pkt;
    if (ep_log_pkt).is_some() {
        qdf_nbuf_pull_head(netbuf, (8u64));
        ((ep_log_pkt).unwrap_unchecked())(((*(pEndpoint)).EpCallBacks).pContext, pPacket);
        qdf_nbuf_push_head(netbuf, (8u64));
    }
}

// source line 195
#[inline(always)]
unsafe extern "C" fn htc_inc_htt_runtime_cnt(mut target: *mut _HTC_TARGET) {
    qdf_atomic_inc((((&raw mut (*(target)).htc_htt_runtime_cnt)) as *mut atomic_t));
}

// source line 210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_send_complete_check_cleanup(mut context: *mut core::ffi::c_void) {
    let mut pEndpoint: *mut _HTC_ENDPOINT = ((context) as *mut _HTC_ENDPOINT);
    htc_send_complete_check(pEndpoint, (1 as i32));
}

// source line 217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn allocate_htc_bundle_packet(mut target: *mut _HTC_TARGET) -> *mut _HTC_PACKET {
    let mut pPacket: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    let mut pQueueSave: *mut _HTC_PACKET_QUEUE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET_QUEUE);
    let mut netbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    qdf_spin_lock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock), ((b"allocate_htc_bundle_packet\0".as_ptr()) as *const u8));
    if (!(!((*(target)).pBundleFreeList).is_null())) {
        qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
        netbuf = qdf_nbuf_alloc_fl((core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device), (((((((*(target)).MaxMsgsPerHTCBundle) as i32)).wrapping_mul((*(target)).TargetCreditSize))) as u64), (0 as i32), (4 as i32), (0 as i32), ((b"allocate_htc_bundle_packet\0".as_ptr()) as *const u8), (((228 as i32)) as u32));
        if (!(!(netbuf).is_null())) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_send.c\0".as_ptr()) as *mut u8), (229 as i32), ((b"netbuf\0".as_ptr()) as *mut u8)) };
        }
        if (!(!(netbuf).is_null())) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
        }
        pPacket = ((__qdf_mem_malloc((112u64), ((b"allocate_htc_bundle_packet\0".as_ptr()) as *const u8), (((232 as i32)) as u32))) as *mut _HTC_PACKET);
        if (!(!(pPacket).is_null())) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_send.c\0".as_ptr()) as *mut u8), (233 as i32), ((b"pPacket\0".as_ptr()) as *mut u8)) };
        }
        if (!(!(pPacket).is_null())) {
            qdf_nbuf_free(netbuf);
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
        }
        pQueueSave = ((__qdf_mem_malloc((24u64), ((b"allocate_htc_bundle_packet\0".as_ptr()) as *const u8), (((238 as i32)) as u32))) as *mut _HTC_PACKET_QUEUE);
        if (!(!(pQueueSave).is_null())) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_send.c\0".as_ptr()) as *mut u8), (239 as i32), ((b"pQueueSave\0".as_ptr()) as *mut u8)) };
        }
        if (!(!(pQueueSave).is_null())) {
            qdf_nbuf_free(netbuf);
            __qdf_mem_free(((pPacket) as *mut core::ffi::c_void));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
        }
        {
            {
                (*((((&raw mut (*(pQueueSave)).QueueHead)) as *mut _DL_LIST))).pPrev = (((&raw mut (*(pQueueSave)).QueueHead)) as *mut _DL_LIST);
                (*((((&raw mut (*(pQueueSave)).QueueHead)) as *mut _DL_LIST))).pNext = (((&raw mut (*(pQueueSave)).QueueHead)) as *mut _DL_LIST);
            }
            (*(pQueueSave)).Depth = (0 as i32);
        }
        (*(pPacket)).pContext = ((pQueueSave) as *mut core::ffi::c_void);
        {
            (*(pPacket)).pNetBufContext = ((netbuf) as *mut core::ffi::c_void);
        }
        (*(pPacket)).pBuffer = qdf_nbuf_data(netbuf);
        (*(pPacket)).BufferLength = ((qdf_nbuf_len(netbuf)) as u32);
        (*(pPacket)).netbufOrigHeadRoom = qdf_nbuf_headroom(netbuf);
        return pPacket;
    }
    pPacket = (*(target)).pBundleFreeList;
    if (!(!(pPacket).is_null())) {
        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_send.c\0".as_ptr()) as *mut u8), (260 as i32), ((b"pPacket\0".as_ptr()) as *mut u8)) };
    }
    if (!(!(pPacket).is_null())) {
        qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    }
    (*(target)).pBundleFreeList = ((((*(pPacket)).ListLink).pNext) as *mut _HTC_PACKET);
    qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
    ((*(pPacket)).ListLink).pNext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _DL_LIST);
    return pPacket;
}

// source line 272
#[unsafe(no_mangle)]
pub unsafe extern "C" fn free_htc_bundle_packet(mut target: *mut _HTC_TARGET, mut pPacket: *mut _HTC_PACKET) {
    let mut curentHeadRoom: u32 = 0 as u32;
    let mut netbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut pQueueSave: *mut _HTC_PACKET_QUEUE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET_QUEUE);
    netbuf = (((*(pPacket)).pNetBufContext) as *mut sk_buff);
    if (!(!(netbuf).is_null())) {
        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_send.c\0".as_ptr()) as *mut u8), (279 as i32), ((b"netbuf\0".as_ptr()) as *mut u8)) };
    }
    if (!(!(netbuf).is_null())) {
        {
            if ((((debug_htc).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: \n%s: Invalid netbuf in HTC Packet\n\0".as_ptr()) as *const u8), ((b"free_htc_bundle_packet\0".as_ptr()) as *const u8), ((b"free_htc_bundle_packet\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    curentHeadRoom = qdf_nbuf_headroom(netbuf);
    qdf_nbuf_pull_head(netbuf, (((((*(pPacket)).netbufOrigHeadRoom).wrapping_sub(curentHeadRoom))) as u64));
    qdf_nbuf_trim_tail(netbuf, qdf_nbuf_len(netbuf));
    (*(pPacket)).pBuffer = qdf_nbuf_data(netbuf);
    (*(pPacket)).BufferLength = ((qdf_nbuf_len(netbuf)) as u32);
    pQueueSave = (((*(pPacket)).pContext) as *mut _HTC_PACKET_QUEUE);
    if core::hint::unlikely((!(!(pQueueSave).is_null()))) {
        {
            if ((((debug_htc).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: \n%s: Invalid pQueueSave in HTC Packet\n\0".as_ptr()) as *const u8), ((b"free_htc_bundle_packet\0".as_ptr()) as *const u8), ((b"free_htc_bundle_packet\0".as_ptr()) as *const u8));
            }
        }
        if (!(!(pQueueSave).is_null())) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_send.c\0".as_ptr()) as *mut u8), (307 as i32), ((b"pQueueSave\0".as_ptr()) as *mut u8)) };
        }
    } else {
        {
            (*((((&raw mut (*(pQueueSave)).QueueHead)) as *mut _DL_LIST))).pPrev = (((&raw mut (*(pQueueSave)).QueueHead)) as *mut _DL_LIST);
            (*((((&raw mut (*(pQueueSave)).QueueHead)) as *mut _DL_LIST))).pNext = (((&raw mut (*(pQueueSave)).QueueHead)) as *mut _DL_LIST);
        }
        (*(pQueueSave)).Depth = (0 as i32);
    }
    qdf_spin_lock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock), ((b"free_htc_bundle_packet\0".as_ptr()) as *const u8));
    if (!(!((*(target)).pBundleFreeList).is_null())) {
        (*(target)).pBundleFreeList = pPacket;
        ((*(pPacket)).ListLink).pNext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _DL_LIST);
    } else {
        ((*(pPacket)).ListLink).pNext = (((*(target)).pBundleFreeList) as *mut _DL_LIST);
        (*(target)).pBundleFreeList = pPacket;
    }
    qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
}

// source line 366
#[inline(always)]
unsafe extern "C" fn htc_issue_tx_bundle_stats_inc(mut target: *mut _HTC_TARGET) {
}

// source line 693
unsafe extern "C" fn htc_tx_pad_credit_avail(mut ep: *mut _HTC_ENDPOINT) -> i32 {
    return (1 as i32);
}

// source line 703
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_handle_extra_tx_credit(mut ep: *mut _HTC_ENDPOINT, mut p_last_htc_pkt: *mut _HTC_PACKET, mut p_last_pkt_bundle_buffer: *mut u8, mut p_bundle_buffer: *mut *mut u8, mut tot_data_len: i32) -> bool {
    return ((0 as i32)) != 0;
}

// source line 727
unsafe extern "C" fn htc_issue_packets(mut target: *mut _HTC_TARGET, mut pEndpoint: *mut _HTC_ENDPOINT, mut pPktQueue: *mut _HTC_PACKET_QUEUE) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut netbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut pPacket: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    let mut payloadLen: u16 = 0 as u16;
    let mut pHtcHdr: *mut _HTC_FRAME_HDR = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_FRAME_HDR);
    let mut data_attr: u32 = (0 as u32);
    let mut bus_type: i32 = 0 as i32;
    let mut ret: u32 = 0 as u32;
    let mut rt_put: bool = ((0 as i32)) != 0;
    let mut used_extra_tx_credit: bool = ((0 as i32)) != 0;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut update_ep_padding_credit: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> i32> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> i32>::None);
    let mut ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rt_put_in_resp: bool = false;
    let mut sys_state: i32 = (0 as i32);
    update_ep_padding_credit = ((*(pEndpoint)).EpCallBacks).ep_padding_credit_update;
    bus_type = hif_get_bus_type((*(target)).hif_dev);
    {
        if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: +htc_issue_packets: Queue: %pK, Pkts %d\n\0".as_ptr()) as *const u8), ((b"htc_issue_packets\0".as_ptr()) as *const u8), pPktQueue, (*(pPktQueue)).Depth);
        }
    }
    '__kf_loop_1: while ((1 as i32)) != 0 {
        rt_put_in_resp = ((0 as i32)) != 0;
        if (((*(pEndpoint)).EpCallBacks).ep_padding_credit_update).is_some() {
            if ((htc_tx_pad_credit_avail(pEndpoint)) < ((1 as i32))) {
                status = (((16 as i32)) as u32);
                break '__kf_loop_1;
            }
        }
        pPacket = htc_packet_dequeue(pPktQueue);
        if (!(!(pPacket).is_null())) {
            break '__kf_loop_1;
        }
        netbuf = (((*(pPacket)).pNetBufContext) as *mut sk_buff);
        if (!(!(netbuf).is_null())) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_send.c\0".as_ptr()) as *mut u8), (796 as i32), ((b"netbuf\0".as_ptr()) as *mut u8)) };
        }
        if (*(pEndpoint)).TxCreditFlowEnabled {
            payloadLen = (((*(pPacket)).ActualLength) as u16);
            pHtcHdr = ((qdf_nbuf_get_frag_vaddr(netbuf, (0 as i32))) as *mut _HTC_FRAME_HDR);
            if core::hint::unlikely((!(!(pHtcHdr).is_null()))) {
                {
                    if ((((debug_htc).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s Invalid pHtcHdr\n\0".as_ptr()) as *const u8), ((b"htc_issue_packets\0".as_ptr()) as *const u8), ((b"htc_issue_packets\0".as_ptr()) as *const u8));
                    }
                }
                if (!(!(pHtcHdr).is_null())) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_send.c\0".as_ptr()) as *mut u8), (811 as i32), ((b"pHtcHdr\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = ((&raw mut (*(pEndpoint)).TxCredits)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((((*(pPacket)).PktInfo).AsTx).CreditsUsed); *__lp = __nv; __nv };
                status = (((16 as i32)) as u32);
                break '__kf_loop_1;
            }
            (*(((pHtcHdr) as *mut u32))) = ((((((((((((payloadLen) as i32)) << (((16 as i32)) as u32))) as u32)) & ((4294901760 as u32)))) | ((((((((((((*(pPacket)).PktInfo).AsTx).SendFlags) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))) as u32)))) | ((((((*(pPacket)).Endpoint) & ((255 as i32)))) as u32)));
            (*((((pHtcHdr) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) = (((((((((*(pPacket)).PktInfo).AsTx).SeqNo) << (((8 as i32)) as u32))) & ((65280 as i32)))) as u32);
            ret = qdf_nbuf_map((*(target)).osdev, (((*(pPacket)).pNetBufContext) as *mut sk_buff), (((1 as i32)) as u32));
            if ((ret) != ((0 as u32))) {
                {
                    if ((((debug_htc).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s nbuf Map Fail Endpnt %pK\n\0".as_ptr()) as *const u8), ((b"htc_issue_packets\0".as_ptr()) as *const u8), ((b"htc_issue_packets\0".as_ptr()) as *const u8), pEndpoint);
                    }
                }
                {
                    dl_list_insert_head((((&raw mut (*(pPktQueue)).QueueHead)) as *mut _DL_LIST), (((&raw mut (*(pPacket)).ListLink)) as *mut _DL_LIST));
                    { let __lp = ((&raw mut (*(pPktQueue)).Depth)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
                status = (((16 as i32)) as u32);
                break '__kf_loop_1;
            }
            { let __lp = ((&raw mut (((*(pPacket)).PktInfo).AsTx).Flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
        }
        if (!((*(pEndpoint)).async_update)) {
            qdf_spin_lock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock), ((b"htc_issue_packets\0".as_ptr()) as *const u8));
        }
        {
            dl_list_insert_tail((((&raw mut (*((((&raw mut (*(pEndpoint)).TxLookupQueue)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST), (((&raw mut (*(pPacket)).ListLink)) as *mut _DL_LIST));
            { let __lp = ((&raw mut (*((((&raw mut (*(pEndpoint)).TxLookupQueue)) as *mut _HTC_PACKET_QUEUE))).Depth)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        { let __lp = ((&raw mut (*(pEndpoint)).ul_outstanding_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if (!((*(pEndpoint)).async_update)) {
            qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
            hif_send_complete_check((*(target)).hif_dev, (*(pEndpoint)).UL_PipeID, (0 as i32));
        }
        if (((((((*(pPacket)).PktInfo).AsTx).Tag) as i32)) == ((15 as i32))) {
            sys_state = hif_system_pm_get_state((*(target)).hif_dev);
            hif_system_pm_set_state_suspending((*(target)).hif_dev);
        }
        htc_packet_set_magic_cookie(pPacket, (3735928559 as u32));
        if (((((((*(pPacket)).PktInfo).AsTx).Tag) as i32)) == ((13 as i32))) {
            rt_put = ((1 as i32)) != 0;
        } else {
            if (((((((*(pPacket)).PktInfo).AsTx).Tag) as i32)) == ((14 as i32))) {
                rt_put_in_resp = ((1 as i32)) != 0;
                htc_inc_htt_runtime_cnt(target);
            }
        }
        buf = qdf_nbuf_get_frag_vaddr(netbuf, (0 as i32));
        used_extra_tx_credit = htc_handle_extra_tx_credit(pEndpoint, pPacket, buf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8), (((((((*(pPacket)).ActualLength) as u64)).wrapping_add((8u64)))) as i32));
        status = hif_send_head((*(target)).hif_dev, (*(pEndpoint)).UL_PipeID, (((*(pEndpoint)).Id) as u32), (((((8u64)).wrapping_add((((*(pPacket)).ActualLength) as u64)))) as u32), netbuf, data_attr);
        if ((status) != ((0 as u32))) {
            if rt_put_in_resp {
                htc_dec_return_htt_runtime_cnt(((((target) as *mut core::ffi::c_void)) as *mut opaque_htc_handle));
            }
            if (((((((*(pPacket)).PktInfo).AsTx).Tag) as i32)) == ((15 as i32))) {
                __hif_system_pm_set_state((*(target)).hif_dev, ((sys_state) as u32));
            }
            if (((*(pEndpoint)).EpCallBacks).ep_padding_credit_update).is_some() {
                if used_extra_tx_credit {
                    ctx = ((*(pEndpoint)).EpCallBacks).pContext;
                    ((update_ep_padding_credit).unwrap_unchecked())(ctx, (1 as i32));
                }
            }
        }
        htc_issue_tx_bundle_stats_inc(target);
        { let __lp = ((&raw mut (*(target)).ce_send_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __lp = ((&raw mut (*(pEndpoint)).htc_send_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if core::hint::unlikely((((0 as u32)) != (status))) {
            if ((status) != ((((1 as i32)) as u32))) {
                {
                    if ((((debug_htc).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hif_send Failed status:%d\n\0".as_ptr()) as *const u8), ((b"htc_issue_packets\0".as_ptr()) as *const u8), status);
                    }
                }
            } else {
                if (*(target)).htc_pkt_dbg {
                    if (((*(pEndpoint)).num_requeues_warn) > ((((5 as i32)) as u32))) {
                        hif_print_napi_stats((*(target)).hif_dev);
                    }
                }
            }
            if (*(pEndpoint)).TxCreditFlowEnabled {
                qdf_nbuf_unmap((*(target)).osdev, (((*(pPacket)).pNetBufContext) as *mut sk_buff), (((1 as i32)) as u32));
                { let __lp = ((&raw mut (((*(pPacket)).PktInfo).AsTx).Flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u32))); *__lp = __nv; __nv };
            }
            if (!((*(pEndpoint)).async_update)) {
                qdf_spin_lock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock), ((b"htc_issue_packets\0".as_ptr()) as *const u8));
            }
            { let __lp = ((&raw mut (*(target)).ce_send_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            { let __lp = ((&raw mut (*(pEndpoint)).htc_send_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            { let __lp = ((&raw mut (*(pEndpoint)).ul_outstanding_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            {
                dl_list_remove((((&raw mut (*(pPacket)).ListLink)) as *mut _DL_LIST));
                { let __lp = ((&raw mut (*((((&raw mut (*(pEndpoint)).TxLookupQueue)) as *mut _HTC_PACKET_QUEUE))).Depth)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            }
            htc_packet_set_magic_cookie(pPacket, (0 as u32));
            {
                dl_list_insert_head((((&raw mut (*(pPktQueue)).QueueHead)) as *mut _DL_LIST), (((&raw mut (*(pPacket)).ListLink)) as *mut _DL_LIST));
                { let __lp = ((&raw mut (*(pPktQueue)).Depth)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            if (!((*(pEndpoint)).async_update)) {
                qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
            }
            break '__kf_loop_1;
        }
        if rt_put {
            hif_rtpm_put((((4 as i32)) as u8), (((3 as i32)) as u32));
            rt_put = ((0 as i32)) != 0;
        }
    }
    if core::hint::unlikely((((0 as u32)) != (status))) {
        {
            let mut pTemp: *mut _DL_LIST = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _DL_LIST);
            {
                pTemp = (*((((&raw mut (*(pPktQueue)).QueueHead)) as *mut _DL_LIST))).pNext;
            }
            '__kf_loop_2: while ((pTemp) != ((((&raw mut (*(pPktQueue)).QueueHead)) as *mut _DL_LIST))) {
                {
                    pPacket = { {
}
(((((((pTemp) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut _HTC_PACKET) };
                }
                {
                    pTemp = (*(pTemp)).pNext;
                }
                {
                    { let __lp = ((&raw mut (*(pEndpoint)).TxCredits)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((((*(pPacket)).PktInfo).AsTx).CreditsUsed); *__lp = __nv; __nv };
                }
            }
        }
        if ((((((status) == ((((1 as i32)) as u32)))) && ((((*(pEndpoint)).num_requeues_warn) > ((((5 as i32)) as u32)))))) || (((status) != ((((1 as i32)) as u32))))) {
            qdf_trace_msg((((61 as i32)) as u32), (((4 as i32)) as u32), ((b"failed pkt:0x%pK status:%d endpoint:%d\0".as_ptr()) as *const u8), pPacket, status, (*(pEndpoint)).Id);
        }
    }
    {
        if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: -htc_issue_packets\n\0".as_ptr()) as *const u8), ((b"htc_issue_packets\0".as_ptr()) as *const u8));
        }
    }
    return status;
}

// source line 1006
unsafe extern "C" fn extract_htc_pm_packets(mut endpoint: *mut _HTC_ENDPOINT, mut queue: *mut _HTC_PACKET_QUEUE) {
    let mut packet: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    if (((((*(endpoint)).service_id) as i32)) != ((256 as i32))) {
        return;
    }
    {
        let mut pTemp: *mut _DL_LIST = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _DL_LIST);
        {
            pTemp = (*((((&raw mut ((*(endpoint)).TxQueue).QueueHead)) as *mut _DL_LIST))).pNext;
        }
        '__kf_loop_1: while ((pTemp) != ((((&raw mut ((*(endpoint)).TxQueue).QueueHead)) as *mut _DL_LIST))) {
            {
                packet = { {
}
(((((((pTemp) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut _HTC_PACKET) };
            }
            {
                pTemp = (*(pTemp)).pNext;
            }
            {
                if (((((((*(packet)).PktInfo).AsTx).Tag) as i32)) == ((12 as i32))) {
                    {
                        dl_list_remove((((&raw mut (*(packet)).ListLink)) as *mut _DL_LIST));
                        { let __lp = ((&raw mut (*((((&raw mut (*(endpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).Depth)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    }
                    {
                        dl_list_insert_tail((((&raw mut (*(queue)).QueueHead)) as *mut _DL_LIST), (((&raw mut (*(packet)).ListLink)) as *mut _DL_LIST));
                        { let __lp = ((&raw mut (*(queue)).Depth)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                }
            }
        }
    }
}

// source line 1032
unsafe extern "C" fn queue_htc_pm_packets(mut endpoint: *mut _HTC_ENDPOINT, mut queue: *mut _HTC_PACKET_QUEUE) {
    if (((((*(endpoint)).service_id) as i32)) != ((256 as i32))) {
        return;
    }
    {
        dl_list_transfer_items_to_head((((&raw mut (*((((&raw mut (*(endpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST), (((&raw mut (*(queue)).QueueHead)) as *mut _DL_LIST));
        { let __lp = ((&raw mut (*((((&raw mut (*(endpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).Depth)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((*(queue)).Depth); *__lp = __nv; __nv };
        (*(queue)).Depth = (0 as i32);
    }
}

// source line 1049
#[inline(always)]
unsafe extern "C" fn htc_dec_wmi_runtime_cnt(mut target: *mut _HTC_TARGET, mut rtpm_code: u8) {
    if ((((rtpm_code) as i32)) == ((2 as i32))) {
        qdf_atomic_dec((((&raw mut (*(target)).htc_wmi_runtime_cnt)) as *mut atomic_t));
    }
}

// source line 1063
#[inline(always)]
unsafe extern "C" fn htc_inc_wmi_runtime_cnt(mut target: *mut _HTC_TARGET, mut rtpm_code: u8) {
    if ((((rtpm_code) as i32)) == ((2 as i32))) {
        qdf_atomic_inc((((&raw mut (*(target)).htc_wmi_runtime_cnt)) as *mut atomic_t));
    }
}

// source line 1110
unsafe extern "C" fn htc_send_pkts_get_rtpm_id(mut service_id: u16) -> u32 {
    if ((((service_id) as i32)) == ((768 as i32))) {
        return (((3 as i32)) as u32);
    } else {
        return (((2 as i32)) as u32);
    }
    0 as u32
}

// source line 1128
unsafe extern "C" fn extract_htc_system_resume_pkts(mut endpoint: *mut _HTC_ENDPOINT, mut queue: *mut _HTC_PACKET_QUEUE) {
    let mut packet: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    if (((((*(endpoint)).service_id) as i32)) != ((256 as i32))) {
        return;
    }
    {
        let mut pTemp: *mut _DL_LIST = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _DL_LIST);
        {
            pTemp = (*((((&raw mut ((*(endpoint)).TxQueue).QueueHead)) as *mut _DL_LIST))).pNext;
        }
        '__kf_loop_1: while ((pTemp) != ((((&raw mut ((*(endpoint)).TxQueue).QueueHead)) as *mut _DL_LIST))) {
            {
                packet = { {
}
(((((((pTemp) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut _HTC_PACKET) };
            }
            {
                pTemp = (*(pTemp)).pNext;
            }
            {
                if (((((((*(packet)).PktInfo).AsTx).Tag) as i32)) == ((16 as i32))) {
                    {
                        dl_list_remove((((&raw mut (*(packet)).ListLink)) as *mut _DL_LIST));
                        { let __lp = ((&raw mut (*((((&raw mut (*(endpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).Depth)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    }
                    {
                        dl_list_insert_tail((((&raw mut (*(queue)).QueueHead)) as *mut _DL_LIST), (((&raw mut (*(packet)).ListLink)) as *mut _DL_LIST));
                        { let __lp = ((&raw mut (*(queue)).Depth)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                }
            }
        }
    }
}

// source line 1164
unsafe extern "C" fn get_htc_send_packets_credit_based(mut target: *mut _HTC_TARGET, mut pEndpoint: *mut _HTC_ENDPOINT, mut pQueue: *mut _HTC_PACKET_QUEUE) {
    let mut creditsRequired: i32 = 0 as i32;
    let mut remainder: i32 = 0 as i32;
    let mut sendFlags: u8 = 0 as u8;
    let mut pPacket: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    let mut transferLength: u32 = 0 as u32;
    let mut tx_queue: *mut _HTC_PACKET_QUEUE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET_QUEUE);
    let mut pm_queue: _HTC_PACKET_QUEUE = core::mem::zeroed::<_HTC_PACKET_QUEUE>();
    let mut do_pm_get: bool = ((0 as i32)) != 0;
    let mut rtpm_code: u32 = (0 as u32);
    let mut ret: i32 = 0 as i32;
    let mut sys_pm_queue: _HTC_PACKET_QUEUE = core::mem::zeroed::<_HTC_PACKET_QUEUE>();
    let mut sys_pm_check: bool = ((0 as i32)) != 0;
    {
        if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: +get_htc_send_packets_credit_based\n\0".as_ptr()) as *const u8), ((b"get_htc_send_packets_credit_based\0".as_ptr()) as *const u8));
        }
    }
    {
        {
            (*((((&raw mut (*((((&raw mut (pm_queue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST))).pPrev = (((&raw mut (*((((&raw mut (pm_queue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST);
            (*((((&raw mut (*((((&raw mut (pm_queue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST))).pNext = (((&raw mut (*((((&raw mut (pm_queue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST);
        }
        (*((((&raw mut (pm_queue))) as *mut _HTC_PACKET_QUEUE))).Depth = (0 as i32);
    }
    extract_htc_pm_packets(pEndpoint, (((&raw mut (pm_queue))) as *mut _HTC_PACKET_QUEUE));
    if (((*((((&raw mut (pm_queue))) as *mut _HTC_PACKET_QUEUE))).Depth) == ((0 as i32))) {
        do_pm_get = ((1 as i32)) != 0;
        {
            {
                (*((((&raw mut (*((((&raw mut (sys_pm_queue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST))).pPrev = (((&raw mut (*((((&raw mut (sys_pm_queue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST);
                (*((((&raw mut (*((((&raw mut (sys_pm_queue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST))).pNext = (((&raw mut (*((((&raw mut (sys_pm_queue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST);
            }
            (*((((&raw mut (sys_pm_queue))) as *mut _HTC_PACKET_QUEUE))).Depth = (0 as i32);
        }
        extract_htc_system_resume_pkts(pEndpoint, (((&raw mut (sys_pm_queue))) as *mut _HTC_PACKET_QUEUE));
        if (((*((((&raw mut (sys_pm_queue))) as *mut _HTC_PACKET_QUEUE))).Depth) == ((0 as i32))) {
            tx_queue = (((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE);
            sys_pm_check = ((1 as i32)) != 0;
        } else {
            tx_queue = (((&raw mut (sys_pm_queue))) as *mut _HTC_PACKET_QUEUE);
        }
    } else {
        tx_queue = (((&raw mut (pm_queue))) as *mut _HTC_PACKET_QUEUE);
    }
    '__kf_loop_1: while ((1 as i32)) != 0 {
        if do_pm_get {
            rtpm_code = htc_send_pkts_get_rtpm_id((*(pEndpoint)).service_id);
            ret = ((hif_rtpm_get((0 as u8), rtpm_code)) as i32);
            if (ret) != 0 {
                if (((*(pQueue)).Depth) > ((0 as i32))) {
                    if ((((debug_htc).CurrentMask) & ((((2 as i32)) as u32)))) != 0 {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  pQueue depth: %d\n\0".as_ptr()) as *const u8), ((b"get_htc_send_packets_credit_based\0".as_ptr()) as *const u8), (*(pQueue)).Depth);
                    }
                }
                pPacket = htc_get_pkt_at_head(tx_queue);
                if (((((!(!(pPacket).is_null()))) || ((((*(pPacket)).Endpoint) >= ((9 as i32)))))) || ((((*(pPacket)).Endpoint) <= (((-1i128) as i32))))) {
                    break '__kf_loop_1;
                }
                log_packet_info(target, pPacket);
                break '__kf_loop_1;
            }
            htc_inc_wmi_runtime_cnt(target, ((rtpm_code) as u8));
        }
        sendFlags = (0 as u8);
        pPacket = htc_get_pkt_at_head(tx_queue);
        if (!(!(pPacket).is_null())) {
            if do_pm_get {
                hif_rtpm_put((((4 as i32)) as u8), rtpm_code);
                htc_dec_wmi_runtime_cnt(target, ((rtpm_code) as u8));
            }
            break '__kf_loop_1;
        }
        if (((((sys_pm_check) as i32)) != 0) && ((hif_system_pm_state_check((*(target)).hif_dev)) != 0)) {
            if do_pm_get {
                hif_rtpm_put((((4 as i32)) as u8), rtpm_code);
                htc_dec_wmi_runtime_cnt(target, ((rtpm_code) as u8));
            }
            break '__kf_loop_1;
        }
        {
            if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  Got head packet:%pK , Queue Depth: %d\n\0".as_ptr()) as *const u8), ((b"get_htc_send_packets_credit_based\0".as_ptr()) as *const u8), pPacket, (*(tx_queue)).Depth);
            }
        }
        transferLength = (((((((*(pPacket)).ActualLength) as u64)).wrapping_add((8u64)))) as u32);
        if ((transferLength) <= ((((*(pEndpoint)).TxCreditSize) as u32))) {
            creditsRequired = (1 as i32);
        } else {
            creditsRequired = (({ let __a: u32 = transferLength; let __b: u32 = (((*(pEndpoint)).TxCreditSize) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
            remainder = (({ let __a: u32 = transferLength; let __b: u32 = (((*(pEndpoint)).TxCreditSize) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
            if (remainder) != 0 {
                { let __old = creditsRequired; let __nv = (__old).wrapping_add(1); creditsRequired = __nv; __old };
            }
        }
        {
            if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  Credits Required:%d   Got:%d\n\0".as_ptr()) as *const u8), ((b"get_htc_send_packets_credit_based\0".as_ptr()) as *const u8), creditsRequired, (*(pEndpoint)).TxCredits);
            }
        }
        if (((*(pEndpoint)).Id) == ((0 as i32))) {
            creditsRequired = (0 as i32);
        } else {
            if (((*(pEndpoint)).TxCredits) < (creditsRequired)) {
                if do_pm_get {
                    hif_rtpm_put((((4 as i32)) as u8), rtpm_code);
                    htc_dec_wmi_runtime_cnt(target, ((rtpm_code) as u8));
                }
                break '__kf_loop_1;
            }
            { let __lp = ((&raw mut (*(pEndpoint)).TxCredits)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_sub(creditsRequired); *__lp = __nv; __nv };
            if (((*(pEndpoint)).TxCredits) <= ((*(pEndpoint)).TxCreditsPerMaxMsg)) {
                { let __old = sendFlags; let __nv = (__old | ((((1 as i32)) as u8))); sendFlags = __nv; __nv };
                if (((((*(pEndpoint)).service_id) as i32)) == ((256 as i32))) {
                    htc_credit_record((0 as u32), (((*(pEndpoint)).TxCredits) as u32), (((*(tx_queue)).Depth) as u32));
                    hif_latency_detect_credit_record_time((0 as u32), (*(target)).hif_dev);
                }
            }
        }
        pPacket = htc_packet_dequeue(tx_queue);
        if !(pPacket).is_null() {
            (((*(pPacket)).PktInfo).AsTx).CreditsUsed = creditsRequired;
            (((*(pPacket)).PktInfo).AsTx).SendFlags = sendFlags;
            {
                dl_list_insert_tail((((&raw mut (*(pQueue)).QueueHead)) as *mut _DL_LIST), (((&raw mut (*(pPacket)).ListLink)) as *mut _DL_LIST));
                { let __lp = ((&raw mut (*(pQueue)).Depth)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
    }
    if (!((((*((((&raw mut (pm_queue))) as *mut _HTC_PACKET_QUEUE))).Depth) == ((0 as i32))))) {
        queue_htc_pm_packets(pEndpoint, (((&raw mut (pm_queue))) as *mut _HTC_PACKET_QUEUE));
    }
    {
        if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: -get_htc_send_packets_credit_based\n\0".as_ptr()) as *const u8), ((b"get_htc_send_packets_credit_based\0".as_ptr()) as *const u8));
        }
    }
}

// source line 1344
unsafe extern "C" fn get_htc_send_packets(mut target: *mut _HTC_TARGET, mut pEndpoint: *mut _HTC_ENDPOINT, mut pQueue: *mut _HTC_PACKET_QUEUE, mut Resources: i32) {
    let mut pPacket: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    let mut tx_queue: *mut _HTC_PACKET_QUEUE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET_QUEUE);
    let mut pm_queue: _HTC_PACKET_QUEUE = core::mem::zeroed::<_HTC_PACKET_QUEUE>();
    let mut do_pm_get: bool = ((0 as i32)) != 0;
    let mut rtpm_code: u32 = (0 as u32);
    let mut ret: i32 = 0 as i32;
    {
        if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: +get_htc_send_packets %d resources\n\0".as_ptr()) as *const u8), ((b"get_htc_send_packets\0".as_ptr()) as *const u8), Resources);
        }
    }
    {
        {
            (*((((&raw mut (*((((&raw mut (pm_queue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST))).pPrev = (((&raw mut (*((((&raw mut (pm_queue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST);
            (*((((&raw mut (*((((&raw mut (pm_queue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST))).pNext = (((&raw mut (*((((&raw mut (pm_queue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST);
        }
        (*((((&raw mut (pm_queue))) as *mut _HTC_PACKET_QUEUE))).Depth = (0 as i32);
    }
    extract_htc_pm_packets(pEndpoint, (((&raw mut (pm_queue))) as *mut _HTC_PACKET_QUEUE));
    if (((*((((&raw mut (pm_queue))) as *mut _HTC_PACKET_QUEUE))).Depth) == ((0 as i32))) {
        tx_queue = (((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE);
        do_pm_get = ((1 as i32)) != 0;
    } else {
        tx_queue = (((&raw mut (pm_queue))) as *mut _HTC_PACKET_QUEUE);
    }
    '__kf_loop_1: while ((Resources) > ((0 as i32))) {
        let mut num_frags: i32 = 0 as i32;
        if do_pm_get {
            rtpm_code = htc_send_pkts_get_rtpm_id((*(pEndpoint)).service_id);
            ret = ((hif_rtpm_get((0 as u8), rtpm_code)) as i32);
            if (ret) != 0 {
                {
                    if (!((((*(pQueue)).Depth) == ((0 as i32))))) {
                    }
                }
                pPacket = htc_get_pkt_at_head(tx_queue);
                if (((((!(!(pPacket).is_null()))) || ((((*(pPacket)).Endpoint) >= ((9 as i32)))))) || ((((*(pPacket)).Endpoint) <= (((-1i128) as i32))))) {
                    break '__kf_loop_1;
                }
                log_packet_info(target, pPacket);
                break '__kf_loop_1;
            }
            htc_inc_wmi_runtime_cnt(target, ((rtpm_code) as u8));
        }
        ret = hif_system_pm_state_check((*(target)).hif_dev);
        if (ret) != 0 {
            if do_pm_get {
                hif_rtpm_put((((4 as i32)) as u8), rtpm_code);
                htc_dec_wmi_runtime_cnt(target, ((rtpm_code) as u8));
            }
            break '__kf_loop_1;
        }
        pPacket = htc_packet_dequeue(tx_queue);
        if (!(!(pPacket).is_null())) {
            if do_pm_get {
                hif_rtpm_put((((4 as i32)) as u8), rtpm_code);
                htc_dec_wmi_runtime_cnt(target, ((rtpm_code) as u8));
            }
            break '__kf_loop_1;
        }
        {
            if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  Got packet:%pK , New Queue Depth: %d\n\0".as_ptr()) as *const u8), ((b"get_htc_send_packets\0".as_ptr()) as *const u8), pPacket, (*(tx_queue)).Depth);
            }
        }
        (((*(pPacket)).PktInfo).AsTx).SendFlags = (0 as u8);
        (((*(pPacket)).PktInfo).AsTx).CreditsUsed = (0 as i32);
        {
            dl_list_insert_tail((((&raw mut (*(pQueue)).QueueHead)) as *mut _DL_LIST), (((&raw mut (*(pPacket)).ListLink)) as *mut _DL_LIST));
            { let __lp = ((&raw mut (*(pQueue)).Depth)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        num_frags = (if ((((((*(pPacket)).PktInfo).AsTx).Flags) & ((((1 as i32)) as u32)))) != 0 { (1 as i32) } else { qdf_nbuf_get_num_frags((((*(pPacket)).pNetBufContext) as *mut sk_buff)) });
        { let __old = Resources; let __nv = __old.wrapping_sub(num_frags); Resources = __nv; __nv };
    }
    if (!((((*((((&raw mut (pm_queue))) as *mut _HTC_PACKET_QUEUE))).Depth) == ((0 as i32))))) {
        queue_htc_pm_packets(pEndpoint, (((&raw mut (pm_queue))) as *mut _HTC_PACKET_QUEUE));
    }
    {
        if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: -get_htc_send_packets\n\0".as_ptr()) as *const u8), ((b"get_htc_send_packets\0".as_ptr()) as *const u8));
        }
    }
}

// source line 1457
unsafe extern "C" fn htc_try_send(mut target: *mut _HTC_TARGET, mut pEndpoint: *mut _HTC_ENDPOINT, mut pCallersSendQueue: *mut _HTC_PACKET_QUEUE) -> u32 {
    let mut sendQueue: _HTC_PACKET_QUEUE = core::mem::zeroed::<_HTC_PACKET_QUEUE>();
    let mut pPacket: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    let mut tx_resources: i32 = 0 as i32;
    let mut overflow: i32 = 0 as i32;
    let mut result: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    {
        if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: +htc_try_send (Queue:%pK Depth:%d)\n\0".as_ptr()) as *const u8), ((b"htc_try_send\0".as_ptr()) as *const u8), pCallersSendQueue, (if ((pCallersSendQueue) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET_QUEUE))) { (0 as i32) } else { (*(pCallersSendQueue)).Depth }));
        }
    }
    {
        {
            (*((((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST))).pPrev = (((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST);
            (*((((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST))).pNext = (((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST);
        }
        (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).Depth = (0 as i32);
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            if (!(!(pCallersSendQueue).is_null())) {
                break '__kf_loop_1;
            }
            if (((*(pCallersSendQueue)).Depth) == ((0 as i32))) {
                {
                    { let __lp = ((&raw mut ((*(target)).htc_pkt_stats).htc_pkt_q_empty_count)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((1 as i32)); *__lp = __nv; __nv };
                }
                result = (((1 as i32)) as u32);
                break '__kf_loop_1;
            }
            if (((*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).Depth) >= ((*(pEndpoint)).MaxTxQueueDepth)) {
                overflow = (*(pCallersSendQueue)).Depth;
            } else {
                overflow = (*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).Depth;
                { let __old = overflow; let __nv = __old.wrapping_add((*(pCallersSendQueue)).Depth); overflow = __nv; __nv };
                { let __old = overflow; let __nv = __old.wrapping_sub((*(pEndpoint)).MaxTxQueueDepth); overflow = __nv; __nv };
            }
            if ((overflow) > ((0 as i32))) {
                {
                    if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Endpoint %d, TX queue will overflow :%d , Tx Depth:%d, Max:%d\n\0".as_ptr()) as *const u8), ((b"htc_try_send\0".as_ptr()) as *const u8), (*(pEndpoint)).Id, overflow, (*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).Depth, (*(pEndpoint)).MaxTxQueueDepth);
                    }
                }
            }
            if ((((overflow) <= ((0 as i32)))) || ((!((((*(pEndpoint)).EpCallBacks).EpSendFull).is_some())))) {
                {
                    dl_list_transfer_items_to_tail((((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST), (((&raw mut (*(pCallersSendQueue)).QueueHead)) as *mut _DL_LIST));
                    { let __lp = ((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).Depth)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((*(pCallersSendQueue)).Depth); *__lp = __nv; __nv };
                    (*(pCallersSendQueue)).Depth = (0 as i32);
                }
            } else {
                let mut i: i32 = 0 as i32;
                let mut goodPkts: i32 = (((*(pCallersSendQueue)).Depth).wrapping_sub(overflow));
                if (!(((goodPkts) >= ((0 as i32))))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_send.c\0".as_ptr()) as *mut u8), (1530 as i32), ((b"goodPkts >= 0\0".as_ptr()) as *mut u8)) };
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (goodPkts))) { break '__kf_loop_2; }
                        pPacket = htc_packet_dequeue(pCallersSendQueue);
                        if (!(!(pPacket).is_null())) {
                            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_send.c\0".as_ptr()) as *mut u8), (1537 as i32), ((b"pPacket\0".as_ptr()) as *mut u8)) };
                        }
                        if !(pPacket).is_null() {
                            dl_list_insert_tail((((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST), (((&raw mut (*(pPacket)).ListLink)) as *mut _DL_LIST));
                            { let __lp = ((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).Depth)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        }
                    }
                }
                {
                    let mut pTemp: *mut _DL_LIST = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _DL_LIST);
                    {
                        pTemp = (*((((&raw mut (*(pCallersSendQueue)).QueueHead)) as *mut _DL_LIST))).pNext;
                    }
                    '__kf_loop_3: while ((pTemp) != ((((&raw mut (*(pCallersSendQueue)).QueueHead)) as *mut _DL_LIST))) {
                        {
                            pPacket = { {
}
(((((((pTemp) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut _HTC_PACKET) };
                        }
                        {
                            pTemp = (*(pTemp)).pNext;
                        }
                        {
                            {
                                if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
                                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Indicating overflowed TX packet: %pK\n\0".as_ptr()) as *const u8), ((b"htc_try_send\0".as_ptr()) as *const u8), pPacket);
                                }
                            }
                            qdf_nbuf_pull_head((((*(pPacket)).pNetBufContext) as *mut sk_buff), (8u64));
                            { let __lp = ((&raw mut (((*(pPacket)).PktInfo).AsTx).Flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u32))); *__lp = __nv; __nv };
                            if ((((((*(pEndpoint)).EpCallBacks).EpSendFull).unwrap_unchecked())(((*(pEndpoint)).EpCallBacks).pContext, pPacket)) == ((((1 as i32)) as u32))) {
                            } else {
                                {
                                    dl_list_remove((((&raw mut (*(pPacket)).ListLink)) as *mut _DL_LIST));
                                    { let __lp = ((&raw mut (*(pCallersSendQueue)).Depth)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                                }
                                qdf_nbuf_push_head((((*(pPacket)).pNetBufContext) as *mut sk_buff), (8u64));
                                { let __lp = ((&raw mut (((*(pPacket)).PktInfo).AsTx).Flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
                                {
                                    dl_list_insert_tail((((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST), (((&raw mut (*(pPacket)).ListLink)) as *mut _DL_LIST));
                                    { let __lp = ((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).Depth)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                }
                            }
                        }
                    }
                }
                if (((*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).Depth) == ((0 as i32))) {
                    {
                        { let __lp = ((&raw mut ((*(target)).htc_pkt_stats).htc_send_q_empty_count)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((1 as i32)); *__lp = __nv; __nv };
                    }
                    result = (((1 as i32)) as u32);
                    break '__kf_loop_1;
                }
            }
        }
        if !(((0 as i32)) != 0) { break '__kf_loop_1; }
    }
    if ((result) != ((0 as u32))) {
        {
            if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: -htc_try_send: %d\n\0".as_ptr()) as *const u8), ((b"htc_try_send\0".as_ptr()) as *const u8), result);
            }
        }
        return result;
    }
    qdf_spin_lock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock), ((b"htc_try_send\0".as_ptr()) as *const u8));
    if (!((((*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).Depth) == ((0 as i32))))) {
        if (*(target)).is_nodrop_pkt {
            {
                dl_list_transfer_items_to_head((((&raw mut (*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST), (((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST));
                { let __lp = ((&raw mut (*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).Depth)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).Depth); *__lp = __nv; __nv };
                (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).Depth = (0 as i32);
            }
            (*(target)).is_nodrop_pkt = ((0 as i32)) != 0;
        } else {
            {
                dl_list_transfer_items_to_tail((((&raw mut (*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST), (((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST));
                { let __lp = ((&raw mut (*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).Depth)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).Depth); *__lp = __nv; __nv };
                (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).Depth = (0 as i32);
            }
            if (!((((*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).Depth) == ((0 as i32))))) {
                { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_send.c\0".as_ptr()) as *mut u8), (1632 as i32), ((b"HTC_QUEUE_EMPTY(&sendQueue)\0".as_ptr()) as *mut u8)) };
            }
            {
                {
                    (*((((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST))).pPrev = (((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST);
                    (*((((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST))).pNext = (((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST);
                }
                (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).Depth = (0 as i32);
            }
        }
    }
    if ((qdf_atomic_inc_return((((&raw mut (*(pEndpoint)).TxProcessCount)) as *mut atomic_t))) > ((1 as i32))) {
        qdf_atomic_dec((((&raw mut (*(pEndpoint)).TxProcessCount)) as *mut atomic_t));
        qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
        {
            if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: -htc_try_send (busy)\n\0".as_ptr()) as *const u8), ((b"htc_try_send\0".as_ptr()) as *const u8));
            }
        }
        return (0 as u32);
    }
    if (!((*(pEndpoint)).TxCreditFlowEnabled)) {
        tx_resources = ((hif_get_free_queue_number((*(target)).hif_dev, (*(pEndpoint)).UL_PipeID)) as i32);
    } else {
        tx_resources = (0 as i32);
    }
    '__kf_loop_4: while ((1 as i32)) != 0 {
        if (((*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).Depth) == ((0 as i32))) {
            break '__kf_loop_4;
        }
        if ((((((((*(pEndpoint)).async_update) as i32)) != 0) && ((!((*(pEndpoint)).TxCreditFlowEnabled))))) && ((!((tx_resources) != 0)))) {
            hif_schedule_ce_tasklet((*(target)).hif_dev, (*(pEndpoint)).UL_PipeID);
            break '__kf_loop_4;
        }
        if (*(pEndpoint)).TxCreditFlowEnabled {
            get_htc_send_packets_credit_based(target, pEndpoint, (((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE));
        } else {
            get_htc_send_packets(target, pEndpoint, (((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE), tx_resources);
        }
        if (((*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).Depth) == ((0 as i32))) {
            break '__kf_loop_4;
        }
        if (!((*(pEndpoint)).async_update)) {
            qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
        }
        status = htc_issue_packets(target, pEndpoint, (((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE));
        if (status) != 0 {
            let mut i: i32 = 0 as i32;
            let mut rtpm_code: u32 = 0 as u32;
            result = (((1 as i32)) as u32);
            let __kf_sw_s_5: usize = match ((status) as i128) {
                1 => 0,
                _ => 1,
            };
            '__kf_sw_5: {
                if __kf_sw_s_5 <= 0 {
                    if (((*(pEndpoint)).num_requeues_warn) <= ((((5 as i32)) as u32))) {
                        { let __lp = ((&raw mut (*(pEndpoint)).num_requeues_warn)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        { let __lp = ((&raw mut (*(pEndpoint)).total_num_requeues)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        break '__kf_sw_5;
                    } else {
                        { let __lp = ((&raw mut (*(pEndpoint)).total_num_requeues)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        (*(pEndpoint)).num_requeues_warn = (0 as u32);
                    }
                }
                if __kf_sw_s_5 <= 1 {
                    qdf_trace_msg((((61 as i32)) as u32), (((4 as i32)) as u32), ((b"htc_issue_packets, failed status:%dendpoint:%d, put it back to head ofcallersSendQueue\0".as_ptr()) as *const u8), result, (*(pEndpoint)).Id);
                    break '__kf_sw_5;
                }
            }
            rtpm_code = htc_send_pkts_get_rtpm_id((*(pEndpoint)).service_id);
            {
                i = (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).Depth;
                let mut __kf_first_6: bool = true;
                '__kf_loop_6: loop {
                    if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                    if !(((i) > ((0 as i32)))) { break '__kf_loop_6; }
                    hif_rtpm_put((((4 as i32)) as u8), rtpm_code);
                    htc_dec_wmi_runtime_cnt(target, ((rtpm_code) as u8));
                }
            }
            if (!((*(pEndpoint)).async_update)) {
                qdf_spin_lock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock), ((b"htc_try_send\0".as_ptr()) as *const u8));
            }
            {
                dl_list_transfer_items_to_head((((&raw mut (*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST), (((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST));
                { let __lp = ((&raw mut (*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).Depth)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).Depth); *__lp = __nv; __nv };
                (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).Depth = (0 as i32);
            }
            break '__kf_loop_4;
        } else {
            if ((*(pEndpoint)).num_requeues_warn) != 0 {
                (*(pEndpoint)).num_requeues_warn = (0 as u32);
            }
        }
        if (!((*(pEndpoint)).TxCreditFlowEnabled)) {
            tx_resources = ((hif_get_free_queue_number((*(target)).hif_dev, (*(pEndpoint)).UL_PipeID)) as i32);
        }
        if (!((*(pEndpoint)).async_update)) {
            qdf_spin_lock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock), ((b"htc_try_send\0".as_ptr()) as *const u8));
        }
    }
    qdf_atomic_init((((&raw mut (*(pEndpoint)).TxProcessCount)) as *mut atomic_t));
    qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
    {
        if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: -htc_try_send:\n\0".as_ptr()) as *const u8), ((b"htc_try_send\0".as_ptr()) as *const u8));
        }
    }
    return (0 as u32);
}

// source line 1892
#[inline(always)]
unsafe extern "C" fn __htc_send_pkt(mut HTCHandle: *mut opaque_htc_handle, mut pPacket: *mut _HTC_PACKET) -> u32 {
    let mut target: *mut _HTC_TARGET = ((HTCHandle) as *mut _HTC_TARGET);
    let mut pEndpoint: *mut _HTC_ENDPOINT = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_ENDPOINT);
    let mut pPktQueue: _HTC_PACKET_QUEUE = core::mem::zeroed::<_HTC_PACKET_QUEUE>();
    let mut netbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut htc_hdr: *mut _HTC_FRAME_HDR = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_FRAME_HDR);
    let mut status: u32 = 0 as u32;
    {
        if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: +__htc_send_pkt\n\0".as_ptr()) as *const u8), ((b"__htc_send_pkt\0".as_ptr()) as *const u8));
        }
    }
    if (!(!(pPacket).is_null())) {
        {
            { let __lp = ((&raw mut ((*(target)).htc_pkt_stats).htc_get_pkt_q_fail_count)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((1 as i32)); *__lp = __nv; __nv };
        }
        {
            if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: -__htc_send_pkt\n\0".as_ptr()) as *const u8), ((b"__htc_send_pkt\0".as_ptr()) as *const u8));
            }
        }
        return (((4 as i32)) as u32);
    }
    if (((((*(pPacket)).Endpoint) >= ((9 as i32)))) || ((((*(pPacket)).Endpoint) <= (((-1i128) as i32))))) {
        {
            if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s endpoint is invalid\n\0".as_ptr()) as *const u8), ((b"__htc_send_pkt\0".as_ptr()) as *const u8), ((b"__htc_send_pkt\0".as_ptr()) as *const u8));
            }
        }
        {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_send.c\0".as_ptr()) as *mut u8), (1918 as i32), ((b"0\0".as_ptr()) as *mut u8)) };
        }
        return (((4 as i32)) as u32);
    }
    pEndpoint = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset(((*(pPacket)).Endpoint) as isize))) as *mut _HTC_ENDPOINT);
    if (!(((*(pEndpoint)).service_id) != 0)) {
        {
            if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s service_id is invalid\n\0".as_ptr()) as *const u8), ((b"__htc_send_pkt\0".as_ptr()) as *const u8), ((b"__htc_send_pkt\0".as_ptr()) as *const u8));
            }
        }
        return (((4 as i32)) as u32);
    }
    netbuf = (((*(pPacket)).pNetBufContext) as *mut sk_buff);
    if (!(!(netbuf).is_null())) {
        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_send.c\0".as_ptr()) as *mut u8), (1937 as i32), ((b"netbuf\0".as_ptr()) as *mut u8)) };
    }
    if (!(!(netbuf).is_null())) {
        return (((4 as i32)) as u32);
    }
    qdf_nbuf_push_head(netbuf, (8u64));
    { let __lp = ((&raw mut (((*(pPacket)).PktInfo).AsTx).Flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    htc_hdr = ((qdf_nbuf_get_frag_vaddr(netbuf, (0 as i32))) as *mut _HTC_FRAME_HDR);
    if (!(!(htc_hdr).is_null())) {
        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_send.c\0".as_ptr()) as *mut u8), (1946 as i32), ((b"htc_hdr\0".as_ptr()) as *mut u8)) };
    }
    if (!(!(htc_hdr).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(((htc_hdr) as *mut u32))) = (((((((*(pPacket)).ActualLength) << (((16 as i32)) as u32))) & ((4294901760 as u32)))) | ((((((*(pPacket)).Endpoint) & ((255 as i32)))) as u32)));
    qdf_spin_lock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock), ((b"__htc_send_pkt\0".as_ptr()) as *const u8));
    (((*(pPacket)).PktInfo).AsTx).SeqNo = (((*(pEndpoint)).SeqNo) as i32);
    { let __lp = ((&raw mut (*(pEndpoint)).SeqNo)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (*((((htc_hdr) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) = (((((((((*(pPacket)).PktInfo).AsTx).SeqNo) << (((8 as i32)) as u32))) & ((65280 as i32)))) as u32);
    qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
    if (!((*(pEndpoint)).TxCreditFlowEnabled)) {
        { let __lp = ((&raw mut (((*(pPacket)).PktInfo).AsTx).Flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
        status = qdf_nbuf_map((*(target)).osdev, (((*(pPacket)).pNetBufContext) as *mut sk_buff), (((1 as i32)) as u32));
        if ((status) == ((0 as u32))) {
            { let __lp = ((&raw mut (*(target)).nbuf_nfc_map_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            {
                if ((((debug_htc).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: nbuf map failed, endpoint %pK, seq_no. %d\n\0".as_ptr()) as *const u8), ((b"__htc_send_pkt\0".as_ptr()) as *const u8), ((b"__htc_send_pkt\0".as_ptr()) as *const u8), pEndpoint, (((*(pEndpoint)).SeqNo) as i32));
                }
            }
            return status;
        }
    }
    {
        {
            (*((((&raw mut (*((((&raw mut (pPktQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST))).pPrev = (((&raw mut (*(pPacket)).ListLink)) as *mut _DL_LIST);
            (*((((&raw mut (*((((&raw mut (pPktQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST))).pNext = (((&raw mut (*(pPacket)).ListLink)) as *mut _DL_LIST);
            (*((((&raw mut (*(pPacket)).ListLink)) as *mut _DL_LIST))).pNext = (((&raw mut (*((((&raw mut (pPktQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST);
            (*((((&raw mut (*(pPacket)).ListLink)) as *mut _DL_LIST))).pPrev = (((&raw mut (*((((&raw mut (pPktQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST);
        }
        (*((((&raw mut (pPktQueue))) as *mut _HTC_PACKET_QUEUE))).Depth = (1 as i32);
    }
    htc_try_send(target, pEndpoint, (((&raw mut (pPktQueue))) as *mut _HTC_PACKET_QUEUE));
    '__kf_loop_1: while (!((((*((((&raw mut (pPktQueue))) as *mut _HTC_PACKET_QUEUE))).Depth) == ((0 as i32))))) {
        pPacket = htc_packet_dequeue((((&raw mut (pPktQueue))) as *mut _HTC_PACKET_QUEUE));
        if ((((*(target)).HTCStateFlags) & ((((1 as i32)) as u32)))) != 0 {
            (*(pPacket)).Status = (((9 as i32)) as u32);
        } else {
            (*(pPacket)).Status = (((1 as i32)) as u32);
        }
        send_packet_completion(target, pPacket);
    }
    {
        if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: -__htc_send_pkt\n\0".as_ptr()) as *const u8), ((b"__htc_send_pkt\0".as_ptr()) as *const u8));
        }
    }
    return (0 as u32);
}

// source line 2182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_send_pkt(mut htc_handle: *mut opaque_htc_handle, mut htc_packet: *mut _HTC_PACKET) -> u32 {
    if (!(!(htc_handle).is_null())) {
        {
            if ((((debug_htc).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: HTCHandle is NULL \n\0".as_ptr()) as *const u8), ((b"htc_send_pkt\0".as_ptr()) as *const u8), ((b"htc_send_pkt\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    if (!(!(htc_packet).is_null())) {
        {
            if ((((debug_htc).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: pPacket is NULL \n\0".as_ptr()) as *const u8), ((b"htc_send_pkt\0".as_ptr()) as *const u8), ((b"htc_send_pkt\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    {
        if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: +-htc_send_pkt: Enter endPointId: %d, buffer: %pK, length: %d\n\0".as_ptr()) as *const u8), ((b"htc_send_pkt\0".as_ptr()) as *const u8), (*(htc_packet)).Endpoint, (*(htc_packet)).pBuffer, (*(htc_packet)).ActualLength);
        }
    }
    return __htc_send_pkt(htc_handle, htc_packet);
}

// source line 2301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_send_data_pkt(mut HTCHandle: *mut opaque_htc_handle, mut pPacket: *mut _HTC_PACKET, mut more_data: u8) -> u32 {
    let mut target: *mut _HTC_TARGET = ((HTCHandle) as *mut _HTC_TARGET);
    let mut pEndpoint: *mut _HTC_ENDPOINT = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_ENDPOINT);
    let mut pHtcHdr: *mut _HTC_FRAME_HDR = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_FRAME_HDR);
    let mut sendQueue: _HTC_PACKET_QUEUE = core::mem::zeroed::<_HTC_PACKET_QUEUE>();
    let mut netbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut tx_resources: i32 = 0 as i32;
    let mut status: u32 = (0 as u32);
    let mut data_attr: u32 = (0 as u32);
    let mut used_extra_tx_credit: bool = ((0 as i32)) != 0;
    if !(pPacket).is_null() {
        if (((((*(pPacket)).Endpoint) >= ((9 as i32)))) || ((((*(pPacket)).Endpoint) <= (((-1i128) as i32))))) {
            {
                if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s endpoint is invalid\n\0".as_ptr()) as *const u8), ((b"htc_send_data_pkt\0".as_ptr()) as *const u8), ((b"htc_send_data_pkt\0".as_ptr()) as *const u8));
                }
            }
            {
                { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_send.c\0".as_ptr()) as *mut u8), (2319 as i32), ((b"0\0".as_ptr()) as *mut u8)) };
            }
            return (((4 as i32)) as u32);
        }
        pEndpoint = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset(((*(pPacket)).Endpoint) as isize))) as *mut _HTC_ENDPOINT);
        netbuf = (((*(pPacket)).pNetBufContext) as *mut sk_buff);
        pHtcHdr = ((qdf_nbuf_get_frag_vaddr(netbuf, (0 as i32))) as *mut _HTC_FRAME_HDR);
        if (!(!(pHtcHdr).is_null())) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_send.c\0".as_ptr()) as *mut u8), (2327 as i32), ((b"pHtcHdr\0".as_ptr()) as *mut u8)) };
        }
        (*(((pHtcHdr) as *mut u32))) = (((((((((*(pPacket)).ActualLength) << (((16 as i32)) as u32))) & ((4294901760 as u32)))) | ((((((((((((*(pPacket)).PktInfo).AsTx).SendFlags) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))) as u32)))) | ((((((*(pPacket)).Endpoint) & ((255 as i32)))) as u32)));
        if ((*(pEndpoint)).ul_is_polled) != 0 {
            htc_send_complete_poll_timer_stop(pEndpoint);
            hif_send_complete_check((*((*(pEndpoint)).target)).hif_dev, (*(pEndpoint)).UL_PipeID, (0 as i32));
        }
        qdf_spin_lock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock), ((b"htc_send_data_pkt\0".as_ptr()) as *const u8));
        (((*(pPacket)).PktInfo).AsTx).SeqNo = (((*(pEndpoint)).SeqNo) as i32);
        { let __lp = ((&raw mut (*(pEndpoint)).SeqNo)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (*((((pHtcHdr) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) = (((((((((*(pPacket)).PktInfo).AsTx).SeqNo) << (((8 as i32)) as u32))) & ((65280 as i32)))) as u32);
        {
            dl_list_insert_tail((((&raw mut (*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST), (((&raw mut (*(pPacket)).ListLink)) as *mut _DL_LIST));
            { let __lp = ((&raw mut (*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).Depth)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        qdf_nbuf_set_state(netbuf, (((6 as i32)) as u8));
    } else {
        qdf_spin_lock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock), ((b"htc_send_data_pkt\0".as_ptr()) as *const u8));
        pEndpoint = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset(((1 as i32)) as isize))) as *mut _HTC_ENDPOINT);
    }
    qdf_atomic_inc((((&raw mut (*(pEndpoint)).TxProcessCount)) as *mut atomic_t));
    if ((qdf_atomic_read((((&raw mut (*(pEndpoint)).TxProcessCount)) as *mut atomic_t))) > ((1 as i32))) {
        qdf_atomic_dec((((&raw mut (*(pEndpoint)).TxProcessCount)) as *mut atomic_t));
        qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
        return (0 as u32);
    }
    {
        {
            (*((((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST))).pPrev = (((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST);
            (*((((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST))).pNext = (((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST);
        }
        (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).Depth = (0 as i32);
    }
    if (*(pEndpoint)).TxCreditFlowEnabled {
        get_htc_send_packets_credit_based(target, pEndpoint, (((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE));
        qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
    } else {
        tx_resources = ((hif_get_free_queue_number((*(target)).hif_dev, (*(pEndpoint)).UL_PipeID)) as i32);
        get_htc_send_packets(target, pEndpoint, (((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE), tx_resources);
        qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
    }
    '__kf_loop_1: while ((1 as i32)) != 0 {
        if (((*(pEndpoint)).EpCallBacks).ep_padding_credit_update).is_some() {
            if ((htc_tx_pad_credit_avail(pEndpoint)) < ((1 as i32))) {
                status = (((1 as i32)) as u32);
                qdf_spin_lock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock), ((b"htc_send_data_pkt\0".as_ptr()) as *const u8));
                {
                    dl_list_transfer_items_to_head((((&raw mut (*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST), (((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST));
                    { let __lp = ((&raw mut (*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).Depth)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).Depth); *__lp = __nv; __nv };
                    (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).Depth = (0 as i32);
                }
                qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
                break '__kf_loop_1;
            }
        }
        pPacket = htc_packet_dequeue((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE));
        if (!(!(pPacket).is_null())) {
            break '__kf_loop_1;
        }
        netbuf = (((*(pPacket)).pNetBufContext) as *mut sk_buff);
        pHtcHdr = ((qdf_nbuf_get_frag_vaddr(netbuf, (0 as i32))) as *mut _HTC_FRAME_HDR);
        qdf_spin_lock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock), ((b"htc_send_data_pkt\0".as_ptr()) as *const u8));
        {
            dl_list_insert_tail((((&raw mut (*((((&raw mut (*(pEndpoint)).TxLookupQueue)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST), (((&raw mut (*(pPacket)).ListLink)) as *mut _DL_LIST));
            { let __lp = ((&raw mut (*((((&raw mut (*(pEndpoint)).TxLookupQueue)) as *mut _HTC_PACKET_QUEUE))).Depth)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        { let __lp = ((&raw mut (*(pEndpoint)).ul_outstanding_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
        used_extra_tx_credit = htc_handle_extra_tx_credit(pEndpoint, pPacket, ((pHtcHdr) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8), (((((((*(pPacket)).ActualLength) as u64)).wrapping_add((8u64)))) as i32));
        status = hif_send_head((*(target)).hif_dev, (*(pEndpoint)).UL_PipeID, (((*(pEndpoint)).Id) as u32), (((((8u64)).wrapping_add((((*(pPacket)).ActualLength) as u64)))) as u32), netbuf, data_attr);
        if ((status) != ((0 as u32))) {
            if (((*(pEndpoint)).EpCallBacks).ep_padding_credit_update).is_some() {
                if used_extra_tx_credit {
                    ((((*(pEndpoint)).EpCallBacks).ep_padding_credit_update).unwrap_unchecked())(((*(pEndpoint)).EpCallBacks).pContext, (1 as i32));
                }
            }
        }
        htc_issue_tx_bundle_stats_inc(target);
        if core::hint::unlikely((((0 as u32)) != (status))) {
            qdf_spin_lock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock), ((b"htc_send_data_pkt\0".as_ptr()) as *const u8));
            { let __lp = ((&raw mut (*(pEndpoint)).ul_outstanding_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            {
                dl_list_remove((((&raw mut (*(pPacket)).ListLink)) as *mut _DL_LIST));
                { let __lp = ((&raw mut (*((((&raw mut (*(pEndpoint)).TxLookupQueue)) as *mut _HTC_PACKET_QUEUE))).Depth)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            }
            {
                dl_list_insert_head((((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST), (((&raw mut (*(pPacket)).ListLink)) as *mut _DL_LIST));
                { let __lp = ((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).Depth)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            {
                dl_list_transfer_items_to_head((((&raw mut (*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST), (((&raw mut (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST));
                { let __lp = ((&raw mut (*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).Depth)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).Depth); *__lp = __nv; __nv };
                (*((((&raw mut (sendQueue))) as *mut _HTC_PACKET_QUEUE))).Depth = (0 as i32);
            }
            qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
            break '__kf_loop_1;
        }
    }
    qdf_atomic_init((((&raw mut (*(pEndpoint)).TxProcessCount)) as *mut atomic_t));
    if ((*(pEndpoint)).ul_is_polled) != 0 {
        htc_send_complete_poll_timer_start(pEndpoint);
    }
    return status;
}

// source line 2586
unsafe extern "C" fn htc_lookup_tx_packet(mut target: *mut _HTC_TARGET, mut pEndpoint: *mut _HTC_ENDPOINT, mut netbuf: *mut sk_buff) -> *mut _HTC_PACKET {
    let mut pPacket: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    let mut pFoundPacket: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    let mut lookupQueue: _HTC_PACKET_QUEUE = core::mem::zeroed::<_HTC_PACKET_QUEUE>();
    {
        {
            (*((((&raw mut (*((((&raw mut (lookupQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST))).pPrev = (((&raw mut (*((((&raw mut (lookupQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST);
            (*((((&raw mut (*((((&raw mut (lookupQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST))).pNext = (((&raw mut (*((((&raw mut (lookupQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST);
        }
        (*((((&raw mut (lookupQueue))) as *mut _HTC_PACKET_QUEUE))).Depth = (0 as i32);
    }
    qdf_spin_lock_bh((((&raw mut (*(pEndpoint)).lookup_queue_lock)) as *mut qdf_spinlock), ((b"htc_lookup_tx_packet\0".as_ptr()) as *const u8));
    qdf_spin_lock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock), ((b"htc_lookup_tx_packet\0".as_ptr()) as *const u8));
    { let __lp = ((&raw mut (*(pEndpoint)).ul_outstanding_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    pPacket = htc_packet_dequeue((((&raw mut (*(pEndpoint)).TxLookupQueue)) as *mut _HTC_PACKET_QUEUE));
    if core::hint::unlikely((!(!(pPacket).is_null()))) {
        qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
        qdf_spin_unlock_bh((((&raw mut (*(pEndpoint)).lookup_queue_lock)) as *mut qdf_spinlock));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    }
    if ((netbuf) == ((((*(pPacket)).pNetBufContext) as *mut sk_buff))) {
        qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
        qdf_spin_unlock_bh((((&raw mut (*(pEndpoint)).lookup_queue_lock)) as *mut qdf_spinlock));
        return pPacket;
    }
    {
        dl_list_insert_tail((((&raw mut (*((((&raw mut (lookupQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST), (((&raw mut (*(pPacket)).ListLink)) as *mut _DL_LIST));
        { let __lp = ((&raw mut (*((((&raw mut (lookupQueue))) as *mut _HTC_PACKET_QUEUE))).Depth)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    {
        dl_list_transfer_items_to_tail((((&raw mut (*((((&raw mut (lookupQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST), (((&raw mut (*((((&raw mut (*(pEndpoint)).TxLookupQueue)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST));
        { let __lp = ((&raw mut (*((((&raw mut (lookupQueue))) as *mut _HTC_PACKET_QUEUE))).Depth)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (*(pEndpoint)).TxLookupQueue)) as *mut _HTC_PACKET_QUEUE))).Depth); *__lp = __nv; __nv };
        (*((((&raw mut (*(pEndpoint)).TxLookupQueue)) as *mut _HTC_PACKET_QUEUE))).Depth = (0 as i32);
    }
    {
        let mut pTemp: *mut _DL_LIST = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _DL_LIST);
        {
            pTemp = (*((((&raw mut (lookupQueue).QueueHead)) as *mut _DL_LIST))).pNext;
        }
        '__kf_loop_1: while ((pTemp) != ((((&raw mut (lookupQueue).QueueHead)) as *mut _DL_LIST))) {
            {
                pPacket = { {
}
(((((((pTemp) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut _HTC_PACKET) };
            }
            {
                pTemp = (*(pTemp)).pNext;
            }
            {
                if (!(!(pPacket).is_null())) {
                    pFoundPacket = pPacket;
                    break '__kf_loop_1;
                }
                if ((netbuf) == ((((*(pPacket)).pNetBufContext) as *mut sk_buff))) {
                    {
                        dl_list_remove((((&raw mut (*(pPacket)).ListLink)) as *mut _DL_LIST));
                        { let __lp = ((&raw mut (*((((&raw mut (lookupQueue))) as *mut _HTC_PACKET_QUEUE))).Depth)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    }
                    pFoundPacket = pPacket;
                    break '__kf_loop_1;
                }
            }
        }
    }
    {
        dl_list_transfer_items_to_head((((&raw mut (*((((&raw mut (*(pEndpoint)).TxLookupQueue)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST), (((&raw mut (*((((&raw mut (lookupQueue))) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST));
        { let __lp = ((&raw mut (*((((&raw mut (*(pEndpoint)).TxLookupQueue)) as *mut _HTC_PACKET_QUEUE))).Depth)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (lookupQueue))) as *mut _HTC_PACKET_QUEUE))).Depth); *__lp = __nv; __nv };
        (*((((&raw mut (lookupQueue))) as *mut _HTC_PACKET_QUEUE))).Depth = (0 as i32);
    }
    qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
    qdf_spin_unlock_bh((((&raw mut (*(pEndpoint)).lookup_queue_lock)) as *mut qdf_spinlock));
    return pFoundPacket;
}

// source line 2658
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_tx_completion_handler(mut Context: *mut core::ffi::c_void, mut netbuf: *mut sk_buff, mut EpID: u32, mut toeplitz_hash_result: u32) -> u32 {
    let mut target: *mut _HTC_TARGET = ((Context) as *mut _HTC_TARGET);
    let mut pEndpoint: *mut _HTC_ENDPOINT = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_ENDPOINT);
    let mut pPacket: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    pEndpoint = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset((EpID) as isize))) as *mut _HTC_ENDPOINT);
    { let __lp = ((&raw mut (*(target)).TX_comp_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    { let __lp = ((&raw mut (*(pEndpoint)).htc_comp_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            pPacket = htc_lookup_tx_packet(target, pEndpoint, netbuf);
            if (!(!(pPacket).is_null())) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HTC TX lookup failed!\0".as_ptr()) as *const u8), ((b"htc_tx_completion_handler\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                netbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                break '__kf_loop_1;
            }
            if (((((((((((*(pPacket)).PktInfo).AsTx).Tag) as i32)) != ((12 as i32)))) && ((((((((*(pPacket)).PktInfo).AsTx).Tag) as i32)) != ((13 as i32)))))) && ((((((((*(pPacket)).PktInfo).AsTx).Tag) as i32)) != ((14 as i32))))) {
                hif_rtpm_put((((4 as i32)) as u8), (((2 as i32)) as u32));
                htc_dec_wmi_runtime_cnt(target, (((2 as i32)) as u8));
            }
            if (((((((*(pPacket)).PktInfo).AsTx).Tag) as i32)) == ((11 as i32))) {
                let mut pPacketTemp: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
                let mut pQueueSave: *mut _HTC_PACKET_QUEUE = (((*(pPacket)).pContext) as *mut _HTC_PACKET_QUEUE);
                {
                    let mut pTemp: *mut _DL_LIST = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _DL_LIST);
                    {
                        pTemp = (*((((&raw mut (*(pQueueSave)).QueueHead)) as *mut _DL_LIST))).pNext;
                    }
                    '__kf_loop_2: while ((pTemp) != ((((&raw mut (*(pQueueSave)).QueueHead)) as *mut _DL_LIST))) {
                        {
                            pPacketTemp = { {
}
(((((((pTemp) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut _HTC_PACKET) };
                        }
                        {
                            pTemp = (*(pTemp)).pNext;
                        }
                        {
                            (*(pPacket)).Status = (0 as u32);
                            send_packet_completion(target, pPacketTemp);
                        }
                    }
                }
                free_htc_bundle_packet(target, pPacket);
                if ((hif_get_bus_type((*(target)).hif_dev)) == ((5 as i32))) {
                    if (!((*(pEndpoint)).TxCreditFlowEnabled)) {
                        htc_try_send(target, pEndpoint, (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET_QUEUE));
                    }
                }
                return (0 as u32);
            }
            netbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            (*(pPacket)).Status = (0 as u32);
            send_packet_completion(target, pPacket);
        }
        if !(((0 as i32)) != 0) { break '__kf_loop_1; }
    }
    if (!((*(pEndpoint)).TxCreditFlowEnabled)) {
        if ((((qdf_atomic_read((((&raw mut (*(pEndpoint)).TxProcessCount)) as *mut atomic_t))) == ((0 as i32)))) || ((!((*(pEndpoint)).async_update)))) {
            htc_try_send(target, pEndpoint, (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET_QUEUE));
        }
    }
    return (0 as u32);
}

// source line 2756
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_tx_resource_avail_handler(mut context: *mut core::ffi::c_void, mut pipeID: u8) {
    let mut i: i32 = 0 as i32;
    let mut target: *mut _HTC_TARGET = ((context) as *mut _HTC_TARGET);
    let mut pEndpoint: *mut _HTC_ENDPOINT = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_ENDPOINT);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
            pEndpoint = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset((i) as isize))) as *mut _HTC_ENDPOINT);
            if (((((*(pEndpoint)).service_id) as i32)) != ((0 as i32))) {
                if (((((*(pEndpoint)).UL_PipeID) as i32)) == (((pipeID) as i32))) {
                    break '__kf_loop_1;
                }
            }
        }
    }
    if ((i) >= ((9 as i32))) {
        {
            if ((((debug_htc).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pipe indicated for TX resource avail : %d!\n\0".as_ptr()) as *const u8), ((b"htc_tx_resource_avail_handler\0".as_ptr()) as *const u8), ((pipeID) as i32));
            }
        }
        return;
    }
    {
        if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HIF indicated more resources for pipe:%d\n\0".as_ptr()) as *const u8), ((b"htc_tx_resource_avail_handler\0".as_ptr()) as *const u8), ((pipeID) as i32));
        }
    }
    htc_try_send(target, pEndpoint, (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET_QUEUE));
}

// source line 2794
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_kick_queues(mut context: *mut core::ffi::c_void) {
    let mut i: i32 = 0 as i32;
    let mut target: *mut _HTC_TARGET = ((context) as *mut _HTC_TARGET);
    let mut endpoint: *mut _HTC_ENDPOINT = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_ENDPOINT);
    if (hif_rtpm_get((((2 as i32)) as u8), (((3 as i32)) as u32))) != 0 {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
            endpoint = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset((i) as isize))) as *mut _HTC_ENDPOINT);
            if (((((*(endpoint)).service_id) as i32)) == ((0 as i32))) {
                continue '__kf_loop_1;
            }
            if (((*(endpoint)).EpCallBacks).ep_resume_tx_queue).is_some() {
                ((((*(endpoint)).EpCallBacks).ep_resume_tx_queue).unwrap_unchecked())(((*(endpoint)).EpCallBacks).pContext);
            }
            htc_try_send(target, endpoint, (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET_QUEUE));
        }
    }
    hif_fastpath_resume((*(target)).hif_dev);
    hif_rtpm_put((((4 as i32)) as u8), (((3 as i32)) as u32));
}

// source line 2823
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_flush_endpoint_tx(mut target: *mut _HTC_TARGET, mut pEndpoint: *mut _HTC_ENDPOINT, mut Tag: u16) {
    let mut pPacket: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    qdf_spin_lock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock), ((b"htc_flush_endpoint_tx\0".as_ptr()) as *const u8));
    '__kf_loop_1: while ((*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).Depth) != 0 {
        pPacket = htc_packet_dequeue((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE));
        if !(pPacket).is_null() {
            (*(pPacket)).Status = (((9 as i32)) as u32);
            send_packet_completion(target, pPacket);
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
}

// source line 2842
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_flush_endpoint_txlookupQ(mut target: *mut _HTC_TARGET, mut endpoint_id: i32, mut call_ep_callback: bool) {
    let mut packet: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    let mut endpoint: *mut _HTC_ENDPOINT = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset((endpoint_id) as isize))) as *mut _HTC_ENDPOINT);
    if (((!(!(endpoint).is_null()))) && ((((((*(endpoint)).service_id) as i32)) == ((0 as i32))))) {
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock), ((b"htc_flush_endpoint_txlookupQ\0".as_ptr()) as *const u8));
    '__kf_loop_1: while ((*((((&raw mut (*(endpoint)).TxLookupQueue)) as *mut _HTC_PACKET_QUEUE))).Depth) != 0 {
        packet = htc_packet_dequeue((((&raw mut (*(endpoint)).TxLookupQueue)) as *mut _HTC_PACKET_QUEUE));
        if !(packet).is_null() {
            if ((((call_ep_callback) as i32)) == ((1 as i32))) {
                (*(packet)).Status = (((9 as i32)) as u32);
                send_packet_completion(target, packet);
            } else {
                __qdf_mem_free(((packet) as *mut core::ffi::c_void));
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
}

// source line 2871
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_flush_endpoint(mut HTCHandle: *mut opaque_htc_handle, mut Endpoint: i32, mut Tag: u16) {
    let mut target: *mut _HTC_TARGET = ((HTCHandle) as *mut _HTC_TARGET);
    let mut pEndpoint: *mut _HTC_ENDPOINT = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset((Endpoint) as isize))) as *mut _HTC_ENDPOINT);
    if (((((*(pEndpoint)).service_id) as i32)) == ((0 as i32))) {
        {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_send.c\0".as_ptr()) as *mut u8), (2878 as i32), ((b"false\0".as_ptr()) as *mut u8)) };
        }
        return;
    }
    htc_flush_endpoint_tx(target, pEndpoint, Tag);
}

// source line 2887
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_indicate_activity_change(mut HTCHandle: *mut opaque_htc_handle, mut Endpoint: i32, mut Active: bool) {
}

// source line 2893
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_is_endpoint_active(mut HTCHandle: *mut opaque_htc_handle, mut Endpoint: i32) -> bool {
    return ((1 as i32)) != 0;
}

// source line 2898
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_set_pkt_dbg(mut handle: *mut opaque_htc_handle, mut dbg_flag: bool) {
    let mut target: *mut _HTC_TARGET = ((handle) as *mut _HTC_TARGET);
    (*(target)).htc_pkt_dbg = dbg_flag;
}

// source line 2905
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_set_nodrop_pkt(mut HTCHandle: *mut opaque_htc_handle, mut isNodropPkt: bool) {
    let mut target: *mut _HTC_TARGET = ((HTCHandle) as *mut _HTC_TARGET);
    (*(target)).is_nodrop_pkt = isNodropPkt;
}

// source line 2912
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_enable_hdr_length_check(mut htc_hdl: *mut opaque_htc_handle, mut htc_hdr_length_check: bool) {
    let mut target: *mut _HTC_TARGET = ((htc_hdl) as *mut _HTC_TARGET);
    (*(target)).htc_hdr_length_check = htc_hdr_length_check;
}

// source line 2928
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_process_credit_rpt(mut target: *mut _HTC_TARGET, mut pRpt: *mut HTC_CREDIT_REPORT, mut NumEntries: i32, mut FromEndpoint: i32) {
    let mut i: i32 = 0 as i32;
    let mut pEndpoint: *mut _HTC_ENDPOINT = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_ENDPOINT);
    let mut totalCredits: i32 = (0 as i32);
    let mut rpt_credits: u8 = 0 as u8;
    let mut rpt_ep_id: u8 = 0 as u8;
    {
        if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: +htc_process_credit_rpt, Credit Report Entries:%d\n\0".as_ptr()) as *const u8), ((b"htc_process_credit_rpt\0".as_ptr()) as *const u8), NumEntries);
        }
    }
    qdf_spin_lock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock), ((b"htc_process_credit_rpt\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = pRpt; let __nv = (__old).wrapping_offset(1); pRpt = __nv; __old } }; }
            if !(((i) < (NumEntries))) { break '__kf_loop_1; }
            rpt_ep_id = (((((*((((pRpt) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((255 as i32)) as u32)))) as u8);
            if ((((rpt_ep_id) as i32)) >= ((9 as i32))) {
                {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_send.c\0".as_ptr()) as *mut u8), (2948 as i32), ((b"false\0".as_ptr()) as *mut u8)) };
                }
                break '__kf_loop_1;
            }
            rpt_credits = (((((((*((((pRpt) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
            pEndpoint = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset((rpt_ep_id) as isize))) as *mut _HTC_ENDPOINT);
            if (((((*(pEndpoint)).service_id) as i32)) == ((256 as i32))) {
                htc_credit_record((((1 as i32)) as u32), (((((*(pEndpoint)).TxCredits).wrapping_add(((rpt_credits) as i32)))) as u32), (((*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).Depth) as u32));
                hif_latency_detect_credit_record_time((((1 as i32)) as u32), (*(target)).hif_dev);
            }
            { let __lp = ((&raw mut (*(pEndpoint)).TxCredits)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(((rpt_credits) as i32)); *__lp = __nv; __nv };
            if ((((*(pEndpoint)).TxCredits) != 0) && (((*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).Depth) != 0)) {
                qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
                if (((((*(pEndpoint)).service_id) as i32)) == ((768 as i32))) {
                    htc_send_data_pkt(((target) as *mut opaque_htc_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET), (0 as u8));
                } else {
                    htc_try_send(target, pEndpoint, (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET_QUEUE));
                }
                qdf_spin_lock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock), ((b"htc_process_credit_rpt\0".as_ptr()) as *const u8));
            }
            { let __old = totalCredits; let __nv = __old.wrapping_add(((rpt_credits) as i32)); totalCredits = __nv; __nv };
        }
    }
    {
        if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:   Report indicated %d credits to distribute\n\0".as_ptr()) as *const u8), ((b"htc_process_credit_rpt\0".as_ptr()) as *const u8), totalCredits);
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
    {
        if ((((debug_htc).CurrentMask) & ((((256 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: -htc_process_credit_rpt\n\0".as_ptr()) as *const u8), ((b"htc_process_credit_rpt\0".as_ptr()) as *const u8));
        }
    }
}

// source line 3029
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ieee80211_ioctl_get_htc_stats(mut HTCHandle: *mut opaque_htc_handle) -> *mut ol_ath_htc_stats {
    let mut target: *mut _HTC_TARGET = ((HTCHandle) as *mut _HTC_TARGET);
    return (((&raw mut (*(target)).htc_pkt_stats)) as *mut ol_ath_htc_stats);
}

// source line 3037
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_system_resume(mut htc: *mut opaque_htc_handle) {
    let mut target: *mut _HTC_TARGET = ((htc) as *mut _HTC_TARGET);
    let mut endpoint: *mut _HTC_ENDPOINT = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_ENDPOINT);
    let mut i: i32 = 0 as i32;
    if (!(!(target).is_null())) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
            endpoint = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset((i) as isize))) as *mut _HTC_ENDPOINT);
            if (((((*(endpoint)).service_id) as i32)) == ((0 as i32))) {
                continue '__kf_loop_1;
            }
            htc_try_send(target, endpoint, (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET_QUEUE));
        }
    }
}

