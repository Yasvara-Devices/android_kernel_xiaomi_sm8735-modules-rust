// ===========================================================================
// LAYER 1: Module Core Logic — cds_packet
// Source: qcom/opensource/wlan/qcacld-3.0/core/cds/src/cds_packet.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 37
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_pkt_return_packet(mut packet: *mut cds_pkt_t) -> u32 {
    if core::hint::unlikely((!(!(packet).is_null()))) {
        return (((4 as i32)) as u32);
    }
    qdf_nbuf_free((((*(packet)).pkt_buf) as *mut sk_buff));
    (*(packet)).pkt_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    __qdf_mem_free(((packet) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 56
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_pkt_get_packet_length(mut pPacket: *mut cds_pkt_t, mut pPacketSize: *mut u16) -> u32 {
    if ((core::hint::unlikely((((!(!(pPacket).is_null()))) || ((!(!(pPacketSize).is_null())))))) || ((!(!((*(pPacket)).pkt_buf).is_null())))) {
        qdf_trace_msg((((56 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: NULL pointer\0".as_ptr()) as *const u8), ((b"cds_pkt_get_packet_length\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(pPacketSize)) = ((qdf_nbuf_len((((*(pPacket)).pkt_buf) as *mut sk_buff))) as u16);
    return (0 as u32);
}

// source line 92
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_packet_alloc(mut size: u16, mut data: *mut *mut core::ffi::c_void, mut ppPacket: *mut *mut core::ffi::c_void) -> u32 {
    let mut qdf_ret_status: u32 = (((16 as i32)) as u32);
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    nbuf = qdf_nbuf_alloc_fl((core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device), (({ let mut __y: i32 = (4 as i32);
(({ let __a: i32 = ((((((size) as i32)).wrapping_add((64 as i32)))).wrapping_add(((__y).wrapping_sub((1 as i32))))); let __b: i32 = __y; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as u64), (64 as i32), (((4u64)) as i32), (0 as i32), ((b"cds_packet_alloc\0".as_ptr()) as *const u8), (((98 as i32)) as u32));
    if !(nbuf).is_null() {
        qdf_nbuf_put_tail(nbuf, ((size) as u64));
        qdf_nbuf_set_protocol(nbuf, (((22 as i32)) as u16));
        (*(ppPacket)) = ((nbuf) as *mut core::ffi::c_void);
        (*(data)) = ((qdf_nbuf_data(nbuf)) as *mut core::ffi::c_void);
        qdf_ret_status = (0 as u32);
    }
    return qdf_ret_status;
}

// source line 113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cds_packet_free(mut pPacket: *mut core::ffi::c_void) {
    qdf_nbuf_free(((pPacket) as *mut sk_buff));
}

