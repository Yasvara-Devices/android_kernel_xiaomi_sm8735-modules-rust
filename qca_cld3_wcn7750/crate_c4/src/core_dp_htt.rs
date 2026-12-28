// ===========================================================================
// LAYER 1: Module Core Logic — dp_htt
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_htt.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_htt_htc_pkt_alloc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad htt_htc_pkt_alloc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_htt_htc_pkt_free: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad htt_htc_pkt_free ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_htt_srng_setup: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad htt_srng_setup ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_htt_h2t_full_mon_cfg: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad htt_h2t_full_mon_cfg ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_htt_h2t_rx_ring_cfg: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad htt_h2t_rx_ring_cfg ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_h2t_cfg_stats_msg_send: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_h2t_cfg_stats_msg_send ; .previous");

// source line 78
#[inline(always)]
unsafe extern "C" fn dp_htt_htc_msg_alloc(mut osdev: *mut __qdf_device, mut size: u64, mut reserve: i32, mut align: i32, mut prio: i32) -> *mut sk_buff {
    return qdf_nbuf_alloc_fl(osdev, size, reserve, align, prio, ((b"dp_htt_htc_msg_alloc\0".as_ptr()) as *const u8), (((87 as i32)) as u32));
}

// source line 92
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htt_htc_pkt_alloc(mut soc: *mut htt_soc) -> *mut dp_htt_htc_pkt {
    let mut pkt: *mut dp_htt_htc_pkt_union = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_htt_htc_pkt_union);
    qdf_spin_lock_bh((((&raw mut (*(soc)).htt_tx_mutex)) as *mut qdf_spinlock), ((b"htt_htc_pkt_alloc\0".as_ptr()) as *const u8));
    if !((*(soc)).htt_htc_pkt_freelist).is_null() {
        pkt = (*(soc)).htt_htc_pkt_freelist;
        (*(soc)).htt_htc_pkt_freelist = ((*((*(soc)).htt_htc_pkt_freelist)).u).next;
    }
    qdf_spin_unlock_bh((((&raw mut (*(soc)).htt_tx_mutex)) as *mut qdf_spinlock));
    if (!(!(pkt).is_null())) {
        pkt = ((__qdf_mem_malloc((128u64), ((b"htt_htc_pkt_alloc\0".as_ptr()) as *const u8), (((104 as i32)) as u32))) as *mut dp_htt_htc_pkt_union);
    }
    if (!(!(pkt).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_htt_htc_pkt);
    }
    htc_packet_set_magic_cookie((((&raw mut (((*(pkt)).u).pkt).htc_pkt)) as *mut _HTC_PACKET), (0 as u32));
    return (((&raw mut ((*(pkt)).u).pkt)) as *mut dp_htt_htc_pkt);
}

// source line 117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htt_htc_pkt_free(mut soc: *mut htt_soc, mut pkt: *mut dp_htt_htc_pkt) {
    let mut u_pkt: *mut dp_htt_htc_pkt_union = ((pkt) as *mut dp_htt_htc_pkt_union);
    qdf_spin_lock_bh((((&raw mut (*(soc)).htt_tx_mutex)) as *mut qdf_spinlock), ((b"htt_htc_pkt_free\0".as_ptr()) as *const u8));
    htc_packet_set_magic_cookie((((&raw mut (((*(u_pkt)).u).pkt).htc_pkt)) as *mut _HTC_PACKET), (0 as u32));
    ((*(u_pkt)).u).next = (*(soc)).htt_htc_pkt_freelist;
    (*(soc)).htt_htc_pkt_freelist = u_pkt;
    qdf_spin_unlock_bh((((&raw mut (*(soc)).htt_tx_mutex)) as *mut qdf_spinlock));
}

// source line 132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htt_htc_pkt_pool_free(mut soc: *mut htt_soc) {
    let mut pkt: *mut dp_htt_htc_pkt_union = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_htt_htc_pkt_union);
    let mut next: *mut dp_htt_htc_pkt_union = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_htt_htc_pkt_union);
    pkt = (*(soc)).htt_htc_pkt_freelist;
    '__kf_loop_1: while !(pkt).is_null() {
        next = ((*(pkt)).u).next;
        __qdf_mem_free(((pkt) as *mut core::ffi::c_void));
        pkt = next;
    }
    (*(soc)).htt_htc_pkt_freelist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_htt_htc_pkt_union);
}

// source line 212
unsafe extern "C" fn htt_htc_misc_pkt_pool_free(mut soc: *mut htt_soc) {
    let mut pkt: *mut dp_htt_htc_pkt_union = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_htt_htc_pkt_union);
    let mut next: *mut dp_htt_htc_pkt_union = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_htt_htc_pkt_union);
    let mut netbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    qdf_spin_lock_bh((((&raw mut (*(soc)).htt_tx_mutex)) as *mut qdf_spinlock), ((b"htt_htc_misc_pkt_pool_free\0".as_ptr()) as *const u8));
    pkt = (*(soc)).htt_htc_pkt_misclist;
    '__kf_loop_1: while !(pkt).is_null() {
        next = ((*(pkt)).u).next;
        if ((htc_packet_get_magic_cookie((((&raw mut (((*(pkt)).u).pkt).htc_pkt)) as *mut _HTC_PACKET))) != ((3735928559 as u32))) {
            pkt = next;
            { let __lp = ((&raw mut ((*(soc)).stats).skip_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            continue '__kf_loop_1;
        }
        netbuf = ((((((*(pkt)).u).pkt).htc_pkt).pNetBufContext) as *mut sk_buff);
        qdf_nbuf_unmap((*(soc)).osdev, netbuf, (((1 as i32)) as u32));
        { let __lp = ((&raw mut ((*(soc)).stats).htc_pkt_free)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        qdf_trace_msg((((128 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: Pkt free count %d\0".as_ptr()) as *const u8), ((b"htt_htc_misc_pkt_pool_free\0".as_ptr()) as *const u8), (*(soc)).dp_soc, ((*(soc)).stats).htc_pkt_free);
        qdf_nbuf_free(netbuf);
        __qdf_mem_free(((pkt) as *mut core::ffi::c_void));
        pkt = next;
    }
    (*(soc)).htt_htc_pkt_misclist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_htt_htc_pkt_union);
    qdf_spin_unlock_bh((((&raw mut (*(soc)).htt_tx_mutex)) as *mut qdf_spinlock));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: HTC Packets, fail count = %d, skip count = %d\0".as_ptr()) as *const u8), ((b"htt_htc_misc_pkt_pool_free\0".as_ptr()) as *const u8), ((*(soc)).stats).fail_count, ((*(soc)).stats).skip_count);
}

// source line 251
unsafe extern "C" fn htt_t2h_mac_addr_deswizzle(mut tgt_mac_addr: *mut u8, mut buffer: *mut u8) -> *mut u8 {
    return tgt_mac_addr;
}

// source line 286
unsafe extern "C" fn dp_htt_h2t_send_complete_free_netbuf(mut soc: *mut core::ffi::c_void, mut status: i32, mut netbuf: *mut sk_buff) {
    qdf_nbuf_free(netbuf);
}

// source line 294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_htt_h2t_send_complete(mut context: *mut core::ffi::c_void, mut htc_pkt: *mut _HTC_PACKET) {
    let mut soc: *mut htt_soc = ((context) as *mut htt_soc);
    let mut htt_pkt: *mut dp_htt_htc_pkt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_htt_htc_pkt);
    let mut netbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    htt_pkt = { {
}
(((((((htc_pkt) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_htt_htc_pkt) };
    netbuf = (((*(htc_pkt)).pNetBufContext) as *mut sk_buff);
    qdf_nbuf_free(netbuf);
    htt_htc_pkt_free(soc, htt_pkt);
}

// source line 351
unsafe extern "C" fn dp_htt_h2t_add_tcl_metadata_ver_v1(mut soc: *mut htt_soc, mut msg: *mut *mut sk_buff) -> i32 {
    let mut msg_word: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    (*(msg)) = dp_htt_htc_msg_alloc((*(soc)).osdev, (12 as u64), (((8 as u64)) as i32), (4 as i32), (1 as i32));
    if (!(!((*(msg))).is_null())) {
        return (2 as i32);
    }
    if (!(!(qdf_nbuf_put_tail((*(msg)), (((4 as i32)) as u64))).is_null())) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to expand head for HTT_H2T_MSG_TYPE_VERSION_REQ msg\0".as_ptr()) as *const u8), ((b"dp_htt_h2t_add_tcl_metadata_ver_v1\0".as_ptr()) as *const u8));
        return (16 as i32);
    }
    msg_word = ((qdf_nbuf_data((*(msg)))) as *mut u32);
    qdf_nbuf_push_head((*(msg)), (0 as u64));
    (*(msg_word)) = (0 as u32);
    {
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
    }
    return (0 as i32);
}

// source line 461
unsafe extern "C" fn dp_htt_h2t_add_tcl_metadata_ver(mut soc: *mut htt_soc, mut msg: *mut *mut sk_buff) -> i32 {
    return dp_htt_h2t_add_tcl_metadata_ver_v1(soc, msg);
}

// source line 473
unsafe extern "C" fn htt_h2t_ver_req_msg(mut soc: *mut htt_soc) -> i32 {
    let mut pkt: *mut dp_htt_htc_pkt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_htt_htc_pkt);
    let mut msg: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = ((dp_htt_h2t_add_tcl_metadata_ver(soc, (((&raw mut (msg))) as *mut *mut sk_buff))) as u32);
    if ((status) != ((0 as u32))) {
        return ((status) as i32);
    }
    pkt = htt_htc_pkt_alloc(soc);
    if (!(!(pkt).is_null())) {
        qdf_nbuf_free(msg);
        return (16 as i32);
    }
    (*(pkt)).soc_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    {
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pPktContext = ((dp_htt_h2t_send_complete_free_netbuf as *const ()) as *mut core::ffi::c_void);
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pBuffer = qdf_nbuf_data(msg);
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).ActualLength = ((qdf_nbuf_len(msg)) as u32);
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).Endpoint = (*(soc)).htc_endpoint;
        (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).Tag = (((14 as i32)) as u16);
        (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).Flags = (0 as u32);
        (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).SendFlags = (0 as u8);
    }
    {
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pNetBufContext = ((msg) as *mut core::ffi::c_void);
    }
    status = DP_HTT_SEND_HTC_PKT(soc, pkt, (0 as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
    if ((status) != ((0 as u32))) {
        qdf_nbuf_free(msg);
        htt_htc_pkt_free(soc, pkt);
    }
    return ((status) as i32);
}

// source line 768
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htt_srng_setup(mut soc: *mut htt_soc, mut mac_id: i32, mut hal_ring_hdl: *mut hal_ring_handle, mut hal_ring_type: i32) -> i32 {
    let mut pkt: *mut dp_htt_htc_pkt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_htt_htc_pkt);
    let mut htt_msg: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msg_word: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut srng_params: hal_srng_params = core::mem::zeroed::<hal_srng_params>();
    let mut hp_addr: u64 = 0 as u64;
    let mut tp_addr: u64 = 0 as u64;
    let mut ring_entry_size: u32 = 0 as u32;
    let mut htt_ring_type: i32 = 0 as i32;
    let mut htt_ring_id: i32 = 0 as i32;
    let mut htt_logger_bufp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut target_pdev_id: i32 = 0 as i32;
    let mut lmac_id: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    '__lbl_fail0: {
        '__lbl_fail1: {
            ring_entry_size = hal_srng_get_entrysize((((*(soc)).hal_soc) as *mut core::ffi::c_void), hal_ring_type);
            lmac_id = dp_get_lmac_id_for_pdev_id((*(soc)).dp_soc, (0 as u32), ((mac_id) as u32));
            ring_entry_size = ((ring_entry_size) >> (((2 as i32)) as u32));
            htt_msg = dp_htt_htc_msg_alloc((*(soc)).osdev, (64 as u64), (((8 as u64)) as i32), (4 as i32), (1 as i32));
            if (!(!(htt_msg).is_null())) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: htt_msg alloc failed ring type %d\0".as_ptr()) as *const u8), ((b"htt_srng_setup\0".as_ptr()) as *const u8), hal_ring_type);
                break '__lbl_fail0;
            }
            hal_get_srng_params((*(soc)).hal_soc, hal_ring_hdl, (((&raw mut (srng_params))) as *mut hal_srng_params));
            hp_addr = hal_srng_get_hp_addr((((*(soc)).hal_soc) as *mut core::ffi::c_void), hal_ring_hdl);
            tp_addr = hal_srng_get_tp_addr((((*(soc)).hal_soc) as *mut core::ffi::c_void), hal_ring_hdl);
            match ((hal_ring_type) as i128) {
                14 => '__kf_sw_1: {
                    if (((((srng_params).ring_id) as i32)) == ((((184 as i32)).wrapping_add(((lmac_id).wrapping_mul((16 as i32))))))) {
                        htt_ring_id = (5 as i32);
                        htt_ring_type = (2 as i32);
                    } else {
                        if (((((srng_params).ring_id) as i32)) == ((((185 as i32)).wrapping_add(((lmac_id).wrapping_mul((16 as i32))))))) {
                            htt_ring_id = (0 as i32);
                            htt_ring_type = (1 as i32);
                        } else {
                            if (((((srng_params).ring_id) as i32)) == ((((186 as i32)).wrapping_add(((lmac_id).wrapping_mul((16 as i32))))))) {
                                htt_ring_id = (13 as i32);
                                htt_ring_type = (2 as i32);
                            } else {
                                qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Ring %d currently not supported\0".as_ptr()) as *const u8), ((b"htt_srng_setup\0".as_ptr()) as *const u8), (((srng_params).ring_id) as i32));
                                break '__lbl_fail1;
                            }
                        }
                    }
                    break '__kf_sw_1;
                },
                16 => '__kf_sw_1: {
                    htt_ring_id = ((dp_htt_get_mon_htt_ring_id((*(soc)).dp_soc, (((16 as i32)) as u32))) as i32);
                    htt_ring_type = (1 as i32);
                    break '__kf_sw_1;
                },
                17 => '__kf_sw_1: {
                    htt_ring_id = (1 as i32);
                    htt_ring_type = (1 as i32);
                    break '__kf_sw_1;
                },
                18 => '__kf_sw_1: {
                    htt_ring_id = ((dp_htt_get_mon_htt_ring_id((*(soc)).dp_soc, (((18 as i32)) as u32))) as i32);
                    htt_ring_type = (0 as i32);
                    break '__kf_sw_1;
                },
                19 => '__kf_sw_1: {
                    htt_ring_id = (3 as i32);
                    htt_ring_type = (1 as i32);
                    break '__kf_sw_1;
                },
                15 => '__kf_sw_1: {
                    htt_ring_id = (7 as i32);
                    htt_ring_type = (0 as i32);
                    break '__kf_sw_1;
                },
                24 => '__kf_sw_1: {
                    htt_ring_id = (9 as i32);
                    htt_ring_type = (1 as i32);
                    break '__kf_sw_1;
                },
                25 => '__kf_sw_1: {
                    htt_ring_id = (10 as i32);
                    htt_ring_type = (0 as i32);
                    break '__kf_sw_1;
                },
                27 => '__kf_sw_1: {
                    htt_ring_id = (3 as i32);
                    htt_ring_type = (1 as i32);
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Ring currently not supported\0".as_ptr()) as *const u8), ((b"htt_srng_setup\0".as_ptr()) as *const u8));
                    break '__lbl_fail1;
                },
            }
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: ring_type %d ring_id %d htt_ring_id %d hp_addr 0x%llx tp_addr 0x%llx\0".as_ptr()) as *const u8), ((b"htt_srng_setup\0".as_ptr()) as *const u8), hal_ring_type, (((srng_params).ring_id) as i32), htt_ring_id, hp_addr, tp_addr);
            if ((qdf_nbuf_put_tail(htt_msg, (56u64))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to expand head for SRING_SETUP msg\0".as_ptr()) as *const u8), ((b"htt_srng_setup\0".as_ptr()) as *const u8));
                return (16 as i32);
            }
            msg_word = ((qdf_nbuf_data(htt_msg)) as *mut u32);
            qdf_nbuf_push_head(htt_msg, (0 as u64));
            (*(msg_word)) = (0 as u32);
            htt_logger_bufp = ((msg_word) as *mut u8);
            {
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((11 as i32)) as u32))); *__lp = __nv; __nv };
            }
            target_pdev_id = dp_get_target_pdev_id_for_host_pdev_id((*(soc)).dp_soc, ((mac_id) as u32));
            if ((((htt_ring_type) == ((1 as i32)))) || (((htt_ring_type) == ((0 as i32))))) {
                if (!((!((((target_pdev_id) & ((!((255 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (930 as i32), ((b"!((target_pdev_id) & ~((HTT_SRING_SETUP_PDEV_ID_M) >> (HTT_SRING_SETUP_PDEV_ID_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((((target_pdev_id) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            } else {
                if (!((!((((mac_id) & ((!((255 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (932 as i32), ((b"!((mac_id) & ~((HTT_SRING_SETUP_PDEV_ID_M) >> (HTT_SRING_SETUP_PDEV_ID_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((((mac_id) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: mac_id %d\0".as_ptr()) as *const u8), ((b"htt_srng_setup\0".as_ptr()) as *const u8), mac_id);
            {
                if (!((!((((((htt_ring_type) as u32)) & ((!((255 as u32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (935 as i32), ((b"!((htt_ring_type) & ~((HTT_SRING_SETUP_RING_TYPE_M) >> (HTT_SRING_SETUP_RING_TYPE_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((((htt_ring_type) << (((24 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                if (!((!((((htt_ring_id) & ((!((255 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (939 as i32), ((b"!((htt_ring_id) & ~((HTT_SRING_SETUP_RING_ID_M) >> (HTT_SRING_SETUP_RING_ID_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((((htt_ring_id) << (((16 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
            (*(msg_word)) = (0 as u32);
            {
                if (!((!(((((((srng_params).ring_base_paddr) & ((((4294967295 as u32)) as u64)))) & ((((!((4294967295 as u32)))) as u64)))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (945 as i32), ((b"!((srng_params.ring_base_paddr & 0xffffffff) & ~((HTT_SRING_SETUP_RING_BASE_ADDR_LO_M) >> (HTT_SRING_SETUP_RING_BASE_ADDR_LO_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((srng_params).ring_base_paddr) & ((((4294967295 as u32)) as u64)))) as u32))); *__lp = __nv; __nv };
            }
            { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
            (*(msg_word)) = (0 as u32);
            {
                if (!((!(((((((srng_params).ring_base_paddr) >> (((32 as i32)) as u32))) & ((((!((4294967295 as u32)))) as u64)))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (951 as i32), ((b"!(((uint64_t)srng_params.ring_base_paddr >> 32) & ~((HTT_SRING_SETUP_RING_BASE_ADDR_HI_M) >> (HTT_SRING_SETUP_RING_BASE_ADDR_HI_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((srng_params).ring_base_paddr) >> (((32 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
            (*(msg_word)) = (0 as u32);
            {
                if (!((!((((ring_entry_size) & ((((!((255 as i32)))) as u32)))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (956 as i32), ((b"!((ring_entry_size) & ~((HTT_SRING_SETUP_ENTRY_SIZE_M) >> (HTT_SRING_SETUP_ENTRY_SIZE_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((ring_entry_size) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
            }
            {
                if (!((!((((((ring_entry_size).wrapping_mul((srng_params).num_entries))) & ((((!((65535 as i32)))) as u32)))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (958 as i32), ((b"!(((ring_entry_size * srng_params.num_entries)) & ~((HTT_SRING_SETUP_RING_SIZE_M) >> (HTT_SRING_SETUP_RING_SIZE_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((ring_entry_size).wrapping_mul((srng_params).num_entries)))); *__lp = __nv; __nv };
            }
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: entry_size %d\0".as_ptr()) as *const u8), ((b"htt_srng_setup\0".as_ptr()) as *const u8), ring_entry_size);
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: num_entries %d\0".as_ptr()) as *const u8), ((b"htt_srng_setup\0".as_ptr()) as *const u8), (srng_params).num_entries);
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: ring_size %d\0".as_ptr()) as *const u8), ((b"htt_srng_setup\0".as_ptr()) as *const u8), ((ring_entry_size).wrapping_mul((srng_params).num_entries)));
            if ((htt_ring_type) == ((1 as i32))) {
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((33554432 as i32)) as u32))); *__lp = __nv; __nv };
            }
            {
                if (!((!(((((((!((!(((((srng_params).flags) & ((((8 as i32)) as u32)))) != 0))))) as i32)) & ((!((1 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (966 as i32), ((b"!((!!(srng_params.flags & 0x00000008)) & ~((HTT_SRING_SETUP_RING_MISC_CFG_FLAG_MSI_SWAP_M) >> (HTT_SRING_SETUP_RING_MISC_CFG_FLAG_MSI_SWAP_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((!((!(((((srng_params).flags) & ((((8 as i32)) as u32)))) != 0))))) as i32)) << (((27 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                if (!((!(((((((!((!(((((srng_params).flags) & ((((32 as i32)) as u32)))) != 0))))) as i32)) & ((!((1 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (968 as i32), ((b"!((!!(srng_params.flags & 0x00000020)) & ~((HTT_SRING_SETUP_RING_MISC_CFG_FLAG_TLV_SWAP_M) >> (HTT_SRING_SETUP_RING_MISC_CFG_FLAG_TLV_SWAP_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((!((!(((((srng_params).flags) & ((((32 as i32)) as u32)))) != 0))))) as i32)) << (((29 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                if (!((!(((((((!((!(((((srng_params).flags) & ((((16 as i32)) as u32)))) != 0))))) as i32)) & ((!((1 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (970 as i32), ((b"!((!!(srng_params.flags & 0x00000010)) & ~((HTT_SRING_SETUP_RING_MISC_CFG_FLAG_HOST_FW_SWAP_M) >> (HTT_SRING_SETUP_RING_MISC_CFG_FLAG_HOST_FW_SWAP_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((!((!(((((srng_params).flags) & ((((16 as i32)) as u32)))) != 0))))) as i32)) << (((28 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
            (*(msg_word)) = (0 as u32);
            {
                if (!((!((((((hp_addr) & ((((4294967295 as u32)) as u64)))) & ((((!((4294967295 as u32)))) as u64)))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (976 as i32), ((b"!((hp_addr & 0xffffffff) & ~((HTT_SRING_SETUP_HEAD_OFFSET32_REMOTE_BASE_ADDR_LO_M) >> (HTT_SRING_SETUP_HEAD_OFFSET32_REMOTE_BASE_ADDR_LO_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((((hp_addr) & ((((4294967295 as u32)) as u64)))) as u32))); *__lp = __nv; __nv };
            }
            { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
            (*(msg_word)) = (0 as u32);
            {
                if (!((!((((((hp_addr) >> (((32 as i32)) as u32))) & ((((!((4294967295 as u32)))) as u64)))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (982 as i32), ((b"!(((uint64_t)hp_addr >> 32) & ~((HTT_SRING_SETUP_HEAD_OFFSET32_REMOTE_BASE_ADDR_HI_M) >> (HTT_SRING_SETUP_HEAD_OFFSET32_REMOTE_BASE_ADDR_HI_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((((hp_addr) >> (((32 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
            (*(msg_word)) = (0 as u32);
            {
                if (!((!((((((tp_addr) & ((((4294967295 as u32)) as u64)))) & ((((!((4294967295 as u32)))) as u64)))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (988 as i32), ((b"!((tp_addr & 0xffffffff) & ~((HTT_SRING_SETUP_TAIL_OFFSET32_REMOTE_BASE_ADDR_LO_M) >> (HTT_SRING_SETUP_TAIL_OFFSET32_REMOTE_BASE_ADDR_LO_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((((tp_addr) & ((((4294967295 as u32)) as u64)))) as u32))); *__lp = __nv; __nv };
            }
            { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
            (*(msg_word)) = (0 as u32);
            {
                if (!((!((((((tp_addr) >> (((32 as i32)) as u32))) & ((((!((4294967295 as u32)))) as u64)))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (994 as i32), ((b"!(((uint64_t)tp_addr >> 32) & ~((HTT_SRING_SETUP_TAIL_OFFSET32_REMOTE_BASE_ADDR_HI_M) >> (HTT_SRING_SETUP_TAIL_OFFSET32_REMOTE_BASE_ADDR_HI_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((((tp_addr) >> (((32 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
            (*(msg_word)) = (0 as u32);
            {
                if (!((!(((((((srng_params).msi_addr) & ((((4294967295 as u32)) as u64)))) & ((((!((4294967295 as u32)))) as u64)))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1000 as i32), ((b"!((srng_params.msi_addr & 0xffffffff) & ~((HTT_SRING_SETUP_RING_MSI_ADDR_LO_M) >> (HTT_SRING_SETUP_RING_MSI_ADDR_LO_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((srng_params).msi_addr) & ((((4294967295 as u32)) as u64)))) as u32))); *__lp = __nv; __nv };
            }
            { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
            (*(msg_word)) = (0 as u32);
            {
                if (!((!(((((((srng_params).msi_addr) >> (((32 as i32)) as u32))) & ((((!((4294967295 as u32)))) as u64)))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1006 as i32), ((b"!(((uint64_t)(srng_params.msi_addr) >> 32) & ~((HTT_SRING_SETUP_RING_MSI_ADDR_HI_M) >> (HTT_SRING_SETUP_RING_MSI_ADDR_HI_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((srng_params).msi_addr) >> (((32 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
            (*(msg_word)) = (0 as u32);
            {
                if (!((!(((((srng_params).msi_data) & ((!((4294967295 as u32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1012 as i32), ((b"!(((( __le32)(__u32)(srng_params.msi_data))) & ~((HTT_SRING_SETUP_RING_MSI_DATA_M) >> (HTT_SRING_SETUP_RING_MSI_DATA_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((srng_params).msi_data)); *__lp = __nv; __nv };
            }
            { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
            (*(msg_word)) = (0 as u32);
            {
                if (!((!(((((((srng_params).intr_batch_cntr_thres_entries).wrapping_mul(ring_entry_size))) & ((((!((32767 as i32)))) as u32)))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1019 as i32), ((b"!((srng_params.intr_batch_cntr_thres_entries * ring_entry_size) & ~((HTT_SRING_SETUP_INTR_BATCH_COUNTER_TH_M) >> (HTT_SRING_SETUP_INTR_BATCH_COUNTER_TH_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((srng_params).intr_batch_cntr_thres_entries).wrapping_mul(ring_entry_size)))); *__lp = __nv; __nv };
            }
            {
                if (!((!(((((((srng_params).intr_timer_thres_us) >> (((3 as i32)) as u32))) & ((!((65535 as u32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1021 as i32), ((b"!((srng_params.intr_timer_thres_us >> 3) & ~((HTT_SRING_SETUP_INTR_TIMER_TH_M) >> (HTT_SRING_SETUP_INTR_TIMER_TH_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((srng_params).intr_timer_thres_us) >> (((3 as i32)) as u32))) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
            }
            { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
            (*(msg_word)) = (0 as u32);
            if ((((srng_params).flags) & ((((65536 as i32)) as u32)))) != 0 {
                {
                    if (!((!(((((srng_params).low_threshold) & ((((!((65535 as i32)))) as u32)))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1031 as i32), ((b"!((srng_params.low_threshold) & ~((HTT_SRING_SETUP_INTR_LOW_TH_M) >> (HTT_SRING_SETUP_INTR_LOW_TH_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((srng_params).low_threshold)); *__lp = __nv; __nv };
                }
            }
            pkt = htt_htc_pkt_alloc(soc);
            if (!(!(pkt).is_null())) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pkt alloc failed, ring_type %d ring_id %d htt_ring_id %d\0".as_ptr()) as *const u8), ((b"htt_srng_setup\0".as_ptr()) as *const u8), hal_ring_type, (((srng_params).ring_id) as i32), htt_ring_id);
                break '__lbl_fail1;
            }
            (*(pkt)).soc_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            {
                (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pPktContext = ((dp_htt_h2t_send_complete_free_netbuf as *const ()) as *mut core::ffi::c_void);
                (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pBuffer = qdf_nbuf_data(htt_msg);
                (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).ActualLength = ((qdf_nbuf_len(htt_msg)) as u32);
                (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).Endpoint = (*(soc)).htc_endpoint;
                (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).Tag = (((13 as i32)) as u16);
                (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).Flags = (0 as u32);
                (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).SendFlags = (0 as u8);
            }
            {
                (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pNetBufContext = ((htt_msg) as *mut core::ffi::c_void);
            }
            status = DP_HTT_SEND_HTC_PKT(soc, pkt, (((11 as i32)) as u8), htt_logger_bufp);
            if ((status) != ((0 as u32))) {
                qdf_nbuf_free(htt_msg);
                htt_htc_pkt_free(soc, pkt);
            }
            return ((status) as i32);
        } // label: fail1
        qdf_nbuf_free(htt_msg);
    } // label: fail0
    return (16 as i32);
    0 as i32
}

// source line 1182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htt_h2t_full_mon_cfg(mut htt_soc: *mut htt_soc, mut pdev_id: u8, mut config: u32) -> i32 {
    return (0 as i32);
}

// source line 1220
#[inline(always)]
unsafe extern "C" fn dp_mon_rx_enable_phy_errors(mut msg_word: *mut u32, mut htt_tlv_filter: *mut htt_rx_ring_tlv_filter) {
}

// source line 1226
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htt_h2t_rx_ring_cfg(mut htt_soc: *mut htt_soc, mut pdev_id: i32, mut hal_ring_hdl: *mut hal_ring_handle, mut hal_ring_type: i32, mut ring_buf_size: i32, mut htt_tlv_filter: *mut htt_rx_ring_tlv_filter) -> i32 {
    let mut soc: *mut htt_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut htt_soc);
    let mut pkt: *mut dp_htt_htc_pkt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_htt_htc_pkt);
    let mut htt_msg: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msg_word: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut msg_word_data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut srng_params: hal_srng_params = core::mem::zeroed::<hal_srng_params>();
    let mut htt_ring_type: u32 = 0 as u32;
    let mut htt_ring_id: u32 = 0 as u32;
    let mut tlv_filter: u32 = 0 as u32;
    let mut htt_logger_bufp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cfg_dp_soc_ctxt);
    let mut mon_drop_th: u32 = 0 as u32;
    let mut target_pdev_id: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    '__lbl_fail0: {
        '__lbl_fail1: {
            soc = htt_soc;
            wlan_cfg_ctx = (*((*(soc)).dp_soc)).wlan_cfg_ctx;
            mon_drop_th = ((wlan_cfg_get_mon_drop_thresh(wlan_cfg_ctx)) as u32);
            htt_msg = dp_htt_htc_msg_alloc((*(soc)).osdev, (140 as u64), (((8 as u64)) as i32), (4 as i32), (1 as i32));
            if (!(!(htt_msg).is_null())) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: htt_msg alloc failed ring type %d\0".as_ptr()) as *const u8), ((b"htt_h2t_rx_ring_cfg\0".as_ptr()) as *const u8), hal_ring_type);
                break '__lbl_fail0;
            }
            hal_get_srng_params((*(soc)).hal_soc, hal_ring_hdl, (((&raw mut (srng_params))) as *mut hal_srng_params));
            match ((hal_ring_type) as i128) {
                14 => '__kf_sw_1: {
                    htt_ring_id = (0 as u32);
                    htt_ring_type = (((1 as i32)) as u32);
                    break '__kf_sw_1;
                },
                16 => '__kf_sw_1: {
                    htt_ring_id = dp_htt_get_mon_htt_ring_id((*(soc)).dp_soc, (((16 as i32)) as u32));
                    htt_ring_type = (((1 as i32)) as u32);
                    break '__kf_sw_1;
                },
                17 => '__kf_sw_1: {
                    htt_ring_id = (((1 as i32)) as u32);
                    htt_ring_type = (((1 as i32)) as u32);
                    break '__kf_sw_1;
                },
                18 => '__kf_sw_1: {
                    htt_ring_id = dp_htt_get_mon_htt_ring_id((*(soc)).dp_soc, (((18 as i32)) as u32));
                    htt_ring_type = (0 as u32);
                    break '__kf_sw_1;
                },
                19 => '__kf_sw_1: {
                    htt_ring_id = (((3 as i32)) as u32);
                    htt_ring_type = (((1 as i32)) as u32);
                    break '__kf_sw_1;
                },
                15 => '__kf_sw_1: {
                    htt_ring_id = (((7 as i32)) as u32);
                    htt_ring_type = (0 as u32);
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Ring currently not supported\0".as_ptr()) as *const u8), ((b"htt_h2t_rx_ring_cfg\0".as_ptr()) as *const u8));
                    break '__lbl_fail1;
                },
            }
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: ring_type %d ring_id %d htt_ring_id %d\0".as_ptr()) as *const u8), ((b"htt_h2t_rx_ring_cfg\0".as_ptr()) as *const u8), hal_ring_type, (((srng_params).ring_id) as i32), htt_ring_id);
            if ((qdf_nbuf_put_tail(htt_msg, (132u64))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to expand head for RX Ring Cfg msg\0".as_ptr()) as *const u8), ((b"htt_h2t_rx_ring_cfg\0".as_ptr()) as *const u8));
                break '__lbl_fail1;
            }
            msg_word = ((qdf_nbuf_data(htt_msg)) as *mut u32);
            qdf_nbuf_push_head(htt_msg, (0 as u64));
            htt_logger_bufp = ((msg_word) as *mut u8);
            (*(msg_word)) = (0 as u32);
            {
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((12 as i32)) as u32))); *__lp = __nv; __nv };
            }
            dp_rx_mon_enable((*(soc)).dp_soc, msg_word, htt_tlv_filter);
            target_pdev_id = dp_get_target_pdev_id_for_host_pdev_id((*(soc)).dp_soc, ((pdev_id) as u32));
            if ((((((htt_ring_type) == ((((2 as i32)) as u32)))) || (((htt_ring_type) == ((((1 as i32)) as u32)))))) || (((htt_ring_type) == ((0 as u32))))) {
                if (!((!((((target_pdev_id) & ((!((255 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1331 as i32), ((b"!((target_pdev_id) & ~((HTT_RX_RING_SELECTION_CFG_PDEV_ID_M) >> (HTT_RX_RING_SELECTION_CFG_PDEV_ID_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((((target_pdev_id) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                if (!((!((((htt_ring_id) & ((((!((255 as i32)))) as u32)))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1336 as i32), ((b"!((htt_ring_id) & ~((HTT_RX_RING_SELECTION_CFG_RING_ID_M) >> (HTT_RX_RING_SELECTION_CFG_RING_ID_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((htt_ring_id) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
            }
            {
                if (!((!(((((((!((!(((((srng_params).flags) & ((((8 as i32)) as u32)))) != 0))))) as i32)) & ((!((1 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1339 as i32), ((b"!((!!(srng_params.flags & 0x00000008)) & ~((HTT_RX_RING_SELECTION_CFG_STATUS_TLV_SWAP_M) >> (HTT_RX_RING_SELECTION_CFG_STATUS_TLV_SWAP_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((!((!(((((srng_params).flags) & ((((8 as i32)) as u32)))) != 0))))) as i32)) << (((24 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                if (!((!((((((htt_rx_ring_tlv_filter::__bf_get_offset_valid(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((!((1 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1342 as i32), ((b"!((htt_tlv_filter->offset_valid) & ~((HTT_RX_RING_SELECTION_CFG_RX_OFFSETS_VALID_M) >> (HTT_RX_RING_SELECTION_CFG_RX_OFFSETS_VALID_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((htt_rx_ring_tlv_filter::__bf_get_offset_valid(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) << (((26 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            if ((mon_drop_th) > ((0 as u32))) {
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((134217728 as i32)) as u32))); *__lp = __nv; __nv };
            } else {
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
            }
            { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
            (*(msg_word)) = (0 as u32);
            {
                if (!((!((((ring_buf_size) & ((!((65535 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1355 as i32), ((b"!((ring_buf_size) & ~((HTT_RX_RING_SELECTION_CFG_RING_BUFFER_SIZE_M) >> (HTT_RX_RING_SELECTION_CFG_RING_BUFFER_SIZE_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((ring_buf_size) as u32))); *__lp = __nv; __nv };
            }
            dp_mon_rx_packet_length_set((*(soc)).dp_soc, msg_word, htt_tlv_filter);
            dp_mon_rx_hdr_length_set((*(soc)).dp_soc, msg_word, htt_tlv_filter);
            dp_mon_rx_mac_filter_set((*(soc)).dp_soc, msg_word, htt_tlv_filter);
            { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
            (*(msg_word)) = (0 as u32);
            if (htt_rx_ring_tlv_filter::__bf_get_enable_fp(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) != 0 {
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((1 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1370 as i32), ((b"!(((htt_tlv_filter->fp_mgmt_filter & 0x0001) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_FP_MGMT_0000_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_FP_MGMT_0000_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((1 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((2 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1374 as i32), ((b"!(((htt_tlv_filter->fp_mgmt_filter & 0x0002) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_FP_MGMT_0001_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_FP_MGMT_0001_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((2 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((3 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((4 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1378 as i32), ((b"!(((htt_tlv_filter->fp_mgmt_filter & 0x0004) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_FP_MGMT_0010_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_FP_MGMT_0010_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((4 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((6 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((8 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1382 as i32), ((b"!(((htt_tlv_filter->fp_mgmt_filter & 0x0008) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_FP_MGMT_0011_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_FP_MGMT_0011_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((8 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((9 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((16 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1386 as i32), ((b"!(((htt_tlv_filter->fp_mgmt_filter & 0x0010) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_FP_MGMT_0100_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_FP_MGMT_0100_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((16 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((12 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((32 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1390 as i32), ((b"!(((htt_tlv_filter->fp_mgmt_filter & 0x0020) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_FP_MGMT_0101_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_FP_MGMT_0101_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((32 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((15 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((64 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1394 as i32), ((b"!(((htt_tlv_filter->fp_mgmt_filter & 0x0040) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_FP_MGMT_0110_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_FP_MGMT_0110_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((64 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((18 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((128 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1399 as i32), ((b"!(((htt_tlv_filter->fp_mgmt_filter & 0x0080) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_FP_MGMT_0111_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_FP_MGMT_0111_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((128 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((21 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((256 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1403 as i32), ((b"!(((htt_tlv_filter->fp_mgmt_filter & 0x0100) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_FP_MGMT_1000_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_FP_MGMT_1000_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((256 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((24 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((512 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1407 as i32), ((b"!(((htt_tlv_filter->fp_mgmt_filter & 0x0200) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_FP_MGMT_1001_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_FP_MGMT_1001_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((512 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((27 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
            }
            if (htt_rx_ring_tlv_filter::__bf_get_enable_md(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) != 0 {
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((1 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1415 as i32), ((b"!(((htt_tlv_filter->md_mgmt_filter & 0x0001) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MD_MGMT_0000_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MD_MGMT_0000_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((1 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((1 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((2 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1419 as i32), ((b"!(((htt_tlv_filter->md_mgmt_filter & 0x0002) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MD_MGMT_0001_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MD_MGMT_0001_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((2 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((4 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((4 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1423 as i32), ((b"!(((htt_tlv_filter->md_mgmt_filter & 0x0004) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MD_MGMT_0010_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MD_MGMT_0010_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((4 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((7 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((8 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1427 as i32), ((b"!(((htt_tlv_filter->md_mgmt_filter & 0x0008) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MD_MGMT_0011_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MD_MGMT_0011_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((8 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((10 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((16 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1431 as i32), ((b"!(((htt_tlv_filter->md_mgmt_filter & 0x0010) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MD_MGMT_0100_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MD_MGMT_0100_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((16 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((13 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((32 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1435 as i32), ((b"!(((htt_tlv_filter->md_mgmt_filter & 0x0020) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MD_MGMT_0101_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MD_MGMT_0101_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((32 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((16 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((64 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1439 as i32), ((b"!(((htt_tlv_filter->md_mgmt_filter & 0x0040) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MD_MGMT_0110_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MD_MGMT_0110_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((64 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((19 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((128 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1444 as i32), ((b"!(((htt_tlv_filter->md_mgmt_filter & 0x0080) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MD_MGMT_0111_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MD_MGMT_0111_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((128 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((22 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((256 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1448 as i32), ((b"!(((htt_tlv_filter->md_mgmt_filter & 0x0100) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MD_MGMT_1000_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MD_MGMT_1000_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((256 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((25 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((512 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1452 as i32), ((b"!(((htt_tlv_filter->md_mgmt_filter & 0x0200) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MD_MGMT_1001_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MD_MGMT_1001_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((512 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((28 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
            }
            if (htt_rx_ring_tlv_filter::__bf_get_enable_mo(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) != 0 {
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((1 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1460 as i32), ((b"!(((htt_tlv_filter->mo_mgmt_filter & 0x0001) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MO_MGMT_0000_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MO_MGMT_0000_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((1 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((2 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((2 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1464 as i32), ((b"!(((htt_tlv_filter->mo_mgmt_filter & 0x0002) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MO_MGMT_0001_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MO_MGMT_0001_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((2 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((5 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((4 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1468 as i32), ((b"!(((htt_tlv_filter->mo_mgmt_filter & 0x0004) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MO_MGMT_0010_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MO_MGMT_0010_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((4 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((8 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1472 as i32), ((b"!(((htt_tlv_filter->mo_mgmt_filter & 0x0008) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MO_MGMT_0011_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MO_MGMT_0011_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((8 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((11 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((16 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1476 as i32), ((b"!(((htt_tlv_filter->mo_mgmt_filter & 0x0010) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MO_MGMT_0100_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MO_MGMT_0100_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((16 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((14 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((32 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1480 as i32), ((b"!(((htt_tlv_filter->mo_mgmt_filter & 0x0020) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MO_MGMT_0101_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MO_MGMT_0101_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((32 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((17 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((64 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1484 as i32), ((b"!(((htt_tlv_filter->mo_mgmt_filter & 0x0040) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MO_MGMT_0110_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MO_MGMT_0110_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((64 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((20 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((128 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1489 as i32), ((b"!(((htt_tlv_filter->mo_mgmt_filter & 0x0080) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MO_MGMT_0111_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MO_MGMT_0111_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((128 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((23 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((256 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1493 as i32), ((b"!(((htt_tlv_filter->mo_mgmt_filter & 0x0100) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MO_MGMT_1000_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MO_MGMT_1000_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((256 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((26 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((512 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1497 as i32), ((b"!(((htt_tlv_filter->mo_mgmt_filter & 0x0200) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MO_MGMT_1001_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG0_MO_MGMT_1001_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((512 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((29 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
            }
            { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
            (*(msg_word)) = (0 as u32);
            if (htt_rx_ring_tlv_filter::__bf_get_enable_fp(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) != 0 {
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((1024 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1509 as i32), ((b"!(((htt_tlv_filter->fp_mgmt_filter & 0x0400) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_FP_MGMT_1010_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_FP_MGMT_1010_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((1024 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((2048 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1513 as i32), ((b"!(((htt_tlv_filter->fp_mgmt_filter & 0x0800) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_FP_MGMT_1011_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_FP_MGMT_1011_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((2048 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((3 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((4096 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1517 as i32), ((b"!(((htt_tlv_filter->fp_mgmt_filter & 0x1000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_FP_MGMT_1100_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_FP_MGMT_1100_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((4096 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((6 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((8192 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1521 as i32), ((b"!(((htt_tlv_filter->fp_mgmt_filter & 0x2000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_FP_MGMT_1101_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_FP_MGMT_1101_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((8192 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((9 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((16384 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1525 as i32), ((b"!(((htt_tlv_filter->fp_mgmt_filter & 0x4000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_FP_MGMT_1110_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_FP_MGMT_1110_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((16384 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((12 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((32768 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1530 as i32), ((b"!(((htt_tlv_filter->fp_mgmt_filter & 0x8000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_FP_MGMT_1111_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_FP_MGMT_1111_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((32768 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((15 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
            }
            if (htt_rx_ring_tlv_filter::__bf_get_enable_md(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) != 0 {
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((1024 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1538 as i32), ((b"!(((htt_tlv_filter->md_mgmt_filter & 0x0400) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_MD_MGMT_1010_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_MD_MGMT_1010_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((1024 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((1 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((2048 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1542 as i32), ((b"!(((htt_tlv_filter->md_mgmt_filter & 0x0800) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_MD_MGMT_1011_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_MD_MGMT_1011_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((2048 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((4 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((4096 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1546 as i32), ((b"!(((htt_tlv_filter->md_mgmt_filter & 0x1000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_MD_MGMT_1100_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_MD_MGMT_1100_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((4096 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((7 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((8192 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1550 as i32), ((b"!(((htt_tlv_filter->md_mgmt_filter & 0x2000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_MD_MGMT_1101_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_MD_MGMT_1101_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((8192 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((10 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((16384 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1554 as i32), ((b"!(((htt_tlv_filter->md_mgmt_filter & 0x4000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_MD_MGMT_1110_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_MD_MGMT_1110_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_mgmt_filter) as i32)) & ((16384 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((13 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
            }
            if (htt_rx_ring_tlv_filter::__bf_get_enable_mo(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) != 0 {
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((1024 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1562 as i32), ((b"!(((htt_tlv_filter->mo_mgmt_filter & 0x0400) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_MO_MGMT_1010_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_MO_MGMT_1010_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((1024 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((2 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((2048 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1566 as i32), ((b"!(((htt_tlv_filter->mo_mgmt_filter & 0x0800) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_MO_MGMT_1011_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_MO_MGMT_1011_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((2048 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((5 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((4096 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1570 as i32), ((b"!(((htt_tlv_filter->mo_mgmt_filter & 0x1000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_MO_MGMT_1100_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_MO_MGMT_1100_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((4096 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((8192 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1574 as i32), ((b"!(((htt_tlv_filter->mo_mgmt_filter & 0x2000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_MO_MGMT_1101_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_MO_MGMT_1101_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((8192 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((11 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((16384 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1578 as i32), ((b"!(((htt_tlv_filter->mo_mgmt_filter & 0x4000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_MO_MGMT_1110_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_MO_MGMT_1110_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((16384 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((14 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((32768 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1583 as i32), ((b"!(((htt_tlv_filter->mo_mgmt_filter & 0x8000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_MO_MGMT_1111_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG1_MO_MGMT_1111_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_mgmt_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((32768 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((17 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
            }
            { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
            (*(msg_word)) = (0 as u32);
            if (htt_rx_ring_tlv_filter::__bf_get_enable_fp(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) != 0 {
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((1 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1596 as i32), ((b"!(((htt_tlv_filter->fp_ctrl_filter & 0x0001) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_FP_CTRL_0000_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_FP_CTRL_0000_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((1 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((2 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1601 as i32), ((b"!(((htt_tlv_filter->fp_ctrl_filter & 0x0002) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_FP_CTRL_0001_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_FP_CTRL_0001_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((2 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((3 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((4 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1605 as i32), ((b"!(((htt_tlv_filter->fp_ctrl_filter & 0x0004) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_FP_CTRL_0010_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_FP_CTRL_0010_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((4 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((6 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((8 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1610 as i32), ((b"!(((htt_tlv_filter->fp_ctrl_filter & 0x0008) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_FP_CTRL_0011_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_FP_CTRL_0011_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((8 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((9 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((16 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1614 as i32), ((b"!(((htt_tlv_filter->fp_ctrl_filter & 0x0010) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_FP_CTRL_0100_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_FP_CTRL_0100_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((16 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((12 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((32 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1618 as i32), ((b"!(((htt_tlv_filter->fp_ctrl_filter & 0x0020) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_FP_CTRL_0101_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_FP_CTRL_0101_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((32 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((15 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((64 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1622 as i32), ((b"!(((htt_tlv_filter->fp_ctrl_filter & 0x0040) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_FP_CTRL_0110_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_FP_CTRL_0110_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((64 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((18 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((128 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1626 as i32), ((b"!(((htt_tlv_filter->fp_ctrl_filter & 0x0080) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_FP_CTRL_0111_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_FP_CTRL_0111_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((128 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((21 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((256 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1630 as i32), ((b"!(((htt_tlv_filter->fp_ctrl_filter & 0x0100) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_FP_CTRL_1000_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_FP_CTRL_1000_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((256 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((24 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((512 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1634 as i32), ((b"!(((htt_tlv_filter->fp_ctrl_filter & 0x0200) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_FP_CTRL_1001_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_FP_CTRL_1001_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((512 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((27 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
            }
            if (htt_rx_ring_tlv_filter::__bf_get_enable_md(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) != 0 {
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((1 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1643 as i32), ((b"!(((htt_tlv_filter->md_ctrl_filter & 0x0001) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MD_CTRL_0000_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MD_CTRL_0000_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((1 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((1 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((2 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1648 as i32), ((b"!(((htt_tlv_filter->md_ctrl_filter & 0x0002) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MD_CTRL_0001_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MD_CTRL_0001_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((2 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((4 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((4 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1652 as i32), ((b"!(((htt_tlv_filter->md_ctrl_filter & 0x0004) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MD_CTRL_0010_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MD_CTRL_0010_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((4 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((7 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((8 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1657 as i32), ((b"!(((htt_tlv_filter->md_ctrl_filter & 0x0008) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MD_CTRL_0011_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MD_CTRL_0011_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((8 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((10 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((16 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1661 as i32), ((b"!(((htt_tlv_filter->md_ctrl_filter & 0x0010) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MD_CTRL_0100_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MD_CTRL_0100_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((16 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((13 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((32 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1665 as i32), ((b"!(((htt_tlv_filter->md_ctrl_filter & 0x0020) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MD_CTRL_0101_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MD_CTRL_0101_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((32 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((16 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((64 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1669 as i32), ((b"!(((htt_tlv_filter->md_ctrl_filter & 0x0040) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MD_CTRL_0110_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MD_CTRL_0110_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((64 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((19 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((128 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1673 as i32), ((b"!(((htt_tlv_filter->md_ctrl_filter & 0x0080) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MD_CTRL_0111_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MD_CTRL_0111_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((128 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((22 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((256 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1677 as i32), ((b"!(((htt_tlv_filter->md_ctrl_filter & 0x0100) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MD_CTRL_1000_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MD_CTRL_1000_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((256 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((25 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((512 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1681 as i32), ((b"!(((htt_tlv_filter->md_ctrl_filter & 0x0200) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MD_CTRL_1001_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MD_CTRL_1001_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((512 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((28 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
            }
            if (htt_rx_ring_tlv_filter::__bf_get_enable_mo(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) != 0 {
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((1 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1690 as i32), ((b"!(((htt_tlv_filter->mo_ctrl_filter & 0x0001) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MO_CTRL_0000_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MO_CTRL_0000_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((1 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((2 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((2 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1695 as i32), ((b"!(((htt_tlv_filter->mo_ctrl_filter & 0x0002) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MO_CTRL_0001_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MO_CTRL_0001_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((2 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((5 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((4 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1699 as i32), ((b"!(((htt_tlv_filter->mo_ctrl_filter & 0x0004) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MO_CTRL_0010_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MO_CTRL_0010_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((4 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((8 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1704 as i32), ((b"!(((htt_tlv_filter->mo_ctrl_filter & 0x0008) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MO_CTRL_0011_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MO_CTRL_0011_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((8 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((11 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((16 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1708 as i32), ((b"!(((htt_tlv_filter->mo_ctrl_filter & 0x0010) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MO_CTRL_0100_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MO_CTRL_0100_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((16 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((14 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((32 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1712 as i32), ((b"!(((htt_tlv_filter->mo_ctrl_filter & 0x0020) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MO_CTRL_0101_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MO_CTRL_0101_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((32 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((17 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((64 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1716 as i32), ((b"!(((htt_tlv_filter->mo_ctrl_filter & 0x0040) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MO_CTRL_0110_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MO_CTRL_0110_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((64 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((20 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((128 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1720 as i32), ((b"!(((htt_tlv_filter->mo_ctrl_filter & 0x0080) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MO_CTRL_0111_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MO_CTRL_0111_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((128 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((23 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((256 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1724 as i32), ((b"!(((htt_tlv_filter->mo_ctrl_filter & 0x0100) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MO_CTRL_1000_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MO_CTRL_1000_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((256 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((26 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((512 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1728 as i32), ((b"!(((htt_tlv_filter->mo_ctrl_filter & 0x0200) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MO_CTRL_1001_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG2_MO_CTRL_1001_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((512 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((29 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
            }
            { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
            (*(msg_word)) = (0 as u32);
            if (htt_rx_ring_tlv_filter::__bf_get_enable_fp(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) != 0 {
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((1024 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1739 as i32), ((b"!(((htt_tlv_filter->fp_ctrl_filter & 0x0400) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_FP_CTRL_1010_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_FP_CTRL_1010_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((1024 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((2048 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1743 as i32), ((b"!(((htt_tlv_filter->fp_ctrl_filter & 0x0800) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_FP_CTRL_1011_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_FP_CTRL_1011_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((2048 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((3 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((4096 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1747 as i32), ((b"!(((htt_tlv_filter->fp_ctrl_filter & 0x1000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_FP_CTRL_1100_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_FP_CTRL_1100_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((4096 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((6 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((8192 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1751 as i32), ((b"!(((htt_tlv_filter->fp_ctrl_filter & 0x2000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_FP_CTRL_1101_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_FP_CTRL_1101_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((8192 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((9 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((16384 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1755 as i32), ((b"!(((htt_tlv_filter->fp_ctrl_filter & 0x4000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_FP_CTRL_1110_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_FP_CTRL_1110_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((16384 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((12 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((32768 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1759 as i32), ((b"!(((htt_tlv_filter->fp_ctrl_filter & 0x8000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_FP_CTRL_1111_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_FP_CTRL_1111_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((32768 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((15 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_data_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((16384 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1764 as i32), ((b"!(((htt_tlv_filter->fp_data_filter & 0x4000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_FP_DATA_MCAST_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_FP_DATA_MCAST_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_data_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((16384 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((18 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_data_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((32768 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1768 as i32), ((b"!(((htt_tlv_filter->fp_data_filter & 0x8000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_FP_DATA_UCAST_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_FP_DATA_UCAST_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_data_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((32768 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((21 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_data_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((8 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1772 as i32), ((b"!(((htt_tlv_filter->fp_data_filter & 0x0008) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_FP_DATA_NULL_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_FP_DATA_NULL_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_fp_data_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((8 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((24 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
            }
            if (htt_rx_ring_tlv_filter::__bf_get_enable_md(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) != 0 {
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((1024 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1780 as i32), ((b"!(((htt_tlv_filter->md_ctrl_filter & 0x0400) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MD_CTRL_1010_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MD_CTRL_1010_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((1024 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((1 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((2048 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1784 as i32), ((b"!(((htt_tlv_filter->md_ctrl_filter & 0x0800) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MD_CTRL_1011_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MD_CTRL_1011_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((2048 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((4 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((4096 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1788 as i32), ((b"!(((htt_tlv_filter->md_ctrl_filter & 0x1000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MD_CTRL_1100_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MD_CTRL_1100_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((4096 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((7 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((8192 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1792 as i32), ((b"!(((htt_tlv_filter->md_ctrl_filter & 0x2000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MD_CTRL_1101_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MD_CTRL_1101_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((8192 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((10 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((16384 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1796 as i32), ((b"!(((htt_tlv_filter->md_ctrl_filter & 0x4000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MD_CTRL_1110_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MD_CTRL_1110_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((16384 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((13 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((32768 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1800 as i32), ((b"!(((htt_tlv_filter->md_ctrl_filter & 0x8000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MD_CTRL_1111_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MD_CTRL_1111_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_ctrl_filter) as i32)) & ((32768 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((16 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_data_filter) as i32)) & ((16384 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1805 as i32), ((b"!(((htt_tlv_filter->md_data_filter & 0x4000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MD_DATA_MCAST_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MD_DATA_MCAST_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_data_filter) as i32)) & ((16384 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((19 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_data_filter) as i32)) & ((32768 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1809 as i32), ((b"!(((htt_tlv_filter->md_data_filter & 0x8000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MD_DATA_UCAST_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MD_DATA_UCAST_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_data_filter) as i32)) & ((32768 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((22 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if ((((((*(htt_tlv_filter)).md_data_filter) as i32)) & ((8 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1813 as i32), ((b"!(((htt_tlv_filter->md_data_filter & 0x0008) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MD_DATA_NULL_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MD_DATA_NULL_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((((*(htt_tlv_filter)).md_data_filter) as i32)) & ((8 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((25 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
            }
            if (htt_rx_ring_tlv_filter::__bf_get_enable_mo(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) != 0 {
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((1024 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1821 as i32), ((b"!(((htt_tlv_filter->mo_ctrl_filter & 0x0400) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MO_CTRL_1010_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MO_CTRL_1010_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((1024 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((2 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((2048 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1825 as i32), ((b"!(((htt_tlv_filter->mo_ctrl_filter & 0x0800) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MO_CTRL_1011_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MO_CTRL_1011_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((2048 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((5 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((4096 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1829 as i32), ((b"!(((htt_tlv_filter->mo_ctrl_filter & 0x1000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MO_CTRL_1100_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MO_CTRL_1100_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((4096 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((8192 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1833 as i32), ((b"!(((htt_tlv_filter->mo_ctrl_filter & 0x2000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MO_CTRL_1101_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MO_CTRL_1101_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((8192 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((11 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((16384 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1837 as i32), ((b"!(((htt_tlv_filter->mo_ctrl_filter & 0x4000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MO_CTRL_1110_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MO_CTRL_1110_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((16384 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((14 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((32768 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1841 as i32), ((b"!(((htt_tlv_filter->mo_ctrl_filter & 0x8000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MO_CTRL_1111_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MO_CTRL_1111_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_ctrl_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((32768 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((17 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_data_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((16384 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1846 as i32), ((b"!(((htt_tlv_filter->mo_data_filter & 0x4000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MO_DATA_MCAST_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MO_DATA_MCAST_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_data_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((16384 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((20 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_data_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((32768 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1850 as i32), ((b"!(((htt_tlv_filter->mo_data_filter & 0x8000) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MO_DATA_UCAST_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MO_DATA_UCAST_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_data_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((32768 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((23 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_data_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((8 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) & ((!((1 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1854 as i32), ((b"!(((htt_tlv_filter->mo_data_filter & 0x0008) ? 1 : 0) & ~((HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MO_DATA_NULL_M) >> (HTT_RX_RING_SELECTION_CFG_PKT_TYPE_ENABLE_FLAG3_MO_DATA_NULL_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((htt_rx_ring_tlv_filter::__bf_get_mo_data_filter(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((8 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((26 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
            }
            { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
            (*(msg_word)) = (0 as u32);
            tlv_filter = (0 as u32);
            {
                if (!((!((((((htt_rx_ring_tlv_filter::__bf_get_mpdu_start(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((!((1 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1862 as i32), ((b"!((htt_tlv_filter->mpdu_start) & ~((HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_MPDU_START_M) >> (HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_MPDU_START_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __old = tlv_filter; let __nv = (__old | (((((htt_rx_ring_tlv_filter::__bf_get_mpdu_start(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) as u32))); tlv_filter = __nv; __nv };
            }
            {
                if (!((!((((((htt_rx_ring_tlv_filter::__bf_get_msdu_start(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((!((1 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1864 as i32), ((b"!((htt_tlv_filter->msdu_start) & ~((HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_MSDU_START_M) >> (HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_MSDU_START_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __old = tlv_filter; let __nv = (__old | (((((((htt_rx_ring_tlv_filter::__bf_get_msdu_start(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) << (((1 as i32)) as u32))) as u32))); tlv_filter = __nv; __nv };
            }
            {
                if (!((!((((((htt_rx_ring_tlv_filter::__bf_get_packet(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((!((1 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1866 as i32), ((b"!((htt_tlv_filter->packet) & ~((HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_PACKET_M) >> (HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_PACKET_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __old = tlv_filter; let __nv = (__old | (((((((htt_rx_ring_tlv_filter::__bf_get_packet(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) << (((2 as i32)) as u32))) as u32))); tlv_filter = __nv; __nv };
            }
            {
                if (!((!((((((htt_rx_ring_tlv_filter::__bf_get_msdu_end(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((!((1 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1868 as i32), ((b"!((htt_tlv_filter->msdu_end) & ~((HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_MSDU_END_M) >> (HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_MSDU_END_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __old = tlv_filter; let __nv = (__old | (((((((htt_rx_ring_tlv_filter::__bf_get_msdu_end(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) << (((3 as i32)) as u32))) as u32))); tlv_filter = __nv; __nv };
            }
            {
                if (!((!((((((htt_rx_ring_tlv_filter::__bf_get_mpdu_end(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((!((1 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1870 as i32), ((b"!((htt_tlv_filter->mpdu_end) & ~((HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_MPDU_END_M) >> (HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_MPDU_END_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __old = tlv_filter; let __nv = (__old | (((((((htt_rx_ring_tlv_filter::__bf_get_mpdu_end(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) << (((4 as i32)) as u32))) as u32))); tlv_filter = __nv; __nv };
            }
            {
                if (!((!((((((htt_rx_ring_tlv_filter::__bf_get_packet_header(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((!((1 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1872 as i32), ((b"!((htt_tlv_filter->packet_header) & ~((HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_PACKET_HEADER_M) >> (HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_PACKET_HEADER_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __old = tlv_filter; let __nv = (__old | (((((((htt_rx_ring_tlv_filter::__bf_get_packet_header(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) << (((5 as i32)) as u32))) as u32))); tlv_filter = __nv; __nv };
            }
            {
                if (!((!((((((htt_rx_ring_tlv_filter::__bf_get_attention(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((!((1 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1874 as i32), ((b"!((htt_tlv_filter->attention) & ~((HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_ATTENTION_M) >> (HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_ATTENTION_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __old = tlv_filter; let __nv = (__old | (((((((htt_rx_ring_tlv_filter::__bf_get_attention(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) << (((7 as i32)) as u32))) as u32))); tlv_filter = __nv; __nv };
            }
            {
                if (!((!((((((htt_rx_ring_tlv_filter::__bf_get_ppdu_start(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((!((1 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1876 as i32), ((b"!((htt_tlv_filter->ppdu_start) & ~((HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_PPDU_START_M) >> (HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_PPDU_START_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __old = tlv_filter; let __nv = (__old | (((((((htt_rx_ring_tlv_filter::__bf_get_ppdu_start(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) << (((8 as i32)) as u32))) as u32))); tlv_filter = __nv; __nv };
            }
            {
                if (!((!((((((htt_rx_ring_tlv_filter::__bf_get_ppdu_end(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((!((1 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1878 as i32), ((b"!((htt_tlv_filter->ppdu_end) & ~((HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_PPDU_END_M) >> (HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_PPDU_END_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __old = tlv_filter; let __nv = (__old | (((((((htt_rx_ring_tlv_filter::__bf_get_ppdu_end(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) << (((9 as i32)) as u32))) as u32))); tlv_filter = __nv; __nv };
            }
            {
                if (!((!((((((htt_rx_ring_tlv_filter::__bf_get_ppdu_end_user_stats(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((!((1 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1880 as i32), ((b"!((htt_tlv_filter->ppdu_end_user_stats) & ~((HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_PPDU_END_USER_STATS_M) >> (HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_PPDU_END_USER_STATS_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __old = tlv_filter; let __nv = (__old | (((((((htt_rx_ring_tlv_filter::__bf_get_ppdu_end_user_stats(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) << (((10 as i32)) as u32))) as u32))); tlv_filter = __nv; __nv };
            }
            {
                if (!((!((((((htt_rx_ring_tlv_filter::__bf_get_ppdu_end_user_stats_ext(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((!((1 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1883 as i32), ((b"!((htt_tlv_filter->ppdu_end_user_stats_ext) & ~((HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_PPDU_END_USER_STATS_EXT_M) >> (HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_PPDU_END_USER_STATS_EXT_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __old = tlv_filter; let __nv = (__old | (((((((htt_rx_ring_tlv_filter::__bf_get_ppdu_end_user_stats_ext(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) << (((11 as i32)) as u32))) as u32))); tlv_filter = __nv; __nv };
            }
            {
                if (!((!((((((htt_rx_ring_tlv_filter::__bf_get_ppdu_end_status_done(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((!((1 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1885 as i32), ((b"!((htt_tlv_filter->ppdu_end_status_done) & ~((HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_PPDU_END_STATUS_DONE_M) >> (HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_PPDU_END_STATUS_DONE_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __old = tlv_filter; let __nv = (__old | (((((((htt_rx_ring_tlv_filter::__bf_get_ppdu_end_status_done(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) << (((12 as i32)) as u32))) as u32))); tlv_filter = __nv; __nv };
            }
            {
                if (!((!((((((htt_rx_ring_tlv_filter::__bf_get_ppdu_start_user_info(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((!((1 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1887 as i32), ((b"!((htt_tlv_filter->ppdu_start_user_info) & ~((HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_PPDU_START_USER_INFO_M) >> (HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_PPDU_START_USER_INFO_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __old = tlv_filter; let __nv = (__old | (((((((htt_rx_ring_tlv_filter::__bf_get_ppdu_start_user_info(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) << (((13 as i32)) as u32))) as u32))); tlv_filter = __nv; __nv };
            }
            {
                if (!((!((((((htt_rx_ring_tlv_filter::__bf_get_header_per_msdu(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) & ((!((1 as i32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1890 as i32), ((b"!((htt_tlv_filter->header_per_msdu) & ~((HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_RESERVED_M) >> (HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_RX_RESERVED_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __old = tlv_filter; let __nv = (__old | (((((((htt_rx_ring_tlv_filter::__bf_get_header_per_msdu(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32)) << (((6 as i32)) as u32))) as u32))); tlv_filter = __nv; __nv };
            }
            {
                if (!((!((((tlv_filter) & ((!((4294967295 as u32)))))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1892 as i32), ((b"!((tlv_filter) & ~((HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_M) >> (HTT_RX_RING_SELECTION_CFG_TLV_FILTER_IN_FLAG_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (tlv_filter)); *__lp = __nv; __nv };
            }
            msg_word_data = ((qdf_nbuf_data(htt_msg)) as *mut u32);
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: config_data: [0x%x][0x%x][0x%x][0x%x][0x%x][0x%x][0x%x]\0".as_ptr()) as *const u8), ((b"htt_h2t_rx_ring_cfg\0".as_ptr()) as *const u8), (*(msg_word_data).wrapping_offset(((0 as i32)) as isize)), (*(msg_word_data).wrapping_offset(((1 as i32)) as isize)), (*(msg_word_data).wrapping_offset(((2 as i32)) as isize)), (*(msg_word_data).wrapping_offset(((3 as i32)) as isize)), (*(msg_word_data).wrapping_offset(((4 as i32)) as isize)), (*(msg_word_data).wrapping_offset(((5 as i32)) as isize)), (*(msg_word_data).wrapping_offset(((6 as i32)) as isize)));
            { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
            (*(msg_word)) = (0 as u32);
            if (htt_rx_ring_tlv_filter::__bf_get_offset_valid(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) != 0 {
                {
                    if (!((!(((((((*(htt_tlv_filter)).rx_packet_offset) as i32)) & ((!((65535 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1905 as i32), ((b"!((htt_tlv_filter->rx_packet_offset) & ~((HTT_RX_RING_SELECTION_CFG_RX_PACKET_OFFSET_M) >> (HTT_RX_RING_SELECTION_CFG_RX_PACKET_OFFSET_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(htt_tlv_filter)).rx_packet_offset) as i32)) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((((*(htt_tlv_filter)).rx_header_offset) as u32)) & ((!((65535 as u32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1907 as i32), ((b"!((htt_tlv_filter->rx_header_offset) & ~((HTT_RX_RING_SELECTION_CFG_RX_HEADER_OFFSET_M) >> (HTT_RX_RING_SELECTION_CFG_RX_HEADER_OFFSET_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(htt_tlv_filter)).rx_header_offset) as i32)) << (((16 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
                (*(msg_word)) = (0 as u32);
                {
                    if (!((!(((((((*(htt_tlv_filter)).rx_mpdu_end_offset) as i32)) & ((!((65535 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1913 as i32), ((b"!((htt_tlv_filter->rx_mpdu_end_offset) & ~((HTT_RX_RING_SELECTION_CFG_RX_MPDU_END_OFFSET_M) >> (HTT_RX_RING_SELECTION_CFG_RX_MPDU_END_OFFSET_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(htt_tlv_filter)).rx_mpdu_end_offset) as i32)) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((((*(htt_tlv_filter)).rx_mpdu_start_offset) as u32)) & ((!((65535 as u32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1915 as i32), ((b"!((htt_tlv_filter->rx_mpdu_start_offset) & ~((HTT_RX_RING_SELECTION_CFG_RX_MPDU_START_OFFSET_M) >> (HTT_RX_RING_SELECTION_CFG_RX_MPDU_START_OFFSET_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(htt_tlv_filter)).rx_mpdu_start_offset) as i32)) << (((16 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
                (*(msg_word)) = (0 as u32);
                {
                    if (!((!(((((((*(htt_tlv_filter)).rx_msdu_end_offset) as i32)) & ((!((65535 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1921 as i32), ((b"!((htt_tlv_filter->rx_msdu_end_offset) & ~((HTT_RX_RING_SELECTION_CFG_RX_MSDU_END_OFFSET_M) >> (HTT_RX_RING_SELECTION_CFG_RX_MSDU_END_OFFSET_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(htt_tlv_filter)).rx_msdu_end_offset) as i32)) as u32))); *__lp = __nv; __nv };
                }
                {
                    if (!((!(((((((*(htt_tlv_filter)).rx_msdu_start_offset) as u32)) & ((!((65535 as u32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1923 as i32), ((b"!((htt_tlv_filter->rx_msdu_start_offset) & ~((HTT_RX_RING_SELECTION_CFG_RX_MSDU_START_OFFSET_M) >> (HTT_RX_RING_SELECTION_CFG_RX_MSDU_START_OFFSET_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(htt_tlv_filter)).rx_msdu_start_offset) as i32)) << (((16 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                }
                { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
                (*(msg_word)) = (0 as u32);
                {
                    if (!((!(((((((*(htt_tlv_filter)).rx_attn_offset) as i32)) & ((!((65535 as i32)))))) != 0)))) {
                        { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1929 as i32), ((b"!((htt_tlv_filter->rx_attn_offset) & ~((HTT_RX_RING_SELECTION_CFG_RX_ATTENTION_OFFSET_M) >> (HTT_RX_RING_SELECTION_CFG_RX_ATTENTION_OFFSET_S)))\0".as_ptr()) as *mut u8)) };
                    }
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(htt_tlv_filter)).rx_attn_offset) as i32)) as u32))); *__lp = __nv; __nv };
                }
                { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
                (*(msg_word)) = (0 as u32);
            } else {
                { let __old = msg_word; let __nv = __old.wrapping_offset(((4 as i32)) as isize); msg_word = __nv; __nv };
                (*(msg_word)) = (0 as u32);
            }
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: offset_valid %d, offset: mpdu_start %d, msdu_end %d, rx_pkt_header %d, rx_pkt %d\0".as_ptr()) as *const u8), ((b"htt_h2t_rx_ring_cfg\0".as_ptr()) as *const u8), ((htt_rx_ring_tlv_filter::__bf_get_offset_valid(((htt_tlv_filter) as *const htt_rx_ring_tlv_filter))) as i32), (((*(htt_tlv_filter)).rx_mpdu_start_offset) as i32), (((*(htt_tlv_filter)).rx_msdu_end_offset) as i32), (((*(htt_tlv_filter)).rx_header_offset) as i32), (((*(htt_tlv_filter)).rx_packet_offset) as i32));
            ((((*((*(soc)).dp_soc)).arch_ops).dp_rx_word_mask_subscribe).unwrap_unchecked())((*(soc)).dp_soc, msg_word, ((htt_tlv_filter) as *mut core::ffi::c_void));
            dp_mon_rx_wmask_subscribe((*(soc)).dp_soc, msg_word, pdev_id, htt_tlv_filter);
            if ((mon_drop_th) > ((0 as u32))) {
                if (!((!((((mon_drop_th) & ((((!((1023 as i32)))) as u32)))) != 0)))) {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (1958 as i32), ((b"!((mon_drop_th) & ~((HTT_RX_RING_SELECTION_CFG_RX_DROP_THRESHOLD_M) >> (HTT_RX_RING_SELECTION_CFG_RX_DROP_THRESHOLD_S)))\0".as_ptr()) as *mut u8)) };
                }
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (mon_drop_th)); *__lp = __nv; __nv };
            }
            dp_mon_rx_enable_mpdu_logging((*(soc)).dp_soc, msg_word, htt_tlv_filter);
            dp_mon_rx_enable_phy_errors(msg_word, htt_tlv_filter);
            { let __old = msg_word; let __nv = __old.wrapping_offset(((3 as i32)) as isize); msg_word = __nv; __nv };
            { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
            { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
            (*(msg_word)) = (0 as u32);
            dp_mon_rx_enable_pkt_tlv_offset((*(soc)).dp_soc, msg_word, htt_tlv_filter);
            { let __old = msg_word; let __nv = __old.wrapping_offset(((4 as i32)) as isize); msg_word = __nv; __nv };
            (*(msg_word)) = (0 as u32);
            dp_mon_rx_enable_fpmo((*(soc)).dp_soc, msg_word, htt_tlv_filter);
            { let __old = msg_word; let __nv = __old.wrapping_offset(((2 as i32)) as isize); msg_word = __nv; __nv };
            (*(msg_word)) = (0 as u32);
            dp_mon_rx_config_packet_type_subtype((*(soc)).dp_soc, msg_word, htt_tlv_filter, htt_ring_id);
            pkt = htt_htc_pkt_alloc(soc);
            if (!(!(pkt).is_null())) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pkt alloc failed, ring_type %d ring_id %d htt_ring_id %d\0".as_ptr()) as *const u8), ((b"htt_h2t_rx_ring_cfg\0".as_ptr()) as *const u8), hal_ring_type, (((srng_params).ring_id) as i32), htt_ring_id);
                break '__lbl_fail1;
            }
            (*(pkt)).soc_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            {
                (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pPktContext = ((dp_htt_h2t_send_complete_free_netbuf as *const ()) as *mut core::ffi::c_void);
                (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pBuffer = qdf_nbuf_data(htt_msg);
                (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).ActualLength = ((qdf_nbuf_len(htt_msg)) as u32);
                (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).Endpoint = (*(soc)).htc_endpoint;
                (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).Tag = (((13 as i32)) as u16);
                (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).Flags = (0 as u32);
                (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).SendFlags = (0 as u8);
            }
            {
                (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pNetBufContext = ((htt_msg) as *mut core::ffi::c_void);
            }
            status = DP_HTT_SEND_HTC_PKT(soc, pkt, (((12 as i32)) as u8), htt_logger_bufp);
            if ((status) != ((0 as u32))) {
                qdf_nbuf_free(htt_msg);
                htt_htc_pkt_free(soc, pkt);
            }
            return ((status) as i32);
        } // label: fail1
        qdf_nbuf_free(htt_msg);
    } // label: fail0
    return (16 as i32);
    0 as i32
}

// source line 2062
#[inline(always)]
unsafe extern "C" fn dp_send_htt_stat_resp(mut htt_stats: *mut htt_stats_context, mut soc: *mut dp_soc, mut htt_msg: *mut sk_buff) -> u32 {
    return (((11 as i32)) as u32);
}

// source line 2105
#[inline(always)]
unsafe extern "C" fn dp_htt_stats_dbgfs_send_msg(mut pdev: *mut dp_pdev, mut msg_word: *mut u32, mut msg_len: u32) {
}

// source line 2122
#[inline(always)]
unsafe extern "C" fn dp_htt_stats_sysfs_update_config(mut pdev: *mut dp_pdev) {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((128 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: soc is null\0".as_ptr()) as *const u8), ((b"dp_htt_stats_sysfs_update_config\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!((*(soc)).sysfs_config).is_null())) {
        qdf_trace_msg((((128 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: soc->sysfs_config is NULL\0".as_ptr()) as *const u8), ((b"dp_htt_stats_sysfs_update_config\0".as_ptr()) as *const u8));
        return;
    }
    (*((*(soc)).sysfs_config)).process_id = qdf_get_current_pid();
    (*((*(soc)).sysfs_config)).printing_mode = (((1 as i32)) as u32);
}

// source line 2149
#[inline(always)]
unsafe extern "C" fn dp_htt_stats_sysfs_set_event(mut soc: *mut dp_soc, mut msg_word: *mut u32) {
    let mut done: i32 = (0 as i32);
    done = (((((((*((msg_word).wrapping_offset(((3 as i32)) as isize)))) & ((((2048 as i32)) as u32)))) >> (((11 as i32)) as u32))) as i32);
    if (done) != 0 {
        if (qdf_event_set((((&raw mut (*((*(soc)).sysfs_config)).sysfs_txrx_fw_request_done)) as *mut qdf_evt))) != 0 {
            qdf_trace_msg((((128 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK:event compl Fail to set event \0".as_ptr()) as *const u8), ((b"dp_htt_stats_sysfs_set_event\0".as_ptr()) as *const u8), soc);
        }
    }
}

// source line 2180
#[inline(always)]
unsafe extern "C" fn dp_htt_set_pdev_obss_stats(mut pdev: *mut dp_pdev, mut tag_type: u32, mut tag_buf: *mut u32) {
    if ((tag_type) != ((((88 as i32)) as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Tag mismatch\0".as_ptr()) as *const u8), ((b"dp_htt_set_pdev_obss_stats\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_copy((((((&raw mut (((*(pdev)).stats).htt_tx_pdev_stats).obss_pd_stats_tlv)) as *mut cdp_pdev_obss_pd_stats_tlv)) as *mut core::ffi::c_void), ((tag_buf) as *const core::ffi::c_void), (((128u64)) as u32));
    qdf_event_set((((&raw mut (*(pdev)).fw_obss_stats_event)) as *mut qdf_evt));
}

// source line 2200
#[inline(always)]
unsafe extern "C" fn dp_htt_set_vdev_nss_stats(mut pdev: *mut dp_pdev, mut tag_type: u32, mut tag_buf: *mut u32) {
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut tx_nss: *mut cdp_htt_stats_tx_vdev_nss_tlv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_htt_stats_tx_vdev_nss_tlv);
    if ((tag_type) != ((((203 as i32)) as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Tag mismatch, received tag %d\0".as_ptr()) as *const u8), ((b"dp_htt_set_vdev_nss_stats\0".as_ptr()) as *const u8), tag_type);
        return;
    }
    tx_nss = ((tag_buf) as *mut cdp_htt_stats_tx_vdev_nss_tlv);
    vdev = dp_vdev_get_ref_by_id((*(pdev)).soc, (((*(tx_nss)).vdev_id) as u8), (((13 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get vdev for vdev id %d\0".as_ptr()) as *const u8), ((b"dp_htt_set_vdev_nss_stats\0".as_ptr()) as *const u8), (*(tx_nss)).vdev_id);
        return;
    }
    qdf_mem_copy((((((&raw mut (*(vdev)).tx_vdev_nss)) as *mut cdp_htt_stats_tx_vdev_nss_tlv)) as *mut core::ffi::c_void), ((tag_buf) as *const core::ffi::c_void), (((24u64)) as u32));
    qdf_event_set((((&raw mut (*(pdev)).vdev_tx_nss_stats_event)) as *mut qdf_evt));
    dp_vdev_unref_delete((*(pdev)).soc, vdev, (((13 as i32)) as u32));
}

// source line 2246
#[inline(always)]
unsafe extern "C" fn dp_process_htt_stat_msg(mut htt_stats: *mut htt_stats_context, mut soc: *mut dp_soc) {
    let mut tlv_type: u32 = 0 as u32;
    let mut htt_msg: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msg_word: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut tlv_buf_head: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tlv_buf_tail: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut msg_remain_len: u32 = 0 as u32;
    let mut tlv_remain_len: u32 = 0 as u32;
    let mut tlv_start: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut cookie_val: i32 = 0 as i32;
    let mut cookie_msb: i32 = 0 as i32;
    let mut pdev_id: i32 = 0 as i32;
    let mut copy_stats: bool = false;
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut __UNIQUE_ID_x__1211: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__1212: u32 = 0 as u32;
    '__lbl_error: {
        tlv_type = (((255 as i32)) as u32);
        htt_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        tlv_buf_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        tlv_buf_tail = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        msg_remain_len = (0 as u32);
        tlv_remain_len = (0 as u32);
        cookie_val = (0 as i32);
        cookie_msb = (0 as i32);
        copy_stats = ((0 as i32)) != 0;
        '__kf_loop_1: while (({ let __v: *mut sk_buff = qdf_nbuf_queue_remove((((&raw mut (*(htt_stats)).msg)) as *mut __qdf_nbuf_qhead)); htt_msg = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff))) {
            msg_word = ((qdf_nbuf_data(htt_msg)) as *mut u32);
            cookie_val = (((*((msg_word).wrapping_offset(((1 as i32)) as isize)))) as i32);
            (*(htt_stats)).msg_len = (((((*((msg_word).wrapping_offset(((3 as i32)) as isize)))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32));
            if (cookie_val) != 0 {
                if ((dp_send_htt_stat_resp(htt_stats, soc, htt_msg)) == ((0 as u32))) {
                    continue '__kf_loop_1;
                }
            }
            cookie_msb = (((*((msg_word).wrapping_offset(((2 as i32)) as isize)))) as i32);
            pdev_id = (((((*((msg_word).wrapping_offset(((2 as i32)) as isize)))) & ((((3 as i32)) as u32)))) as i32);
            pdev = (*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((pdev_id) as isize));
            if (((!((cookie_val) != 0))) && ((((((cookie_msb) as u64)) & ((16 as u64)))) != 0)) {
                dp_htt_stats_dbgfs_send_msg(pdev, msg_word, (*(htt_stats)).msg_len);
                qdf_nbuf_free(htt_msg);
                continue '__kf_loop_1;
            }
            if (((!((cookie_val) != 0))) && ((((((cookie_msb) as u64)) & ((32 as u64)))) != 0)) {
                dp_htt_stats_sysfs_update_config(pdev);
            }
            if (((((cookie_msb) as u64)) & ((8 as u64)))) != 0 {
                copy_stats = ((1 as i32)) != 0;
            }
            msg_word = (msg_word).wrapping_offset(((4 as i32)) as isize);
            msg_remain_len = { let mut __UNIQUE_ID_x__1211: u32 = (*(htt_stats)).msg_len;
let mut __UNIQUE_ID_y__1212: u32 = (((2048 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1211) < (__UNIQUE_ID_y__1212)) { __UNIQUE_ID_x__1211 } else { __UNIQUE_ID_y__1212 }) };
            '__kf_loop_2: while (msg_remain_len) != 0 {
                if (!(!(tlv_buf_head).is_null())) {
                    tlv_type = (((*(msg_word))) & ((((4095 as i32)) as u32)));
                    tlv_remain_len = (((((*(msg_word))) & ((((16773120 as i32)) as u32)))) >> (((12 as i32)) as u32));
                }
                if ((tlv_remain_len) == ((0 as u32))) {
                    msg_remain_len = (0 as u32);
                    if !(tlv_buf_head).is_null() {
                        __qdf_mem_free(((tlv_buf_head) as *mut core::ffi::c_void));
                        tlv_buf_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                        tlv_buf_tail = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                    }
                    break '__lbl_error;
                }
                if (!(!(tlv_buf_head).is_null())) {
                    { let __old = tlv_remain_len; let __nv = __old.wrapping_add((((4 as i32)) as u32)); tlv_remain_len = __nv; __nv };
                }
                if ((tlv_remain_len) <= (msg_remain_len)) {
                    if !(tlv_buf_head).is_null() {
                        qdf_mem_copy(((tlv_buf_tail) as *mut core::ffi::c_void), ((((msg_word) as *mut u8)) as *const core::ffi::c_void), tlv_remain_len);
                        tlv_start = ((tlv_buf_head) as *mut u32);
                    } else {
                        tlv_start = msg_word;
                    }
                    if copy_stats {
                        dp_htt_stats_copy_tag(pdev, ((tlv_type) as u8), tlv_start);
                    } else {
                        dp_htt_stats_print_tag(pdev, ((tlv_type) as u8), tlv_start);
                    }
                    if ((((tlv_type) == ((((61 as i32)) as u32)))) || (((tlv_type) == ((((60 as i32)) as u32))))) {
                        dp_peer_update_inactive_time(pdev, tlv_type, tlv_start);
                    }
                    if (((((cookie_msb) as u64)) & ((64 as u64)))) != 0 {
                        dp_htt_set_pdev_obss_stats(pdev, tlv_type, tlv_start);
                    }
                    if (((((cookie_msb) as u64)) & ((128 as u64)))) != 0 {
                        dp_htt_set_vdev_nss_stats(pdev, tlv_type, tlv_start);
                    }
                    { let __old = msg_remain_len; let __nv = __old.wrapping_sub(tlv_remain_len); msg_remain_len = __nv; __nv };
                    msg_word = (((((msg_word) as *mut u8)).wrapping_offset((tlv_remain_len) as isize)) as *mut u32);
                    tlv_remain_len = (0 as u32);
                    if !(tlv_buf_head).is_null() {
                        __qdf_mem_free(((tlv_buf_head) as *mut core::ffi::c_void));
                        tlv_buf_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                        tlv_buf_tail = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                    }
                } else {
                    if (!(!(tlv_buf_head).is_null())) {
                        tlv_buf_head = ((__qdf_mem_malloc(((tlv_remain_len) as u64), ((b"dp_process_htt_stat_msg\0".as_ptr()) as *const u8), (((2383 as i32)) as u32))) as *mut u8);
                        if (!(!(tlv_buf_head).is_null())) {
                            qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"Alloc failed\0".as_ptr()) as *const u8));
                            break '__lbl_error;
                        }
                        tlv_buf_tail = tlv_buf_head;
                    }
                    qdf_mem_copy(((tlv_buf_tail) as *mut core::ffi::c_void), ((((msg_word) as *mut u8)) as *const core::ffi::c_void), msg_remain_len);
                    { let __old = tlv_remain_len; let __nv = __old.wrapping_sub(msg_remain_len); tlv_remain_len = __nv; __nv };
                    { let __old = tlv_buf_tail; let __nv = __old.wrapping_offset((msg_remain_len) as isize); tlv_buf_tail = __nv; __nv };
                }
            }
            if (((*(htt_stats)).msg_len) >= ((((2048 as i32)) as u32))) {
                { let __lp = ((&raw mut (*(htt_stats)).msg_len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((((2048 as i32)) as u32)); *__lp = __nv; __nv };
            }
            if (((!((cookie_val) != 0))) && ((((((cookie_msb) as u64)) & ((32 as u64)))) != 0)) {
                dp_htt_stats_sysfs_set_event(soc, msg_word);
            }
            qdf_nbuf_free(htt_msg);
        }
        return;
    } // label: error
    qdf_nbuf_free(htt_msg);
    '__kf_loop_3: while (({ let __v: *mut sk_buff = qdf_nbuf_queue_remove((((&raw mut (*(htt_stats)).msg)) as *mut __qdf_nbuf_qhead)); htt_msg = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff))) {
        qdf_nbuf_free(htt_msg);
    }
}

// source line 2421
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htt_t2h_stats_handler(mut context: *mut core::ffi::c_void) {
    let mut soc: *mut dp_soc = ((context) as *mut dp_soc);
    let mut htt_stats: htt_stats_context = core::mem::zeroed::<htt_stats_context>();
    let mut msg_word: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut htt_msg: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut done: u8 = 0 as u8;
    let mut rem_stats: u32 = 0 as u32;
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"soc is NULL\0".as_ptr()) as *const u8));
        return;
    }
    if (!((qdf_atomic_read((((&raw mut (*(soc)).cmn_init_done)) as *mut atomic_t))) != 0)) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"soc: 0x%pK, init_done: %d\0".as_ptr()) as *const u8), soc, qdf_atomic_read((((&raw mut (*(soc)).cmn_init_done)) as *mut atomic_t)));
        return;
    }
    qdf_mem_zero((((((&raw mut (htt_stats))) as *mut htt_stats_context)) as *mut core::ffi::c_void), (((40u64)) as u32));
    qdf_nbuf_queue_init((((&raw mut (htt_stats).msg)) as *mut __qdf_nbuf_qhead));
    qdf_spin_lock_bh((((&raw mut ((*(soc)).htt_stats).lock)) as *mut qdf_spinlock), ((b"htt_t2h_stats_handler\0".as_ptr()) as *const u8));
    if (!((((*(soc)).htt_stats).num_stats) != 0)) {
        qdf_spin_unlock_bh((((&raw mut ((*(soc)).htt_stats).lock)) as *mut qdf_spinlock));
        return;
    }
    '__kf_loop_1: while (({ let __v: *mut sk_buff = qdf_nbuf_queue_remove((((&raw mut ((*(soc)).htt_stats).msg)) as *mut __qdf_nbuf_qhead)); htt_msg = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff))) {
        msg_word = ((qdf_nbuf_data(htt_msg)) as *mut u32);
        msg_word = (msg_word).wrapping_offset(((3 as i32)) as isize);
        done = (((((((*(msg_word))) & ((((2048 as i32)) as u32)))) >> (((11 as i32)) as u32))) as u8);
        qdf_nbuf_queue_add((((&raw mut (htt_stats).msg)) as *mut __qdf_nbuf_qhead), htt_msg);
        if (done) != 0 {
            break '__kf_loop_1;
        }
    }
    rem_stats = { let __lp = ((&raw mut ((*(soc)).htt_stats).num_stats)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv };
    qdf_spin_unlock_bh((((&raw mut ((*(soc)).htt_stats).lock)) as *mut qdf_spinlock));
    if (rem_stats) != 0 {
        qdf_sched_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut ((*(soc)).htt_stats).work)) as *mut __qdf_work_t));
    }
    dp_process_htt_stat_msg((((&raw mut (htt_stats))) as *mut htt_stats_context), soc);
}

// source line 2478
#[inline(always)]
unsafe extern "C" fn dp_htt_nbuf_copy(mut nbuf: *mut sk_buff) -> *mut sk_buff {
    return qdf_nbuf_copy(nbuf);
}

// source line 2496
#[inline(always)]
unsafe extern "C" fn dp_txrx_fw_stats_handler(mut soc: *mut dp_soc, mut htt_t2h_msg: *mut sk_buff) {
    let mut done: u8 = 0 as u8;
    let mut msg_copy: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msg_word: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    '__lbl_error: {
        msg_word = ((qdf_nbuf_data(htt_t2h_msg)) as *mut u32);
        msg_word = (msg_word).wrapping_offset(((3 as i32)) as isize);
        done = (((((((*(msg_word))) & ((((2048 as i32)) as u32)))) >> (((11 as i32)) as u32))) as u8);
        msg_copy = dp_htt_nbuf_copy(htt_t2h_msg);
        if (!(!(msg_copy).is_null())) {
            qdf_trace_msg((((63 as i32)) as u32), (((4 as i32)) as u32), ((b"T2H message clone failed for HTT EXT STATS\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        qdf_spin_lock_bh((((&raw mut ((*(soc)).htt_stats).lock)) as *mut qdf_spinlock), ((b"dp_txrx_fw_stats_handler\0".as_ptr()) as *const u8));
        qdf_nbuf_queue_add((((&raw mut ((*(soc)).htt_stats).msg)) as *mut __qdf_nbuf_qhead), msg_copy);
        if (done) != 0 {
            { let __lp = ((&raw mut ((*(soc)).htt_stats).num_stats)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            qdf_sched_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut ((*(soc)).htt_stats).work)) as *mut __qdf_work_t));
        }
        qdf_spin_unlock_bh((((&raw mut ((*(soc)).htt_stats).lock)) as *mut qdf_spinlock));
        return;
    } // label: error
    qdf_spin_lock_bh((((&raw mut ((*(soc)).htt_stats).lock)) as *mut qdf_spinlock), ((b"dp_txrx_fw_stats_handler\0".as_ptr()) as *const u8));
    '__kf_loop_1: while (({ let __v: *mut sk_buff = qdf_nbuf_queue_remove((((&raw mut ((*(soc)).htt_stats).msg)) as *mut __qdf_nbuf_qhead)); msg_copy = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff))) {
        qdf_nbuf_free(msg_copy);
    }
    ((*(soc)).htt_stats).num_stats = (0 as u32);
    qdf_spin_unlock_bh((((&raw mut ((*(soc)).htt_stats).lock)) as *mut qdf_spinlock));
    return;
}

// source line 2552
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htt_soc_attach_target(mut htt_soc: *mut htt_soc) -> i32 {
    let mut soc: *mut htt_soc = htt_soc;
    return htt_h2t_ver_req_msg(soc);
}

// source line 2559
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htt_set_htc_handle(mut htt_soc: *mut htt_soc, mut htc_soc: *mut opaque_htc_handle) {
    (*(htt_soc)).htc_soc = htc_soc;
}

// source line 2564
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htt_get_htc_handle(mut htt_soc: *mut htt_soc) -> *mut opaque_htc_handle {
    return (*(htt_soc)).htc_soc;
}

// source line 2569
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htt_soc_attach(mut soc: *mut dp_soc, mut htc_handle: *mut opaque_htc_handle) -> *mut htt_soc {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut umac_alloc_size: i32 = (((576 as u64)) as i32);
    let mut lmac_alloc_size: i32 = (((416 as u64)) as i32);
    let mut htt_soc: *mut htt_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut htt_soc);
    htt_soc = ((__qdf_mem_malloc((136u64), ((b"htt_soc_attach\0".as_ptr()) as *const u8), (((2579 as i32)) as u32))) as *mut htt_soc);
    if (!(!(htt_soc).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HTT attach failed\0".as_ptr()) as *const u8), ((b"htt_soc_attach\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut htt_soc);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((1 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(htt_soc)).pdevid_tt)) as *mut dp_htt_timestamp)).wrapping_offset((i) as isize))).umac_path = ((__qdf_mem_malloc(((umac_alloc_size) as u64), ((b"htt_soc_attach\0".as_ptr()) as *const u8), (((2587 as i32)) as u32))) as *mut bp_handler);
            if (!(!(((*((((&raw mut (*(htt_soc)).pdevid_tt)) as *mut dp_htt_timestamp)).wrapping_offset((i) as isize))).umac_path).is_null())) {
                break '__kf_loop_1;
            }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((18 as i32)))) { break '__kf_loop_2; }
                    ((*(((*((((&raw mut (*(htt_soc)).pdevid_tt)) as *mut dp_htt_timestamp)).wrapping_offset((i) as isize))).umac_path).wrapping_offset((j) as isize))).bp_start_tt = ((((1 as i32)).wrapping_neg()) as u64);
                }
            }
            ((*((((&raw mut (*(htt_soc)).pdevid_tt)) as *mut dp_htt_timestamp)).wrapping_offset((i) as isize))).lmac_path = ((__qdf_mem_malloc(((lmac_alloc_size) as u64), ((b"htt_soc_attach\0".as_ptr()) as *const u8), (((2593 as i32)) as u32))) as *mut bp_handler);
            if (!(!(((*((((&raw mut (*(htt_soc)).pdevid_tt)) as *mut dp_htt_timestamp)).wrapping_offset((i) as isize))).lmac_path).is_null())) {
                __qdf_mem_free(((((*((((&raw mut (*(htt_soc)).pdevid_tt)) as *mut dp_htt_timestamp)).wrapping_offset((i) as isize))).umac_path) as *mut core::ffi::c_void));
                break '__kf_loop_1;
            }
            {
                j = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((13 as i32)))) { break '__kf_loop_3; }
                    ((*(((*((((&raw mut (*(htt_soc)).pdevid_tt)) as *mut dp_htt_timestamp)).wrapping_offset((i) as isize))).lmac_path).wrapping_offset((j) as isize))).bp_start_tt = ((((1 as i32)).wrapping_neg()) as u64);
                }
            }
        }
    }
    if ((i) != ((1 as i32))) {
        {
            j = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((j) < (i))) { break '__kf_loop_4; }
                __qdf_mem_free(((((*((((&raw mut (*(htt_soc)).pdevid_tt)) as *mut dp_htt_timestamp)).wrapping_offset((j) as isize))).umac_path) as *mut core::ffi::c_void));
                __qdf_mem_free(((((*((((&raw mut (*(htt_soc)).pdevid_tt)) as *mut dp_htt_timestamp)).wrapping_offset((j) as isize))).lmac_path) as *mut core::ffi::c_void));
            }
        }
        __qdf_mem_free(((htt_soc) as *mut core::ffi::c_void));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut htt_soc);
    }
    (*(htt_soc)).dp_soc = soc;
    (*(htt_soc)).htc_soc = htc_handle;
    qdf_spinlock_create((((&raw mut (*(htt_soc)).htt_tx_mutex)) as *mut qdf_spinlock), ((b"htt_soc_attach\0".as_ptr()) as *const u8), (2613 as i32));
    return htt_soc;
}

// source line 2645
unsafe extern "C" fn dp_pktlog_msg_handler(mut soc: *mut htt_soc, mut msg_word: *mut u32) {
}

// source line 2934
unsafe extern "C" fn dp_vdev_txrx_hw_stats_handler(mut soc: *mut htt_soc, mut msg_word: *mut u32) {
}

// source line 2947
unsafe extern "C" fn dp_sawf_def_queues_update_map_report_conf(mut soc: *mut htt_soc, mut msg_word: *mut u32, mut htt_t2h_msg: *mut sk_buff) {
}

// source line 3010
unsafe extern "C" fn dp_sawf_msduq_map(mut soc: *mut htt_soc, mut msg_word: *mut u32, mut htt_t2h_msg: *mut sk_buff) {
}

// source line 3014
unsafe extern "C" fn dp_sawf_mpdu_stats_handler(mut soc: *mut htt_soc, mut htt_t2h_msg: *mut sk_buff) {
}

// source line 3017
unsafe extern "C" fn dp_sawf_dynamic_ast_update(mut soc: *mut htt_soc, mut msg_word: *mut u32, mut htt_t2h_msg: *mut sk_buff) {
}

// source line 3021
unsafe extern "C" fn dp_sawf_msduq_recfg_ind(mut soc: *mut htt_soc, mut msg_word: *mut u32) -> u32 {
    return (0 as u32);
}

// source line 3036
unsafe extern "C" fn time_allow_print(mut htt_bp_handler: *mut bp_handler, mut ring_id: u8, mut th_time: u32) -> bool {
    let mut tstamp: u64 = 0 as u64;
    let mut path: *mut bp_handler = ((((htt_bp_handler).wrapping_offset((ring_id) as isize))) as *mut bp_handler);
    tstamp = qdf_get_system_timestamp();
    if (!(!(path).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (((*(path)).bp_start_tt) == (((((1 as i32)).wrapping_neg()) as u64))) {
        (*(path)).bp_start_tt = tstamp;
        (*(path)).bp_duration = (0 as u64);
        (*(path)).bp_last_tt = tstamp;
        (*(path)).bp_counter = (((1 as i32)) as u64);
        return ((1 as i32)) != 0;
    }
    (*(path)).bp_duration = ((tstamp).wrapping_sub((*(path)).bp_start_tt));
    (*(path)).bp_last_tt = tstamp;
    { let __lp = ((&raw mut (*(path)).bp_counter)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if (((*(path)).bp_duration) >= (((th_time) as u64))) {
        (*(path)).bp_start_tt = ((((1 as i32)).wrapping_neg()) as u64);
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 3067
unsafe extern "C" fn dp_htt_alert_print(mut msg_type: u32, mut pdev: *mut dp_pdev, mut ring_id: u8, mut hp_idx: u16, mut tp_idx: u16, mut bkp_time: u32, mut htt_bp_handler: *mut bp_handler, mut ring_stype: *mut u8) {
    qdf_trace_msg((((69 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: seq_num %u msg_type: %d pdev_id: %d ring_type: %s \0".as_ptr()) as *const u8), ((b"dp_htt_alert_print\0".as_ptr()) as *const u8), ((*(pdev)).bkp_stats).seq_num, msg_type, (((*(pdev)).pdev_id) as i32), ring_stype);
    qdf_trace_msg((((69 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: ring_id: %d hp_idx: %d tp_idx: %d bkpressure_time_ms: %d \0".as_ptr()) as *const u8), ((b"dp_htt_alert_print\0".as_ptr()) as *const u8), ((ring_id) as i32), ((hp_idx) as i32), ((tp_idx) as i32), bkp_time);
    qdf_trace_msg((((69 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: last_bp_event: %ld, total_bp_duration: %ld, bp_counter: %ld\0".as_ptr()) as *const u8), ((b"dp_htt_alert_print\0".as_ptr()) as *const u8), ((*(htt_bp_handler).wrapping_offset((ring_id) as isize))).bp_last_tt, ((*(htt_bp_handler).wrapping_offset((ring_id) as isize))).bp_duration, ((*(htt_bp_handler).wrapping_offset((ring_id) as isize))).bp_counter);
}

// source line 3099
unsafe extern "C" fn dp_get_srng_ring_state_from_hal(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev, mut srng: *mut dp_srng, mut ring_type: u32, mut state: *mut dp_srng_ring_state) -> u32 {
    let mut hal_soc: *mut hal_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_soc);
    if (((((((!(!(soc).is_null()))) || ((!(!(srng).is_null()))))) || ((!(!((*(srng)).hal_srng).is_null()))))) || ((!(!(state).is_null())))) {
        return (((4 as i32)) as u32);
    }
    hal_soc = (((*(soc)).hal_soc) as *mut hal_soc);
    hal_get_sw_hptp((((*(soc)).hal_soc) as *mut core::ffi::c_void), (*(srng)).hal_srng, (((&raw mut (*(state)).sw_tail)) as *mut u32), (((&raw mut (*(state)).sw_head)) as *mut u32));
    hal_get_hw_hptp((*(soc)).hal_soc, (*(srng)).hal_srng, (((&raw mut (*(state)).hw_head)) as *mut u32), (((&raw mut (*(state)).hw_tail)) as *mut u32), ((ring_type) as u8));
    (*(state)).ring_type = ring_type;
    return (0 as u32);
}

// source line 3124
#[inline(always)]
unsafe extern "C" fn dp_validate_ring_num(mut ring_num: i32) -> bool {
    if __dp_assert_always_internal(((ring_num) < ((64 as i32)))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Ring number %d crossed max rings %d\0".as_ptr()) as *const u8), ((b"dp_validate_ring_num\0".as_ptr()) as *const u8), ring_num, (64 as i32));
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 3136
unsafe extern "C" fn dp_queue_mon_ring_stats(mut pdev: *mut dp_pdev, mut lmac_id: i32, mut num_srng: *mut u32, mut soc_srngs_state: *mut dp_soc_srngs_state) {
    let mut status: u32 = 0 as u32;
    if (*((*((*(pdev)).soc)).wlan_cfg_ctx)).rxdma1_enable {
        status = dp_get_srng_ring_state_from_hal((*(pdev)).soc, pdev, (((((((&raw mut (*((*(pdev)).soc)).rxdma_mon_buf_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng), (((16 as i32)) as u32), (((((((&raw mut (*(soc_srngs_state)).ring_state)) as *mut dp_srng_ring_state)).wrapping_offset(((*(num_srng))) as isize))) as *mut dp_srng_ring_state));
        if ((status) == ((0 as u32))) {
            { let __lp = (num_srng) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            if dp_validate_ring_num((((*(num_srng))) as i32)) {
                return;
            }
        }
        status = dp_get_srng_ring_state_from_hal((*(pdev)).soc, pdev, (((((((&raw mut (*((*(pdev)).soc)).rxdma_mon_dst_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng), (((18 as i32)) as u32), (((((((&raw mut (*(soc_srngs_state)).ring_state)) as *mut dp_srng_ring_state)).wrapping_offset(((*(num_srng))) as isize))) as *mut dp_srng_ring_state));
        if ((status) == ((0 as u32))) {
            { let __lp = (num_srng) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            if dp_validate_ring_num((((*(num_srng))) as i32)) {
                return;
            }
        }
        status = dp_get_srng_ring_state_from_hal((*(pdev)).soc, pdev, (((((((&raw mut (*((*(pdev)).soc)).rxdma_mon_desc_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng), (((19 as i32)) as u32), (((((((&raw mut (*(soc_srngs_state)).ring_state)) as *mut dp_srng_ring_state)).wrapping_offset(((*(num_srng))) as isize))) as *mut dp_srng_ring_state));
        if ((status) == ((0 as u32))) {
            { let __lp = (num_srng) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            {
                if core::hint::unlikely((!((((*(num_srng))) < ((((64 as i32)) as u32)))))) {
                    { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"*num_srng < 64\0".as_ptr()) as *mut u8), ((b"dp_queue_mon_ring_stats\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (3175 as i32)) };
                    dump_stack();
                    {
                        {
                        }
                    }
                }
            }
            if dp_validate_ring_num((((*(num_srng))) as i32)) {
                return;
            }
        }
    }
}

// source line 3206
#[inline(always)]
unsafe extern "C" fn dp_get_tcl_cmd_cred_ring_state_from_hal(mut pdev: *mut dp_pdev, mut ring_state: *mut dp_srng_ring_state) -> u32 {
    return (0 as u32);
}

// source line 3224
#[inline(always)]
unsafe extern "C" fn dp_get_tcl_status_ring_state_from_hal(mut pdev: *mut dp_pdev, mut ring_state: *mut dp_srng_ring_state) -> u32 {
    return (0 as u32);
}

// source line 3238
unsafe extern "C" fn dp_queue_ring_stats(mut pdev: *mut dp_pdev) {
    let mut i: u32 = 0 as u32;
    let mut mac_id: i32 = 0 as i32;
    let mut lmac_id: i32 = 0 as i32;
    let mut j: u32 = (0 as u32);
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut soc_srngs_state: *mut dp_soc_srngs_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc_srngs_state);
    let mut drop_srngs_state: *mut dp_soc_srngs_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc_srngs_state);
    let mut status: u32 = 0 as u32;
    soc_srngs_state = ((__qdf_mem_malloc((1304u64), ((b"dp_queue_ring_stats\0".as_ptr()) as *const u8), (((3249 as i32)) as u32))) as *mut dp_soc_srngs_state);
    if (!(!(soc_srngs_state).is_null())) {
        qdf_trace_msg((((128 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Memory alloc failed for back pressure event\0".as_ptr()) as *const u8), ((b"dp_queue_ring_stats\0".as_ptr()) as *const u8));
        return;
    }
    status = dp_get_srng_ring_state_from_hal((*(pdev)).soc, pdev, (((&raw mut (*((*(pdev)).soc)).reo_exception_ring)) as *mut dp_srng), (((1 as i32)) as u32), (((((((&raw mut (*(soc_srngs_state)).ring_state)) as *mut dp_srng_ring_state)).wrapping_offset((j) as isize))) as *mut dp_srng_ring_state));
    if ((status) == ((0 as u32))) {
        { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
        if dp_validate_ring_num(((j) as i32)) {
            return;
        }
    }
    status = dp_get_srng_ring_state_from_hal((*(pdev)).soc, pdev, (((&raw mut (*((*(pdev)).soc)).reo_reinject_ring)) as *mut dp_srng), (((2 as i32)) as u32), (((((((&raw mut (*(soc_srngs_state)).ring_state)) as *mut dp_srng_ring_state)).wrapping_offset((j) as isize))) as *mut dp_srng_ring_state));
    if ((status) == ((0 as u32))) {
        { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
        if dp_validate_ring_num(((j) as i32)) {
            return;
        }
    }
    status = dp_get_srng_ring_state_from_hal((*(pdev)).soc, pdev, (((&raw mut (*((*(pdev)).soc)).reo_cmd_ring)) as *mut dp_srng), (((3 as i32)) as u32), (((((((&raw mut (*(soc_srngs_state)).ring_state)) as *mut dp_srng_ring_state)).wrapping_offset((j) as isize))) as *mut dp_srng_ring_state));
    if ((status) == ((0 as u32))) {
        { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
        if dp_validate_ring_num(((j) as i32)) {
            return;
        }
    }
    status = dp_get_srng_ring_state_from_hal((*(pdev)).soc, pdev, (((&raw mut (*((*(pdev)).soc)).reo_status_ring)) as *mut dp_srng), (((4 as i32)) as u32), (((((((&raw mut (*(soc_srngs_state)).ring_state)) as *mut dp_srng_ring_state)).wrapping_offset((j) as isize))) as *mut dp_srng_ring_state));
    if ((status) == ((0 as u32))) {
        { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
        if dp_validate_ring_num(((j) as i32)) {
            return;
        }
    }
    status = dp_get_srng_ring_state_from_hal((*(pdev)).soc, pdev, (((&raw mut (*((*(pdev)).soc)).rx_rel_ring)) as *mut dp_srng), (((13 as i32)) as u32), (((((((&raw mut (*(soc_srngs_state)).ring_state)) as *mut dp_srng_ring_state)).wrapping_offset((j) as isize))) as *mut dp_srng_ring_state));
    if ((status) == ((0 as u32))) {
        { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
        if dp_validate_ring_num(((j) as i32)) {
            return;
        }
    }
    status = dp_get_tcl_cmd_cred_ring_state_from_hal(pdev, (((((((&raw mut (*(soc_srngs_state)).ring_state)) as *mut dp_srng_ring_state)).wrapping_offset((j) as isize))) as *mut dp_srng_ring_state));
    if ((status) == ((0 as u32))) {
        { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
        if dp_validate_ring_num(((j) as i32)) {
            return;
        }
    }
    status = dp_get_tcl_status_ring_state_from_hal(pdev, (((((((&raw mut (*(soc_srngs_state)).ring_state)) as *mut dp_srng_ring_state)).wrapping_offset((j) as isize))) as *mut dp_srng_ring_state));
    if ((status) == ((0 as u32))) {
        { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
        if dp_validate_ring_num(((j) as i32)) {
            return;
        }
    }
    status = dp_get_srng_ring_state_from_hal((*(pdev)).soc, pdev, (((&raw mut (*((*(pdev)).soc)).wbm_desc_rel_ring)) as *mut dp_srng), (((12 as i32)) as u32), (((((((&raw mut (*(soc_srngs_state)).ring_state)) as *mut dp_srng_ring_state)).wrapping_offset((j) as isize))) as *mut dp_srng_ring_state));
    if ((status) == ((0 as u32))) {
        { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
        if dp_validate_ring_num(((j) as i32)) {
            return;
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((8 as i32)) as u32)))) { break '__kf_loop_1; }
            status = dp_get_srng_ring_state_from_hal((*(pdev)).soc, pdev, (((((((&raw mut (*((*(pdev)).soc)).reo_dest_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))) as *mut dp_srng), (0 as u32), (((((((&raw mut (*(soc_srngs_state)).ring_state)) as *mut dp_srng_ring_state)).wrapping_offset((j) as isize))) as *mut dp_srng_ring_state));
            if ((status) == ((0 as u32))) {
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                if dp_validate_ring_num(((j) as i32)) {
                    break '__kf_loop_1;
                }
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*((*(pdev)).soc)).num_tcl_data_rings) as u32)))) { break '__kf_loop_2; }
            status = dp_get_srng_ring_state_from_hal((*(pdev)).soc, pdev, (((((((&raw mut (*((*(pdev)).soc)).tcl_data_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))) as *mut dp_srng), (((5 as i32)) as u32), (((((((&raw mut (*(soc_srngs_state)).ring_state)) as *mut dp_srng_ring_state)).wrapping_offset((j) as isize))) as *mut dp_srng_ring_state));
            if ((status) == ((0 as u32))) {
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                if dp_validate_ring_num(((j) as i32)) {
                    break '__kf_loop_2;
                }
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((5 as i32)) as u32)))) { break '__kf_loop_3; }
            status = dp_get_srng_ring_state_from_hal((*(pdev)).soc, pdev, (((((((&raw mut (*((*(pdev)).soc)).tx_comp_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))) as *mut dp_srng), (((13 as i32)) as u32), (((((((&raw mut (*(soc_srngs_state)).ring_state)) as *mut dp_srng_ring_state)).wrapping_offset((j) as isize))) as *mut dp_srng_ring_state));
            if ((status) == ((0 as u32))) {
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                if dp_validate_ring_num(((j) as i32)) {
                    break '__kf_loop_3;
                }
            }
        }
    }
    lmac_id = dp_get_lmac_id_for_pdev_id((*(pdev)).soc, (0 as u32), (((*(pdev)).pdev_id) as u32));
    status = dp_get_srng_ring_state_from_hal((*(pdev)).soc, pdev, (((((((&raw mut (*((*(pdev)).soc)).rx_refill_buf_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng), (((14 as i32)) as u32), (((((((&raw mut (*(soc_srngs_state)).ring_state)) as *mut dp_srng_ring_state)).wrapping_offset((j) as isize))) as *mut dp_srng_ring_state));
    if ((status) == ((0 as u32))) {
        { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
        if dp_validate_ring_num(((j) as i32)) {
            return;
        }
    }
    status = dp_get_srng_ring_state_from_hal((*(pdev)).soc, pdev, (((&raw mut (*((*(pdev)).soc)).rx_refill_buf_ring2)) as *mut dp_srng), (((14 as i32)) as u32), (((((((&raw mut (*(soc_srngs_state)).ring_state)) as *mut dp_srng_ring_state)).wrapping_offset((j) as isize))) as *mut dp_srng_ring_state));
    if ((status) == ((0 as u32))) {
        { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
        if dp_validate_ring_num(((j) as i32)) {
            return;
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_4; }
            status = dp_get_srng_ring_state_from_hal((*(pdev)).soc, pdev, (((((((&raw mut (*(pdev)).rx_mac_buf_ring)) as *mut dp_srng)).wrapping_offset((i) as isize))) as *mut dp_srng), (((14 as i32)) as u32), (((((((&raw mut (*(soc_srngs_state)).ring_state)) as *mut dp_srng_ring_state)).wrapping_offset((j) as isize))) as *mut dp_srng_ring_state));
            if ((status) == ((0 as u32))) {
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                if dp_validate_ring_num(((j) as i32)) {
                    break '__kf_loop_4;
                }
            }
        }
    }
    {
        mac_id = (0 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
            if !(((mac_id) < ((((*((*(soc)).wlan_cfg_ctx)).num_rxdma_status_rings_per_pdev) as i32)))) { break '__kf_loop_5; }
            lmac_id = dp_get_lmac_id_for_pdev_id((*(pdev)).soc, ((mac_id) as u32), (((*(pdev)).pdev_id) as u32));
            dp_queue_mon_ring_stats(pdev, lmac_id, (((&raw mut (j))) as *mut u32), soc_srngs_state);
            status = dp_get_srng_ring_state_from_hal((*(pdev)).soc, pdev, (((((((&raw mut (*((*(pdev)).soc)).rxdma_mon_status_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng), (((17 as i32)) as u32), (((((((&raw mut (*(soc_srngs_state)).ring_state)) as *mut dp_srng_ring_state)).wrapping_offset((j) as isize))) as *mut dp_srng_ring_state));
            if ((status) == ((0 as u32))) {
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                if dp_validate_ring_num(((j) as i32)) {
                    break '__kf_loop_5;
                }
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*((*(soc)).wlan_cfg_ctx)).num_rxdma_dst_rings_per_pdev) as u32)))) { break '__kf_loop_6; }
            lmac_id = dp_get_lmac_id_for_pdev_id((*(pdev)).soc, i, (((*(pdev)).pdev_id) as u32));
            status = dp_get_srng_ring_state_from_hal((*(pdev)).soc, pdev, (((((((&raw mut (*((*(pdev)).soc)).rxdma_err_dst_ring)) as *mut dp_srng)).wrapping_offset((lmac_id) as isize))) as *mut dp_srng), (((15 as i32)) as u32), (((((((&raw mut (*(soc_srngs_state)).ring_state)) as *mut dp_srng_ring_state)).wrapping_offset((j) as isize))) as *mut dp_srng_ring_state));
            if ((status) == ((0 as u32))) {
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                if dp_validate_ring_num(((j) as i32)) {
                    break '__kf_loop_6;
                }
            }
        }
    }
    (*(soc_srngs_state)).max_ring_id = j;
    qdf_spin_lock_bh((((&raw mut ((*(pdev)).bkp_stats).list_lock)) as *mut qdf_spinlock), ((b"dp_queue_ring_stats\0".as_ptr()) as *const u8));
    (*(soc_srngs_state)).seq_num = ((*(pdev)).bkp_stats).seq_num;
    if ((((((*(pdev)).bkp_stats).queue_depth) as i32)) >= ((16 as i32))) {
        drop_srngs_state = (*((((&raw mut ((*(pdev)).bkp_stats).list)) as *mut __anon_rec_5943b455d693))).tqh_first;
        if (!(__dp_assert_always_internal(!(drop_srngs_state).is_null()))) {
            {
                if ((((*(drop_srngs_state)).list_elem).tqe_next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc_srngs_state))) {
                    ((*(((*(drop_srngs_state)).list_elem).tqe_next)).list_elem).tqe_prev = ((*(drop_srngs_state)).list_elem).tqe_prev;
                } else {
                    (*((((&raw mut ((*(pdev)).bkp_stats).list)) as *mut __anon_rec_5943b455d693))).tqh_last = ((*(drop_srngs_state)).list_elem).tqe_prev;
                }
                (*(((*(drop_srngs_state)).list_elem).tqe_prev)) = ((*(drop_srngs_state)).list_elem).tqe_next;
                {
                    ((*(drop_srngs_state)).list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc_srngs_state);
                }
                {
                    ((*(drop_srngs_state)).list_elem).tqe_prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_soc_srngs_state);
                }
            }
            __qdf_mem_free(((drop_srngs_state) as *mut core::ffi::c_void));
            { let __lp = ((&raw mut ((*(pdev)).bkp_stats).queue_depth)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
    }
    { let __lp = ((&raw mut ((*(pdev)).bkp_stats).queue_depth)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    {
        ((*(soc_srngs_state)).list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc_srngs_state);
        ((*(soc_srngs_state)).list_elem).tqe_prev = (*((((&raw mut ((*(pdev)).bkp_stats).list)) as *mut __anon_rec_5943b455d693))).tqh_last;
        (*((*((((&raw mut ((*(pdev)).bkp_stats).list)) as *mut __anon_rec_5943b455d693))).tqh_last)) = soc_srngs_state;
        (*((((&raw mut ((*(pdev)).bkp_stats).list)) as *mut __anon_rec_5943b455d693))).tqh_last = (((&raw mut ((*(soc_srngs_state)).list_elem).tqe_next)) as *mut *mut dp_soc_srngs_state);
    }
    { let __lp = ((&raw mut ((*(pdev)).bkp_stats).seq_num)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    qdf_spin_unlock_bh((((&raw mut ((*(pdev)).bkp_stats).list_lock)) as *mut qdf_spinlock));
    qdf_queue_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((*(pdev)).bkp_stats).work_queue, (((&raw mut ((*(pdev)).bkp_stats).work)) as *mut __qdf_work_t));
}

// source line 3493
unsafe extern "C" fn dp_check_backpressure_in_monitor(mut ring_id: u8, mut pdev: *mut dp_pdev) {
    if ((((((ring_id) as i32)) >= ((9 as i32)))) && (((((ring_id) as i32)) <= ((13 as i32))))) {
        (*((*(pdev)).monitor_pdev)).is_bkpressure = ((1 as i32)) != 0;
    }
}

// source line 3513
unsafe extern "C" fn dp_htt_bkp_event_alert(mut msg_word: *mut u32, mut soc: *mut htt_soc) {
    let mut ring_type: u8 = 0 as u8;
    let mut pdev_id: u8 = 0 as u8;
    let mut target_pdev_id: u8 = 0 as u8;
    let mut ring_id: u8 = 0 as u8;
    let mut hp_idx: u16 = 0 as u16;
    let mut tp_idx: u16 = 0 as u16;
    let mut bkp_time: u32 = 0 as u32;
    let mut th_time: u32 = 0 as u32;
    let mut msg_type: u32 = 0 as u32;
    let mut dpsoc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut radio_tt: *mut dp_htt_timestamp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_htt_timestamp);
    let mut soc_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cfg_dp_soc_ctxt);
    if (!(!(soc).is_null())) {
        return;
    }
    dpsoc = (*(soc)).dp_soc;
    soc_cfg_ctx = (*(dpsoc)).wlan_cfg_ctx;
    msg_type = (((*(msg_word))) & ((((255 as i32)) as u32)));
    ring_type = (((((((*(msg_word))) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
    target_pdev_id = (((((((*(msg_word))) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
    pdev_id = ((dp_get_host_pdev_id_for_target_pdev_id((*(soc)).dp_soc, ((target_pdev_id) as u32))) as u8);
    if ((((pdev_id) as i32)) >= ((1 as i32))) {
        __qdf_trace_noop((((128 as i32)) as u32), ((b"%pK: pdev id %d is invalid\0".as_ptr()) as *const u8), soc, ((pdev_id) as i32));
        return;
    }
    th_time = ((wlan_cfg_time_control_bp(soc_cfg_ctx)) as u32);
    pdev = (*((((&raw mut (*(dpsoc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((pdev_id) as isize));
    ring_id = (((((((*(msg_word))) & ((4278190080 as u32)))) >> (((24 as i32)) as u32))) as u8);
    hp_idx = (((((*((msg_word).wrapping_offset(((1 as i32)) as isize)))) & ((((65535 as i32)) as u32)))) as u16);
    tp_idx = (((((((*((msg_word).wrapping_offset(((1 as i32)) as isize)))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32))) as u16);
    bkp_time = (((*((msg_word).wrapping_offset(((2 as i32)) as isize)))) & ((4294967295 as u32)));
    radio_tt = (((((((&raw mut (*(soc)).pdevid_tt)) as *mut dp_htt_timestamp)).wrapping_offset((pdev_id) as isize))) as *mut dp_htt_timestamp);
    match ((((ring_type) as i32)) as i128) {
        0 => '__kf_sw_1: {
            if (!(time_allow_print((*(radio_tt)).umac_path, ring_id, th_time))) {
                return;
            }
            dp_htt_alert_print(msg_type, pdev, ring_id, hp_idx, tp_idx, bkp_time, (*(radio_tt)).umac_path, ((b"HTT_SW_RING_TYPE_UMAC\0".as_ptr()) as *mut u8));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (!(time_allow_print((*(radio_tt)).lmac_path, ring_id, th_time))) {
                return;
            }
            dp_check_backpressure_in_monitor(ring_id, pdev);
            dp_htt_alert_print(msg_type, pdev, ring_id, hp_idx, tp_idx, bkp_time, (*(radio_tt)).lmac_path, ((b"HTT_SW_RING_TYPE_LMAC\0".as_ptr()) as *mut u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Invalid ring type: %d\0".as_ptr()) as *const u8), ((b"dp_htt_bkp_event_alert\0".as_ptr()) as *const u8), ((ring_type) as i32));
            break '__kf_sw_1;
        },
    }
    dp_queue_ring_stats(pdev);
}

// source line 3600
unsafe extern "C" fn dp_offload_ind_handler(mut soc: *mut htt_soc, mut msg_word: *mut u32) {
}

// source line 3627
#[inline(always)]
unsafe extern "C" fn dp_update_mlo_ts_offset(mut soc: *mut dp_soc, mut ts_lo: u32, mut ts_hi: u32) {
}

// source line 3631
#[inline(always)]
unsafe extern "C" fn dp_update_mlo_delta_tsf2(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev) {
}

// source line 3634
unsafe extern "C" fn dp_htt_mlo_peer_map_handler(mut soc: *mut htt_soc, mut msg_word: *mut u32) {
    let mut mac_addr_deswizzle_buf: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut mlo_peer_mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut mlo_peer_id: u16 = 0 as u16;
    let mut num_links: u8 = 0 as u8;
    let mut mlo_flow_info: [dp_mlo_flow_override_info; 3] = core::mem::zeroed::<[dp_mlo_flow_override_info; 3]>();
    let mut mlo_link_info: [dp_mlo_link_info; 4] = core::mem::zeroed::<[dp_mlo_link_info; 4]>();
    let mut tlv_type: u32 = (((255 as i32)) as u32);
    let mut tlv_len: u16 = (0 as u16);
    let mut i: i32 = (0 as i32);
    mlo_peer_id = (((((((*(msg_word))) & ((((16776960 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u16);
    num_links = (((((((*(msg_word))) & ((((117440512 as i32)) as u32)))) >> (((24 as i32)) as u32))) as u8);
    mlo_peer_mac_addr = htt_t2h_mac_addr_deswizzle((((msg_word).wrapping_offset(((1 as i32)) as isize)) as *mut u8), (((((((&raw mut (mac_addr_deswizzle_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
    ((*((((&raw mut (mlo_flow_info))) as *mut dp_mlo_flow_override_info)).wrapping_offset(((0 as i32)) as isize))).ast_idx = (((((*((msg_word).wrapping_offset(((3 as i32)) as isize)))) & ((((65535 as i32)) as u32)))) as u16);
    ((*((((&raw mut (mlo_flow_info))) as *mut dp_mlo_flow_override_info)).wrapping_offset(((0 as i32)) as isize))).ast_idx_valid = (((((((*((msg_word).wrapping_offset(((3 as i32)) as isize)))) & ((((65536 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
    ((*((((&raw mut (mlo_flow_info))) as *mut dp_mlo_flow_override_info)).wrapping_offset(((0 as i32)) as isize))).chip_id = (((((((*((msg_word).wrapping_offset(((3 as i32)) as isize)))) & ((((917504 as i32)) as u32)))) >> (((17 as i32)) as u32))) as u8);
    ((*((((&raw mut (mlo_flow_info))) as *mut dp_mlo_flow_override_info)).wrapping_offset(((0 as i32)) as isize))).tidmask = (((((((*((msg_word).wrapping_offset(((3 as i32)) as isize)))) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))) as u8);
    ((*((((&raw mut (mlo_flow_info))) as *mut dp_mlo_flow_override_info)).wrapping_offset(((0 as i32)) as isize))).cache_set_num = (((((((*((msg_word).wrapping_offset(((3 as i32)) as isize)))) & ((4026531840 as u32)))) >> (((28 as i32)) as u32))) as u8);
    ((*((((&raw mut (mlo_flow_info))) as *mut dp_mlo_flow_override_info)).wrapping_offset(((1 as i32)) as isize))).ast_idx = (((((*((msg_word).wrapping_offset(((3 as i32)) as isize)))) & ((((65535 as i32)) as u32)))) as u16);
    ((*((((&raw mut (mlo_flow_info))) as *mut dp_mlo_flow_override_info)).wrapping_offset(((1 as i32)) as isize))).ast_idx_valid = (((((((*((msg_word).wrapping_offset(((3 as i32)) as isize)))) & ((((65536 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
    ((*((((&raw mut (mlo_flow_info))) as *mut dp_mlo_flow_override_info)).wrapping_offset(((1 as i32)) as isize))).chip_id = (((((((*((msg_word).wrapping_offset(((3 as i32)) as isize)))) & ((((917504 as i32)) as u32)))) >> (((17 as i32)) as u32))) as u8);
    ((*((((&raw mut (mlo_flow_info))) as *mut dp_mlo_flow_override_info)).wrapping_offset(((1 as i32)) as isize))).tidmask = (((((((*((msg_word).wrapping_offset(((3 as i32)) as isize)))) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))) as u8);
    ((*((((&raw mut (mlo_flow_info))) as *mut dp_mlo_flow_override_info)).wrapping_offset(((1 as i32)) as isize))).cache_set_num = (((((((*((msg_word).wrapping_offset(((3 as i32)) as isize)))) & ((4026531840 as u32)))) >> (((28 as i32)) as u32))) as u8);
    ((*((((&raw mut (mlo_flow_info))) as *mut dp_mlo_flow_override_info)).wrapping_offset(((2 as i32)) as isize))).ast_idx = (((((*((msg_word).wrapping_offset(((3 as i32)) as isize)))) & ((((65535 as i32)) as u32)))) as u16);
    ((*((((&raw mut (mlo_flow_info))) as *mut dp_mlo_flow_override_info)).wrapping_offset(((2 as i32)) as isize))).ast_idx_valid = (((((((*((msg_word).wrapping_offset(((3 as i32)) as isize)))) & ((((65536 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
    ((*((((&raw mut (mlo_flow_info))) as *mut dp_mlo_flow_override_info)).wrapping_offset(((2 as i32)) as isize))).chip_id = (((((((*((msg_word).wrapping_offset(((3 as i32)) as isize)))) & ((((917504 as i32)) as u32)))) >> (((17 as i32)) as u32))) as u8);
    ((*((((&raw mut (mlo_flow_info))) as *mut dp_mlo_flow_override_info)).wrapping_offset(((2 as i32)) as isize))).tidmask = (((((((*((msg_word).wrapping_offset(((3 as i32)) as isize)))) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))) as u8);
    ((*((((&raw mut (mlo_flow_info))) as *mut dp_mlo_flow_override_info)).wrapping_offset(((2 as i32)) as isize))).cache_set_num = (((((((*((msg_word).wrapping_offset(((3 as i32)) as isize)))) & ((4026531840 as u32)))) >> (((28 as i32)) as u32))) as u8);
    msg_word = (msg_word).wrapping_offset(((8 as i32)) as isize);
    '__kf_loop_1: while ((!(msg_word).is_null()) && (((i) < ((4 as i32))))) {
        ((*((((&raw mut (mlo_link_info))) as *mut dp_mlo_link_info)).wrapping_offset((i) as isize))).peer_chip_id = (((255 as i32)) as u8);
        ((*((((&raw mut (mlo_link_info))) as *mut dp_mlo_link_info)).wrapping_offset((i) as isize))).vdev_id = (((255 as i32)) as u8);
        tlv_type = (((*(msg_word))) & ((((4095 as i32)) as u32)));
        tlv_len = (((((((*(msg_word))) & ((((16773120 as i32)) as u32)))) >> (((12 as i32)) as u32))) as u16);
        if ((((tlv_len) as i32)) == ((0 as i32))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TLV Length is 0\0".as_ptr()) as *const u8), ((b"dp_htt_mlo_peer_map_handler\0".as_ptr()) as *const u8));
            break '__kf_loop_1;
        }
        if ((tlv_type) == ((0 as u32))) {
            ((*((((&raw mut (mlo_link_info))) as *mut dp_mlo_link_info)).wrapping_offset((i) as isize))).peer_chip_id = (((((((*((msg_word).wrapping_offset(((1 as i32)) as isize)))) & ((((117440512 as i32)) as u32)))) >> (((24 as i32)) as u32))) as u8);
            ((*((((&raw mut (mlo_link_info))) as *mut dp_mlo_link_info)).wrapping_offset((i) as isize))).vdev_id = (((((((*((msg_word).wrapping_offset(((1 as i32)) as isize)))) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
        }
        tlv_len = ((((((tlv_len) as i32)).wrapping_add((4 as i32)))) as u16);
        msg_word = (((((msg_word) as *mut u8)).wrapping_offset((((tlv_len) as i32)) as isize)) as *mut u32);
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    dp_rx_mlo_peer_map_handler((*(soc)).dp_soc, mlo_peer_id, mlo_peer_mac_addr, (((&raw mut (mlo_flow_info))) as *mut dp_mlo_flow_override_info), (((&raw mut (mlo_link_info))) as *mut dp_mlo_link_info));
}

// source line 3747
unsafe extern "C" fn dp_htt_t2h_primary_link_migration(mut soc: *mut htt_soc, mut msg_word: *mut u32) {
}

// source line 3753
unsafe extern "C" fn dp_htt_mlo_peer_unmap_handler(mut soc: *mut htt_soc, mut msg_word: *mut u32) {
    let mut mlo_peer_id: u16 = (((((((*(msg_word))) & ((((16776960 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u16);
    dp_rx_mlo_peer_unmap_handler((*(soc)).dp_soc, mlo_peer_id);
}

// source line 3763
unsafe extern "C" fn dp_rx_mlo_timestamp_ind_handler(mut soc: *mut dp_soc, mut msg_word: *mut u32) {
    let mut pdev_id: u8 = 0 as u8;
    let mut target_pdev_id: u8 = 0 as u8;
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    if (!(!(soc).is_null())) {
        return;
    }
    target_pdev_id = (((((((*(msg_word))) & ((((768 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
    pdev_id = ((dp_get_host_pdev_id_for_target_pdev_id(soc, ((target_pdev_id) as u32))) as u8);
    if ((((pdev_id) as i32)) >= ((1 as i32))) {
        __qdf_trace_noop((((128 as i32)) as u32), ((b"%pK: pdev id %d is invalid\0".as_ptr()) as *const u8), soc, ((pdev_id) as i32));
        return;
    }
    pdev = (*((((&raw mut (*(soc)).pdev_list)) as *mut *mut dp_pdev)).wrapping_offset((pdev_id) as isize));
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev\0".as_ptr()) as *const u8), ((b"dp_rx_mlo_timestamp_ind_handler\0".as_ptr()) as *const u8));
        return;
    }
    dp_wdi_event_handler((((296 as i32)) as u32), soc, ((msg_word) as *mut core::ffi::c_void), (((65535 as i32)) as u16), ((1 as i32)).wrapping_neg(), pdev_id);
    qdf_spin_lock_bh((((&raw mut ((*(soc)).htt_stats).lock)) as *mut qdf_spinlock), ((b"dp_rx_mlo_timestamp_ind_handler\0".as_ptr()) as *const u8));
    dp_mlo_sync_timestamp::__bf_set_msg_type((((&raw mut (*(pdev)).timestamp)) as *mut dp_mlo_sync_timestamp), (((*(msg_word))) & ((((255 as i32)) as u32))));
    dp_mlo_sync_timestamp::__bf_set_pdev_id((((&raw mut (*(pdev)).timestamp)) as *mut dp_mlo_sync_timestamp), ((pdev_id) as u32));
    dp_mlo_sync_timestamp::__bf_set_chip_id((((&raw mut (*(pdev)).timestamp)) as *mut dp_mlo_sync_timestamp), (((((*(msg_word))) & ((((3072 as i32)) as u32)))) >> (((10 as i32)) as u32)));
    dp_mlo_sync_timestamp::__bf_set_mac_clk_freq((((&raw mut (*(pdev)).timestamp)) as *mut dp_mlo_sync_timestamp), (((((*(msg_word))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32)));
    ((*(pdev)).timestamp).sync_tstmp_lo_us = (*((msg_word).wrapping_offset(((1 as i32)) as isize)));
    ((*(pdev)).timestamp).sync_tstmp_hi_us = (*((msg_word).wrapping_offset(((2 as i32)) as isize)));
    ((*(pdev)).timestamp).mlo_offset_lo_us = (*((msg_word).wrapping_offset(((3 as i32)) as isize)));
    ((*(pdev)).timestamp).mlo_offset_hi_us = (*((msg_word).wrapping_offset(((4 as i32)) as isize)));
    ((*(pdev)).timestamp).mlo_offset_clks = (*((msg_word).wrapping_offset(((5 as i32)) as isize)));
    dp_mlo_sync_timestamp::__bf_set_mlo_comp_us((((&raw mut (*(pdev)).timestamp)) as *mut dp_mlo_sync_timestamp), (((*((msg_word).wrapping_offset(((6 as i32)) as isize)))) & ((((65535 as i32)) as u32))));
    dp_mlo_sync_timestamp::__bf_set_mlo_comp_clks((((&raw mut (*(pdev)).timestamp)) as *mut dp_mlo_sync_timestamp), (((((*((msg_word).wrapping_offset(((6 as i32)) as isize)))) & ((((67043328 as i32)) as u32)))) >> (((16 as i32)) as u32)));
    dp_mlo_sync_timestamp::__bf_set_mlo_comp_timer((((&raw mut (*(pdev)).timestamp)) as *mut dp_mlo_sync_timestamp), (((*((msg_word).wrapping_offset(((7 as i32)) as isize)))) & ((((4194303 as i32)) as u32))));
    __qdf_trace_noop((((128 as i32)) as u32), ((b"tsf_lo=%d tsf_hi=%d, mlo_ofst_lo=%d, mlo_ofst_hi=%d\0".as_ptr()) as *const u8), ((*(pdev)).timestamp).sync_tstmp_lo_us, ((*(pdev)).timestamp).sync_tstmp_hi_us, ((*(pdev)).timestamp).mlo_offset_lo_us, ((*(pdev)).timestamp).mlo_offset_hi_us);
    qdf_spin_unlock_bh((((&raw mut ((*(soc)).htt_stats).lock)) as *mut qdf_spinlock));
    dp_update_mlo_ts_offset(soc, ((*(pdev)).timestamp).mlo_offset_lo_us, ((*(pdev)).timestamp).mlo_offset_hi_us);
    dp_update_mlo_delta_tsf2(soc, pdev);
}

// source line 3865
unsafe extern "C" fn dp_htt_rx_addba_handler(mut soc: *mut dp_soc, mut peer_id: u16, mut tid: u8, mut win_sz: u16) {
    let mut status: u16 = 0 as u16;
    let mut peer: *mut dp_peer = dp_peer_get_ref_by_id(soc, peer_id, (((13 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer not found peer id %d\0".as_ptr()) as *const u8), ((b"dp_htt_rx_addba_handler\0".as_ptr()) as *const u8), ((peer_id) as i32));
        return;
    }
    status = ((dp_addba_requestprocess_wifi3(((soc) as *mut cdp_soc_t), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), (((*((*(peer)).vdev)).vdev_id) as u16), (0 as u8), ((tid) as u16), (0 as u16), win_sz, (((65535 as i32)) as u16))) as u16);
    dp_addba_resp_tx_completion_wifi3(((soc) as *mut cdp_soc_t), (((&raw mut ((*(peer)).mac_addr).raw)) as *mut u8), (((*((*(peer)).vdev)).vdev_id) as u16), tid, ((status) as i32));
    dp_peer_unref_delete(peer, (((13 as i32)) as u32));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: PeerID %d BAW %d TID %d stat %d\0".as_ptr()) as *const u8), ((b"dp_htt_rx_addba_handler\0".as_ptr()) as *const u8), ((peer_id) as i32), ((win_sz) as i32), ((tid) as i32), ((status) as i32));
}

// source line 3903
unsafe extern "C" fn dp_htt_ppdu_id_fmt_handler(mut soc: *mut dp_soc, mut msg_word: *mut u32) {
    let mut msg_type: u8 = 0 as u8;
    let mut valid: u8 = 0 as u8;
    let mut bits: u8 = 0 as u8;
    let mut offset: u8 = 0 as u8;
    msg_type = (((((*(msg_word))) & ((((255 as i32)) as u32)))) as u8);
    { let __old = msg_word; let __nv = __old.wrapping_offset(((2 as i32)) as isize); msg_word = __nv; __nv };
    valid = (((((((*(msg_word))) & ((((65536 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
    bits = (((((((*(msg_word))) & ((((4063232 as i32)) as u32)))) >> (((17 as i32)) as u32))) as u8);
    offset = (((((((*(msg_word))) & ((((130023424 as i32)) as u32)))) >> (((22 as i32)) as u32))) as u8);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: link_id: valid %u bits %u offset %u\0".as_ptr()) as *const u8), ((b"dp_htt_ppdu_id_fmt_handler\0".as_ptr()) as *const u8), ((valid) as i32), ((bits) as i32), ((offset) as i32));
    if (valid) != 0 {
        (*(soc)).link_id_offset = offset;
        (*(soc)).link_id_bits = bits;
    }
}

// source line 4055
unsafe extern "C" fn dp_ipa_rx_cce_super_rule_setup_done_handler(mut soc: *mut htt_soc, mut msg_word: *mut u32) {
}

// source line 4062
#[inline(always)]
unsafe extern "C" fn dp_ipa_tx_super_rule_setup_done_handler(mut soc: *mut htt_soc, mut msg_word: *mut u32) {
}

// source line 4070
#[inline(always)]
unsafe extern "C" fn dp_htt_peer_ext_evt(mut soc: *mut htt_soc, mut msg_word: *mut u32) {
    let mut info: dp_peer_ext_evt_info = core::mem::zeroed::<dp_peer_ext_evt_info>();
    let mut mac_addr_deswizzle_buf: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    (info).peer_id = (((((((*(msg_word))) & ((((16776960 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u16);
    (info).vdev_id = (((((((*(msg_word))) & ((4278190080 as u32)))) >> (((24 as i32)) as u32))) as u8);
    (info).link_id = (((((((*((msg_word).wrapping_offset(((2 as i32)) as isize)))) & ((((458752 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
    (info).link_id_valid = ((((((*((msg_word).wrapping_offset(((2 as i32)) as isize)))) & ((((524288 as i32)) as u32)))) >> (((19 as i32)) as u32))) != 0;
    (info).peer_mac_addr = htt_t2h_mac_addr_deswizzle((((msg_word).wrapping_offset(((1 as i32)) as isize)) as *mut u8), (((((((&raw mut (mac_addr_deswizzle_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
    qdf_trace_msg((((128 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: peer id %u, vdev id %u, link id %u, valid %u,peer_mac %pM\0".as_ptr()) as *const u8), ((b"dp_htt_peer_ext_evt\0".as_ptr()) as *const u8), (((info).peer_id) as i32), (((info).vdev_id) as i32), (((info).link_id) as i32), (((info).link_id_valid) as i32), (info).peer_mac_addr);
    if ((((((info).link_id_valid) as i32)) != 0) && ((((((info).link_id) as i32)) >= ((4 as i32))))) {
        qdf_trace_msg((((128 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid link_id %d, ignore PEER_EXTENDED_EVENT\0".as_ptr()) as *const u8), ((b"dp_htt_peer_ext_evt\0".as_ptr()) as *const u8), (((info).link_id) as i32));
        return;
    }
    dp_rx_peer_ext_evt((*(soc)).dp_soc, (((&raw mut (info))) as *mut dp_peer_ext_evt_info));
}

// source line 4110
unsafe extern "C" fn dp_htt_rx_nbuf_free(mut nbuf: *mut sk_buff) {
    nbuf = wbuff_buff_put(nbuf);
    if !(nbuf).is_null() {
        qdf_nbuf_free(nbuf);
    }
}

// source line 4190
unsafe extern "C" fn dp_haps_indication(mut soc: *mut dp_soc, mut msg_word: *mut u32) {
}

// source line 4407
#[inline(always)]
unsafe extern "C" fn dp_htt_tx_latency_stats_handler(mut soc: *mut htt_soc, mut htt_t2h_msg: *mut sk_buff) {
}

// source line 4413
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_htt_t2h_msg_handler(mut context: *mut core::ffi::c_void, mut pkt: *mut _HTC_PACKET) {
    let mut soc: *mut htt_soc = ((context) as *mut htt_soc);
    let mut htt_t2h_msg: *mut sk_buff = (((*(pkt)).pPktContext) as *mut sk_buff);
    let mut msg_word: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut msg_type: u32 = 0 as u32;
    let mut free_buf: bool = ((1 as i32)) != 0;
    if (((*(pkt)).Status) != ((0 as u32))) {
        if (((*(pkt)).Status) != ((((9 as i32)) as u32))) {
            { let __lp = ((&raw mut ((*(soc)).stats).htc_err_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        dp_htt_rx_nbuf_free(htt_t2h_msg);
        return;
    }
    msg_word = ((qdf_nbuf_data(htt_t2h_msg)) as *mut u32);
    msg_type = (((*(msg_word))) & ((((255 as i32)) as u32)));
    htt_event_record((*(soc)).htt_logger_handle, ((msg_type) as u8), ((msg_word) as *mut u8));
    match ((msg_type) as i128) {
        36 => '__kf_sw_1: {
            {
                dp_htt_bkp_event_alert(msg_word, soc);
                break '__kf_sw_1;
            }
        },
        3 => '__kf_sw_1: {
            {
                let mut mac_addr_deswizzle_buf: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
                let mut peer_mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                let mut peer_id: u16 = 0 as u16;
                let mut hw_peer_id: u16 = 0 as u16;
                let mut vdev_id: u8 = 0 as u8;
                let mut is_wds: u8 = 0 as u8;
                let mut dpsoc: *mut dp_soc = (*(soc)).dp_soc;
                peer_id = (((((((*(msg_word))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32))) as u16);
                hw_peer_id = (((((((*((msg_word).wrapping_offset(((2 as i32)) as isize)))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32))) as u16);
                vdev_id = (((((((*(msg_word))) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
                peer_mac_addr = htt_t2h_mac_addr_deswizzle((((msg_word).wrapping_offset(((1 as i32)) as isize)) as *mut u8), (((((((&raw mut (mac_addr_deswizzle_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
                qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"HTT_T2H_MSG_TYPE_PEER_MAP msg for peer id %d vdev id %d n\0".as_ptr()) as *const u8), ((peer_id) as i32), ((vdev_id) as i32));
                is_wds = (((!((!(!((*((*(dpsoc)).peer_id_to_obj_map).wrapping_offset((peer_id) as isize))).is_null()))))) as u8);
                dp_rx_peer_map_handler((*(soc)).dp_soc, peer_id, hw_peer_id, vdev_id, peer_mac_addr, (0 as u16), is_wds);
                break '__kf_sw_1;
            }
        },
        4 => '__kf_sw_1: {
            {
                let mut peer_id: u16 = 0 as u16;
                let mut vdev_id: u8 = 0 as u8;
                let mut mac_addr: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
                peer_id = (((((((*(msg_word))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32))) as u16);
                vdev_id = (((((((*(msg_word))) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
                dp_rx_peer_unmap_handler((*(soc)).dp_soc, peer_id, vdev_id, (((&raw mut (mac_addr))) as *mut u8), (0 as u8), (!((0 as u32))));
                break '__kf_sw_1;
            }
        },
        11 => '__kf_sw_1: {
            {
                let mut peer_id: u16 = 0 as u16;
                let mut sec_type: u32 = 0 as u32;
                let mut is_unicast: i32 = 0 as i32;
                peer_id = (((((((*(msg_word))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32))) as u16);
                sec_type = (((((*(msg_word))) & ((((32512 as i32)) as u32)))) >> (((8 as i32)) as u32));
                is_unicast = (((((((*(msg_word))) & ((((32768 as i32)) as u32)))) >> (((15 as i32)) as u32))) as i32);
                { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
                dp_rx_sec_ind_handler((*(soc)).dp_soc, peer_id, sec_type, is_unicast, msg_word, (msg_word).wrapping_offset(((2 as i32)) as isize));
                break '__kf_sw_1;
            }
        },
        29 => '__kf_sw_1: {
            {
                free_buf = dp_monitor_ppdu_stats_ind_handler(soc, msg_word, htt_t2h_msg);
                break '__kf_sw_1;
            }
        },
        8 => '__kf_sw_1: {
            {
                dp_pktlog_msg_handler(soc, msg_word);
                break '__kf_sw_1;
            }
        },
        0 => '__kf_sw_1: {
            {
                if ((htc_dec_return_htt_runtime_cnt((*(soc)).htc_soc)) >= ((0 as i32))) {
                    htc_pm_runtime_put((*(soc)).htc_soc);
                } else {
                    { let __lp = ((&raw mut ((*(soc)).stats).htt_ver_req_put_skip)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
                ((*(soc)).tgt_ver).major = (((((((*(msg_word))) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
                ((*(soc)).tgt_ver).minor = (((((((*(msg_word))) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
                qdf_trace_msg((((63 as i32)) as u32), (((7 as i32)) as u32), ((b"target uses HTT version %d.%d; host uses %d.%d\0".as_ptr()) as *const u8), ((((*(soc)).tgt_ver).major) as i32), ((((*(soc)).tgt_ver).minor) as i32), (3 as i32), (161 as i32));
                if ((((((*(soc)).tgt_ver).major) as i32)) != ((3 as i32))) {
                    qdf_trace_msg((((63 as i32)) as u32), (((3 as i32)) as u32), ((b"*** Incompatible host/target HTT versions!\0".as_ptr()) as *const u8));
                }
                if ((((((*(soc)).tgt_ver).minor) as i32)) != ((161 as i32))) {
                    qdf_trace_msg((((63 as i32)) as u32), (((7 as i32)) as u32), ((b"*** Warning: host/target HTT versions are different, though compatible!\0".as_ptr()) as *const u8));
                }
                break '__kf_sw_1;
            }
        },
        5 => '__kf_sw_1: {
            {
                let mut peer_id: u16 = 0 as u16;
                let mut tid: u8 = 0 as u8;
                let mut win_sz: u16 = 0 as u16;
                peer_id = (((((((*(msg_word))) & ((4293918720 as u32)))) >> (((20 as i32)) as u32))) as u16);
                tid = (((((((*(msg_word))) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
                win_sz = (((((((*(msg_word))) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u16);
                dp_htt_rx_addba_handler((*(soc)).dp_soc, peer_id, tid, ((((((win_sz) as i32)).wrapping_add((1 as i32)))) as u16));
                break '__kf_sw_1;
            }
        },
        49 => '__kf_sw_1: {
            {
                let mut peer_id: u16 = 0 as u16;
                let mut tid: u8 = 0 as u8;
                let mut win_sz: u16 = 0 as u16;
                peer_id = (((((((*(msg_word))) & ((4293918720 as u32)))) >> (((20 as i32)) as u32))) as u16);
                tid = (((((((*(msg_word))) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
                { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
                win_sz = (((((*(msg_word))) & ((((8191 as i32)) as u32)))) as u16);
                dp_htt_rx_addba_handler((*(soc)).dp_soc, peer_id, tid, win_sz);
                break '__kf_sw_1;
            }
        },
        48 => '__kf_sw_1: {
            {
                dp_htt_ppdu_id_fmt_handler((*(soc)).dp_soc, msg_word);
                break '__kf_sw_1;
            }
        },
        28 => '__kf_sw_1: {
            {
                dp_txrx_fw_stats_handler((*(soc)).dp_soc, htt_t2h_msg);
                break '__kf_sw_1;
            }
        },
        30 => '__kf_sw_1: {
            {
                let mut mac_addr_deswizzle_buf: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
                let mut peer_mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                let mut peer_id: u16 = 0 as u16;
                let mut hw_peer_id: u16 = 0 as u16;
                let mut vdev_id: u8 = 0 as u8;
                let mut is_wds: bool = false;
                let mut ast_hash: u16 = 0 as u16;
                let mut ast_flow_info: dp_ast_flow_override_info = { let mut __init: dp_ast_flow_override_info = core::mem::zeroed();
__init };
                peer_id = (((((((*(msg_word))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32))) as u16);
                hw_peer_id = (((((((*((msg_word).wrapping_offset(((2 as i32)) as isize)))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32))) as u16);
                vdev_id = (((((((*(msg_word))) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
                peer_mac_addr = htt_t2h_mac_addr_deswizzle((((msg_word).wrapping_offset(((1 as i32)) as isize)) as *mut u8), (((((((&raw mut (mac_addr_deswizzle_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
                is_wds = ((((((*((msg_word).wrapping_offset(((3 as i32)) as isize)))) & ((((65536 as i32)) as u32)))) >> (((16 as i32)) as u32))) != 0;
                ast_hash = (((((*((msg_word).wrapping_offset(((3 as i32)) as isize)))) & ((((65535 as i32)) as u32)))) as u16);
                (ast_flow_info).ast_valid_mask = (((((((*((msg_word).wrapping_offset(((3 as i32)) as isize)))) & ((((917504 as i32)) as u32)))) >> (((17 as i32)) as u32))) as u8);
                (*((((&raw mut (ast_flow_info).ast_idx)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = hw_peer_id;
                (*((((&raw mut (ast_flow_info).ast_flow_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((((*((msg_word).wrapping_offset(((4 as i32)) as isize)))) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
                (*((((&raw mut (ast_flow_info).ast_idx)) as *mut u16)).wrapping_offset(((1 as i32)) as isize)) = (((((*((msg_word).wrapping_offset(((4 as i32)) as isize)))) & ((((65535 as i32)) as u32)))) as u16);
                (*((((&raw mut (ast_flow_info).ast_flow_mask)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((msg_word).wrapping_offset(((4 as i32)) as isize)))) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))) as u8);
                (*((((&raw mut (ast_flow_info).ast_idx)) as *mut u16)).wrapping_offset(((2 as i32)) as isize)) = (((((*((msg_word).wrapping_offset(((5 as i32)) as isize)))) & ((((65535 as i32)) as u32)))) as u16);
                (*((((&raw mut (ast_flow_info).ast_flow_mask)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((msg_word).wrapping_offset(((4 as i32)) as isize)))) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32))) as u8);
                (*((((&raw mut (ast_flow_info).ast_idx)) as *mut u16)).wrapping_offset(((3 as i32)) as isize)) = (((((*((msg_word).wrapping_offset(((6 as i32)) as isize)))) & ((((65535 as i32)) as u32)))) as u16);
                (*((((&raw mut (ast_flow_info).ast_flow_mask)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((msg_word).wrapping_offset(((4 as i32)) as isize)))) & ((4026531840 as u32)))) >> (((28 as i32)) as u32))) as u8);
                (ast_flow_info).tid_valid_low_pri_mask = (((((((*((msg_word).wrapping_offset(((5 as i32)) as isize)))) & ((4278190080 as u32)))) >> (((24 as i32)) as u32))) as u8);
                (ast_flow_info).tid_valid_hi_pri_mask = (((((((*((msg_word).wrapping_offset(((5 as i32)) as isize)))) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
                qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"HTT_T2H_MSG_TYPE_PEER_MAP msg for peer id %d vdev id %d n\0".as_ptr()) as *const u8), ((peer_id) as i32), ((vdev_id) as i32));
                qdf_trace_msg((((63 as i32)) as u32), (((4 as i32)) as u32), ((b"ast_idx[0] %d ast_idx[1] %d ast_idx[2] %d ast_idx[3] %d n\0".as_ptr()) as *const u8), (((*((((&raw mut (ast_flow_info).ast_idx)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (ast_flow_info).ast_idx)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (ast_flow_info).ast_idx)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (ast_flow_info).ast_idx)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as i32));
                dp_rx_peer_map_handler((*(soc)).dp_soc, peer_id, hw_peer_id, vdev_id, peer_mac_addr, ast_hash, ((is_wds) as u8));
                if (!((*((*(soc)).dp_soc)).ast_offload_support)) {
                    dp_peer_ast_index_flow_queue_map_create((((*(soc)).dp_soc) as *mut core::ffi::c_void), is_wds, peer_id, peer_mac_addr, (((&raw mut (ast_flow_info))) as *mut dp_ast_flow_override_info));
                }
                break '__kf_sw_1;
            }
        },
        31 => '__kf_sw_1: {
            {
                let mut mac_addr_deswizzle_buf: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
                let mut mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                let mut peer_id: u16 = 0 as u16;
                let mut vdev_id: u8 = 0 as u8;
                let mut is_wds: u8 = 0 as u8;
                let mut free_wds_count: u32 = 0 as u32;
                peer_id = (((((((*(msg_word))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32))) as u16);
                vdev_id = (((((((*(msg_word))) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
                mac_addr = htt_t2h_mac_addr_deswizzle((((msg_word).wrapping_offset(((1 as i32)) as isize)) as *mut u8), (((((((&raw mut (mac_addr_deswizzle_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
                is_wds = (((((((*((msg_word).wrapping_offset(((2 as i32)) as isize)))) & ((((65536 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
                free_wds_count = (((*((msg_word).wrapping_offset(((4 as i32)) as isize)))) & ((((65535 as i32)) as u32)));
                qdf_trace_msg((((63 as i32)) as u32), (((4 as i32)) as u32), ((b"HTT_T2H_MSG_TYPE_PEER_UNMAP msg for peer id %d vdev id %d n\0".as_ptr()) as *const u8), ((peer_id) as i32), ((vdev_id) as i32));
                dp_rx_peer_unmap_handler((*(soc)).dp_soc, peer_id, vdev_id, mac_addr, is_wds, free_wds_count);
                break '__kf_sw_1;
            }
        },
        6 => '__kf_sw_1: {
            {
                let mut peer_id: u16 = 0 as u16;
                let mut tid: u8 = 0 as u8;
                let mut win_sz: u8 = 0 as u8;
                let mut status: u32 = 0 as u32;
                peer_id = (((((((*(msg_word))) & ((4293918720 as u32)))) >> (((20 as i32)) as u32))) as u16);
                tid = (((((((*(msg_word))) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
                win_sz = (((((((*(msg_word))) & ((((64512 as i32)) as u32)))) >> (((10 as i32)) as u32))) as u8);
                status = dp_rx_delba_ind_handler((((*(soc)).dp_soc) as *mut core::ffi::c_void), peer_id, tid, ((win_sz) as u16));
                qdf_trace_msg((((63 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: DELBA PeerID %d BAW %d TID %d stat %d\0".as_ptr()) as *const u8), ((b"dp_htt_t2h_msg_handler\0".as_ptr()) as *const u8), ((peer_id) as i32), ((win_sz) as i32), ((tid) as i32), status);
                break '__kf_sw_1;
            }
        },
        50 => '__kf_sw_1: {
            {
                let mut peer_id: u16 = 0 as u16;
                let mut tid: u8 = 0 as u8;
                let mut win_sz: u16 = 0 as u16;
                let mut status: u32 = 0 as u32;
                peer_id = (((((((*(msg_word))) & ((4293918720 as u32)))) >> (((20 as i32)) as u32))) as u16);
                tid = (((((((*(msg_word))) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
                { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
                win_sz = (((((*(msg_word))) & ((((8191 as i32)) as u32)))) as u16);
                status = dp_rx_delba_ind_handler((((*(soc)).dp_soc) as *mut core::ffi::c_void), peer_id, tid, win_sz);
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DELBA PeerID %d BAW %d TID %d stat %d\0".as_ptr()) as *const u8), ((b"dp_htt_t2h_msg_handler\0".as_ptr()) as *const u8), ((peer_id) as i32), ((win_sz) as i32), ((tid) as i32), status);
                break '__kf_sw_1;
            }
        },
        39 => '__kf_sw_1: {
            {
                let mut num_entries: u16 = 0 as u16;
                let mut cmem_ba_lo: u32 = 0 as u32;
                let mut cmem_ba_hi: u32 = 0 as u32;
                num_entries = (((((((*(msg_word))) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u16);
                cmem_ba_lo = (*((msg_word).wrapping_offset(((1 as i32)) as isize)));
                cmem_ba_hi = (*((msg_word).wrapping_offset(((2 as i32)) as isize)));
                qdf_trace_msg((((63 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: CMEM FSE num_entries %u CMEM BA LO %x HI %x\0".as_ptr()) as *const u8), ((b"dp_htt_t2h_msg_handler\0".as_ptr()) as *const u8), ((num_entries) as i32), cmem_ba_lo, cmem_ba_hi);
                dp_rx_fst_update_cmem_params((*(soc)).dp_soc, num_entries, cmem_ba_lo, cmem_ba_hi);
                break '__kf_sw_1;
            }
        },
        37 => '__kf_sw_1: {
            {
                dp_offload_ind_handler(soc, msg_word);
                break '__kf_sw_1;
            }
        },
        43 => '__kf_sw_1: {
            {
                let mut mac_addr_deswizzle_buf: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
                let mut peer_mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                let mut peer_id: u16 = 0 as u16;
                let mut hw_peer_id: u16 = 0 as u16;
                let mut vdev_id: u8 = 0 as u8;
                let mut is_wds: u8 = 0 as u8;
                let mut ast_hash: u16 = (0 as u16);
                peer_id = (((((((*(msg_word))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32))) as u16);
                vdev_id = (((((((*(msg_word))) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
                peer_mac_addr = htt_t2h_mac_addr_deswizzle((((msg_word).wrapping_offset(((1 as i32)) as isize)) as *mut u8), (((((((&raw mut (mac_addr_deswizzle_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
                hw_peer_id = (((((*((msg_word).wrapping_offset(((3 as i32)) as isize)))) & ((((65535 as i32)) as u32)))) as u16);
                ast_hash = (((((((*((msg_word).wrapping_offset(((3 as i32)) as isize)))) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u16);
                is_wds = (((((((*((msg_word).wrapping_offset(((4 as i32)) as isize)))) & ((((65536 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
                qdf_trace_msg((((128 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: HTT_T2H_MSG_TYPE_PEER_MAP_V3 msg for peer id %d vdev id %d n\0".as_ptr()) as *const u8), ((b"dp_htt_t2h_msg_handler\0".as_ptr()) as *const u8), ((peer_id) as i32), ((vdev_id) as i32));
                dp_rx_peer_map_handler((*(soc)).dp_soc, peer_id, hw_peer_id, vdev_id, peer_mac_addr, ast_hash, is_wds);
                break '__kf_sw_1;
            }
        },
        55 => '__kf_sw_1: {
            {
                dp_htt_t2h_primary_link_migration(soc, msg_word);
                break '__kf_sw_1;
            }
        },
        41 => '__kf_sw_1: {
            {
                dp_htt_mlo_peer_map_handler(soc, msg_word);
                break '__kf_sw_1;
            }
        },
        42 => '__kf_sw_1: {
            {
                dp_htt_mlo_peer_unmap_handler(soc, msg_word);
                break '__kf_sw_1;
            }
        },
        40 => '__kf_sw_1: {
            {
                dp_rx_mlo_timestamp_ind_handler((*(soc)).dp_soc, msg_word);
                break '__kf_sw_1;
            }
        },
        44 => '__kf_sw_1: {
            {
                dp_vdev_txrx_hw_stats_handler(soc, msg_word);
                break '__kf_sw_1;
            }
        },
        45 => '__kf_sw_1: {
            {
                dp_sawf_def_queues_update_map_report_conf(soc, msg_word, htt_t2h_msg);
                break '__kf_sw_1;
            }
        },
        46 => '__kf_sw_1: {
            {
                dp_sawf_msduq_map(soc, msg_word, htt_t2h_msg);
                break '__kf_sw_1;
            }
        },
        56 => '__kf_sw_1: {
            {
                dp_sawf_dynamic_ast_update(soc, msg_word, htt_t2h_msg);
                break '__kf_sw_1;
            }
        },
        47 => '__kf_sw_1: {
            {
                dp_sawf_mpdu_stats_handler(soc, htt_t2h_msg);
                break '__kf_sw_1;
            }
        },
        51 => '__kf_sw_1: {
            {
                dp_ipa_rx_cce_super_rule_setup_done_handler(soc, msg_word);
                break '__kf_sw_1;
            }
        },
        59 => '__kf_sw_1: {
            {
                dp_ipa_tx_super_rule_setup_done_handler(soc, msg_word);
                break '__kf_sw_1;
            }
        },
        57 => '__kf_sw_1: {
            {
                dp_htt_peer_ext_evt(soc, msg_word);
                break '__kf_sw_1;
            }
        },
        58 => '__kf_sw_1: {
            {
                dp_htt_tx_latency_stats_handler(soc, htt_t2h_msg);
                break '__kf_sw_1;
            }
        },
        60 => '__kf_sw_1: {
            {
                dp_sawf_msduq_recfg_ind(soc, msg_word);
                break '__kf_sw_1;
            }
        },
        63 => '__kf_sw_1: {
            {
                dp_haps_indication((*(soc)).dp_soc, msg_word);
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    if free_buf {
        dp_htt_rx_nbuf_free(htt_t2h_msg);
    }
}

// source line 4902
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_htt_h2t_full(mut context: *mut core::ffi::c_void, mut pkt: *mut _HTC_PACKET) -> u32 {
    return (0 as u32);
}

// source line 4908
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_htt_hif_t2h_hp_callback(mut context: *mut core::ffi::c_void, mut nbuf: *mut sk_buff, mut pipe_id: u8) -> u32 {
    let mut rc: u32 = (0 as u32);
    let mut htc_pkt: _HTC_PACKET = core::mem::zeroed::<_HTC_PACKET>();
    {
        if core::hint::unlikely((!(((((pipe_id) as i32)) == ((5 as i32)))))) {
            { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"pipe_id == 5\0".as_ptr()) as *mut u8), ((b"dp_htt_hif_t2h_hp_callback\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (4913 as i32)) };
            dump_stack();
            {
                {
                }
            }
        }
    }
    qdf_mem_zero((((((&raw mut (htc_pkt))) as *mut _HTC_PACKET)) as *mut core::ffi::c_void), (((112u64)) as u32));
    (htc_pkt).Status = (0 as u32);
    (htc_pkt).pPktContext = ((nbuf) as *mut core::ffi::c_void);
    dp_htt_t2h_msg_handler(context, (((&raw mut (htc_pkt))) as *mut _HTC_PACKET));
    return rc;
}

// source line 4929
unsafe extern "C" fn htt_htc_soc_attach(mut soc: *mut htt_soc) -> u32 {
    let mut connect: htc_service_connect_req = core::mem::zeroed::<htc_service_connect_req>();
    let mut response: htc_service_connect_resp = core::mem::zeroed::<htc_service_connect_resp>();
    let mut status: u32 = 0 as u32;
    let mut dpsoc: *mut dp_soc = (*(soc)).dp_soc;
    qdf_mem_zero((((((&raw mut (connect))) as *mut htc_service_connect_req)) as *mut core::ffi::c_void), (((136u64)) as u32));
    qdf_mem_zero((((((&raw mut (response))) as *mut htc_service_connect_resp)) as *mut core::ffi::c_void), (((24u64)) as u32));
    (connect).pMetaData = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (connect).MetaDataLength = (0 as u8);
    ((connect).EpCallbacks).pContext = ((soc) as *mut core::ffi::c_void);
    ((connect).EpCallbacks).EpTxComplete = Some(dp_htt_h2t_send_complete);
    ((connect).EpCallbacks).EpTxCompleteMultiple = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut _HTC_PACKET_QUEUE)>::None);
    ((connect).EpCallbacks).EpRecv = Some(dp_htt_t2h_msg_handler);
    ((connect).EpCallbacks).EpRecvRefill = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, i32)>::None);
    ((connect).EpCallbacks).RecvRefillWaterMark = (1 as i32);
    ((connect).EpCallbacks).EpSendFull = Some(dp_htt_h2t_full);
    (connect).MaxSendQueueDepth = (64 as i32);
    { let __lp = ((&raw mut (connect).ConnectionFlags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u16))); *__lp = __nv; __nv };
    (connect).service_id = (((768 as i32)) as u16);
    status = htc_connect_service((*(soc)).htc_soc, (((&raw mut (connect))) as *mut htc_service_connect_req), (((&raw mut (response))) as *mut htc_service_connect_resp));
    if ((status) != ((0 as u32))) {
        return status;
    }
    (*(soc)).htc_endpoint = (response).Endpoint;
    hif_save_htc_htt_config_endpoint((*(dpsoc)).hif_handle, (*(soc)).htc_endpoint);
    htt_interface_logging_init((((&raw mut (*(soc)).htt_logger_handle)) as *mut *mut htt_logger), (*(soc)).ctrl_psoc);
    dp_hif_update_pipe_callback((*(soc)).dp_soc, ((soc) as *mut core::ffi::c_void), Some(dp_htt_hif_t2h_hp_callback), (((5 as i32)) as u8));
    return (0 as u32);
}

// source line 4982
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htt_soc_initialize(mut htt_soc: *mut htt_soc, mut ctrl_psoc: *mut cdp_ctrl_objmgr_psoc, mut htc_soc: *mut opaque_htc_handle, mut hal_soc_hdl: *mut hal_soc_handle, mut osdev: *mut __qdf_device) -> *mut core::ffi::c_void {
    let mut soc: *mut htt_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut htt_soc);
    '__lbl_fail2: {
        soc = htt_soc;
        (*(soc)).osdev = osdev;
        (*(soc)).ctrl_psoc = ctrl_psoc;
        (*(soc)).htc_soc = htc_soc;
        (*(soc)).hal_soc = hal_soc_hdl;
        if (htt_htc_soc_attach(soc)) != 0 {
            break '__lbl_fail2;
        }
        return ((soc) as *mut core::ffi::c_void);
    } // label: fail2
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 5003
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htt_soc_htc_dealloc(mut htt_handle: *mut htt_soc) {
    htt_interface_logging_deinit((*(htt_handle)).htt_logger_handle);
    htt_htc_misc_pkt_pool_free(htt_handle);
    htt_htc_pkt_pool_free(htt_handle);
}

// source line 5010
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htt_soc_htc_prealloc(mut soc: *mut htt_soc) -> u32 {
    let mut i: i32 = 0 as i32;
    (*(soc)).htt_htc_pkt_freelist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_htt_htc_pkt_union);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((64 as i32)))) { break '__kf_loop_1; }
            let mut pkt: *mut dp_htt_htc_pkt_union = ((__qdf_mem_malloc((128u64), ((b"htt_soc_htc_prealloc\0".as_ptr()) as *const u8), (((5018 as i32)) as u32))) as *mut dp_htt_htc_pkt_union);
            if (!(!(pkt).is_null())) {
                return (((2 as i32)) as u32);
            }
            htt_htc_pkt_free(soc, (((&raw mut ((*(pkt)).u).pkt)) as *mut dp_htt_htc_pkt));
        }
    }
    return (0 as u32);
}

// source line 5027
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htt_soc_detach(mut htt_hdl: *mut htt_soc) {
    let mut i: i32 = 0 as i32;
    let mut htt_handle: *mut htt_soc = htt_hdl;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((1 as i32)))) { break '__kf_loop_1; }
            __qdf_mem_free(((((*((((&raw mut (*(htt_handle)).pdevid_tt)) as *mut dp_htt_timestamp)).wrapping_offset((i) as isize))).umac_path) as *mut core::ffi::c_void));
            __qdf_mem_free(((((*((((&raw mut (*(htt_handle)).pdevid_tt)) as *mut dp_htt_timestamp)).wrapping_offset((i) as isize))).lmac_path) as *mut core::ffi::c_void));
        }
    }
    qdf_spinlock_destroy((((&raw mut (*(htt_handle)).htt_tx_mutex)) as *mut qdf_spinlock));
    __qdf_mem_free(((htt_handle) as *mut core::ffi::c_void));
}

// source line 5056
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_h2t_ext_stats_msg_send(mut pdev: *mut dp_pdev, mut stats_type_upload_mask: u32, mut config_param_0: u32, mut config_param_1: u32, mut config_param_2: u32, mut config_param_3: u32, mut cookie_val: i32, mut cookie_msb: i32, mut mac_id: u8) -> u32 {
    let mut soc: *mut htt_soc = (*((*(pdev)).soc)).htt_handle;
    let mut pkt: *mut dp_htt_htc_pkt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_htt_htc_pkt);
    let mut msg: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msg_word: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut pdev_mask: u8 = (0 as u8);
    let mut htt_logger_bufp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut mac_for_pdev: i32 = 0 as i32;
    let mut target_pdev_id: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    msg = dp_htt_htc_msg_alloc((*(soc)).osdev, (40 as u64), (((8 as u64)) as i32), (4 as i32), (1 as i32));
    if (!(!(msg).is_null())) {
        return (((2 as i32)) as u32);
    }
    mac_for_pdev = dp_get_mac_id_for_pdev(((mac_id) as u32), (((*(pdev)).pdev_id) as u32));
    target_pdev_id = dp_get_target_pdev_id_for_host_pdev_id((*(pdev)).soc, ((mac_for_pdev) as u32));
    pdev_mask = (((((1 as i32)) << ((target_pdev_id) as u32))) as u8);
    if ((qdf_nbuf_put_tail(msg, (((32 as i32)) as u64))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"Failed to expand head for HTT_EXT_STATS\0".as_ptr()) as *const u8));
        qdf_nbuf_free(msg);
        return (((16 as i32)) as u32);
    }
    msg_word = ((qdf_nbuf_data(msg)) as *mut u32);
    qdf_nbuf_push_head(msg, (0 as u64));
    htt_logger_bufp = ((msg_word) as *mut u8);
    (*(msg_word)) = (0 as u32);
    {
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
    }
    {
        if (!((!((((((pdev_mask) as i32)) & ((!((255 as i32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5111 as i32), ((b"!((pdev_mask) & ~((HTT_H2T_EXT_STATS_REQ_PDEV_MASK_M) >> (HTT_H2T_EXT_STATS_REQ_PDEV_MASK_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((pdev_mask) as i32)) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    }
    {
        if (!((!((((stats_type_upload_mask) & ((((!((255 as i32)))) as u32)))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5112 as i32), ((b"!((stats_type_upload_mask) & ~((HTT_H2T_EXT_STATS_REQ_STATS_TYPE_M) >> (HTT_H2T_EXT_STATS_REQ_STATS_TYPE_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((stats_type_upload_mask) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    (*(msg_word)) = (0 as u32);
    {
        if (!((!((((config_param_0) & ((!((4294967295 as u32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5117 as i32), ((b"!((config_param_0) & ~((HTT_H2T_EXT_STATS_REQ_CONFIG_PARAM_M) >> (HTT_H2T_EXT_STATS_REQ_CONFIG_PARAM_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (config_param_0)); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    (*(msg_word)) = (0 as u32);
    {
        if (!((!((((config_param_1) & ((!((4294967295 as u32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5122 as i32), ((b"!((config_param_1) & ~((HTT_H2T_EXT_STATS_REQ_CONFIG_PARAM_M) >> (HTT_H2T_EXT_STATS_REQ_CONFIG_PARAM_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (config_param_1)); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    (*(msg_word)) = (0 as u32);
    {
        if (!((!((((config_param_2) & ((!((4294967295 as u32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5127 as i32), ((b"!((config_param_2) & ~((HTT_H2T_EXT_STATS_REQ_CONFIG_PARAM_M) >> (HTT_H2T_EXT_STATS_REQ_CONFIG_PARAM_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (config_param_2)); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    (*(msg_word)) = (0 as u32);
    {
        if (!((!((((config_param_3) & ((!((4294967295 as u32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5132 as i32), ((b"!((config_param_3) & ~((HTT_H2T_EXT_STATS_REQ_CONFIG_PARAM_M) >> (HTT_H2T_EXT_STATS_REQ_CONFIG_PARAM_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (config_param_3)); *__lp = __nv; __nv };
    }
    {
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    (*(msg_word)) = (0 as u32);
    {
        if (!((!((((((cookie_val) as u32)) & ((!((4294967295 as u32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5142 as i32), ((b"!((cookie_val) & ~((HTT_H2T_EXT_STATS_REQ_CONFIG_PARAM_M) >> (HTT_H2T_EXT_STATS_REQ_CONFIG_PARAM_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((cookie_val) as u32))); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    (*(msg_word)) = (0 as u32);
    cookie_msb = ((cookie_msb) | ((((*(pdev)).pdev_id) as i32)));
    {
        if (!((!((((((cookie_msb) as u32)) & ((!((4294967295 as u32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5151 as i32), ((b"!((cookie_msb) & ~((HTT_H2T_EXT_STATS_REQ_CONFIG_PARAM_M) >> (HTT_H2T_EXT_STATS_REQ_CONFIG_PARAM_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((cookie_msb) as u32))); *__lp = __nv; __nv };
    }
    pkt = htt_htc_pkt_alloc(soc);
    if (!(!(pkt).is_null())) {
        qdf_nbuf_free(msg);
        return (((2 as i32)) as u32);
    }
    (*(pkt)).soc_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    {
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pPktContext = ((dp_htt_h2t_send_complete_free_netbuf as *const ()) as *mut core::ffi::c_void);
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pBuffer = qdf_nbuf_data(msg);
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).ActualLength = ((qdf_nbuf_len(msg)) as u32);
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).Endpoint = (*(soc)).htc_endpoint;
        (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).Tag = (((13 as i32)) as u16);
        (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).Flags = (0 as u32);
        (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).SendFlags = (0 as u8);
    }
    {
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pNetBufContext = ((msg) as *mut core::ffi::c_void);
    }
    status = DP_HTT_SEND_HTC_PKT(soc, pkt, (((16 as i32)) as u8), htt_logger_bufp);
    if ((status) != ((0 as u32))) {
        qdf_nbuf_free(msg);
        htt_htc_pkt_free(soc, pkt);
    }
    return status;
}

// source line 5291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_h2t_hw_vdev_stats_config_send(mut dpsoc: *mut dp_soc, mut pdev_id: u8, mut enable: bool, mut reset: bool, mut reset_bitmask: u64) -> u32 {
    return (0 as u32);
}

// source line 5315
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_h2t_3tuple_config_send(mut pdev: *mut dp_pdev, mut tuple_mask: u32, mut mac_id: u8) -> u32 {
    let mut soc: *mut htt_soc = (*((*(pdev)).soc)).htt_handle;
    let mut pkt: *mut dp_htt_htc_pkt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_htt_htc_pkt);
    let mut msg: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msg_word: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut htt_logger_bufp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut mac_for_pdev: i32 = 0 as i32;
    let mut target_pdev_id: i32 = 0 as i32;
    msg = dp_htt_htc_msg_alloc((*(soc)).osdev, (16 as u64), (((8 as u64)) as i32), (4 as i32), (1 as i32));
    if (!(!(msg).is_null())) {
        return (((2 as i32)) as u32);
    }
    mac_for_pdev = dp_get_mac_id_for_pdev(((mac_id) as u32), (((*(pdev)).pdev_id) as u32));
    target_pdev_id = dp_get_target_pdev_id_for_host_pdev_id((*(pdev)).soc, ((mac_for_pdev) as u32));
    if (!(!(qdf_nbuf_put_tail(msg, (((8 as i32)) as u64))).is_null())) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"Failed to expand head for HTT_3TUPLE_CONFIG\0".as_ptr()) as *const u8));
        qdf_nbuf_free(msg);
        return (((16 as i32)) as u32);
    }
    qdf_trace_msg((((128 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %pK: config_param_sent 0x%x for target_pdev %d\n -------------\0".as_ptr()) as *const u8), ((b"dp_h2t_3tuple_config_send\0".as_ptr()) as *const u8), (*(pdev)).soc, tuple_mask, target_pdev_id);
    msg_word = ((qdf_nbuf_data(msg)) as *mut u32);
    qdf_nbuf_push_head(msg, (0 as u64));
    htt_logger_bufp = ((msg_word) as *mut u8);
    (*(msg_word)) = (0 as u32);
    {
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((22 as i32)) as u32))); *__lp = __nv; __nv };
    }
    {
        if (!((!((((target_pdev_id) & ((!((255 as i32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5360 as i32), ((b"!((target_pdev_id) & ~((HTT_H2T_3_TUPLE_HASH_PDEV_ID_M) >> (HTT_H2T_3_TUPLE_HASH_PDEV_ID_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((((target_pdev_id) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    (*(msg_word)) = (0 as u32);
    {
        if (!((!((((tuple_mask) & ((((!((1 as i32)))) as u32)))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5364 as i32), ((b"!((tuple_mask) & ~((HTT_H2T_FLOW_ID_TOEPLITZ_FIELD_CONFIG_M) >> (HTT_H2T_FLOW_ID_TOEPLITZ_FIELD_CONFIG_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (tuple_mask)); *__lp = __nv; __nv };
    }
    {
        if (!((!((((tuple_mask) & ((((!((1 as i32)))) as u32)))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5365 as i32), ((b"!((tuple_mask) & ~((HTT_H2T_TOEPLITZ_2_OR_4_FIELD_CONFIG_M) >> (HTT_H2T_TOEPLITZ_2_OR_4_FIELD_CONFIG_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((tuple_mask) << (((1 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    pkt = htt_htc_pkt_alloc(soc);
    if (!(!(pkt).is_null())) {
        qdf_nbuf_free(msg);
        return (((2 as i32)) as u32);
    }
    (*(pkt)).soc_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    {
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pPktContext = ((dp_htt_h2t_send_complete_free_netbuf as *const ()) as *mut core::ffi::c_void);
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pBuffer = qdf_nbuf_data(msg);
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).ActualLength = ((qdf_nbuf_len(msg)) as u32);
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).Endpoint = (*(soc)).htc_endpoint;
        (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).Tag = (((13 as i32)) as u16);
        (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).Flags = (0 as u32);
        (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).SendFlags = (0 as u8);
    }
    {
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pNetBufContext = ((msg) as *mut core::ffi::c_void);
    }
    DP_HTT_SEND_HTC_PKT(soc, pkt, (((22 as i32)) as u8), htt_logger_bufp);
    return (0 as u32);
}

// source line 5395
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_h2t_cfg_stats_msg_send(mut pdev: *mut dp_pdev, mut stats_type_upload_mask: u32, mut mac_id: u8) -> u32 {
    let mut soc: *mut htt_soc = (*((*(pdev)).soc)).htt_handle;
    let mut pkt: *mut dp_htt_htc_pkt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_htt_htc_pkt);
    let mut msg: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msg_word: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut pdev_mask: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    msg = dp_htt_htc_msg_alloc((*(soc)).osdev, (12 as u64), (((8 as u64)) as i32), (4 as i32), (1 as i32));
    if (!(!(msg).is_null())) {
        qdf_trace_msg((((128 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Fail to allocate HTT_H2T_PPDU_STATS_CFG_MSG_SZ msg buffer\0".as_ptr()) as *const u8), ((b"dp_h2t_cfg_stats_msg_send\0".as_ptr()) as *const u8), (*(pdev)).soc);
        return (((2 as i32)) as u32);
    }
    pdev_mask = (((((1 as i32)) << ((dp_get_target_pdev_id_for_host_pdev_id((*(pdev)).soc, ((mac_id) as u32))) as u32))) as u8);
    if ((qdf_nbuf_put_tail(msg, (((4 as i32)) as u64))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        qdf_trace_msg((((128 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Failed to expand head for HTT_CFG_STATS\0".as_ptr()) as *const u8), ((b"dp_h2t_cfg_stats_msg_send\0".as_ptr()) as *const u8), (*(pdev)).soc);
        qdf_nbuf_free(msg);
        return (((16 as i32)) as u32);
    }
    msg_word = ((qdf_nbuf_data(msg)) as *mut u32);
    qdf_nbuf_push_head(msg, (0 as u64));
    (*(msg_word)) = (0 as u32);
    {
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((17 as i32)) as u32))); *__lp = __nv; __nv };
    }
    {
        if (!((!((((((pdev_mask) as i32)) & ((!((255 as i32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5444 as i32), ((b"!((pdev_mask) & ~((HTT_H2T_PPDU_STATS_CFG_PDEV_MASK_M) >> (HTT_H2T_PPDU_STATS_CFG_PDEV_MASK_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((pdev_mask) as i32)) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    }
    {
        if (!((!((((stats_type_upload_mask) & ((!((65535 as u32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5446 as i32), ((b"!((stats_type_upload_mask) & ~((HTT_H2T_PPDU_STATS_CFG_TLV_BITMASK_M) >> (HTT_H2T_PPDU_STATS_CFG_TLV_BITMASK_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((stats_type_upload_mask) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    pkt = htt_htc_pkt_alloc(soc);
    if (!(!(pkt).is_null())) {
        qdf_trace_msg((((128 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Fail to allocate dp_htt_htc_pkt buffer\0".as_ptr()) as *const u8), ((b"dp_h2t_cfg_stats_msg_send\0".as_ptr()) as *const u8), (*(pdev)).soc);
        qdf_nbuf_free(msg);
        return (((2 as i32)) as u32);
    }
    (*(pkt)).soc_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    {
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pPktContext = ((dp_htt_h2t_send_complete_free_netbuf as *const ()) as *mut core::ffi::c_void);
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pBuffer = qdf_nbuf_data(msg);
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).ActualLength = ((qdf_nbuf_len(msg)) as u32);
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).Endpoint = (*(soc)).htc_endpoint;
        (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).Tag = (((13 as i32)) as u16);
        (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).Flags = (0 as u32);
        (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).SendFlags = (0 as u8);
    }
    {
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pNetBufContext = ((msg) as *mut core::ffi::c_void);
    }
    status = DP_HTT_SEND_HTC_PKT(soc, pkt, (((17 as i32)) as u8), ((msg_word) as *mut u8));
    if ((status) != ((0 as u32))) {
        qdf_nbuf_free(msg);
        htt_htc_pkt_free(soc, pkt);
    }
    return status;
}

// source line 5481
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_peer_update_inactive_time(mut pdev: *mut dp_pdev, mut tag_type: u32, mut tag_buf: *mut u32) {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    match ((tag_type) as i128) {
        61 => '__kf_sw_1: {
            {
                let mut dp_stats_buf: *mut htt_stats_peer_details_tlv = ((tag_buf) as *mut htt_stats_peer_details_tlv);
                (*(pdev)).fw_stats_peer_id = (((*(dp_stats_buf)).sw_peer_id) as u16);
            }
            break '__kf_sw_1;
        },
        60 => '__kf_sw_1: {
            {
                let mut dp_stats_buf: *mut htt_stats_peer_stats_cmn_tlv = ((tag_buf) as *mut htt_stats_peer_stats_cmn_tlv);
                peer = dp_peer_get_ref_by_id((*(pdev)).soc, (*(pdev)).fw_stats_peer_id, (((13 as i32)) as u32));
                if ((!(peer).is_null()) && ((!((dp_peer::__bf_get_bss_peer(((peer) as *const dp_peer))) != 0)))) {
                    (((*(peer)).stats).tx).inactive_time = (*(dp_stats_buf)).inactive_time;
                    qdf_event_set((((&raw mut (*(pdev)).fw_peer_stats_event)) as *mut qdf_evt));
                }
                if !(peer).is_null() {
                    dp_peer_unref_delete(peer, (((13 as i32)) as u32));
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid tag_type: %u\0".as_ptr()) as *const u8), ((b"dp_peer_update_inactive_time\0".as_ptr()) as *const u8), tag_type);
        },
    }
}

// source line 5517
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_htt_rx_flow_fst_setup(mut pdev: *mut dp_pdev, mut fse_setup_info: *mut dp_htt_rx_flow_fst_setup) -> u32 {
    let mut soc: *mut htt_soc = (*((*(pdev)).soc)).htt_handle;
    let mut pkt: *mut dp_htt_htc_pkt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_htt_htc_pkt);
    let mut msg: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msg_word: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut fse_setup: *mut htt_h2t_msg_rx_fse_setup_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut htt_h2t_msg_rx_fse_setup_t);
    let mut htt_logger_bufp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut key: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut status: u32 = 0 as u32;
    msg = dp_htt_htc_msg_alloc((*(soc)).osdev, (64 as u64), (((8 as u64)) as i32), (4 as i32), (1 as i32));
    if (!(!(msg).is_null())) {
        return (((2 as i32)) as u32);
    }
    if (!(!(qdf_nbuf_put_tail(msg, (56u64))).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to expand head for HTT RX_FSE_SETUP msg\0".as_ptr()) as *const u8), ((b"dp_htt_rx_flow_fst_setup\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    msg_word = ((qdf_nbuf_data(msg)) as *mut u32);
    memset(((msg_word) as *mut core::ffi::c_void), (0 as i32), (56u64));
    qdf_nbuf_push_head(msg, (0 as u64));
    htt_logger_bufp = ((msg_word) as *mut u8);
    (*(msg_word)) = (0 as u32);
    {
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((18 as i32)) as u32))); *__lp = __nv; __nv };
    }
    fse_setup = ((msg_word) as *mut htt_h2t_msg_rx_fse_setup_t);
    {
        if (!((!(((((((*(fse_setup_info)).pdev_id) as i32)) & ((!((255 as i32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5563 as i32), ((b"!((fse_setup_info->pdev_id) & ~((HTT_RX_FSE_SETUP_PDEV_ID_M) >> (HTT_RX_FSE_SETUP_PDEV_ID_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(fse_setup_info)).pdev_id) as i32)) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    {
        if (!((!(((((*(fse_setup_info)).max_entries) & ((((!((1048575 as i32)))) as u32)))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5566 as i32), ((b"!((fse_setup_info->max_entries) & ~((HTT_RX_FSE_SETUP_NUM_REC_M) >> (HTT_RX_FSE_SETUP_NUM_REC_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(fse_setup_info)).max_entries)); *__lp = __nv; __nv };
    }
    {
        if (!((!(((((*(fse_setup_info)).max_search) & ((((!((255 as i32)))) as u32)))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5567 as i32), ((b"!((fse_setup_info->max_search) & ~((HTT_RX_FSE_SETUP_MAX_SEARCH_M) >> (HTT_RX_FSE_SETUP_MAX_SEARCH_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(fse_setup_info)).max_search) << (((20 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        if (!((!(((((*(fse_setup_info)).ip_da_sa_prefix) & ((((!((3 as i32)))) as u32)))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5569 as i32), ((b"!((fse_setup_info->ip_da_sa_prefix) & ~((HTT_RX_FSE_SETUP_IP_DA_SA_PREFIX_M) >> (HTT_RX_FSE_SETUP_IP_DA_SA_PREFIX_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(fse_setup_info)).ip_da_sa_prefix) << (((28 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    {
        if (!((!(((((*(fse_setup_info)).base_addr_lo) & ((!((4294967295 as u32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5573 as i32), ((b"!((fse_setup_info->base_addr_lo) & ~((HTT_RX_FSE_SETUP_BASE_ADDR_LO_M) >> (HTT_RX_FSE_SETUP_BASE_ADDR_LO_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(fse_setup_info)).base_addr_lo)); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    {
        if (!((!(((((*(fse_setup_info)).base_addr_hi) & ((!((4294967295 as u32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5576 as i32), ((b"!((fse_setup_info->base_addr_hi) & ~((HTT_RX_FSE_SETUP_BASE_ADDR_HI_M) >> (HTT_RX_FSE_SETUP_BASE_ADDR_HI_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(fse_setup_info)).base_addr_hi)); *__lp = __nv; __nv };
    }
    key = (((*(fse_setup_info)).hash_key) as *mut u32);
    core::ptr::write_unaligned(((&raw mut (*(fse_setup)).toeplitz31_0)) as *mut u32, (*({ let __old = key; let __nv = (__old).wrapping_offset(1); key = __nv; __old })));
    core::ptr::write_unaligned(((&raw mut (*(fse_setup)).toeplitz63_32)) as *mut u32, (*({ let __old = key; let __nv = (__old).wrapping_offset(1); key = __nv; __old })));
    core::ptr::write_unaligned(((&raw mut (*(fse_setup)).toeplitz95_64)) as *mut u32, (*({ let __old = key; let __nv = (__old).wrapping_offset(1); key = __nv; __old })));
    core::ptr::write_unaligned(((&raw mut (*(fse_setup)).toeplitz127_96)) as *mut u32, (*({ let __old = key; let __nv = (__old).wrapping_offset(1); key = __nv; __old })));
    core::ptr::write_unaligned(((&raw mut (*(fse_setup)).toeplitz159_128)) as *mut u32, (*({ let __old = key; let __nv = (__old).wrapping_offset(1); key = __nv; __old })));
    core::ptr::write_unaligned(((&raw mut (*(fse_setup)).toeplitz191_160)) as *mut u32, (*({ let __old = key; let __nv = (__old).wrapping_offset(1); key = __nv; __old })));
    core::ptr::write_unaligned(((&raw mut (*(fse_setup)).toeplitz223_192)) as *mut u32, (*({ let __old = key; let __nv = (__old).wrapping_offset(1); key = __nv; __old })));
    core::ptr::write_unaligned(((&raw mut (*(fse_setup)).toeplitz255_224)) as *mut u32, (*({ let __old = key; let __nv = (__old).wrapping_offset(1); key = __nv; __old })));
    core::ptr::write_unaligned(((&raw mut (*(fse_setup)).toeplitz287_256)) as *mut u32, (*({ let __old = key; let __nv = (__old).wrapping_offset(1); key = __nv; __old })));
    htt_h2t_msg_rx_fse_setup_t::__bf_set_toeplitz314_288(((fse_setup) as *mut htt_h2t_msg_rx_fse_setup_t), (*(key)));
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    {
        if (!((!((((core::ptr::read_unaligned(((&raw mut (*(fse_setup)).toeplitz31_0)) as *const u32)) & ((!((4294967295 as u32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5591 as i32), ((b"!((fse_setup->toeplitz31_0) & ~((HTT_RX_FSE_SETUP_HASH_VALUE_M) >> (HTT_RX_FSE_SETUP_HASH_VALUE_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (core::ptr::read_unaligned(((&raw mut (*(fse_setup)).toeplitz31_0)) as *const u32))); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    {
        if (!((!((((core::ptr::read_unaligned(((&raw mut (*(fse_setup)).toeplitz63_32)) as *const u32)) & ((!((4294967295 as u32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5593 as i32), ((b"!((fse_setup->toeplitz63_32) & ~((HTT_RX_FSE_SETUP_HASH_VALUE_M) >> (HTT_RX_FSE_SETUP_HASH_VALUE_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (core::ptr::read_unaligned(((&raw mut (*(fse_setup)).toeplitz63_32)) as *const u32))); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    {
        if (!((!((((core::ptr::read_unaligned(((&raw mut (*(fse_setup)).toeplitz95_64)) as *const u32)) & ((!((4294967295 as u32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5595 as i32), ((b"!((fse_setup->toeplitz95_64) & ~((HTT_RX_FSE_SETUP_HASH_VALUE_M) >> (HTT_RX_FSE_SETUP_HASH_VALUE_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (core::ptr::read_unaligned(((&raw mut (*(fse_setup)).toeplitz95_64)) as *const u32))); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    {
        if (!((!((((core::ptr::read_unaligned(((&raw mut (*(fse_setup)).toeplitz127_96)) as *const u32)) & ((!((4294967295 as u32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5597 as i32), ((b"!((fse_setup->toeplitz127_96) & ~((HTT_RX_FSE_SETUP_HASH_VALUE_M) >> (HTT_RX_FSE_SETUP_HASH_VALUE_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (core::ptr::read_unaligned(((&raw mut (*(fse_setup)).toeplitz127_96)) as *const u32))); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    {
        if (!((!((((core::ptr::read_unaligned(((&raw mut (*(fse_setup)).toeplitz159_128)) as *const u32)) & ((!((4294967295 as u32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5599 as i32), ((b"!((fse_setup->toeplitz159_128) & ~((HTT_RX_FSE_SETUP_HASH_VALUE_M) >> (HTT_RX_FSE_SETUP_HASH_VALUE_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (core::ptr::read_unaligned(((&raw mut (*(fse_setup)).toeplitz159_128)) as *const u32))); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    {
        if (!((!((((core::ptr::read_unaligned(((&raw mut (*(fse_setup)).toeplitz191_160)) as *const u32)) & ((!((4294967295 as u32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5601 as i32), ((b"!((fse_setup->toeplitz191_160) & ~((HTT_RX_FSE_SETUP_HASH_VALUE_M) >> (HTT_RX_FSE_SETUP_HASH_VALUE_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (core::ptr::read_unaligned(((&raw mut (*(fse_setup)).toeplitz191_160)) as *const u32))); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    {
        if (!((!((((core::ptr::read_unaligned(((&raw mut (*(fse_setup)).toeplitz223_192)) as *const u32)) & ((!((4294967295 as u32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5603 as i32), ((b"!((fse_setup->toeplitz223_192) & ~((HTT_RX_FSE_SETUP_HASH_VALUE_M) >> (HTT_RX_FSE_SETUP_HASH_VALUE_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (core::ptr::read_unaligned(((&raw mut (*(fse_setup)).toeplitz223_192)) as *const u32))); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    {
        if (!((!((((core::ptr::read_unaligned(((&raw mut (*(fse_setup)).toeplitz255_224)) as *const u32)) & ((!((4294967295 as u32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5605 as i32), ((b"!((fse_setup->toeplitz255_224) & ~((HTT_RX_FSE_SETUP_HASH_VALUE_M) >> (HTT_RX_FSE_SETUP_HASH_VALUE_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (core::ptr::read_unaligned(((&raw mut (*(fse_setup)).toeplitz255_224)) as *const u32))); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    {
        if (!((!((((core::ptr::read_unaligned(((&raw mut (*(fse_setup)).toeplitz287_256)) as *const u32)) & ((!((4294967295 as u32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5607 as i32), ((b"!((fse_setup->toeplitz287_256) & ~((HTT_RX_FSE_SETUP_HASH_VALUE_M) >> (HTT_RX_FSE_SETUP_HASH_VALUE_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (core::ptr::read_unaligned(((&raw mut (*(fse_setup)).toeplitz287_256)) as *const u32))); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    {
        if (!((!((((((htt_h2t_msg_rx_fse_setup_t::__bf_get_toeplitz314_288(((fse_setup) as *const htt_h2t_msg_rx_fse_setup_t))) as i32)) & ((!((134217727 as i32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5610 as i32), ((b"!((fse_setup->toeplitz314_288) & ~((HTT_RX_FSE_SETUP_HASH_314_288_M) >> (HTT_RX_FSE_SETUP_HASH_314_288_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((((htt_h2t_msg_rx_fse_setup_t::__bf_get_toeplitz314_288(((fse_setup) as *const htt_h2t_msg_rx_fse_setup_t))) as i32)) as u32))); *__lp = __nv; __nv };
    }
    pkt = htt_htc_pkt_alloc(soc);
    if (!(!(pkt).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to allocate dp_htt_htc_pkt buffer\0".as_ptr()) as *const u8), ((b"dp_htt_rx_flow_fst_setup\0".as_ptr()) as *const u8));
        qdf_nbuf_free(msg);
        return (((1 as i32)) as u32);
    }
    (*(pkt)).soc_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    {
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pPktContext = ((dp_htt_h2t_send_complete_free_netbuf as *const ()) as *mut core::ffi::c_void);
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pBuffer = qdf_nbuf_data(msg);
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).ActualLength = ((qdf_nbuf_len(msg)) as u32);
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).Endpoint = (*(soc)).htc_endpoint;
        (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).Tag = (((13 as i32)) as u16);
        (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).Flags = (0 as u32);
        (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).SendFlags = (0 as u8);
    }
    {
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pNetBufContext = ((msg) as *mut core::ffi::c_void);
    }
    status = DP_HTT_SEND_HTC_PKT(soc, pkt, (((18 as i32)) as u8), htt_logger_bufp);
    if ((status) == ((0 as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: HTT_H2T RX_FSE_SETUP sent to FW for pdev = %u\0".as_ptr()) as *const u8), ((b"dp_htt_rx_flow_fst_setup\0".as_ptr()) as *const u8), (((*(fse_setup_info)).pdev_id) as i32));
        qdf_trace_hex_dump((((166 as i32)) as u32), (((8 as i32)) as u32), (((*(fse_setup_info)).hash_key) as *mut core::ffi::c_void), (((*(fse_setup_info)).hash_key_len) as i32));
    } else {
        qdf_nbuf_free(msg);
        htt_htc_pkt_free(soc, pkt);
    }
    return status;
}

// source line 5652
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_htt_rx_flow_fse_operation(mut pdev: *mut dp_pdev, mut fse_op_info: *mut dp_htt_rx_flow_fst_operation) -> u32 {
    let mut soc: *mut htt_soc = (*((*(pdev)).soc)).htt_handle;
    let mut pkt: *mut dp_htt_htc_pkt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_htt_htc_pkt);
    let mut msg: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msg_word: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut fse_operation: *mut htt_h2t_msg_rx_fse_operation_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut htt_h2t_msg_rx_fse_operation_t);
    let mut htt_logger_bufp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut status: u32 = 0 as u32;
    msg = dp_htt_htc_msg_alloc((*(soc)).osdev, (56 as u64), (((8 as u64)) as i32), (4 as i32), (1 as i32));
    if (!(!(msg).is_null())) {
        return (((2 as i32)) as u32);
    }
    if (!(!(qdf_nbuf_put_tail(msg, (48u64))).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to expand head for HTT_RX_FSE_OPERATION msg\0".as_ptr()) as *const u8), ((b"dp_htt_rx_flow_fse_operation\0".as_ptr()) as *const u8));
        qdf_nbuf_free(msg);
        return (((16 as i32)) as u32);
    }
    msg_word = ((qdf_nbuf_data(msg)) as *mut u32);
    memset(((msg_word) as *mut core::ffi::c_void), (0 as i32), (48u64));
    qdf_nbuf_push_head(msg, (0 as u64));
    htt_logger_bufp = ((msg_word) as *mut u8);
    (*(msg_word)) = (0 as u32);
    {
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((19 as i32)) as u32))); *__lp = __nv; __nv };
    }
    fse_operation = ((msg_word) as *mut htt_h2t_msg_rx_fse_operation_t);
    {
        if (!((!(((((((*(fse_op_info)).pdev_id) as i32)) & ((!((255 as i32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5697 as i32), ((b"!((fse_op_info->pdev_id) & ~((HTT_RX_FSE_OPERATION_PDEV_ID_M) >> (HTT_RX_FSE_OPERATION_PDEV_ID_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(fse_op_info)).pdev_id) as i32)) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    {
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
    }
    if (((*(fse_op_info)).op_code) == ((((1 as i32)) as u32))) {
        {
            { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
        }
        { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
        {
            if (!((!((((__fswab32(((*((*(fse_op_info)).rx_flow)).flow_tuple_info).src_ip_31_0)) & ((!((4294967295 as u32)))))) != 0)))) {
                { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5706 as i32), ((b"!(((( __be32)(__u32)(__builtin_constant_p((fse_op_info->rx_flow->flow_tuple_info.src_ip_31_0)) ? ((__u32)( (((__u32)((fse_op_info->rx_flow->flow_tuple_info.src_ip_31_0)) & (__u32)0x000000ffUL) << 24) | (((__u32)((fse_op_info->rx_flow->flow_tuple_info.src_ip_31_0)) & (__u32)0x0000ff00UL) << 8) | (((__u32)((fse_op_info->rx_flow->flow_tuple_info.src_ip_31_0)) & (__u32)0x00ff0000UL) >> 8) | (((__u32)((fse_op_info->rx_flow->flow_tuple_info.src_ip_31_0)) & (__u32)0xff000000UL) >> 24))) : __fswab32((fse_op_info->rx_flow->flow_tuple_info.src_ip_31_0))))) & ~((HTT_RX_FSE_OPERATION_IP_ADDR_M) >> (HTT_RX_FSE_OPERATION_IP_ADDR_S)))\0".as_ptr()) as *mut u8)) };
            }
            { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (__fswab32(((*((*(fse_op_info)).rx_flow)).flow_tuple_info).src_ip_31_0))); *__lp = __nv; __nv };
        }
        { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
        {
            if (!((!((((__fswab32(((*((*(fse_op_info)).rx_flow)).flow_tuple_info).src_ip_63_32)) & ((!((4294967295 as u32)))))) != 0)))) {
                { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5710 as i32), ((b"!(((( __be32)(__u32)(__builtin_constant_p((fse_op_info->rx_flow->flow_tuple_info.src_ip_63_32)) ? ((__u32)( (((__u32)((fse_op_info->rx_flow->flow_tuple_info.src_ip_63_32)) & (__u32)0x000000ffUL) << 24) | (((__u32)((fse_op_info->rx_flow->flow_tuple_info.src_ip_63_32)) & (__u32)0x0000ff00UL) << 8) | (((__u32)((fse_op_info->rx_flow->flow_tuple_info.src_ip_63_32)) & (__u32)0x00ff0000UL) >> 8) | (((__u32)((fse_op_info->rx_flow->flow_tuple_info.src_ip_63_32)) & (__u32)0xff000000UL) >> 24))) : __fswab32((fse_op_info->rx_flow->flow_tuple_info.src_ip_63_32))))) & ~((HTT_RX_FSE_OPERATION_IP_ADDR_M) >> (HTT_RX_FSE_OPERATION_IP_ADDR_S)))\0".as_ptr()) as *mut u8)) };
            }
            { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (__fswab32(((*((*(fse_op_info)).rx_flow)).flow_tuple_info).src_ip_63_32))); *__lp = __nv; __nv };
        }
        { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
        {
            if (!((!((((__fswab32(((*((*(fse_op_info)).rx_flow)).flow_tuple_info).src_ip_95_64)) & ((!((4294967295 as u32)))))) != 0)))) {
                { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5714 as i32), ((b"!(((( __be32)(__u32)(__builtin_constant_p((fse_op_info->rx_flow->flow_tuple_info.src_ip_95_64)) ? ((__u32)( (((__u32)((fse_op_info->rx_flow->flow_tuple_info.src_ip_95_64)) & (__u32)0x000000ffUL) << 24) | (((__u32)((fse_op_info->rx_flow->flow_tuple_info.src_ip_95_64)) & (__u32)0x0000ff00UL) << 8) | (((__u32)((fse_op_info->rx_flow->flow_tuple_info.src_ip_95_64)) & (__u32)0x00ff0000UL) >> 8) | (((__u32)((fse_op_info->rx_flow->flow_tuple_info.src_ip_95_64)) & (__u32)0xff000000UL) >> 24))) : __fswab32((fse_op_info->rx_flow->flow_tuple_info.src_ip_95_64))))) & ~((HTT_RX_FSE_OPERATION_IP_ADDR_M) >> (HTT_RX_FSE_OPERATION_IP_ADDR_S)))\0".as_ptr()) as *mut u8)) };
            }
            { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (__fswab32(((*((*(fse_op_info)).rx_flow)).flow_tuple_info).src_ip_95_64))); *__lp = __nv; __nv };
        }
        { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
        {
            if (!((!((((__fswab32(((*((*(fse_op_info)).rx_flow)).flow_tuple_info).src_ip_127_96)) & ((!((4294967295 as u32)))))) != 0)))) {
                { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5718 as i32), ((b"!(((( __be32)(__u32)(__builtin_constant_p((fse_op_info->rx_flow->flow_tuple_info.src_ip_127_96)) ? ((__u32)( (((__u32)((fse_op_info->rx_flow->flow_tuple_info.src_ip_127_96)) & (__u32)0x000000ffUL) << 24) | (((__u32)((fse_op_info->rx_flow->flow_tuple_info.src_ip_127_96)) & (__u32)0x0000ff00UL) << 8) | (((__u32)((fse_op_info->rx_flow->flow_tuple_info.src_ip_127_96)) & (__u32)0x00ff0000UL) >> 8) | (((__u32)((fse_op_info->rx_flow->flow_tuple_info.src_ip_127_96)) & (__u32)0xff000000UL) >> 24))) : __fswab32((fse_op_info->rx_flow->flow_tuple_info.src_ip_127_96))))) & ~((HTT_RX_FSE_OPERATION_IP_ADDR_M) >> (HTT_RX_FSE_OPERATION_IP_ADDR_S)))\0".as_ptr()) as *mut u8)) };
            }
            { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (__fswab32(((*((*(fse_op_info)).rx_flow)).flow_tuple_info).src_ip_127_96))); *__lp = __nv; __nv };
        }
        { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
        {
            if (!((!((((__fswab32(((*((*(fse_op_info)).rx_flow)).flow_tuple_info).dest_ip_31_0)) & ((!((4294967295 as u32)))))) != 0)))) {
                { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5722 as i32), ((b"!(((( __be32)(__u32)(__builtin_constant_p((fse_op_info->rx_flow->flow_tuple_info.dest_ip_31_0)) ? ((__u32)( (((__u32)((fse_op_info->rx_flow->flow_tuple_info.dest_ip_31_0)) & (__u32)0x000000ffUL) << 24) | (((__u32)((fse_op_info->rx_flow->flow_tuple_info.dest_ip_31_0)) & (__u32)0x0000ff00UL) << 8) | (((__u32)((fse_op_info->rx_flow->flow_tuple_info.dest_ip_31_0)) & (__u32)0x00ff0000UL) >> 8) | (((__u32)((fse_op_info->rx_flow->flow_tuple_info.dest_ip_31_0)) & (__u32)0xff000000UL) >> 24))) : __fswab32((fse_op_info->rx_flow->flow_tuple_info.dest_ip_31_0))))) & ~((HTT_RX_FSE_OPERATION_IP_ADDR_M) >> (HTT_RX_FSE_OPERATION_IP_ADDR_S)))\0".as_ptr()) as *mut u8)) };
            }
            { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (__fswab32(((*((*(fse_op_info)).rx_flow)).flow_tuple_info).dest_ip_31_0))); *__lp = __nv; __nv };
        }
        { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
        {
            if (!((!((((__fswab32(((*((*(fse_op_info)).rx_flow)).flow_tuple_info).dest_ip_63_32)) & ((!((4294967295 as u32)))))) != 0)))) {
                { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5726 as i32), ((b"!(((( __be32)(__u32)(__builtin_constant_p((fse_op_info->rx_flow->flow_tuple_info.dest_ip_63_32)) ? ((__u32)( (((__u32)((fse_op_info->rx_flow->flow_tuple_info.dest_ip_63_32)) & (__u32)0x000000ffUL) << 24) | (((__u32)((fse_op_info->rx_flow->flow_tuple_info.dest_ip_63_32)) & (__u32)0x0000ff00UL) << 8) | (((__u32)((fse_op_info->rx_flow->flow_tuple_info.dest_ip_63_32)) & (__u32)0x00ff0000UL) >> 8) | (((__u32)((fse_op_info->rx_flow->flow_tuple_info.dest_ip_63_32)) & (__u32)0xff000000UL) >> 24))) : __fswab32((fse_op_info->rx_flow->flow_tuple_info.dest_ip_63_32))))) & ~((HTT_RX_FSE_OPERATION_IP_ADDR_M) >> (HTT_RX_FSE_OPERATION_IP_ADDR_S)))\0".as_ptr()) as *mut u8)) };
            }
            { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (__fswab32(((*((*(fse_op_info)).rx_flow)).flow_tuple_info).dest_ip_63_32))); *__lp = __nv; __nv };
        }
        { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
        {
            if (!((!((((__fswab32(((*((*(fse_op_info)).rx_flow)).flow_tuple_info).dest_ip_95_64)) & ((!((4294967295 as u32)))))) != 0)))) {
                { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5730 as i32), ((b"!(((( __be32)(__u32)(__builtin_constant_p((fse_op_info->rx_flow->flow_tuple_info.dest_ip_95_64)) ? ((__u32)( (((__u32)((fse_op_info->rx_flow->flow_tuple_info.dest_ip_95_64)) & (__u32)0x000000ffUL) << 24) | (((__u32)((fse_op_info->rx_flow->flow_tuple_info.dest_ip_95_64)) & (__u32)0x0000ff00UL) << 8) | (((__u32)((fse_op_info->rx_flow->flow_tuple_info.dest_ip_95_64)) & (__u32)0x00ff0000UL) >> 8) | (((__u32)((fse_op_info->rx_flow->flow_tuple_info.dest_ip_95_64)) & (__u32)0xff000000UL) >> 24))) : __fswab32((fse_op_info->rx_flow->flow_tuple_info.dest_ip_95_64))))) & ~((HTT_RX_FSE_OPERATION_IP_ADDR_M) >> (HTT_RX_FSE_OPERATION_IP_ADDR_S)))\0".as_ptr()) as *mut u8)) };
            }
            { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (__fswab32(((*((*(fse_op_info)).rx_flow)).flow_tuple_info).dest_ip_95_64))); *__lp = __nv; __nv };
        }
        { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
        {
            if (!((!((((__fswab32(((*((*(fse_op_info)).rx_flow)).flow_tuple_info).dest_ip_127_96)) & ((!((4294967295 as u32)))))) != 0)))) {
                { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5735 as i32), ((b"!(((( __be32)(__u32)(__builtin_constant_p((fse_op_info->rx_flow->flow_tuple_info.dest_ip_127_96)) ? ((__u32)( (((__u32)((fse_op_info->rx_flow->flow_tuple_info.dest_ip_127_96)) & (__u32)0x000000ffUL) << 24) | (((__u32)((fse_op_info->rx_flow->flow_tuple_info.dest_ip_127_96)) & (__u32)0x0000ff00UL) << 8) | (((__u32)((fse_op_info->rx_flow->flow_tuple_info.dest_ip_127_96)) & (__u32)0x00ff0000UL) >> 8) | (((__u32)((fse_op_info->rx_flow->flow_tuple_info.dest_ip_127_96)) & (__u32)0xff000000UL) >> 24))) : __fswab32((fse_op_info->rx_flow->flow_tuple_info.dest_ip_127_96))))) & ~((HTT_RX_FSE_OPERATION_IP_ADDR_M) >> (HTT_RX_FSE_OPERATION_IP_ADDR_S)))\0".as_ptr()) as *mut u8)) };
            }
            { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (__fswab32(((*((*(fse_op_info)).rx_flow)).flow_tuple_info).dest_ip_127_96))); *__lp = __nv; __nv };
        }
        { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
        {
            if (!((!((((((((*((*(fse_op_info)).rx_flow)).flow_tuple_info).src_port) as i32)) & ((!((65535 as i32)))))) != 0)))) {
                { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5739 as i32), ((b"!((fse_op_info->rx_flow->flow_tuple_info.src_port) & ~((HTT_RX_FSE_SOURCEPORT_M) >> (HTT_RX_FSE_SOURCEPORT_S)))\0".as_ptr()) as *mut u8)) };
            }
            { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((*((*(fse_op_info)).rx_flow)).flow_tuple_info).src_port) as i32)) as u32))); *__lp = __nv; __nv };
        }
        {
            if (!((!((((((((*((*(fse_op_info)).rx_flow)).flow_tuple_info).dest_port) as u32)) & ((!((65535 as u32)))))) != 0)))) {
                { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5742 as i32), ((b"!((fse_op_info->rx_flow->flow_tuple_info.dest_port) & ~((HTT_RX_FSE_DESTPORT_M) >> (HTT_RX_FSE_DESTPORT_S)))\0".as_ptr()) as *mut u8)) };
            }
            { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((*((*(fse_op_info)).rx_flow)).flow_tuple_info).dest_port) as i32)) << (((16 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
        }
        { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
        {
            if (!((!((((((((*((*(fse_op_info)).rx_flow)).flow_tuple_info).l4_protocol) as i32)) & ((!((255 as i32)))))) != 0)))) {
                { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5746 as i32), ((b"!((fse_op_info->rx_flow->flow_tuple_info.l4_protocol) & ~((HTT_RX_FSE_L4_PROTO_M) >> (HTT_RX_FSE_L4_PROTO_S)))\0".as_ptr()) as *mut u8)) };
            }
            { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((*((*(fse_op_info)).rx_flow)).flow_tuple_info).l4_protocol) as i32)) as u32))); *__lp = __nv; __nv };
        }
    } else {
        if (((*(fse_op_info)).op_code) == ((((2 as i32)) as u32))) {
            {
                { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
            }
        } else {
            if (((*(fse_op_info)).op_code) == ((((4 as i32)) as u32))) {
                {
                    { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((6 as i32)) as u32))); *__lp = __nv; __nv };
                }
            } else {
                if (((*(fse_op_info)).op_code) == ((((3 as i32)) as u32))) {
                    {
                        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
                    }
                }
            }
        }
    }
    pkt = htt_htc_pkt_alloc(soc);
    if (!(!(pkt).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to allocate dp_htt_htc_pkt buffer\0".as_ptr()) as *const u8), ((b"dp_htt_rx_flow_fse_operation\0".as_ptr()) as *const u8));
        qdf_nbuf_free(msg);
        return (((1 as i32)) as u32);
    }
    (*(pkt)).soc_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    {
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pPktContext = ((dp_htt_h2t_send_complete_free_netbuf as *const ()) as *mut core::ffi::c_void);
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pBuffer = qdf_nbuf_data(msg);
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).ActualLength = ((qdf_nbuf_len(msg)) as u32);
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).Endpoint = (*(soc)).htc_endpoint;
        (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).Tag = (((13 as i32)) as u16);
        (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).Flags = (0 as u32);
        (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).SendFlags = (0 as u8);
    }
    {
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pNetBufContext = ((msg) as *mut core::ffi::c_void);
    }
    status = DP_HTT_SEND_HTC_PKT(soc, pkt, (((19 as i32)) as u8), htt_logger_bufp);
    if ((status) == ((0 as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: HTT_H2T RX_FSE_OPERATION_CFG sent to FW for pdev = %u\0".as_ptr()) as *const u8), ((b"dp_htt_rx_flow_fse_operation\0".as_ptr()) as *const u8), (((*(fse_op_info)).pdev_id) as i32));
    } else {
        qdf_nbuf_free(msg);
        htt_htc_pkt_free(soc, pkt);
    }
    return status;
}

// source line 5800
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_htt_rx_fisa_config(mut pdev: *mut dp_pdev, mut fisa_config: *mut dp_htt_rx_fisa_cfg) -> u32 {
    let mut soc: *mut htt_soc = (*((*(pdev)).soc)).htt_handle;
    let mut pkt: *mut dp_htt_htc_pkt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_htt_htc_pkt);
    let mut msg: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msg_word: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut htt_fisa_config: *mut htt_h2t_msg_type_fisa_config_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut htt_h2t_msg_type_fisa_config_t);
    let mut htt_logger_bufp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    len = (((20 as u64)) as u32);
    msg = dp_htt_htc_msg_alloc((*(soc)).osdev, ((len) as u64), (((8 as u64)) as i32), (4 as i32), (1 as i32));
    if (!(!(msg).is_null())) {
        return (((2 as i32)) as u32);
    }
    if (!(!(qdf_nbuf_put_tail(msg, (12u64))).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to expand head for HTT_RX_FSE_OPERATION msg\0".as_ptr()) as *const u8), ((b"dp_htt_rx_fisa_config\0".as_ptr()) as *const u8));
        qdf_nbuf_free(msg);
        return (((16 as i32)) as u32);
    }
    msg_word = ((qdf_nbuf_data(msg)) as *mut u32);
    memset(((msg_word) as *mut core::ffi::c_void), (0 as i32), (12u64));
    qdf_nbuf_push_head(msg, (0 as u64));
    htt_logger_bufp = ((msg_word) as *mut u8);
    (*(msg_word)) = (0 as u32);
    {
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((21 as i32)) as u32))); *__lp = __nv; __nv };
    }
    htt_fisa_config = ((msg_word) as *mut htt_h2t_msg_type_fisa_config_t);
    {
        if (!((!((((((htt_h2t_msg_type_fisa_config_t::__bf_get_pdev_id(((htt_fisa_config) as *const htt_h2t_msg_type_fisa_config_t))) as i32)) & ((!((255 as i32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5850 as i32), ((b"!((htt_fisa_config->pdev_id) & ~((HTT_RX_FSE_OPERATION_PDEV_ID_M) >> (HTT_RX_FSE_OPERATION_PDEV_ID_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((htt_h2t_msg_type_fisa_config_t::__bf_get_pdev_id(((htt_fisa_config) as *const htt_h2t_msg_type_fisa_config_t))) as i32)) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    {
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    {
        if (!((!(((((if ((((*(fisa_config)).max_aggr_supported) as i32)) != 0 { (((*(fisa_config)).max_aggr_supported) as i32) } else { (15 as i32) })) & ((!((63 as i32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/dp_htt.c\0".as_ptr()) as *mut u8), (5855 as i32), ((b"!(((fisa_config->max_aggr_supported ? fisa_config->max_aggr_supported : 0xf)) & ~((HTT_RX_FISA_CONFIG_FISA_V2_AGGR_LIMIT_M) >> (HTT_RX_FISA_CONFIG_FISA_V2_AGGR_LIMIT_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((*(fisa_config)).max_aggr_supported) as i32)) != 0 { (((*(fisa_config)).max_aggr_supported) as i32) } else { (15 as i32) })) << (((1 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    core::ptr::write_unaligned(((&raw mut (*(htt_fisa_config)).fisa_timeout_threshold)) as *mut u32, (*(fisa_config)).fisa_timeout);
    pkt = htt_htc_pkt_alloc(soc);
    if (!(!(pkt).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to allocate dp_htt_htc_pkt buffer\0".as_ptr()) as *const u8), ((b"dp_htt_rx_fisa_config\0".as_ptr()) as *const u8));
        qdf_nbuf_free(msg);
        return (((1 as i32)) as u32);
    }
    (*(pkt)).soc_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    {
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pPktContext = ((dp_htt_h2t_send_complete_free_netbuf as *const ()) as *mut core::ffi::c_void);
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pBuffer = qdf_nbuf_data(msg);
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).ActualLength = ((qdf_nbuf_len(msg)) as u32);
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).Endpoint = (*(soc)).htc_endpoint;
        (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).Tag = (((13 as i32)) as u16);
        (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).Flags = (0 as u32);
        (((*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).PktInfo).AsTx).SendFlags = (0 as u8);
    }
    {
        (*((((&raw mut (*(pkt)).htc_pkt)) as *mut _HTC_PACKET))).pNetBufContext = ((msg) as *mut core::ffi::c_void);
    }
    status = DP_HTT_SEND_HTC_PKT(soc, pkt, (((21 as i32)) as u8), htt_logger_bufp);
    if ((status) == ((0 as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: HTT_H2T_MSG_TYPE_RX_FISA_CFG sent to FW for pdev = %u\0".as_ptr()) as *const u8), ((b"dp_htt_rx_fisa_config\0".as_ptr()) as *const u8), (((*(fisa_config)).pdev_id) as i32));
    } else {
        qdf_nbuf_free(msg);
        htt_htc_pkt_free(soc, pkt);
    }
    return status;
}

// source line 6007
unsafe extern "C" fn dp_bk_pressure_stats_handler(mut context: *mut core::ffi::c_void) {
    let mut pdev: *mut dp_pdev = ((context) as *mut dp_pdev);
    let mut soc_srngs_state: *mut dp_soc_srngs_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc_srngs_state);
    let mut ring_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut i: i32 = 0 as i32;
    let mut ring_state: *mut dp_srng_ring_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng_ring_state);
    let mut empty_flag: bool = false;
    qdf_spin_lock_bh((((&raw mut ((*(pdev)).bkp_stats).list_lock)) as *mut qdf_spinlock), ((b"dp_bk_pressure_stats_handler\0".as_ptr()) as *const u8));
    if (((((((*(pdev)).bkp_stats).queue_depth) as i32)) != 0) && ((!((((*((((&raw mut ((*(pdev)).bkp_stats).list)) as *mut __anon_rec_5943b455d693))).tqh_first) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc_srngs_state))))))) {
        soc_srngs_state = (*((((&raw mut ((*(pdev)).bkp_stats).list)) as *mut __anon_rec_5943b455d693))).tqh_first;
        {
            if ((((*(soc_srngs_state)).list_elem).tqe_next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc_srngs_state))) {
                ((*(((*(soc_srngs_state)).list_elem).tqe_next)).list_elem).tqe_prev = ((*(soc_srngs_state)).list_elem).tqe_prev;
            } else {
                (*((((&raw mut ((*(pdev)).bkp_stats).list)) as *mut __anon_rec_5943b455d693))).tqh_last = ((*(soc_srngs_state)).list_elem).tqe_prev;
            }
            (*(((*(soc_srngs_state)).list_elem).tqe_prev)) = ((*(soc_srngs_state)).list_elem).tqe_next;
            {
                ((*(soc_srngs_state)).list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc_srngs_state);
            }
            {
                ((*(soc_srngs_state)).list_elem).tqe_prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_soc_srngs_state);
            }
        }
        { let __lp = ((&raw mut ((*(pdev)).bkp_stats).queue_depth)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    empty_flag = (((*((((&raw mut ((*(pdev)).bkp_stats).list)) as *mut __anon_rec_5943b455d693))).tqh_first) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc_srngs_state)));
    qdf_spin_unlock_bh((((&raw mut ((*(pdev)).bkp_stats).list_lock)) as *mut qdf_spinlock));
    if !(soc_srngs_state).is_null() {
        DP_PRINT_STATS(((b"### BKP stats for seq_num %u START ###\0".as_ptr()) as *const u8), (*(soc_srngs_state)).seq_num);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(soc_srngs_state)).max_ring_id))) { break '__kf_loop_1; }
                ring_state = (((((((&raw mut (*(soc_srngs_state)).ring_state)) as *mut dp_srng_ring_state)).wrapping_offset((i) as isize))) as *mut dp_srng_ring_state);
                ring_name = dp_srng_get_str_from_hal_ring_type((*(ring_state)).ring_type);
                DP_PRINT_STATS(((b"%s: SW:Head pointer = %d Tail Pointer = %d\n\0".as_ptr()) as *const u8), ring_name, (*(ring_state)).sw_head, (*(ring_state)).sw_tail);
                DP_PRINT_STATS(((b"%s: HW:Head pointer = %d Tail Pointer = %d\n\0".as_ptr()) as *const u8), ring_name, (*(ring_state)).hw_head, (*(ring_state)).hw_tail);
            }
        }
        DP_PRINT_STATS(((b"### BKP stats for seq_num %u COMPLETE ###\0".as_ptr()) as *const u8), (*(soc_srngs_state)).seq_num);
        __qdf_mem_free(((soc_srngs_state) as *mut core::ffi::c_void));
    }
    dp_print_napi_stats((*(pdev)).soc);
    if (!(empty_flag)) {
        qdf_queue_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((*(pdev)).bkp_stats).work_queue, (((&raw mut ((*(pdev)).bkp_stats).work)) as *mut __qdf_work_t));
    }
}

// source line 6060
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_pdev_bkp_stats_detach(mut pdev: *mut dp_pdev) {
    let mut ring_state: *mut dp_soc_srngs_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc_srngs_state);
    let mut ring_state_next: *mut dp_soc_srngs_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc_srngs_state);
    if (!(!(((*(pdev)).bkp_stats).work_queue).is_null())) {
        return;
    }
    qdf_flush_workqueue((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((*(pdev)).bkp_stats).work_queue);
    qdf_destroy_workqueue((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((*(pdev)).bkp_stats).work_queue);
    qdf_flush_work((((&raw mut ((*(pdev)).bkp_stats).work)) as *mut __qdf_work_t));
    qdf_disable_work((((&raw mut ((*(pdev)).bkp_stats).work)) as *mut __qdf_work_t));
    qdf_spin_lock_bh((((&raw mut ((*(pdev)).bkp_stats).list_lock)) as *mut qdf_spinlock), ((b"dp_pdev_bkp_stats_detach\0".as_ptr()) as *const u8));
    {
        ring_state = (*((((&raw mut ((*(pdev)).bkp_stats).list)) as *mut __anon_rec_5943b455d693))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_soc_srngs_state = ring_state_next; ring_state = __v; __v }; }
            if !(((!(ring_state).is_null()) && (({ { let __v: *mut dp_soc_srngs_state = ((*(ring_state)).list_elem).tqe_next; ring_state_next = __v; __v }; (1 as i32) }) != 0))) { break '__kf_loop_1; }
            {
                if ((((*(ring_state)).list_elem).tqe_next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc_srngs_state))) {
                    ((*(((*(ring_state)).list_elem).tqe_next)).list_elem).tqe_prev = ((*(ring_state)).list_elem).tqe_prev;
                } else {
                    (*((((&raw mut ((*(pdev)).bkp_stats).list)) as *mut __anon_rec_5943b455d693))).tqh_last = ((*(ring_state)).list_elem).tqe_prev;
                }
                (*(((*(ring_state)).list_elem).tqe_prev)) = ((*(ring_state)).list_elem).tqe_next;
                {
                    ((*(ring_state)).list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc_srngs_state);
                }
                {
                    ((*(ring_state)).list_elem).tqe_prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_soc_srngs_state);
                }
            }
            __qdf_mem_free(((ring_state) as *mut core::ffi::c_void));
        }
    }
    qdf_spin_unlock_bh((((&raw mut ((*(pdev)).bkp_stats).list_lock)) as *mut qdf_spinlock));
    qdf_spinlock_destroy((((&raw mut ((*(pdev)).bkp_stats).list_lock)) as *mut qdf_spinlock));
}

// source line 6082
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_pdev_bkp_stats_attach(mut pdev: *mut dp_pdev) -> u32 {
    '__lbl_fail: {
        {
            (*((((&raw mut ((*(pdev)).bkp_stats).list)) as *mut __anon_rec_5943b455d693))).tqh_first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc_srngs_state);
            (*((((&raw mut ((*(pdev)).bkp_stats).list)) as *mut __anon_rec_5943b455d693))).tqh_last = (((&raw mut (*((((&raw mut ((*(pdev)).bkp_stats).list)) as *mut __anon_rec_5943b455d693))).tqh_first)) as *mut *mut dp_soc_srngs_state);
        }
        ((*(pdev)).bkp_stats).seq_num = (0 as u32);
        ((*(pdev)).bkp_stats).queue_depth = (0 as u8);
        qdf_create_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut ((*(pdev)).bkp_stats).work)) as *mut __qdf_work_t), Some(dp_bk_pressure_stats_handler), ((pdev) as *mut core::ffi::c_void));
        ((*(pdev)).bkp_stats).work_queue = qdf_alloc_unbound_workqueue(((b"dp_bkp_work_queue\0".as_ptr()) as *mut u8));
        if (!(!(((*(pdev)).bkp_stats).work_queue).is_null())) {
            break '__lbl_fail;
        }
        qdf_spinlock_create((((&raw mut ((*(pdev)).bkp_stats).list_lock)) as *mut qdf_spinlock), ((b"dp_pdev_bkp_stats_attach\0".as_ptr()) as *const u8), (6096 as i32));
        return (0 as u32);
    } // label: fail
    qdf_trace_msg((((128 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: BKP stats attach failed\0".as_ptr()) as *const u8), ((b"dp_pdev_bkp_stats_attach\0".as_ptr()) as *const u8));
    qdf_flush_work((((&raw mut ((*(pdev)).bkp_stats).work)) as *mut __qdf_work_t));
    qdf_disable_work((((&raw mut ((*(pdev)).bkp_stats).work)) as *mut __qdf_work_t));
    return (((16 as i32)) as u32);
    0 as u32
}

