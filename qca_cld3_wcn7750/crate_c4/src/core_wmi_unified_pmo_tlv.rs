// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_pmo_tlv
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_pmo_tlv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 120
unsafe extern "C" fn send_add_wow_wakeup_event_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut vdev_id: u32, mut bitmap: *mut u32, mut enable: bool) -> u32 {
    let mut cmd: *mut WMI_WOW_ADD_DEL_EVT_CMD_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_WOW_ADD_DEL_EVT_CMD_fixed_param);
    let mut len: u16 = 0 as u16;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut ret: i32 = 0 as i32;
    len = (((28u64)) as u16);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_add_wow_wakeup_event_cmd_tlv\0".as_ptr()) as *const u8), (((131 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut WMI_WOW_ADD_DEL_EVT_CMD_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (8978456 as u32);
    (*(cmd)).vdev_id = vdev_id;
    (*(cmd)).is_add = ((enable) as u32);
    qdf_mem_copy((((((((((&raw mut (*(cmd)).event_bitmaps)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), ((bitmap) as *const core::ffi::c_void), (((16 as u64)) as u32));
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Wakeup pattern 0x%x%x%x%x %s in fw\0".as_ptr()) as *const u8), (*((((&raw mut (*(cmd)).event_bitmaps)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(cmd)).event_bitmaps)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(cmd)).event_bitmaps)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(cmd)).event_bitmaps)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (if (((enable) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
    wmi_mtrace((((77827 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    ret = ((wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((77827 as i32)) as u32), ((b"send_add_wow_wakeup_event_cmd_tlv\0".as_ptr()) as *const u8), (((151 as i32)) as u32))) as i32);
    if (ret) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to config wow wakeup event\0".as_ptr()) as *const u8), ((b"send_add_wow_wakeup_event_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 176
unsafe extern "C" fn send_wow_patterns_to_fw_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut ptrn_id: u8, mut ptrn: *const u8, mut ptrn_len: u8, mut ptrn_offset: u8, mut mask: *const u8, mut mask_len: u8, mut user: bool, mut default_patterns: u8) -> u32 {
    let mut cmd: *mut WMI_WOW_ADD_PATTERN_CMD_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_WOW_ADD_PATTERN_CMD_fixed_param);
    let mut bitmap_pattern: *mut bitmap_pattern_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bitmap_pattern_s);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    len = (((360 as u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_wow_patterns_to_fw_cmd_tlv\0".as_ptr()) as *const u8), (((202 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut WMI_WOW_ADD_PATTERN_CMD_fixed_param);
    buf_ptr = ((cmd) as *mut u8);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (11730956 as u32);
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    (*(cmd)).pattern_id = ((ptrn_id) as u32);
    (*(cmd)).pattern_type = (0 as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((16u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179964 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    bitmap_pattern = ((buf_ptr) as *mut bitmap_pattern_s);
    (*((((&raw mut (*(bitmap_pattern)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (11796792 as u32);
    qdf_mem_copy((((((((((&raw mut (*(bitmap_pattern)).patternbuf)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), ((ptrn) as *const core::ffi::c_void), ((ptrn_len) as u32));
    qdf_mem_copy((((((((((&raw mut (*(bitmap_pattern)).bitmaskbuf)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), ((mask) as *const core::ffi::c_void), ((mask_len) as u32));
    (*(bitmap_pattern)).pattern_offset = ((ptrn_offset) as u32);
    (*(bitmap_pattern)).pattern_len = ((ptrn_len) as u32);
    if (((*(bitmap_pattern)).pattern_len) > ((((146 as i32)) as u32))) {
        (*(bitmap_pattern)).pattern_len = (((146 as i32)) as u32);
    }
    if (((*(bitmap_pattern)).pattern_len) > ((((146 as i32)) as u32))) {
        (*(bitmap_pattern)).pattern_len = (((146 as i32)) as u32);
    }
    (*(bitmap_pattern)).bitmask_len = (*(bitmap_pattern)).pattern_len;
    (*(bitmap_pattern)).pattern_id = ((ptrn_id) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev: %d, ptrn id: %d, ptrn len: %d, ptrn offset: %d user %d\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(cmd)).pattern_id, (*(bitmap_pattern)).pattern_len, (*(bitmap_pattern)).pattern_offset, ((user) as i32));
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Pattern: \0".as_ptr()) as *const u8));
    qdf_trace_hex_dump((((49 as i32)) as u32), (((8 as i32)) as u32), (((((((((&raw mut (*(bitmap_pattern)).patternbuf)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), (((*(bitmap_pattern)).pattern_len) as i32));
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Mask: \0".as_ptr()) as *const u8));
    qdf_trace_hex_dump((((49 as i32)) as u32), (((8 as i32)) as u32), (((((((((&raw mut (*(bitmap_pattern)).bitmaskbuf)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), (((*(bitmap_pattern)).pattern_len) as i32));
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((316u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1048576 as i32)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1048580 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32))) = (0 as u32);
    wmi_mtrace((((77825 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    ret = ((wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((77825 as i32)) as u32), ((b"send_wow_patterns_to_fw_cmd_tlv\0".as_ptr()) as *const u8), (((282 as i32)) as u32))) as i32);
    if (ret) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send wow ptrn to fw\0".as_ptr()) as *const u8), ((b"send_wow_patterns_to_fw_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 303
unsafe extern "C" fn fill_arp_offload_params_tlv(mut wmi_handle: *mut wmi_unified, mut offload_req: *mut pmo_arp_offload_params, mut buf_ptr: *mut *mut u8) {
    let mut i: i32 = 0 as i32;
    let mut arp_tuple: *mut WMI_ARP_OFFLOAD_TUPLE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_ARP_OFFLOAD_TUPLE);
    let mut enable_or_disable: bool = ((*(offload_req)).enable) != 0;
    (*((((*(buf_ptr))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179696 as u64)) as u32);
    { let __lp = (buf_ptr) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset(((4 as u64)) as isize); *__lp = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            arp_tuple = (((*(buf_ptr))) as *mut WMI_ARP_OFFLOAD_TUPLE);
            (*((((&raw mut (*(arp_tuple)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (8126484 as u32);
            if (((((((enable_or_disable) as i32)) & ((1 as i32)))) != 0) && (((i) == ((0 as i32))))) {
                (*(arp_tuple)).flags = (((1 as i32)) as u32);
                qdf_mem_copy((((((&raw mut (*(arp_tuple)).target_ipaddr)) as *mut [u8; 4])) as *mut core::ffi::c_void), (((((&raw mut (*(offload_req)).host_ipv4_addr)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                __qdf_trace_noop((((49 as i32)) as u32), ((b"ARPOffload IP4 address: %pI4\0".as_ptr()) as *const u8), (((&raw mut (*(offload_req)).host_ipv4_addr)) as *mut u8));
            }
            { let __lp = (buf_ptr) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset(((24u64)) as isize); *__lp = __nv; __nv };
        }
    }
}

// source line 346
unsafe extern "C" fn fill_ns_offload_params_tlv(mut wmi_handle: *mut wmi_unified, mut ns_req: *mut pmo_ns_offload_params, mut buf_ptr: *mut *mut u8) {
    let mut i: i32 = 0 as i32;
    let mut ns_tuple: *mut WMI_NS_OFFLOAD_TUPLE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_NS_OFFLOAD_TUPLE);
    (*((((*(buf_ptr))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179808 as u64)) as u32);
    { let __lp = (buf_ptr) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset(((4 as u64)) as isize); *__lp = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            ns_tuple = (((*(buf_ptr))) as *mut WMI_NS_OFFLOAD_TUPLE);
            (*((((&raw mut (*(ns_tuple)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((8192076 as u64)) as u32);
            if ((((((*(ns_req)).enable) as i32)) & ((1 as i32)))) != 0 {
                { let __lp = ((&raw mut (*(ns_tuple)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
                if ((*((((&raw mut (*(ns_req)).target_ipv6_addr_valid)) as *mut u8)).wrapping_offset((i) as isize))) != 0 {
                    qdf_mem_copy((((((((((&raw mut (*(ns_tuple)).target_ipaddr)) as *mut _WMI_IPV6_ADDR)).wrapping_offset(((0 as i32)) as isize))) as *mut _WMI_IPV6_ADDR)) as *mut core::ffi::c_void), (((((((((&raw mut (*(ns_req)).target_ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut [u8; 16])) as *const core::ffi::c_void), (((16u64)) as u32));
                }
                qdf_mem_copy((((((&raw mut (*(ns_tuple)).solicitation_ipaddr)) as *mut _WMI_IPV6_ADDR)) as *mut core::ffi::c_void), (((((((((&raw mut (*(ns_req)).self_ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut [u8; 16])) as *const core::ffi::c_void), (((16u64)) as u32));
                if ((*((((&raw mut (*(ns_req)).target_ipv6_addr_ac_type)) as *mut u8)).wrapping_offset((i) as isize))) != 0 {
                    { let __lp = ((&raw mut (*(ns_tuple)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
                }
                __qdf_trace_noop((((49 as i32)) as u32), ((b"Index %d NS solicitedIp %pI6, targetIp %pI6\0".as_ptr()) as *const u8), i, (((((((&raw mut (*(ns_req)).self_ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut [u8; 16]), (((((((&raw mut (*(ns_req)).target_ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut [u8; 16]));
                {
                    (*((((&raw mut (*(ns_tuple)).target_mac)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut ((*(ns_req)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut ((*(ns_req)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut ((*(ns_req)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut ((*(ns_req)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
                    (*((((&raw mut (*(ns_tuple)).target_mac)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut ((*(ns_req)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut ((*(ns_req)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
                }
                if ((((((*(ns_tuple)).target_mac).mac_addr31to0) != ((0 as u32)))) || (((((*(ns_tuple)).target_mac).mac_addr47to32) != ((0 as u32))))) {
                    { let __lp = ((&raw mut (*(ns_tuple)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
                }
            }
            { let __lp = (buf_ptr) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset(((80u64)) as isize); *__lp = __nv; __nv };
        }
    }
}

// source line 410
unsafe extern "C" fn fill_nsoffload_ext_tlv(mut wmi_handle: *mut wmi_unified, mut ns_req: *mut pmo_ns_offload_params, mut buf_ptr: *mut *mut u8) {
    let mut i: i32 = 0 as i32;
    let mut ns_tuple: *mut WMI_NS_OFFLOAD_TUPLE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_NS_OFFLOAD_TUPLE);
    let mut count: u32 = 0 as u32;
    let mut num_ns_ext_tuples: u32 = 0 as u32;
    count = (*(ns_req)).num_ns_offload_count;
    num_ns_ext_tuples = (((*(ns_req)).num_ns_offload_count).wrapping_sub((((2 as i32)) as u32)));
    (*((((*(buf_ptr))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1179648 as i32)) as u64)) | (((((((num_ns_ext_tuples) as u64)).wrapping_mul((80u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    { let __lp = (buf_ptr) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset(((4 as u64)) as isize); *__lp = __nv; __nv };
    {
        i = (2 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (count))) { break '__kf_loop_1; }
            ns_tuple = (((*(buf_ptr))) as *mut WMI_NS_OFFLOAD_TUPLE);
            (*((((&raw mut (*(ns_tuple)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((8192076 as u64)) as u32);
            if ((((((*(ns_req)).enable) as i32)) & ((1 as i32)))) != 0 {
                { let __lp = ((&raw mut (*(ns_tuple)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
                if ((*((((&raw mut (*(ns_req)).target_ipv6_addr_valid)) as *mut u8)).wrapping_offset((i) as isize))) != 0 {
                    qdf_mem_copy((((((((((&raw mut (*(ns_tuple)).target_ipaddr)) as *mut _WMI_IPV6_ADDR)).wrapping_offset(((0 as i32)) as isize))) as *mut _WMI_IPV6_ADDR)) as *mut core::ffi::c_void), (((((((((&raw mut (*(ns_req)).target_ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut [u8; 16])) as *const core::ffi::c_void), (((16u64)) as u32));
                }
                qdf_mem_copy((((((&raw mut (*(ns_tuple)).solicitation_ipaddr)) as *mut _WMI_IPV6_ADDR)) as *mut core::ffi::c_void), (((((((((&raw mut (*(ns_req)).self_ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut [u8; 16])) as *const core::ffi::c_void), (((16u64)) as u32));
                if ((*((((&raw mut (*(ns_req)).target_ipv6_addr_ac_type)) as *mut u8)).wrapping_offset((i) as isize))) != 0 {
                    { let __lp = ((&raw mut (*(ns_tuple)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
                }
                __qdf_trace_noop((((49 as i32)) as u32), ((b"Index %d NS solicitedIp %pI6, targetIp %pI6\0".as_ptr()) as *const u8), i, (((((((&raw mut (*(ns_req)).self_ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut [u8; 16]), (((((((&raw mut (*(ns_req)).target_ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut [u8; 16]));
                {
                    (*((((&raw mut (*(ns_tuple)).target_mac)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut ((*(ns_req)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut ((*(ns_req)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut ((*(ns_req)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut ((*(ns_req)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
                    (*((((&raw mut (*(ns_tuple)).target_mac)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut ((*(ns_req)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut ((*(ns_req)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
                }
                if ((((((*(ns_tuple)).target_mac).mac_addr31to0) != ((0 as u32)))) || (((((*(ns_tuple)).target_mac).mac_addr47to32) != ((0 as u32))))) {
                    { let __lp = ((&raw mut (*(ns_tuple)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
                }
            }
            { let __lp = (buf_ptr) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset(((80u64)) as isize); *__lp = __nv; __nv };
        }
    }
}

// source line 491
unsafe extern "C" fn send_enable_arp_ns_offload_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut arp_offload_req: *mut pmo_arp_offload_params, mut ns_offload_req: *mut pmo_ns_offload_params, mut vdev_id: u8) -> u32 {
    let mut res: i32 = 0 as i32;
    let mut cmd: *mut WMI_SET_ARP_NS_OFFLOAD_CMD_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_SET_ARP_NS_OFFLOAD_CMD_fixed_param);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: i32 = 0 as i32;
    let mut count: u32 = (0 as u32);
    let mut num_ns_ext_tuples: u32 = (0 as u32);
    count = (*(ns_offload_req)).num_ns_offload_count;
    len = (((232 as u64)) as i32);
    if ((count) > ((((2 as i32)) as u32))) {
        num_ns_ext_tuples = ((count).wrapping_sub((((2 as i32)) as u32)));
        { let __old = len; let __nv = __old.wrapping_add((((((4 as u64)).wrapping_add(((((num_ns_ext_tuples) as u64)).wrapping_mul((80u64)))))) as i32)); len = __nv; __nv };
    }
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_enable_arp_ns_offload_cmd_tlv\0".as_ptr()) as *const u8), (((530 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut WMI_SET_ARP_NS_OFFLOAD_CMD_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (8060940 as u32);
    (*(cmd)).flags = (0 as u32);
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    (*(cmd)).num_ns_ext_tuples = num_ns_ext_tuples;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"ARP NS Offload vdev_id: %d\0".as_ptr()) as *const u8), (*(cmd)).vdev_id);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((16u64)) as isize); buf_ptr = __nv; __nv };
    fill_ns_offload_params_tlv(wmi_handle, ns_offload_req, (((&raw mut (buf_ptr))) as *mut *mut u8));
    fill_arp_offload_params_tlv(wmi_handle, arp_offload_req, (((&raw mut (buf_ptr))) as *mut *mut u8));
    if (num_ns_ext_tuples) != 0 {
        fill_nsoffload_ext_tlv(wmi_handle, ns_offload_req, (((&raw mut (buf_ptr))) as *mut *mut u8));
    }
    wmi_mtrace((((94209 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    res = ((wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((94209 as i32)) as u32), ((b"send_enable_arp_ns_offload_cmd_tlv\0".as_ptr()) as *const u8), (((555 as i32)) as u32))) as i32);
    if (res) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to enable ARP NDP/NSffload\0".as_ptr()) as *const u8), ((b"send_enable_arp_ns_offload_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 574
unsafe extern "C" fn send_add_clear_mcbc_filter_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut multicast_addr: qdf_mac_addr, mut clearList: bool) -> u32 {
    let mut cmd: *mut WMI_SET_MCASTBCAST_FILTER_CMD_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_SET_MCASTBCAST_FILTER_CMD_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut err: i32 = 0 as i32;
    buf = wmi_buf_alloc_fl(wmi_handle, (((24u64)) as u32), ((b"send_add_clear_mcbc_filter_cmd_tlv\0".as_ptr()) as *const u8), (((583 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut WMI_SET_MCASTBCAST_FILTER_CMD_fixed_param);
    qdf_mem_zero(((cmd) as *mut core::ffi::c_void), (((24u64)) as u32));
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (13959188 as u32);
    (*(cmd)).action = (((if (((clearList) as i32)) != 0 { (2 as i32) } else { (1 as i32) })) as u32);
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    {
        (*((((&raw mut (*(cmd)).mcastbdcastaddr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut (multicast_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut (multicast_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (multicast_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (multicast_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).mcastbdcastaddr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut (multicast_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (multicast_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Action:%d; vdev_id:%d; clearList:%d; MCBC MAC Addr: %pM\0".as_ptr()) as *const u8), (*(cmd)).action, ((vdev_id) as i32), ((clearList) as i32), (((&raw mut (multicast_addr).bytes)) as *mut u8));
    wmi_mtrace((((118793 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    err = ((wmi_unified_cmd_send_fl(wmi_handle, buf, (((24u64)) as u32), (((118793 as i32)) as u32), ((b"send_add_clear_mcbc_filter_cmd_tlv\0".as_ptr()) as *const u8), (((607 as i32)) as u32))) as i32);
    if (err) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send set_param cmd\0".as_ptr()) as *const u8), ((b"send_add_clear_mcbc_filter_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 626
unsafe extern "C" fn send_multiple_add_clear_mcbc_filter_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut filter_param: *mut pmo_mcast_filter_params) -> u32 {
    let mut cmd: *mut WMI_SET_MULTIPLE_MCAST_FILTER_CMD_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_SET_MULTIPLE_MCAST_FILTER_CMD_fixed_param);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut err: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut mac_addr_src_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut mac_addr_dst_ptr: *mut _wmi_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _wmi_mac_addr);
    let mut len: u32 = 0 as u32;
    '__lbl_send_cmd: {
        mac_addr_src_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        len = (((((20 as u64)).wrapping_add((((8u64)).wrapping_mul((((*(filter_param)).multicast_addr_cnt) as u64)))))) as u32);
        buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_multiple_add_clear_mcbc_filter_cmd_tlv\0".as_ptr()) as *const u8), (((642 as i32)) as u32));
        if (!(!(buf).is_null())) {
            return (((2 as i32)) as u32);
        }
        buf_ptr = qdf_nbuf_data(buf);
        cmd = ((qdf_nbuf_data(buf)) as *mut WMI_SET_MULTIPLE_MCAST_FILTER_CMD_fixed_param);
        qdf_mem_zero(((cmd) as *mut core::ffi::c_void), (((16u64)) as u32));
        (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (36110348 as u32);
        (*(cmd)).operation = (((if (((((*(filter_param)).action) as i32)) == ((0 as i32))) { (3 as i32) } else { (4 as i32) })) as u32);
        (*(cmd)).vdev_id = ((vdev_id) as u32);
        (*(cmd)).num_mcastaddrs = (*(filter_param)).multicast_addr_cnt;
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((16u64)) as isize); buf_ptr = __nv; __nv };
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1245184 as i32)) as u64)) | ((((((8u64)).wrapping_mul((((*(filter_param)).multicast_addr_cnt) as u64)))) & ((((65535 as i32)) as u64)))))) as u32);
        if (((*(filter_param)).multicast_addr_cnt) == ((0 as u32))) {
            break '__lbl_send_cmd;
        }
        mac_addr_src_ptr = (((((&raw mut (*(filter_param)).multicast_addr)) as *mut [qdf_mac_addr; 240])) as *mut u8);
        mac_addr_dst_ptr = (((buf_ptr).wrapping_offset(((4 as u64)) as isize)) as *mut _wmi_mac_addr);
        __qdf_trace_noop((((49 as i32)) as u32), ((b"multicast addr cnt: %u\0".as_ptr()) as *const u8), (*(filter_param)).multicast_addr_cnt);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(filter_param)).multicast_addr_cnt))) { break '__kf_loop_1; }
                {
                    (*(mac_addr_dst_ptr)).mac_addr31to0 = (((((((((*(mac_addr_src_ptr).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*(mac_addr_src_ptr).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*(mac_addr_src_ptr).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*(mac_addr_src_ptr).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
                    (*(mac_addr_dst_ptr)).mac_addr47to32 = (((((((*(mac_addr_src_ptr).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*(mac_addr_src_ptr).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
                }
                __qdf_trace_noop((((49 as i32)) as u32), ((b"mac addr[%d]: %pM\0".as_ptr()) as *const u8), i, (((&raw mut ((*((((&raw mut (*(filter_param)).multicast_addr)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))).bytes)) as *mut u8));
                { let __old = mac_addr_src_ptr; let __nv = __old.wrapping_offset(((6 as i32)) as isize); mac_addr_src_ptr = __nv; __nv };
                { let __old = mac_addr_dst_ptr; let __nv = (__old).wrapping_offset(1); mac_addr_dst_ptr = __nv; __old };
            }
        }
    } // label: send_cmd
    wmi_mtrace((((118805 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    err = ((wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((118805 as i32)) as u32), ((b"send_multiple_add_clear_mcbc_filter_cmd_tlv\0".as_ptr()) as *const u8), (((688 as i32)) as u32))) as i32);
    if (err) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send set_param cmd\0".as_ptr()) as *const u8), ((b"send_multiple_add_clear_mcbc_filter_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
    0 as u32
}

// source line 698
unsafe extern "C" fn send_conf_hw_filter_cmd_tlv(mut wmi: *mut wmi_unified, mut req: *mut pmo_hw_filter_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut cmd: *mut wmi_hw_data_filter_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_hw_data_filter_cmd_fixed_param);
    let mut wmi_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    if (!(!(req).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: req is null\0".as_ptr()) as *const u8), ((b"send_conf_hw_filter_cmd_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_buf = wmi_buf_alloc_fl(wmi, (((16u64)) as u32), ((b"send_conf_hw_filter_cmd_tlv\0".as_ptr()) as *const u8), (((710 as i32)) as u32));
    if (!(!(wmi_buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(wmi_buf)) as *mut wmi_hw_data_filter_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (40632332 as u32);
    (*(cmd)).vdev_id = (((*(req)).vdev_id) as u32);
    (*(cmd)).enable = (((*(req)).enable) as u32);
    if (!(((*(cmd)).enable) != 0)) {
        (*(cmd)).hw_filter_bitmap = (!((0 as u32)));
    } else {
        (*(cmd)).hw_filter_bitmap = (*(req)).mode_bitmap;
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Send %s hw filter mode: 0x%X for vdev id %d\0".as_ptr()) as *const u8), (if ((((*(req)).enable) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }), (*(req)).mode_bitmap, (((*(req)).vdev_id) as i32));
    wmi_mtrace((((241665 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi, wmi_buf, (((16u64)) as u32), (((241665 as i32)) as u32), ((b"send_conf_hw_filter_cmd_tlv\0".as_ptr()) as *const u8), (((733 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to configure hw filter\0".as_ptr()) as *const u8), ((b"send_conf_hw_filter_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(wmi_buf);
    }
    return status;
}

// source line 743
unsafe extern "C" fn fill_fils_tlv_params(mut cmd: *mut WMI_GTK_OFFLOAD_CMD_fixed_param, mut vdev_id: u8, mut params: *mut pmo_gtk_req) {
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ext_param: *mut wmi_gtk_offload_fils_tlv_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_gtk_offload_fils_tlv_param);
    buf_ptr = (((cmd) as *mut u8)).wrapping_offset(((52u64)) as isize);
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179752 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    ext_param = ((buf_ptr) as *mut wmi_gtk_offload_fils_tlv_param);
    (*((((&raw mut (*(ext_param)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (44105828 as u32);
    (*(ext_param)).vdev_id = ((vdev_id) as u32);
    (*(ext_param)).flags = (*(cmd)).flags;
    (*(ext_param)).kek_len = (*(params)).kek_len;
    qdf_mem_copy((((((&raw mut (*(ext_param)).KEK)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(params)).kek)) as *mut u8)) as *const core::ffi::c_void), (*(params)).kek_len);
    qdf_mem_copy((((((&raw mut (*(ext_param)).KCK)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(params)).kck)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (*(ext_param)).replay_counter)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(params)).replay_counter)) as *mut u64)) as *const core::ffi::c_void), (((8 as i32)) as u32));
}

// source line 779
unsafe extern "C" fn send_igmp_offload_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut pmo_igmp_req: *mut pmo_igmp_offload_req) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ipv4_list: *mut WMI_IPV4_ADDR = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_IPV4_ADDR);
    let mut cmd: *mut wmi_igmp_offload_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_igmp_offload_fixed_param);
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        i = (0 as i32);
        status = (0 as u32);
        len = (((((20 as u64)).wrapping_add((((((*(pmo_igmp_req)).num_grp_ip_address) as u64)).wrapping_mul((4u64)))))) as i32);
        buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_igmp_offload_cmd_tlv\0".as_ptr()) as *const u8), (((793 as i32)) as u32));
        if (!(!(buf).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_out;
        }
        buf_ptr = qdf_nbuf_data(buf);
        cmd = ((qdf_nbuf_data(buf)) as *mut wmi_igmp_offload_fixed_param);
        (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (63832076 as u32);
        (*(cmd)).vdev_id = (*(pmo_igmp_req)).vdev_id;
        (*(cmd)).enable = (((*(pmo_igmp_req)).enable) as u32);
        (*(cmd)).version_support_bitmask = (*(pmo_igmp_req)).version_support;
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((16u64)) as isize); buf_ptr = __nv; __nv };
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1245184 as i32)) as u64)) | ((((((4u64)).wrapping_mul((((*(pmo_igmp_req)).num_grp_ip_address) as u64)))) & ((((65535 as i32)) as u64)))))) as u32);
        ipv4_list = (((buf_ptr).wrapping_offset(((4 as u64)) as isize)) as *mut WMI_IPV4_ADDR);
        '__kf_loop_1: while ((((i) as u32)) < ((*(pmo_igmp_req)).num_grp_ip_address)) {
            qdf_mem_copy((((((&raw mut ((*((ipv4_list).wrapping_offset((i) as isize)))).address)) as *mut u8)) as *mut core::ffi::c_void), (((((((((((&raw mut (*(pmo_igmp_req)).grp_ip_address)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((4 as i32)) as u32));
            __qdf_trace_noop((((49 as i32)) as u32), ((b"piv4[%d]:%x\0".as_ptr()) as *const u8), i, (*((((ipv4_list).wrapping_offset((i) as isize)) as *mut u32))));
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        }
        __qdf_trace_noop((((49 as i32)) as u32), ((b"VDEVID:%d, FLAG:x%x version support:%d\0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(cmd)).enable, (*(cmd)).version_support_bitmask);
        wmi_mtrace((((20524 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
        if (wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((20524 as i32)) as u32), ((b"send_igmp_offload_cmd_tlv\0".as_ptr()) as *const u8), (((832 as i32)) as u32))) != 0 {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_VDEV_IGMP_OFFLOAD_CMDID\0".as_ptr()) as *const u8), ((b"send_igmp_offload_cmd_tlv\0".as_ptr()) as *const u8));
            wmi_buf_free(buf);
            status = (((16 as i32)) as u32);
        }
    } // label: out
    return status;
    0 as u32
}

// source line 853
unsafe extern "C" fn send_gtk_offload_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut params: *mut pmo_gtk_req, mut enable_offload: bool, mut gtk_offload_opcode: u32) -> u32 {
    let mut len: i32 = 0 as i32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmd: *mut WMI_GTK_OFFLOAD_CMD_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_GTK_OFFLOAD_CMD_fixed_param);
    let mut status: u32 = 0 as u32;
    let mut __y: u64 = 0 as u64;
    let mut __y__1: u64 = 0 as u64;
    let mut __y__2: u64 = 0 as u64;
    let mut __y__3: u64 = 0 as u64;
    let mut __y__4: u64 = 0 as u64;
    let mut __y__5: u64 = 0 as u64;
    '__lbl_out: {
        status = (0 as u32);
        len = (((52u64)) as i32);
        { let __old = len; let __nv = __old.wrapping_add((((4 as u64)) as i32)); len = __nv; __nv };
        if (*(params)).is_fils_connection {
            { let __old = len; let __nv = __old.wrapping_add((((104u64)) as i32)); len = __nv; __nv };
        }
        if (((((*(params)).kck_len) as i32)) > ((16 as i32))) {
            { let __old = len; let __nv = __old.wrapping_add((((((((((4 as u64)).wrapping_add({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((((*(params)).kek_len) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }))).wrapping_add((4 as u64)))).wrapping_add({ let mut __y__1: u64 = (4u64);
(({ let __a: u64 = (((((*(params)).kck_len) as u64)).wrapping_add(((__y__1).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y__1; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y__1)) }))) as i32)); len = __nv; __nv };
        }
        buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_gtk_offload_cmd_tlv\0".as_ptr()) as *const u8), (((877 as i32)) as u32));
        if (!(!(buf).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_out;
        }
        cmd = ((qdf_nbuf_data(buf)) as *mut WMI_GTK_OFFLOAD_CMD_fixed_param);
        (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (5963824 as u32);
        buf_ptr = qdf_nbuf_data(buf);
        (*(cmd)).vdev_id = ((vdev_id) as u32);
        if ((((enable_offload) as i32)) == ((0 as i32))) {
            (*(cmd)).flags = gtk_offload_opcode;
            qdf_mem_copy((((((&raw mut (*(cmd)).KCK)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(params)).kck)) as *mut u8)) as *const core::ffi::c_void), (((16u64)) as u32));
            qdf_mem_copy((((((&raw mut (*(cmd)).KEK)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(params)).kek)) as *mut u8)) as *const core::ffi::c_void), (((16u64)) as u32));
            qdf_mem_copy((((((&raw mut (*(cmd)).replay_counter)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(params)).replay_counter)) as *mut u64)) as *const core::ffi::c_void), (((8 as i32)) as u32));
        } else {
            (*(cmd)).flags = gtk_offload_opcode;
        }
        buf_ptr = (((cmd) as *mut u8)).wrapping_offset(((52u64)) as isize);
        if (*(params)).is_fils_connection {
            fill_fils_tlv_params(cmd, vdev_id, params);
            { let __old = buf_ptr; let __nv = __old.wrapping_offset(((104u64)) as isize); buf_ptr = __nv; __nv };
        } else {
            (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
            { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
        }
        if (((((*(params)).kck_len) as i32)) > ((16 as i32))) {
            (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1114112 as i32)) as u64)) | ((({ let mut __y__2: u64 = (4u64);
(({ let __a: u64 = (((((*(params)).kek_len) as u64)).wrapping_add(((__y__2).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y__2; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y__2)) }) & ((((65535 as i32)) as u64)))))) as u32);
            { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
            qdf_mem_copy(((buf_ptr) as *mut core::ffi::c_void), (((((&raw mut (*(params)).kek)) as *mut u8)) as *const core::ffi::c_void), (*(params)).kek_len);
            { let __old = buf_ptr; let __nv = __old.wrapping_offset(({ let mut __y__3: u64 = (4u64);
(({ let __a: u64 = (((((*(params)).kek_len) as u64)).wrapping_add(((__y__3).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y__3; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y__3)) }) as isize); buf_ptr = __nv; __nv };
            (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1114112 as i32)) as u64)) | ((({ let mut __y__4: u64 = (4u64);
(({ let __a: u64 = (((((*(params)).kck_len) as u64)).wrapping_add(((__y__4).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y__4; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y__4)) }) & ((((65535 as i32)) as u64)))))) as u32);
            { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
            qdf_mem_copy(((buf_ptr) as *mut core::ffi::c_void), (((((&raw mut (*(params)).kck)) as *mut u8)) as *const core::ffi::c_void), (((*(params)).kck_len) as u32));
            { let __old = buf_ptr; let __nv = __old.wrapping_offset(({ let mut __y__5: u64 = (4u64);
(({ let __a: u64 = (((((*(params)).kck_len) as u64)).wrapping_add(((__y__5).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y__5; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y__5)) }) as isize); buf_ptr = __nv; __nv };
        }
        __qdf_trace_noop((((49 as i32)) as u32), ((b"VDEVID: %d, GTK_FLAGS: x%x kek len %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(cmd)).flags, (*(params)).kek_len);
        wmi_mtrace((((102401 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
        if (wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((102401 as i32)) as u32), ((b"send_gtk_offload_cmd_tlv\0".as_ptr()) as *const u8), (((936 as i32)) as u32))) != 0 {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_GTK_OFFLOAD_CMDID\0".as_ptr()) as *const u8), ((b"send_gtk_offload_cmd_tlv\0".as_ptr()) as *const u8));
            wmi_buf_free(buf);
            status = (((16 as i32)) as u32);
        }
    } // label: out
    return status;
    0 as u32
}

// source line 954
unsafe extern "C" fn send_process_gtk_offload_getinfo_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut offload_req_opcode: u64) -> u32 {
    let mut len: i32 = 0 as i32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmd: *mut WMI_GTK_OFFLOAD_CMD_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_GTK_OFFLOAD_CMD_fixed_param);
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        status = (0 as u32);
        len = (((52u64)) as i32);
        buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_process_gtk_offload_getinfo_cmd_tlv\0".as_ptr()) as *const u8), (((967 as i32)) as u32));
        if (!(!(buf).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_out;
        }
        cmd = ((qdf_nbuf_data(buf)) as *mut WMI_GTK_OFFLOAD_CMD_fixed_param);
        (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (5963824 as u32);
        (*(cmd)).flags = ((offload_req_opcode) as u32);
        (*(cmd)).vdev_id = ((vdev_id) as u32);
        wmi_mtrace((((102401 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
        if (wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((102401 as i32)) as u32), ((b"send_process_gtk_offload_getinfo_cmd_tlv\0".as_ptr()) as *const u8), (((986 as i32)) as u32))) != 0 {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_GTK_OFFLOAD_CMDID for req info\0".as_ptr()) as *const u8), ((b"send_process_gtk_offload_getinfo_cmd_tlv\0".as_ptr()) as *const u8));
            wmi_buf_free(buf);
            status = (((16 as i32)) as u32);
        }
    } // label: out
    return status;
    0 as u32
}

// source line 1009
unsafe extern "C" fn send_enable_enhance_multicast_offload_tlv(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut action: bool) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmd: *mut wmi_config_enhanced_mcast_filter_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_config_enhanced_mcast_filter_cmd_fixed_param);
    buf = wmi_buf_alloc_fl(wmi_handle, (((12u64)) as u32), ((b"send_enable_enhance_multicast_offload_tlv\0".as_ptr()) as *const u8), (((1017 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_config_enhanced_mcast_filter_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (34275336 as u32);
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    (*(cmd)).enable = (((if ((((action) as i32)) == ((0 as i32))) { (0 as i32) } else { (1 as i32) })) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"config enhance multicast offload action %d for vdev %d\0".as_ptr()) as *const u8), ((action) as i32), ((vdev_id) as i32));
    wmi_mtrace((((118802 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, (((12u64)) as u32), (((118802 as i32)) as u32), ((b"send_enable_enhance_multicast_offload_tlv\0".as_ptr()) as *const u8), (((1037 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        wmi_buf_free(buf);
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send ENHANCED_MCAST_FILTER_CMDID\0".as_ptr()) as *const u8), ((b"send_enable_enhance_multicast_offload_tlv\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 1055
unsafe extern "C" fn extract_gtk_rsp_event_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut gtk_rsp_param: *mut pmo_gtk_rsp_params, mut len: u32) -> u32 {
    let mut fixed_param: *mut WMI_GTK_OFFLOAD_STATUS_EVENT_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_GTK_OFFLOAD_STATUS_EVENT_fixed_param);
    let mut param_buf: *mut WMI_GTK_OFFLOAD_STATUS_EVENTID_param_tlvs = ((evt_buf) as *mut WMI_GTK_OFFLOAD_STATUS_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: gtk param_buf is NULL\0".as_ptr()) as *const u8), ((b"extract_gtk_rsp_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((((len) as u64)) < ((148u64))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid length for GTK status\0".as_ptr()) as *const u8), ((b"extract_gtk_rsp_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    fixed_param = (*(param_buf)).fixed_param;
    if (((*(fixed_param)).vdev_id) >= ((((6 as i32)) as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev_id %u\0".as_ptr()) as *const u8), ((b"extract_gtk_rsp_event_tlv\0".as_ptr()) as *const u8), (*(fixed_param)).vdev_id);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    (*(gtk_rsp_param)).vdev_id = (((*(fixed_param)).vdev_id) as u8);
    (*(gtk_rsp_param)).status_flag = (0 as u32);
    (*(gtk_rsp_param)).refresh_cnt = (*(fixed_param)).refresh_cnt;
    qdf_mem_copy((((((&raw mut (*(gtk_rsp_param)).replay_counter)) as *mut u64)) as *mut core::ffi::c_void), (((((&raw mut (*(fixed_param)).replay_counter)) as *mut [u8; 8])) as *const core::ffi::c_void), (((8 as i32)) as u32));
    return (0 as u32);
}

// source line 1101
unsafe extern "C" fn send_wow_sta_ra_filter_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut default_pattern: u8, mut rate_limit_interval: u16) -> u32 {
    let mut cmd: *mut WMI_WOW_ADD_PATTERN_CMD_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_WOW_ADD_PATTERN_CMD_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    len = (((44 as u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_wow_sta_ra_filter_cmd_tlv\0".as_ptr()) as *const u8), (((1125 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut WMI_WOW_ADD_PATTERN_CMD_fixed_param);
    buf_ptr = ((cmd) as *mut u8);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (11730956 as u32);
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    { { let __lp = ((&raw mut (*(cmd)).pattern_id)) as *mut u32; let __v: u32 = ((default_pattern) as u32); *__lp = __v; __v }; { let __lp = ((&raw mut (*(cmd)).pattern_type)) as *mut u32; let __v: u32 = (((6 as i32)) as u32); *__lp = __v; __v } };
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((16u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1048576 as i32)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1048580 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32))) = ((rate_limit_interval) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"send RA rate limit [%d] to fw vdev = %d\0".as_ptr()) as *const u8), ((rate_limit_interval) as i32), ((vdev_id) as i32));
    wmi_mtrace((((77825 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    ret = ((wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((77825 as i32)) as u32), ((b"send_wow_sta_ra_filter_cmd_tlv\0".as_ptr()) as *const u8), (((1173 as i32)) as u32))) as i32);
    if (ret) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send RA rate limit to fw\0".as_ptr()) as *const u8), ((b"send_wow_sta_ra_filter_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1183
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_ra_filtering_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_wow_sta_ra_filter_cmd = Some(send_wow_sta_ra_filter_cmd_tlv);
}

// source line 1198
unsafe extern "C" fn send_action_frame_patterns_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut action_params: *mut pmo_action_wakeup_set_params) -> u32 {
    let mut cmd: *mut WMI_WOW_SET_ACTION_WAKE_UP_CMD_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_WOW_SET_ACTION_WAKE_UP_CMD_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut i: i32 = 0 as i32;
    let mut err: i32 = 0 as i32;
    let mut len: u32 = (0 as u32);
    let mut cmd_args: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    len = (((1072 as u64)) as u32);
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_action_frame_patterns_cmd_tlv\0".as_ptr()) as *const u8), (((1210 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut WMI_WOW_SET_ACTION_WAKE_UP_CMD_fixed_param);
    buf_ptr = ((cmd) as *mut u8);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (35192872 as u32);
    (*(cmd)).vdev_id = (*(action_params)).vdev_id;
    (*(cmd)).operation = (*(action_params)).operation;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(cmd)).action_category_map)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(action_params)).action_category_map)) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((44u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1049600 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    cmd_args = ((buf_ptr) as *mut u32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((256 as i32)))) { break '__kf_loop_2; }
            (*(cmd_args).wrapping_offset((i) as isize)) = (*((((&raw mut (*(action_params)).action_per_category)) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    wmi_mtrace((((77841 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    err = ((wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((77841 as i32)) as u32), ((b"send_action_frame_patterns_cmd_tlv\0".as_ptr()) as *const u8), (((1238 as i32)) as u32))) as i32);
    if (err) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send ap_ps_egap cmd\0".as_ptr()) as *const u8), ((b"send_action_frame_patterns_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1256
unsafe extern "C" fn send_lphb_config_hbenable_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut wmi_hb_set_enable_cmd_fixed_param) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut hb_enable_fp: *mut wmi_hb_set_enable_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_hb_set_enable_cmd_fixed_param);
    let mut len: i32 = (((20u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_lphb_config_hbenable_cmd_tlv\0".as_ptr()) as *const u8), (((1265 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    hb_enable_fp = ((buf_ptr) as *mut wmi_hb_set_enable_cmd_fixed_param);
    (*((((&raw mut (*(hb_enable_fp)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (14680080 as u32);
    (*(hb_enable_fp)).vdev_id = (*(params)).session;
    (*(hb_enable_fp)).enable = (*(params)).enable;
    (*(hb_enable_fp)).item = (*(params)).item;
    (*(hb_enable_fp)).session = (*(params)).session;
    wmi_mtrace((((143361 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((143361 as i32)) as u32), ((b"send_lphb_config_hbenable_cmd_tlv\0".as_ptr()) as *const u8), (((1285 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cmd_send WMI_HB_SET_ENABLE returned Error %d\0".as_ptr()) as *const u8), ((b"send_lphb_config_hbenable_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 1302
unsafe extern "C" fn send_lphb_config_tcp_params_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut lphb_conf_req: *mut wmi_hb_set_tcp_params_cmd_fixed_param) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut hb_tcp_params_fp: *mut wmi_hb_set_tcp_params_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_hb_set_tcp_params_cmd_fixed_param);
    let mut len: i32 = (((48u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_lphb_config_tcp_params_cmd_tlv\0".as_ptr()) as *const u8), (((1311 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    hb_tcp_params_fp = ((buf_ptr) as *mut wmi_hb_set_tcp_params_cmd_fixed_param);
    (*((((&raw mut (*(hb_tcp_params_fp)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (14745644 as u32);
    (*(hb_tcp_params_fp)).vdev_id = (*(lphb_conf_req)).vdev_id;
    (*(hb_tcp_params_fp)).srv_ip = (*(lphb_conf_req)).srv_ip;
    (*(hb_tcp_params_fp)).dev_ip = (*(lphb_conf_req)).dev_ip;
    (*(hb_tcp_params_fp)).seq = (*(lphb_conf_req)).seq;
    (*(hb_tcp_params_fp)).src_port = (*(lphb_conf_req)).src_port;
    (*(hb_tcp_params_fp)).dst_port = (*(lphb_conf_req)).dst_port;
    (*(hb_tcp_params_fp)).interval = (*(lphb_conf_req)).interval;
    (*(hb_tcp_params_fp)).timeout = (*(lphb_conf_req)).timeout;
    (*(hb_tcp_params_fp)).session = (*(lphb_conf_req)).session;
    qdf_mem_copy((((((&raw mut (*(hb_tcp_params_fp)).gateway_mac)) as *mut _wmi_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(lphb_conf_req)).gateway_mac)) as *mut _wmi_mac_addr)) as *const core::ffi::c_void), (((8u64)) as u32));
    wmi_mtrace((((143362 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((143362 as i32)) as u32), ((b"send_lphb_config_tcp_params_cmd_tlv\0".as_ptr()) as *const u8), (((1339 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cmd_send WMI_HB_SET_TCP_PARAMS returned Error %d\0".as_ptr()) as *const u8), ((b"send_lphb_config_tcp_params_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 1357
unsafe extern "C" fn send_lphb_config_tcp_pkt_filter_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut g_hb_tcp_filter_fp: *mut wmi_hb_set_tcp_pkt_filter_cmd_fixed_param) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut hb_tcp_filter_fp: *mut wmi_hb_set_tcp_pkt_filter_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_hb_set_tcp_pkt_filter_cmd_fixed_param);
    let mut len: i32 = (((52u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_lphb_config_tcp_pkt_filter_cmd_tlv\0".as_ptr()) as *const u8), (((1366 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    hb_tcp_filter_fp = ((buf_ptr) as *mut wmi_hb_set_tcp_pkt_filter_cmd_fixed_param);
    (*((((&raw mut (*(hb_tcp_filter_fp)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (14811184 as u32);
    (*(hb_tcp_filter_fp)).vdev_id = (*(g_hb_tcp_filter_fp)).vdev_id;
    (*(hb_tcp_filter_fp)).length = (*(g_hb_tcp_filter_fp)).length;
    (*(hb_tcp_filter_fp)).offset = (*(g_hb_tcp_filter_fp)).offset;
    (*(hb_tcp_filter_fp)).session = (*(g_hb_tcp_filter_fp)).session;
    memcpy((((((&raw mut (*(hb_tcp_filter_fp)).filter)) as *mut [u8; 32])) as *mut core::ffi::c_void), (((((((&raw mut (*(g_hb_tcp_filter_fp)).filter)) as *mut [u8; 32])) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((32 as i32)) as u64));
    wmi_mtrace((((143363 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((143363 as i32)) as u32), ((b"send_lphb_config_tcp_pkt_filter_cmd_tlv\0".as_ptr()) as *const u8), (((1390 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cmd_send WMI_HB_SET_TCP_PKT_FILTER returned Error %d\0".as_ptr()) as *const u8), ((b"send_lphb_config_tcp_pkt_filter_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 1407
unsafe extern "C" fn send_lphb_config_udp_params_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut lphb_conf_req: *mut wmi_hb_set_udp_params_cmd_fixed_param) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut hb_udp_params_fp: *mut wmi_hb_set_udp_params_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_hb_set_udp_params_cmd_fixed_param);
    let mut len: i32 = (((44u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_lphb_config_udp_params_cmd_tlv\0".as_ptr()) as *const u8), (((1416 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    hb_udp_params_fp = ((buf_ptr) as *mut wmi_hb_set_udp_params_cmd_fixed_param);
    (*((((&raw mut (*(hb_udp_params_fp)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (14876712 as u32);
    (*(hb_udp_params_fp)).vdev_id = (*(lphb_conf_req)).vdev_id;
    (*(hb_udp_params_fp)).srv_ip = (*(lphb_conf_req)).srv_ip;
    (*(hb_udp_params_fp)).dev_ip = (*(lphb_conf_req)).dev_ip;
    (*(hb_udp_params_fp)).src_port = (*(lphb_conf_req)).src_port;
    (*(hb_udp_params_fp)).dst_port = (*(lphb_conf_req)).dst_port;
    (*(hb_udp_params_fp)).interval = (*(lphb_conf_req)).interval;
    (*(hb_udp_params_fp)).timeout = (*(lphb_conf_req)).timeout;
    (*(hb_udp_params_fp)).session = (*(lphb_conf_req)).session;
    qdf_mem_copy((((((&raw mut (*(hb_udp_params_fp)).gateway_mac)) as *mut _wmi_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(lphb_conf_req)).gateway_mac)) as *mut _wmi_mac_addr)) as *const core::ffi::c_void), (((8u64)) as u32));
    wmi_mtrace((((143364 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((143364 as i32)) as u32), ((b"send_lphb_config_udp_params_cmd_tlv\0".as_ptr()) as *const u8), (((1443 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cmd_send WMI_HB_SET_UDP_PARAMS returned Error %d\0".as_ptr()) as *const u8), ((b"send_lphb_config_udp_params_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 1461
unsafe extern "C" fn send_lphb_config_udp_pkt_filter_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut lphb_conf_req: *mut wmi_hb_set_udp_pkt_filter_cmd_fixed_param) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut hb_udp_filter_fp: *mut wmi_hb_set_udp_pkt_filter_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_hb_set_udp_pkt_filter_cmd_fixed_param);
    let mut len: i32 = (((52u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_lphb_config_udp_pkt_filter_cmd_tlv\0".as_ptr()) as *const u8), (((1470 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    hb_udp_filter_fp = ((buf_ptr) as *mut wmi_hb_set_udp_pkt_filter_cmd_fixed_param);
    (*((((&raw mut (*(hb_udp_filter_fp)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (14942256 as u32);
    (*(hb_udp_filter_fp)).vdev_id = (*(lphb_conf_req)).vdev_id;
    (*(hb_udp_filter_fp)).length = (*(lphb_conf_req)).length;
    (*(hb_udp_filter_fp)).offset = (*(lphb_conf_req)).offset;
    (*(hb_udp_filter_fp)).session = (*(lphb_conf_req)).session;
    memcpy((((((&raw mut (*(hb_udp_filter_fp)).filter)) as *mut [u8; 32])) as *mut core::ffi::c_void), (((((((&raw mut (*(lphb_conf_req)).filter)) as *mut [u8; 32])) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((32 as i32)) as u64));
    wmi_mtrace((((143365 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((143365 as i32)) as u32), ((b"send_lphb_config_udp_pkt_filter_cmd_tlv\0".as_ptr()) as *const u8), (((1494 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cmd_send WMI_HB_SET_UDP_PKT_FILTER returned Error %d\0".as_ptr()) as *const u8), ((b"send_lphb_config_udp_pkt_filter_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 1504
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_lphb_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_lphb_config_hbenable_cmd = Some(send_lphb_config_hbenable_cmd_tlv);
    (*(ops)).send_lphb_config_tcp_params_cmd = Some(send_lphb_config_tcp_params_cmd_tlv);
    (*(ops)).send_lphb_config_tcp_pkt_filter_cmd = Some(send_lphb_config_tcp_pkt_filter_cmd_tlv);
    (*(ops)).send_lphb_config_udp_params_cmd = Some(send_lphb_config_udp_params_cmd_tlv);
    (*(ops)).send_lphb_config_udp_pkt_filter_cmd = Some(send_lphb_config_udp_pkt_filter_cmd_tlv);
}

// source line 1530
unsafe extern "C" fn send_enable_disable_packet_filter_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut enable: bool) -> u32 {
    let mut len: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmd: *mut WMI_PACKET_FILTER_ENABLE_CMD_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PACKET_FILTER_ENABLE_CMD_fixed_param);
    len = (((12u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_enable_disable_packet_filter_cmd_tlv\0".as_ptr()) as *const u8), (((1540 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut WMI_PACKET_FILTER_ENABLE_CMD_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (27525128 as u32);
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    if enable {
        (*(cmd)).enable = (((1 as i32)) as u32);
    } else {
        (*(cmd)).enable = (0 as u32);
    }
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Packet filter enable %d for vdev_id %d\0".as_ptr()) as *const u8), ((b"send_enable_disable_packet_filter_cmd_tlv\0".as_ptr()) as *const u8), (*(cmd)).enable, ((vdev_id) as i32));
    wmi_mtrace((((208898 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    ret = ((wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((208898 as i32)) as u32), ((b"send_enable_disable_packet_filter_cmd_tlv\0".as_ptr()) as *const u8), (((1561 as i32)) as u32))) as i32);
    if (ret) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send packet filter wmi cmd to fw\0".as_ptr()) as *const u8), ((b"send_enable_disable_packet_filter_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
    }
    return ((ret) as u32);
}

// source line 1580
unsafe extern "C" fn send_config_packet_filter_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut rcv_filter_param: *mut pmo_rcv_pkt_fltr_cfg, mut filter_id: u8, mut enable: bool) -> u32 {
    let mut len: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut err: i32 = (0 as i32);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmd: *mut WMI_PACKET_FILTER_CONFIG_CMD_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PACKET_FILTER_CONFIG_CMD_fixed_param);
    len = (((348u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_config_packet_filter_cmd_tlv\0".as_ptr()) as *const u8), (((1591 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut WMI_PACKET_FILTER_CONFIG_CMD_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (27459928 as u32);
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    (*(cmd)).filter_id = ((filter_id) as u32);
    if enable {
        (*(cmd)).filter_action = (((1 as i32)) as u32);
    } else {
        (*(cmd)).filter_action = (0 as u32);
    }
    if enable {
        (*(cmd)).num_params = (if (((((5 as i32)) as u32)) < ((*(rcv_filter_param)).num_params)) { (((5 as i32)) as u32) } else { (*(rcv_filter_param)).num_params });
        (*(cmd)).filter_type = (*(rcv_filter_param)).filter_type;
        (*(cmd)).coalesce_time = (*(rcv_filter_param)).coalesce_time;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cmd)).num_params))) { break '__kf_loop_1; }
                ((*((((&raw mut (*(cmd)).paramsData)) as *mut WMI_PACKET_FILTER_PARAMS_TYPE)).wrapping_offset((i) as isize))).proto_type = ((*((((&raw mut (*(rcv_filter_param)).params_data)) as *mut pmo_rcv_pkt_fltr_field_params)).wrapping_offset((i) as isize))).protocol_layer;
                ((*((((&raw mut (*(cmd)).paramsData)) as *mut WMI_PACKET_FILTER_PARAMS_TYPE)).wrapping_offset((i) as isize))).cmp_type = ((*((((&raw mut (*(rcv_filter_param)).params_data)) as *mut pmo_rcv_pkt_fltr_field_params)).wrapping_offset((i) as isize))).compare_flag;
                ((*((((&raw mut (*(cmd)).paramsData)) as *mut WMI_PACKET_FILTER_PARAMS_TYPE)).wrapping_offset((i) as isize))).data_length = ((((*((((&raw mut (*(rcv_filter_param)).params_data)) as *mut pmo_rcv_pkt_fltr_field_params)).wrapping_offset((i) as isize))).data_length) as u32);
                ((*((((&raw mut (*(cmd)).paramsData)) as *mut WMI_PACKET_FILTER_PARAMS_TYPE)).wrapping_offset((i) as isize))).data_offset = ((((*((((&raw mut (*(rcv_filter_param)).params_data)) as *mut pmo_rcv_pkt_fltr_field_params)).wrapping_offset((i) as isize))).data_offset) as u32);
                memcpy((((((&raw mut ((*((((&raw mut (*(cmd)).paramsData)) as *mut WMI_PACKET_FILTER_PARAMS_TYPE)).wrapping_offset((i) as isize))).compareData)) as *mut [u32; 2])) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(rcv_filter_param)).params_data)) as *mut pmo_rcv_pkt_fltr_field_params)).wrapping_offset((i) as isize))).compare_data)) as *mut u8)) as *const core::ffi::c_void), (8u64));
                memcpy((((((&raw mut ((*((((&raw mut (*(cmd)).paramsData)) as *mut WMI_PACKET_FILTER_PARAMS_TYPE)).wrapping_offset((i) as isize))).dataMask)) as *mut [u32; 2])) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(rcv_filter_param)).params_data)) as *mut pmo_rcv_pkt_fltr_field_params)).wrapping_offset((i) as isize))).data_mask)) as *mut u8)) as *const core::ffi::c_void), (8u64));
            }
        }
    }
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Packet filter action %d filter with id: %d, num_params=%d\0".as_ptr()) as *const u8), ((b"send_config_packet_filter_cmd_tlv\0".as_ptr()) as *const u8), (*(cmd)).filter_action, (*(cmd)).filter_id, (*(cmd)).num_params);
    wmi_mtrace((((208897 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    err = ((wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((208897 as i32)) as u32), ((b"send_config_packet_filter_cmd_tlv\0".as_ptr()) as *const u8), (((1639 as i32)) as u32))) as i32);
    if (err) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send pkt_filter cmd\0".as_ptr()) as *const u8), ((b"send_config_packet_filter_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1649
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_packet_filtering_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_enable_disable_packet_filter_cmd = Some(send_enable_disable_packet_filter_cmd_tlv);
    (*(ops)).send_config_packet_filter_cmd = Some(send_config_packet_filter_cmd_tlv);
}

// source line 1668
unsafe extern "C" fn send_wow_delete_pattern_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut ptrn_id: u8, mut vdev_id: u8) -> u32 {
    let mut cmd: *mut WMI_WOW_DEL_PATTERN_CMD_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_WOW_DEL_PATTERN_CMD_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    len = (((16u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_wow_delete_pattern_cmd_tlv\0".as_ptr()) as *const u8), (((1679 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut WMI_WOW_DEL_PATTERN_CMD_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (8912908 as u32);
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    (*(cmd)).pattern_id = ((ptrn_id) as u32);
    (*(cmd)).pattern_type = (0 as u32);
    wmi_mtrace((((77826 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    ret = ((wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((77826 as i32)) as u32), ((b"send_wow_delete_pattern_cmd_tlv\0".as_ptr()) as *const u8), (((1696 as i32)) as u32))) as i32);
    if (ret) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to delete wow ptrn from fw\0".as_ptr()) as *const u8), ((b"send_wow_delete_pattern_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1718
#[inline(always)]
unsafe extern "C" fn wmi_unified_cmd_send_chk(mut wmi_handle: *mut wmi_unified, mut buf: *mut sk_buff, mut buflen: u32, mut cmd_id: u32) -> u32 {
    return wmi_unified_cmd_send_fl(wmi_handle, buf, buflen, cmd_id, ((b"wmi_unified_cmd_send_chk\0".as_ptr()) as *const u8), (((1723 as i32)) as u32));
}

// source line 1737
unsafe extern "C" fn send_host_wakeup_ind_to_fw_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut tx_pending_ind: bool) -> u32 {
    let mut cmd: *mut wmi_wow_hostwakeup_from_sleep_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_wow_hostwakeup_from_sleep_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut qdf_status: u32 = (0 as u32);
    let mut len: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    len = (((8u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_host_wakeup_ind_to_fw_cmd_tlv\0".as_ptr()) as *const u8), (((1748 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_wow_hostwakeup_from_sleep_cmd_fixed_param);
    if tx_pending_ind {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"TX pending before WoW wake, indicate FW\0".as_ptr()) as *const u8));
        { let __lp = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (7864324 as u32);
    wmi_mtrace((((77829 as i32)) as u32), (((255 as i32)) as u16), (0 as u32));
    ret = ((wmi_unified_cmd_send_chk(wmi_handle, buf, ((len) as u32), (((77829 as i32)) as u32))) as i32);
    if (ret) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send host wakeup indication to fw\0".as_ptr()) as *const u8), ((b"send_host_wakeup_ind_to_fw_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return qdf_status;
}

// source line 1788
unsafe extern "C" fn send_wow_timer_pattern_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut cookie: u32, mut time: u32) -> u32 {
    let mut cmd: *mut WMI_WOW_ADD_PATTERN_CMD_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_WOW_ADD_PATTERN_CMD_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    len = (((48 as u64)) as i32);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_wow_timer_pattern_cmd_tlv\0".as_ptr()) as *const u8), (((1805 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut WMI_WOW_ADD_PATTERN_CMD_fixed_param);
    buf_ptr = ((cmd) as *mut u8);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (11730956 as u32);
    (*(cmd)).vdev_id = ((vdev_id) as u32);
    { { let __lp = ((&raw mut (*(cmd)).pattern_id)) as *mut u32; let __v: u32 = cookie; *__lp = __v; __v }; { let __lp = ((&raw mut (*(cmd)).pattern_type)) as *mut u32; let __v: u32 = (((4 as i32)) as u32); *__lp = __v; __v } };
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((16u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1048580 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32))) = time;
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1048580 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32))) = (0 as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"send wake timer pattern with time[%d] to fw vdev = %d\0".as_ptr()) as *const u8), time, ((vdev_id) as i32));
    wmi_mtrace((((77825 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    ret = ((wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((77825 as i32)) as u32), ((b"send_wow_timer_pattern_cmd_tlv\0".as_ptr()) as *const u8), (((1854 as i32)) as u32))) as i32);
    if (ret) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send wake timer pattern to fw\0".as_ptr()) as *const u8), ((b"send_wow_timer_pattern_cmd_tlv\0".as_ptr()) as *const u8));
        wmi_buf_free(buf);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2072
unsafe extern "C" fn send_icmp_ipv4_config_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut pmo_icmp_req: *mut pmo_icmp_offload) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmd: *mut wmi_icmp_offload_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_icmp_offload_fixed_param);
    let mut len: u16 = (((20u64)) as u16);
    let mut status: u32 = 0 as u32;
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_icmp_ipv4_config_cmd_tlv\0".as_ptr()) as *const u8), (((2080 as i32)) as u32));
    if (!(!(buf).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate wmi buffer\0".as_ptr()) as *const u8), ((b"send_icmp_ipv4_config_cmd_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        status = (((2 as i32)) as u32);
        return status;
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_icmp_offload_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (66977808 as u32);
    (*(cmd)).vdev_id = (((*(pmo_icmp_req)).vdev_id) as u32);
    (*(cmd)).enable = (((*(pmo_icmp_req)).enable) as u32);
    (*(cmd)).valid_bitmask = (0 as u32);
    {
        { let __lp = ((&raw mut (*(cmd)).valid_bitmask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).valid_bitmask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((1 as u32))); *__lp = __nv; __nv };
    }
    qdf_mem_copy((((((&raw mut (*(cmd)).ipv4_addr)) as *mut WMI_IPV4_ADDR)) as *mut core::ffi::c_void), (((((&raw mut (*(pmo_icmp_req)).ipv4_addr)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
    __qdf_trace_noop((((49 as i32)) as u32), ((b"ipv4:%pI4\0".as_ptr()) as *const u8), (((&raw mut (*(cmd)).ipv4_addr)) as *mut WMI_IPV4_ADDR));
    wmi_mtrace((((20527 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((20527 as i32)) as u32), ((b"send_icmp_ipv4_config_cmd_tlv\0".as_ptr()) as *const u8), (((2102 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        wmi_buf_free(buf);
    }
    return status;
}

// source line 2118
unsafe extern "C" fn send_icmp_ipv6_config_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut pmo_icmp_req: *mut pmo_icmp_offload) -> u32 {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u16 = 0 as u16;
    let mut i: i32 = 0 as i32;
    let mut ipv6_list: *mut _WMI_IPV6_ADDR = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _WMI_IPV6_ADDR);
    let mut cmd: *mut wmi_icmp_offload_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_icmp_offload_fixed_param);
    let mut status: u32 = 0 as u32;
    len = (((((24 as u64)).wrapping_add((((((*(pmo_icmp_req)).ipv6_count) as u64)).wrapping_mul((16u64)))))) as u16);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_icmp_ipv6_config_cmd_tlv\0".as_ptr()) as *const u8), (((2132 as i32)) as u32));
    if (!(!(buf).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate wmi buffer\0".as_ptr()) as *const u8), ((b"send_icmp_ipv6_config_cmd_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        status = (((2 as i32)) as u32);
        return status;
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_icmp_offload_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (66977808 as u32);
    (*(cmd)).vdev_id = (((*(pmo_icmp_req)).vdev_id) as u32);
    (*(cmd)).enable = (((*(pmo_icmp_req)).enable) as u32);
    (*(cmd)).valid_bitmask = (0 as u32);
    {
        { let __lp = ((&raw mut (*(cmd)).valid_bitmask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).valid_bitmask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((2 as u32))); *__lp = __nv; __nv };
    }
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((20u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1245184 as i32)) as u64)) | ((((((16u64)).wrapping_mul((((*(pmo_icmp_req)).ipv6_count) as u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    ipv6_list = (((buf_ptr).wrapping_offset(((4 as u64)) as isize)) as *mut _WMI_IPV6_ADDR);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(pmo_icmp_req)).ipv6_count) as i32)))) { break '__kf_loop_1; }
            qdf_mem_copy((((((&raw mut ((*((ipv6_list).wrapping_offset((i) as isize)))).address)) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (*(pmo_icmp_req)).ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut [u8; 16])) as *const core::ffi::c_void), (((16u64)) as u32));
            __qdf_trace_noop((((49 as i32)) as u32), ((b"ipv6_list[%d]:%pI6\0".as_ptr()) as *const u8), i, (ipv6_list).wrapping_offset((i) as isize));
        }
    }
    wmi_mtrace((((20527 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((20527 as i32)) as u32), ((b"send_icmp_ipv6_config_cmd_tlv\0".as_ptr()) as *const u8), (((2165 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        wmi_buf_free(buf);
    }
    return status;
}

// source line 2181
unsafe extern "C" fn send_icmp_offload_config_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut pmo_icmp_req: *mut pmo_icmp_offload) -> u32 {
    let mut status: u32 = 0 as u32;
    match (((*(pmo_icmp_req)).trigger) as i128) {
        4 => '__kf_sw_1: {
            status = send_icmp_ipv4_config_cmd_tlv(wmi_handle, pmo_icmp_req);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            status = send_icmp_ipv6_config_cmd_tlv(wmi_handle, pmo_icmp_req);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
            }
            status = (((16 as i32)) as u32);
        },
    }
    return status;
}

// source line 2204
unsafe extern "C" fn wmi_icmp_offload_config_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_icmp_offload_config_cmd = Some(send_icmp_offload_config_cmd_tlv);
}

// source line 2215
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_pmo_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_add_wow_wakeup_event_cmd = Some(send_add_wow_wakeup_event_cmd_tlv);
    (*(ops)).send_wow_patterns_to_fw_cmd = Some(send_wow_patterns_to_fw_cmd_tlv);
    (*(ops)).send_enable_arp_ns_offload_cmd = Some(send_enable_arp_ns_offload_cmd_tlv);
    (*(ops)).send_add_clear_mcbc_filter_cmd = Some(send_add_clear_mcbc_filter_cmd_tlv);
    (*(ops)).send_multiple_add_clear_mcbc_filter_cmd = Some(send_multiple_add_clear_mcbc_filter_cmd_tlv);
    (*(ops)).send_conf_hw_filter_cmd = Some(send_conf_hw_filter_cmd_tlv);
    (*(ops)).send_gtk_offload_cmd = Some(send_gtk_offload_cmd_tlv);
    (*(ops)).send_igmp_offload_cmd = Some(send_igmp_offload_cmd_tlv);
    (*(ops)).send_process_gtk_offload_getinfo_cmd = Some(send_process_gtk_offload_getinfo_cmd_tlv);
    (*(ops)).send_enable_enhance_multicast_offload_cmd = Some(send_enable_enhance_multicast_offload_tlv);
    (*(ops)).extract_gtk_rsp_event = Some(extract_gtk_rsp_event_tlv);
    (*(ops)).send_action_frame_patterns_cmd = Some(send_action_frame_patterns_cmd_tlv);
    (*(ops)).send_wow_delete_pattern_cmd = Some(send_wow_delete_pattern_cmd_tlv);
    (*(ops)).send_host_wakeup_ind_to_fw_cmd = Some(send_host_wakeup_ind_to_fw_cmd_tlv);
    (*(ops)).send_wow_timer_pattern_cmd = Some(send_wow_timer_pattern_cmd_tlv);
    wmi_d0wow_attach_tlv(wmi_handle);
    wmi_ra_filtering_attach_tlv(wmi_handle);
    wmi_lphb_attach_tlv(wmi_handle);
    wmi_packet_filtering_attach_tlv(wmi_handle);
    wmi_extwow_attach_tlv(wmi_handle);
    wmi_icmp_offload_config_tlv(wmi_handle);
}

