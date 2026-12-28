// ===========================================================================
// LAYER 1: Module Core Logic — os_if_dp_stc
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/dp/src/os_if_dp_stc.c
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
    pub static flow_tuple_policy: [nla_policy; 8] = unsafe { { let mut __init: [nla_policy; 8] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[2].r#type = (((3 as i32)) as u8);
__init[3].r#type = (((11 as i32)) as u8);
__init[3].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[3], (((16u64)) as i16));
nla_policy::__fld_set_max(&raw mut __init[3], (((16u64)) as i16));
__init[4].r#type = (((11 as i32)) as u8);
__init[4].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[4], (((16u64)) as i16));
nla_policy::__fld_set_max(&raw mut __init[4], (((16u64)) as i16));
__init[5].r#type = (((2 as i32)) as u8);
__init[6].r#type = (((2 as i32)) as u8);
__init[7].r#type = (((1 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static flow_classify_result_policy: [nla_policy; 3] = unsafe { { let mut __init: [nla_policy; 3] = core::mem::zeroed();
__init[1].r#type = (((8 as i32)) as u8);
__init[2].r#type = (((1 as i32)) as u8);
__init } };
}
pub use __globals::flow_tuple_policy;
pub use __globals::flow_classify_result_policy;

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_dp_flow_classify_result(mut wiphy: *mut wiphy, mut data: *const core::ffi::c_void, mut data_len: i32) -> u32 {
    let mut tb: [*mut nlattr; 3] = core::mem::zeroed::<[*mut nlattr; 3]>();
    let mut flow_tuple_tb: [*mut nlattr; 8] = core::mem::zeroed::<[*mut nlattr; 8]>();
    let mut flow_classify_result: wlan_dp_stc_flow_classify_result = core::mem::zeroed::<wlan_dp_stc_flow_classify_result>();
    let mut ipv4_src_attr: u32 = (((1 as i32)) as u32);
    let mut ipv4_dst_attr: u32 = (((2 as i32)) as u32);
    let mut ipv6_src_attr: u32 = (((3 as i32)) as u32);
    let mut ipv6_dst_attr: u32 = (((4 as i32)) as u32);
    let mut nest_attr_id: u32 = 0 as u32;
    let mut attr_id: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    attr_id = (((2 as i32)) as u32);
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), ((attr_id) as i32), ((data) as *const nlattr), data_len, (((&raw const (flow_classify_result_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: Invalid flow classify result attributes\0".as_ptr()) as *const u8), ((b"os_if_dp_flow_classify_result\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    nest_attr_id = (((1 as i32)) as u32);
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((nest_attr_id) as isize))).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: flow tuple not specified\0".as_ptr()) as *const u8), ((b"os_if_dp_flow_classify_result\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    attr_id = (((7 as i32)) as u32);
    ret = wlan_cfg80211_nla_parse_nested((((&raw mut (flow_tuple_tb))) as *mut *mut nlattr), ((attr_id) as i32), (((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((nest_attr_id) as isize))) as *const nlattr), (((&raw const (flow_tuple_policy))) as *const nla_policy));
    if (ret) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: parsing flow tuple failed\0".as_ptr()) as *const u8), ((b"os_if_dp_flow_classify_result\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((!((*((((&raw mut (flow_tuple_tb))) as *mut *mut nlattr)).wrapping_offset((ipv4_src_attr) as isize))).is_null()) && (!((*((((&raw mut (flow_tuple_tb))) as *mut *mut nlattr)).wrapping_offset((ipv4_dst_attr) as isize))).is_null())) {
        (((flow_classify_result).flow_tuple).src_ip).ipv4_addr = nla_get_u32((((*((((&raw mut (flow_tuple_tb))) as *mut *mut nlattr)).wrapping_offset((ipv4_src_attr) as isize))) as *const nlattr));
        (((flow_classify_result).flow_tuple).dst_ip).ipv4_addr = nla_get_u32((((*((((&raw mut (flow_tuple_tb))) as *mut *mut nlattr)).wrapping_offset((ipv4_dst_attr) as isize))) as *const nlattr));
    } else {
        if ((!((*((((&raw mut (flow_tuple_tb))) as *mut *mut nlattr)).wrapping_offset((ipv6_src_attr) as isize))).is_null()) && (!((*((((&raw mut (flow_tuple_tb))) as *mut *mut nlattr)).wrapping_offset((ipv6_dst_attr) as isize))).is_null())) {
            let mut ipv6_addr: in6_addr = nla_get_in6_addr((((*((((&raw mut (flow_tuple_tb))) as *mut *mut nlattr)).wrapping_offset((ipv6_src_attr) as isize))) as *const nlattr));
            qdf_mem_copy((((((&raw mut (((flow_classify_result).flow_tuple).src_ip).ipv6_addr)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut ((ipv6_addr).in6_u).u6_addr32)) as *mut u32)) as *const core::ffi::c_void), (((16u64)) as u32));
            ipv6_addr = nla_get_in6_addr((((*((((&raw mut (flow_tuple_tb))) as *mut *mut nlattr)).wrapping_offset((ipv6_dst_attr) as isize))) as *const nlattr));
            qdf_mem_copy((((((&raw mut (((flow_classify_result).flow_tuple).dst_ip).ipv6_addr)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut ((ipv6_addr).in6_u).u6_addr32)) as *mut u32)) as *const core::ffi::c_void), (((16u64)) as u32));
        } else {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: IP address not present in flow tuple\0".as_ptr()) as *const u8), ((b"os_if_dp_flow_classify_result\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
    }
    attr_id = (((5 as i32)) as u32);
    if (!(!((*((((&raw mut (flow_tuple_tb))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: source port missing in flow tuple\0".as_ptr()) as *const u8), ((b"os_if_dp_flow_classify_result\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ((flow_classify_result).flow_tuple).src_port = nla_get_u16((((*((((&raw mut (flow_tuple_tb))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))) as *const nlattr));
    attr_id = (((6 as i32)) as u32);
    if (!(!((*((((&raw mut (flow_tuple_tb))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: destination port missing in flow tuple\0".as_ptr()) as *const u8), ((b"os_if_dp_flow_classify_result\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ((flow_classify_result).flow_tuple).dst_port = nla_get_u16((((*((((&raw mut (flow_tuple_tb))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))) as *const nlattr));
    attr_id = (((7 as i32)) as u32);
    if (!(!((*((((&raw mut (flow_tuple_tb))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: Protocol missing in flow tuple\0".as_ptr()) as *const u8), ((b"os_if_dp_flow_classify_result\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ((flow_classify_result).flow_tuple).proto = ((nla_get_u16((((*((((&raw mut (flow_tuple_tb))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))) as *const nlattr))) as u8);
    attr_id = (((2 as i32)) as u32);
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: traffic type not specified\0".as_ptr()) as *const u8), ((b"os_if_dp_flow_classify_result\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (flow_classify_result).traffic_type = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))) as *const nlattr));
    ucfg_dp_flow_classify_result((((&raw mut (flow_classify_result))) as *mut wlan_dp_stc_flow_classify_result));
    return (0 as u32);
}

// source line 153
#[inline(always)]
unsafe extern "C" fn is_flow_tuple_ipv4(mut flow_tuple: *mut flow_info) -> bool {
    if core::hint::likely(((((((*(flow_tuple)).flags) as u64)) | ((1 as u64)))) != 0) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 161
#[inline(always)]
unsafe extern "C" fn is_flow_tuple_ipv6(mut flow_tuple: *mut flow_info) -> bool {
    if core::hint::likely(((((((*(flow_tuple)).flags) as u64)) | ((2 as u64)))) != 0) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 170
#[inline(always)]
unsafe extern "C" fn os_if_dp_print_tuple(mut flow_tuple: *mut flow_info) {
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_len: u16 = (((256 as i32)) as u16);
    let mut len: u16 = (0 as u16);
    buf = ((__qdf_mem_malloc((((256 as i32)) as u64), ((b"os_if_dp_print_tuple\0".as_ptr()) as *const u8), (((175 as i32)) as u32))) as *mut u8);
    if (!(!(buf).is_null())) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"log buffer allocation failed\0".as_ptr()) as *const u8));
        return;
    }
    len = ((scnprintf(buf, ((buf_len) as u64), ((b"Flow tuple: \0".as_ptr()) as *const u8))) as u16);
    if is_flow_tuple_ipv4(flow_tuple) {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" 0x%x\0".as_ptr()) as *const u8), ((*(flow_tuple)).src_ip).ipv4_addr)) as u16)); len = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" 0x%x\0".as_ptr()) as *const u8), ((*(flow_tuple)).dst_ip).ipv4_addr)) as u16)); len = __nv; __nv };
    } else {
        if is_flow_tuple_ipv6(flow_tuple) {
            { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" 0x%x-0x%x-0x%x-0x%x\0".as_ptr()) as *const u8), (*((((&raw mut ((*(flow_tuple)).src_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(flow_tuple)).src_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(flow_tuple)).src_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(flow_tuple)).src_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)))) as u16)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" 0x%x-0x%x-0x%x-0x%x\0".as_ptr()) as *const u8), (*((((&raw mut ((*(flow_tuple)).dst_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(flow_tuple)).dst_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(flow_tuple)).dst_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut ((*(flow_tuple)).dst_ip).ipv6_addr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)))) as u16)); len = __nv; __nv };
        }
    }
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" %u\0".as_ptr()) as *const u8), (((*(flow_tuple)).src_port) as i32))) as u16)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" %u\0".as_ptr()) as *const u8), (((*(flow_tuple)).dst_port) as i32))) as u16)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" %u\0".as_ptr()) as *const u8), (((*(flow_tuple)).proto) as i32))) as u16)); len = __nv; __nv };
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %s\0".as_ptr()) as *const u8), buf);
    __qdf_mem_free(((buf) as *mut core::ffi::c_void));
}

// source line 214
unsafe extern "C" fn os_if_dp_print_flow_txrx_stats(mut flow_samples: *mut wlan_dp_stc_flow_samples) {
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_len: u16 = (((256 as i32)) as u16);
    let mut len: u16 = (0 as u16);
    let mut txrx_samples: *mut [wlan_dp_stc_txrx_samples; 2] = (((&raw mut (*(flow_samples)).txrx_samples)) as *mut [wlan_dp_stc_txrx_samples; 2]);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    buf = ((__qdf_mem_malloc((((256 as i32)) as u64), ((b"os_if_dp_print_flow_txrx_stats\0".as_ptr()) as *const u8), (((221 as i32)) as u32))) as *mut u8);
    if (!(!(buf).is_null())) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"log buffer allocation failed\0".as_ptr()) as *const u8));
        return;
    }
    len = ((scnprintf(buf, ((buf_len) as u64), ((b"Flow TxRx Stats:\0".as_ptr()) as *const u8))) as u16);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %s\0".as_ptr()) as *const u8), buf);
    len = (0 as u16);
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b"%20s %32s %32s %32s %32s %32s\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((b"Sample1          \0".as_ptr()) as *mut u8), ((b"Sample2          \0".as_ptr()) as *mut u8), ((b"Sample3          \0".as_ptr()) as *mut u8), ((b"Sample4          \0".as_ptr()) as *mut u8), ((b"Sample5          \0".as_ptr()) as *mut u8))) as u16)); len = __nv; __nv };
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %s\0".as_ptr()) as *const u8), buf);
    len = (0 as u16);
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b"%20s %15s %15s %15s %15s %15s %15s %15s %15s %15s %15s\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((b"WIN1     \0".as_ptr()) as *mut u8), ((b"WIN2     \0".as_ptr()) as *mut u8), ((b"WIN1     \0".as_ptr()) as *mut u8), ((b"WIN2     \0".as_ptr()) as *mut u8), ((b"WIN1     \0".as_ptr()) as *mut u8), ((b"WIN2     \0".as_ptr()) as *mut u8), ((b"WIN1     \0".as_ptr()) as *mut u8), ((b"WIN2     \0".as_ptr()) as *mut u8), ((b"WIN1     \0".as_ptr()) as *mut u8), ((b"WIN2     \0".as_ptr()) as *mut u8))) as u16)); len = __nv; __nv };
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %s\0".as_ptr()) as *const u8), buf);
    len = (0 as u16);
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b"%20s\0".as_ptr()) as *const u8), ((b"UL bytes: \0".as_ptr()) as *mut u8))) as u16)); len = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((2 as i32)))) { break '__kf_loop_2; }
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" %15llu\0".as_ptr()) as *const u8), (((*(((((txrx_samples).wrapping_offset((i) as isize))) as *mut wlan_dp_stc_txrx_samples)).wrapping_offset((j) as isize))).tx).bytes)) as u16)); len = __nv; __nv };
                }
            }
        }
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %s\0".as_ptr()) as *const u8), buf);
    len = (0 as u16);
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b"%20s\0".as_ptr()) as *const u8), ((b"UL pkts: \0".as_ptr()) as *mut u8))) as u16)); len = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_3; }
            {
                j = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((2 as i32)))) { break '__kf_loop_4; }
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" %15u\0".as_ptr()) as *const u8), (((*(((((txrx_samples).wrapping_offset((i) as isize))) as *mut wlan_dp_stc_txrx_samples)).wrapping_offset((j) as isize))).tx).pkts)) as u16)); len = __nv; __nv };
                }
            }
        }
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %s\0".as_ptr()) as *const u8), buf);
    len = (0 as u16);
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b"%20s\0".as_ptr()) as *const u8), ((b"UL pkt_size_min: \0".as_ptr()) as *mut u8))) as u16)); len = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_5; }
            {
                j = (0 as i32);
                let mut __kf_first_6: bool = true;
                '__kf_loop_6: loop {
                    if __kf_first_6 { __kf_first_6 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((2 as i32)))) { break '__kf_loop_6; }
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" %15u\0".as_ptr()) as *const u8), (((*(((((txrx_samples).wrapping_offset((i) as isize))) as *mut wlan_dp_stc_txrx_samples)).wrapping_offset((j) as isize))).tx).pkt_size_min)) as u16)); len = __nv; __nv };
                }
            }
        }
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %s\0".as_ptr()) as *const u8), buf);
    len = (0 as u16);
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b"%20s\0".as_ptr()) as *const u8), ((b"UL pkt_size_max: \0".as_ptr()) as *mut u8))) as u16)); len = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_7: bool = true;
        '__kf_loop_7: loop {
            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_7; }
            {
                j = (0 as i32);
                let mut __kf_first_8: bool = true;
                '__kf_loop_8: loop {
                    if __kf_first_8 { __kf_first_8 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((2 as i32)))) { break '__kf_loop_8; }
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" %15u\0".as_ptr()) as *const u8), (((*(((((txrx_samples).wrapping_offset((i) as isize))) as *mut wlan_dp_stc_txrx_samples)).wrapping_offset((j) as isize))).tx).pkt_size_max)) as u16)); len = __nv; __nv };
                }
            }
        }
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %s\0".as_ptr()) as *const u8), buf);
    len = (0 as u16);
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b"%20s\0".as_ptr()) as *const u8), ((b"UL pkt_iat_min: \0".as_ptr()) as *mut u8))) as u16)); len = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_9: bool = true;
        '__kf_loop_9: loop {
            if __kf_first_9 { __kf_first_9 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_9; }
            {
                j = (0 as i32);
                let mut __kf_first_10: bool = true;
                '__kf_loop_10: loop {
                    if __kf_first_10 { __kf_first_10 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((2 as i32)))) { break '__kf_loop_10; }
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" %15llu\0".as_ptr()) as *const u8), (((*(((((txrx_samples).wrapping_offset((i) as isize))) as *mut wlan_dp_stc_txrx_samples)).wrapping_offset((j) as isize))).tx).pkt_iat_min)) as u16)); len = __nv; __nv };
                }
            }
        }
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %s\0".as_ptr()) as *const u8), buf);
    len = (0 as u16);
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b"%20s\0".as_ptr()) as *const u8), ((b"UL pkt_iat_max: \0".as_ptr()) as *mut u8))) as u16)); len = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_11: bool = true;
        '__kf_loop_11: loop {
            if __kf_first_11 { __kf_first_11 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_11; }
            {
                j = (0 as i32);
                let mut __kf_first_12: bool = true;
                '__kf_loop_12: loop {
                    if __kf_first_12 { __kf_first_12 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((2 as i32)))) { break '__kf_loop_12; }
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" %15llu\0".as_ptr()) as *const u8), (((*(((((txrx_samples).wrapping_offset((i) as isize))) as *mut wlan_dp_stc_txrx_samples)).wrapping_offset((j) as isize))).tx).pkt_iat_max)) as u16)); len = __nv; __nv };
                }
            }
        }
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %s\0".as_ptr()) as *const u8), buf);
    len = (0 as u16);
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b"%20s\0".as_ptr()) as *const u8), ((b"UL pkt_iat_sum: \0".as_ptr()) as *mut u8))) as u16)); len = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_13: bool = true;
        '__kf_loop_13: loop {
            if __kf_first_13 { __kf_first_13 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_13; }
            {
                j = (0 as i32);
                let mut __kf_first_14: bool = true;
                '__kf_loop_14: loop {
                    if __kf_first_14 { __kf_first_14 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((2 as i32)))) { break '__kf_loop_14; }
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" %15llu\0".as_ptr()) as *const u8), (((*(((((txrx_samples).wrapping_offset((i) as isize))) as *mut wlan_dp_stc_txrx_samples)).wrapping_offset((j) as isize))).tx).pkt_iat_sum)) as u16)); len = __nv; __nv };
                }
            }
        }
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %s\0".as_ptr()) as *const u8), buf);
    len = (0 as u16);
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b"%20s\0".as_ptr()) as *const u8), ((b"DL bytes: \0".as_ptr()) as *mut u8))) as u16)); len = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_15: bool = true;
        '__kf_loop_15: loop {
            if __kf_first_15 { __kf_first_15 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_15; }
            {
                j = (0 as i32);
                let mut __kf_first_16: bool = true;
                '__kf_loop_16: loop {
                    if __kf_first_16 { __kf_first_16 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((2 as i32)))) { break '__kf_loop_16; }
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" %15llu\0".as_ptr()) as *const u8), (((*(((((txrx_samples).wrapping_offset((i) as isize))) as *mut wlan_dp_stc_txrx_samples)).wrapping_offset((j) as isize))).rx).bytes)) as u16)); len = __nv; __nv };
                }
            }
        }
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %s\0".as_ptr()) as *const u8), buf);
    len = (0 as u16);
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b"%20s\0".as_ptr()) as *const u8), ((b"DL pkts: \0".as_ptr()) as *mut u8))) as u16)); len = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_17: bool = true;
        '__kf_loop_17: loop {
            if __kf_first_17 { __kf_first_17 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_17; }
            {
                j = (0 as i32);
                let mut __kf_first_18: bool = true;
                '__kf_loop_18: loop {
                    if __kf_first_18 { __kf_first_18 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((2 as i32)))) { break '__kf_loop_18; }
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" %15u\0".as_ptr()) as *const u8), (((*(((((txrx_samples).wrapping_offset((i) as isize))) as *mut wlan_dp_stc_txrx_samples)).wrapping_offset((j) as isize))).rx).pkts)) as u16)); len = __nv; __nv };
                }
            }
        }
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %s\0".as_ptr()) as *const u8), buf);
    len = (0 as u16);
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b"%20s\0".as_ptr()) as *const u8), ((b"DL pkt_size_min: \0".as_ptr()) as *mut u8))) as u16)); len = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_19: bool = true;
        '__kf_loop_19: loop {
            if __kf_first_19 { __kf_first_19 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_19; }
            {
                j = (0 as i32);
                let mut __kf_first_20: bool = true;
                '__kf_loop_20: loop {
                    if __kf_first_20 { __kf_first_20 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((2 as i32)))) { break '__kf_loop_20; }
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" %15u\0".as_ptr()) as *const u8), (((*(((((txrx_samples).wrapping_offset((i) as isize))) as *mut wlan_dp_stc_txrx_samples)).wrapping_offset((j) as isize))).rx).pkt_size_min)) as u16)); len = __nv; __nv };
                }
            }
        }
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %s\0".as_ptr()) as *const u8), buf);
    len = (0 as u16);
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b"%20s\0".as_ptr()) as *const u8), ((b"DL pkt_size_max: \0".as_ptr()) as *mut u8))) as u16)); len = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_21: bool = true;
        '__kf_loop_21: loop {
            if __kf_first_21 { __kf_first_21 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_21; }
            {
                j = (0 as i32);
                let mut __kf_first_22: bool = true;
                '__kf_loop_22: loop {
                    if __kf_first_22 { __kf_first_22 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((2 as i32)))) { break '__kf_loop_22; }
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" %15u\0".as_ptr()) as *const u8), (((*(((((txrx_samples).wrapping_offset((i) as isize))) as *mut wlan_dp_stc_txrx_samples)).wrapping_offset((j) as isize))).rx).pkt_size_max)) as u16)); len = __nv; __nv };
                }
            }
        }
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %s\0".as_ptr()) as *const u8), buf);
    len = (0 as u16);
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b"%20s\0".as_ptr()) as *const u8), ((b"DL pkt_iat_min: \0".as_ptr()) as *mut u8))) as u16)); len = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_23: bool = true;
        '__kf_loop_23: loop {
            if __kf_first_23 { __kf_first_23 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_23; }
            {
                j = (0 as i32);
                let mut __kf_first_24: bool = true;
                '__kf_loop_24: loop {
                    if __kf_first_24 { __kf_first_24 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((2 as i32)))) { break '__kf_loop_24; }
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" %15llu\0".as_ptr()) as *const u8), (((*(((((txrx_samples).wrapping_offset((i) as isize))) as *mut wlan_dp_stc_txrx_samples)).wrapping_offset((j) as isize))).rx).pkt_iat_min)) as u16)); len = __nv; __nv };
                }
            }
        }
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %s\0".as_ptr()) as *const u8), buf);
    len = (0 as u16);
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b"%20s\0".as_ptr()) as *const u8), ((b"DL pkt_iat_max: \0".as_ptr()) as *mut u8))) as u16)); len = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_25: bool = true;
        '__kf_loop_25: loop {
            if __kf_first_25 { __kf_first_25 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_25; }
            {
                j = (0 as i32);
                let mut __kf_first_26: bool = true;
                '__kf_loop_26: loop {
                    if __kf_first_26 { __kf_first_26 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((2 as i32)))) { break '__kf_loop_26; }
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" %15llu\0".as_ptr()) as *const u8), (((*(((((txrx_samples).wrapping_offset((i) as isize))) as *mut wlan_dp_stc_txrx_samples)).wrapping_offset((j) as isize))).rx).pkt_iat_max)) as u16)); len = __nv; __nv };
                }
            }
        }
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %s\0".as_ptr()) as *const u8), buf);
    len = (0 as u16);
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b"%20s\0".as_ptr()) as *const u8), ((b"DL pkt_iat_sum: \0".as_ptr()) as *mut u8))) as u16)); len = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_27: bool = true;
        '__kf_loop_27: loop {
            if __kf_first_27 { __kf_first_27 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_27; }
            {
                j = (0 as i32);
                let mut __kf_first_28: bool = true;
                '__kf_loop_28: loop {
                    if __kf_first_28 { __kf_first_28 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((2 as i32)))) { break '__kf_loop_28; }
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((((len) as i32)) as isize), ((((((buf_len) as i32)).wrapping_sub(((len) as i32)))) as u64), ((b" %15llu\0".as_ptr()) as *const u8), (((*(((((txrx_samples).wrapping_offset((i) as isize))) as *mut wlan_dp_stc_txrx_samples)).wrapping_offset((j) as isize))).rx).pkt_iat_sum)) as u16)); len = __nv; __nv };
                }
            }
        }
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %s\0".as_ptr()) as *const u8), buf);
    __qdf_mem_free(((buf) as *mut core::ffi::c_void));
}

// source line 433
unsafe extern "C" fn os_if_dp_print_flow_burst_stats(mut flow_samples: *mut wlan_dp_stc_flow_samples) {
    let mut burst_sample: *mut wlan_dp_stc_burst_samples = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_burst_samples);
    let mut txrx_samples: *mut wlan_dp_stc_txrx_samples = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_txrx_samples);
    burst_sample = (((&raw mut (*(flow_samples)).burst_sample)) as *mut wlan_dp_stc_burst_samples);
    txrx_samples = (((&raw mut (*(burst_sample)).txrx_samples)) as *mut wlan_dp_stc_txrx_samples);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: Burst TxRx Stats:\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %20s %15s %15s\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((b"UL\0".as_ptr()) as *mut u8), ((b"DL\0".as_ptr()) as *mut u8));
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %20s %15llu\t\t\t%15llu\0".as_ptr()) as *const u8), ((b"bytes: \0".as_ptr()) as *mut u8), ((*(txrx_samples)).tx).bytes, ((*(txrx_samples)).rx).bytes);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %20s %15u\t\t\t%15u\0".as_ptr()) as *const u8), ((b"pkts: \0".as_ptr()) as *mut u8), ((*(txrx_samples)).tx).pkts, ((*(txrx_samples)).rx).pkts);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %20s %15u\t\t\t%15u\0".as_ptr()) as *const u8), ((b"pkt_size_min: \0".as_ptr()) as *mut u8), ((*(txrx_samples)).tx).pkt_size_min, ((*(txrx_samples)).rx).pkt_size_min);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %20s %15u\t\t\t%15u\0".as_ptr()) as *const u8), ((b"pkt_size_max: \0".as_ptr()) as *mut u8), ((*(txrx_samples)).tx).pkt_size_max, ((*(txrx_samples)).rx).pkt_size_max);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %20s %15llu\t\t\t%15llu\0".as_ptr()) as *const u8), ((b"pkt_iat_min: \0".as_ptr()) as *mut u8), ((*(txrx_samples)).tx).pkt_iat_min, ((*(txrx_samples)).rx).pkt_iat_min);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %20s %15llu\t\t\t%15llu\0".as_ptr()) as *const u8), ((b"pkt_iat_max: \0".as_ptr()) as *mut u8), ((*(txrx_samples)).tx).pkt_iat_max, ((*(txrx_samples)).rx).pkt_iat_max);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %20s %15llu\t\t\t%15llu\0".as_ptr()) as *const u8), ((b"pkt_iat_sum: \0".as_ptr()) as *mut u8), ((*(txrx_samples)).tx).pkt_iat_sum, ((*(txrx_samples)).rx).pkt_iat_sum);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: Burst Stats: \0".as_ptr()) as *const u8));
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %20s %15s %15s\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((b"UL\0".as_ptr()) as *mut u8), ((b"DL\0".as_ptr()) as *mut u8));
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %20s %15llu\t\t\t%15llu\0".as_ptr()) as *const u8), ((b"burst_duration_min: \0".as_ptr()) as *mut u8), ((*(burst_sample)).tx).burst_duration_min, ((*(burst_sample)).rx).burst_duration_min);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %20s %15llu\t\t\t%15llu\0".as_ptr()) as *const u8), ((b"burst_duration_max: \0".as_ptr()) as *mut u8), ((*(burst_sample)).tx).burst_duration_max, ((*(burst_sample)).rx).burst_duration_max);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %20s %15llu\t\t\t%15llu\0".as_ptr()) as *const u8), ((b"burst_duration_sum: \0".as_ptr()) as *mut u8), ((*(burst_sample)).tx).burst_duration_sum, ((*(burst_sample)).rx).burst_duration_sum);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %20s %15u\t\t\t15%d\0".as_ptr()) as *const u8), ((b"burst_size_min: \0".as_ptr()) as *mut u8), ((*(burst_sample)).tx).burst_size_min, ((*(burst_sample)).rx).burst_size_min);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %20s %15u\t\t\t%15u\0".as_ptr()) as *const u8), ((b"burst_size_max: \0".as_ptr()) as *mut u8), ((*(burst_sample)).tx).burst_size_max, ((*(burst_sample)).rx).burst_size_max);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %20s %15llu\t\t\t%15llu\0".as_ptr()) as *const u8), ((b"burst_size_sum: \0".as_ptr()) as *mut u8), ((*(burst_sample)).tx).burst_size_sum, ((*(burst_sample)).rx).burst_size_sum);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"STC: %20s %15u\t\t\t%15u\0".as_ptr()) as *const u8), ((b"burst_count: \0".as_ptr()) as *mut u8), ((*(burst_sample)).tx).burst_count, ((*(burst_sample)).rx).burst_count);
}

// source line 504
#[inline(always)]
unsafe extern "C" fn os_if_dp_fill_flow_tuple(mut flow_sample_event: *mut sk_buff, mut flow_tuple: *mut flow_info) -> i32 {
    let mut nla_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut len: i32 = 0 as i32;
    let mut attr_id: u32 = 0 as u32;
    let mut ipv6_addr: in6_addr = core::mem::zeroed::<in6_addr>();
    '__lbl_fail: {
        len = (0 as i32);
        if !(flow_sample_event).is_null() {
            attr_id = (((1 as i32)) as u32);
            nla_attr = nla_nest_start(flow_sample_event, ((attr_id) as i32));
            if (!(!(nla_attr).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: Flow tuple nest start failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_flow_tuple\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((0 as i32))); len = __nv; __nv };
        }
        if is_flow_tuple_ipv4(flow_tuple) {
            if ((!(flow_sample_event).is_null()) && ((nla_put_u32(flow_sample_event, (1 as i32), ((*(flow_tuple)).src_ip).ipv4_addr)) != 0)) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ipv4 src_addr nla put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_flow_tuple\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            } else {
                { let __old = len; let __nv = __old.wrapping_add(nla_total_size((((4u64)) as i32))); len = __nv; __nv };
            }
            if ((!(flow_sample_event).is_null()) && ((nla_put_u32(flow_sample_event, (2 as i32), ((*(flow_tuple)).dst_ip).ipv4_addr)) != 0)) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ipv4 dst_addr nla put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_flow_tuple\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            } else {
                { let __old = len; let __nv = __old.wrapping_add(nla_total_size((((4u64)) as i32))); len = __nv; __nv };
            }
        } else {
            if is_flow_tuple_ipv6(flow_tuple) {
                qdf_mem_copy((((((&raw mut ((ipv6_addr).in6_u).u6_addr32)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut ((*(flow_tuple)).src_ip).ipv6_addr)) as *mut u32)) as *const core::ffi::c_void), (((16u64)) as u32));
                attr_id = (((1 as i32)) as u32);
                if ((!(flow_sample_event).is_null()) && ((nla_put_in6_addr(flow_sample_event, ((attr_id) as i32), (((((&raw mut (ipv6_addr))) as *mut in6_addr)) as *const in6_addr))) != 0)) {
                    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ipv6 src_addr nla put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_flow_tuple\0".as_ptr()) as *const u8));
                    break '__lbl_fail;
                } else {
                    { let __old = len; let __nv = __old.wrapping_add(nla_total_size((((16 as u64)) as i32))); len = __nv; __nv };
                }
                qdf_mem_copy((((((&raw mut ((ipv6_addr).in6_u).u6_addr32)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut ((*(flow_tuple)).dst_ip).ipv6_addr)) as *mut u32)) as *const core::ffi::c_void), (((16u64)) as u32));
                attr_id = (((4 as i32)) as u32);
                if ((!(flow_sample_event).is_null()) && ((nla_put_in6_addr(flow_sample_event, ((attr_id) as i32), (((((&raw mut (ipv6_addr))) as *mut in6_addr)) as *const in6_addr))) != 0)) {
                    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ipv6 dst_addr nla put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_flow_tuple\0".as_ptr()) as *const u8));
                    break '__lbl_fail;
                } else {
                    { let __old = len; let __nv = __old.wrapping_add(nla_total_size((((16 as u64)) as i32))); len = __nv; __nv };
                }
            }
        }
        if ((!(flow_sample_event).is_null()) && ((nla_put_u16(flow_sample_event, (5 as i32), (*(flow_tuple)).src_port)) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: src_port nla put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_flow_tuple\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((((2u64)) as i32))); len = __nv; __nv };
        }
        if ((!(flow_sample_event).is_null()) && ((nla_put_u16(flow_sample_event, (6 as i32), (*(flow_tuple)).dst_port)) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dst_port nla put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_flow_tuple\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((((2u64)) as i32))); len = __nv; __nv };
        }
        if ((!(flow_sample_event).is_null()) && ((nla_put_u8(flow_sample_event, (7 as i32), (*(flow_tuple)).proto)) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ip proto nla put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_flow_tuple\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((((1u64)) as i32))); len = __nv; __nv };
        }
        {
            if ((!(flow_sample_event).is_null()) && (!(nla_attr).is_null())) {
                nla_nest_end(flow_sample_event, nla_attr);
            }
        }
        return len;
    } // label: fail
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 606
#[inline(always)]
unsafe extern "C" fn os_if_dp_fill_txrx_stats(mut flow_sample_event: *mut sk_buff, mut txrx_stats: *mut wlan_dp_stc_txrx_stats) -> i32 {
    let mut len: i32 = 0 as i32;
    let mut attr_id: u32 = 0 as u32;
    '__lbl_fail: {
        len = (0 as i32);
        attr_id = (((1 as i32)) as u32);
        if ((!(flow_sample_event).is_null()) && ((wlan_cfg80211_nla_put_u64(flow_sample_event, ((attr_id) as i32), (*(txrx_stats)).bytes)) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: bytes put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_txrx_stats\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((((8u64)) as i32))); len = __nv; __nv };
        }
        attr_id = (((2 as i32)) as u32);
        if ((!(flow_sample_event).is_null()) && ((nla_put_u32(flow_sample_event, ((attr_id) as i32), (*(txrx_stats)).pkts)) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: pkts put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_txrx_stats\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((((4u64)) as i32))); len = __nv; __nv };
        }
        attr_id = (((3 as i32)) as u32);
        if ((!(flow_sample_event).is_null()) && ((nla_put_u32(flow_sample_event, ((attr_id) as i32), (*(txrx_stats)).pkt_size_min)) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: pkt_size_min put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_txrx_stats\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((((4u64)) as i32))); len = __nv; __nv };
        }
        attr_id = (((4 as i32)) as u32);
        if ((!(flow_sample_event).is_null()) && ((nla_put_u32(flow_sample_event, ((attr_id) as i32), (*(txrx_stats)).pkt_size_max)) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: pkt_size_max put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_txrx_stats\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((((4u64)) as i32))); len = __nv; __nv };
        }
        attr_id = (((5 as i32)) as u32);
        if ((!(flow_sample_event).is_null()) && ((wlan_cfg80211_nla_put_u64(flow_sample_event, ((attr_id) as i32), { let __a: u64 = (*(txrx_stats)).pkt_iat_min; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: pkt_iat_min put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_txrx_stats\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((((8u64)) as i32))); len = __nv; __nv };
        }
        attr_id = (((6 as i32)) as u32);
        if ((!(flow_sample_event).is_null()) && ((wlan_cfg80211_nla_put_u64(flow_sample_event, ((attr_id) as i32), { let __a: u64 = (*(txrx_stats)).pkt_iat_max; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: pkt_iat_max put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_txrx_stats\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((((8u64)) as i32))); len = __nv; __nv };
        }
        attr_id = (((7 as i32)) as u32);
        if ((!(flow_sample_event).is_null()) && ((wlan_cfg80211_nla_put_u64(flow_sample_event, ((attr_id) as i32), { let __a: u64 = (*(txrx_stats)).pkt_iat_sum; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: pkt_iat_sum put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_txrx_stats\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((((8u64)) as i32))); len = __nv; __nv };
        }
        return len;
    } // label: fail
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 686
#[inline(always)]
unsafe extern "C" fn os_if_dp_fill_txrx_one_win_samples(mut flow_sample_event: *mut sk_buff, mut win_sample: *mut wlan_dp_stc_txrx_samples) -> i32 {
    let mut stats_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut ret: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut attr_id: u32 = 0 as u32;
    '__lbl_fail: {
        len = (0 as i32);
        attr_id = (((1 as i32)) as u32);
        if ((!(flow_sample_event).is_null()) && ((nla_put_u32(flow_sample_event, ((attr_id) as i32), (*(win_sample)).win_size)) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: window size put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_txrx_one_win_samples\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((((4u64)) as i32))); len = __nv; __nv };
        }
        attr_id = (((2 as i32)) as u32);
        if !(flow_sample_event).is_null() {
            stats_attr = nla_nest_start(flow_sample_event, ((attr_id) as i32));
            if (!(!(stats_attr).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: UL txrx stats start put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_txrx_one_win_samples\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((0 as i32))); len = __nv; __nv };
        }
        ret = os_if_dp_fill_txrx_stats(flow_sample_event, (((&raw mut (*(win_sample)).tx)) as *mut wlan_dp_stc_txrx_stats));
        if ((ret) < ((0 as i32))) {
            break '__lbl_fail;
        }
        { let __old = len; let __nv = __old.wrapping_add(ret); len = __nv; __nv };
        {
            if ((!(flow_sample_event).is_null()) && (!(stats_attr).is_null())) {
                nla_nest_end(flow_sample_event, stats_attr);
            }
        }
        if !(flow_sample_event).is_null() {
            attr_id = (((3 as i32)) as u32);
            stats_attr = nla_nest_start(flow_sample_event, ((attr_id) as i32));
            if (!(!(stats_attr).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: DL txrx stats start put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_txrx_one_win_samples\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((0 as i32))); len = __nv; __nv };
        }
        ret = os_if_dp_fill_txrx_stats(flow_sample_event, (((&raw mut (*(win_sample)).rx)) as *mut wlan_dp_stc_txrx_stats));
        if ((ret) < ((0 as i32))) {
            break '__lbl_fail;
        }
        { let __old = len; let __nv = __old.wrapping_add(ret); len = __nv; __nv };
        {
            if ((!(flow_sample_event).is_null()) && (!(stats_attr).is_null())) {
                nla_nest_end(flow_sample_event, stats_attr);
            }
        }
        return len;
    } // label: fail
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 743
#[inline(always)]
unsafe extern "C" fn os_if_dp_fill_txrx_win_samples(mut flow_sample_event: *mut sk_buff, mut txrx_win_samples: *mut wlan_dp_stc_txrx_samples) -> u32 {
    let mut win_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut ret: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    '__lbl_fail: {
        len = (0 as i32);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
                if !(flow_sample_event).is_null() {
                    win_attr = nla_nest_start(flow_sample_event, ((i) as i32));
                    if (!(!(win_attr).is_null())) {
                        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: win array[%d] start put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_txrx_win_samples\0".as_ptr()) as *const u8), i);
                        break '__lbl_fail;
                    }
                } else {
                    { let __old = len; let __nv = __old.wrapping_add(nla_total_size((0 as i32))); len = __nv; __nv };
                }
                ret = os_if_dp_fill_txrx_one_win_samples(flow_sample_event, ((((txrx_win_samples).wrapping_offset((i) as isize))) as *mut wlan_dp_stc_txrx_samples));
                if ((ret) < ((0 as i32))) {
                    break '__lbl_fail;
                }
                { let __old = len; let __nv = __old.wrapping_add(ret); len = __nv; __nv };
                {
                    if ((!(flow_sample_event).is_null()) && (!(win_attr).is_null())) {
                        nla_nest_end(flow_sample_event, win_attr);
                    }
                }
            }
        }
        return ((len) as u32);
    } // label: fail
    return ((((22 as i32)).wrapping_neg()) as u32);
    0 as u32
}

// source line 776
#[inline(always)]
unsafe extern "C" fn os_if_dp_fill_txrx_samples(mut flow_sample_event: *mut sk_buff, mut txrx_samples: *mut [wlan_dp_stc_txrx_samples; 2]) -> i32 {
    let mut nla_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut txrx_samples_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut win_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut attr_id: u32 = 0 as u32;
    '__lbl_fail: {
        len = (0 as i32);
        if !(flow_sample_event).is_null() {
            attr_id = (((3 as i32)) as u32);
            nla_attr = nla_nest_start(flow_sample_event, ((attr_id) as i32));
            if (!(!(nla_attr).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: txrx samples start put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_txrx_samples\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((0 as i32))); len = __nv; __nv };
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
                if !(flow_sample_event).is_null() {
                    txrx_samples_attr = nla_nest_start(flow_sample_event, i);
                    if (!(!(txrx_samples_attr).is_null())) {
                        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: txrx samples array start put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_txrx_samples\0".as_ptr()) as *const u8));
                        break '__lbl_fail;
                    }
                } else {
                    { let __old = len; let __nv = __old.wrapping_add(nla_total_size((0 as i32))); len = __nv; __nv };
                }
                if !(flow_sample_event).is_null() {
                    attr_id = (((1 as i32)) as u32);
                    win_attr = nla_nest_start(flow_sample_event, ((attr_id) as i32));
                    if (!(!(win_attr).is_null())) {
                        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: txrx samples start put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_txrx_samples\0".as_ptr()) as *const u8));
                        break '__lbl_fail;
                    }
                } else {
                    { let __old = len; let __nv = __old.wrapping_add(nla_total_size((0 as i32))); len = __nv; __nv };
                }
                ret = ((os_if_dp_fill_txrx_win_samples(flow_sample_event, ((((txrx_samples).wrapping_offset((i) as isize))) as *mut wlan_dp_stc_txrx_samples))) as i32);
                if ((ret) < ((0 as i32))) {
                    break '__lbl_fail;
                }
                { let __old = len; let __nv = __old.wrapping_add(ret); len = __nv; __nv };
                {
                    if ((!(flow_sample_event).is_null()) && (!(win_attr).is_null())) {
                        nla_nest_end(flow_sample_event, win_attr);
                    }
                }
                {
                    if ((!(flow_sample_event).is_null()) && (!(txrx_samples_attr).is_null())) {
                        nla_nest_end(flow_sample_event, txrx_samples_attr);
                    }
                }
            }
        }
        {
            if ((!(flow_sample_event).is_null()) && (!(nla_attr).is_null())) {
                nla_nest_end(flow_sample_event, nla_attr);
            }
        }
        return len;
    } // label: fail
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 836
#[inline(always)]
unsafe extern "C" fn os_if_dp_fill_burst_stats(mut flow_sample_event: *mut sk_buff, mut burst_stats: *mut wlan_dp_stc_burst_stats) -> i32 {
    let mut len: i32 = 0 as i32;
    let mut attr_id: u32 = 0 as u32;
    '__lbl_fail: {
        len = (0 as i32);
        if ((!(flow_sample_event).is_null()) && ((nla_put_u32(flow_sample_event, (1 as i32), (({ let __a: u64 = (*(burst_stats)).burst_duration_min; let __b: u64 = (((1000000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32))) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: burst_duration_min put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_burst_stats\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((((4u64)) as i32))); len = __nv; __nv };
        }
        if ((!(flow_sample_event).is_null()) && ((nla_put_u32(flow_sample_event, (2 as i32), (({ let __a: u64 = (*(burst_stats)).burst_duration_max; let __b: u64 = (((1000000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32))) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: burst_duration_max put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_burst_stats\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((((4u64)) as i32))); len = __nv; __nv };
        }
        attr_id = (((3 as i32)) as u32);
        if ((!(flow_sample_event).is_null()) && ((wlan_cfg80211_nla_put_u64(flow_sample_event, ((attr_id) as i32), { let __a: u64 = (*(burst_stats)).burst_duration_sum; let __b: u64 = (((1000000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: burst_duration_sum put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_burst_stats\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((((8u64)) as i32))); len = __nv; __nv };
        }
        attr_id = (((4 as i32)) as u32);
        if ((!(flow_sample_event).is_null()) && ((wlan_cfg80211_nla_put_u64(flow_sample_event, ((attr_id) as i32), (((*(burst_stats)).burst_size_min) as u64))) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: burst_size_min put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_burst_stats\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((((8u64)) as i32))); len = __nv; __nv };
        }
        attr_id = (((5 as i32)) as u32);
        if ((!(flow_sample_event).is_null()) && ((wlan_cfg80211_nla_put_u64(flow_sample_event, ((attr_id) as i32), (((*(burst_stats)).burst_size_max) as u64))) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: burst_size_max put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_burst_stats\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((((8u64)) as i32))); len = __nv; __nv };
        }
        attr_id = (((6 as i32)) as u32);
        if ((!(flow_sample_event).is_null()) && ((wlan_cfg80211_nla_put_u64(flow_sample_event, ((attr_id) as i32), (*(burst_stats)).burst_size_sum)) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: burst_size_sum put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_burst_stats\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((((8u64)) as i32))); len = __nv; __nv };
        }
        if ((!(flow_sample_event).is_null()) && ((nla_put_u32(flow_sample_event, (7 as i32), (*(burst_stats)).burst_count)) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: burst_count put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_burst_stats\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((((4u64)) as i32))); len = __nv; __nv };
        }
        return len;
    } // label: fail
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 919
#[inline(always)]
unsafe extern "C" fn os_if_dp_fill_burst_samples(mut flow_sample_event: *mut sk_buff, mut flow_samples: *mut wlan_dp_stc_flow_samples) -> u32 {
    let mut burst_sample: *mut wlan_dp_stc_burst_samples = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_burst_samples);
    let mut txrx_samples: *mut wlan_dp_stc_txrx_samples = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_stc_txrx_samples);
    let mut burst_samples_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut nla_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut len: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut attr_id: u32 = 0 as u32;
    '__lbl_fail: {
        len = (0 as i32);
        burst_sample = (((&raw mut (*(flow_samples)).burst_sample)) as *mut wlan_dp_stc_burst_samples);
        txrx_samples = (((&raw mut (*(burst_sample)).txrx_samples)) as *mut wlan_dp_stc_txrx_samples);
        if !(flow_sample_event).is_null() {
            attr_id = (((4 as i32)) as u32);
            burst_samples_attr = nla_nest_start(flow_sample_event, ((attr_id) as i32));
            if (!(!(burst_samples_attr).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: burst_samples start put fail\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_burst_samples\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((0 as i32))); len = __nv; __nv };
        }
        if !(flow_sample_event).is_null() {
            attr_id = (((1 as i32)) as u32);
            nla_attr = nla_nest_start(flow_sample_event, ((attr_id) as i32));
            if (!(!(nla_attr).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: burst_samples:txrx start put fail\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_burst_samples\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((0 as i32))); len = __nv; __nv };
        }
        ret = os_if_dp_fill_txrx_one_win_samples(flow_sample_event, txrx_samples);
        if ((ret) < ((0 as i32))) {
            break '__lbl_fail;
        }
        { let __old = len; let __nv = __old.wrapping_add(ret); len = __nv; __nv };
        {
            if ((!(flow_sample_event).is_null()) && (!(nla_attr).is_null())) {
                nla_nest_end(flow_sample_event, nla_attr);
            }
        }
        if !(flow_sample_event).is_null() {
            attr_id = (((2 as i32)) as u32);
            nla_attr = nla_nest_start(flow_sample_event, ((attr_id) as i32));
            if (!(!(nla_attr).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: burst_samples:ul start put fail\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_burst_samples\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((0 as i32))); len = __nv; __nv };
        }
        ret = os_if_dp_fill_burst_stats(flow_sample_event, (((&raw mut (*(burst_sample)).tx)) as *mut wlan_dp_stc_burst_stats));
        if ((ret) < ((0 as i32))) {
            break '__lbl_fail;
        }
        { let __old = len; let __nv = __old.wrapping_add(ret); len = __nv; __nv };
        {
            if ((!(flow_sample_event).is_null()) && (!(nla_attr).is_null())) {
                nla_nest_end(flow_sample_event, nla_attr);
            }
        }
        if !(flow_sample_event).is_null() {
            attr_id = (((3 as i32)) as u32);
            nla_attr = nla_nest_start(flow_sample_event, ((attr_id) as i32));
            if (!(!(nla_attr).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: burst_samples:dl start put fail\0".as_ptr()) as *const u8), ((b"os_if_dp_fill_burst_samples\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
        } else {
            { let __old = len; let __nv = __old.wrapping_add(nla_total_size((0 as i32))); len = __nv; __nv };
        }
        ret = os_if_dp_fill_burst_stats(flow_sample_event, (((&raw mut (*(burst_sample)).rx)) as *mut wlan_dp_stc_burst_stats));
        if ((ret) < ((0 as i32))) {
            break '__lbl_fail;
        }
        { let __old = len; let __nv = __old.wrapping_add(ret); len = __nv; __nv };
        {
            if ((!(flow_sample_event).is_null()) && (!(nla_attr).is_null())) {
                nla_nest_end(flow_sample_event, nla_attr);
            }
        }
        {
            if ((!(flow_sample_event).is_null()) && (!(burst_samples_attr).is_null())) {
                nla_nest_end(flow_sample_event, burst_samples_attr);
            }
        }
        return ((len) as u32);
    } // label: fail
    return ((((22 as i32)).wrapping_neg()) as u32);
    0 as u32
}

// source line 1007
#[inline(always)]
unsafe extern "C" fn os_if_dp_flow_stats_update_or_get_len(mut flow_sample_event: *mut sk_buff, mut flow_samples: *mut wlan_dp_stc_flow_samples, mut flags: u32) -> i32 {
    let mut len: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__lbl_fail: {
        len = (((16 as u64)) as i32);
        ret = os_if_dp_fill_flow_tuple(flow_sample_event, (((&raw mut (*(flow_samples)).flow_tuple)) as *mut flow_info));
        if ((ret) < ((0 as i32))) {
            break '__lbl_fail;
        }
        { let __old = len; let __nv = __old.wrapping_add(ret); len = __nv; __nv };
        if (((((flags) as u64)) & ((4 as u64)))) != 0 {
            if ((!(flow_sample_event).is_null()) && ((nla_put_u8(flow_sample_event, (2 as i32), (0 as u8))) != 0)) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: traffic type put failed\0".as_ptr()) as *const u8), ((b"os_if_dp_flow_stats_update_or_get_len\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            } else {
                { let __old = len; let __nv = __old.wrapping_add(nla_total_size((((1u64)) as i32))); len = __nv; __nv };
            }
        }
        if (((((flags) as u64)) & ((1 as u64)))) != 0 {
            ret = os_if_dp_fill_txrx_samples(flow_sample_event, (((&raw mut (*(flow_samples)).txrx_samples)) as *mut [wlan_dp_stc_txrx_samples; 2]));
            if ((ret) < ((0 as i32))) {
                break '__lbl_fail;
            }
            { let __old = len; let __nv = __old.wrapping_add(ret); len = __nv; __nv };
        }
        if (((((flags) as u64)) & ((2 as u64)))) != 0 {
            ret = ((os_if_dp_fill_burst_samples(flow_sample_event, flow_samples)) as i32);
            if ((ret) < ((0 as i32))) {
                break '__lbl_fail;
            }
            { let __old = len; let __nv = __old.wrapping_add(ret); len = __nv; __nv };
        }
        return len;
    } // label: fail
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 1055
unsafe extern "C" fn os_if_dp_send_flow_stats(mut psoc: *mut wlan_objmgr_psoc, mut flow_samples: *mut wlan_dp_stc_flow_samples, mut index: u32, mut flags: u32) -> i32 {
    let mut flow_sample_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut os_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut event_len: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    '__lbl_flow_sample_nla_fail: {
        pdev = wlan_objmgr_get_pdev_by_id(psoc, (0 as u8), (((97 as i32)) as u32));
        if (!(!(pdev).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        os_priv = wlan_pdev_get_ospriv(pdev);
        if (!(!(os_priv).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV OS private structure is NULL\0".as_ptr()) as *const u8), ((b"os_if_dp_send_flow_stats\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        event_len = ((os_if_dp_flow_stats_update_or_get_len((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff), flow_samples, flags)) as u32);
        if ((event_len) < ((0 as u32))) {
            return ((22 as i32)).wrapping_neg();
        }
        flow_sample_event = cfg80211_vendor_event_alloc((*(os_priv)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev), ((event_len) as i32), ((index) as i32), (3264 as u32));
        if (!(!(flow_sample_event).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: vendor event alloc failed for flow sample\0".as_ptr()) as *const u8), ((b"os_if_dp_send_flow_stats\0".as_ptr()) as *const u8));
            wlan_objmgr_pdev_release_ref(pdev, (((97 as i32)) as u32));
            return ((22 as i32)).wrapping_neg();
        }
        ret = os_if_dp_flow_stats_update_or_get_len(flow_sample_event, flow_samples, flags);
        if ((ret) < ((0 as i32))) {
            break '__lbl_flow_sample_nla_fail;
        }
        cfg80211_vendor_event(flow_sample_event, (3264 as u32));
        wlan_objmgr_pdev_release_ref(pdev, (((97 as i32)) as u32));
        return ret;
    } // label: flow_sample_nla_fail
    wlan_objmgr_pdev_release_ref(pdev, (((97 as i32)) as u32));
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STC: flow sample nla_put api failed\0".as_ptr()) as *const u8), ((b"os_if_dp_send_flow_stats\0".as_ptr()) as *const u8));
    kfree_skb(flow_sample_event);
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 1107
unsafe extern "C" fn os_if_dp_print_flow_stats(mut flow_samples: *mut wlan_dp_stc_flow_samples, mut flags: u32) {
    os_if_dp_print_tuple((((&raw mut (*(flow_samples)).flow_tuple)) as *mut flow_info));
    if (((((flags) as u64)) & ((1 as u64)))) != 0 {
        os_if_dp_print_flow_txrx_stats(flow_samples);
    }
    if (((((flags) as u64)) & ((2 as u64)))) != 0 {
        os_if_dp_print_flow_burst_stats(flow_samples);
    }
}

// source line 1120
unsafe extern "C" fn os_if_dp_send_flow_stats_event(mut psoc: *mut wlan_objmgr_psoc, mut flow_samples: *mut wlan_dp_stc_flow_samples, mut flags: u32) -> i32 {
    let mut index: u32 = (((70 as i32)) as u32);
    if (((((flags) as u64)) & ((8 as u64)))) != 0 {
        os_if_dp_print_flow_stats(flow_samples, flags);
    }
    return os_if_dp_send_flow_stats(psoc, flow_samples, index, flags);
}

// source line 1133
unsafe extern "C" fn os_if_dp_send_flow_report_event(mut psoc: *mut wlan_objmgr_psoc, mut flow_samples: *mut wlan_dp_stc_flow_samples, mut flags: u32) -> i32 {
    let mut index: u32 = (((71 as i32)) as u32);
    { let __old = flags; let __nv = (__old | ((((4 as u64)) as u32))); flags = __nv; __nv };
    if (((((flags) as u64)) & ((8 as u64)))) != 0 {
        os_if_dp_print_flow_stats(flow_samples, flags);
    }
    return os_if_dp_send_flow_stats(psoc, flow_samples, index, flags);
}

// source line 1146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_dp_register_stc_callbacks(mut cb_obj: *mut wlan_dp_psoc_callbacks) {
    (*(cb_obj)).send_flow_stats_event = Some(os_if_dp_send_flow_stats_event);
    (*(cb_obj)).send_flow_report_event = Some(os_if_dp_send_flow_report_event);
}

