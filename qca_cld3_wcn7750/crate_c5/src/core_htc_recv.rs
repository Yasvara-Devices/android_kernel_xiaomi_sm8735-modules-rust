// ===========================================================================
// LAYER 1: Module Core Logic — htc_recv
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/htc/htc_recv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 27
#[unsafe(no_mangle)]
pub unsafe extern "C" fn debug_dump_bytes(mut buffer: *mut u8, mut length: u16, mut pDescription: *mut u8) {
    let mut stream: [i8; 60] = core::mem::zeroed::<[i8; 60]>();
    let mut byteOffsetStr: [i8; 10] = core::mem::zeroed::<[i8; 10]>();
    let mut i: u32 = 0 as u32;
    let mut offset: u16 = 0 as u16;
    let mut count: u16 = 0 as u16;
    let mut byteOffset: u16 = 0 as u16;
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: <---------Dumping %d Bytes : %s ------>\n\0".as_ptr()) as *const u8), ((b"debug_dump_bytes\0".as_ptr()) as *const u8), ((length) as i32), pDescription);
    count = (0 as u16);
    offset = (0 as u16);
    byteOffset = (0 as u16);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((length) as u32)))) { break '__kf_loop_1; }
            snprintf(((((((&raw mut (stream))) as *mut i8)).wrapping_offset((((offset) as i32)) as isize)) as *mut u8), (((60u64)).wrapping_sub(((offset) as u64))), ((b"%02X \0".as_ptr()) as *const u8), (((*(buffer).wrapping_offset((i) as isize))) as i32));
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            { let __old = offset; let __nv = __old.wrapping_add((((3 as i32)) as u16)); offset = __nv; __nv };
            if ((((count) as i32)) == ((16 as i32))) {
                count = (0 as u16);
                offset = (0 as u16);
                snprintf((((((&raw mut (byteOffsetStr))) as *mut i8)) as *mut u8), (10u64), ((b"%4.4X\0".as_ptr()) as *const u8), ((byteOffset) as i32));
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: [%s]: %s\n\0".as_ptr()) as *const u8), ((b"debug_dump_bytes\0".as_ptr()) as *const u8), (((&raw mut (byteOffsetStr))) as *mut i8), (((&raw mut (stream))) as *mut i8));
                qdf_mem_zero((((((&raw mut (stream))) as *mut i8)) as *mut core::ffi::c_void), (((60 as i32)) as u32));
                { let __old = byteOffset; let __nv = __old.wrapping_add((((16 as i32)) as u16)); byteOffset = __nv; __nv };
            }
        }
    }
    if ((((offset) as i32)) != ((0 as i32))) {
        snprintf((((((&raw mut (byteOffsetStr))) as *mut i8)) as *mut u8), (10u64), ((b"%4.4X\0".as_ptr()) as *const u8), ((byteOffset) as i32));
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: [%s]: %s\n\0".as_ptr()) as *const u8), ((b"debug_dump_bytes\0".as_ptr()) as *const u8), (((&raw mut (byteOffsetStr))) as *mut i8), (((&raw mut (stream))) as *mut i8));
    }
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: <------------------------------------------------->\n\0".as_ptr()) as *const u8), ((b"debug_dump_bytes\0".as_ptr()) as *const u8));
}

// source line 76
unsafe extern "C" fn htc_rx_nbuf_free(mut nbuf: *mut sk_buff) {
    nbuf = wbuff_buff_put(nbuf);
    if !(nbuf).is_null() {
        qdf_nbuf_free(nbuf);
    }
}

// source line 89
unsafe extern "C" fn do_recv_completion_pkt(mut pEndpoint: *mut _HTC_ENDPOINT, mut pPacket: *mut _HTC_PACKET) {
    if (!((((*(pEndpoint)).EpCallBacks).EpRecv).is_some())) {
        {
            if ((((debug_htc).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HTC ep %d has NULL recv callback on packet %pK\n\0".as_ptr()) as *const u8), ((b"do_recv_completion_pkt\0".as_ptr()) as *const u8), (*(pEndpoint)).Id, pPacket);
            }
        }
        if !(pPacket).is_null() {
            htc_rx_nbuf_free((((*(pPacket)).pPktContext) as *mut sk_buff));
        }
    } else {
        {
            if ((((debug_htc).CurrentMask) & ((((512 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HTC calling ep %d recv callback on packet %pK\n\0".as_ptr()) as *const u8), ((b"do_recv_completion_pkt\0".as_ptr()) as *const u8), (*(pEndpoint)).Id, pPacket);
            }
        }
        ((((*(pEndpoint)).EpCallBacks).EpRecv).unwrap_unchecked())(((*(pEndpoint)).EpCallBacks).pContext, pPacket);
    }
}

// source line 108
unsafe extern "C" fn do_recv_completion(mut pEndpoint: *mut _HTC_ENDPOINT, mut pQueueToIndicate: *mut _HTC_PACKET_QUEUE) {
    let mut pPacket: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    if (((*(pQueueToIndicate)).Depth) == ((0 as i32))) {
        return;
    }
    '__kf_loop_1: while (!((((*(pQueueToIndicate)).Depth) == ((0 as i32))))) {
        pPacket = htc_packet_dequeue(pQueueToIndicate);
        do_recv_completion_pkt(pEndpoint, pPacket);
    }
}

// source line 124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_control_rx_complete(mut Context: *mut core::ffi::c_void, mut pPacket: *mut _HTC_PACKET) {
    {
        if ((((debug_htc).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid call to  htc_control_rx_complete\n\0".as_ptr()) as *const u8), ((b"htc_control_rx_complete\0".as_ptr()) as *const u8));
        }
    }
}

// source line 131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_unblock_recv(mut HTCHandle: *mut opaque_htc_handle) {
}

// source line 136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_enable_recv(mut HTCHandle: *mut opaque_htc_handle) {
}

// source line 142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_disable_recv(mut HTCHandle: *mut opaque_htc_handle) {
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_get_num_recv_buffers(mut HTCHandle: *mut opaque_htc_handle, mut Endpoint: i32) -> i32 {
    let mut target: *mut _HTC_TARGET = ((HTCHandle) as *mut _HTC_TARGET);
    let mut pEndpoint: *mut _HTC_ENDPOINT = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset((Endpoint) as isize))) as *mut _HTC_ENDPOINT);
    return (*((((&raw mut (*(pEndpoint)).RxBufferHoldQueue)) as *mut _HTC_PACKET_QUEUE))).Depth;
}

// source line 156
#[unsafe(no_mangle)]
pub unsafe extern "C" fn allocate_htc_packet_container(mut target: *mut _HTC_TARGET) -> *mut _HTC_PACKET {
    let mut pPacket: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    qdf_spin_lock_bh((((&raw mut (*(target)).HTCRxLock)) as *mut qdf_spinlock), ((b"allocate_htc_packet_container\0".as_ptr()) as *const u8));
    if (!(!((*(target)).pHTCPacketStructPool).is_null())) {
        qdf_spin_unlock_bh((((&raw mut (*(target)).HTCRxLock)) as *mut qdf_spinlock));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    }
    pPacket = (*(target)).pHTCPacketStructPool;
    (*(target)).pHTCPacketStructPool = ((((*(pPacket)).ListLink).pNext) as *mut _HTC_PACKET);
    qdf_spin_unlock_bh((((&raw mut (*(target)).HTCRxLock)) as *mut qdf_spinlock));
    ((*(pPacket)).ListLink).pNext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _DL_LIST);
    return pPacket;
}

// source line 176
#[unsafe(no_mangle)]
pub unsafe extern "C" fn free_htc_packet_container(mut target: *mut _HTC_TARGET, mut pPacket: *mut _HTC_PACKET) {
    ((*(pPacket)).ListLink).pPrev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _DL_LIST);
    qdf_spin_lock_bh((((&raw mut (*(target)).HTCRxLock)) as *mut qdf_spinlock), ((b"free_htc_packet_container\0".as_ptr()) as *const u8));
    if (!(!((*(target)).pHTCPacketStructPool).is_null())) {
        (*(target)).pHTCPacketStructPool = pPacket;
        ((*(pPacket)).ListLink).pNext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _DL_LIST);
    } else {
        ((*(pPacket)).ListLink).pNext = (((*(target)).pHTCPacketStructPool) as *mut _DL_LIST);
        (*(target)).pHTCPacketStructPool = pPacket;
    }
    qdf_spin_unlock_bh((((&raw mut (*(target)).HTCRxLock)) as *mut qdf_spinlock));
}

// source line 245
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_rx_completion_handler(mut Context: *mut core::ffi::c_void, mut netbuf: *mut sk_buff, mut pipeID: u8) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut HtcHdr: *mut _HTC_FRAME_HDR = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_FRAME_HDR);
    let mut target: *mut _HTC_TARGET = ((Context) as *mut _HTC_TARGET);
    let mut netdata: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut netlen: u32 = 0 as u32;
    let mut pEndpoint: *mut _HTC_ENDPOINT = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_ENDPOINT);
    let mut currendpoint: *mut _HTC_ENDPOINT = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_ENDPOINT);
    let mut pPacket: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    let mut payloadLen: u16 = 0 as u16;
    let mut trailerlen: u32 = (0 as u32);
    let mut htc_ep_id: u8 = 0 as u8;
    let mut i: i32 = 0 as i32;
    let mut info: *mut htc_init_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut htc_init_info);
    netdata = qdf_nbuf_data(netbuf);
    netlen = ((qdf_nbuf_len(netbuf)) as u32);
    HtcHdr = ((netdata) as *mut _HTC_FRAME_HDR);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            htc_ep_id = (((((*((((HtcHdr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((255 as i32)) as u32)))) as u8);
            if ((((htc_ep_id) as i32)) >= ((9 as i32))) {
                {
                    if ((((debug_htc).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HTC Rx: invalid EndpointID=%d\n\0".as_ptr()) as *const u8), ((b"htc_rx_completion_handler\0".as_ptr()) as *const u8), ((htc_ep_id) as i32));
                    }
                }
                debug_dump_bytes(((HtcHdr) as *mut u8), (((8u64)) as u16), ((b"BAD HTC Header\0".as_ptr()) as *mut u8));
                status = (((16 as i32)) as u32);
                break '__kf_loop_1;
            }
            pEndpoint = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset((htc_ep_id) as isize))) as *mut _HTC_ENDPOINT);
            if ((*(pEndpoint)).ul_is_polled) != 0 {
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((9 as i32)))) { break '__kf_loop_2; }
                        currendpoint = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset((i) as isize))) as *mut _HTC_ENDPOINT);
                        if (((((((*(currendpoint)).DL_PipeID) as i32)) == ((((*(pEndpoint)).DL_PipeID) as i32)))) && (((*(currendpoint)).ul_is_polled) != 0)) {
                            htc_send_complete_check(currendpoint, (1 as i32));
                        }
                    }
                }
            }
            payloadLen = (((((((*((((HtcHdr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32))) as u16);
            if ((((netlen) as u64)) < (((((payloadLen) as u64)).wrapping_add((8u64))))) {
                {
                    if ((((debug_htc).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HTC Rx: insufficient length, got:%d expected =%zu\n\0".as_ptr()) as *const u8), ((b"htc_rx_completion_handler\0".as_ptr()) as *const u8), netlen, ((((payloadLen) as u64)).wrapping_add((8u64))));
                    }
                }
                debug_dump_bytes(((HtcHdr) as *mut u8), (((8u64)) as u16), ((b"BAD RX packet length\0".as_ptr()) as *mut u8));
                status = (((16 as i32)) as u32);
                break '__kf_loop_1;
            }
            {
                let mut temp: u8 = 0 as u8;
                let mut temp_status: i32 = 0 as i32;
                temp = (((((((*((((HtcHdr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
                if (((((temp) as i32)) & ((2 as i32)))) != 0 {
                    temp = (((((*((((HtcHdr) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))) & ((((255 as i32)) as u32)))) as u8);
                    if ((((((temp) as u64)) < ((4u64)))) || (((((temp) as i32)) > (((payloadLen) as i32))))) {
                        {
                            if ((((debug_htc).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: htc_rx_completion_handler, invalid header (payloadlength should be :%d, CB[0] is:%d)\n\0".as_ptr()) as *const u8), ((b"htc_rx_completion_handler\0".as_ptr()) as *const u8), ((payloadLen) as i32), ((temp) as i32));
                            }
                        }
                        status = (((4 as i32)) as u32);
                        break '__kf_loop_1;
                    }
                    trailerlen = ((temp) as u32);
                    temp_status = htc_process_trailer(target, (((((HtcHdr) as *mut u8)).wrapping_offset(((8u64)) as isize)).wrapping_offset((((payloadLen) as i32)) as isize)).wrapping_offset(((((temp) as i32)) as isize).wrapping_neg()), ((temp) as i32), ((htc_ep_id) as i32));
                    if (!(((temp_status) == ((0 as i32))))) {
                        status = (((16 as i32)) as u32);
                        break '__kf_loop_1;
                    }
                }
            }
            if ((((((payloadLen) as i32)).wrapping_sub(((trailerlen) as i32)))) <= ((0 as i32))) {
                break '__kf_loop_1;
            }
            if ((((htc_ep_id) as i32)) == ((0 as i32))) {
                let mut message_id: u16 = 0 as u16;
                let mut htc_msg: *mut HTC_UNKNOWN_MSG = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HTC_UNKNOWN_MSG);
                let mut wow_nack: bool = false;
                let mut reason_code: u16 = 0 as u16;
                qdf_nbuf_pull_head(netbuf, (8u64));
                netdata = qdf_nbuf_data(netbuf);
                netlen = ((qdf_nbuf_len(netbuf)) as u32);
                htc_msg = ((netdata) as *mut HTC_UNKNOWN_MSG);
                message_id = (((((*((((htc_msg) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((65535 as i32)) as u32)))) as u16);
                match ((((message_id) as i32)) as i128) {
                    8 => '__kf_sw_3: {
                        {
                            if ((((debug_htc).CurrentMask) & ((((65535 as i32)) as u32)))) != 0 {
                                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received initial wake up\0".as_ptr()) as *const u8), ((b"htc_rx_completion_handler\0".as_ptr()) as *const u8));
                            }
                        }
                        htc_credit_record((((4 as i32)) as u32), (((*(pEndpoint)).TxCredits) as u32), (((*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).Depth) as u32));
                        info = (((&raw mut (*(target)).HTCInitInfo)) as *mut htc_init_info);
                        if ((!(info).is_null()) && (((*(info)).target_initial_wakeup_cb).is_some())) {
                            (((*(info)).target_initial_wakeup_cb).unwrap_unchecked())((*(info)).target_psoc);
                        } else {
                            if ((((debug_htc).CurrentMask) & ((((65535 as i32)) as u32)))) != 0 {
                                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No initial wake up cb\0".as_ptr()) as *const u8), ((b"htc_rx_completion_handler\0".as_ptr()) as *const u8));
                            }
                        }
                        break '__kf_sw_3;
                    },
                    6 => '__kf_sw_3: {
                        wow_nack = ((0 as i32)) != 0;
                        reason_code = (0 as u16);
                        htc_credit_record((((2 as i32)) as u32), (((*(pEndpoint)).TxCredits) as u32), (((*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).Depth) as u32));
                        ((((*(target)).HTCInitInfo).TargetSendSuspendComplete).unwrap_unchecked())(((*(target)).HTCInitInfo).target_psoc, wow_nack, reason_code);
                        break '__kf_sw_3;
                    },
                    7 => '__kf_sw_3: {
                        wow_nack = ((1 as i32)) != 0;
                        reason_code = (((((((*((((htc_msg) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u16);
                        htc_credit_record((((2 as i32)) as u32), (((*(pEndpoint)).TxCredits) as u32), (((*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).Depth) as u32));
                        ((((*(target)).HTCInitInfo).TargetSendSuspendComplete).unwrap_unchecked())(((*(target)).HTCInitInfo).target_psoc, wow_nack, reason_code);
                        break '__kf_sw_3;
                    },
                    _ => '__kf_sw_3: {
                        if (*(target)).CtrlResponseProcessing {
                            {
                                if ((((debug_htc).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HTC Rx Ctrl still processing\n\0".as_ptr()) as *const u8), ((b"htc_rx_completion_handler\0".as_ptr()) as *const u8));
                                }
                            }
                            status = (((16 as i32)) as u32);
                            {
                                {
                                }
                            }
                            break '__kf_sw_3;
                        }
                        qdf_spin_lock_bh((((&raw mut (*(target)).HTCRxLock)) as *mut qdf_spinlock), ((b"htc_rx_completion_handler\0".as_ptr()) as *const u8));
                        (*(target)).CtrlResponseLength = { let mut __UNIQUE_ID_x__1180: i32 = ((netlen) as i32);
let mut __UNIQUE_ID_y__1181: i32 = (256 as i32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1180) < (__UNIQUE_ID_y__1181)) { __UNIQUE_ID_x__1180 } else { __UNIQUE_ID_y__1181 }) };
                        qdf_mem_copy((((((&raw mut (*(target)).CtrlResponseBuffer)) as *mut u8)) as *mut core::ffi::c_void), ((netdata) as *const core::ffi::c_void), (((*(target)).CtrlResponseLength) as u32));
                        (*(target)).CtrlResponseProcessing = ((1 as i32)) != 0;
                        qdf_spin_unlock_bh((((&raw mut (*(target)).HTCRxLock)) as *mut qdf_spinlock));
                        qdf_event_set((((&raw mut (*(target)).ctrl_response_valid)) as *mut qdf_evt));
                        break '__kf_sw_3;
                    },
                }
                htc_rx_nbuf_free(netbuf);
                netbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                break '__kf_loop_1;
            }
            pPacket = allocate_htc_packet_container(target);
            if (!(!(pPacket).is_null())) {
                status = (((1 as i32)) as u32);
                break '__kf_loop_1;
            }
            (*(pPacket)).Status = (0 as u32);
            (*(pPacket)).Endpoint = ((htc_ep_id) as i32);
            (*(pPacket)).pPktContext = ((netbuf) as *mut core::ffi::c_void);
            (*(pPacket)).pBuffer = (qdf_nbuf_data(netbuf)).wrapping_offset(((8u64)) as isize);
            (*(pPacket)).ActualLength = ((((((((netlen) as u64)).wrapping_sub((8u64)))).wrapping_sub(((trailerlen) as u64)))) as u32);
            qdf_nbuf_pull_head(netbuf, (8u64));
            qdf_nbuf_set_pktlen(netbuf, (*(pPacket)).ActualLength);
            do_recv_completion_pkt(pEndpoint, pPacket);
            free_htc_packet_container(target, pPacket);
            netbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        }
        if !(((0 as i32)) != 0) { break '__kf_loop_1; }
    }
    if !(netbuf).is_null() {
        htc_rx_nbuf_free(netbuf);
    }
    return status;
}

// source line 540
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_add_receive_pkt_multiple(mut HTCHandle: *mut opaque_htc_handle, mut pPktQueue: *mut _HTC_PACKET_QUEUE) -> i32 {
    let mut target: *mut _HTC_TARGET = ((HTCHandle) as *mut _HTC_TARGET);
    let mut pEndpoint: *mut _HTC_ENDPOINT = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_ENDPOINT);
    let mut pFirstPacket: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    let mut status: i32 = (0 as i32);
    let mut pPacket: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    pFirstPacket = htc_get_pkt_at_head(pPktQueue);
    if (!(!(pFirstPacket).is_null())) {
        {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_recv.c\0".as_ptr()) as *mut u8), (552 as i32), ((b"false\0".as_ptr()) as *mut u8)) };
        }
        return (14 as i32);
    }
    if (((*(pFirstPacket)).Endpoint) >= ((9 as i32))) {
        {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_recv.c\0".as_ptr()) as *mut u8), (557 as i32), ((b"false\0".as_ptr()) as *mut u8)) };
        }
        return (14 as i32);
    }
    {
        if ((((debug_htc).CurrentMask) & ((((512 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: +- htc_add_receive_pkt_multiple : endPointId: %d, cnt:%d, length: %d\n\0".as_ptr()) as *const u8), ((b"htc_add_receive_pkt_multiple\0".as_ptr()) as *const u8), (*(pFirstPacket)).Endpoint, (*(pPktQueue)).Depth, (*(pFirstPacket)).BufferLength);
        }
    }
    pEndpoint = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset(((*(pFirstPacket)).Endpoint) as isize))) as *mut _HTC_ENDPOINT);
    qdf_spin_lock_bh((((&raw mut (*(target)).HTCRxLock)) as *mut qdf_spinlock), ((b"htc_add_receive_pkt_multiple\0".as_ptr()) as *const u8));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            if ((((*(target)).HTCStateFlags) & ((((1 as i32)) as u32)))) != 0 {
                status = ((-1i128) as i32);
                break '__kf_loop_1;
            }
            {
                dl_list_transfer_items_to_tail((((&raw mut (*((((&raw mut (*(pEndpoint)).RxBufferHoldQueue)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST), (((&raw mut (*(pPktQueue)).QueueHead)) as *mut _DL_LIST));
                { let __lp = ((&raw mut (*((((&raw mut (*(pEndpoint)).RxBufferHoldQueue)) as *mut _HTC_PACKET_QUEUE))).Depth)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((*(pPktQueue)).Depth); *__lp = __nv; __nv };
                (*(pPktQueue)).Depth = (0 as i32);
            }
        }
        if !(((0 as i32)) != 0) { break '__kf_loop_1; }
    }
    qdf_spin_unlock_bh((((&raw mut (*(target)).HTCRxLock)) as *mut qdf_spinlock));
    if (!(((status) == ((0 as i32))))) {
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
                    (*(pPacket)).Status = (((9 as i32)) as u32);
                }
            }
        }
        do_recv_completion(pEndpoint, pPktQueue);
    }
    return status;
}

// source line 599
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_flush_rx_hold_queue(mut target: *mut _HTC_TARGET, mut pEndpoint: *mut _HTC_ENDPOINT) {
    let mut pPacket: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    qdf_spin_lock_bh((((&raw mut (*(target)).HTCRxLock)) as *mut qdf_spinlock), ((b"htc_flush_rx_hold_queue\0".as_ptr()) as *const u8));
    '__kf_loop_1: while ((1 as i32)) != 0 {
        pPacket = htc_packet_dequeue((((&raw mut (*(pEndpoint)).RxBufferHoldQueue)) as *mut _HTC_PACKET_QUEUE));
        if (!(!(pPacket).is_null())) {
            break '__kf_loop_1;
        }
        qdf_spin_unlock_bh((((&raw mut (*(target)).HTCRxLock)) as *mut qdf_spinlock));
        (*(pPacket)).Status = (((9 as i32)) as u32);
        (*(pPacket)).ActualLength = (0 as u32);
        {
            if ((((debug_htc).CurrentMask) & ((((512 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Flushing RX packet:%pK, length:%d, ep:%d\n\0".as_ptr()) as *const u8), ((b"htc_flush_rx_hold_queue\0".as_ptr()) as *const u8), pPacket, (*(pPacket)).BufferLength, (*(pPacket)).Endpoint);
            }
        }
        do_recv_completion_pkt(pEndpoint, pPacket);
        qdf_spin_lock_bh((((&raw mut (*(target)).HTCRxLock)) as *mut qdf_spinlock), ((b"htc_flush_rx_hold_queue\0".as_ptr()) as *const u8));
    }
    qdf_spin_unlock_bh((((&raw mut (*(target)).HTCRxLock)) as *mut qdf_spinlock));
}

// source line 624
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_recv_init(mut target: *mut _HTC_TARGET) {
    qdf_event_create((((&raw mut (*(target)).ctrl_response_valid)) as *mut qdf_evt));
}

// source line 631
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_wait_recv_ctrl_message(mut target: *mut _HTC_TARGET) -> u32 {
    {
        if ((((debug_htc).CurrentMask) & ((((8 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: +HTCWaitCtrlMessageRecv\n\0".as_ptr()) as *const u8), ((b"htc_wait_recv_ctrl_message\0".as_ptr()) as *const u8));
        }
    }
    if (qdf_wait_single_event((((&raw mut (*(target)).ctrl_response_valid)) as *mut qdf_evt), ((*(target)).HTCInitInfo).htc_ready_timeout_ms)) != 0 {
        {
            if ((((debug_htc).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to receive control message\n\0".as_ptr()) as *const u8), ((b"htc_wait_recv_ctrl_message\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(target)).HTCRxLock)) as *mut qdf_spinlock), ((b"htc_wait_recv_ctrl_message\0".as_ptr()) as *const u8));
    (*(target)).CtrlResponseProcessing = ((1 as i32)) != 0;
    qdf_spin_unlock_bh((((&raw mut (*(target)).HTCRxLock)) as *mut qdf_spinlock));
    {
        if ((((debug_htc).CurrentMask) & ((((8 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: -HTCWaitCtrlMessageRecv success\n\0".as_ptr()) as *const u8), ((b"htc_wait_recv_ctrl_message\0".as_ptr()) as *const u8));
        }
    }
    return (0 as u32);
}

// source line 655
unsafe extern "C" fn htc_process_trailer(mut target: *mut _HTC_TARGET, mut pBuffer: *mut u8, mut Length: i32, mut FromEndpoint: i32) -> i32 {
    let mut pRecord: *mut HTC_RECORD_HDR = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HTC_RECORD_HDR);
    let mut htc_rec_id: u8 = 0 as u8;
    let mut htc_rec_len: u8 = 0 as u8;
    let mut pRecordBuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pOrigBuffer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut origLength: i32 = 0 as i32;
    let mut status: i32 = 0 as i32;
    {
        if ((((debug_htc).CurrentMask) & ((((512 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: +htc_process_trailer (length:%d)\n\0".as_ptr()) as *const u8), ((b"htc_process_trailer\0".as_ptr()) as *const u8), Length);
        }
    }
    if ((((debug_htc).CurrentMask) & ((((512 as i32)) as u32)))) != 0 {
        debug_dump_bytes(pBuffer, ((Length) as u16), ((b"Recv Trailer\0".as_ptr()) as *mut u8));
    }
    pOrigBuffer = pBuffer;
    origLength = Length;
    status = (0 as i32);
    '__kf_loop_1: while ((Length) > ((0 as i32))) {
        if ((((Length) as u64)) < ((4u64))) {
            status = (19 as i32);
            break '__kf_loop_1;
        }
        pRecord = ((pBuffer) as *mut HTC_RECORD_HDR);
        { let __old = Length; let __nv = __old.wrapping_sub((((4u64)) as i32)); Length = __nv; __nv };
        { let __old = pBuffer; let __nv = __old.wrapping_offset(((4u64)) as isize); pBuffer = __nv; __nv };
        htc_rec_len = (((((((*((((pRecord) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
        htc_rec_id = (((((*((((pRecord) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((255 as i32)) as u32)))) as u8);
        if ((((htc_rec_len) as i32)) > (Length)) {
            {
                if ((((debug_htc).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid record length: %d (id:%d) buffer has: %d bytes left\n\0".as_ptr()) as *const u8), ((b"htc_process_trailer\0".as_ptr()) as *const u8), ((htc_rec_len) as i32), ((htc_rec_id) as i32), Length);
                }
            }
            status = (19 as i32);
            break '__kf_loop_1;
        }
        pRecordBuf = pBuffer;
        match ((((htc_rec_id) as i32)) as i128) {
            1 => '__kf_sw_2: {
                if (!(((((htc_rec_len) as u64)) >= ((4u64))))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_recv.c\0".as_ptr()) as *mut u8), (705 as i32), ((b"htc_rec_len >= sizeof(HTC_CREDIT_REPORT)\0".as_ptr()) as *mut u8)) };
                }
                htc_process_credit_rpt(target, ((pRecordBuf) as *mut HTC_CREDIT_REPORT), (({ let __a: u64 = ((htc_rec_len) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32), FromEndpoint);
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                {
                    if ((((debug_htc).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HTC unhandled record: id:%d length:%d\n\0".as_ptr()) as *const u8), ((b"htc_process_trailer\0".as_ptr()) as *const u8), ((htc_rec_id) as i32), ((htc_rec_len) as i32));
                    }
                }
                break '__kf_sw_2;
            },
        }
        if (!(((status) == ((0 as i32))))) {
            break '__kf_loop_1;
        }
        { let __old = pBuffer; let __nv = __old.wrapping_offset((((htc_rec_len) as i32)) as isize); pBuffer = __nv; __nv };
        { let __old = Length; let __nv = __old.wrapping_sub(((htc_rec_len) as i32)); Length = __nv; __nv };
    }
    if (!(((status) == ((0 as i32))))) {
        debug_dump_bytes(pOrigBuffer, ((origLength) as u16), ((b"BAD Recv Trailer\0".as_ptr()) as *mut u8));
    }
    {
        if ((((debug_htc).CurrentMask) & ((((512 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: -htc_process_trailer\n\0".as_ptr()) as *const u8), ((b"htc_process_trailer\0".as_ptr()) as *const u8));
        }
    }
    return status;
}

