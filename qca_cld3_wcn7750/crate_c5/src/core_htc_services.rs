// ===========================================================================
// LAYER 1: Module Core Logic — htc_services
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/htc/htc_services.c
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
    #[unsafe(no_mangle)]
    pub static mut htc_credit_flow: u32 = (((1 as i32)) as u32);
}
pub use __globals::htc_credit_flow;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_htc_connect_service: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad htc_connect_service ; .previous");

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_global_credit_flow_disable() {
    htc_credit_flow = (0 as u32);
}

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_global_credit_flow_enable() {
    htc_credit_flow = (((1 as i32)) as u32);
}

// source line 83
#[inline(always)]
unsafe extern "C" fn htc_alt_data_credit_size_update(mut target: *mut _HTC_TARGET, mut ul_pipe: *mut u8, mut dl_pipe: *mut u8, mut txCreditSize: *mut i32) {
}

// source line 91
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_connect_service(mut HTCHandle: *mut opaque_htc_handle, mut pConnectReq: *mut htc_service_connect_req, mut pConnectResp: *mut htc_service_connect_resp) -> u32 {
    let mut target: *mut _HTC_TARGET = ((HTCHandle) as *mut _HTC_TARGET);
    let mut status: u32 = (0 as u32);
    let mut pSendPacket: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    let mut pResponseMsg: *mut HTC_CONNECT_SERVICE_RESPONSE_MSG = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HTC_CONNECT_SERVICE_RESPONSE_MSG);
    let mut pConnectMsg: *mut HTC_CONNECT_SERVICE_MSG = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HTC_CONNECT_SERVICE_MSG);
    let mut assignedEndpoint: i32 = (9 as i32);
    let mut pEndpoint: *mut _HTC_ENDPOINT = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_ENDPOINT);
    let mut maxMsgSize: u32 = (0 as u32);
    let mut netbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut txAlloc: u8 = 0 as u8;
    let mut length: i32 = 0 as i32;
    let mut disableCreditFlowCtrl: bool = ((0 as i32)) != 0;
    let mut conn_flags: u16 = 0 as u16;
    let mut rsp_msg_id: u16 = 0 as u16;
    let mut rsp_msg_serv_id: u16 = 0 as u16;
    let mut rsp_msg_max_msg_size: u16 = 0 as u16;
    let mut rsp_msg_status: u8 = 0 as u8;
    let mut rsp_msg_end_id: u8 = 0 as u8;
    let mut rsp_msg_serv_meta_len: u8 = 0 as u8;
    let mut ret: i32 = 0 as i32;
    {
        if ((((debug_htc).CurrentMask) & ((((8 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: +htc_connect_service, target:%pK SvcID:0x%X\n\0".as_ptr()) as *const u8), ((b"htc_connect_service\0".as_ptr()) as *const u8), target, (((*(pConnectReq)).service_id) as i32));
        }
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            if (!((((((*(pConnectReq)).service_id) as i32)) != ((0 as i32))))) {
                { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_services.c\0".as_ptr()) as *mut u8), (118 as i32), ((b"pConnectReq->service_id != 0\0".as_ptr()) as *mut u8)) };
            }
            if (((1 as i32)) == ((((*(pConnectReq)).service_id) as i32))) {
                assignedEndpoint = (0 as i32);
                maxMsgSize = (((256 as i32)) as u32);
                txAlloc = (0 as u8);
            } else {
                txAlloc = htc_get_credit_allocation(target, (*(pConnectReq)).service_id);
                if (!((txAlloc) != 0)) {
                    {
                        if ((((debug_htc).CurrentMask) & ((((8 as i32)) as u32)))) != 0 {
                            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Service %d does not allocate target credits!\n\0".as_ptr()) as *const u8), ((b"htc_connect_service\0".as_ptr()) as *const u8), (((*(pConnectReq)).service_id) as i32));
                        }
                    }
                }
                pSendPacket = htc_alloc_control_tx_packet(target);
                if (!(!(pSendPacket).is_null())) {
                    {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_services.c\0".as_ptr()) as *mut u8), (141 as i32), ((b"false\0".as_ptr()) as *mut u8)) };
                    }
                    status = (((2 as i32)) as u32);
                    break '__kf_loop_1;
                }
                netbuf = (((*(pSendPacket)).pNetBufContext) as *mut sk_buff);
                length = (((((8u64)).wrapping_add((((*(pConnectReq)).MetaDataLength) as u64)))) as i32);
                qdf_nbuf_put_tail(netbuf, ((length) as u64));
                pConnectMsg = ((qdf_nbuf_data(netbuf)) as *mut HTC_CONNECT_SERVICE_MSG);
                if (!(!(pConnectMsg).is_null())) {
                    {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_services.c\0".as_ptr()) as *mut u8), (159 as i32), ((b"0\0".as_ptr()) as *mut u8)) };
                    }
                    status = (((5 as i32)) as u32);
                    break '__kf_loop_1;
                }
                qdf_mem_zero(((pConnectMsg) as *mut core::ffi::c_void), (((8u64)) as u32));
                conn_flags = (((((((((*(pConnectReq)).ConnectionFlags) as i32)) & ((!((65280 as i32)))))) | (((((txAlloc) as i32)) << (((8 as i32)) as u32))))) as u16);
                (*((((pConnectMsg) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) = (((((*((((pConnectMsg) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((!((65535 as i32)))) as u32)))) | ((((2 as i32)) as u32)));
                (*((((pConnectMsg) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) = (((((*((((pConnectMsg) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((!((4294901760 as u32)))))) | ((((((((((*(pConnectReq)).service_id) as i32)) << (((16 as i32)) as u32))) as u32)) & ((4294901760 as u32)))));
                (*((((pConnectMsg) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) = (((((*((((pConnectMsg) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))) & ((((!((65535 as i32)))) as u32)))) | (((((((conn_flags) as i32)) & ((65535 as i32)))) as u32)));
                if ((((((*(pConnectReq)).ConnectionFlags) as i32)) & ((8 as i32)))) != 0 {
                    disableCreditFlowCtrl = ((1 as i32)) != 0;
                }
                if (!((htc_credit_flow) != 0)) {
                    disableCreditFlowCtrl = ((1 as i32)) != 0;
                }
                if ((!((*(pConnectReq)).pMetaData).is_null()) && ((((((*(pConnectReq)).MetaDataLength) as i32)) <= ((128 as i32))))) {
                    qdf_mem_copy((((((pConnectMsg) as *mut u8)).wrapping_offset(((8u64)) as isize)) as *mut core::ffi::c_void), (((*(pConnectReq)).pMetaData) as *const core::ffi::c_void), (((*(pConnectReq)).MetaDataLength) as u32));
                    (*((((pConnectMsg) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) = (((((*((((pConnectMsg) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))) & ((((!((16711680 as i32)))) as u32)))) | ((((((((((*(pConnectReq)).MetaDataLength) as i32)) << (((16 as i32)) as u32))) & ((16711680 as i32)))) as u32)));
                }
                {
                    (*(pSendPacket)).pPktContext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                    (*(pSendPacket)).pBuffer = ((pConnectMsg) as *mut u8);
                    (*(pSendPacket)).ActualLength = ((length) as u32);
                    (*(pSendPacket)).Endpoint = (0 as i32);
                    (((*(pSendPacket)).PktInfo).AsTx).Tag = (((1 as i32)) as u16);
                    (((*(pSendPacket)).PktInfo).AsTx).Flags = (0 as u32);
                    (((*(pSendPacket)).PktInfo).AsTx).SendFlags = (0 as u8);
                }
                status = htc_send_pkt(((target) as *mut opaque_htc_handle), pSendPacket);
                pSendPacket = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
                if (((0 as u32)) != (status)) {
                    break '__kf_loop_1;
                }
                status = htc_wait_recv_ctrl_message(target);
                if (((0 as u32)) != (status)) {
                    break '__kf_loop_1;
                }
                pResponseMsg = (((((&raw mut (*(target)).CtrlResponseBuffer)) as *mut u8)) as *mut HTC_CONNECT_SERVICE_RESPONSE_MSG);
                rsp_msg_id = (((((*((((pResponseMsg) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((65535 as i32)) as u32)))) as u16);
                rsp_msg_serv_id = (((((((*((((pResponseMsg) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32))) as u16);
                rsp_msg_status = (((((*((((pResponseMsg) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))) & ((((255 as i32)) as u32)))) as u8);
                rsp_msg_end_id = (((((((*((((pResponseMsg) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
                rsp_msg_max_msg_size = (((((((*((((pResponseMsg) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32))) as u16);
                rsp_msg_serv_meta_len = (((((*((((pResponseMsg) as *mut u32)).wrapping_offset(((2 as i32)) as isize)))) & ((((255 as i32)) as u32)))) as u8);
                if ((((((rsp_msg_id) as i32)) != ((3 as i32)))) || ((((((*(target)).CtrlResponseLength) as u64)) < ((12u64))))) {
                    {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_services.c\0".as_ptr()) as *mut u8), (255 as i32), ((b"false\0".as_ptr()) as *mut u8)) };
                    }
                    status = (((27 as i32)) as u32);
                    break '__kf_loop_1;
                }
                {
                    if ((((debug_htc).CurrentMask) & ((((8 as i32)) as u32)))) != 0 {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: htc_connect_service, service 0x%X connect response from target status:%d, assigned ep: %d\n\0".as_ptr()) as *const u8), ((b"htc_connect_service\0".as_ptr()) as *const u8), ((rsp_msg_serv_id) as i32), ((rsp_msg_status) as i32), ((rsp_msg_end_id) as i32));
                    }
                }
                (*(pConnectResp)).ConnectRespCode = rsp_msg_status;
                if ((((rsp_msg_status) as i32)) != ((0 as i32))) {
                    if (((((((*(pConnectReq)).service_id) as i32)) != ((261 as i32)))) && ((((((*(pConnectReq)).service_id) as i32)) != ((262 as i32))))) {
                        {
                            if ((((debug_htc).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Target failed service 0x%X connect request(status:%d)\n\0".as_ptr()) as *const u8), ((b"htc_connect_service\0".as_ptr()) as *const u8), ((rsp_msg_serv_id) as i32), ((rsp_msg_status) as i32));
                            }
                        }
                    }
                    status = (((27 as i32)) as u32);
                    (*(target)).CtrlResponseProcessing = ((0 as i32)) != 0;
                    break '__kf_loop_1;
                }
                assignedEndpoint = ((rsp_msg_end_id) as i32);
                maxMsgSize = ((rsp_msg_max_msg_size) as u32);
                if ((((!((*(pConnectResp)).pMetaData).is_null()) && (((((rsp_msg_serv_meta_len) as i32)) > ((0 as i32)))))) && (((((rsp_msg_serv_meta_len) as i32)) <= ((128 as i32))))) {
                    let mut copyLength: i32 = { let mut __UNIQUE_ID_x__1180: i32 = (((*(pConnectResp)).BufferLength) as i32);
let mut __UNIQUE_ID_y__1181: i32 = ((rsp_msg_serv_meta_len) as i32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1180) < (__UNIQUE_ID_y__1181)) { __UNIQUE_ID_x__1180 } else { __UNIQUE_ID_y__1181 }) };
                    qdf_mem_copy((((*(pConnectResp)).pMetaData) as *mut core::ffi::c_void), (((((pResponseMsg) as *mut u8)).wrapping_offset(((12u64)) as isize)) as *const core::ffi::c_void), ((copyLength) as u32));
                    (*(pConnectResp)).ActualLength = ((copyLength) as u8);
                }
                (*(target)).CtrlResponseProcessing = ((0 as i32)) != 0;
            }
            status = (((27 as i32)) as u32);
            if ((assignedEndpoint) >= ((9 as i32))) {
                {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_services.c\0".as_ptr()) as *mut u8), (318 as i32), ((b"false\0".as_ptr()) as *mut u8)) };
                }
                break '__kf_loop_1;
            }
            if (((0 as u32)) == (maxMsgSize)) {
                {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_services.c\0".as_ptr()) as *mut u8), (323 as i32), ((b"false\0".as_ptr()) as *mut u8)) };
                }
                break '__kf_loop_1;
            }
            pEndpoint = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset((assignedEndpoint) as isize))) as *mut _HTC_ENDPOINT);
            (*(pEndpoint)).Id = assignedEndpoint;
            if (((((*(pEndpoint)).service_id) as i32)) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc_services.c\0".as_ptr()) as *mut u8), (331 as i32), ((b"false\0".as_ptr()) as *mut u8)) };
                }
                break '__kf_loop_1;
            }
            (*(pConnectResp)).Endpoint = assignedEndpoint;
            (*(pConnectResp)).MaxMsgLength = maxMsgSize;
            (*(pEndpoint)).service_id = (*(pConnectReq)).service_id;
            (*(pEndpoint)).MaxTxQueueDepth = (*(pConnectReq)).MaxSendQueueDepth;
            (*(pEndpoint)).MaxMsgLength = ((maxMsgSize) as i32);
            (*(pEndpoint)).TxCredits = ((txAlloc) as i32);
            (*(pEndpoint)).TxCreditSize = (*(target)).TargetCreditSize;
            (*(pEndpoint)).TxCreditsPerMaxMsg = (({ let __a: u32 = maxMsgSize; let __b: u32 = (((*(target)).TargetCreditSize) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
            if ({ let __a: u32 = maxMsgSize; let __b: u32 = (((*(target)).TargetCreditSize) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
                { let __lp = ((&raw mut (*(pEndpoint)).TxCreditsPerMaxMsg)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            (*(pEndpoint)).EpCallBacks = (*(pConnectReq)).EpCallbacks;
            (*(pEndpoint)).async_update = ((0 as i32)) != 0;
            ret = hif_map_service_to_pipe((*(target)).hif_dev, (*(pEndpoint)).service_id, (((&raw mut (*(pEndpoint)).UL_PipeID)) as *mut u8), (((&raw mut (*(pEndpoint)).DL_PipeID)) as *mut u8), (((&raw mut (*(pEndpoint)).ul_is_polled)) as *mut i32), (((&raw mut (*(pEndpoint)).dl_is_polled)) as *mut i32));
            status = qdf_status_from_os_return(ret);
            if (((0 as u32)) != (status)) {
                break '__kf_loop_1;
            }
            htc_alt_data_credit_size_update(target, (((&raw mut (*(pEndpoint)).UL_PipeID)) as *mut u8), (((&raw mut (*(pEndpoint)).DL_PipeID)) as *mut u8), (((&raw mut (*(pEndpoint)).TxCreditSize)) as *mut i32));
            if ((*(pEndpoint)).ul_is_polled) != 0 {
                qdf_timer_init((((*(target)).osdev) as *mut core::ffi::c_void), (((&raw mut (*(pEndpoint)).ul_poll_timer)) as *mut __qdf_timer_t), Some(htc_send_complete_check_cleanup), ((pEndpoint) as *mut core::ffi::c_void), (0 as u32));
            }
            qdf_trace_msg((((62 as i32)) as u32), (((8 as i32)) as u32), ((b"SVC:0x%4.4X, ULpipe:%d DLpipe:%d id:%d Ready\0".as_ptr()) as *const u8), (((*(pEndpoint)).service_id) as i32), (((*(pEndpoint)).UL_PipeID) as i32), (((*(pEndpoint)).DL_PipeID) as i32), (*(pEndpoint)).Id);
            if (((((disableCreditFlowCtrl) as i32)) != 0) && (((((*(pEndpoint)).TxCreditFlowEnabled) as i32)) != 0)) {
                (*(pEndpoint)).TxCreditFlowEnabled = ((0 as i32)) != 0;
                qdf_trace_msg((((62 as i32)) as u32), (((8 as i32)) as u32), ((b"SVC:0x%4.4X ep:%d TX flow control disabled\0".as_ptr()) as *const u8), (((*(pEndpoint)).service_id) as i32), assignedEndpoint);
            }
        }
        if !(((0 as i32)) != 0) { break '__kf_loop_1; }
    }
    {
        if ((((debug_htc).CurrentMask) & ((((8 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: -htc_connect_service\n\0".as_ptr()) as *const u8), ((b"htc_connect_service\0".as_ptr()) as *const u8));
        }
    }
    return status;
}

// source line 404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_set_credit_distribution(mut HTCHandle: *mut opaque_htc_handle, mut pCreditDistContext: *mut core::ffi::c_void, mut CreditDistFunc: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut htc_endpoint_credit_dist, u32)>, mut CreditInitFunc: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut htc_endpoint_credit_dist, i32)>, mut ServicePriorityOrder: *mut u16, mut ListLength: i32) {
}

// source line 417
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_fw_event_handler(mut context: *mut core::ffi::c_void, mut status: u32) {
    let mut target: *mut _HTC_TARGET = ((context) as *mut _HTC_TARGET);
    let mut initInfo: *mut htc_init_info = (((&raw mut (*(target)).HTCInitInfo)) as *mut htc_init_info);
    if (((*(target)).HTCInitInfo).TargetFailure).is_some() {
        (((*(initInfo)).TargetFailure).unwrap_unchecked())((*(initInfo)).pContext, status);
    }
}

// source line 428
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_set_async_ep(mut HTCHandle: *mut opaque_htc_handle, mut htc_ep_id: i32, mut value: bool) {
    let mut target: *mut _HTC_TARGET = ((HTCHandle) as *mut _HTC_TARGET);
    let mut pEndpoint: *mut _HTC_ENDPOINT = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset((htc_ep_id) as isize))) as *mut _HTC_ENDPOINT);
    (*(pEndpoint)).async_update = value;
    qdf_trace_msg((((62 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: htc_handle %pK, ep %d, value %d\0".as_ptr()) as *const u8), ((b"htc_set_async_ep\0".as_ptr()) as *const u8), HTCHandle, htc_ep_id, ((value) as i32));
}

