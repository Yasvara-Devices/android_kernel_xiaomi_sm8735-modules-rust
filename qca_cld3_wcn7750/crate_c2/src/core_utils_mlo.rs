// ===========================================================================
// LAYER 1: Module Core Logic — utils_mlo
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/src/utils_mlo.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 34
unsafe extern "C" fn util_find_eid(mut eid: u8, mut frame: *mut u8, mut len: u64) -> *mut u8 {
    if (!(!(frame).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    '__kf_loop_1: while ((((len) >= ((((2 as i32)) as u64)))) && (((len) >= ((((((((*(frame).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u64))))) {
        if (((((*(frame).wrapping_offset(((0 as i32)) as isize))) as i32)) == (((eid) as i32))) {
            return frame;
        }
        { let __old = len; let __nv = __old.wrapping_sub((((((((*(frame).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u64)); len = __nv; __nv };
        { let __old = frame; let __nv = __old.wrapping_offset(((((((*(frame).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as isize); frame = __nv; __nv };
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
}

// source line 51
unsafe extern "C" fn util_find_extn_eid(mut eid: u8, mut extn_eid: u8, mut frame: *mut u8, mut len: u64) -> *mut u8 {
    if (!(!(frame).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    '__kf_loop_1: while ((((len) > ((((2 as i32)) as u64)))) && (((len) >= ((((((((*(frame).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u64))))) {
        if (((((((((*(frame).wrapping_offset(((1 as i32)) as isize))) as i32)) != ((0 as i32)))) && ((((((*(frame).wrapping_offset(((0 as i32)) as isize))) as i32)) == (((eid) as i32)))))) && ((((((*(frame).wrapping_offset(((2 as i32)) as isize))) as i32)) == (((extn_eid) as i32))))) {
            return frame;
        }
        { let __old = len; let __nv = __old.wrapping_sub((((((((*(frame).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u64)); len = __nv; __nv };
        { let __old = frame; let __nv = __old.wrapping_offset(((((((*(frame).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as isize); frame = __nv; __nv };
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
}

// source line 71
unsafe extern "C" fn util_parse_multi_link_ctrl(mut mlieseqpayload: *mut u8, mut mlieseqpayloadlen: u64, mut link_info: *mut *mut u8, mut link_info_len: *mut u64) -> u32 {
    let mut parsed_payload_len: u64 = 0 as u64;
    let mut mlcontrol: u16 = 0 as u16;
    let mut presence_bm: u16 = 0 as u16;
    let mut cinfo_len: u16 = (0 as u16);
    let mut exp_cinfo_len: u16 = (0 as u16);
    if (!(!(mlieseqpayload).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload pointer is NULL\0".as_ptr()) as *const u8), ((b"util_parse_multi_link_ctrl\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((mlieseqpayloadlen) != 0)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len is 0\0".as_ptr()) as *const u8), ((b"util_parse_multi_link_ctrl\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((mlieseqpayloadlen) < ((((2 as i32)) as u64))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len %zu < ML Control size %u\0".as_ptr()) as *const u8), ((b"util_parse_multi_link_ctrl\0".as_ptr()) as *const u8), mlieseqpayloadlen, (2 as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    parsed_payload_len = (0 as u64);
    qdf_mem_copy((((((&raw mut (mlcontrol))) as *mut u16)) as *mut core::ffi::c_void), ((mlieseqpayload) as *const core::ffi::c_void), (((2 as i32)) as u32));
    mlcontrol = mlcontrol;
    { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((2 as i32)) as u64)); parsed_payload_len = __nv; __nv };
    presence_bm = ((((((((mlcontrol) as i32)) >> (((4 as i32)) as u32))) & ((4095 as i32)))) as u16);
    if ((mlieseqpayloadlen) < (((parsed_payload_len).wrapping_add((((1 as i32)) as u64))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len %zu insufficient for common info length size %u after parsed payload len %zu.\0".as_ptr()) as *const u8), ((b"util_parse_multi_link_ctrl\0".as_ptr()) as *const u8), mlieseqpayloadlen, (1 as i32), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    cinfo_len = (((*((mlieseqpayload).wrapping_offset((parsed_payload_len) as isize)))) as u16);
    if ((((cinfo_len) as u64)) > (((mlieseqpayloadlen).wrapping_sub(parsed_payload_len)))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq common info len %u larger than ML seq payload len %zu after parsed payload len %zu.\0".as_ptr()) as *const u8), ((b"util_parse_multi_link_ctrl\0".as_ptr()) as *const u8), ((cinfo_len) as i32), mlieseqpayloadlen, parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((1 as i32)) as u64)); parsed_payload_len = __nv; __nv };
    if ((mlieseqpayloadlen) < (((parsed_payload_len).wrapping_add((((6 as i32)) as u64))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len %zu insufficient for MAC address size %u after parsed payload len %zu.\0".as_ptr()) as *const u8), ((b"util_parse_multi_link_ctrl\0".as_ptr()) as *const u8), mlieseqpayloadlen, (6 as i32), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((6 as i32)) as u64)); parsed_payload_len = __nv; __nv };
    if (((((presence_bm) as i32)) & ((((((1 as u64)) as u16)) as i32)))) != 0 {
        if ((mlieseqpayloadlen) < (((parsed_payload_len).wrapping_add((((1 as i32)) as u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len %zu insufficient for Link ID info size %u after parsed payload len %zu.\0".as_ptr()) as *const u8), ((b"util_parse_multi_link_ctrl\0".as_ptr()) as *const u8), mlieseqpayloadlen, (1 as i32), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((1 as i32)) as u64)); parsed_payload_len = __nv; __nv };
    }
    if (((((presence_bm) as i32)) & ((((((2 as u64)) as u16)) as i32)))) != 0 {
        if ((mlieseqpayloadlen) < (((parsed_payload_len).wrapping_add((((1 as i32)) as u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len %zu insufficient for BSS parameter change count size %u after parsed payload len %zu.\0".as_ptr()) as *const u8), ((b"util_parse_multi_link_ctrl\0".as_ptr()) as *const u8), mlieseqpayloadlen, (1 as i32), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((1 as i32)) as u64)); parsed_payload_len = __nv; __nv };
    }
    if (((((presence_bm) as i32)) & ((((((4 as u64)) as u16)) as i32)))) != 0 {
        if ((mlieseqpayloadlen) < (((parsed_payload_len).wrapping_add((((2 as i32)) as u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len %zu insufficient for Medium Sync Delay Info size %u after parsed payload len %zu.\0".as_ptr()) as *const u8), ((b"util_parse_multi_link_ctrl\0".as_ptr()) as *const u8), mlieseqpayloadlen, (2 as i32), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((2 as i32)) as u64)); parsed_payload_len = __nv; __nv };
    }
    if (((((presence_bm) as i32)) & ((((((8 as u64)) as u16)) as i32)))) != 0 {
        if ((mlieseqpayloadlen) < (((parsed_payload_len).wrapping_add((((2 as i32)) as u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len %zu insufficient for EML cap size %u after parsed payload len %zu.\0".as_ptr()) as *const u8), ((b"util_parse_multi_link_ctrl\0".as_ptr()) as *const u8), mlieseqpayloadlen, (2 as i32), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((2 as i32)) as u64)); parsed_payload_len = __nv; __nv };
    }
    if (((((presence_bm) as i32)) & ((((((16 as u64)) as u16)) as i32)))) != 0 {
        if ((mlieseqpayloadlen) < (((parsed_payload_len).wrapping_add((((2 as i32)) as u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len %zu insufficient for MLD cap size %u after parsed payload len %zu.\0".as_ptr()) as *const u8), ((b"util_parse_multi_link_ctrl\0".as_ptr()) as *const u8), mlieseqpayloadlen, (2 as i32), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((2 as i32)) as u64)); parsed_payload_len = __nv; __nv };
    }
    if (((((presence_bm) as i32)) & ((((((32 as u64)) as u16)) as i32)))) != 0 {
        if ((mlieseqpayloadlen) < (((parsed_payload_len).wrapping_add((((1 as i32)) as u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len %zu insufficient for MLD ID size %u after parsed payload len %zu.\0".as_ptr()) as *const u8), ((b"util_parse_multi_link_ctrl\0".as_ptr()) as *const u8), mlieseqpayloadlen, (1 as i32), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((1 as i32)) as u64)); parsed_payload_len = __nv; __nv };
    }
    if (((((presence_bm) as i32)) & ((((((64 as u64)) as u16)) as i32)))) != 0 {
        if ((mlieseqpayloadlen) < (((parsed_payload_len).wrapping_add((((2 as i32)) as u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len %zu insufficient for Ext MLD CAP OP size %u after parsed payload len %zu.\0".as_ptr()) as *const u8), ((b"util_parse_multi_link_ctrl\0".as_ptr()) as *const u8), mlieseqpayloadlen, (2 as i32), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((2 as i32)) as u64)); parsed_payload_len = __nv; __nv };
    }
    exp_cinfo_len = ((((parsed_payload_len).wrapping_sub((((2 as i32)) as u64)))) as u16);
    if ((((cinfo_len) as i32)) >= (((exp_cinfo_len) as i32))) {
        { let __old = parsed_payload_len; let __nv = __old.wrapping_add(((((((cinfo_len) as i32)).wrapping_sub(((exp_cinfo_len) as i32)))) as u64)); parsed_payload_len = __nv; __nv };
        __qdf_trace_noop((((143 as i32)) as u32), ((b"ML seq common info len %u, parsed payload length %zu, expected common info len %u\0".as_ptr()) as *const u8), ((cinfo_len) as i32), parsed_payload_len, ((exp_cinfo_len) as i32));
    } else {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq common info len %u doesn't match with expected common info len %u\0".as_ptr()) as *const u8), ((b"util_parse_multi_link_ctrl\0".as_ptr()) as *const u8), ((cinfo_len) as i32), ((exp_cinfo_len) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    if !(link_info_len).is_null() {
        (*(link_info_len)) = ((mlieseqpayloadlen).wrapping_sub(parsed_payload_len));
        __qdf_trace_noop((((143 as i32)) as u32), ((b"link_info_len:%zu, parsed_payload_len:%zu\0".as_ptr()) as *const u8), (*(link_info_len)), parsed_payload_len);
    }
    if ((mlieseqpayloadlen) == (parsed_payload_len)) {
        if !(link_info).is_null() {
            (*(link_info)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
        return (0 as u32);
    }
    if !(link_info).is_null() {
        (*(link_info)) = (mlieseqpayload).wrapping_offset((parsed_payload_len) as isize);
    }
    return (0 as u32);
}

// source line 292
unsafe extern "C" fn util_parse_prv_multi_link_ctrl(mut mlieseqpayload: *mut u8, mut mlieseqpayloadlen: u64, mut link_info: *mut *mut u8, mut link_info_len: *mut u64) -> u32 {
    let mut parsed_payload_len: u64 = 0 as u64;
    let mut mlcontrol: u16 = 0 as u16;
    let mut presence_bm: u16 = 0 as u16;
    let mut cinfo_len: u16 = 0 as u16;
    let mut parsed_cinfo_len: u64 = 0 as u64;
    if (!(!(mlieseqpayload).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload pointer is NULL\0".as_ptr()) as *const u8), ((b"util_parse_prv_multi_link_ctrl\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((mlieseqpayloadlen) != 0)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len is 0\0".as_ptr()) as *const u8), ((b"util_parse_prv_multi_link_ctrl\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((mlieseqpayloadlen) < ((((2 as i32)) as u64))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len %zu < ML Control size %u\0".as_ptr()) as *const u8), ((b"util_parse_prv_multi_link_ctrl\0".as_ptr()) as *const u8), mlieseqpayloadlen, (2 as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    parsed_payload_len = (0 as u64);
    qdf_mem_copy((((((&raw mut (mlcontrol))) as *mut u16)) as *mut core::ffi::c_void), ((mlieseqpayload) as *const core::ffi::c_void), (((2 as i32)) as u32));
    mlcontrol = mlcontrol;
    { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((2 as i32)) as u64)); parsed_payload_len = __nv; __nv };
    presence_bm = ((((((((mlcontrol) as i32)) >> (((4 as i32)) as u32))) & ((4095 as i32)))) as u16);
    if ((mlieseqpayloadlen) < (((parsed_payload_len).wrapping_add((((1 as i32)) as u64))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len %zu insufficient for common info length size %u after parsed payload len %zu.\0".as_ptr()) as *const u8), ((b"util_parse_prv_multi_link_ctrl\0".as_ptr()) as *const u8), mlieseqpayloadlen, (1 as i32), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    cinfo_len = (((*((mlieseqpayload).wrapping_offset((parsed_payload_len) as isize)))) as u16);
    { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((1 as i32)) as u64)); parsed_payload_len = __nv; __nv };
    parsed_cinfo_len = (((1 as i32)) as u64);
    if (((((presence_bm) as i32)) & ((((((1 as u64)) as u16)) as i32)))) != 0 {
        if ((mlieseqpayloadlen) < (((parsed_payload_len).wrapping_add((((1 as i32)) as u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len %zu insufficient for MLD ID size %u after parsed payload len %zu.\0".as_ptr()) as *const u8), ((b"util_parse_prv_multi_link_ctrl\0".as_ptr()) as *const u8), mlieseqpayloadlen, (1 as i32), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        if ((((cinfo_len) as u64)) < (((parsed_cinfo_len).wrapping_add((((1 as i32)) as u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Indicated ML Common Info len %u insufficient for MLD ID size %u after parsed ML Common Info len %zu.\0".as_ptr()) as *const u8), ((b"util_parse_prv_multi_link_ctrl\0".as_ptr()) as *const u8), ((cinfo_len) as i32), (1 as i32), parsed_cinfo_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((1 as i32)) as u64)); parsed_payload_len = __nv; __nv };
        { let __old = parsed_cinfo_len; let __nv = __old.wrapping_add((((1 as i32)) as u64)); parsed_cinfo_len = __nv; __nv };
    }
    if ((((cinfo_len) as u64)) > (parsed_cinfo_len)) {
        __qdf_trace_noop_ret((((143 as i32)) as u32), ((b"Indicated ML Common Info len %u > expected ML Common Info len %zu.\0".as_ptr()) as *const u8), ((cinfo_len) as i32), parsed_cinfo_len);
        if ((mlieseqpayloadlen) < (((parsed_payload_len).wrapping_add(((((cinfo_len) as u64)).wrapping_sub(parsed_cinfo_len)))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len %zu octets insufficient for unrecognized ML Common Info subfield(s) len %zu after parsed payload len %zu.\0".as_ptr()) as *const u8), ((b"util_parse_prv_multi_link_ctrl\0".as_ptr()) as *const u8), mlieseqpayloadlen, ((((cinfo_len) as u64)).wrapping_sub(parsed_cinfo_len)), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        __qdf_trace_noop_ret((((143 as i32)) as u32), ((b"Skipping unrecognized ML Common Info subfield(s) len %zu.\0".as_ptr()) as *const u8), ((((cinfo_len) as u64)).wrapping_sub(parsed_cinfo_len)));
        { let __old = parsed_payload_len; let __nv = __old.wrapping_add(((((cinfo_len) as u64)).wrapping_sub(parsed_cinfo_len))); parsed_payload_len = __nv; __nv };
    }
    if !(link_info_len).is_null() {
        (*(link_info_len)) = ((mlieseqpayloadlen).wrapping_sub(parsed_payload_len));
        __qdf_trace_noop((((143 as i32)) as u32), ((b"link_info_len:%zu, parsed_payload_len:%zu\0".as_ptr()) as *const u8), (*(link_info_len)), parsed_payload_len);
    }
    if ((mlieseqpayloadlen) == (parsed_payload_len)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"No Link Info field present\0".as_ptr()) as *const u8));
        if !(link_info).is_null() {
            (*(link_info)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
        return (0 as u32);
    }
    if !(link_info).is_null() {
        (*(link_info)) = (mlieseqpayload).wrapping_offset((parsed_payload_len) as isize);
    }
    return (0 as u32);
}

// source line 431
unsafe extern "C" fn util_parse_bvmlie_perstaprofile_stactrl(mut subelempayload: *mut u8, mut subelempayloadlen: u64, mut linkid: *mut u8, mut beaconinterval: *mut u16, mut is_beaconinterval_valid: *mut bool, mut tsfoffset: *mut u64, mut is_tsfoffset_valid: *mut bool, mut is_complete_profile: *mut bool, mut is_macaddr_valid: *mut bool, mut macaddr: *mut qdf_mac_addr, mut is_staprof_reqd: bool, mut staprof: *mut *mut u8, mut staprof_len: *mut u64, mut nstr_info: *mut mlo_nstr_info, mut is_nstrlp_present: *mut bool) -> u32 {
    let mut parsed_payload_len: u64 = (0 as u64);
    let mut sta_info_len: u64 = 0 as u64;
    let mut parsed_sta_info_len: u64 = 0 as u64;
    let mut stacontrol: u16 = 0 as u16;
    let mut completeprofile: u8 = 0 as u8;
    let mut nstrlppresent: u8 = 0 as u8;
    let mut nstrbmsz: u32 = 0 as u32;
    let mut nstrlpoffset: u64 = (0 as u64);
    let mut link_id: u8 = 0 as u8;
    if (!(!(subelempayload).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pointer to subelement payload is NULL\0".as_ptr()) as *const u8), ((b"util_parse_bvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((subelempayloadlen) != 0)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of subelement payload is zero\0".as_ptr()) as *const u8), ((b"util_parse_bvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((subelempayloadlen) < ((((2 as i32)) as u64))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Subelement payload length %zu octets is smaller than STA control field of per-STA profile subelement %u octets\0".as_ptr()) as *const u8), ((b"util_parse_bvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), subelempayloadlen, (2 as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    parsed_payload_len = (0 as u64);
    qdf_mem_copy((((((&raw mut (stacontrol))) as *mut u16)) as *mut core::ffi::c_void), ((subelempayload) as *const core::ffi::c_void), (((2 as i32)) as u32));
    stacontrol = stacontrol;
    { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((2 as i32)) as u64)); parsed_payload_len = __nv; __nv };
    link_id = ((((((stacontrol) as i32)) & ((15 as i32)))) as u8);
    if !(linkid).is_null() {
        (*(linkid)) = link_id;
    }
    completeprofile = ((((((((stacontrol) as i32)) >> (((4 as i32)) as u32))) & ((1 as i32)))) as u8);
    if (((((completeprofile) as i32)) != 0) && (!(is_complete_profile).is_null())) {
        (*(is_complete_profile)) = ((1 as i32)) != 0;
    }
    if ((subelempayloadlen) < (((parsed_payload_len).wrapping_add((((1 as i32)) as u64))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of subelement payload %zu octets not sufficient to contain STA Info Length of size %u octets after parsed payload length of %zu octets.\0".as_ptr()) as *const u8), ((b"util_parse_bvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), subelempayloadlen, (1 as i32), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    sta_info_len = (((*((subelempayload).wrapping_offset((parsed_payload_len) as isize)))) as u64);
    { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((1 as i32)) as u64)); parsed_payload_len = __nv; __nv };
    parsed_sta_info_len = (((1 as i32)) as u64);
    if !(is_macaddr_valid).is_null() {
        (*(is_macaddr_valid)) = ((0 as i32)) != 0;
    }
    if (((((((stacontrol) as i32)) >> (((5 as i32)) as u32))) & ((1 as i32)))) != 0 {
        if ((subelempayloadlen) < (((parsed_payload_len).wrapping_add((((6 as i32)) as u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of subelement payload %zu octets not sufficient to contain MAC address of size %u octets after parsed payload length of %zu octets.\0".as_ptr()) as *const u8), ((b"util_parse_bvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), subelempayloadlen, (6 as i32), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        if ((sta_info_len) < (((parsed_sta_info_len).wrapping_add((((6 as i32)) as u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STA Info len %zu octets not sufficient to contain MAC address of size %u octets after parsed STA Info %zu octets.\0".as_ptr()) as *const u8), ((b"util_parse_bvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), sta_info_len, (6 as i32), parsed_sta_info_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        if !(macaddr).is_null() {
            qdf_mem_copy((((((&raw mut (*(macaddr)).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((subelempayload).wrapping_offset((parsed_payload_len) as isize)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            __qdf_trace_noop((((143 as i32)) as u32), ((b"Copied MAC address: %pM\0".as_ptr()) as *const u8), (((&raw mut (*(macaddr)).bytes)) as *mut u8));
            if !(is_macaddr_valid).is_null() {
                (*(is_macaddr_valid)) = ((1 as i32)) != 0;
            }
        }
        { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((6 as i32)) as u64)); parsed_payload_len = __nv; __nv };
        { let __old = parsed_sta_info_len; let __nv = __old.wrapping_add((((6 as i32)) as u64)); parsed_sta_info_len = __nv; __nv };
    }
    if (((((((stacontrol) as i32)) >> (((6 as i32)) as u32))) & ((1 as i32)))) != 0 {
        if ((subelempayloadlen) < (((parsed_payload_len).wrapping_add((((2 as i32)) as u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of subelement payload %zu octets not sufficient to contain Beacon Interval of size %u octets after parsed payload length of %zu octets.\0".as_ptr()) as *const u8), ((b"util_parse_bvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), subelempayloadlen, (2 as i32), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        if ((sta_info_len) < (((parsed_sta_info_len).wrapping_add((((2 as i32)) as u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STA Info len %zu octets not sufficient to contain Beacon Interval of size %u octets after parsed STA Info %zu octets.\0".as_ptr()) as *const u8), ((b"util_parse_bvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), sta_info_len, (2 as i32), parsed_sta_info_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        if !(beaconinterval).is_null() {
            qdf_mem_copy(((beaconinterval) as *mut core::ffi::c_void), (((subelempayload).wrapping_offset((parsed_payload_len) as isize)) as *const core::ffi::c_void), (((2 as i32)) as u32));
            (*(beaconinterval)) = (*(beaconinterval));
            if !(is_beaconinterval_valid).is_null() {
                (*(is_beaconinterval_valid)) = ((1 as i32)) != 0;
            }
        }
        { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((2 as i32)) as u64)); parsed_payload_len = __nv; __nv };
        { let __old = parsed_sta_info_len; let __nv = __old.wrapping_add((((2 as i32)) as u64)); parsed_sta_info_len = __nv; __nv };
    }
    if (((((((stacontrol) as i32)) >> (((7 as i32)) as u32))) & ((1 as i32)))) != 0 {
        if (!((completeprofile) != 0)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TSF offset is expected only for complete profiles\0".as_ptr()) as *const u8), ((b"util_parse_bvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        if ((subelempayloadlen) < (((parsed_payload_len).wrapping_add((((8 as i32)) as u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of subelement payload %zu octets not sufficient to contain TSF Offset of size %u octets after parsed payload length of %zu octets.\0".as_ptr()) as *const u8), ((b"util_parse_bvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), subelempayloadlen, (8 as i32), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        if ((sta_info_len) < (((parsed_sta_info_len).wrapping_add((((8 as i32)) as u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STA Info len %zu octets not sufficient to contain TSF Offset of size %u octets after parsed STA Info %zu octets.\0".as_ptr()) as *const u8), ((b"util_parse_bvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), sta_info_len, (8 as i32), parsed_sta_info_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        if !(tsfoffset).is_null() {
            qdf_mem_copy(((tsfoffset) as *mut core::ffi::c_void), (((subelempayload).wrapping_offset((parsed_payload_len) as isize)) as *const core::ffi::c_void), (((8 as i32)) as u32));
            (*(tsfoffset)) = (*(tsfoffset));
            if !(is_tsfoffset_valid).is_null() {
                (*(is_tsfoffset_valid)) = ((1 as i32)) != 0;
            }
        }
        { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((8 as i32)) as u64)); parsed_payload_len = __nv; __nv };
        { let __old = parsed_sta_info_len; let __nv = __old.wrapping_add((((8 as i32)) as u64)); parsed_sta_info_len = __nv; __nv };
    }
    if (((((((stacontrol) as i32)) >> (((8 as i32)) as u32))) & ((1 as i32)))) != 0 {
        if ((subelempayloadlen) < (((parsed_payload_len).wrapping_add((2u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of subelement payload %zu octets not sufficient to contain DTIM Info of size %zu octets after parsed payload length of %zu octets.\0".as_ptr()) as *const u8), ((b"util_parse_bvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), subelempayloadlen, (2u64), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        if ((sta_info_len) < (((parsed_sta_info_len).wrapping_add((2u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STA Info len %zu octets not sufficient to contain DTIM Info of size %zu octets after parsed STA Info %zu octets.\0".as_ptr()) as *const u8), ((b"util_parse_bvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), sta_info_len, (2u64), parsed_sta_info_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        { let __old = parsed_payload_len; let __nv = __old.wrapping_add((2u64)); parsed_payload_len = __nv; __nv };
        { let __old = parsed_sta_info_len; let __nv = __old.wrapping_add((2u64)); parsed_sta_info_len = __nv; __nv };
    }
    nstrlppresent = ((((((((stacontrol) as i32)) >> (((9 as i32)) as u32))) & ((1 as i32)))) as u8);
    if (((((completeprofile) as i32)) != 0) && ((((nstrlppresent) as i32)) != 0)) {
        nstrlpoffset = parsed_payload_len;
        nstrbmsz = ((((((((stacontrol) as i32)) >> (((10 as i32)) as u32))) & ((1 as i32)))) as u32);
        if ((nstrbmsz) == ((0 as u32))) {
            if ((subelempayloadlen) < (((parsed_payload_len).wrapping_add((((1 as i32)) as u64))))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of subelement payload %zu octets not sufficient to contain NTSR Bitmap of size 1 octet after parsed payload length of %zu octets.\0".as_ptr()) as *const u8), ((b"util_parse_bvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), subelempayloadlen, parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((27 as i32)) as u32);
            }
            if ((sta_info_len) < (((parsed_sta_info_len).wrapping_add((((1 as i32)) as u64))))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STA Info len %zu octets not sufficient to contain NTSR Bitmap of size 1 octet after parsed STA Info %zu octets.\0".as_ptr()) as *const u8), ((b"util_parse_bvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), sta_info_len, parsed_sta_info_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((27 as i32)) as u32);
            }
            { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((1 as i32)) as u64)); parsed_payload_len = __nv; __nv };
            { let __old = parsed_sta_info_len; let __nv = __old.wrapping_add((((1 as i32)) as u64)); parsed_sta_info_len = __nv; __nv };
        } else {
            if ((nstrbmsz) == ((((1 as i32)) as u32))) {
                if ((subelempayloadlen) < (((parsed_payload_len).wrapping_add((((2 as i32)) as u64))))) {
                    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of subelement payload %zu octets not sufficient to contain NTSR Bitmap  of size 2 octets after parsed payload length of %zu octets.\0".as_ptr()) as *const u8), ((b"util_parse_bvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), subelempayloadlen, parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                    return (((27 as i32)) as u32);
                }
                if ((sta_info_len) < (((parsed_sta_info_len).wrapping_add((((2 as i32)) as u64))))) {
                    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STA Info len %zu octets not sufficient to contain NTSR Bitmap of size 2 octets after parsed STA Info %zu octets.\0".as_ptr()) as *const u8), ((b"util_parse_bvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), sta_info_len, parsed_sta_info_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                    return (((27 as i32)) as u32);
                }
                { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((2 as i32)) as u64)); parsed_payload_len = __nv; __nv };
                { let __old = parsed_sta_info_len; let __nv = __old.wrapping_add((((2 as i32)) as u64)); parsed_sta_info_len = __nv; __nv };
            } else {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid NSTR Bitmap size %u\0".as_ptr()) as *const u8), ((b"util_parse_bvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), nstrbmsz);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((27 as i32)) as u32);
            }
        }
        if !(nstr_info).is_null() {
            (*(nstr_info)).nstr_lp_present = (nstrlppresent) != 0;
            (*(nstr_info)).nstr_bmp_size = ((nstrbmsz) as u8);
            (*(is_nstrlp_present)) = ((1 as i32)) != 0;
            (*(nstr_info)).link_id = link_id;
            if ((nstrbmsz) == ((0 as u32))) {
                (*(nstr_info)).nstr_lp_bitmap = (((*((subelempayload).wrapping_offset((nstrlpoffset) as isize)))) as u16);
            } else {
                if ((nstrbmsz) == ((((1 as i32)) as u32))) {
                    (*(nstr_info)).nstr_lp_bitmap = (*((((subelempayload).wrapping_offset((nstrlpoffset) as isize)) as *mut u16)));
                }
            }
        }
    }
    if (((((((stacontrol) as i32)) >> (((11 as i32)) as u32))) & ((1 as i32)))) != 0 {
        if ((subelempayloadlen) < (((parsed_payload_len).wrapping_add((((1 as i32)) as u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of subelement payload %zu octets not sufficient to contain BSS Parameters Change Count of size %u octets after parsed payload length of %zu octets.\0".as_ptr()) as *const u8), ((b"util_parse_bvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), subelempayloadlen, (1 as i32), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        if ((sta_info_len) < (((parsed_sta_info_len).wrapping_add((((1 as i32)) as u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STA Info len %zu octets not sufficient to contain BSS Parameters Change Count of size %u octets after parsed STA Info %zu octets.\0".as_ptr()) as *const u8), ((b"util_parse_bvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), sta_info_len, (1 as i32), parsed_sta_info_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((1 as i32)) as u64)); parsed_payload_len = __nv; __nv };
        { let __old = parsed_sta_info_len; let __nv = __old.wrapping_add((((1 as i32)) as u64)); parsed_sta_info_len = __nv; __nv };
    }
    if (!(is_staprof_reqd)) {
        return (0 as u32);
    }
    if ((sta_info_len) > (parsed_sta_info_len)) {
        __qdf_trace_noop_ret((((143 as i32)) as u32), ((b"STA Info len %zu octets > expected val %zu octets.\0".as_ptr()) as *const u8), sta_info_len, parsed_sta_info_len);
        if ((subelempayloadlen) < (((parsed_payload_len).wrapping_add(((sta_info_len).wrapping_sub(parsed_sta_info_len)))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Subelement payload len %zu octets insufficient for unrecognized subfield(s) len %zu octets after parsed payload len %zu octets.\0".as_ptr()) as *const u8), ((b"util_parse_bvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), subelempayloadlen, ((sta_info_len).wrapping_sub(parsed_sta_info_len)), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        __qdf_trace_noop_ret((((143 as i32)) as u32), ((b"Skipping unrecognized STA Info subfield(s) len %zu octets.\0".as_ptr()) as *const u8), ((sta_info_len).wrapping_sub(parsed_sta_info_len)));
        { let __old = parsed_payload_len; let __nv = __old.wrapping_add(((sta_info_len).wrapping_sub(parsed_sta_info_len))); parsed_payload_len = __nv; __nv };
    }
    if ((subelempayloadlen) == (parsed_payload_len)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Subelement payload length %zu == parsed payload length %zu. Unable to get STA profile.\0".as_ptr()) as *const u8), ((b"util_parse_bvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), subelempayloadlen, parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    if !(staprof_len).is_null() {
        (*(staprof_len)) = ((subelempayloadlen).wrapping_sub(parsed_payload_len));
    }
    if !(staprof).is_null() {
        (*(staprof)) = (subelempayload).wrapping_offset((parsed_payload_len) as isize);
    }
    return (0 as u32);
}

// source line 833
unsafe extern "C" fn util_parse_prvmlie_perstaprofile_stactrl(mut subelempayload: *mut u8, mut subelempayloadlen: u64, mut linkid: *mut u8, mut is_staprof_reqd: bool, mut staprof: *mut *mut u8, mut staprof_len: *mut u64) -> u32 {
    let mut parsed_payload_len: u64 = (0 as u64);
    let mut stacontrol: u16 = 0 as u16;
    let mut completeprofile: u8 = 0 as u8;
    if (!(!(subelempayload).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pointer to subelement payload is NULL\0".as_ptr()) as *const u8), ((b"util_parse_prvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((subelempayloadlen) != 0)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of subelement payload is zero\0".as_ptr()) as *const u8), ((b"util_parse_prvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((subelempayloadlen) < ((((2 as i32)) as u64))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Subelement payload length %zu octets is smaller than STA control field of per-STA profile subelement %u octets\0".as_ptr()) as *const u8), ((b"util_parse_prvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), subelempayloadlen, (2 as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    parsed_payload_len = (0 as u64);
    qdf_mem_copy((((((&raw mut (stacontrol))) as *mut u16)) as *mut core::ffi::c_void), ((subelempayload) as *const core::ffi::c_void), (((2 as i32)) as u32));
    stacontrol = stacontrol;
    { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((2 as i32)) as u64)); parsed_payload_len = __nv; __nv };
    if !(linkid).is_null() {
        (*(linkid)) = ((((((stacontrol) as i32)) & ((15 as i32)))) as u8);
    }
    completeprofile = ((((((((stacontrol) as i32)) >> (((4 as i32)) as u32))) & ((1 as i32)))) as u8);
    if (!(is_staprof_reqd)) {
        return (0 as u32);
    }
    if ((subelempayloadlen) == (parsed_payload_len)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Subelement payload length %zu == parsed payload length %zu. Unable to get STA profile.\0".as_ptr()) as *const u8), ((b"util_parse_prvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), subelempayloadlen, parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    if !(staprof_len).is_null() {
        (*(staprof_len)) = ((subelempayloadlen).wrapping_sub(parsed_payload_len));
    }
    if !(staprof).is_null() {
        (*(staprof)) = (subelempayload).wrapping_offset((parsed_payload_len) as isize);
    }
    return (0 as u32);
}

// source line 918
unsafe extern "C" fn util_get_successorfrag(mut currie: *mut u8, mut frame: *mut u8, mut len: u64) -> *mut u8 {
    let mut nextie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (((((!(!(currie).is_null()))) || ((!(!(frame).is_null()))))) || ((!((len) != 0)))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if (((currie).wrapping_offset(((2 as i32)) as isize)) > ((frame).wrapping_offset((len) as isize))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if (((((currie).wrapping_offset(((2 as i32)) as isize)).wrapping_offset(((((*(currie).wrapping_offset(((1 as i32)) as isize))) as i32)) as isize)).wrapping_offset(((2 as i32)) as isize)) > ((frame).wrapping_offset((len) as isize))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    nextie = ((currie).wrapping_offset(((((*(currie).wrapping_offset(((1 as i32)) as isize))) as i32)) as isize)).wrapping_offset(((2 as i32)) as isize);
    if ((((nextie).wrapping_offset(((2 as i32)) as isize)).wrapping_offset(((((*(nextie).wrapping_offset(((1 as i32)) as isize))) as i32)) as isize)) > ((frame).wrapping_offset((len) as isize))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if (((((*(nextie).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((242 as i32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    return nextie;
}

// source line 950
unsafe extern "C" fn util_parse_partner_info_from_linkinfo(mut linkinfo: *mut u8, mut linkinfo_len: u64, mut partner_info: *mut mlo_partner_info, mut subtype: u8) -> u32 {
    let mut linkid: u8 = 0 as u8;
    let mut macaddr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut nstr_info: mlo_nstr_info = { let mut __init: mlo_nstr_info = core::mem::zeroed();
__init.link_id = (0 as u8);
__init };
    let mut is_macaddr_valid: bool = false;
    let mut linkinfo_currpos: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut linkinfo_remlen: u64 = 0 as u64;
    let mut is_subelemfragseq: bool = false;
    let mut subelemid: u8 = 0 as u8;
    let mut subelemseqtotallen: u64 = 0 as u64;
    let mut subelemseqpayloadlen: u64 = 0 as u64;
    let mut defragpayload_len: u64 = 0 as u64;
    let mut ret: u32 = 0 as u32;
    let mut is_nstrlp_present: bool = ((0 as i32)) != 0;
    let mut sta_prof_currpos: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sta_prof_remlen: u64 = 0 as u64;
    if (!(!(linkinfo).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: linkinfo is NULL\0".as_ptr()) as *const u8), ((b"util_parse_partner_info_from_linkinfo\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((linkinfo_len) != 0)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: linkinfo_len is zero\0".as_ptr()) as *const u8), ((b"util_parse_partner_info_from_linkinfo\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(partner_info).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML partner info is NULL\0".as_ptr()) as *const u8), ((b"util_parse_partner_info_from_linkinfo\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(partner_info)).num_partner_links = (0 as u8);
    linkinfo_currpos = linkinfo;
    linkinfo_remlen = linkinfo_len;
    '__kf_loop_1: while (linkinfo_remlen) != 0 {
        if ((linkinfo_remlen) < ((2u64))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Remaining length in link info %zu octets is smaller than subelement header length %zu octets\0".as_ptr()) as *const u8), ((b"util_parse_partner_info_from_linkinfo\0".as_ptr()) as *const u8), linkinfo_remlen, (2u64));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        subelemid = (*(linkinfo_currpos).wrapping_offset(((0 as i32)) as isize));
        is_subelemfragseq = ((0 as i32)) != 0;
        subelemseqtotallen = (0 as u64);
        subelemseqpayloadlen = (0 as u64);
        ret = wlan_get_subelem_fragseq_info((((254 as i32)) as u8), linkinfo_currpos, linkinfo_remlen, (((&raw mut (is_subelemfragseq))) as *mut bool), (((&raw mut (subelemseqtotallen))) as *mut u64), (((&raw mut (subelemseqpayloadlen))) as *mut u64));
        if (((0 as u32)) != (ret)) {
            return ret;
        }
        if is_subelemfragseq {
            if (!((subelemseqpayloadlen) != 0)) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Subelement fragment sequence payload is reported as 0, investigate\0".as_ptr()) as *const u8), ((b"util_parse_partner_info_from_linkinfo\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((16 as i32)) as u32);
            }
            __qdf_trace_noop((((143 as i32)) as u32), ((b"Subelement fragment sequence found with payload len %zu\0".as_ptr()) as *const u8), subelemseqpayloadlen);
            ret = wlan_defrag_subelem_fragseq(((1 as i32)) != 0, (((254 as i32)) as u8), linkinfo_currpos, linkinfo_remlen, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (0 as u64), (((&raw mut (defragpayload_len))) as *mut u64));
            if (((0 as u32)) != (ret)) {
                return ret;
            }
            if ((defragpayload_len) != (subelemseqpayloadlen)) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of defragmented payload %zu octets is not equal to length of subelement fragment sequence payload %zu octets\0".as_ptr()) as *const u8), ((b"util_parse_partner_info_from_linkinfo\0".as_ptr()) as *const u8), defragpayload_len, subelemseqpayloadlen);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((16 as i32)) as u32);
            }
            { let __old = linkinfo_remlen; let __nv = __old.wrapping_sub(((((subelemseqtotallen).wrapping_sub(subelemseqpayloadlen))).wrapping_sub((2u64)))); linkinfo_remlen = __nv; __nv };
        } else {
            if ((linkinfo_remlen) < ((((2u64)).wrapping_add((((*(linkinfo_currpos).wrapping_offset(((1 as i32)) as isize))) as u64))))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Remaining length in link info %zu octets is smaller than total size of current subelement %zu octets\0".as_ptr()) as *const u8), ((b"util_parse_partner_info_from_linkinfo\0".as_ptr()) as *const u8), linkinfo_remlen, (((2u64)).wrapping_add((((*(linkinfo_currpos).wrapping_offset(((1 as i32)) as isize))) as u64))));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((27 as i32)) as u32);
            }
            subelemseqpayloadlen = (((*(linkinfo_currpos).wrapping_offset(((1 as i32)) as isize))) as u64);
        }
        if ((((subelemid) as i32)) == ((0 as i32))) {
            is_macaddr_valid = ((0 as i32)) != 0;
            sta_prof_remlen = (0 as u64);
            sta_prof_currpos = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            ret = util_parse_bvmlie_perstaprofile_stactrl((linkinfo_currpos).wrapping_offset(((2u64)) as isize), subelemseqpayloadlen, (((&raw mut (linkid))) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), (((&raw mut (is_macaddr_valid))) as *mut bool), (((&raw mut (macaddr))) as *mut qdf_mac_addr), ((1 as i32)) != 0, (((&raw mut (sta_prof_currpos))) as *mut *mut u8), (((&raw mut (sta_prof_remlen))) as *mut u64), (((&raw mut (nstr_info))) as *mut mlo_nstr_info), (((&raw mut (is_nstrlp_present))) as *mut bool));
            if (((0 as u32)) != (ret)) {
                return ret;
            }
            if is_nstrlp_present {
                if (((((*(partner_info)).num_nstr_info_links) as u64)) >= ((2 as u64))) {
                    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient size %zu of array for nstr link info\0".as_ptr()) as *const u8), ((b"util_parse_partner_info_from_linkinfo\0".as_ptr()) as *const u8), (2 as u64));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                    return (((2 as i32)) as u32);
                }
                qdf_mem_copy((((((((((&raw mut (*(partner_info)).nstr_info)) as *mut mlo_nstr_info)).wrapping_offset(((*(partner_info)).num_nstr_info_links) as isize))) as *mut mlo_nstr_info)) as *mut core::ffi::c_void), (((((&raw mut (nstr_info))) as *mut mlo_nstr_info)) as *const core::ffi::c_void), (((6u64)) as u32));
                { let __lp = ((&raw mut (*(partner_info)).num_nstr_info_links)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                is_nstrlp_present = ((0 as i32)) != 0;
            }
            if is_macaddr_valid {
                if (((((*(partner_info)).num_partner_links) as u64)) >= ((3 as u64))) {
                    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient size %zu of array for partner link info\0".as_ptr()) as *const u8), ((b"util_parse_partner_info_from_linkinfo\0".as_ptr()) as *const u8), (3 as u64));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                    return (((2 as i32)) as u32);
                }
                ((*((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset(((*(partner_info)).num_partner_links) as isize))).link_id = linkid;
                qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset(((*(partner_info)).num_partner_links) as isize))).link_addr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (macaddr))) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6u64)) as u32));
                if ((((subtype) as i32)) == ((1 as i32))) {
                    if ((sta_prof_remlen) < ((((4 as i32)) as u64))) {
                        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Remaining length of STA profile %zu octets is less than length of Capability Info + length of Status Code %u\0".as_ptr()) as *const u8), ((b"util_parse_partner_info_from_linkinfo\0".as_ptr()) as *const u8), sta_prof_remlen, (4 as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                        return (((27 as i32)) as u32);
                    }
                    qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset(((*(partner_info)).num_partner_links) as isize))).link_status_code)) as *mut u32)) as *mut core::ffi::c_void), (((sta_prof_currpos).wrapping_offset(((2 as i32)) as isize)) as *const core::ffi::c_void), (((2 as i32)) as u32));
                    __qdf_trace_noop((((143 as i32)) as u32), ((b"partner link status code %d\0".as_ptr()) as *const u8), ((*((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset(((*(partner_info)).num_partner_links) as isize))).link_status_code);
                }
                { let __lp = ((&raw mut (*(partner_info)).num_partner_links)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } else {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: MAC address not found in STA Info field of per-STA profile with link ID %u\0".as_ptr()) as *const u8), ((b"util_parse_partner_info_from_linkinfo\0".as_ptr()) as *const u8), ((linkid) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            }
        }
        { let __old = linkinfo_remlen; let __nv = __old.wrapping_sub((((2u64)).wrapping_add(subelemseqpayloadlen))); linkinfo_remlen = __nv; __nv };
        { let __old = linkinfo_currpos; let __nv = __old.wrapping_offset(((((2u64)).wrapping_add(subelemseqpayloadlen))) as isize); linkinfo_currpos = __nv; __nv };
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Number of ML partner links found=%u\0".as_ptr()) as *const u8), (((*(partner_info)).num_partner_links) as i32));
    return (0 as u32);
}

// source line 1158
unsafe extern "C" fn util_parse_probereq_info_from_linkinfo(mut linkinfo: *mut u8, mut linkinfo_len: u64, mut probereq_info: *mut mlo_probereq_info) -> u32 {
    let mut linkid: u8 = 0 as u8;
    let mut linkinfo_currpos: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut linkinfo_remlen: u64 = 0 as u64;
    let mut is_subelemfragseq: bool = false;
    let mut subelemid: u8 = 0 as u8;
    let mut subelemseqtotallen: u64 = 0 as u64;
    let mut subelemseqpayloadlen: u64 = 0 as u64;
    let mut defragpayload_len: u64 = 0 as u64;
    let mut ret: u32 = 0 as u32;
    if (!(!(linkinfo).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: linkinfo is NULL\0".as_ptr()) as *const u8), ((b"util_parse_probereq_info_from_linkinfo\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((linkinfo_len) != 0)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: linkinfo_len is zero\0".as_ptr()) as *const u8), ((b"util_parse_probereq_info_from_linkinfo\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(probereq_info).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML probe req info is NULL\0".as_ptr()) as *const u8), ((b"util_parse_probereq_info_from_linkinfo\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(probereq_info)).num_links = (0 as u8);
    linkinfo_currpos = linkinfo;
    linkinfo_remlen = linkinfo_len;
    '__kf_loop_1: while (linkinfo_remlen) != 0 {
        if ((linkinfo_remlen) < ((2u64))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Remaining length in link info %zu octets is smaller than subelement header length %zu octets\0".as_ptr()) as *const u8), ((b"util_parse_probereq_info_from_linkinfo\0".as_ptr()) as *const u8), linkinfo_remlen, (2u64));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        subelemid = (*(linkinfo_currpos).wrapping_offset(((0 as i32)) as isize));
        is_subelemfragseq = ((0 as i32)) != 0;
        subelemseqtotallen = (0 as u64);
        subelemseqpayloadlen = (0 as u64);
        ret = wlan_get_subelem_fragseq_info((((254 as i32)) as u8), linkinfo_currpos, linkinfo_remlen, (((&raw mut (is_subelemfragseq))) as *mut bool), (((&raw mut (subelemseqtotallen))) as *mut u64), (((&raw mut (subelemseqpayloadlen))) as *mut u64));
        if (((0 as u32)) != (ret)) {
            return ret;
        }
        if is_subelemfragseq {
            if (!((subelemseqpayloadlen) != 0)) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Subelement fragment sequence payload is reported as 0, investigate\0".as_ptr()) as *const u8), ((b"util_parse_probereq_info_from_linkinfo\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((16 as i32)) as u32);
            }
            __qdf_trace_noop((((143 as i32)) as u32), ((b"Subelement fragment sequence found with payload len %zu\0".as_ptr()) as *const u8), subelemseqpayloadlen);
            ret = wlan_defrag_subelem_fragseq(((1 as i32)) != 0, (((254 as i32)) as u8), linkinfo_currpos, linkinfo_remlen, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (0 as u64), (((&raw mut (defragpayload_len))) as *mut u64));
            if (((0 as u32)) != (ret)) {
                return ret;
            }
            if ((defragpayload_len) != (subelemseqpayloadlen)) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of defragmented payload %zu octets is not equal to length of subelement fragment sequence payload %zu octets\0".as_ptr()) as *const u8), ((b"util_parse_probereq_info_from_linkinfo\0".as_ptr()) as *const u8), defragpayload_len, subelemseqpayloadlen);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((16 as i32)) as u32);
            }
            { let __old = linkinfo_remlen; let __nv = __old.wrapping_sub(((((subelemseqtotallen).wrapping_sub(subelemseqpayloadlen))).wrapping_sub((2u64)))); linkinfo_remlen = __nv; __nv };
        } else {
            if ((linkinfo_remlen) < ((((2u64)).wrapping_add((((*(linkinfo_currpos).wrapping_offset(((1 as i32)) as isize))) as u64))))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Remaining length in link info %zu octets is smaller than total size of current subelement %zu octets\0".as_ptr()) as *const u8), ((b"util_parse_probereq_info_from_linkinfo\0".as_ptr()) as *const u8), linkinfo_remlen, (((2u64)).wrapping_add((((*(linkinfo_currpos).wrapping_offset(((1 as i32)) as isize))) as u64))));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((27 as i32)) as u32);
            }
            subelemseqpayloadlen = (((*(linkinfo_currpos).wrapping_offset(((1 as i32)) as isize))) as u64);
        }
        if ((((subelemid) as i32)) == ((0 as i32))) {
            ret = util_parse_prvmlie_perstaprofile_stactrl((linkinfo_currpos).wrapping_offset(((2u64)) as isize), subelemseqpayloadlen, (((&raw mut (linkid))) as *mut u8), ((0 as i32)) != 0, (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64));
            if (((0 as u32)) != (ret)) {
                return ret;
            }
            if (((((*(probereq_info)).num_links) as u64)) >= ((2 as u64))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient size %zu of array for probe req link id\0".as_ptr()) as *const u8), ((b"util_parse_probereq_info_from_linkinfo\0".as_ptr()) as *const u8), (2 as u64));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((2 as i32)) as u32);
            }
            (*((((&raw mut (*(probereq_info)).link_id)) as *mut u8)).wrapping_offset(((*(probereq_info)).num_links) as isize)) = linkid;
            { let __lp = ((&raw mut (*(probereq_info)).num_links)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            __qdf_trace_noop((((143 as i32)) as u32), ((b"LINK ID requested is = %u\0".as_ptr()) as *const u8), ((linkid) as i32));
        }
        { let __old = linkinfo_remlen; let __nv = __old.wrapping_sub((((2u64)).wrapping_add(subelemseqpayloadlen))); linkinfo_remlen = __nv; __nv };
        { let __old = linkinfo_currpos; let __nv = __old.wrapping_offset(((((2u64)).wrapping_add(subelemseqpayloadlen))) as isize); linkinfo_currpos = __nv; __nv };
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Number of ML probe request links found=%u\0".as_ptr()) as *const u8), (((*(probereq_info)).num_links) as i32));
    return (0 as u32);
}

// source line 1309
unsafe extern "C" fn util_get_noninheritlists(mut buff: *mut u8, mut buff_len: u64, mut ninherit_elemlist: *mut *mut u8, mut ninherit_elemlist_len: *mut u64, mut ninherit_elemextlist: *mut *mut u8, mut ninherit_elemextlist_len: *mut u64) -> u32 {
    let mut ninherit_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut unparsed_len: u64 = 0 as u64;
    if (!(!(buff).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pointer to buffer for IEs is NULL\0".as_ptr()) as *const u8), ((b"util_get_noninheritlists\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((buff_len) != 0)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: IE buffer length is zero\0".as_ptr()) as *const u8), ((b"util_get_noninheritlists\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(ninherit_elemlist).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pointer to Non-Inheritance element ID list array is NULL\0".as_ptr()) as *const u8), ((b"util_get_noninheritlists\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(ninherit_elemlist_len).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pointer to Non-Inheritance element ID list array length is NULL\0".as_ptr()) as *const u8), ((b"util_get_noninheritlists\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(ninherit_elemextlist).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pointer to Non-Inheritance element ID extension list array is NULL\0".as_ptr()) as *const u8), ((b"util_get_noninheritlists\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(ninherit_elemextlist_len).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pointer to Non-Inheritance element ID extension list array length is NULL\0".as_ptr()) as *const u8), ((b"util_get_noninheritlists\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    ninherit_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(ninherit_elemlist_len)) = (0 as u64);
    (*(ninherit_elemlist)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(ninherit_elemextlist_len)) = (0 as u64);
    (*(ninherit_elemextlist)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ninherit_ie = util_find_extn_eid((((255 as i32)) as u8), (((56 as i32)) as u8), buff, buff_len);
    if !(ninherit_ie).is_null() {
        if (((ninherit_ie).wrapping_offset(((1 as i32)) as isize)) > (((buff).wrapping_offset((buff_len) as isize)).wrapping_offset((((1 as i32)) as isize).wrapping_neg()))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Position of length field of Non-Inheritance element would exceed IE buffer boundary\0".as_ptr()) as *const u8), ((b"util_get_noninheritlists\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        if ((((ninherit_ie).wrapping_offset(((((*(ninherit_ie).wrapping_offset(((1 as i32)) as isize))) as i32)) as isize)).wrapping_offset(((2 as i32)) as isize)) > ((buff).wrapping_offset((buff_len) as isize))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Non-Inheritance element with total length %u would exceed IE buffer boundary\0".as_ptr()) as *const u8), ((b"util_get_noninheritlists\0".as_ptr()) as *const u8), (((((*(ninherit_ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32))));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        if (((((((*(ninherit_ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) < ((5 as i32))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Non-Inheritance element size %u is smaller than the minimum required %u\0".as_ptr()) as *const u8), ((b"util_get_noninheritlists\0".as_ptr()) as *const u8), (((((*(ninherit_ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32))), (5 as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        unparsed_len = (((*(ninherit_ie).wrapping_offset(((1 as i32)) as isize))) as u64);
        { let __old = unparsed_len; let __nv = (__old).wrapping_sub(1); unparsed_len = __nv; __old };
        (*(ninherit_elemlist_len)) = (((*(ninherit_ie).wrapping_offset(((3 as i32)) as isize))) as u64);
        { let __old = unparsed_len; let __nv = (__old).wrapping_sub(1); unparsed_len = __nv; __old };
        if (((*(ninherit_elemlist_len))) > (((unparsed_len).wrapping_sub((((1 as i32)) as u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Non-Inheritance element ID list length %zu exceeds remaining unparsed IE space, minus an octet for element extension ID list length %zu\0".as_ptr()) as *const u8), ((b"util_get_noninheritlists\0".as_ptr()) as *const u8), (*(ninherit_elemlist_len)), ((unparsed_len).wrapping_sub((((1 as i32)) as u64))));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        if (((*(ninherit_elemlist_len))) != ((0 as u64))) {
            (*(ninherit_elemlist)) = (ninherit_ie).wrapping_offset(((4 as i32)) as isize);
            { let __old = unparsed_len; let __nv = __old.wrapping_sub((*(ninherit_elemlist_len))); unparsed_len = __nv; __nv };
        }
        (*(ninherit_elemextlist_len)) = (((*(ninherit_ie).wrapping_offset(((((((((3 as i32)) as u64)).wrapping_add((*(ninherit_elemlist_len))))).wrapping_add((((1 as i32)) as u64)))) as isize))) as u64);
        { let __old = unparsed_len; let __nv = (__old).wrapping_sub(1); unparsed_len = __nv; __old };
        if (((*(ninherit_elemextlist_len))) > (unparsed_len)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Non-Inheritance element ID extension list length %zu exceeds remaining unparsed IE space %zu\0".as_ptr()) as *const u8), ((b"util_get_noninheritlists\0".as_ptr()) as *const u8), (*(ninherit_elemextlist_len)), unparsed_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        if (((*(ninherit_elemextlist_len))) != ((0 as u64))) {
            (*(ninherit_elemextlist)) = (((ninherit_ie).wrapping_offset(((3 as i32)) as isize)).wrapping_offset(((*(ninherit_elemlist_len))) as isize)).wrapping_offset(((2 as i32)) as isize);
            { let __old = unparsed_len; let __nv = __old.wrapping_sub((*(ninherit_elemextlist_len))); unparsed_len = __nv; __nv };
        }
        if ((unparsed_len) > ((0 as u64))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unparsed length is %zu, expected 0\0".as_ptr()) as *const u8), ((b"util_get_noninheritlists\0".as_ptr()) as *const u8), unparsed_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Non-Inheritance element ID list array length=%zu\0".as_ptr()) as *const u8), (*(ninherit_elemlist_len)));
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Non-Inheritance element ID extension list array length=%zu\0".as_ptr()) as *const u8), (*(ninherit_elemextlist_len)));
    return (0 as u32);
}

// source line 1451
unsafe extern "C" fn util_eval_ie_in_noninheritlist(mut ie: *mut u8, mut total_ie_len: u64, mut ninherit_elemlist: *mut u8, mut ninherit_elemlist_len: u64, mut ninherit_elemextlist: *mut u8, mut ninherit_elemextlist_len: u64, mut is_in_noninheritlist: *mut bool) -> u32 {
    let mut i: i32 = 0 as i32;
    if (!(!(is_in_noninheritlist).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL pointer to flag that indicates if element is in a Non-Inheritance list\0".as_ptr()) as *const u8), ((b"util_eval_ie_in_noninheritlist\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(ie).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL pointer to IE\0".as_ptr()) as *const u8), ((b"util_eval_ie_in_noninheritlist\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if ((total_ie_len) < ((((1 as i32)) as u64))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Total IE length %zu is smaller than minimum required to access element ID %u\0".as_ptr()) as *const u8), ((b"util_eval_ie_in_noninheritlist\0".as_ptr()) as *const u8), total_ie_len, (1 as i32));
        return (((4 as i32)) as u32);
    }
    if (((((((*(ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && (((total_ie_len) < ((((3 as i32)) as u64))))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Total IE length %zu is smaller than minimum required to access element ID extension %u\0".as_ptr()) as *const u8), ((b"util_eval_ie_in_noninheritlist\0".as_ptr()) as *const u8), total_ie_len, (3 as i32));
        return (((4 as i32)) as u32);
    }
    (*(is_in_noninheritlist)) = ((0 as i32)) != 0;
    if (((!((ninherit_elemlist_len) != 0))) && ((!((ninherit_elemextlist_len) != 0)))) {
        return (0 as u32);
    }
    if (((((*(ie).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((255 as i32))) {
        if (!((ninherit_elemlist_len) != 0)) {
            return (0 as u32);
        }
        if (!(!(ninherit_elemlist).is_null())) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL pointer to Non-Inheritance element ID list though length of element ID list is %zu\0".as_ptr()) as *const u8), ((b"util_eval_ie_in_noninheritlist\0".as_ptr()) as *const u8), ninherit_elemlist_len);
            return (((29 as i32)) as u32);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < (ninherit_elemlist_len))) { break '__kf_loop_1; }
                if (((((*(ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((((*(ninherit_elemlist).wrapping_offset((i) as isize))) as i32))) {
                    (*(is_in_noninheritlist)) = ((1 as i32)) != 0;
                    return (0 as u32);
                }
            }
        }
    } else {
        if (!((ninherit_elemextlist_len) != 0)) {
            return (0 as u32);
        }
        if (!(!(ninherit_elemextlist).is_null())) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL pointer to Non-Inheritance element ID extension list though length of element ID extension list is %zu\0".as_ptr()) as *const u8), ((b"util_eval_ie_in_noninheritlist\0".as_ptr()) as *const u8), ninherit_elemextlist_len);
            return (((29 as i32)) as u32);
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < (ninherit_elemextlist_len))) { break '__kf_loop_2; }
                if (((((*(ie).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((((*(ninherit_elemextlist).wrapping_offset((i) as isize))) as i32))) {
                    (*(is_in_noninheritlist)) = ((1 as i32)) != 0;
                    return (0 as u32);
                }
            }
        }
    }
    return (0 as u32);
}

// source line 1574
#[inline(always)]
unsafe extern "C" fn util_validate_reportingsta_ie(mut reportingsta_ie: *const u8, mut frame_iesection: *const u8, mut frame_iesection_len: u64) -> u32 {
    let mut reportingsta_ie_size: u64 = 0 as u64;
    if (!(!(reportingsta_ie).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pointer to reporting STA IE is NULL\0".as_ptr()) as *const u8), ((b"util_validate_reportingsta_ie\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(frame_iesection).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pointer to start of IE section in reporting frame is NULL\0".as_ptr()) as *const u8), ((b"util_validate_reportingsta_ie\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((frame_iesection_len) != 0)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of IE section in reporting frame is zero\0".as_ptr()) as *const u8), ((b"util_validate_reportingsta_ie\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((reportingsta_ie).wrapping_offset(((0 as i32)) as isize)) > (((frame_iesection).wrapping_offset((frame_iesection_len) as isize)).wrapping_offset((((1 as i32)) as isize).wrapping_neg()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Position of element ID field of element for reporting STA would exceed frame IE section boundary\0".as_ptr()) as *const u8), ((b"util_validate_reportingsta_ie\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    if (((reportingsta_ie).wrapping_offset(((1 as i32)) as isize)) > (((frame_iesection).wrapping_offset((frame_iesection_len) as isize)).wrapping_offset((((1 as i32)) as isize).wrapping_neg()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Position of length field of element with element ID %u for reporting STA would exceed frame IE section boundary\0".as_ptr()) as *const u8), ((b"util_validate_reportingsta_ie\0".as_ptr()) as *const u8), (((*(reportingsta_ie).wrapping_offset(((0 as i32)) as isize))) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    if (((((((*(reportingsta_ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((reportingsta_ie).wrapping_offset(((2 as i32)) as isize)) > (((frame_iesection).wrapping_offset((frame_iesection_len) as isize)).wrapping_offset((((1 as i32)) as isize).wrapping_neg()))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Position of element ID extension field of element would exceed frame IE section boundary\0".as_ptr()) as *const u8), ((b"util_validate_reportingsta_ie\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    reportingsta_ie_size = (((((((*(reportingsta_ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u64);
    if (((((((*(reportingsta_ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && (((reportingsta_ie_size) < ((((3 as i32)) as u64))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Total length %zu of element for reporting STA is smaller than minimum required to access element ID extension %u\0".as_ptr()) as *const u8), ((b"util_validate_reportingsta_ie\0".as_ptr()) as *const u8), reportingsta_ie_size, (3 as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    if (((((((*(reportingsta_ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((221 as i32)))) && (((reportingsta_ie_size) < ((((6 as i32)) as u64))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Total length %zu of element for reporting STA is smaller than minimum required of %u to access vendor EID\0".as_ptr()) as *const u8), ((b"util_validate_reportingsta_ie\0".as_ptr()) as *const u8), reportingsta_ie_size, (6 as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    if (((reportingsta_ie).wrapping_offset((reportingsta_ie_size) as isize)) > ((frame_iesection).wrapping_offset((frame_iesection_len) as isize))) {
        if (((((*(reportingsta_ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Total size %zu octets of element with element ID %u element ID extension %u for reporting STA would exceed frame IE section boundary\0".as_ptr()) as *const u8), ((b"util_validate_reportingsta_ie\0".as_ptr()) as *const u8), reportingsta_ie_size, (((*(reportingsta_ie).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(reportingsta_ie).wrapping_offset(((2 as i32)) as isize))) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        } else {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Total size %zu octets of element with element ID %u for reporting STA would exceed frame IE section boundary\0".as_ptr()) as *const u8), ((b"util_validate_reportingsta_ie\0".as_ptr()) as *const u8), reportingsta_ie_size, (((*(reportingsta_ie).wrapping_offset(((0 as i32)) as isize))) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        }
        return (((27 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1652
#[inline(always)]
unsafe extern "C" fn util_validate_sta_prof_ie(mut sta_prof_ie: *const u8, mut sta_prof_iesection: *const u8, mut sta_prof_iesection_len: u64) -> u32 {
    let mut sta_prof_ie_size: u64 = 0 as u64;
    if (!(!(sta_prof_ie).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pointer to STA profile IE is NULL\0".as_ptr()) as *const u8), ((b"util_validate_sta_prof_ie\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(sta_prof_iesection).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pointer to start of IE section in STA profile is NULL\0".as_ptr()) as *const u8), ((b"util_validate_sta_prof_ie\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((sta_prof_iesection_len) != 0)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of IE section in STA profile is zero\0".as_ptr()) as *const u8), ((b"util_validate_sta_prof_ie\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((sta_prof_ie).wrapping_offset(((0 as i32)) as isize)) > (((sta_prof_iesection).wrapping_offset((sta_prof_iesection_len) as isize)).wrapping_offset((((1 as i32)) as isize).wrapping_neg()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Position of element ID field of STA profile element would exceed STA profile IE section boundary\0".as_ptr()) as *const u8), ((b"util_validate_sta_prof_ie\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    if (((sta_prof_ie).wrapping_offset(((1 as i32)) as isize)) > (((sta_prof_iesection).wrapping_offset((sta_prof_iesection_len) as isize)).wrapping_offset((((1 as i32)) as isize).wrapping_neg()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Position of length field of element with element ID %u in STA profile would exceed STA profile IE section boundary\0".as_ptr()) as *const u8), ((b"util_validate_sta_prof_ie\0".as_ptr()) as *const u8), (((*(sta_prof_ie).wrapping_offset(((0 as i32)) as isize))) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    if (((((((*(sta_prof_ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((sta_prof_ie).wrapping_offset(((2 as i32)) as isize)) > (((sta_prof_iesection).wrapping_offset((sta_prof_iesection_len) as isize)).wrapping_offset((((1 as i32)) as isize).wrapping_neg()))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Position of element ID extension field of element would exceed STA profile IE section boundary\0".as_ptr()) as *const u8), ((b"util_validate_sta_prof_ie\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    sta_prof_ie_size = (((((((*(sta_prof_ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u64);
    if (((((((*(sta_prof_ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && (((sta_prof_ie_size) < ((((3 as i32)) as u64))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Total length %zu of STA profile element is smaller than minimum required to access element ID extension %u\0".as_ptr()) as *const u8), ((b"util_validate_sta_prof_ie\0".as_ptr()) as *const u8), sta_prof_ie_size, (3 as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    if (((sta_prof_ie).wrapping_offset((sta_prof_ie_size) as isize)) > ((sta_prof_iesection).wrapping_offset((sta_prof_iesection_len) as isize))) {
        if (((((*(sta_prof_ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Total size %zu octets of element with element ID %u element ID extension %u in STA profile would exceed STA profile IE section boundary\0".as_ptr()) as *const u8), ((b"util_validate_sta_prof_ie\0".as_ptr()) as *const u8), sta_prof_ie_size, (((*(sta_prof_ie).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(sta_prof_ie).wrapping_offset(((2 as i32)) as isize))) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        } else {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Total size %zu octets of element with element ID %u in STA profile would exceed STA profile IE section boundary\0".as_ptr()) as *const u8), ((b"util_validate_sta_prof_ie\0".as_ptr()) as *const u8), sta_prof_ie_size, (((*(sta_prof_ie).wrapping_offset(((0 as i32)) as isize))) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        }
        return (((27 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1738
unsafe extern "C" fn util_add_mlie_for_prb_rsp_gen(mut reportingsta_ie: *const u8, mut reportingsta_ie_len: u64, mut plink_frame_currpos: *mut *mut u8, mut plink_frame_currlen: *mut u64, mut link_frame_maxsize: u64, mut linkid: u8) -> u32 {
    let mut mlie_len: u8 = (0 as u8);
    let mut common_info_len: u8 = (0 as u8);
    let mut ml_ie_ff: wlan_ie_multilink = core::mem::zeroed::<wlan_ie_multilink>();
    let mut mlcontrol: u16 = 0 as u16;
    let mut presencebm: u16 = 0 as u16;
    let mut mlie_frame: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut link_id_offset: u8 = (((12 as u64)) as u8);
    let mut link_frame_currpos: *mut u8 = (*(plink_frame_currpos));
    let mut link_frame_currlen: u64 = (*(plink_frame_currlen));
    let mut status: u32 = (0 as u32);
    status = util_get_mlie_common_info_len(((reportingsta_ie) as *mut u8), reportingsta_ie_len, (((&raw mut (common_info_len))) as *mut u8));
    if (((((((0 as u32)) != (status))) || (((((common_info_len) as u64)) > (reportingsta_ie_len))))) || (((((reportingsta_ie_len).wrapping_sub(((common_info_len) as u64)))) < ((5u64))))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse common info, mlie len %zu common info len %d\0".as_ptr()) as *const u8), ((b"util_add_mlie_for_prb_rsp_gen\0".as_ptr()) as *const u8), reportingsta_ie_len, ((common_info_len) as i32));
        return status;
    }
    mlie_len = ((((((common_info_len) as u64)).wrapping_add((5u64)))) as u8);
    __qdf_trace_noop_ret((((143 as i32)) as u32), ((b"mlie_len %d, common_info_len %d, link_id_offset %d\0".as_ptr()) as *const u8), ((mlie_len) as i32), ((common_info_len) as i32), ((link_id_offset) as i32));
    if ((((link_frame_maxsize).wrapping_sub(link_frame_currlen))) < (((mlie_len) as u64))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient space in link specific frame for ML IE. Required: %u octets, available: %zu octets\0".as_ptr()) as *const u8), ((b"util_add_mlie_for_prb_rsp_gen\0".as_ptr()) as *const u8), ((mlie_len) as i32), ((link_frame_maxsize).wrapping_sub(link_frame_currlen)));
        return (((2 as i32)) as u32);
    }
    mlie_frame = ((__qdf_mem_malloc(((mlie_len) as u64), ((b"util_add_mlie_for_prb_rsp_gen\0".as_ptr()) as *const u8), (((1789 as i32)) as u32))) as *mut u8);
    if (!(!(mlie_frame).is_null())) {
        return (((2 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut (ml_ie_ff))) as *mut wlan_ie_multilink)) as *mut core::ffi::c_void), ((reportingsta_ie) as *const core::ffi::c_void), (((5u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (ml_ie_ff).elem_len)) as *mut u8, ((((((mlie_len) as u64)).wrapping_sub((2u64)))) as u8));
    mlcontrol = core::ptr::read_unaligned(((&raw mut (ml_ie_ff).mlcontrol)) as *const u16);
    presencebm = ((((((((mlcontrol) as i32)) >> (((4 as i32)) as u32))) & ((4095 as i32)))) as u16);
    __qdf_set_bit((((((1 as u64)) as u16)) as u32), (((((&raw mut (presencebm))) as *mut u16)) as *mut u64));
    {
        { let __up = ((&raw mut (ml_ie_ff).mlcontrol)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old & ((((!((65520 as i32)))) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
        { let __up = ((&raw mut (ml_ie_ff).mlcontrol)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((((((((presencebm) as i32)) & ((4095 as i32)))) << (((4 as i32)) as u32))) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    qdf_mem_copy(((mlie_frame) as *mut core::ffi::c_void), (((((&raw mut (ml_ie_ff))) as *mut wlan_ie_multilink)) as *const core::ffi::c_void), (((5u64)) as u32));
    qdf_mem_copy((((mlie_frame).wrapping_offset(((5u64)) as isize)) as *mut core::ffi::c_void), (((reportingsta_ie).wrapping_offset(((5u64)) as isize)) as *const core::ffi::c_void), ((((((mlie_len) as u64)).wrapping_sub((5u64)))) as u32));
    if ((((((linkid) as i32)) == ((255 as i32)))) || (((((mlie_len) as i32)) <= (((link_id_offset) as i32))))) {
        __qdf_mem_free(((mlie_frame) as *mut core::ffi::c_void));
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to process link id, link_id %d\0".as_ptr()) as *const u8), ((b"util_add_mlie_for_prb_rsp_gen\0".as_ptr()) as *const u8), ((linkid) as i32));
        return (((4 as i32)) as u32);
    }
    (*(mlie_frame).wrapping_offset((link_id_offset) as isize)) = (((((((((*(mlie_frame).wrapping_offset((link_id_offset) as isize))) as i32)) & ((!((15 as i32)))))) | (((((linkid) as i32)) & ((15 as i32)))))) as u8);
    qdf_mem_copy(((link_frame_currpos) as *mut core::ffi::c_void), ((mlie_frame) as *const core::ffi::c_void), ((mlie_len) as u32));
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Add mlie for link id %d\0".as_ptr()) as *const u8), ((linkid) as i32));
    qdf_trace_hex_dump((((53 as i32)) as u32), (((8 as i32)) as u32), ((mlie_frame) as *mut core::ffi::c_void), ((mlie_len) as i32));
    { let __old = link_frame_currpos; let __nv = __old.wrapping_offset((((mlie_len) as i32)) as isize); link_frame_currpos = __nv; __nv };
    { let __old = link_frame_currlen; let __nv = __old.wrapping_add(((mlie_len) as u64)); link_frame_currlen = __nv; __nv };
    (*(plink_frame_currpos)) = link_frame_currpos;
    (*(plink_frame_currlen)) = link_frame_currlen;
    __qdf_mem_free(((mlie_frame) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 1865
unsafe extern "C" fn util_find_bvmlie_persta_prof_for_linkid(mut req_link_id: u8, mut linkinfo: *mut u8, mut linkinfo_len: u64, mut persta_prof_frame: *mut *mut u8, mut persta_prof_len: *mut u64) -> u32 {
    let mut linkid: u8 = 0 as u8;
    let mut macaddr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut is_macaddr_valid: bool = false;
    let mut linkinfo_currpos: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut linkinfo_remlen: u64 = 0 as u64;
    let mut is_subelemfragseq: bool = false;
    let mut subelemid: u8 = 0 as u8;
    let mut subelemseqtotallen: u64 = 0 as u64;
    let mut subelemseqpayloadlen: u64 = 0 as u64;
    let mut defragpayload_len: u64 = 0 as u64;
    let mut ret: u32 = 0 as u32;
    if (!(!(linkinfo).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: linkinfo is NULL\0".as_ptr()) as *const u8), ((b"util_find_bvmlie_persta_prof_for_linkid\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((linkinfo_len) != 0)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: linkinfo_len is zero\0".as_ptr()) as *const u8), ((b"util_find_bvmlie_persta_prof_for_linkid\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(persta_prof_frame).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pointer to per-STA prof frame is NULL\0".as_ptr()) as *const u8), ((b"util_find_bvmlie_persta_prof_for_linkid\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(persta_prof_len).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length to per-STA prof frame is 0\0".as_ptr()) as *const u8), ((b"util_find_bvmlie_persta_prof_for_linkid\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    linkinfo_currpos = linkinfo;
    linkinfo_remlen = linkinfo_len;
    '__kf_loop_1: while (linkinfo_remlen) != 0 {
        if ((linkinfo_remlen) < ((2u64))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Remaining length in link info %zu octets is smaller than subelement header length %zu octets\0".as_ptr()) as *const u8), ((b"util_find_bvmlie_persta_prof_for_linkid\0".as_ptr()) as *const u8), linkinfo_remlen, (2u64));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        subelemid = (*(linkinfo_currpos).wrapping_offset(((0 as i32)) as isize));
        is_subelemfragseq = ((0 as i32)) != 0;
        subelemseqtotallen = (0 as u64);
        subelemseqpayloadlen = (0 as u64);
        ret = wlan_get_subelem_fragseq_info((((254 as i32)) as u8), linkinfo_currpos, linkinfo_remlen, (((&raw mut (is_subelemfragseq))) as *mut bool), (((&raw mut (subelemseqtotallen))) as *mut u64), (((&raw mut (subelemseqpayloadlen))) as *mut u64));
        if (((0 as u32)) != (ret)) {
            return ret;
        }
        if is_subelemfragseq {
            if (!((subelemseqpayloadlen) != 0)) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Subelement fragment sequence payload is reported as 0, investigate\0".as_ptr()) as *const u8), ((b"util_find_bvmlie_persta_prof_for_linkid\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((16 as i32)) as u32);
            }
            __qdf_trace_noop((((143 as i32)) as u32), ((b"Subelement fragment sequence found with payload len %zu\0".as_ptr()) as *const u8), subelemseqpayloadlen);
            ret = wlan_defrag_subelem_fragseq(((1 as i32)) != 0, (((254 as i32)) as u8), linkinfo_currpos, linkinfo_remlen, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (0 as u64), (((&raw mut (defragpayload_len))) as *mut u64));
            if (((0 as u32)) != (ret)) {
                return ret;
            }
            if ((defragpayload_len) != (subelemseqpayloadlen)) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of defragmented payload %zu octets is not equal to length of subelement fragment sequence payload %zu octets\0".as_ptr()) as *const u8), ((b"util_find_bvmlie_persta_prof_for_linkid\0".as_ptr()) as *const u8), defragpayload_len, subelemseqpayloadlen);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((16 as i32)) as u32);
            }
            { let __old = linkinfo_remlen; let __nv = __old.wrapping_sub(((((subelemseqtotallen).wrapping_sub(subelemseqpayloadlen))).wrapping_sub((2u64)))); linkinfo_remlen = __nv; __nv };
        } else {
            if ((linkinfo_remlen) < ((((2u64)).wrapping_add((((*(linkinfo_currpos).wrapping_offset(((1 as i32)) as isize))) as u64))))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Remaining length in link info %zu octets is smaller than total size of current subelement %zu octets\0".as_ptr()) as *const u8), ((b"util_find_bvmlie_persta_prof_for_linkid\0".as_ptr()) as *const u8), linkinfo_remlen, (((2u64)).wrapping_add((((*(linkinfo_currpos).wrapping_offset(((1 as i32)) as isize))) as u64))));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((27 as i32)) as u32);
            }
            subelemseqpayloadlen = (((*(linkinfo_currpos).wrapping_offset(((1 as i32)) as isize))) as u64);
        }
        if ((((subelemid) as i32)) == ((0 as i32))) {
            is_macaddr_valid = ((0 as i32)) != 0;
            ret = util_parse_bvmlie_perstaprofile_stactrl((linkinfo_currpos).wrapping_offset(((2u64)) as isize), subelemseqpayloadlen, (((&raw mut (linkid))) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), (((&raw mut (is_macaddr_valid))) as *mut bool), (((&raw mut (macaddr))) as *mut qdf_mac_addr), ((0 as i32)) != 0, (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_nstr_info), (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool));
            if (((0 as u32)) != (ret)) {
                return ret;
            }
            if ((((req_link_id) as i32)) == (((linkid) as i32))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"Found requested per-STA prof for linkid %u, len %zu\0".as_ptr()) as *const u8), ((linkid) as i32), subelemseqpayloadlen);
                (*(persta_prof_frame)) = linkinfo_currpos;
                (*(persta_prof_len)) = subelemseqpayloadlen;
                return (0 as u32);
            }
        }
        { let __old = linkinfo_remlen; let __nv = __old.wrapping_sub((((2u64)).wrapping_add(subelemseqpayloadlen))); linkinfo_remlen = __nv; __nv };
        { let __old = linkinfo_currpos; let __nv = __old.wrapping_offset(((((2u64)).wrapping_add(subelemseqpayloadlen))) as isize); linkinfo_currpos = __nv; __nv };
    }
    return (((27 as i32)) as u32);
}

// source line 2016
unsafe extern "C" fn util_gen_link_reqrsp_cmn(mut frame: *mut u8, mut frame_len: u64, mut subtype: u8, mut req_link_id: u8, mut link_addr: qdf_mac_addr, mut ml_probe_mld_addr: *mut qdf_mac_addr, mut link_frame: *mut u8, mut link_frame_maxsize: u64, mut link_frame_len: *mut u64) -> u32 {
    let mut mlieseq: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut mlieseqlen: u64 = 0 as u64;
    let mut variant: u32 = 0 as u32;
    let mut mlieseqpayloadlen: u64 = 0 as u64;
    let mut mlieseqpayload_copy: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut link_info: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut link_info_len: u64 = 0 as u64;
    let mut frame_iesection: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut frame_iesection_offset: u64 = 0 as u64;
    let mut frame_iesection_len: u64 = 0 as u64;
    let mut link_frame_hdr: *mut wlan_frame_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_frame_hdr);
    let mut link_frame_currpos: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut link_frame_currlen: u64 = 0 as u64;
    let mut reportingsta_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut reportingsta_ie_size: u64 = 0 as u64;
    let mut sta_prof_currpos: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sta_prof_remlen: u64 = 0 as u64;
    let mut sta_prof_iesection: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sta_prof_iesection_len: u64 = 0 as u64;
    let mut sta_prof_iesection_currpos: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sta_prof_iesection_remlen: u64 = 0 as u64;
    let mut sta_prof_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sta_prof_ie_size: u64 = 0 as u64;
    let mut ninherit_elemlist: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ninherit_elemlist_len: u64 = 0 as u64;
    let mut ninherit_elemextlist: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ninherit_elemextlist_len: u64 = 0 as u64;
    let mut is_in_noninheritlist: bool = false;
    let mut is_reportedmacaddr_valid: bool = false;
    let mut reportedmacaddr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut persta_prof: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut persta_prof_bufflen: u64 = 0 as u64;
    let mut is_elemfragseq: bool = false;
    let mut defragpayload_len: u64 = 0 as u64;
    let mut beaconinterval: u16 = 0 as u16;
    let mut is_beaconinterval_valid: bool = false;
    let mut tsf: u64 = 0 as u64;
    let mut tsfoffset: u64 = 0 as u64;
    let mut is_tsfoffset_valid: bool = false;
    let mut is_completeprofile: bool = false;
    let mut tmplen: u64 = 0 as u64;
    let mut ret: u32 = 0 as u32;
    let mut linkid: u8 = 0 as u8;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    let mut __ticks__8: u64 = 0 as u64;
    let mut rate_limited__9: bool = false;
    let mut __ticks__11: u64 = 0 as u64;
    let mut rate_limited__12: bool = false;
    let mut __ticks__14: u64 = 0 as u64;
    let mut rate_limited__15: bool = false;
    let mut __ticks__17: u64 = 0 as u64;
    let mut rate_limited__18: bool = false;
    let mut __ticks__20: u64 = 0 as u64;
    let mut rate_limited__21: bool = false;
    let mut __ticks__23: u64 = 0 as u64;
    let mut rate_limited__24: bool = false;
    let mut __ticks__26: u64 = 0 as u64;
    let mut rate_limited__27: bool = false;
    let mut __ticks__29: u64 = 0 as u64;
    let mut rate_limited__30: bool = false;
    let mut __ticks__32: u64 = 0 as u64;
    let mut rate_limited__33: bool = false;
    let mut __ticks__35: u64 = 0 as u64;
    let mut rate_limited__36: bool = false;
    let mut __ticks__38: u64 = 0 as u64;
    let mut rate_limited__39: bool = false;
    let mut __ticks__41: u64 = 0 as u64;
    let mut rate_limited__42: bool = false;
    let mut __ticks__44: u64 = 0 as u64;
    let mut rate_limited__45: bool = false;
    let mut __ticks__47: u64 = 0 as u64;
    let mut rate_limited__48: bool = false;
    let mut __ticks__50: u64 = 0 as u64;
    let mut rate_limited__51: bool = false;
    '__lbl_mem_free: {
        linkid = (((255 as i32)) as u8);
        if (!(!(frame).is_null())) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pointer to original frame is NULL\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        if (!((frame_len) != 0)) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of original frame is zero\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if ((((((((((((subtype) as i32)) != ((0 as i32)))) && (((((subtype) as i32)) != ((2 as i32)))))) && (((((subtype) as i32)) != ((1 as i32)))))) && (((((subtype) as i32)) != ((3 as i32)))))) && (((((subtype) as i32)) != ((5 as i32))))) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: 802.11 frame subtype %u is invalid\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8), ((subtype) as i32));
            return (((4 as i32)) as u32);
        }
        if (!(!(link_frame).is_null())) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pointer to secondary link specific frame is NULL\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        if (!((link_frame_maxsize) != 0)) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Maximum size of secondary link specific frame is zero\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (!(!(link_frame_len).is_null())) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pointer to populated length of secondary link specific frame is NULL\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        frame_iesection_offset = (0 as u64);
        if ((((subtype) as i32)) == ((0 as i32))) {
            frame_iesection_offset = (((4 as i32)) as u64);
        } else {
            if ((((subtype) as i32)) == ((2 as i32))) {
                frame_iesection_offset = (((10 as i32)) as u64);
            } else {
                if ((((subtype) as i32)) == ((5 as i32))) {
                    frame_iesection_offset = (((12 as i32)) as u64);
                    if ((frame_len) < ((((8 as i32)) as u64))) {
                        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Frame length %zu is smaller than required timestamp length\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8), frame_len);
                        return (((4 as i32)) as u32);
                    }
                    qdf_mem_copy((((((&raw mut (tsf))) as *mut u64)) as *mut core::ffi::c_void), ((frame) as *const core::ffi::c_void), (((8 as i32)) as u32));
                    tsf = tsf;
                } else {
                    frame_iesection_offset = (((6 as i32)) as u64);
                }
            }
        }
        if ((frame_len) < (frame_iesection_offset)) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Frame length %zu is smaller than the IE section offset %zu for subtype %u\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8), frame_len, frame_iesection_offset, ((subtype) as i32));
            return (((4 as i32)) as u32);
        }
        frame_iesection_len = ((frame_len).wrapping_sub(frame_iesection_offset));
        if ((frame_iesection_len) == ((0 as u64))) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No space left in frame for IE section\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        frame_iesection = (frame).wrapping_offset((frame_iesection_offset) as isize);
        mlieseq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        mlieseqlen = (0 as u64);
        if ((((((subtype) as i32)) == ((5 as i32)))) && (!(ml_probe_mld_addr).is_null())) {
            ret = util_find_mlie_for_ml_probe_resp_by_mldaddr(frame_iesection, frame_iesection_len, (((&raw mut (mlieseq))) as *mut *mut u8), (((&raw mut (mlieseqlen))) as *mut u64), (*(ml_probe_mld_addr)));
        } else {
            ret = util_find_mlie(frame_iesection, frame_iesection_len, (((&raw mut (mlieseq))) as *mut *mut u8), (((&raw mut (mlieseqlen))) as *mut u64));
        }
        if (((0 as u32)) != (ret)) {
            return ret;
        }
        if (!(!(mlieseq).is_null())) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid original frame since no Multi-Link element found\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (!((mlieseqlen) != 0)) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of Multi-Link element sequence is zero. Investigate.\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        if ((mlieseqlen) < ((5u64))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Multi-Link element sequence length %zu octets is smaller than required for the fixed portion of Multi-Link element (%zu octets)\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8), mlieseqlen, (5u64));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        ret = util_get_mlie_variant(mlieseq, mlieseqlen, (((((&raw mut (variant))) as *mut u32)) as *mut i32));
        if (((0 as u32)) != (ret)) {
            return ret;
        }
        if ((variant) != ((0 as u32))) {
            { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unexpected variant %u of Multi-Link element.\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8), variant);
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
            return (((27 as i32)) as u32);
        }
        mlieseqpayloadlen = (0 as u64);
        tmplen = (0 as u64);
        is_elemfragseq = ((0 as i32)) != 0;
        ret = wlan_get_elem_fragseq_info(mlieseq, mlieseqlen, (((&raw mut (is_elemfragseq))) as *mut bool), (((&raw mut (tmplen))) as *mut u64), (((&raw mut (mlieseqpayloadlen))) as *mut u64));
        if (((0 as u32)) != (ret)) {
            return ret;
        }
        if is_elemfragseq {
            if ((tmplen) != (mlieseqlen)) {
                { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mismatch in values of element fragment sequence total length. Val per frag info determination: %zu octets, val per Multi-Link element search: %zu octets\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8), tmplen, mlieseqlen);
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
                return (((16 as i32)) as u32);
            }
            if (!((mlieseqpayloadlen) != 0)) {
                { static mut __last_ticks__7: u64 = 0 as u64;
let mut __ticks__8: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__9: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__7).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__8))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Multi-Link element fragment sequence payload is reported as 0, investigate\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8));
    __last_ticks__7 = __ticks__8;
    rate_limited__9 = ((0 as i32)) != 0;
}
rate_limited__9 };
                return (((16 as i32)) as u32);
            }
            __qdf_trace_noop((((143 as i32)) as u32), ((b"ML IE fragment sequence found with payload len %zu\0".as_ptr()) as *const u8), mlieseqpayloadlen);
        } else {
            if ((mlieseqlen) > ((257 as u64))) {
                { static mut __last_ticks__10: u64 = 0 as u64;
let mut __ticks__11: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__12: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__10).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__11))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Expected presence of valid fragment sequence since Multi-Link element sequence length %zu octets is larger than frag threshold of %zu octets, however no valid fragment sequence found\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8), mlieseqlen, (257 as u64));
    __last_ticks__10 = __ticks__11;
    rate_limited__12 = ((0 as i32)) != 0;
}
rate_limited__12 };
                return (((16 as i32)) as u32);
            }
            mlieseqpayloadlen = ((mlieseqlen).wrapping_sub((3 as u64)));
        }
        mlieseqpayload_copy = ((__qdf_mem_malloc(mlieseqpayloadlen, ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8), (((2319 as i32)) as u32))) as *mut u8);
        if (!(!(mlieseqpayload_copy).is_null())) {
            { static mut __last_ticks__13: u64 = 0 as u64;
let mut __ticks__14: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__15: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__13).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__14))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not allocate memory for Multi-Link element payload copy\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8));
    __last_ticks__13 = __ticks__14;
    rate_limited__15 = ((0 as i32)) != 0;
}
rate_limited__15 };
            ret = (((2 as i32)) as u32);
            break '__lbl_mem_free;
        }
        if is_elemfragseq {
            ret = wlan_defrag_elem_fragseq(((0 as i32)) != 0, mlieseq, mlieseqlen, mlieseqpayload_copy, mlieseqpayloadlen, (((&raw mut (defragpayload_len))) as *mut u64));
            if (((0 as u32)) != (ret)) {
                break '__lbl_mem_free;
            }
            if ((defragpayload_len) != (mlieseqpayloadlen)) {
                { static mut __last_ticks__16: u64 = 0 as u64;
let mut __ticks__17: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__18: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__16).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__17))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of de-fragmented payload %zu octets is not equal to length of Multi-Link element fragment sequence payload %zu octets\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8), defragpayload_len, mlieseqpayloadlen);
    __last_ticks__16 = __ticks__17;
    rate_limited__18 = ((0 as i32)) != 0;
}
rate_limited__18 };
                ret = (((16 as i32)) as u32);
                break '__lbl_mem_free;
            }
        } else {
            qdf_mem_copy(((mlieseqpayload_copy) as *mut core::ffi::c_void), ((((mlieseq).wrapping_offset(((2u64)) as isize)).wrapping_offset(((1 as i32)) as isize)) as *const core::ffi::c_void), ((mlieseqpayloadlen) as u32));
        }
        link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        link_info_len = (0 as u64);
        ret = util_parse_multi_link_ctrl(mlieseqpayload_copy, mlieseqpayloadlen, (((&raw mut (link_info))) as *mut *mut u8), (((&raw mut (link_info_len))) as *mut u64));
        if (((0 as u32)) != (ret)) {
            break '__lbl_mem_free;
        }
        if (!(!(link_info).is_null())) {
            { static mut __last_ticks__19: u64 = 0 as u64;
let mut __ticks__20: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__21: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__19).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__20))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to successfully obtain Link Info\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8));
    __last_ticks__19 = __ticks__20;
    rate_limited__21 = ((0 as i32)) != 0;
}
rate_limited__21 };
            ret = (((27 as i32)) as u32);
            break '__lbl_mem_free;
        }
        persta_prof = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        persta_prof_bufflen = (0 as u64);
        ret = util_find_bvmlie_persta_prof_for_linkid(req_link_id, link_info, link_info_len, (((&raw mut (persta_prof))) as *mut *mut u8), (((&raw mut (persta_prof_bufflen))) as *mut u64));
        if (((0 as u32)) != (ret)) {
            { static mut __last_ticks__22: u64 = 0 as u64;
let mut __ticks__23: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__24: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__22).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__23))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Per STA profile not found for link id %d\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8), ((req_link_id) as i32));
    __last_ticks__22 = __ticks__23;
    rate_limited__24 = ((0 as i32)) != 0;
}
rate_limited__24 };
            break '__lbl_mem_free;
        }
        sta_prof_remlen = (0 as u64);
        sta_prof_currpos = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        is_reportedmacaddr_valid = ((0 as i32)) != 0;
        is_beaconinterval_valid = ((0 as i32)) != 0;
        is_completeprofile = ((0 as i32)) != 0;
        is_tsfoffset_valid = ((0 as i32)) != 0;
        ret = util_parse_bvmlie_perstaprofile_stactrl((persta_prof).wrapping_offset(((2u64)) as isize), persta_prof_bufflen, (((&raw mut (linkid))) as *mut u8), (((&raw mut (beaconinterval))) as *mut u16), (((&raw mut (is_beaconinterval_valid))) as *mut bool), (((&raw mut (tsfoffset))) as *mut u64), (((&raw mut (is_tsfoffset_valid))) as *mut bool), (((&raw mut (is_completeprofile))) as *mut bool), (((&raw mut (is_reportedmacaddr_valid))) as *mut bool), (((&raw mut (reportedmacaddr))) as *mut qdf_mac_addr), ((1 as i32)) != 0, (((&raw mut (sta_prof_currpos))) as *mut *mut u8), (((&raw mut (sta_prof_remlen))) as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_nstr_info), (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool));
        if (((0 as u32)) != (ret)) {
            break '__lbl_mem_free;
        }
        if ((((((subtype) as i32)) == ((5 as i32)))) && ((!(is_completeprofile)))) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Complete profile information is not present in per-STA profile of probe response frame\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8));
            ret = (((11 as i32)) as u32);
            break '__lbl_mem_free;
        }
        if (!(!(sta_prof_currpos).is_null())) {
            { static mut __last_ticks__25: u64 = 0 as u64;
let mut __ticks__26: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__27: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__25).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__26))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STA profile is NULL\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8));
    __last_ticks__25 = __ticks__26;
    rate_limited__27 = ((0 as i32)) != 0;
}
rate_limited__27 };
            ret = (((27 as i32)) as u32);
            break '__lbl_mem_free;
        }
        if (!(is_reportedmacaddr_valid)) {
            { static mut __last_ticks__28: u64 = 0 as u64;
let mut __ticks__29: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__30: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__28).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__29))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get MAC address from per-STA profile\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8));
    __last_ticks__28 = __ticks__29;
    rate_limited__30 = ((0 as i32)) != 0;
}
rate_limited__30 };
            ret = (((27 as i32)) as u32);
            break '__lbl_mem_free;
        }
        link_frame_currpos = link_frame;
        (*(link_frame_len)) = (0 as u64);
        link_frame_currlen = (0 as u64);
        if ((link_frame_maxsize) < ((((24 as i32)) as u64))) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient space in link specific frame for 802.11 header. Required: %u octets, available: %zu octets\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8), (24 as i32), link_frame_maxsize);
            ret = (((2 as i32)) as u32);
            break '__lbl_mem_free;
        }
        { let __old = link_frame_currpos; let __nv = __old.wrapping_offset(((24 as i32)) as isize); link_frame_currpos = __nv; __nv };
        { let __old = link_frame_currlen; let __nv = __old.wrapping_add((((24 as i32)) as u64)); link_frame_currlen = __nv; __nv };
        if ((((((subtype) as i32)) == ((0 as i32)))) || (((((subtype) as i32)) == ((2 as i32))))) {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"Populating fixed fields for (re)assoc req in link specific frame\0".as_ptr()) as *const u8));
            if ((sta_prof_remlen) < ((((2 as i32)) as u64))) {
                { static mut __last_ticks__31: u64 = 0 as u64;
let mut __ticks__32: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__33: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__31).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__32))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Remaining length of STA profile %zu octets is less than length of Capability Info %u\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8), sta_prof_remlen, (2 as i32));
    __last_ticks__31 = __ticks__32;
    rate_limited__33 = ((0 as i32)) != 0;
}
rate_limited__33 };
                ret = (((27 as i32)) as u32);
                break '__lbl_mem_free;
            }
            if ((((link_frame_maxsize).wrapping_sub(link_frame_currlen))) < ((((2 as i32)) as u64))) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient space in link specific frame for Capability Info field. Required: %u octets, available: %zu octets\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8), (2 as i32), ((link_frame_maxsize).wrapping_sub(link_frame_currlen)));
                ret = (((2 as i32)) as u32);
                break '__lbl_mem_free;
            }
            qdf_mem_copy(((link_frame_currpos) as *mut core::ffi::c_void), ((sta_prof_currpos) as *const core::ffi::c_void), (((2 as i32)) as u32));
            { let __old = link_frame_currpos; let __nv = __old.wrapping_offset(((2 as i32)) as isize); link_frame_currpos = __nv; __nv };
            { let __old = link_frame_currlen; let __nv = __old.wrapping_add((((2 as i32)) as u64)); link_frame_currlen = __nv; __nv };
            { let __old = sta_prof_currpos; let __nv = __old.wrapping_offset(((2 as i32)) as isize); sta_prof_currpos = __nv; __nv };
            { let __old = sta_prof_remlen; let __nv = __old.wrapping_sub((((2 as i32)) as u64)); sta_prof_remlen = __nv; __nv };
            if ((((link_frame_maxsize).wrapping_sub(link_frame_currlen))) < ((((2 as i32)) as u64))) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient space in link specific frame for Listen Interval field. Required: %u octets, available: %zu octets\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8), (2 as i32), ((link_frame_maxsize).wrapping_sub(link_frame_currlen)));
                ret = (((2 as i32)) as u32);
                break '__lbl_mem_free;
            }
            qdf_mem_copy(((link_frame_currpos) as *mut core::ffi::c_void), (((frame).wrapping_offset(((2 as i32)) as isize)) as *const core::ffi::c_void), (((2 as i32)) as u32));
            { let __old = link_frame_currpos; let __nv = __old.wrapping_offset(((2 as i32)) as isize); link_frame_currpos = __nv; __nv };
            { let __old = link_frame_currlen; let __nv = __old.wrapping_add((((2 as i32)) as u64)); link_frame_currlen = __nv; __nv };
            if ((((subtype) as i32)) == ((2 as i32))) {
                if ((((link_frame_maxsize).wrapping_sub(link_frame_currlen))) < ((((6 as i32)) as u64))) {
                    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient space in link specific frame for current AP address. Required: %u octets, available: %zu octets\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8), (6 as i32), ((link_frame_maxsize).wrapping_sub(link_frame_currlen)));
                    ret = (((2 as i32)) as u32);
                    break '__lbl_mem_free;
                }
                qdf_mem_copy(((link_frame_currpos) as *mut core::ffi::c_void), ((((frame).wrapping_offset(((2 as i32)) as isize)).wrapping_offset(((2 as i32)) as isize)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                { let __old = link_frame_currpos; let __nv = __old.wrapping_offset(((6 as i32)) as isize); link_frame_currpos = __nv; __nv };
                { let __old = link_frame_currlen; let __nv = __old.wrapping_add((((6 as i32)) as u64)); link_frame_currlen = __nv; __nv };
                __qdf_trace_noop((((143 as i32)) as u32), ((b"Reassoc req: Added Current AP address field (%u octets) to link specific frame\0".as_ptr()) as *const u8), (6 as i32));
            }
        } else {
            if ((((((subtype) as i32)) == ((1 as i32)))) || (((((subtype) as i32)) == ((3 as i32))))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"Populating fixed fields for (re)assoc resp in link specific frame\0".as_ptr()) as *const u8));
                if ((sta_prof_remlen) < ((((4 as i32)) as u64))) {
                    { static mut __last_ticks__34: u64 = 0 as u64;
let mut __ticks__35: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__36: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__34).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__35))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Remaining length of STA profile %zu octets is less than length of Capability Info + length of Status Code %u\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8), sta_prof_remlen, (4 as i32));
    __last_ticks__34 = __ticks__35;
    rate_limited__36 = ((0 as i32)) != 0;
}
rate_limited__36 };
                    ret = (((27 as i32)) as u32);
                    break '__lbl_mem_free;
                }
                if ((((link_frame_maxsize).wrapping_sub(link_frame_currlen))) < ((((4 as i32)) as u64))) {
                    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient space in link specific frame for Capability Info and Status Code fields. Required: %u octets, available: %zu octets\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8), (4 as i32), ((link_frame_maxsize).wrapping_sub(link_frame_currlen)));
                    ret = (((2 as i32)) as u32);
                    break '__lbl_mem_free;
                }
                qdf_mem_copy(((link_frame_currpos) as *mut core::ffi::c_void), ((sta_prof_currpos) as *const core::ffi::c_void), (((4 as i32)) as u32));
                { let __old = link_frame_currpos; let __nv = __old.wrapping_offset(((4 as i32)) as isize); link_frame_currpos = __nv; __nv };
                { let __old = link_frame_currlen; let __nv = __old.wrapping_add((((4 as i32)) as u64)); link_frame_currlen = __nv; __nv };
                __qdf_trace_noop((((143 as i32)) as u32), ((b"Added Capability Info and Status Code fields (%u octets) to link specific frame\0".as_ptr()) as *const u8), (4 as i32));
                { let __old = sta_prof_currpos; let __nv = __old.wrapping_offset(((4 as i32)) as isize); sta_prof_currpos = __nv; __nv };
                { let __old = sta_prof_remlen; let __nv = __old.wrapping_sub((((4 as i32)) as u64)); sta_prof_remlen = __nv; __nv };
                if ((((link_frame_maxsize).wrapping_sub(link_frame_currlen))) < ((((2 as i32)) as u64))) {
                    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient space in link specific frame for AID field. Required: %u octets, available: %zu octets\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8), (2 as i32), ((link_frame_maxsize).wrapping_sub(link_frame_currlen)));
                    ret = (((2 as i32)) as u32);
                    break '__lbl_mem_free;
                }
                qdf_mem_copy(((link_frame_currpos) as *mut core::ffi::c_void), ((((frame).wrapping_offset(((2 as i32)) as isize)).wrapping_offset(((2 as i32)) as isize)) as *const core::ffi::c_void), (((2 as i32)) as u32));
                { let __old = link_frame_currpos; let __nv = __old.wrapping_offset(((2 as i32)) as isize); link_frame_currpos = __nv; __nv };
                { let __old = link_frame_currlen; let __nv = __old.wrapping_add((((2 as i32)) as u64)); link_frame_currlen = __nv; __nv };
                __qdf_trace_noop((((143 as i32)) as u32), ((b"Added AID field (%u octets) to link specific frame\0".as_ptr()) as *const u8), (2 as i32));
            } else {
                if ((((subtype) as i32)) == ((5 as i32))) {
                    __qdf_trace_noop((((143 as i32)) as u32), ((b"Populating fixed fields for probe response in link specific frame\0".as_ptr()) as *const u8));
                    if ((((link_frame_maxsize).wrapping_sub(link_frame_currlen))) < ((((8 as i32)) as u64))) {
                        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient space in link specific frame for Timestamp Info field. Required: %u octets, available: %zu octets\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8), (8 as i32), ((link_frame_maxsize).wrapping_sub(link_frame_currlen)));
                        ret = (((2 as i32)) as u32);
                        break '__lbl_mem_free;
                    }
                    if is_tsfoffset_valid {
                        { let __old = tsf; let __nv = __old.wrapping_add(((tsfoffset).wrapping_mul((((2 as i32)) as u64)))); tsf = __nv; __nv };
                    }
                    qdf_mem_copy(((link_frame_currpos) as *mut core::ffi::c_void), (((((&raw mut (tsf))) as *mut u64)) as *const core::ffi::c_void), (((8 as i32)) as u32));
                    { let __old = link_frame_currpos; let __nv = __old.wrapping_offset(((8 as i32)) as isize); link_frame_currpos = __nv; __nv };
                    { let __old = link_frame_currlen; let __nv = __old.wrapping_add((((8 as i32)) as u64)); link_frame_currlen = __nv; __nv };
                    if (!(is_beaconinterval_valid)) {
                        { static mut __last_ticks__37: u64 = 0 as u64;
let mut __ticks__38: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__39: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__37).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__38))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Beacon interval information not present in STA info field of per-STA profile\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8));
    __last_ticks__37 = __ticks__38;
    rate_limited__39 = ((0 as i32)) != 0;
}
rate_limited__39 };
                        ret = (((27 as i32)) as u32);
                        break '__lbl_mem_free;
                    }
                    if ((((link_frame_maxsize).wrapping_sub(link_frame_currlen))) < ((((2 as i32)) as u64))) {
                        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient space in link specific frame for Beacon Interval Info field. Required: %u octets, available: %zu octets\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8), (2 as i32), ((link_frame_maxsize).wrapping_sub(link_frame_currlen)));
                        ret = (((2 as i32)) as u32);
                        break '__lbl_mem_free;
                    }
                    qdf_mem_copy(((link_frame_currpos) as *mut core::ffi::c_void), (((((&raw mut (beaconinterval))) as *mut u16)) as *const core::ffi::c_void), (((2 as i32)) as u32));
                    { let __old = link_frame_currpos; let __nv = __old.wrapping_offset(((2 as i32)) as isize); link_frame_currpos = __nv; __nv };
                    { let __old = link_frame_currlen; let __nv = __old.wrapping_add((((2 as i32)) as u64)); link_frame_currlen = __nv; __nv };
                    if ((sta_prof_remlen) < ((((2 as i32)) as u64))) {
                        { static mut __last_ticks__40: u64 = 0 as u64;
let mut __ticks__41: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__42: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__40).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__41))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Remaining length of STA profile %zu octets is less than length of Capability Info %u\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8), sta_prof_remlen, (2 as i32));
    __last_ticks__40 = __ticks__41;
    rate_limited__42 = ((0 as i32)) != 0;
}
rate_limited__42 };
                        ret = (((27 as i32)) as u32);
                        break '__lbl_mem_free;
                    }
                    if ((((link_frame_maxsize).wrapping_sub(link_frame_currlen))) < ((((2 as i32)) as u64))) {
                        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient space in link specific frame for Capability Info field. Required: %u octets, available: %zu octets\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8), (2 as i32), ((link_frame_maxsize).wrapping_sub(link_frame_currlen)));
                        ret = (((2 as i32)) as u32);
                        break '__lbl_mem_free;
                    }
                    qdf_mem_copy(((link_frame_currpos) as *mut core::ffi::c_void), ((sta_prof_currpos) as *const core::ffi::c_void), (((2 as i32)) as u32));
                    { let __old = link_frame_currpos; let __nv = __old.wrapping_offset(((2 as i32)) as isize); link_frame_currpos = __nv; __nv };
                    { let __old = link_frame_currlen; let __nv = __old.wrapping_add((((2 as i32)) as u64)); link_frame_currlen = __nv; __nv };
                    { let __old = sta_prof_currpos; let __nv = __old.wrapping_offset(((2 as i32)) as isize); sta_prof_currpos = __nv; __nv };
                    { let __old = sta_prof_remlen; let __nv = __old.wrapping_sub((((2 as i32)) as u64)); sta_prof_remlen = __nv; __nv };
                }
            }
        }
        sta_prof_iesection = sta_prof_currpos;
        sta_prof_iesection_len = sta_prof_remlen;
        ninherit_elemlist_len = (0 as u64);
        ninherit_elemlist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ninherit_elemextlist_len = (0 as u64);
        ninherit_elemextlist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ret = util_get_noninheritlists(sta_prof_iesection, sta_prof_iesection_len, (((&raw mut (ninherit_elemlist))) as *mut *mut u8), (((&raw mut (ninherit_elemlist_len))) as *mut u64), (((&raw mut (ninherit_elemextlist))) as *mut *mut u8), (((&raw mut (ninherit_elemextlist_len))) as *mut u64));
        if (((0 as u32)) != (ret)) {
            break '__lbl_mem_free;
        }
        reportingsta_ie = ((util_find_eid((0 as u8), frame_iesection, frame_iesection_len)) as *const u8);
        if ((((((((subtype) as i32)) == ((0 as i32)))) || (((((subtype) as i32)) == ((2 as i32)))))) || (((((subtype) as i32)) == ((5 as i32))))) {
            if (!(!(reportingsta_ie).is_null())) {
                { static mut __last_ticks__43: u64 = 0 as u64;
let mut __ticks__44: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__45: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__43).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__44))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SSID element not found in reporting STA of the frame.\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8));
    __last_ticks__43 = __ticks__44;
    rate_limited__45 = ((0 as i32)) != 0;
}
rate_limited__45 };
                ret = (((27 as i32)) as u32);
                break '__lbl_mem_free;
            }
        } else {
            if !(reportingsta_ie).is_null() {
                { static mut __last_ticks__46: u64 = 0 as u64;
let mut __ticks__47: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__48: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__46).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__47))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SSID element found for reporting STA for (re)association response. It should not be present.\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8));
    __last_ticks__46 = __ticks__47;
    rate_limited__48 = ((0 as i32)) != 0;
}
rate_limited__48 };
                ret = (((27 as i32)) as u32);
                break '__lbl_mem_free;
            }
            sta_prof_ie = util_find_eid((0 as u8), sta_prof_iesection, sta_prof_iesection_len);
            if !(sta_prof_ie).is_null() {
                { static mut __last_ticks__49: u64 = 0 as u64;
let mut __ticks__50: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__51: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__49).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__50))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SSID element found in STA profile for (re)association response. It should not be present.\0".as_ptr()) as *const u8), ((b"util_gen_link_reqrsp_cmn\0".as_ptr()) as *const u8));
    __last_ticks__49 = __ticks__50;
    rate_limited__51 = ((0 as i32)) != 0;
}
rate_limited__51 };
                ret = (((27 as i32)) as u32);
                break '__lbl_mem_free;
            }
        }
        reportingsta_ie = (if !(reportingsta_ie).is_null() { reportingsta_ie } else { ((frame_iesection) as *const u8) });
        ret = util_validate_reportingsta_ie(reportingsta_ie, ((frame_iesection) as *const u8), frame_iesection_len);
        if (((0 as u32)) != (ret)) {
            break '__lbl_mem_free;
        }
        reportingsta_ie_size = (((((((*(reportingsta_ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u64);
        '__kf_loop_1: while (((((((((((reportingsta_ie).wrapping_offset((reportingsta_ie_size) as isize)) as usize as isize).wrapping_sub((frame_iesection) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)) <= (frame_iesection_len)) {
            if (((((((*(reportingsta_ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*(reportingsta_ie).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((107 as i32))))) {
                if ((((((subtype) as i32)) == ((5 as i32)))) && (((reportingsta_ie) == (((mlieseq) as *const u8))))) {
                    ret = util_add_mlie_for_prb_rsp_gen(reportingsta_ie, (((*(reportingsta_ie).wrapping_offset(((1 as i32)) as isize))) as u64), (((&raw mut (link_frame_currpos))) as *mut *mut u8), (((&raw mut (link_frame_currlen))) as *mut u64), link_frame_maxsize, linkid);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_mem_free;
                    }
                }
                if (((((((((((reportingsta_ie).wrapping_offset((reportingsta_ie_size) as isize)) as usize as isize).wrapping_sub((frame_iesection) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)) == (frame_iesection_len)) {
                    __qdf_trace_noop((((143 as i32)) as u32), ((b"break while bml ie is the last one\0".as_ptr()) as *const u8));
                    break '__kf_loop_1;
                }
                { let __old = reportingsta_ie; let __nv = __old.wrapping_offset((reportingsta_ie_size) as isize); reportingsta_ie = __nv; __nv };
                ret = util_validate_reportingsta_ie(reportingsta_ie, ((frame_iesection) as *const u8), frame_iesection_len);
                if (((0 as u32)) != (ret)) {
                    break '__lbl_mem_free;
                }
                reportingsta_ie_size = (((((((*(reportingsta_ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u64);
                '__kf_loop_2: while (((((((*(reportingsta_ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((242 as i32)))) && ((((((((((((reportingsta_ie).wrapping_offset((reportingsta_ie_size) as isize)) as usize as isize).wrapping_sub((frame_iesection) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)) <= (frame_iesection_len)))) {
                    if (((((((((((reportingsta_ie).wrapping_offset((reportingsta_ie_size) as isize)) as usize as isize).wrapping_sub((frame_iesection) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)) == (frame_iesection_len)) {
                        break '__kf_loop_2;
                    }
                    { let __old = reportingsta_ie; let __nv = __old.wrapping_offset((reportingsta_ie_size) as isize); reportingsta_ie = __nv; __nv };
                    ret = util_validate_reportingsta_ie(reportingsta_ie, ((frame_iesection) as *const u8), frame_iesection_len);
                    if (((0 as u32)) != (ret)) {
                        break '__lbl_mem_free;
                    }
                    reportingsta_ie_size = (((((((*(reportingsta_ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u64);
                }
                continue '__kf_loop_1;
            }
            sta_prof_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            sta_prof_ie_size = (0 as u64);
            if (sta_prof_iesection_len) != 0 {
                if (((((*(reportingsta_ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32))) {
                    sta_prof_ie = util_find_extn_eid((*(reportingsta_ie).wrapping_offset(((0 as i32)) as isize)), (*(reportingsta_ie).wrapping_offset(((2 as i32)) as isize)), sta_prof_iesection, sta_prof_iesection_len);
                } else {
                    sta_prof_ie = util_find_eid((*(reportingsta_ie).wrapping_offset(((0 as i32)) as isize)), sta_prof_iesection, sta_prof_iesection_len);
                }
            }
            if (!(!(sta_prof_ie).is_null())) {
                is_in_noninheritlist = ((0 as i32)) != 0;
                ret = util_eval_ie_in_noninheritlist(((reportingsta_ie) as *mut u8), reportingsta_ie_size, ninherit_elemlist, ninherit_elemlist_len, ninherit_elemextlist, ninherit_elemextlist_len, (((&raw mut (is_in_noninheritlist))) as *mut bool));
                if (((0 as u32)) != (ret)) {
                    break '__lbl_mem_free;
                }
                if (!(is_in_noninheritlist)) {
                    if (((link_frame_currpos).wrapping_offset((reportingsta_ie_size) as isize)) <= ((link_frame).wrapping_offset((link_frame_maxsize) as isize))) {
                        qdf_mem_copy(((link_frame_currpos) as *mut core::ffi::c_void), ((reportingsta_ie) as *const core::ffi::c_void), ((reportingsta_ie_size) as u32));
                        { let __old = link_frame_currpos; let __nv = __old.wrapping_offset((reportingsta_ie_size) as isize); link_frame_currpos = __nv; __nv };
                        { let __old = link_frame_currlen; let __nv = __old.wrapping_add(reportingsta_ie_size); link_frame_currlen = __nv; __nv };
                        if (((((*(reportingsta_ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32))) {
                        } else {
                        }
                    } else {
                        if (((((*(reportingsta_ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32))) {
                        } else {
                        }
                        ret = (((2 as i32)) as u32);
                        break '__lbl_mem_free;
                    }
                } else {
                    if (((((*(reportingsta_ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32))) {
                    } else {
                    }
                }
            } else {
                ret = util_validate_sta_prof_ie(((sta_prof_ie) as *const u8), ((sta_prof_iesection) as *const u8), sta_prof_iesection_len);
                if (((0 as u32)) != (ret)) {
                    break '__lbl_mem_free;
                }
                sta_prof_ie_size = (((((((*(sta_prof_ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u64);
                sta_prof_iesection_remlen = ((sta_prof_iesection_len).wrapping_sub(((((((((sta_prof_ie) as usize as isize).wrapping_sub((sta_prof_iesection) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)));
                if (((((((*(reportingsta_ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((221 as i32)))) && (((sta_prof_iesection_remlen) >= ((((7 as i32)) as u64))))) {
                } else {
                    if (((link_frame_currpos).wrapping_offset((sta_prof_ie_size) as isize)) <= ((link_frame).wrapping_offset((link_frame_maxsize) as isize))) {
                        qdf_mem_copy(((link_frame_currpos) as *mut core::ffi::c_void), ((sta_prof_ie) as *const core::ffi::c_void), ((sta_prof_ie_size) as u32));
                        { let __old = link_frame_currpos; let __nv = __old.wrapping_offset((sta_prof_ie_size) as isize); link_frame_currpos = __nv; __nv };
                        { let __old = link_frame_currlen; let __nv = __old.wrapping_add(sta_prof_ie_size); link_frame_currlen = __nv; __nv };
                        if (((((*(reportingsta_ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32))) {
                        } else {
                        }
                        (*(sta_prof_ie).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                    } else {
                        if (((((*(sta_prof_ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32))) {
                        } else {
                        }
                        ret = (((2 as i32)) as u32);
                        break '__lbl_mem_free;
                    }
                }
            }
            if (((((((((((reportingsta_ie).wrapping_offset((reportingsta_ie_size) as isize)) as usize as isize).wrapping_sub((frame_iesection) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)) == (frame_iesection_len)) {
                break '__kf_loop_1;
            }
            { let __old = reportingsta_ie; let __nv = __old.wrapping_offset((reportingsta_ie_size) as isize); reportingsta_ie = __nv; __nv };
            ret = util_validate_reportingsta_ie(reportingsta_ie, ((frame_iesection) as *const u8), frame_iesection_len);
            if (((0 as u32)) != (ret)) {
                break '__lbl_mem_free;
            }
            reportingsta_ie_size = (((((((*(reportingsta_ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u64);
        }
        sta_prof_iesection_currpos = sta_prof_iesection;
        sta_prof_iesection_remlen = sta_prof_iesection_len;
        '__kf_loop_3: while ((sta_prof_iesection_remlen) > ((0 as u64))) {
            sta_prof_ie = sta_prof_iesection_currpos;
            ret = util_validate_sta_prof_ie(((sta_prof_ie) as *const u8), ((sta_prof_iesection_currpos) as *const u8), sta_prof_iesection_remlen);
            if (((0 as u32)) != (ret)) {
                break '__lbl_mem_free;
            }
            sta_prof_ie_size = (((((((*(sta_prof_ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u64);
            if (!(((*(sta_prof_ie).wrapping_offset(((0 as i32)) as isize))) != 0)) {
                { let __old = sta_prof_iesection_currpos; let __nv = __old.wrapping_offset((sta_prof_ie_size) as isize); sta_prof_iesection_currpos = __nv; __nv };
                { let __old = sta_prof_iesection_remlen; let __nv = __old.wrapping_sub(sta_prof_ie_size); sta_prof_iesection_remlen = __nv; __nv };
                continue '__kf_loop_3;
            }
            if (((link_frame_currpos).wrapping_offset((sta_prof_ie_size) as isize)) <= ((link_frame).wrapping_offset((link_frame_maxsize) as isize))) {
                qdf_mem_copy(((link_frame_currpos) as *mut core::ffi::c_void), ((sta_prof_ie) as *const core::ffi::c_void), ((sta_prof_ie_size) as u32));
                { let __old = link_frame_currpos; let __nv = __old.wrapping_offset((sta_prof_ie_size) as isize); link_frame_currpos = __nv; __nv };
                { let __old = link_frame_currlen; let __nv = __old.wrapping_add(sta_prof_ie_size); link_frame_currlen = __nv; __nv };
                if (((((*(reportingsta_ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32))) {
                } else {
                }
                (*(sta_prof_ie).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
            } else {
                if (((((*(sta_prof_ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32))) {
                } else {
                }
                ret = (((2 as i32)) as u32);
                break '__lbl_mem_free;
            }
            { let __old = sta_prof_iesection_currpos; let __nv = __old.wrapping_offset((sta_prof_ie_size) as isize); sta_prof_iesection_currpos = __nv; __nv };
            { let __old = sta_prof_iesection_remlen; let __nv = __old.wrapping_sub(sta_prof_ie_size); sta_prof_iesection_remlen = __nv; __nv };
        }
        link_frame_hdr = ((link_frame) as *mut wlan_frame_hdr);
        if ((((((subtype) as i32)) == ((0 as i32)))) || (((((subtype) as i32)) == ((2 as i32))))) {
            qdf_mem_copy((((((&raw mut (*(link_frame_hdr)).i_addr3)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (link_addr))) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            qdf_mem_copy((((((&raw mut (*(link_frame_hdr)).i_addr2)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (reportedmacaddr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            qdf_mem_copy((((((&raw mut (*(link_frame_hdr)).i_addr1)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (link_addr))) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            (*((((&raw mut (*(link_frame_hdr)).i_fc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
            (*((((&raw mut (*(link_frame_hdr)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
        } else {
            if ((((subtype) as i32)) == ((5 as i32))) {
                qdf_mem_copy((((((&raw mut (*(link_frame_hdr)).i_addr3)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (reportedmacaddr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                qdf_mem_copy((((((&raw mut (*(link_frame_hdr)).i_addr2)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (reportedmacaddr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                qdf_mem_copy((((((&raw mut (*(link_frame_hdr)).i_addr1)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (link_addr))) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                (*((((&raw mut (*(link_frame_hdr)).i_fc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((80 as i32)) as u8);
                (*((((&raw mut (*(link_frame_hdr)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
            } else {
                qdf_mem_copy((((((&raw mut (*(link_frame_hdr)).i_addr3)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (reportedmacaddr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                qdf_mem_copy((((((&raw mut (*(link_frame_hdr)).i_addr2)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (reportedmacaddr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                qdf_mem_copy((((((&raw mut (*(link_frame_hdr)).i_addr1)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (link_addr))) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                (*((((&raw mut (*(link_frame_hdr)).i_fc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((16 as i32)) as u8);
                (*((((&raw mut (*(link_frame_hdr)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
            }
        }
        __qdf_trace_noop((((143 as i32)) as u32), ((b"subtype:%u addr3:%pM addr2:%pM addr1:%pM\0".as_ptr()) as *const u8), ((subtype) as i32), (((&raw mut (*(link_frame_hdr)).i_addr3)) as *mut u8), (((&raw mut (*(link_frame_hdr)).i_addr2)) as *mut u8), (((&raw mut (*(link_frame_hdr)).i_addr1)) as *mut u8));
        (*(link_frame_len)) = link_frame_currlen;
        ret = (0 as u32);
    } // label: mem_free
    __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
    return ret;
    0 as u32
}

// source line 3150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_gen_link_assoc_req(mut frame: *mut u8, mut frame_len: u64, mut isreassoc: bool, mut link_id: u8, mut link_addr: qdf_mac_addr, mut link_frame: *mut u8, mut link_frame_maxsize: u64, mut link_frame_len: *mut u64) -> u32 {
    return util_gen_link_reqrsp_cmn(frame, frame_len, (((if (((isreassoc) as i32)) != 0 { (2 as i32) } else { (0 as i32) })) as u8), link_id, link_addr, (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr), link_frame, link_frame_maxsize, link_frame_len);
}

// source line 3165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_gen_link_assoc_rsp(mut frame: *mut u8, mut frame_len: u64, mut isreassoc: bool, mut link_id: u8, mut link_addr: qdf_mac_addr, mut link_frame: *mut u8, mut link_frame_maxsize: u64, mut link_frame_len: *mut u64) -> u32 {
    return util_gen_link_reqrsp_cmn(frame, frame_len, (((if (((isreassoc) as i32)) != 0 { (3 as i32) } else { (1 as i32) })) as u8), link_id, link_addr, (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr), link_frame, link_frame_maxsize, link_frame_len);
}

// source line 3180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_gen_link_probe_rsp(mut frame: *mut u8, mut frame_len: u64, mut link_id: u8, mut link_addr: qdf_mac_addr, mut link_frame: *mut u8, mut link_frame_maxsize: u64, mut link_frame_len: *mut u64) -> u32 {
    return util_gen_link_reqrsp_cmn(frame, frame_len, (((5 as i32)) as u8), link_id, link_addr, (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr), link_frame, link_frame_maxsize, link_frame_len);
}

// source line 3194
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_gen_link_probe_rsp_by_mld_addr(mut frame: *mut u8, mut frame_len: u64, mut link_id: u8, mut link_addr: qdf_mac_addr, mut ml_probe_mld_addr: qdf_mac_addr, mut link_frame: *mut u8, mut link_frame_maxsize: u64, mut link_frame_len: *mut u64) -> u32 {
    return util_gen_link_reqrsp_cmn(frame, frame_len, (((5 as i32)) as u8), link_id, link_addr, (((&raw mut (ml_probe_mld_addr))) as *mut qdf_mac_addr), link_frame, link_frame_maxsize, link_frame_len);
}

// source line 3209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_find_mlie(mut buf: *mut u8, mut buflen: u64, mut mlieseq: *mut *mut u8, mut mlieseqlen: *mut u64) -> u32 {
    let mut bufboundary: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ieseq: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ieseqlen: u64 = 0 as u64;
    let mut currie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut successorfrag: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (((((((!(!(buf).is_null()))) || ((!((buflen) != 0))))) || ((!(!(mlieseq).is_null()))))) || ((!(!(mlieseqlen).is_null())))) {
        return (((29 as i32)) as u32);
    }
    (*(mlieseq)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(mlieseqlen)) = (0 as u64);
    ieseq = util_find_extn_eid((((255 as i32)) as u8), (((107 as i32)) as u8), buf, buflen);
    if (!(!(ieseq).is_null())) {
        return (0 as u32);
    }
    bufboundary = (buf).wrapping_offset((buflen) as isize);
    if (((ieseq).wrapping_offset(((2 as i32)) as isize)) > (bufboundary)) {
        return (((4 as i32)) as u32);
    }
    ieseqlen = (((((2 as i32)).wrapping_add((((*(ieseq).wrapping_offset(((1 as i32)) as isize))) as i32)))) as u64);
    if ((ieseqlen) < ((5u64))) {
        return (((27 as i32)) as u32);
    }
    if (((ieseq).wrapping_offset((ieseqlen) as isize)) > (bufboundary)) {
        return (((4 as i32)) as u32);
    }
    currie = ieseq;
    successorfrag = util_get_successorfrag(currie, buf, buflen);
    '__kf_loop_1: while !(successorfrag).is_null() {
        if (((((*(currie).wrapping_offset(((1 as i32)) as isize))) as i32)) != ((255 as i32))) {
            return (((27 as i32)) as u32);
        }
        if (((((*(successorfrag).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) {
            return (((27 as i32)) as u32);
        }
        { let __old = ieseqlen; let __nv = __old.wrapping_add((((((2 as i32)).wrapping_add((((*(successorfrag).wrapping_offset(((1 as i32)) as isize))) as i32)))) as u64)); ieseqlen = __nv; __nv };
        currie = successorfrag;
        successorfrag = util_get_successorfrag(currie, buf, buflen);
    }
    (*(mlieseq)) = ieseq;
    (*(mlieseqlen)) = ieseqlen;
    return (0 as u32);
}

// source line 3291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_find_mlie_for_ml_probe_resp_by_mldaddr(mut buf: *mut u8, mut buflen: u64, mut mlieseq: *mut *mut u8, mut mlieseqlen: *mut u64, mut mld_addr: qdf_mac_addr) -> u32 {
    let mut ieseq: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut bufboundary: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ieseqlen: u64 = 0 as u64;
    let mut buf_parsed_len: u64 = 0 as u64;
    let mut ieseq_mldaddr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut status: u32 = 0 as u32;
    if (((((((!(!(buf).is_null()))) || ((!((buflen) != 0))))) || ((!(!(mlieseq).is_null()))))) || ((!(!(mlieseqlen).is_null())))) {
        return (((29 as i32)) as u32);
    }
    (*(mlieseq)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(mlieseqlen)) = (0 as u64);
    buf_parsed_len = (0 as u64);
    bufboundary = (buf).wrapping_offset((buflen) as isize);
    '__kf_loop_1: while ((buflen) > (buf_parsed_len)) {
        status = util_find_mlie_by_variant((buf).wrapping_offset((buf_parsed_len) as isize), ((buflen).wrapping_sub(buf_parsed_len)), (((&raw mut (ieseq))) as *mut *mut u8), (((&raw mut (ieseqlen))) as *mut u64), (0 as i32));
        if (((0 as u32)) != (status)) {
            return status;
        }
        if (!(!(ieseq).is_null())) {
            return (0 as u32);
        }
        status = util_get_bvmlie_mldmacaddr(ieseq, ieseqlen, (((&raw mut (ieseq_mldaddr))) as *mut qdf_mac_addr));
        if (((0 as u32)) != (status)) {
            return status;
        }
        if qdf_is_macaddr_equal((((((&raw mut (ieseq_mldaddr))) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (mld_addr))) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"Basic variant Multi-link element with MLD mac addr %pM found\0".as_ptr()) as *const u8), (((&raw mut (ieseq_mldaddr).bytes)) as *mut u8));
            break '__kf_loop_1;
        }
        buf_parsed_len = (((((((((ieseq).wrapping_offset((ieseqlen) as isize)) as usize as isize).wrapping_sub((buf) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64);
        ieseq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ieseqlen = (0 as u64);
    }
    if (!(!(ieseq).is_null())) {
        return (0 as u32);
    }
    if (((ieseq).wrapping_offset(((2 as i32)) as isize)) > (bufboundary)) {
        return (((4 as i32)) as u32);
    }
    if ((ieseqlen) < ((5u64))) {
        return (((27 as i32)) as u32);
    }
    if (((ieseq).wrapping_offset((ieseqlen) as isize)) > (bufboundary)) {
        return (((4 as i32)) as u32);
    }
    (*(mlieseq)) = ieseq;
    (*(mlieseqlen)) = ieseqlen;
    return (0 as u32);
}

// source line 3361
#[inline(always)]
unsafe extern "C" fn util_validate_bv_mlie_min_seq_len(mut mlieseqlen: u64) -> u32 {
    let mut parsed_len: u64 = (5u64);
    if ((mlieseqlen) < (((parsed_len).wrapping_add((((1 as i32)) as u64))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload of len %zu doesn't accommodate the mandatory BV ML IE Common info len field\0".as_ptr()) as *const u8), ((b"util_validate_bv_mlie_min_seq_len\0".as_ptr()) as *const u8), mlieseqlen);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    { let __old = parsed_len; let __nv = __old.wrapping_add((((1 as i32)) as u64)); parsed_len = __nv; __nv };
    if ((mlieseqlen) < (((parsed_len).wrapping_add((((6 as i32)) as u64))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload of len %zu doesn't accommodate the mandatory MLD addr\0".as_ptr()) as *const u8), ((b"util_validate_bv_mlie_min_seq_len\0".as_ptr()) as *const u8), mlieseqlen);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 3382
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_find_mlie_by_variant(mut buf: *mut u8, mut buflen: u64, mut mlieseq: *mut *mut u8, mut mlieseqlen: *mut u64, mut variant: i32) -> u32 {
    let mut ieseq: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ieseqlen: u64 = 0 as u64;
    let mut status: u32 = 0 as u32;
    let mut ml_variant: i32 = 0 as i32;
    let mut buf_parsed_len: u64 = 0 as u64;
    if (((((((!(!(buf).is_null()))) || ((!((buflen) != 0))))) || ((!(!(mlieseq).is_null()))))) || ((!(!(mlieseqlen).is_null())))) {
        return (((29 as i32)) as u32);
    }
    if ((variant) >= ((5 as i32))) {
        return (((27 as i32)) as u32);
    }
    ieseq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ieseqlen = (0 as u64);
    (*(mlieseq)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(mlieseqlen)) = (0 as u64);
    buf_parsed_len = (0 as u64);
    '__kf_loop_1: while ((buflen) > (buf_parsed_len)) {
        status = util_find_mlie((buf).wrapping_offset((buf_parsed_len) as isize), ((buflen).wrapping_sub(buf_parsed_len)), (((&raw mut (ieseq))) as *mut *mut u8), (((&raw mut (ieseqlen))) as *mut u64));
        if (((0 as u32)) != (status)) {
            return status;
        }
        if (!(!(ieseq).is_null())) {
            return (0 as u32);
        }
        status = util_get_mlie_variant(ieseq, ieseqlen, (((&raw mut (ml_variant))) as *mut i32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get Multi-link element variant\0".as_ptr()) as *const u8), ((b"util_find_mlie_by_variant\0".as_ptr()) as *const u8));
            return status;
        }
        if ((ml_variant) == (variant)) {
            (*(mlieseq)) = ieseq;
            (*(mlieseqlen)) = ieseqlen;
            return (0 as u32);
        }
        buf_parsed_len = (((((((((ieseq).wrapping_offset((ieseqlen) as isize)) as usize as isize).wrapping_sub((buf) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64);
    }
    return (((4 as i32)) as u32);
}

// source line 3439
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_get_mlie_common_info_len(mut mlieseq: *mut u8, mut mlieseqlen: u64, mut commoninfo_len: *mut u8) -> u32 {
    let mut mlie_fixed: *mut wlan_ie_multilink = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_multilink);
    let mut variant: u32 = 0 as u32;
    let mut mlcontrol: u16 = 0 as u16;
    if (((((!(!(mlieseq).is_null()))) || ((!((mlieseqlen) != 0))))) || ((!(!(commoninfo_len).is_null())))) {
        return (((29 as i32)) as u32);
    }
    if ((mlieseqlen) < ((5u64))) {
        return (((4 as i32)) as u32);
    }
    mlie_fixed = ((mlieseq) as *mut wlan_ie_multilink);
    if ((((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id)) as *const u8)) as i32)) != ((255 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id_ext)) as *const u8)) as i32)) != ((107 as i32))))) {
        return (((4 as i32)) as u32);
    }
    mlcontrol = core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).mlcontrol)) as *const u16);
    variant = ((((((mlcontrol) as i32)) & ((7 as i32)))) as u32);
    if ((variant) != ((0 as u32))) {
        return (((4 as i32)) as u32);
    }
    if (((12 as u64)) > (mlieseqlen)) {
        return (((27 as i32)) as u32);
    }
    (*(commoninfo_len)) = (*((mlieseq).wrapping_offset(((5u64)) as isize)));
    return (0 as u32);
}

// source line 3480
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_get_bvmlie_bssparamchangecnt(mut mlieseq: *mut u8, mut mlieseqlen: u64, mut bssparamchangecntfound: *mut bool, mut bssparamchangecnt: *mut u8) -> u32 {
    let mut mlie_fixed: *mut wlan_ie_multilink = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_multilink);
    let mut variant: u32 = 0 as u32;
    let mut mlcontrol: u16 = 0 as u16;
    let mut presencebitmap: u16 = 0 as u16;
    let mut commoninfo: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut commoninfolen: u8 = 0 as u8;
    let mut mldcap_offset: u64 = 0 as u64;
    if (((((((!(!(mlieseq).is_null()))) || ((!((mlieseqlen) != 0))))) || ((!(!(bssparamchangecntfound).is_null()))))) || ((!(!(bssparamchangecnt).is_null())))) {
        return (((29 as i32)) as u32);
    }
    (*(bssparamchangecntfound)) = ((0 as i32)) != 0;
    (*(bssparamchangecnt)) = (0 as u8);
    if ((mlieseqlen) < ((5u64))) {
        return (((4 as i32)) as u32);
    }
    mlie_fixed = ((mlieseq) as *mut wlan_ie_multilink);
    if ((((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id)) as *const u8)) as i32)) != ((255 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id_ext)) as *const u8)) as i32)) != ((107 as i32))))) {
        return (((4 as i32)) as u32);
    }
    mlcontrol = core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).mlcontrol)) as *const u16);
    variant = ((((((mlcontrol) as i32)) & ((7 as i32)))) as u32);
    if ((variant) != ((0 as u32))) {
        return (((11 as i32)) as u32);
    }
    presencebitmap = ((((((((mlcontrol) as i32)) >> (((4 as i32)) as u32))) & ((4095 as i32)))) as u16);
    if (((0 as u32)) != (util_validate_bv_mlie_min_seq_len(mlieseqlen))) {
        return (((4 as i32)) as u32);
    }
    commoninfo = (mlieseq).wrapping_offset(((5u64)) as isize);
    commoninfolen = (*((mlieseq).wrapping_offset(((5u64)) as isize)));
    mldcap_offset = (((1 as i32)) as u64);
    { let __old = mldcap_offset; let __nv = __old.wrapping_add((((6 as i32)) as u64)); mldcap_offset = __nv; __nv };
    if (((((presencebitmap) as i32)) & ((((((1 as u64)) as u16)) as i32)))) != 0 {
        { let __old = mldcap_offset; let __nv = __old.wrapping_add((((1 as i32)) as u64)); mldcap_offset = __nv; __nv };
        if (((((5u64)).wrapping_add(mldcap_offset))) > (mlieseqlen)) {
            return (((27 as i32)) as u32);
        }
    }
    if (((((presencebitmap) as i32)) & ((((((2 as u64)) as u16)) as i32)))) != 0 {
        if ((((commoninfolen) as u64)) < (((mldcap_offset).wrapping_add((((1 as i32)) as u64))))) {
            return (((27 as i32)) as u32);
        }
        if (((((((5u64)).wrapping_add(mldcap_offset))).wrapping_add((((1 as i32)) as u64)))) > (mlieseqlen)) {
            return (((27 as i32)) as u32);
        }
        (*(bssparamchangecntfound)) = ((1 as i32)) != 0;
        (*(bssparamchangecnt)) = (*((commoninfo).wrapping_offset((mldcap_offset) as isize)));
    }
    return (0 as u32);
}

// source line 3554
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_get_mlie_variant(mut mlieseq: *mut u8, mut mlieseqlen: u64, mut variant: *mut i32) -> u32 {
    let mut mlie_fixed: *mut wlan_ie_multilink = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_multilink);
    let mut var: u32 = 0 as u32;
    let mut mlcontrol: u16 = 0 as u16;
    if (((((!(!(mlieseq).is_null()))) || ((!((mlieseqlen) != 0))))) || ((!(!(variant).is_null())))) {
        return (((29 as i32)) as u32);
    }
    if ((mlieseqlen) < ((5u64))) {
        return (((4 as i32)) as u32);
    }
    mlie_fixed = ((mlieseq) as *mut wlan_ie_multilink);
    if ((((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id)) as *const u8)) as i32)) != ((255 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id_ext)) as *const u8)) as i32)) != ((107 as i32))))) {
        return (((4 as i32)) as u32);
    }
    mlcontrol = core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).mlcontrol)) as *const u16);
    var = ((((((mlcontrol) as i32)) & ((7 as i32)))) as u32);
    if ((var) >= ((((5 as i32)) as u32))) {
        return (((27 as i32)) as u32);
    }
    (*(variant)) = ((var) as i32);
    return (0 as u32);
}

// source line 3585
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_get_bvmlie_eml_cap(mut mlieseq: *mut u8, mut mlieseqlen: u64, mut eml_cap_found: *mut bool, mut eml_cap: *mut u16) -> u32 {
    let mut mlie_fixed: *mut wlan_ie_multilink = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_multilink);
    let mut variant: u32 = 0 as u32;
    let mut mlcontrol: u16 = 0 as u16;
    let mut eml_cap_offset: u8 = 0 as u8;
    let mut commoninfo_len: u8 = 0 as u8;
    let mut presencebitmap: u16 = 0 as u16;
    if (((((((!(!(mlieseq).is_null()))) || ((!((mlieseqlen) != 0))))) || ((!(!(eml_cap_found).is_null()))))) || ((!(!(eml_cap).is_null())))) {
        return (((29 as i32)) as u32);
    }
    (*(eml_cap)) = (0 as u16);
    (*(eml_cap_found)) = ((0 as i32)) != 0;
    if ((mlieseqlen) < ((5u64))) {
        return (((4 as i32)) as u32);
    }
    mlie_fixed = ((mlieseq) as *mut wlan_ie_multilink);
    if ((((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id)) as *const u8)) as i32)) != ((255 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id_ext)) as *const u8)) as i32)) != ((107 as i32))))) {
        return (((4 as i32)) as u32);
    }
    mlcontrol = core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).mlcontrol)) as *const u16);
    variant = ((((((mlcontrol) as i32)) & ((7 as i32)))) as u32);
    if ((variant) != ((0 as u32))) {
        return (((4 as i32)) as u32);
    }
    presencebitmap = ((((((((mlcontrol) as i32)) >> (((4 as i32)) as u32))) & ((4095 as i32)))) as u16);
    eml_cap_offset = (((7 as i32)) as u8);
    if (((((presencebitmap) as i32)) & ((((((1 as u64)) as u16)) as i32)))) != 0 {
        { let __old = eml_cap_offset; let __nv = __old.wrapping_add((((1 as i32)) as u8)); eml_cap_offset = __nv; __nv };
    }
    if (((((presencebitmap) as i32)) & ((((((2 as u64)) as u16)) as i32)))) != 0 {
        { let __old = eml_cap_offset; let __nv = __old.wrapping_add((((1 as i32)) as u8)); eml_cap_offset = __nv; __nv };
    }
    if (((((presencebitmap) as i32)) & ((((((4 as u64)) as u16)) as i32)))) != 0 {
        { let __old = eml_cap_offset; let __nv = __old.wrapping_add((((2 as i32)) as u8)); eml_cap_offset = __nv; __nv };
    }
    if (((((presencebitmap) as i32)) & ((((((8 as u64)) as u16)) as i32)))) != 0 {
        if ((mlieseqlen) < ((6 as u64))) {
            return (((27 as i32)) as u32);
        }
        commoninfo_len = (*((mlieseq).wrapping_offset(((5u64)) as isize)));
        if ((((commoninfo_len) as i32)) < (((((eml_cap_offset) as i32)).wrapping_add((2 as i32))))) {
            return (((27 as i32)) as u32);
        }
        if ((mlieseqlen) < ((((((5u64)).wrapping_add(((eml_cap_offset) as u64)))).wrapping_add((((2 as i32)) as u64))))) {
            return (((27 as i32)) as u32);
        }
        (*(eml_cap_found)) = ((1 as i32)) != 0;
        (*(eml_cap)) = (*(((((mlieseq).wrapping_offset(((5u64)) as isize)).wrapping_offset((((eml_cap_offset) as i32)) as isize)) as *mut u16)));
    }
    return (0 as u32);
}

// source line 3669
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_get_bvmlie_msd_cap(mut mlieseq: *mut u8, mut mlieseqlen: u64, mut msd_cap_found: *mut bool, mut msd_cap: *mut u16) -> u32 {
    let mut mlie_fixed: *mut wlan_ie_multilink = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_multilink);
    let mut variant: u32 = 0 as u32;
    let mut mlcontrol: u16 = 0 as u16;
    let mut msd_cap_offset: u8 = 0 as u8;
    let mut commoninfo_len: u8 = 0 as u8;
    let mut presencebitmap: u16 = 0 as u16;
    if (((((((!(!(mlieseq).is_null()))) || ((!((mlieseqlen) != 0))))) || ((!(!(msd_cap_found).is_null()))))) || ((!(!(msd_cap).is_null())))) {
        return (((29 as i32)) as u32);
    }
    (*(msd_cap)) = (0 as u16);
    (*(msd_cap_found)) = ((0 as i32)) != 0;
    if ((mlieseqlen) < ((5u64))) {
        return (((4 as i32)) as u32);
    }
    mlie_fixed = ((mlieseq) as *mut wlan_ie_multilink);
    if ((((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id)) as *const u8)) as i32)) != ((255 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id_ext)) as *const u8)) as i32)) != ((107 as i32))))) {
        return (((4 as i32)) as u32);
    }
    mlcontrol = core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).mlcontrol)) as *const u16);
    variant = ((((((mlcontrol) as i32)) & ((7 as i32)))) as u32);
    if ((variant) != ((0 as u32))) {
        return (((4 as i32)) as u32);
    }
    presencebitmap = ((((((((mlcontrol) as i32)) >> (((4 as i32)) as u32))) & ((4095 as i32)))) as u16);
    msd_cap_offset = (((7 as i32)) as u8);
    if (((((presencebitmap) as i32)) & ((((((1 as u64)) as u16)) as i32)))) != 0 {
        { let __old = msd_cap_offset; let __nv = __old.wrapping_add((((1 as i32)) as u8)); msd_cap_offset = __nv; __nv };
    }
    if (((((presencebitmap) as i32)) & ((((((2 as u64)) as u16)) as i32)))) != 0 {
        { let __old = msd_cap_offset; let __nv = __old.wrapping_add((((1 as i32)) as u8)); msd_cap_offset = __nv; __nv };
    }
    if (((((presencebitmap) as i32)) & ((((((4 as u64)) as u16)) as i32)))) != 0 {
        if ((mlieseqlen) < ((6 as u64))) {
            return (((27 as i32)) as u32);
        }
        commoninfo_len = (*((mlieseq).wrapping_offset(((5u64)) as isize)));
        if ((((commoninfo_len) as i32)) < (((((msd_cap_offset) as i32)).wrapping_add((2 as i32))))) {
            return (((27 as i32)) as u32);
        }
        if ((mlieseqlen) < ((((((5u64)).wrapping_add(((msd_cap_offset) as u64)))).wrapping_add((((2 as i32)) as u64))))) {
            return (((27 as i32)) as u32);
        }
        (*(msd_cap_found)) = ((1 as i32)) != 0;
        (*(msd_cap)) = (*(((((mlieseq).wrapping_offset(((5u64)) as isize)).wrapping_offset((((msd_cap_offset) as i32)) as isize)) as *mut u16)));
    } else {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"MSD caps not found in assoc rsp\0".as_ptr()) as *const u8));
    }
    return (0 as u32);
}

// source line 3753
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_get_bvmlie_mldmacaddr(mut mlieseq: *mut u8, mut mlieseqlen: u64, mut mldmacaddr: *mut qdf_mac_addr) -> u32 {
    let mut mlie_fixed: *mut wlan_ie_multilink = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_multilink);
    let mut variant: u32 = 0 as u32;
    let mut mlcontrol: u16 = 0 as u16;
    let mut commoninfo_len: u8 = 0 as u8;
    if (((((!(!(mlieseq).is_null()))) || ((!((mlieseqlen) != 0))))) || ((!(!(mldmacaddr).is_null())))) {
        return (((29 as i32)) as u32);
    }
    qdf_mem_zero(((mldmacaddr) as *mut core::ffi::c_void), (((6u64)) as u32));
    if ((mlieseqlen) < ((5u64))) {
        return (((4 as i32)) as u32);
    }
    mlie_fixed = ((mlieseq) as *mut wlan_ie_multilink);
    if ((((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id)) as *const u8)) as i32)) != ((255 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id_ext)) as *const u8)) as i32)) != ((107 as i32))))) {
        return (((4 as i32)) as u32);
    }
    mlcontrol = core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).mlcontrol)) as *const u16);
    variant = ((((((mlcontrol) as i32)) & ((7 as i32)))) as u32);
    if ((variant) != ((0 as u32))) {
        return (((4 as i32)) as u32);
    }
    if (((12 as u64)) > (mlieseqlen)) {
        return (((27 as i32)) as u32);
    }
    commoninfo_len = (*((mlieseq).wrapping_offset(((5u64)) as isize)));
    if ((((commoninfo_len) as i32)) < ((7 as i32))) {
        return (((27 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut (*(mldmacaddr)).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((((mlieseq).wrapping_offset(((5u64)) as isize)).wrapping_offset(((1 as i32)) as isize)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    return (0 as u32);
}

// source line 3807
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_get_bvmlie_primary_linkid(mut mlieseq: *mut u8, mut mlieseqlen: u64, mut linkidfound: *mut bool, mut linkid: *mut u8) -> u32 {
    let mut mlie_fixed: *mut wlan_ie_multilink = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_multilink);
    let mut variant: u32 = 0 as u32;
    let mut mlcontrol: u16 = 0 as u16;
    let mut presencebitmap: u16 = 0 as u16;
    let mut commoninfo: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut commoninfolen: u64 = 0 as u64;
    let mut linkidinfo: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (((((((!(!(mlieseq).is_null()))) || ((!((mlieseqlen) != 0))))) || ((!(!(linkidfound).is_null()))))) || ((!(!(linkid).is_null())))) {
        return (((29 as i32)) as u32);
    }
    (*(linkidfound)) = ((0 as i32)) != 0;
    (*(linkid)) = (0 as u8);
    if ((mlieseqlen) < ((5u64))) {
        return (((4 as i32)) as u32);
    }
    mlie_fixed = ((mlieseq) as *mut wlan_ie_multilink);
    if ((((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id)) as *const u8)) as i32)) != ((255 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id_ext)) as *const u8)) as i32)) != ((107 as i32))))) {
        return (((4 as i32)) as u32);
    }
    mlcontrol = core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).mlcontrol)) as *const u16);
    variant = ((((((mlcontrol) as i32)) & ((7 as i32)))) as u32);
    if ((variant) != ((0 as u32))) {
        return (((4 as i32)) as u32);
    }
    presencebitmap = ((((((((mlcontrol) as i32)) >> (((4 as i32)) as u32))) & ((4095 as i32)))) as u16);
    commoninfo = (mlieseq).wrapping_offset(((5u64)) as isize);
    commoninfolen = (0 as u64);
    { let __old = commoninfolen; let __nv = __old.wrapping_add((((1 as i32)) as u64)); commoninfolen = __nv; __nv };
    if (((((5u64)).wrapping_add(commoninfolen))) > (mlieseqlen)) {
        return (((27 as i32)) as u32);
    }
    { let __old = commoninfolen; let __nv = __old.wrapping_add((((6 as i32)) as u64)); commoninfolen = __nv; __nv };
    if (((((5u64)).wrapping_add(commoninfolen))) > (mlieseqlen)) {
        return (((27 as i32)) as u32);
    }
    if (((((presencebitmap) as i32)) & ((((((1 as u64)) as u16)) as i32)))) != 0 {
        linkidinfo = (commoninfo).wrapping_offset((commoninfolen) as isize);
        { let __old = commoninfolen; let __nv = __old.wrapping_add((((1 as i32)) as u64)); commoninfolen = __nv; __nv };
        if (((((5u64)).wrapping_add(commoninfolen))) > (mlieseqlen)) {
            return (((27 as i32)) as u32);
        }
        (*(linkidfound)) = ((1 as i32)) != 0;
        (*(linkid)) = (((((((*(linkidinfo).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((15 as i32)))) as u8);
    }
    return (0 as u32);
}

// source line 3874
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_get_bvmlie_mldcap(mut mlieseq: *mut u8, mut mlieseqlen: u64, mut mldcapfound: *mut bool, mut mldcap: *mut u16) -> u32 {
    let mut mlie_fixed: *mut wlan_ie_multilink = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_multilink);
    let mut variant: u32 = 0 as u32;
    let mut mlcontrol: u16 = 0 as u16;
    let mut presencebitmap: u16 = 0 as u16;
    let mut commoninfo: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut commoninfo_len: u8 = 0 as u8;
    let mut mldcap_offset: u64 = 0 as u64;
    if (((((((!(!(mlieseq).is_null()))) || ((!((mlieseqlen) != 0))))) || ((!(!(mldcapfound).is_null()))))) || ((!(!(mldcap).is_null())))) {
        return (((29 as i32)) as u32);
    }
    (*(mldcapfound)) = ((0 as i32)) != 0;
    (*(mldcap)) = (0 as u16);
    if ((mlieseqlen) < ((5u64))) {
        return (((4 as i32)) as u32);
    }
    mlie_fixed = ((mlieseq) as *mut wlan_ie_multilink);
    if ((((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id)) as *const u8)) as i32)) != ((255 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id_ext)) as *const u8)) as i32)) != ((107 as i32))))) {
        return (((4 as i32)) as u32);
    }
    mlcontrol = core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).mlcontrol)) as *const u16);
    variant = ((((((mlcontrol) as i32)) & ((7 as i32)))) as u32);
    if ((variant) != ((0 as u32))) {
        return (((11 as i32)) as u32);
    }
    presencebitmap = ((((((((mlcontrol) as i32)) >> (((4 as i32)) as u32))) & ((4095 as i32)))) as u16);
    if (((0 as u32)) != (util_validate_bv_mlie_min_seq_len(mlieseqlen))) {
        return (((4 as i32)) as u32);
    }
    commoninfo = (mlieseq).wrapping_offset(((5u64)) as isize);
    commoninfo_len = (*((mlieseq).wrapping_offset(((5u64)) as isize)));
    mldcap_offset = (((1 as i32)) as u64);
    { let __old = mldcap_offset; let __nv = __old.wrapping_add((((6 as i32)) as u64)); mldcap_offset = __nv; __nv };
    if (((((presencebitmap) as i32)) & ((((((1 as u64)) as u16)) as i32)))) != 0 {
        { let __old = mldcap_offset; let __nv = __old.wrapping_add((((1 as i32)) as u64)); mldcap_offset = __nv; __nv };
        if (((((5u64)).wrapping_add(mldcap_offset))) > (mlieseqlen)) {
            return (((27 as i32)) as u32);
        }
    }
    if (((((presencebitmap) as i32)) & ((((((2 as u64)) as u16)) as i32)))) != 0 {
        { let __old = mldcap_offset; let __nv = __old.wrapping_add((((1 as i32)) as u64)); mldcap_offset = __nv; __nv };
        if (((((5u64)).wrapping_add(mldcap_offset))) > (mlieseqlen)) {
            return (((27 as i32)) as u32);
        }
    }
    if (((((presencebitmap) as i32)) & ((((((4 as u64)) as u16)) as i32)))) != 0 {
        { let __old = mldcap_offset; let __nv = __old.wrapping_add((((2 as i32)) as u64)); mldcap_offset = __nv; __nv };
        if (((((5u64)).wrapping_add(mldcap_offset))) > (mlieseqlen)) {
            return (((27 as i32)) as u32);
        }
    }
    if (((((presencebitmap) as i32)) & ((((((8 as u64)) as u16)) as i32)))) != 0 {
        { let __old = mldcap_offset; let __nv = __old.wrapping_add((((2 as i32)) as u64)); mldcap_offset = __nv; __nv };
        if (((((5u64)).wrapping_add(mldcap_offset))) > (mlieseqlen)) {
            return (((27 as i32)) as u32);
        }
    }
    if (((((presencebitmap) as i32)) & ((((((16 as u64)) as u16)) as i32)))) != 0 {
        if ((((commoninfo_len) as u64)) < (((mldcap_offset).wrapping_add((((2 as i32)) as u64))))) {
            return (((27 as i32)) as u32);
        }
        if (((((((5u64)).wrapping_add(mldcap_offset))).wrapping_add((((2 as i32)) as u64)))) > (mlieseqlen)) {
            return (((27 as i32)) as u32);
        }
        (*(mldcap)) = (*((((commoninfo).wrapping_offset((mldcap_offset) as isize)) as *mut u16)));
        (*(mldcapfound)) = ((1 as i32)) != 0;
    }
    return (0 as u32);
}

// source line 3975
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_get_bvmlie_ext_mld_cap_op_info(mut mlie_seq: *mut u8, mut mlie_seqlen: u64, mut ext_mld_cap_found: *mut bool, mut ext_mld_cap: *mut u16) -> u32 {
    let mut mlie_fixed: *mut wlan_ie_multilink = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_multilink);
    let mut mlcontrol: u16 = 0 as u16;
    let mut variant: u32 = 0 as u32;
    let mut presence_bitmap: u16 = 0 as u16;
    let mut commoninfo: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut commoninfo_len: u8 = 0 as u8;
    let mut extmldcap_offset: u64 = 0 as u64;
    if (((((((!(!(mlie_seq).is_null()))) || ((!((mlie_seqlen) != 0))))) || ((!(!(ext_mld_cap_found).is_null()))))) || ((!(!(ext_mld_cap).is_null())))) {
        return (((29 as i32)) as u32);
    }
    (*(ext_mld_cap_found)) = ((0 as i32)) != 0;
    (*(ext_mld_cap)) = (0 as u16);
    if ((mlie_seqlen) < ((5u64))) {
        return (((4 as i32)) as u32);
    }
    mlie_fixed = ((mlie_seq) as *mut wlan_ie_multilink);
    if ((((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id)) as *const u8)) as i32)) != ((255 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id_ext)) as *const u8)) as i32)) != ((107 as i32))))) {
        return (((4 as i32)) as u32);
    }
    mlcontrol = core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).mlcontrol)) as *const u16);
    variant = ((((((mlcontrol) as i32)) & ((7 as i32)))) as u32);
    if ((variant) != ((0 as u32))) {
        return (((11 as i32)) as u32);
    }
    presence_bitmap = ((((((((mlcontrol) as i32)) >> (((4 as i32)) as u32))) & ((4095 as i32)))) as u16);
    commoninfo = (mlie_seq).wrapping_offset(((5u64)) as isize);
    commoninfo_len = (*((mlie_seq).wrapping_offset(((5u64)) as isize)));
    extmldcap_offset = (((1 as i32)) as u64);
    { let __old = extmldcap_offset; let __nv = __old.wrapping_add((((6 as i32)) as u64)); extmldcap_offset = __nv; __nv };
    if (((((presence_bitmap) as i32)) & ((((((1 as u64)) as u16)) as i32)))) != 0 {
        { let __old = extmldcap_offset; let __nv = __old.wrapping_add((((1 as i32)) as u64)); extmldcap_offset = __nv; __nv };
        if (((((5u64)).wrapping_add(extmldcap_offset))) > (mlie_seqlen)) {
            return (((27 as i32)) as u32);
        }
    }
    if (((((presence_bitmap) as i32)) & ((((((2 as u64)) as u16)) as i32)))) != 0 {
        { let __old = extmldcap_offset; let __nv = __old.wrapping_add((((1 as i32)) as u64)); extmldcap_offset = __nv; __nv };
        if (((((5u64)).wrapping_add(extmldcap_offset))) > (mlie_seqlen)) {
            return (((27 as i32)) as u32);
        }
    }
    if (((((presence_bitmap) as i32)) & ((((((4 as u64)) as u16)) as i32)))) != 0 {
        { let __old = extmldcap_offset; let __nv = __old.wrapping_add((((2 as i32)) as u64)); extmldcap_offset = __nv; __nv };
        if (((((5u64)).wrapping_add(extmldcap_offset))) > (mlie_seqlen)) {
            return (((27 as i32)) as u32);
        }
    }
    if (((((presence_bitmap) as i32)) & ((((((8 as u64)) as u16)) as i32)))) != 0 {
        { let __old = extmldcap_offset; let __nv = __old.wrapping_add((((2 as i32)) as u64)); extmldcap_offset = __nv; __nv };
        if (((((5u64)).wrapping_add(extmldcap_offset))) > (mlie_seqlen)) {
            return (((27 as i32)) as u32);
        }
    }
    if (((((presence_bitmap) as i32)) & ((((((16 as u64)) as u16)) as i32)))) != 0 {
        { let __old = extmldcap_offset; let __nv = __old.wrapping_add((((2 as i32)) as u64)); extmldcap_offset = __nv; __nv };
        if (((((5u64)).wrapping_add(extmldcap_offset))) > (mlie_seqlen)) {
            return (((27 as i32)) as u32);
        }
    }
    if (((((presence_bitmap) as i32)) & ((((((32 as u64)) as u16)) as i32)))) != 0 {
        { let __old = extmldcap_offset; let __nv = __old.wrapping_add((((1 as i32)) as u64)); extmldcap_offset = __nv; __nv };
        if (((((5u64)).wrapping_add(extmldcap_offset))) > (mlie_seqlen)) {
            return (((27 as i32)) as u32);
        }
    }
    if (((((presence_bitmap) as i32)) & ((((((64 as u64)) as u16)) as i32)))) != 0 {
        if ((((commoninfo_len) as u64)) < (((extmldcap_offset).wrapping_add((((2 as i32)) as u64))))) {
            return (((27 as i32)) as u32);
        }
        if (((((((5u64)).wrapping_add(extmldcap_offset))).wrapping_add((((2 as i32)) as u64)))) > (mlie_seqlen)) {
            return (((27 as i32)) as u32);
        }
        (*(ext_mld_cap)) = (*((((commoninfo).wrapping_offset((extmldcap_offset) as isize)) as *mut u16)));
        (*(ext_mld_cap_found)) = ((1 as i32)) != 0;
    }
    return (0 as u32);
}

// source line 4094
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_get_bvmlie_persta_partner_info(mut mlieseq: *mut u8, mut mlieseqlen: u64, mut partner_info: *mut mlo_partner_info, mut subtype: u8) -> u32 {
    let mut mlie_fixed: *mut wlan_ie_multilink = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_multilink);
    let mut mlcontrol: u16 = 0 as u16;
    let mut variant: u32 = 0 as u32;
    let mut linkinfo: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut linkinfo_len: u64 = 0 as u64;
    let mut pinfo: mlo_partner_info = { let mut __init: mlo_partner_info = core::mem::zeroed();
__init.num_partner_links = (0 as u8);
__init };
    let mut mlieseqpayloadlen: u64 = 0 as u64;
    let mut mlieseqpayload_copy: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut is_elemfragseq: bool = false;
    let mut defragpayload_len: u64 = 0 as u64;
    let mut tmplen: u64 = 0 as u64;
    let mut ret: u32 = 0 as u32;
    if (!(!(mlieseq).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pointer to Multi-Link element sequence is NULL\0".as_ptr()) as *const u8), ((b"util_get_bvmlie_persta_partner_info\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((mlieseqlen) != 0)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of Multi-Link element sequence is zero\0".as_ptr()) as *const u8), ((b"util_get_bvmlie_persta_partner_info\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(partner_info).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: partner_info is NULL\0".as_ptr()) as *const u8), ((b"util_get_bvmlie_persta_partner_info\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(partner_info)).num_partner_links = (0 as u8);
    if ((mlieseqlen) < ((5u64))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Multi-Link element sequence length %zu octets is smaller than required for the fixed portion of Multi-Link element (%zu octets)\0".as_ptr()) as *const u8), ((b"util_get_bvmlie_persta_partner_info\0".as_ptr()) as *const u8), mlieseqlen, (5u64));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    mlie_fixed = ((mlieseq) as *mut wlan_ie_multilink);
    if ((((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id)) as *const u8)) as i32)) != ((255 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id_ext)) as *const u8)) as i32)) != ((107 as i32))))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: The element is not a Multi-Link element\0".as_ptr()) as *const u8), ((b"util_get_bvmlie_persta_partner_info\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mlcontrol = core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).mlcontrol)) as *const u16);
    variant = ((((((mlcontrol) as i32)) & ((7 as i32)))) as u32);
    if ((variant) != ((0 as u32))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: The variant value %u does not correspond to Basic Variant value %u\0".as_ptr()) as *const u8), ((b"util_get_bvmlie_persta_partner_info\0".as_ptr()) as *const u8), variant, (0 as i32));
        return (((4 as i32)) as u32);
    }
    mlieseqpayloadlen = (0 as u64);
    tmplen = (0 as u64);
    is_elemfragseq = ((0 as i32)) != 0;
    ret = wlan_get_elem_fragseq_info(mlieseq, mlieseqlen, (((&raw mut (is_elemfragseq))) as *mut bool), (((&raw mut (tmplen))) as *mut u64), (((&raw mut (mlieseqpayloadlen))) as *mut u64));
    if (((0 as u32)) != (ret)) {
        return ret;
    }
    if is_elemfragseq {
        if ((tmplen) != (mlieseqlen)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mismatch in values of element fragment sequence total length. Val per frag info determination: %zu octets, val passed as arg: %zu octets\0".as_ptr()) as *const u8), ((b"util_get_bvmlie_persta_partner_info\0".as_ptr()) as *const u8), tmplen, mlieseqlen);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((4 as i32)) as u32);
        }
        if (!((mlieseqpayloadlen) != 0)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Multi-Link element fragment sequence payload is reported as 0, investigate\0".as_ptr()) as *const u8), ((b"util_get_bvmlie_persta_partner_info\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((16 as i32)) as u32);
        }
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Multi-Link element fragment sequence found with payload len %zu\0".as_ptr()) as *const u8), mlieseqpayloadlen);
    } else {
        if ((mlieseqlen) > ((257 as u64))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Expected presence of valid fragment sequence since Multi-Link element sequence length %zu octets is larger than frag threshold of %zu octets, however no valid fragment sequence found\0".as_ptr()) as *const u8), ((b"util_get_bvmlie_persta_partner_info\0".as_ptr()) as *const u8), mlieseqlen, (257 as u64));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((16 as i32)) as u32);
        }
        mlieseqpayloadlen = ((mlieseqlen).wrapping_sub((3 as u64)));
    }
    mlieseqpayload_copy = ((__qdf_mem_malloc(mlieseqpayloadlen, ((b"util_get_bvmlie_persta_partner_info\0".as_ptr()) as *const u8), (((4192 as i32)) as u32))) as *mut u8);
    if (!(!(mlieseqpayload_copy).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not allocate memory for Multi-Link element payload copy\0".as_ptr()) as *const u8), ((b"util_get_bvmlie_persta_partner_info\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((2 as i32)) as u32);
    }
    if is_elemfragseq {
        ret = wlan_defrag_elem_fragseq(((0 as i32)) != 0, mlieseq, mlieseqlen, mlieseqpayload_copy, mlieseqpayloadlen, (((&raw mut (defragpayload_len))) as *mut u64));
        if (((0 as u32)) != (ret)) {
            __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
            return ret;
        }
        if ((defragpayload_len) != (mlieseqpayloadlen)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of de-fragmented payload %zu octets is not equal to length of Multi-Link element fragment sequence payload %zu octets\0".as_ptr()) as *const u8), ((b"util_get_bvmlie_persta_partner_info\0".as_ptr()) as *const u8), defragpayload_len, mlieseqpayloadlen);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        }
    } else {
        qdf_mem_copy(((mlieseqpayload_copy) as *mut core::ffi::c_void), ((((mlieseq).wrapping_offset(((2u64)) as isize)).wrapping_offset(((1 as i32)) as isize)) as *const core::ffi::c_void), ((mlieseqpayloadlen) as u32));
    }
    linkinfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    linkinfo_len = (0 as u64);
    ret = util_parse_multi_link_ctrl(mlieseqpayload_copy, mlieseqpayloadlen, (((&raw mut (linkinfo))) as *mut *mut u8), (((&raw mut (linkinfo_len))) as *mut u64));
    if (((0 as u32)) != (ret)) {
        __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
        return ret;
    }
    if (!(!(linkinfo).is_null())) {
        __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
        return (0 as u32);
    }
    ret = util_parse_partner_info_from_linkinfo(linkinfo, linkinfo_len, (((&raw mut (pinfo))) as *mut mlo_partner_info), subtype);
    if (((0 as u32)) != (ret)) {
        __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
        return ret;
    }
    qdf_mem_copy(((partner_info) as *mut core::ffi::c_void), (((((&raw mut (pinfo))) as *mut mlo_partner_info)) as *const core::ffi::c_void), (((176u64)) as u32));
    __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 4265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_get_prvmlie_persta_link_id(mut mlieseq: *mut u8, mut mlieseqlen: u64, mut probereq_info: *mut mlo_probereq_info) -> u32 {
    let mut mlie_fixed: *mut wlan_ie_multilink = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_multilink);
    let mut mlcontrol: u16 = 0 as u16;
    let mut variant: u32 = 0 as u32;
    let mut linkinfo: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut linkinfo_len: u64 = 0 as u64;
    let mut mlieseqpayloadlen: u64 = 0 as u64;
    let mut mlieseqpayload_copy: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut is_elemfragseq: bool = false;
    let mut defragpayload_len: u64 = 0 as u64;
    let mut tmplen: u64 = 0 as u64;
    let mut ret: u32 = 0 as u32;
    if (!(!(mlieseq).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pointer to Multi-Link element sequence is NULL\0".as_ptr()) as *const u8), ((b"util_get_prvmlie_persta_link_id\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((mlieseqlen) != 0)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of Multi-Link element sequence is zero\0".as_ptr()) as *const u8), ((b"util_get_prvmlie_persta_link_id\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(probereq_info).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: probe request_info is NULL\0".as_ptr()) as *const u8), ((b"util_get_prvmlie_persta_link_id\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(probereq_info)).num_links = (0 as u8);
    if ((mlieseqlen) < ((5u64))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Multi-Link element sequence length %zu octets is smaller than required for the fixed portion of Multi-Link element (%zu octets)\0".as_ptr()) as *const u8), ((b"util_get_prvmlie_persta_link_id\0".as_ptr()) as *const u8), mlieseqlen, (5u64));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    mlie_fixed = ((mlieseq) as *mut wlan_ie_multilink);
    if ((((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id)) as *const u8)) as i32)) != ((255 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id_ext)) as *const u8)) as i32)) != ((107 as i32))))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: The element is not a Multi-Link element\0".as_ptr()) as *const u8), ((b"util_get_prvmlie_persta_link_id\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mlcontrol = core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).mlcontrol)) as *const u16);
    variant = ((((((mlcontrol) as i32)) & ((7 as i32)))) as u32);
    if ((variant) != ((((1 as i32)) as u32))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: The variant value %u does not correspond to Probe Request Variant value %u\0".as_ptr()) as *const u8), ((b"util_get_prvmlie_persta_link_id\0".as_ptr()) as *const u8), variant, (1 as i32));
        return (((4 as i32)) as u32);
    }
    mlieseqpayloadlen = (0 as u64);
    tmplen = (0 as u64);
    is_elemfragseq = ((0 as i32)) != 0;
    ret = wlan_get_elem_fragseq_info(mlieseq, mlieseqlen, (((&raw mut (is_elemfragseq))) as *mut bool), (((&raw mut (tmplen))) as *mut u64), (((&raw mut (mlieseqpayloadlen))) as *mut u64));
    if (((0 as u32)) != (ret)) {
        return ret;
    }
    if is_elemfragseq {
        if ((tmplen) != (mlieseqlen)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mismatch in values of element fragment sequence total length. Val per frag info determination: %zu octets, val passed as arg: %zu octets\0".as_ptr()) as *const u8), ((b"util_get_prvmlie_persta_link_id\0".as_ptr()) as *const u8), tmplen, mlieseqlen);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((4 as i32)) as u32);
        }
        if (!((mlieseqpayloadlen) != 0)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Multi-Link element fragment sequence payload is reported as 0, investigate\0".as_ptr()) as *const u8), ((b"util_get_prvmlie_persta_link_id\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((16 as i32)) as u32);
        }
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Multi-Link element fragment sequence found with payload len %zu\0".as_ptr()) as *const u8), mlieseqpayloadlen);
    } else {
        if ((mlieseqlen) > ((257 as u64))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Expected presence of valid fragment sequence since Multi-Link element sequence length %zu octets is larger than frag threshold of %zu octets, however no valid fragment sequence found\0".as_ptr()) as *const u8), ((b"util_get_prvmlie_persta_link_id\0".as_ptr()) as *const u8), mlieseqlen, (257 as u64));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((16 as i32)) as u32);
        }
        mlieseqpayloadlen = ((mlieseqlen).wrapping_sub((3 as u64)));
    }
    mlieseqpayload_copy = ((__qdf_mem_malloc(mlieseqpayloadlen, ((b"util_get_prvmlie_persta_link_id\0".as_ptr()) as *const u8), (((4361 as i32)) as u32))) as *mut u8);
    if (!(!(mlieseqpayload_copy).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not allocate memory for Multi-Link element payload copy\0".as_ptr()) as *const u8), ((b"util_get_prvmlie_persta_link_id\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((2 as i32)) as u32);
    }
    if is_elemfragseq {
        ret = wlan_defrag_elem_fragseq(((0 as i32)) != 0, mlieseq, mlieseqlen, mlieseqpayload_copy, mlieseqpayloadlen, (((&raw mut (defragpayload_len))) as *mut u64));
        if (((0 as u32)) != (ret)) {
            __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
            return ret;
        }
        if ((defragpayload_len) != (mlieseqpayloadlen)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of de-fragmented payload %zu octets is not equal to length of Multi-Link element fragment sequence payload %zu octets\0".as_ptr()) as *const u8), ((b"util_get_prvmlie_persta_link_id\0".as_ptr()) as *const u8), defragpayload_len, mlieseqpayloadlen);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        }
    } else {
        qdf_mem_copy(((mlieseqpayload_copy) as *mut core::ffi::c_void), ((((mlieseq).wrapping_offset(((2u64)) as isize)).wrapping_offset(((1 as i32)) as isize)) as *const core::ffi::c_void), ((mlieseqpayloadlen) as u32));
    }
    linkinfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    linkinfo_len = (0 as u64);
    ret = util_parse_prv_multi_link_ctrl(mlieseqpayload_copy, mlieseqpayloadlen, (((&raw mut (linkinfo))) as *mut *mut u8), (((&raw mut (linkinfo_len))) as *mut u64));
    if (((0 as u32)) != (ret)) {
        __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
        return ret;
    }
    if (!(!(linkinfo).is_null())) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"No link info present\0".as_ptr()) as *const u8));
        __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
        return (0 as u32);
    }
    ret = util_parse_probereq_info_from_linkinfo(linkinfo, linkinfo_len, probereq_info);
    if (((0 as u32)) != (ret)) {
        __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
        return ret;
    }
    __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 4427
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_get_prvmlie_mldid(mut mlieseq: *mut u8, mut mlieseqlen: u64, mut mldidfound: *mut bool, mut mldid: *mut u8) -> u32 {
    let mut mlie_fixed: *mut wlan_ie_multilink = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_multilink);
    let mut variant: u32 = 0 as u32;
    let mut mlcontrol: u16 = 0 as u16;
    let mut presencebitmap: u16 = 0 as u16;
    let mut commoninfo: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut commoninfolen: u64 = 0 as u64;
    if (((((((!(!(mlieseq).is_null()))) || ((!((mlieseqlen) != 0))))) || ((!(!(mldidfound).is_null()))))) || ((!(!(mldid).is_null())))) {
        return (((29 as i32)) as u32);
    }
    (*(mldidfound)) = ((0 as i32)) != 0;
    (*(mldid)) = (0 as u8);
    if ((mlieseqlen) < ((5u64))) {
        return (((4 as i32)) as u32);
    }
    mlie_fixed = ((mlieseq) as *mut wlan_ie_multilink);
    if ((((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id)) as *const u8)) as i32)) != ((255 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id_ext)) as *const u8)) as i32)) != ((107 as i32))))) {
        return (((4 as i32)) as u32);
    }
    mlcontrol = core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).mlcontrol)) as *const u16);
    variant = ((((((mlcontrol) as i32)) & ((7 as i32)))) as u32);
    if ((variant) != ((((1 as i32)) as u32))) {
        return (((11 as i32)) as u32);
    }
    presencebitmap = ((((((((mlcontrol) as i32)) >> (((4 as i32)) as u32))) & ((4095 as i32)))) as u16);
    commoninfo = (mlieseq).wrapping_offset(((5u64)) as isize);
    commoninfolen = (((1 as i32)) as u64);
    if (((((presencebitmap) as i32)) & ((((((1 as u64)) as u16)) as i32)))) != 0 {
        if (((((((5u64)).wrapping_add(commoninfolen))).wrapping_add((((1 as i32)) as u64)))) > (mlieseqlen)) {
            return (((27 as i32)) as u32);
        }
        (*(mldid)) = (*((commoninfo).wrapping_offset((commoninfolen) as isize)));
        { let __old = commoninfolen; let __nv = __old.wrapping_add((((1 as i32)) as u64)); commoninfolen = __nv; __nv };
        (*(mldidfound)) = ((1 as i32)) != 0;
    }
    return (0 as u32);
}

// source line 4481
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_get_rvmlie_mldmacaddr(mut mlieseq: *mut u8, mut mlieseqlen: u64, mut mldmacaddr: *mut qdf_mac_addr, mut is_mldmacaddr_found: *mut bool) -> u32 {
    let mut mlie_fixed: *mut wlan_ie_multilink = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_multilink);
    let mut variant: u32 = 0 as u32;
    let mut mlcontrol: u16 = 0 as u16;
    let mut presencebitmap: u16 = 0 as u16;
    let mut rv_cinfo_len: u64 = 0 as u64;
    if (((((((!(!(mlieseq).is_null()))) || ((!((mlieseqlen) != 0))))) || ((!(!(mldmacaddr).is_null()))))) || ((!(!(is_mldmacaddr_found).is_null())))) {
        return (((29 as i32)) as u32);
    }
    (*(is_mldmacaddr_found)) = ((0 as i32)) != 0;
    qdf_mem_zero(((mldmacaddr) as *mut core::ffi::c_void), (((6u64)) as u32));
    if ((mlieseqlen) < ((5u64))) {
        return (((4 as i32)) as u32);
    }
    mlie_fixed = ((mlieseq) as *mut wlan_ie_multilink);
    if ((((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id)) as *const u8)) as i32)) != ((255 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id_ext)) as *const u8)) as i32)) != ((107 as i32))))) {
        return (((4 as i32)) as u32);
    }
    mlcontrol = core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).mlcontrol)) as *const u16);
    variant = ((((((mlcontrol) as i32)) & ((7 as i32)))) as u32);
    if ((variant) != ((((2 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    if (((6 as u64)) > (mlieseqlen)) {
        return (((27 as i32)) as u32);
    }
    rv_cinfo_len = (((*((mlieseq).wrapping_offset(((5u64)) as isize)))) as u64);
    presencebitmap = ((((((((mlcontrol) as i32)) >> (((4 as i32)) as u32))) & ((4095 as i32)))) as u16);
    if (((((presencebitmap) as i32)) & ((((((1 as u64)) as u16)) as i32)))) != 0 {
        if ((rv_cinfo_len) < ((((7 as i32)) as u64))) {
            return (((27 as i32)) as u32);
        }
        if (((12 as u64)) > (mlieseqlen)) {
            return (((27 as i32)) as u32);
        }
        qdf_mem_copy((((((&raw mut (*(mldmacaddr)).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((((mlieseq).wrapping_offset(((5u64)) as isize)).wrapping_offset(((1 as i32)) as isize)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        (*(is_mldmacaddr_found)) = ((1 as i32)) != 0;
    }
    return (0 as u32);
}

// source line 4549
unsafe extern "C" fn util_parse_rv_multi_link_ctrl(mut mlieseqpayload: *mut u8, mut mlieseqpayloadlen: u64, mut link_info: *mut *mut u8, mut link_info_len: *mut u64) -> u32 {
    let mut parsed_payload_len: u64 = 0 as u64;
    let mut rv_cinfo_len: u64 = 0 as u64;
    let mut mlcontrol: u16 = 0 as u16;
    let mut presence_bm: u16 = 0 as u16;
    if (!(!(mlieseqpayload).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload pointer is NULL\0".as_ptr()) as *const u8), ((b"util_parse_rv_multi_link_ctrl\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((mlieseqpayloadlen) != 0)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len is 0\0".as_ptr()) as *const u8), ((b"util_parse_rv_multi_link_ctrl\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((mlieseqpayloadlen) < ((((2 as i32)) as u64))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len %zu < ML Control size %u\0".as_ptr()) as *const u8), ((b"util_parse_rv_multi_link_ctrl\0".as_ptr()) as *const u8), mlieseqpayloadlen, (2 as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    parsed_payload_len = (0 as u64);
    qdf_mem_copy((((((&raw mut (mlcontrol))) as *mut u16)) as *mut core::ffi::c_void), ((mlieseqpayload) as *const core::ffi::c_void), (((2 as i32)) as u32));
    mlcontrol = mlcontrol;
    { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((2 as i32)) as u64)); parsed_payload_len = __nv; __nv };
    if ((mlieseqpayloadlen) < (((parsed_payload_len).wrapping_add((((1 as i32)) as u64))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML rv seq payload len %zu insufficient for common info length size %u after parsed payload len %zu.\0".as_ptr()) as *const u8), ((b"util_parse_rv_multi_link_ctrl\0".as_ptr()) as *const u8), mlieseqpayloadlen, (1 as i32), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    rv_cinfo_len = (((*((mlieseqpayload).wrapping_offset((parsed_payload_len) as isize)))) as u64);
    { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((1 as i32)) as u64)); parsed_payload_len = __nv; __nv };
    presence_bm = ((((((((mlcontrol) as i32)) >> (((4 as i32)) as u32))) & ((4095 as i32)))) as u16);
    if (((((presence_bm) as i32)) & ((((((1 as u64)) as u16)) as i32)))) != 0 {
        if ((rv_cinfo_len) < ((((7 as i32)) as u64))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML rv Common Info Length %zu insufficient to access MLD MAC addr size %u.\0".as_ptr()) as *const u8), ((b"util_parse_rv_multi_link_ctrl\0".as_ptr()) as *const u8), rv_cinfo_len, (6 as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        if ((mlieseqpayloadlen) < (((parsed_payload_len).wrapping_add((((6 as i32)) as u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len %zu insufficient for MLD MAC size %u after parsed payload len %zu.\0".as_ptr()) as *const u8), ((b"util_parse_rv_multi_link_ctrl\0".as_ptr()) as *const u8), mlieseqpayloadlen, (6 as i32), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((6 as i32)) as u64)); parsed_payload_len = __nv; __nv };
    }
    if ((rv_cinfo_len) != (((parsed_payload_len).wrapping_sub((((2 as i32)) as u64))))) {
        __qdf_trace_noop_ret((((143 as i32)) as u32), ((b"ML rv seq common info len %zu doesn't match with expected common info len %zu\0".as_ptr()) as *const u8), rv_cinfo_len, ((parsed_payload_len).wrapping_sub((((2 as i32)) as u64))));
    }
    if ((mlieseqpayloadlen) < ((((((2 as i32)) as u64)).wrapping_add(rv_cinfo_len)))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len %zu insufficient for rv link info after parsed mutli-link control %u and indicated Common Info length %zu\0".as_ptr()) as *const u8), ((b"util_parse_rv_multi_link_ctrl\0".as_ptr()) as *const u8), mlieseqpayloadlen, (2 as i32), rv_cinfo_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    parsed_payload_len = (((((2 as i32)) as u64)).wrapping_add(rv_cinfo_len));
    if !(link_info_len).is_null() {
        (*(link_info_len)) = ((mlieseqpayloadlen).wrapping_sub(parsed_payload_len));
        __qdf_trace_noop((((143 as i32)) as u32), ((b"link_info_len:%zu, parsed_payload_len:%zu, rv_cinfo_len %zu \0".as_ptr()) as *const u8), (*(link_info_len)), parsed_payload_len, rv_cinfo_len);
    }
    if ((mlieseqpayloadlen) == (parsed_payload_len)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"No Link Info field present\0".as_ptr()) as *const u8));
        if !(link_info).is_null() {
            (*(link_info)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
        return (0 as u32);
    }
    if !(link_info).is_null() {
        (*(link_info)) = (mlieseqpayload).wrapping_offset((parsed_payload_len) as isize);
    }
    return (0 as u32);
}

// source line 4678
unsafe extern "C" fn util_parse_rvmlie_perstaprofile_stactrl(mut subelempayload: *mut u8, mut subelempayloadlen: u64, mut linkid: *mut u8, mut is_macaddr_valid: *mut bool, mut macaddr: *mut qdf_mac_addr, mut is_ap_removal_timer_valid: *mut bool, mut ap_removal_timer: *mut u16) -> u32 {
    let mut parsed_payload_len: u64 = (0 as u64);
    let mut sta_info_len: u64 = 0 as u64;
    let mut parsed_sta_info_len: u64 = 0 as u64;
    let mut stacontrol: u16 = 0 as u16;
    let mut completeprofile: u8 = 0 as u8;
    if (!(!(subelempayload).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pointer to subelement payload is NULL\0".as_ptr()) as *const u8), ((b"util_parse_rvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((subelempayloadlen) != 0)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of subelement payload is zero\0".as_ptr()) as *const u8), ((b"util_parse_rvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((subelempayloadlen) < ((((2 as i32)) as u64))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Subelement payload length %zu octets is smaller than STA control field of per-STA profile subelement %u octets\0".as_ptr()) as *const u8), ((b"util_parse_rvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), subelempayloadlen, (2 as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    parsed_payload_len = (0 as u64);
    qdf_mem_copy((((((&raw mut (stacontrol))) as *mut u16)) as *mut core::ffi::c_void), ((subelempayload) as *const core::ffi::c_void), (((2 as i32)) as u32));
    stacontrol = stacontrol;
    { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((2 as i32)) as u64)); parsed_payload_len = __nv; __nv };
    if !(linkid).is_null() {
        (*(linkid)) = ((((((stacontrol) as i32)) & ((15 as i32)))) as u8);
    }
    completeprofile = ((((((((stacontrol) as i32)) >> (((4 as i32)) as u32))) & ((1 as i32)))) as u8);
    if !(is_macaddr_valid).is_null() {
        (*(is_macaddr_valid)) = ((0 as i32)) != 0;
    }
    if ((subelempayloadlen) < (((parsed_payload_len).wrapping_add((((1 as i32)) as u64))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of subelement payload %zu octets not sufficient for sta info length of size %u octets after parsed payload length of %zu octets.\0".as_ptr()) as *const u8), ((b"util_parse_rvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), subelempayloadlen, (1 as i32), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    sta_info_len = (((*((subelempayload).wrapping_offset((parsed_payload_len) as isize)))) as u64);
    { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((1 as i32)) as u64)); parsed_payload_len = __nv; __nv };
    parsed_sta_info_len = (((1 as i32)) as u64);
    if (((((((stacontrol) as i32)) >> (((5 as i32)) as u32))) & ((1 as i32)))) != 0 {
        if ((sta_info_len) < (((parsed_sta_info_len).wrapping_add((((6 as i32)) as u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of sta info len %zu octets not sufficient to contain MAC address of size %u octets after parsed sta info length of %zu octets.\0".as_ptr()) as *const u8), ((b"util_parse_rvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), sta_info_len, (6 as i32), parsed_sta_info_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        if ((subelempayloadlen) < (((parsed_payload_len).wrapping_add((((6 as i32)) as u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of subelement payload %zu octets not sufficient to contain MAC address of size %u octets after parsed payload length of %zu octets.\0".as_ptr()) as *const u8), ((b"util_parse_rvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), subelempayloadlen, (6 as i32), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        if !(macaddr).is_null() {
            qdf_mem_copy((((((&raw mut (*(macaddr)).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((subelempayload).wrapping_offset((parsed_payload_len) as isize)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            __qdf_trace_noop((((143 as i32)) as u32), ((b"Copied MAC address: %pM\0".as_ptr()) as *const u8), (((&raw mut (*(macaddr)).bytes)) as *mut u8));
            if !(is_macaddr_valid).is_null() {
                (*(is_macaddr_valid)) = ((1 as i32)) != 0;
            }
        }
        { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((6 as i32)) as u64)); parsed_payload_len = __nv; __nv };
        { let __old = parsed_sta_info_len; let __nv = __old.wrapping_add((((6 as i32)) as u64)); parsed_sta_info_len = __nv; __nv };
    }
    if (((((((stacontrol) as i32)) >> (((6 as i32)) as u32))) & ((1 as i32)))) != 0 {
        if ((sta_info_len) < (((parsed_sta_info_len).wrapping_add((((2 as i32)) as u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of sta info len %zu octets not sufficient to contain AP removal timer of size %u octets after parsed sta info length of %zu octets.\0".as_ptr()) as *const u8), ((b"util_parse_rvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), sta_info_len, (2 as i32), parsed_sta_info_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        if ((subelempayloadlen) < (((parsed_payload_len).wrapping_add((((2 as i32)) as u64))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of subelement payload %zu octets not sufficient to contain AP removal timer of size %u octets after parsed payload length of %zu octets.\0".as_ptr()) as *const u8), ((b"util_parse_rvmlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), subelempayloadlen, (2 as i32), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        if !(ap_removal_timer).is_null() {
            qdf_mem_copy(((ap_removal_timer) as *mut core::ffi::c_void), (((subelempayload).wrapping_offset((parsed_payload_len) as isize)) as *const core::ffi::c_void), (((2 as i32)) as u32));
            if !(is_ap_removal_timer_valid).is_null() {
                (*(is_ap_removal_timer_valid)) = ((1 as i32)) != 0;
            }
        }
        { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((2 as i32)) as u64)); parsed_payload_len = __nv; __nv };
        { let __old = parsed_sta_info_len; let __nv = __old.wrapping_add((((2 as i32)) as u64)); parsed_sta_info_len = __nv; __nv };
    }
    if ((sta_info_len) != (((parsed_payload_len).wrapping_sub((((2 as i32)) as u64))))) {
        __qdf_trace_noop_ret((((143 as i32)) as u32), ((b"Length of sta info len %zu octets not match parsed payload length of %zu octets.\0".as_ptr()) as *const u8), sta_info_len, ((parsed_payload_len).wrapping_sub((((2 as i32)) as u64))));
    }
    return (0 as u32);
}

// source line 4838
unsafe extern "C" fn util_parse_rv_info_from_linkinfo(mut linkinfo: *mut u8, mut linkinfo_len: u64, mut reconfig_info: *mut ml_rv_info) -> u32 {
    let mut linkid: u8 = 0 as u8;
    let mut linkinfo_currpos: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut linkinfo_remlen: u64 = 0 as u64;
    let mut is_subelemfragseq: bool = false;
    let mut subelemid: u8 = 0 as u8;
    let mut subelemseqtotallen: u64 = 0 as u64;
    let mut subelemseqpayloadlen: u64 = 0 as u64;
    let mut defragpayload_len: u64 = 0 as u64;
    let mut ret: u32 = 0 as u32;
    let mut mac_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut is_macaddr_valid: bool = false;
    let mut is_ap_removal_timer_valid: bool = false;
    let mut ap_removal_timer: u16 = 0 as u16;
    if (!(!(linkinfo).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: linkinfo is NULL\0".as_ptr()) as *const u8), ((b"util_parse_rv_info_from_linkinfo\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((linkinfo_len) != 0)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: linkinfo_len is zero\0".as_ptr()) as *const u8), ((b"util_parse_rv_info_from_linkinfo\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(reconfig_info).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML reconfig info is NULL\0".as_ptr()) as *const u8), ((b"util_parse_rv_info_from_linkinfo\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(reconfig_info)).num_links = (0 as u8);
    linkinfo_currpos = linkinfo;
    linkinfo_remlen = linkinfo_len;
    '__kf_loop_1: while (linkinfo_remlen) != 0 {
        if ((linkinfo_remlen) < ((2u64))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Remaining length in link info %zu octets is smaller than subelement header length %zu octets\0".as_ptr()) as *const u8), ((b"util_parse_rv_info_from_linkinfo\0".as_ptr()) as *const u8), linkinfo_remlen, (2u64));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        subelemid = (*(linkinfo_currpos).wrapping_offset(((0 as i32)) as isize));
        is_subelemfragseq = ((0 as i32)) != 0;
        subelemseqtotallen = (0 as u64);
        subelemseqpayloadlen = (0 as u64);
        ret = wlan_get_subelem_fragseq_info((((254 as i32)) as u8), linkinfo_currpos, linkinfo_remlen, (((&raw mut (is_subelemfragseq))) as *mut bool), (((&raw mut (subelemseqtotallen))) as *mut u64), (((&raw mut (subelemseqpayloadlen))) as *mut u64));
        if (((0 as u32)) != (ret)) {
            return ret;
        }
        if core::hint::unlikely(is_subelemfragseq) {
            if (!((subelemseqpayloadlen) != 0)) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Subelement fragment sequence payload is reported as 0, investigate\0".as_ptr()) as *const u8), ((b"util_parse_rv_info_from_linkinfo\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((16 as i32)) as u32);
            }
            __qdf_trace_noop((((143 as i32)) as u32), ((b"Subelement fragment sequence found with payload len %zu\0".as_ptr()) as *const u8), subelemseqpayloadlen);
            ret = wlan_defrag_subelem_fragseq(((1 as i32)) != 0, (((254 as i32)) as u8), linkinfo_currpos, linkinfo_remlen, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (0 as u64), (((&raw mut (defragpayload_len))) as *mut u64));
            if (((0 as u32)) != (ret)) {
                return ret;
            }
            if ((defragpayload_len) != (subelemseqpayloadlen)) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of defragmented payload %zu octets is not equal to length of subelement fragment sequence payload %zu octets\0".as_ptr()) as *const u8), ((b"util_parse_rv_info_from_linkinfo\0".as_ptr()) as *const u8), defragpayload_len, subelemseqpayloadlen);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((16 as i32)) as u32);
            }
            { let __old = linkinfo_remlen; let __nv = __old.wrapping_sub(((((subelemseqtotallen).wrapping_sub(subelemseqpayloadlen))).wrapping_sub((2u64)))); linkinfo_remlen = __nv; __nv };
        } else {
            if ((linkinfo_remlen) < ((((2u64)).wrapping_add((((*(linkinfo_currpos).wrapping_offset(((1 as i32)) as isize))) as u64))))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Remaining length in link info %zu octets is smaller than total size of current subelement %zu octets\0".as_ptr()) as *const u8), ((b"util_parse_rv_info_from_linkinfo\0".as_ptr()) as *const u8), linkinfo_remlen, (((2u64)).wrapping_add((((*(linkinfo_currpos).wrapping_offset(((1 as i32)) as isize))) as u64))));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((27 as i32)) as u32);
            }
            subelemseqpayloadlen = (((*(linkinfo_currpos).wrapping_offset(((1 as i32)) as isize))) as u64);
        }
        if ((((subelemid) as i32)) == ((0 as i32))) {
            let mut link_info: *mut ml_rv_partner_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_rv_partner_link_info);
            is_macaddr_valid = ((0 as i32)) != 0;
            is_ap_removal_timer_valid = ((0 as i32)) != 0;
            ret = util_parse_rvmlie_perstaprofile_stactrl((linkinfo_currpos).wrapping_offset(((2u64)) as isize), subelemseqpayloadlen, (((&raw mut (linkid))) as *mut u8), (((&raw mut (is_macaddr_valid))) as *mut bool), (((&raw mut (mac_addr))) as *mut qdf_mac_addr), (((&raw mut (is_ap_removal_timer_valid))) as *mut bool), (((&raw mut (ap_removal_timer))) as *mut u16));
            if (((0 as u32)) != (ret)) {
                return ret;
            }
            if (((((*(reconfig_info)).num_links) as i32)) >= ((2 as i32))) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num_link %d invalid\0".as_ptr()) as *const u8), ((b"util_parse_rv_info_from_linkinfo\0".as_ptr()) as *const u8), (((*(reconfig_info)).num_links) as i32));
                return (((4 as i32)) as u32);
            }
            link_info = (((((((&raw mut (*(reconfig_info)).link_info)) as *mut ml_rv_partner_link_info)).wrapping_offset(((*(reconfig_info)).num_links) as isize))) as *mut ml_rv_partner_link_info);
            (*(link_info)).link_id = linkid;
            (*(link_info)).is_ap_removal_timer_p = ((is_ap_removal_timer_valid) as u8);
            if is_macaddr_valid {
                qdf_copy_macaddr((((&raw mut (*(link_info)).link_mac_addr)) as *mut qdf_mac_addr), (((((&raw mut (mac_addr))) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            }
            if is_ap_removal_timer_valid {
                (*(link_info)).ap_removal_timer = ap_removal_timer;
            } else {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: AP removal timer not found in STA Info field of per-STA profile with link ID %u\0".as_ptr()) as *const u8), ((b"util_parse_rv_info_from_linkinfo\0".as_ptr()) as *const u8), ((linkid) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            }
            __qdf_trace_noop((((143 as i32)) as u32), ((b"Per-STA Profile Link ID: %u AP removal timer present: %d AP removal timer: %u\0".as_ptr()) as *const u8), (((*(link_info)).link_id) as i32), (((*(link_info)).is_ap_removal_timer_p) as i32), (((*(link_info)).ap_removal_timer) as i32));
            { let __lp = ((&raw mut (*(reconfig_info)).num_links)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        { let __old = linkinfo_remlen; let __nv = __old.wrapping_sub((((2u64)).wrapping_add(subelemseqpayloadlen))); linkinfo_remlen = __nv; __nv };
        { let __old = linkinfo_currpos; let __nv = __old.wrapping_offset(((((2u64)).wrapping_add(subelemseqpayloadlen))) as isize); linkinfo_currpos = __nv; __nv };
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Number of ML probe request links found=%u\0".as_ptr()) as *const u8), (((*(reconfig_info)).num_links) as i32));
    return (0 as u32);
}

// source line 5013
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_get_rvmlie_persta_link_info(mut mlieseq: *mut u8, mut mlieseqlen: u64, mut reconfig_info: *mut ml_rv_info) -> u32 {
    let mut mlie_fixed: *mut wlan_ie_multilink = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_multilink);
    let mut mlcontrol: u16 = 0 as u16;
    let mut variant: u32 = 0 as u32;
    let mut linkinfo: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut linkinfo_len: u64 = 0 as u64;
    let mut rinfo: ml_rv_info = { let mut __init: ml_rv_info = core::mem::zeroed();
__init };
    let mut mlieseqpayloadlen: u64 = 0 as u64;
    let mut mlieseqpayload_copy: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut is_elemfragseq: bool = false;
    let mut defragpayload_len: u64 = 0 as u64;
    let mut tmplen: u64 = 0 as u64;
    let mut ret: u32 = 0 as u32;
    if (!(!(mlieseq).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pointer to Multi-Link element sequence is NULL\0".as_ptr()) as *const u8), ((b"util_get_rvmlie_persta_link_info\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((mlieseqlen) != 0)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of Multi-Link element sequence is zero\0".as_ptr()) as *const u8), ((b"util_get_rvmlie_persta_link_info\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(reconfig_info).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reconfig_info is NULL\0".as_ptr()) as *const u8), ((b"util_get_rvmlie_persta_link_info\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(reconfig_info)).num_links = (0 as u8);
    if ((mlieseqlen) < ((5u64))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Multi-Link element sequence length %zu octets is smaller than required for the fixed portion of Multi-Link element (%zu octets)\0".as_ptr()) as *const u8), ((b"util_get_rvmlie_persta_link_info\0".as_ptr()) as *const u8), mlieseqlen, (5u64));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    mlie_fixed = ((mlieseq) as *mut wlan_ie_multilink);
    if ((((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id)) as *const u8)) as i32)) != ((255 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id_ext)) as *const u8)) as i32)) != ((107 as i32))))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: The element is not a Multi-Link element\0".as_ptr()) as *const u8), ((b"util_get_rvmlie_persta_link_info\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mlcontrol = core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).mlcontrol)) as *const u16);
    variant = ((((((mlcontrol) as i32)) & ((7 as i32)))) as u32);
    if ((variant) != ((((2 as i32)) as u32))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: The variant value %u does not correspond to Reconfig Variant value %u\0".as_ptr()) as *const u8), ((b"util_get_rvmlie_persta_link_info\0".as_ptr()) as *const u8), variant, (2 as i32));
        return (((4 as i32)) as u32);
    }
    mlieseqpayloadlen = (0 as u64);
    tmplen = (0 as u64);
    is_elemfragseq = ((0 as i32)) != 0;
    ret = wlan_get_elem_fragseq_info(mlieseq, mlieseqlen, (((&raw mut (is_elemfragseq))) as *mut bool), (((&raw mut (tmplen))) as *mut u64), (((&raw mut (mlieseqpayloadlen))) as *mut u64));
    if (((0 as u32)) != (ret)) {
        return ret;
    }
    if core::hint::unlikely(is_elemfragseq) {
        if ((tmplen) != (mlieseqlen)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mismatch in values of element fragment sequence total length. Val per frag info determination: %zu octets, val passed as arg: %zu octets\0".as_ptr()) as *const u8), ((b"util_get_rvmlie_persta_link_info\0".as_ptr()) as *const u8), tmplen, mlieseqlen);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((4 as i32)) as u32);
        }
        if (!((mlieseqpayloadlen) != 0)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Multi-Link element fragment sequence payload is reported as 0, investigate\0".as_ptr()) as *const u8), ((b"util_get_rvmlie_persta_link_info\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((16 as i32)) as u32);
        }
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Multi-Link element fragment sequence found with payload len %zu\0".as_ptr()) as *const u8), mlieseqpayloadlen);
    } else {
        if ((mlieseqlen) > ((257 as u64))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Expected presence of valid fragment sequence since Multi-Link element sequence length %zu octets is larger than frag threshold of %zu octets, however no valid fragment sequence found\0".as_ptr()) as *const u8), ((b"util_get_rvmlie_persta_link_info\0".as_ptr()) as *const u8), mlieseqlen, (257 as u64));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((16 as i32)) as u32);
        }
        mlieseqpayloadlen = ((mlieseqlen).wrapping_sub((3 as u64)));
    }
    mlieseqpayload_copy = ((__qdf_mem_malloc(mlieseqpayloadlen, ((b"util_get_rvmlie_persta_link_info\0".as_ptr()) as *const u8), (((5109 as i32)) as u32))) as *mut u8);
    if (!(!(mlieseqpayload_copy).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not allocate memory for Multi-Link element payload copy\0".as_ptr()) as *const u8), ((b"util_get_rvmlie_persta_link_info\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((2 as i32)) as u32);
    }
    if core::hint::unlikely(is_elemfragseq) {
        ret = wlan_defrag_elem_fragseq(((0 as i32)) != 0, mlieseq, mlieseqlen, mlieseqpayload_copy, mlieseqpayloadlen, (((&raw mut (defragpayload_len))) as *mut u64));
        if (((0 as u32)) != (ret)) {
            __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
            return ret;
        }
        if ((defragpayload_len) != (mlieseqpayloadlen)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of de-fragmented payload %zu octets is not equal to length of Multi-Link element fragment sequence payload %zu octets\0".as_ptr()) as *const u8), ((b"util_get_rvmlie_persta_link_info\0".as_ptr()) as *const u8), defragpayload_len, mlieseqpayloadlen);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        }
    } else {
        qdf_mem_copy(((mlieseqpayload_copy) as *mut core::ffi::c_void), ((((mlieseq).wrapping_offset(((2u64)) as isize)).wrapping_offset(((1 as i32)) as isize)) as *const core::ffi::c_void), ((mlieseqpayloadlen) as u32));
    }
    linkinfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    linkinfo_len = (0 as u64);
    ret = util_parse_rv_multi_link_ctrl(mlieseqpayload_copy, mlieseqpayloadlen, (((&raw mut (linkinfo))) as *mut *mut u8), (((&raw mut (linkinfo_len))) as *mut u64));
    if (((0 as u32)) != (ret)) {
        __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
        return ret;
    }
    if (!(!(linkinfo).is_null())) {
        __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
        return (0 as u32);
    }
    ret = util_parse_rv_info_from_linkinfo(linkinfo, linkinfo_len, (((&raw mut (rinfo))) as *mut ml_rv_info));
    if (((0 as u32)) != (ret)) {
        __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
        return ret;
    }
    qdf_mem_copy(((reconfig_info) as *mut core::ffi::c_void), (((((&raw mut (rinfo))) as *mut ml_rv_info)) as *const core::ffi::c_void), (((28u64)) as u32));
    __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 5173
unsafe extern "C" fn util_parse_pa_multi_link_ctrl(mut mlieseqpayload: *mut u8, mut mlieseqpayloadlen: u64, mut link_info: *mut *mut u8, mut link_info_len: *mut u64) -> u32 {
    let mut parsed_payload_len: u64 = 0 as u64;
    let mut cinfo_len: u16 = 0 as u16;
    let mut parsed_cinfo_len: u64 = 0 as u64;
    if (!(!(mlieseqpayload).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload pointer is NULL\0".as_ptr()) as *const u8), ((b"util_parse_pa_multi_link_ctrl\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((mlieseqpayloadlen) != 0)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len is 0\0".as_ptr()) as *const u8), ((b"util_parse_pa_multi_link_ctrl\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((mlieseqpayloadlen) < ((((2 as i32)) as u64))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len %zu < ML Control size %u\0".as_ptr()) as *const u8), ((b"util_parse_pa_multi_link_ctrl\0".as_ptr()) as *const u8), mlieseqpayloadlen, (2 as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    parsed_payload_len = (0 as u64);
    { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((2 as i32)) as u64)); parsed_payload_len = __nv; __nv };
    if ((mlieseqpayloadlen) < (((parsed_payload_len).wrapping_add((((1 as i32)) as u64))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len %zu insufficient for common info length size %u after parsed payload len %zu.\0".as_ptr()) as *const u8), ((b"util_parse_pa_multi_link_ctrl\0".as_ptr()) as *const u8), mlieseqpayloadlen, (1 as i32), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    cinfo_len = (((*((mlieseqpayload).wrapping_offset((parsed_payload_len) as isize)))) as u16);
    { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((1 as i32)) as u64)); parsed_payload_len = __nv; __nv };
    parsed_cinfo_len = (((1 as i32)) as u64);
    if ((mlieseqpayloadlen) < (((parsed_payload_len).wrapping_add((((6 as i32)) as u64))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len %zu insufficient for AP MLD MAC addr size %u after parsed payload len %zu.\0".as_ptr()) as *const u8), ((b"util_parse_pa_multi_link_ctrl\0".as_ptr()) as *const u8), mlieseqpayloadlen, (6 as i32), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    if ((((cinfo_len) as u64)) < (((parsed_cinfo_len).wrapping_add((((6 as i32)) as u64))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Indicated ML Common Info len %u insufficient for AP MLD MAC addr size %u after parsed ML Common Info len %zu.\0".as_ptr()) as *const u8), ((b"util_parse_pa_multi_link_ctrl\0".as_ptr()) as *const u8), ((cinfo_len) as i32), (6 as i32), parsed_cinfo_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((6 as i32)) as u64)); parsed_payload_len = __nv; __nv };
    { let __old = parsed_cinfo_len; let __nv = __old.wrapping_add((((6 as i32)) as u64)); parsed_cinfo_len = __nv; __nv };
    if ((((cinfo_len) as u64)) > (parsed_cinfo_len)) {
        __qdf_trace_noop_ret((((143 as i32)) as u32), ((b"Indicated ML Common Info len %u > expected ML Common Info len %zu.\0".as_ptr()) as *const u8), ((cinfo_len) as i32), parsed_cinfo_len);
        if ((mlieseqpayloadlen) < (((parsed_payload_len).wrapping_add(((((cinfo_len) as u64)).wrapping_sub(parsed_cinfo_len)))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML seq payload len %zu octets insufficient for unrecognized ML Common Info subfield(s) len %zu after parsed payload len %zu.\0".as_ptr()) as *const u8), ((b"util_parse_pa_multi_link_ctrl\0".as_ptr()) as *const u8), mlieseqpayloadlen, ((((cinfo_len) as u64)).wrapping_sub(parsed_cinfo_len)), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        __qdf_trace_noop_ret((((143 as i32)) as u32), ((b"Skipping unrecognized ML Common Info subfield(s) len %zu.\0".as_ptr()) as *const u8), ((((cinfo_len) as u64)).wrapping_sub(parsed_cinfo_len)));
        { let __old = parsed_payload_len; let __nv = __old.wrapping_add(((((cinfo_len) as u64)).wrapping_sub(parsed_cinfo_len))); parsed_payload_len = __nv; __nv };
    }
    if !(link_info_len).is_null() {
        (*(link_info_len)) = ((mlieseqpayloadlen).wrapping_sub(parsed_payload_len));
        __qdf_trace_noop((((143 as i32)) as u32), ((b"link_info_len:%zu, parsed_payload_len:%zu\0".as_ptr()) as *const u8), (*(link_info_len)), parsed_payload_len);
    }
    if ((mlieseqpayloadlen) == (parsed_payload_len)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"No Link Info field present\0".as_ptr()) as *const u8));
        if !(link_info).is_null() {
            (*(link_info)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
        return (0 as u32);
    }
    if !(link_info).is_null() {
        (*(link_info)) = (mlieseqpayload).wrapping_offset((parsed_payload_len) as isize);
    }
    return (0 as u32);
}

// source line 5297
unsafe extern "C" fn util_parse_pamlie_perstaprofile_stactrl(mut subelempayload: *mut u8, mut subelempayloadlen: u64, mut pa_link_info: *mut ml_pa_partner_link_info) -> u32 {
    let mut parsed_payload_len: u64 = (0 as u64);
    let mut stacontrol: u16 = 0 as u16;
    let mut ie: *mut ie_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ie_header);
    let mut extn_ie: *mut extn_ie_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut extn_ie_header);
    if (!(!(subelempayload).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pointer to subelement payload is NULL\0".as_ptr()) as *const u8), ((b"util_parse_pamlie_perstaprofile_stactrl\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((subelempayloadlen) != 0)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of subelement payload is zero\0".as_ptr()) as *const u8), ((b"util_parse_pamlie_perstaprofile_stactrl\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((subelempayloadlen) < ((((2 as i32)) as u64))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Subelement payload length %zu octets is smaller than STA control field of per-STA profile subelement %u octets\0".as_ptr()) as *const u8), ((b"util_parse_pamlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), subelempayloadlen, (2 as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((27 as i32)) as u32);
    }
    parsed_payload_len = (0 as u64);
    qdf_mem_copy((((((&raw mut (stacontrol))) as *mut u16)) as *mut core::ffi::c_void), ((subelempayload) as *const core::ffi::c_void), (((2 as i32)) as u32));
    stacontrol = stacontrol;
    { let __old = parsed_payload_len; let __nv = __old.wrapping_add((((2 as i32)) as u64)); parsed_payload_len = __nv; __nv };
    { let __old = subelempayload; let __nv = __old.wrapping_offset(((2 as i32)) as isize); subelempayload = __nv; __nv };
    (*(pa_link_info)).link_id = ((((((stacontrol) as i32)) & ((15 as i32)))) as u8);
    ml_pa_partner_link_info::__bf_set_edca_ie_present(((pa_link_info) as *mut ml_pa_partner_link_info), (0 as u8));
    ml_pa_partner_link_info::__bf_set_ven_wme_ie_present(((pa_link_info) as *mut ml_pa_partner_link_info), (0 as u8));
    ml_pa_partner_link_info::__bf_set_muedca_ie_present(((pa_link_info) as *mut ml_pa_partner_link_info), (0 as u8));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            if ((subelempayloadlen) < (((parsed_payload_len).wrapping_add((2u64))))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of subelement payload %zu octets not sufficient to contain min ie length %zu after parsed payload length of %zu octets\0".as_ptr()) as *const u8), ((b"util_parse_pamlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), subelempayloadlen, (2u64), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((27 as i32)) as u32);
            }
            ie = ((subelempayload) as *mut ie_header);
            if ((subelempayloadlen) < (((parsed_payload_len).wrapping_add((((2u64)).wrapping_add(((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as u64))))))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of subelement payload %zu octets not sufficient to contain ie length %zu after parsed payload length of %zu octets\0".as_ptr()) as *const u8), ((b"util_parse_pamlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), subelempayloadlen, (((2u64)).wrapping_add(((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as u64))), parsed_payload_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((27 as i32)) as u32);
            }
            match ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_id)) as *const u8)) as i32)) as i128) {
                12 => '__kf_sw_2: {
                    if (ml_pa_partner_link_info::__bf_get_ven_wme_ie_present(((pa_link_info) as *const ml_pa_partner_link_info))) != 0 {
                        break '__kf_sw_2;
                    }
                    if ((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as u64)) == ((18 as u64))) {
                        ml_pa_partner_link_info::__bf_set_edca_ie_present(((pa_link_info) as *mut ml_pa_partner_link_info), (((1 as i32)) as u8));
                        qdf_mem_copy((((((&raw mut (*(pa_link_info)).edca)) as *mut edca_ie)) as *mut core::ffi::c_void), ((subelempayload) as *const core::ffi::c_void), (((20u64)) as u32));
                    } else {
                        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid edca length %d in PAV IE\0".as_ptr()) as *const u8), ((b"util_parse_pamlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32));
                    }
                    break '__kf_sw_2;
                },
                221 => '__kf_sw_2: {
                    if (((((is_wme_param(((((ie) as *mut u8)) as *const u8))) as i32)) != 0) && (((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32)) == ((24 as i32))))) {
                        ml_pa_partner_link_info::__bf_set_ven_wme_ie_present(((pa_link_info) as *mut ml_pa_partner_link_info), (((1 as i32)) as u8));
                        qdf_mem_copy(((((ml_pa_partner_link_info::__fld_ptr_ven_wme_ie_bytes(((pa_link_info) as *mut ml_pa_partner_link_info))) as *mut [u8; 26])) as *mut core::ffi::c_void), ((subelempayload) as *const core::ffi::c_void), (((26 as u64)) as u32));
                        ml_pa_partner_link_info::__bf_set_edca_ie_present(((pa_link_info) as *mut ml_pa_partner_link_info), (0 as u8));
                    } else {
                        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unrelated Venfor IE reecived ie_id %d ie_len %d\0".as_ptr()) as *const u8), ((b"util_parse_pamlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_id)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32));
                    }
                    break '__kf_sw_2;
                },
                255 => '__kf_sw_2: {
                    extn_ie = ((ie) as *mut extn_ie_header);
                    if (!((core::ptr::read_unaligned(((&raw mut (*(extn_ie)).ie_len)) as *const u8)) != 0)) {
                        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: extn element has zero len\0".as_ptr()) as *const u8), ((b"util_parse_pamlie_perstaprofile_stactrl\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                        return (((27 as i32)) as u32);
                    }
                    match ((((core::ptr::read_unaligned(((&raw mut (*(extn_ie)).ie_extn_id)) as *const u8)) as i32)) as i128) {
                        38 => '__kf_sw_3: {
                            if ((((core::ptr::read_unaligned(((&raw mut (*(extn_ie)).ie_len)) as *const u8)) as i32)) == ((255 as i32))) {
                                ml_pa_partner_link_info::__bf_set_muedca_ie_present(((pa_link_info) as *mut ml_pa_partner_link_info), (((1 as i32)) as u8));
                                qdf_mem_copy((((((&raw mut (*(pa_link_info)).muedca)) as *mut muedca_ie)) as *mut core::ffi::c_void), ((subelempayload) as *const core::ffi::c_void), (((16u64)) as u32));
                            } else {
                                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid muedca length %d in PAV IE\0".as_ptr()) as *const u8), ((b"util_parse_pamlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32));
                            }
                            break '__kf_sw_3;
                        },
                        _ => '__kf_sw_3: {
                            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unrelated Extn IE reecived ie_id %d ie_len %d extid %d IN PAV IE\0".as_ptr()) as *const u8), ((b"util_parse_pamlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_id)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(extn_ie)).ie_extn_id)) as *const u8)) as i32));
                            break '__kf_sw_3;
                        },
                    }
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unrelated IE reecived ie_id %d ie_len %d in PAV IE\0".as_ptr()) as *const u8), ((b"util_parse_pamlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_id)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as i32));
                    break '__kf_sw_2;
                },
            }
            { let __old = subelempayload; let __nv = __old.wrapping_offset((((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as u64)).wrapping_add((2u64)))) as isize); subelempayload = __nv; __nv };
            { let __old = parsed_payload_len; let __nv = __old.wrapping_add(((((core::ptr::read_unaligned(((&raw mut (*(ie)).ie_len)) as *const u8)) as u64)).wrapping_add((2u64)))); parsed_payload_len = __nv; __nv };
        }
        if !(((parsed_payload_len) < (subelempayloadlen))) { break '__kf_loop_1; }
    }
    if ((parsed_payload_len) != (subelempayloadlen)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error in processing per sta profile of PA ML IE %zu %zu\0".as_ptr()) as *const u8), ((b"util_parse_pamlie_perstaprofile_stactrl\0".as_ptr()) as *const u8), parsed_payload_len, subelempayloadlen);
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Link id %d presence of edca %d muedca %d wme %d\0".as_ptr()) as *const u8), (((*(pa_link_info)).link_id) as i32), ((ml_pa_partner_link_info::__bf_get_edca_ie_present(((pa_link_info) as *const ml_pa_partner_link_info))) as i32), ((ml_pa_partner_link_info::__bf_get_muedca_ie_present(((pa_link_info) as *const ml_pa_partner_link_info))) as i32), ((ml_pa_partner_link_info::__bf_get_ven_wme_ie_present(((pa_link_info) as *const ml_pa_partner_link_info))) as i32));
    return (0 as u32);
}

// source line 5467
unsafe extern "C" fn util_parse_pa_info_from_linkinfo(mut linkinfo: *mut u8, mut linkinfo_len: u64, mut pa_info: *mut ml_pa_info) -> u32 {
    let mut linkinfo_currpos: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut linkinfo_remlen: u64 = 0 as u64;
    let mut is_subelemfragseq: bool = false;
    let mut subelemid: u8 = 0 as u8;
    let mut subelemseqtotallen: u64 = 0 as u64;
    let mut subelemseqpayloadlen: u64 = 0 as u64;
    let mut defragpayload_len: u64 = 0 as u64;
    let mut ret: u32 = 0 as u32;
    if (!(!(linkinfo).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: linkinfo is NULL\0".as_ptr()) as *const u8), ((b"util_parse_pa_info_from_linkinfo\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((linkinfo_len) != 0)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: linkinfo_len is zero\0".as_ptr()) as *const u8), ((b"util_parse_pa_info_from_linkinfo\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(pa_info).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML pa info is NULL\0".as_ptr()) as *const u8), ((b"util_parse_pa_info_from_linkinfo\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(pa_info)).num_links = (0 as u8);
    linkinfo_currpos = linkinfo;
    linkinfo_remlen = linkinfo_len;
    '__kf_loop_1: while (((linkinfo_remlen) != 0) && ((((((*(pa_info)).num_links) as u64)) < ((2 as u64))))) {
        if ((linkinfo_remlen) < ((2u64))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Remaining length in link info %zu octets is smaller than subelement header length %zu octets\0".as_ptr()) as *const u8), ((b"util_parse_pa_info_from_linkinfo\0".as_ptr()) as *const u8), linkinfo_remlen, (2u64));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((27 as i32)) as u32);
        }
        subelemid = (*(linkinfo_currpos).wrapping_offset(((0 as i32)) as isize));
        is_subelemfragseq = ((0 as i32)) != 0;
        subelemseqtotallen = (0 as u64);
        subelemseqpayloadlen = (0 as u64);
        ret = wlan_get_subelem_fragseq_info((((254 as i32)) as u8), linkinfo_currpos, linkinfo_remlen, (((&raw mut (is_subelemfragseq))) as *mut bool), (((&raw mut (subelemseqtotallen))) as *mut u64), (((&raw mut (subelemseqpayloadlen))) as *mut u64));
        if (((0 as u32)) != (ret)) {
            return ret;
        }
        if core::hint::unlikely(is_subelemfragseq) {
            if (!((subelemseqpayloadlen) != 0)) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Subelement fragment sequence payload is reported as 0, investigate\0".as_ptr()) as *const u8), ((b"util_parse_pa_info_from_linkinfo\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((16 as i32)) as u32);
            }
            __qdf_trace_noop((((143 as i32)) as u32), ((b"Subelement fragment sequence found with payload len %zu\0".as_ptr()) as *const u8), subelemseqpayloadlen);
            ret = wlan_defrag_subelem_fragseq(((1 as i32)) != 0, (((254 as i32)) as u8), linkinfo_currpos, linkinfo_remlen, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (0 as u64), (((&raw mut (defragpayload_len))) as *mut u64));
            if (((0 as u32)) != (ret)) {
                return ret;
            }
            if ((defragpayload_len) != (subelemseqpayloadlen)) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of defragmented payload %zu octets is not equal to length of subelement fragment sequence payload %zu octets\0".as_ptr()) as *const u8), ((b"util_parse_pa_info_from_linkinfo\0".as_ptr()) as *const u8), defragpayload_len, subelemseqpayloadlen);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((16 as i32)) as u32);
            }
            { let __old = linkinfo_remlen; let __nv = __old.wrapping_sub(((((subelemseqtotallen).wrapping_sub(subelemseqpayloadlen))).wrapping_sub((2u64)))); linkinfo_remlen = __nv; __nv };
        } else {
            if ((linkinfo_remlen) < ((((2u64)).wrapping_add((((*(linkinfo_currpos).wrapping_offset(((1 as i32)) as isize))) as u64))))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Remaining length in link info %zu octets is smaller than total size of current subelement %zu octets\0".as_ptr()) as *const u8), ((b"util_parse_pa_info_from_linkinfo\0".as_ptr()) as *const u8), linkinfo_remlen, (((2u64)).wrapping_add((((*(linkinfo_currpos).wrapping_offset(((1 as i32)) as isize))) as u64))));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((27 as i32)) as u32);
            }
            subelemseqpayloadlen = (((*(linkinfo_currpos).wrapping_offset(((1 as i32)) as isize))) as u64);
        }
        if ((((subelemid) as i32)) == ((0 as i32))) {
            let mut link_info: *mut ml_pa_partner_link_info = (((((((&raw mut (*(pa_info)).link_info)) as *mut ml_pa_partner_link_info)).wrapping_offset(((*(pa_info)).num_links) as isize))) as *mut ml_pa_partner_link_info);
            ret = util_parse_pamlie_perstaprofile_stactrl((linkinfo_currpos).wrapping_offset(((2u64)) as isize), subelemseqpayloadlen, link_info);
            if (((0 as u32)) != (ret)) {
                return ret;
            }
        }
        { let __lp = ((&raw mut (*(pa_info)).num_links)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __old = linkinfo_remlen; let __nv = __old.wrapping_sub((((2u64)).wrapping_add(subelemseqpayloadlen))); linkinfo_remlen = __nv; __nv };
        { let __old = linkinfo_currpos; let __nv = __old.wrapping_offset(((((2u64)).wrapping_add(subelemseqpayloadlen))) as isize); linkinfo_currpos = __nv; __nv };
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Number of ML probe request links found=%u\0".as_ptr()) as *const u8), (((*(pa_info)).num_links) as i32));
    return (0 as u32);
}

// source line 5610
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_get_pav_mlie_link_info(mut mlieseq: *mut u8, mut mlieseqlen: u64, mut pa_info: *mut ml_pa_info) -> u32 {
    let mut mlie_fixed: *mut wlan_ie_multilink = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_multilink);
    let mut mlcontrol: u16 = 0 as u16;
    let mut variant: u32 = 0 as u32;
    let mut linkinfo: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut linkinfo_len: u64 = 0 as u64;
    let mut painfo: ml_pa_info = { let mut __init: ml_pa_info = core::mem::zeroed();
__init };
    let mut mlieseqpayloadlen: u64 = 0 as u64;
    let mut mlieseqpayload_copy: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut is_elemfragseq: bool = false;
    let mut defragpayload_len: u64 = 0 as u64;
    let mut tmplen: u64 = 0 as u64;
    let mut ret: u32 = 0 as u32;
    if (!(!(mlieseq).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pointer to Multi-Link element sequence is NULL\0".as_ptr()) as *const u8), ((b"util_get_pav_mlie_link_info\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((mlieseqlen) != 0)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of Multi-Link element sequence is zero\0".as_ptr()) as *const u8), ((b"util_get_pav_mlie_link_info\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(pa_info).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pa_info is NULL\0".as_ptr()) as *const u8), ((b"util_get_pav_mlie_link_info\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(pa_info)).num_links = (0 as u8);
    if ((mlieseqlen) < ((5u64))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Multi-Link element sequence length %zu octets is smaller than required for the fixed portion of Multi-Link element (%zu octets)\0".as_ptr()) as *const u8), ((b"util_get_pav_mlie_link_info\0".as_ptr()) as *const u8), mlieseqlen, (5u64));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    mlie_fixed = ((mlieseq) as *mut wlan_ie_multilink);
    if ((((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id)) as *const u8)) as i32)) != ((255 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).elem_id_ext)) as *const u8)) as i32)) != ((107 as i32))))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: The element is not a Multi-Link element\0".as_ptr()) as *const u8), ((b"util_get_pav_mlie_link_info\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mlcontrol = core::ptr::read_unaligned(((&raw mut (*(mlie_fixed)).mlcontrol)) as *const u16);
    variant = ((((((mlcontrol) as i32)) & ((7 as i32)))) as u32);
    if ((variant) != ((((4 as i32)) as u32))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: The variant value %u does not correspond to priority access Variant value %u\0".as_ptr()) as *const u8), ((b"util_get_pav_mlie_link_info\0".as_ptr()) as *const u8), variant, (4 as i32));
        return (((4 as i32)) as u32);
    }
    mlieseqpayloadlen = (0 as u64);
    tmplen = (0 as u64);
    is_elemfragseq = ((0 as i32)) != 0;
    ret = wlan_get_elem_fragseq_info(mlieseq, mlieseqlen, (((&raw mut (is_elemfragseq))) as *mut bool), (((&raw mut (tmplen))) as *mut u64), (((&raw mut (mlieseqpayloadlen))) as *mut u64));
    if (((0 as u32)) != (ret)) {
        return ret;
    }
    if core::hint::unlikely(is_elemfragseq) {
        if ((tmplen) != (mlieseqlen)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mismatch in values of element fragment sequence total length. Val per frag info determination: %zu octets, val passed as arg: %zu octets\0".as_ptr()) as *const u8), ((b"util_get_pav_mlie_link_info\0".as_ptr()) as *const u8), tmplen, mlieseqlen);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((4 as i32)) as u32);
        }
        if (!((mlieseqpayloadlen) != 0)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Multi-Link element fragment sequence payload is reported as 0, investigate\0".as_ptr()) as *const u8), ((b"util_get_pav_mlie_link_info\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((16 as i32)) as u32);
        }
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Multi-Link element fragment sequence found with payload len %zu\0".as_ptr()) as *const u8), mlieseqpayloadlen);
    } else {
        if ((mlieseqlen) > ((257 as u64))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Expected presence of valid fragment sequence since Multi-Link element sequence length %zu octets is larger than frag threshold of %zu octets, however no valid fragment sequence found\0".as_ptr()) as *const u8), ((b"util_get_pav_mlie_link_info\0".as_ptr()) as *const u8), mlieseqlen, (257 as u64));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((16 as i32)) as u32);
        }
        mlieseqpayloadlen = ((mlieseqlen).wrapping_sub((3 as u64)));
    }
    mlieseqpayload_copy = ((__qdf_mem_malloc(mlieseqpayloadlen, ((b"util_get_pav_mlie_link_info\0".as_ptr()) as *const u8), (((5706 as i32)) as u32))) as *mut u8);
    if (!(!(mlieseqpayload_copy).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not allocate memory for Multi-Link element payload copy\0".as_ptr()) as *const u8), ((b"util_get_pav_mlie_link_info\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((2 as i32)) as u32);
    }
    if core::hint::unlikely(is_elemfragseq) {
        ret = wlan_defrag_elem_fragseq(((0 as i32)) != 0, mlieseq, mlieseqlen, mlieseqpayload_copy, mlieseqpayloadlen, (((&raw mut (defragpayload_len))) as *mut u64));
        if (((0 as u32)) != (ret)) {
            __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
            return ret;
        }
        if ((defragpayload_len) != (mlieseqpayloadlen)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of de-fragmented payload %zu octets is not equal to length of Multi-Link element fragment sequence payload %zu octets\0".as_ptr()) as *const u8), ((b"util_get_pav_mlie_link_info\0".as_ptr()) as *const u8), defragpayload_len, mlieseqpayloadlen);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        }
    } else {
        qdf_mem_copy(((mlieseqpayload_copy) as *mut core::ffi::c_void), ((((mlieseq).wrapping_offset(((2u64)) as isize)).wrapping_offset(((1 as i32)) as isize)) as *const core::ffi::c_void), ((mlieseqpayloadlen) as u32));
    }
    linkinfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    linkinfo_len = (0 as u64);
    ret = util_parse_pa_multi_link_ctrl(mlieseqpayload_copy, mlieseqpayloadlen, (((&raw mut (linkinfo))) as *mut *mut u8), (((&raw mut (linkinfo_len))) as *mut u64));
    if (((0 as u32)) != (ret)) {
        __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
        return ret;
    }
    if (!(!(linkinfo).is_null())) {
        __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
        return (0 as u32);
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Dumping hex of link info after parsing Multi-Link element control\0".as_ptr()) as *const u8));
    qdf_trace_hex_dump((((143 as i32)) as u32), (((2 as i32)) as u32), ((linkinfo) as *mut core::ffi::c_void), ((linkinfo_len) as i32));
    ret = util_parse_pa_info_from_linkinfo(linkinfo, linkinfo_len, (((&raw mut (painfo))) as *mut ml_pa_info));
    if (((0 as u32)) != (ret)) {
        __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
        return ret;
    }
    qdf_mem_copy(((pa_info) as *mut core::ffi::c_void), (((((&raw mut (painfo))) as *mut ml_pa_info)) as *const core::ffi::c_void), (((95u64)) as u32));
    __qdf_mem_free(((mlieseqpayload_copy) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 5777
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_add_bw_ind(mut bw_ind: *mut wlan_ie_bw_ind, mut ccfs0: u8, mut ccfs1: u8, mut ch_width: u32, mut puncture_bitmap: u16, mut bw_ind_len: *mut i32) -> u32 {
    let mut bw_ind_width: u8 = 0 as u8;
    if (!(!(bw_ind).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pointer to bandwidth indiaction element is NULL\0".as_ptr()) as *const u8), ((b"util_add_bw_ind\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(bw_ind_len).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Length of bandwidth indaication element is Zero\0".as_ptr()) as *const u8), ((b"util_add_bw_ind\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    match ((ch_width) as i128) {
        0 => '__kf_sw_1: {
            bw_ind_width = (0 as u8);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            bw_ind_width = (((1 as i32)) as u8);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            bw_ind_width = (((2 as i32)) as u8);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            bw_ind_width = (((3 as i32)) as u8);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            bw_ind_width = (((4 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            bw_ind_width = (0 as u8);
        },
    }
    core::ptr::write_unaligned(((&raw mut (*(bw_ind)).elem_id)) as *mut u8, (((255 as i32)) as u8));
    (*(bw_ind_len)) = (9 as i32);
    core::ptr::write_unaligned(((&raw mut (*(bw_ind)).elem_len)) as *mut u8, (((7 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(bw_ind)).elem_id_extn)) as *mut u8, (((135 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(bw_ind)).ccfs0)) as *mut u8, ccfs0);
    core::ptr::write_unaligned(((&raw mut (*(bw_ind)).ccfs1)) as *mut u8, ccfs1);
    {
        { let __up = ((&raw mut (*(bw_ind)).control)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old & ((((!((7 as i32)))) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
        { let __up = ((&raw mut (*(bw_ind)).control)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((((((bw_ind_width) as i32)) & ((7 as i32)))) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (puncture_bitmap) != 0 {
        (*((((&raw mut (*(bw_ind)).disabled_sub_chan_bitmap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((((puncture_bitmap) as i32)) & ((255 as i32)))) as u8);
        (*((((&raw mut (*(bw_ind)).disabled_sub_chan_bitmap)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((((puncture_bitmap) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
        {
            { let __up = ((&raw mut (*(bw_ind)).bw_ind_param)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old & ((((!((2 as i32)))) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
            { let __up = ((&raw mut (*(bw_ind)).bw_ind_param)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((2 as i32)) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
        }
    } else {
        {
            { let __up = ((&raw mut (*(bw_ind)).bw_ind_param)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old & ((((!((2 as i32)))) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
            { let __up = ((&raw mut (*(bw_ind)).bw_ind_param)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((0 as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
        }
        { let __up = ((&raw mut (*(bw_ind)).elem_len)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = __old.wrapping_sub((((2 as u64)) as u8)); core::ptr::write_unaligned(__up, __nv); __nv };
        { let __lp = (bw_ind_len) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_sub((((2 as u64)) as i32)); *__lp = __nv; __nv };
    }
    return (0 as u32);
}

// source line 5843
#[unsafe(no_mangle)]
pub unsafe extern "C" fn util_parse_bw_ind(mut bw_ind: *mut wlan_ie_bw_ind, mut ccfs0: *mut u8, mut ccfs1: *mut u8, mut ch_width: *mut u32, mut puncture_bitmap: *mut u16) -> u32 {
    let mut bw_ind_width: u8 = 0 as u8;
    if (!(!(bw_ind).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pointer to bandwidth indiaction element is NULL\0".as_ptr()) as *const u8), ((b"util_parse_bw_ind\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(ccfs0)) = core::ptr::read_unaligned(((&raw mut (*(bw_ind)).ccfs0)) as *const u8);
    (*(ccfs1)) = core::ptr::read_unaligned(((&raw mut (*(bw_ind)).ccfs1)) as *const u8);
    bw_ind_width = ((((((core::ptr::read_unaligned(((&raw mut (*(bw_ind)).control)) as *const u8)) as i32)) & ((7 as i32)))) as u8);
    match ((((bw_ind_width) as i32)) as i128) {
        0 => '__kf_sw_1: {
            (*(ch_width)) = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(ch_width)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(ch_width)) = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(ch_width)) = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(ch_width)) = (((7 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(ch_width)) = (0 as u32);
        },
    }
    if (((((((core::ptr::read_unaligned(((&raw mut (*(bw_ind)).bw_ind_param)) as *const u8)) as i32)) >> (((1 as i32)) as u32))) & ((1 as i32)))) != 0 {
        {
            { let __lp = (puncture_bitmap) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((255 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (puncture_bitmap) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((((*((((&raw mut (*(bw_ind)).disabled_sub_chan_bitmap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((255 as i32)))) as u16))); *__lp = __nv; __nv };
        }
        {
            { let __lp = (puncture_bitmap) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((65280 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (puncture_bitmap) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((((((*((((&raw mut (*(bw_ind)).disabled_sub_chan_bitmap)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((255 as i32)))) << (((8 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        }
    } else {
        (*(puncture_bitmap)) = (0 as u16);
    }
    return (0 as u32);
}

