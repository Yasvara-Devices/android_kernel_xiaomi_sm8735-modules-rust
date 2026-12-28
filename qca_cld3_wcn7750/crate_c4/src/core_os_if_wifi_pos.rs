// ===========================================================================
// LAYER 1: Module Core Logic — os_if_wifi_pos
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wifi_pos/src/os_if_wifi_pos.c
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
    pub static ch_resp_sub_attr_len: [u32; 11] = unsafe { { let mut __init: [u32; 11] = core::mem::zeroed();
__init[2] = (((4u64)) as u32);
__init[3] = (((4u64)) as u32);
__init[4] = (((4u64)) as u32);
__init[5] = (((4u64)) as u32);
__init[6] = (((4u64)) as u32);
__init[7] = (((4u64)) as u32);
__init[8] = (((4u64)) as u32);
__init[9] = (((4u64)) as u32);
__init[10] = (((4u64)) as u32);
__init } };
}
use __globals::ch_resp_sub_attr_len;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_os_if_wifi_pos_register_nl: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad os_if_wifi_pos_register_nl ; .previous");

// source line 68
unsafe extern "C" fn map_wifi_pos_cmd_to_ani_msg_rsp(mut cmd: u32) -> i32 {
    match ((cmd) as i128) {
        1 => '__kf_sw_1: {
            return (2 as i32);
        },
        2 => '__kf_sw_1: {
            return (10 as i32);
        },
        3 => '__kf_sw_1: {
            return (12 as i32);
        },
        4 => '__kf_sw_1: {
            return (6 as i32);
        },
        5 => '__kf_sw_1: {
            return (4 as i32);
        },
        6 => '__kf_sw_1: {
            return (7 as i32);
        },
        7 => '__kf_sw_1: {
            return (8 as i32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: response message is invalid :%d\0".as_ptr()) as *const u8), ((b"map_wifi_pos_cmd_to_ani_msg_rsp\0".as_ptr()) as *const u8), cmd);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 93
unsafe extern "C" fn map_ani_msg_req_to_wifi_pos_cmd(mut cmd: u32) -> u32 {
    match ((cmd) as i128) {
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        11 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ani req is invalid :%d\0".as_ptr()) as *const u8), ((b"map_ani_msg_req_to_wifi_pos_cmd\0".as_ptr()) as *const u8), cmd);
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 114
unsafe extern "C" fn map_cld_vendor_sub_cmd_to_wifi_pos_cmd(mut cmd: u32) -> u32 {
    match ((cmd) as i128) {
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cld vendor subcmd is invalid :%d\0".as_ptr()) as *const u8), ((b"map_cld_vendor_sub_cmd_to_wifi_pos_cmd\0".as_ptr()) as *const u8), cmd);
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 135
unsafe extern "C" fn map_wifi_pos_cmd_to_cld_vendor_sub_cmd(mut cmd: u32) -> u32 {
    match ((cmd) as i128) {
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: response message is invalid :%d\0".as_ptr()) as *const u8), ((b"map_wifi_pos_cmd_to_cld_vendor_sub_cmd\0".as_ptr()) as *const u8), cmd);
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 159
unsafe extern "C" fn os_if_wifi_pos_send_peer_nl_status(mut pid: u32, mut buf: *mut u8) {
    let mut hdr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut flags: i32 = (((3264 as u32)) as i32);
    let mut msg: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nest1: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut nest2: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut nest3: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut peer_info: *mut wifi_pos_peer_status_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_peer_status_info);
    let mut chan_info: *mut wifi_pos_ch_info_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_ch_info_rsp);
    msg = cld80211_oem_rsp_alloc_skb(pid, (((&raw mut (hdr))) as *mut *mut core::ffi::c_void), (((&raw mut (nest1))) as *mut *mut nlattr), (((&raw mut (flags))) as *mut i32));
    if (!(!(msg).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: alloc_skb failed\0".as_ptr()) as *const u8), ((b"os_if_wifi_pos_send_peer_nl_status\0".as_ptr()) as *const u8));
        return;
    }
    peer_info = ((buf) as *mut wifi_pos_peer_status_info);
    chan_info = (((&raw mut (*(peer_info)).peer_chan_info)) as *mut wifi_pos_ch_info_rsp);
    nla_put_u32(msg, (4 as i32), (((7 as i32)) as u32));
    nest2 = nla_nest_start(msg, (5 as i32));
    if (!(!(nest2).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"os_if_wifi_pos_send_peer_nl_status\0".as_ptr()) as *const u8));
        consume_skb(msg);
        return;
    }
    nla_put(msg, (1 as i32), (6 as i32), (((((&raw mut (*(peer_info)).peer_mac_addr)) as *mut u8)) as *const core::ffi::c_void));
    nla_put_u8(msg, (2 as i32), core::ptr::read_unaligned(((&raw mut (*(peer_info)).peer_status)) as *const u8));
    nla_put_u8(msg, (3 as i32), core::ptr::read_unaligned(((&raw mut (*(peer_info)).vdev_id)) as *const u8));
    nla_put_u32(msg, (4 as i32), core::ptr::read_unaligned(((&raw mut (*(peer_info)).peer_capability)) as *const u32));
    nla_put_u32(msg, (5 as i32), core::ptr::read_unaligned(((&raw mut (*(peer_info)).reserved0)) as *const u32));
    nest3 = nla_nest_start(msg, (6 as i32));
    if (!(!(nest3).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"os_if_wifi_pos_send_peer_nl_status\0".as_ptr()) as *const u8));
        consume_skb(msg);
        return;
    }
    nla_put_u32(msg, (4 as i32), core::ptr::read_unaligned(((&raw mut (*(chan_info)).chan_id)) as *const u32));
    nla_put_u32(msg, (5 as i32), core::ptr::read_unaligned(((&raw mut (*(chan_info)).mhz)) as *const u32));
    nla_put_u32(msg, (6 as i32), core::ptr::read_unaligned(((&raw mut (*(chan_info)).band_center_freq1)) as *const u32));
    nla_put_u32(msg, (7 as i32), core::ptr::read_unaligned(((&raw mut (*(chan_info)).band_center_freq2)) as *const u32));
    nla_put_u32(msg, (8 as i32), core::ptr::read_unaligned(((&raw mut (*(chan_info)).info)) as *const u32));
    nla_put_u32(msg, (9 as i32), core::ptr::read_unaligned(((&raw mut (*(chan_info)).reg_info_1)) as *const u32));
    nla_put_u32(msg, (10 as i32), core::ptr::read_unaligned(((&raw mut (*(chan_info)).reg_info_2)) as *const u32));
    nla_nest_end(msg, nest3);
    nla_nest_end(msg, nest2);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"sending oem rsp: type: %d to pid (%d)\0".as_ptr()) as *const u8), (7 as i32), pid);
    cld80211_oem_send_reply(msg, hdr, nest1, flags);
}

// source line 224
unsafe extern "C" fn os_if_send_cap_nl_resp(mut pid: u32, mut buf: *mut u8) {
    let mut hdr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut flags: i32 = (((3264 as u32)) as i32);
    let mut msg: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nest1: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut nest2: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut cap_rsp: *mut wifi_pos_oem_get_cap_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_oem_get_cap_rsp);
    msg = cld80211_oem_rsp_alloc_skb(pid, (((&raw mut (hdr))) as *mut *mut core::ffi::c_void), (((&raw mut (nest1))) as *mut *mut nlattr), (((&raw mut (flags))) as *mut i32));
    if (!(!(msg).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: alloc_skb failed\0".as_ptr()) as *const u8), ((b"os_if_send_cap_nl_resp\0".as_ptr()) as *const u8));
        return;
    }
    nla_put_u32(msg, (4 as i32), map_wifi_pos_cmd_to_cld_vendor_sub_cmd((((3 as i32)) as u32)));
    cap_rsp = ((buf) as *mut wifi_pos_oem_get_cap_rsp);
    nest2 = nla_nest_start(msg, (5 as i32));
    if (!(!(nest2).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"os_if_send_cap_nl_resp\0".as_ptr()) as *const u8));
        consume_skb(msg);
        return;
    }
    nla_put(msg, (1 as i32), (8 as i32), ((b"QUALCOMM\0".as_ptr()) as *const core::ffi::c_void));
    nla_put_u32(msg, (2 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cap_rsp)).driver_cap)) as *mut wifi_pos_driver_caps)).oem_target_type)) as *const u32));
    nla_put_u32(msg, (3 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cap_rsp)).driver_cap)) as *mut wifi_pos_driver_caps)).oem_fw_version)) as *const u32));
    nla_put_u8(msg, (4 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(cap_rsp)).driver_cap)) as *mut wifi_pos_driver_caps)).driver_version)) as *mut wifi_pos_driver_version)).major)) as *const u8));
    nla_put_u8(msg, (5 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(cap_rsp)).driver_cap)) as *mut wifi_pos_driver_caps)).driver_version)) as *mut wifi_pos_driver_version)).minor)) as *const u8));
    nla_put_u8(msg, (6 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(cap_rsp)).driver_cap)) as *mut wifi_pos_driver_caps)).driver_version)) as *mut wifi_pos_driver_version)).patch)) as *const u8));
    nla_put_u8(msg, (7 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(cap_rsp)).driver_cap)) as *mut wifi_pos_driver_caps)).driver_version)) as *mut wifi_pos_driver_version)).build)) as *const u8));
    nla_put_u16(msg, (8 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cap_rsp)).driver_cap)) as *mut wifi_pos_driver_caps)).allowed_dwell_time_min)) as *const u16));
    nla_put_u16(msg, (9 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cap_rsp)).driver_cap)) as *mut wifi_pos_driver_caps)).allowed_dwell_time_max)) as *const u16));
    nla_put_u16(msg, (10 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cap_rsp)).driver_cap)) as *mut wifi_pos_driver_caps)).curr_dwell_time_min)) as *const u16));
    nla_put_u16(msg, (11 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cap_rsp)).driver_cap)) as *mut wifi_pos_driver_caps)).curr_dwell_time_max)) as *const u16));
    nla_put_u16(msg, (12 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cap_rsp)).driver_cap)) as *mut wifi_pos_driver_caps)).supported_bands)) as *const u16));
    nla_put(msg, (13 as i32), (((8u64)) as i32), ((((wifi_pos_oem_get_cap_rsp::__fld_ptr_user_defined_cap(((cap_rsp) as *mut wifi_pos_oem_get_cap_rsp))) as *mut wifi_pos_user_defined_caps)) as *const core::ffi::c_void));
    nla_nest_end(msg, nest2);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"sending oem rsp: type: %d to pid (%d)\0".as_ptr()) as *const u8), (3 as i32), pid);
    cld80211_oem_send_reply(msg, hdr, nest1, flags);
}

// source line 286
unsafe extern "C" fn os_if_get_chan_nl_resp_len(mut chan_info: *mut u32, mut attr_headers: *mut u32) {
    let mut i: u32 = 0 as u32;
    let mut more_data: nlattr = core::mem::zeroed::<nlattr>();
    let mut attr_tag_data: nlattr = core::mem::zeroed::<nlattr>();
    let mut cld80211_subattr_ch_list: nlattr = core::mem::zeroed::<nlattr>();
    let mut chan_iter: nlattr = core::mem::zeroed::<nlattr>();
    (*(attr_headers)) = (((4 as u64)) as u32);
    { let __lp = (attr_headers) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((4 as u64)) as u32)); *__lp = __nv; __nv };
    { let __lp = (attr_headers) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((nla_total_size((((*((((&raw const (ch_resp_sub_attr_len))) as *const u32)).wrapping_offset(((2 as i32)) as isize))) as i32))) as u32)); *__lp = __nv; __nv };
    { let __lp = (attr_headers) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((4u64)) as u32)); *__lp = __nv; __nv };
    (*(chan_info)) = (((4 as u64)) as u32);
    i = (((3 as i32)) as u32);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= ((((10 as i32)) as u32)))) { break '__kf_loop_1; }
            { let __lp = (chan_info) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((nla_total_size((((*((((&raw const (ch_resp_sub_attr_len))) as *const u32)).wrapping_offset((i) as isize))) as i32))) as u32)); *__lp = __nv; __nv };
        }
    }
}

// source line 306
unsafe extern "C" fn os_if_get_max_chan_nl_resp(mut chan_num: u8) -> u8 {
    let mut vendor_data: nlattr = core::mem::zeroed::<nlattr>();
    let mut attr_cmd: nlattr = core::mem::zeroed::<nlattr>();
    let mut chan_info: u32 = (0 as u32);
    let mut attr_headers: u32 = (0 as u32);
    let mut chan_info_msg_len: u32 = 0 as u32;
    let mut chan_allow: u32 = (0 as u32);
    os_if_get_chan_nl_resp_len((((&raw mut (chan_info))) as *mut u32), (((&raw mut (attr_headers))) as *mut u32));
    { let __old = attr_headers; let __nv = __old.wrapping_add((((4 as u64)) as u32)); attr_headers = __nv; __nv };
    { let __old = attr_headers; let __nv = __old.wrapping_add((((4 as u64)) as u32)); attr_headers = __nv; __nv };
    chan_info_msg_len = (((7872 as u64)) as u32);
    { let __old = chan_info_msg_len; let __nv = __old.wrapping_sub((((100 as i32)) as u32)); chan_info_msg_len = __nv; __nv };
    { let __old = chan_info_msg_len; let __nv = __old.wrapping_sub(attr_headers); chan_info_msg_len = __nv; __nv };
    chan_allow = { let __a: u32 = chan_info_msg_len; let __b: u32 = chan_info; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if ((((chan_num) as u32)) > (chan_allow)) {
        return ((chan_allow) as u8);
    } else {
        return chan_num;
    }
    0 as u8
}

// source line 330
unsafe extern "C" fn os_if_create_ch_nl_resp(mut pid: u32, mut buf: *mut u8, mut num_chan: u16, mut is_frag: bool) -> i32 {
    let mut hdr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut i: i32 = 0 as i32;
    let mut flags: i32 = 0 as i32;
    let mut msg: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nest1: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut nest2: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut nest3: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut nest4: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut channel_rsp: *mut wifi_pos_ch_info_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_ch_info_rsp);
    '__lbl_fail: {
        flags = (((3264 as u32)) as i32);
        msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        channel_rsp = ((buf) as *mut wifi_pos_ch_info_rsp);
        msg = cld80211_oem_rsp_alloc_skb(pid, (((&raw mut (hdr))) as *mut *mut core::ffi::c_void), (((&raw mut (nest1))) as *mut *mut nlattr), (((&raw mut (flags))) as *mut i32));
        if (!(!(msg).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: alloc_skb failed\0".as_ptr()) as *const u8), ((b"os_if_create_ch_nl_resp\0".as_ptr()) as *const u8));
            return ((1 as i32)).wrapping_neg();
        }
        nla_put_u32(msg, (4 as i32), (((4 as i32)) as u32));
        nest2 = nla_nest_start(msg, (5 as i32));
        if (!(!(nest2).is_null())) {
            break '__lbl_fail;
        }
        if is_frag {
            nla_put_flag(msg, (1 as i32));
        }
        nla_put_u32(msg, (2 as i32), ((num_chan) as u32));
        nest3 = nla_nest_start(msg, (3 as i32));
        if (!(!(nest3).is_null())) {
            break '__lbl_fail;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((num_chan) as i32)))) { break '__kf_loop_1; }
                nest4 = nla_nest_start(msg, i);
                if (!(!(nest4).is_null())) {
                    break '__lbl_fail;
                }
                nla_put_u32(msg, (4 as i32), core::ptr::read_unaligned(((&raw mut (*(channel_rsp)).chan_id)) as *const u32));
                nla_put_u32(msg, (5 as i32), core::ptr::read_unaligned(((&raw mut (*(channel_rsp)).mhz)) as *const u32));
                nla_put_u32(msg, (6 as i32), core::ptr::read_unaligned(((&raw mut (*(channel_rsp)).band_center_freq1)) as *const u32));
                nla_put_u32(msg, (7 as i32), core::ptr::read_unaligned(((&raw mut (*(channel_rsp)).band_center_freq2)) as *const u32));
                nla_put_u32(msg, (8 as i32), core::ptr::read_unaligned(((&raw mut (*(channel_rsp)).info)) as *const u32));
                nla_put_u32(msg, (9 as i32), core::ptr::read_unaligned(((&raw mut (*(channel_rsp)).reg_info_1)) as *const u32));
                nla_put_u32(msg, (10 as i32), core::ptr::read_unaligned(((&raw mut (*(channel_rsp)).reg_info_2)) as *const u32));
                nla_nest_end(msg, nest4);
                { let __old = channel_rsp; let __nv = (__old).wrapping_offset(1); channel_rsp = __nv; __old };
            }
        }
        nla_nest_end(msg, nest3);
        nla_nest_end(msg, nest2);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"sending oem rsp: type: %d to pid (%d)\0".as_ptr()) as *const u8), (4 as i32), pid);
        cld80211_oem_send_reply(msg, hdr, nest1, flags);
        return (0 as i32);
    } // label: fail
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to fill CHAN_RESP attributes\0".as_ptr()) as *const u8), ((b"os_if_create_ch_nl_resp\0".as_ptr()) as *const u8));
    consume_skb(msg);
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 400
unsafe extern "C" fn os_if_send_chan_nl_resp(mut pid: u32, mut buf: *mut u8) {
    let mut err: i32 = 0 as i32;
    let mut check_chans: u8 = (0 as u8);
    let mut chnk_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut chan_allow: u8 = (0 as u8);
    let mut resp_frag: bool = ((0 as i32)) != 0;
    check_chans = (*(buf).wrapping_offset(((0 as i32)) as isize));
    chnk_ptr = ((((buf).wrapping_offset(((1 as i32)) as isize))) as *mut u8);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            chan_allow = os_if_get_max_chan_nl_resp(check_chans);
            if ((((check_chans) as i32)) > (((chan_allow) as i32))) {
                resp_frag = ((1 as i32)) != 0;
            } else {
                resp_frag = ((0 as i32)) != 0;
            }
            { let __old = check_chans; let __nv = __old.wrapping_sub(((((chan_allow) as i32)) as u8)); check_chans = __nv; __nv };
            err = os_if_create_ch_nl_resp(pid, chnk_ptr, ((chan_allow) as u16), resp_frag);
            if (err) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to alloc memory for ch_nl_resp\0".as_ptr()) as *const u8), ((b"os_if_send_chan_nl_resp\0".as_ptr()) as *const u8));
                return;
            }
            { let __old = chnk_ptr; let __nv = __old.wrapping_offset(((((32u64)).wrapping_mul(((chan_allow) as u64)))) as isize); chnk_ptr = __nv; __nv };
        }
        if !(resp_frag) { break '__kf_loop_1; }
    }
}

// source line 431
unsafe extern "C" fn os_if_create_oemdata_resp(mut pid: u32, mut buf: *mut u8, mut frag_resp: bool, mut chnk_len: u32) -> i32 {
    let mut hdr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut flags: i32 = 0 as i32;
    let mut msg: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nest1: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut nest2: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    '__lbl_fail: {
        flags = (((3264 as u32)) as i32);
        msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        msg = cld80211_oem_rsp_alloc_skb(pid, (((&raw mut (hdr))) as *mut *mut core::ffi::c_void), (((&raw mut (nest1))) as *mut *mut nlattr), (((&raw mut (flags))) as *mut i32));
        if (!(!(msg).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: alloc_skb failed\0".as_ptr()) as *const u8), ((b"os_if_create_oemdata_resp\0".as_ptr()) as *const u8));
            return ((1 as i32)).wrapping_neg();
        }
        nla_put_u32(msg, (4 as i32), (((5 as i32)) as u32));
        nest2 = nla_nest_start(msg, (5 as i32));
        if (!(!(nest2).is_null())) {
            break '__lbl_fail;
        }
        if frag_resp {
            nla_put_flag(msg, (1 as i32));
        }
        nla_put(msg, (2 as i32), ((chnk_len) as i32), ((buf) as *const core::ffi::c_void));
        nla_nest_end(msg, nest2);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"sending oem rsp: type: %d to pid (%d)\0".as_ptr()) as *const u8), (5 as i32), pid);
        cld80211_oem_send_reply(msg, hdr, nest1, flags);
        return (0 as i32);
    } // label: fail
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to fill CHAN_RESP attributes\0".as_ptr()) as *const u8), ((b"os_if_create_oemdata_resp\0".as_ptr()) as *const u8));
    consume_skb(msg);
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 469
unsafe extern "C" fn os_if_send_oem_data_nl_resp(mut pid: u32, mut buf: *mut u8, mut buf_len: u32) {
    let mut err: i32 = 0 as i32;
    let mut attr_len: u32 = 0 as u32;
    let mut chnk_len: u32 = 0 as u32;
    let mut remain_len: u32 = 0 as u32;
    let mut chnk_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut frag_resp: bool = ((0 as i32)) != 0;
    let mut vendor_data: nlattr = core::mem::zeroed::<nlattr>();
    let mut attr_cmd: nlattr = core::mem::zeroed::<nlattr>();
    let mut attr_tag_data: nlattr = core::mem::zeroed::<nlattr>();
    let mut cld80211_subattr_bindata: nlattr = core::mem::zeroed::<nlattr>();
    let mut more_data: nlattr = core::mem::zeroed::<nlattr>();
    attr_len = (((100 as i32)) as u32);
    { let __old = attr_len; let __nv = __old.wrapping_add((((4 as u64)) as u32)); attr_len = __nv; __nv };
    { let __old = attr_len; let __nv = __old.wrapping_add((((4 as u64)) as u32)); attr_len = __nv; __nv };
    { let __old = attr_len; let __nv = __old.wrapping_add((((4 as u64)) as u32)); attr_len = __nv; __nv };
    { let __old = attr_len; let __nv = __old.wrapping_add((((4 as u64)) as u32)); attr_len = __nv; __nv };
    chnk_ptr = buf;
    chnk_len = buf_len;
    remain_len = buf_len;
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            if ((((((attr_len).wrapping_add(((nla_total_size(((chnk_len) as i32))) as u32)))) as u64)) > ((7872 as u64))) {
                frag_resp = ((1 as i32)) != 0;
                chnk_len = (((((7872 as u64)).wrapping_sub(((((attr_len) as u64)).wrapping_add((4u64)))))) as u32);
            } else {
                frag_resp = ((0 as i32)) != 0;
            }
            { let __old = remain_len; let __nv = __old.wrapping_sub(chnk_len); remain_len = __nv; __nv };
            err = os_if_create_oemdata_resp(pid, chnk_ptr, frag_resp, chnk_len);
            if (err) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to alloc memory for oem_nl_resp\0".as_ptr()) as *const u8), ((b"os_if_send_oem_data_nl_resp\0".as_ptr()) as *const u8));
                return;
            }
            { let __old = chnk_ptr; let __nv = __old.wrapping_offset((chnk_len) as isize); chnk_ptr = __nv; __nv };
            chnk_len = remain_len;
        }
        if !(frag_resp) { break '__kf_loop_1; }
    }
}

// source line 517
unsafe extern "C" fn os_if_send_nl_resp(mut pid: u32, mut buf: *mut u8, mut cmd: u32, mut len: u32) {
    match ((cmd) as i128) {
        3 => '__kf_sw_1: {
            os_if_send_cap_nl_resp(pid, buf);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            os_if_send_chan_nl_resp(pid, buf);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            os_if_send_oem_data_nl_resp(pid, buf, len);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            os_if_wifi_pos_send_peer_nl_status(pid, buf);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: response message is invalid :%d\0".as_ptr()) as *const u8), ((b"os_if_send_nl_resp\0".as_ptr()) as *const u8), cmd);
        },
    }
}

// source line 556
unsafe extern "C" fn os_if_wifi_pos_send_rsp(mut psoc: *mut wlan_objmgr_psoc, mut pid: u32, mut cmd: u32, mut buf_len: u32, mut buf: *mut u8) {
    let mut aniHdr: *mut sAniHdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sAniHdr);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nlh: *mut nlmsghdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlmsghdr);
    if ((pid) == ((0 as u32))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid dest pid\0".as_ptr()) as *const u8), ((b"os_if_wifi_pos_send_rsp\0".as_ptr()) as *const u8));
        return;
    }
    if ucfg_wifi_pos_is_nl_rsp(psoc) {
        os_if_send_nl_resp(pid, buf, cmd, buf_len);
    } else {
        skb = alloc_skb((((((((((((((4u64)).wrapping_add(((buf_len) as u64)))).wrapping_add((((((16 as u64)) as i32)) as u64)))).wrapping_add((((4 as u32)) as u64)))).wrapping_sub((((1 as i32)) as u64)))) & ((((!((3 as u32)))) as u64)))) as u32), (2080 as u32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: alloc_skb failed\0".as_ptr()) as *const u8), ((b"os_if_wifi_pos_send_rsp\0".as_ptr()) as *const u8));
            return;
        }
        nlh = (((*(skb)).data) as *mut nlmsghdr);
        (*(nlh)).nlmsg_pid = (0 as u32);
        (*(nlh)).nlmsg_flags = (0 as u16);
        (*(nlh)).nlmsg_seq = (0 as u32);
        (*(nlh)).nlmsg_type = (((25 as i32)) as u16);
        (*(nlh)).nlmsg_len = (((((((4u64)).wrapping_add(((buf_len) as u64)))).wrapping_add((((((16 as u64)) as i32)) as u64)))) as u32);
        aniHdr = (((((((nlh) as *mut u8)).wrapping_offset(((((16 as u64)) as i32)) as isize)) as *mut core::ffi::c_void)) as *mut sAniHdr);
        (*(aniHdr)).r#type = ((map_wifi_pos_cmd_to_ani_msg_rsp(cmd)) as u16);
        qdf_mem_copy(((((((aniHdr).wrapping_offset(((1 as i32)) as isize))) as *mut sAniHdr)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), buf_len);
        (*(aniHdr)).length = ((buf_len) as u16);
        skb_put(skb, (((((((((((((4u64)).wrapping_add(((buf_len) as u64)))).wrapping_add((((((16 as u64)) as i32)) as u64)))).wrapping_add((((4 as u32)) as u64)))).wrapping_sub((((1 as i32)) as u64)))) & ((((!((3 as u32)))) as u64)))) as u32));
        __qdf_trace_noop((((72 as i32)) as u32), ((b"sending oem rsp: type: %d len(%d) to pid (%d)\0".as_ptr()) as *const u8), (((*(aniHdr)).r#type) as i32), buf_len, pid);
        nl_srv_ucast_oem(skb, ((pid) as i32), (64 as i32));
    }
}

// source line 601
unsafe extern "C" fn wifi_pos_parse_nla_oemdata_req(mut len: u32, mut buf: *mut u8, mut req: *mut wifi_pos_req_msg) -> i32 {
    let mut tb_oem_data: [*mut nlattr; 3] = core::mem::zeroed::<[*mut nlattr; 3]>();
    if (wlan_cfg80211_nla_parse((((&raw mut (tb_oem_data))) as *mut *mut nlattr), (2 as i32), ((((buf) as *mut nlattr)) as *const nlattr), ((len) as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *const nla_policy))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid data in request\0".as_ptr()) as *const u8), ((b"wifi_pos_parse_nla_oemdata_req\0".as_ptr()) as *const u8));
        return (5 as i32);
    }
    if (!(!((*((((&raw mut (tb_oem_data))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CLD80211_SUB_ATTR_MSG_OEM_DATA_FW not present\0".as_ptr()) as *const u8), ((b"wifi_pos_parse_nla_oemdata_req\0".as_ptr()) as *const u8));
        return (5 as i32);
    }
    (*(req)).buf_len = ((nla_len((((*((((&raw mut (tb_oem_data))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as u32);
    (*(req)).buf = ((nla_data((((*((((&raw mut (tb_oem_data))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as *mut u8);
    return (0 as i32);
}

// source line 625
unsafe extern "C" fn wifi_pos_parse_nla_req(mut data: *const core::ffi::c_void, mut len: i32, mut pid: i32, mut req: *mut wifi_pos_req_msg) -> i32 {
    let mut msg: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tb: [*mut nlattr; 6] = core::mem::zeroed::<[*mut nlattr; 6]>();
    let mut msg_len: u32 = 0 as u32;
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (5 as i32), ((data) as *const nlattr), len, (core::ptr::null_mut::<core::ffi::c_void>() as *const nla_policy))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid data in request\0".as_ptr()) as *const u8), ((b"wifi_pos_parse_nla_req\0".as_ptr()) as *const u8));
        return (5 as i32);
    }
    (*(req)).pid = ((pid) as u32);
    (*(req)).msg_type = map_cld_vendor_sub_cmd_to_wifi_pos_cmd(nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))) as *const nlattr)));
    (*(req)).rsp_version = (((2 as i32)) as u32);
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))).is_null() {
        msg_len = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))) as *const nlattr))) as u32);
        msg = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))) as *const nlattr))) as *mut u8);
        if (((*(req)).msg_type) == ((((5 as i32)) as u32))) {
            if (wifi_pos_parse_nla_oemdata_req(msg_len, msg, req)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parsing oemdata req failed\0".as_ptr()) as *const u8), ((b"wifi_pos_parse_nla_req\0".as_ptr()) as *const u8));
                return (6 as i32);
            }
        } else {
            (*(req)).buf_len = msg_len;
            (*(req)).buf = msg;
        }
    }
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null() {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: meta data dropped. Apps can use CLD80211_ATTR_CMD_TAG_DATA sub attrs\0".as_ptr()) as *const u8), ((b"wifi_pos_parse_nla_req\0".as_ptr()) as *const u8));
    }
    return (0 as i32);
}

// source line 662
unsafe extern "C" fn wifi_pos_parse_ani_req(mut data: *const core::ffi::c_void, mut len: i32, mut pid: i32, mut req: *mut wifi_pos_req_msg) -> i32 {
    let mut msg_hdr: *mut sAniHdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sAniHdr);
    let mut tb: [*mut nlattr; 6] = core::mem::zeroed::<[*mut nlattr; 6]>();
    let mut msg_len: u32 = 0 as u32;
    let mut id: u32 = 0 as u32;
    let mut nl_field_info_size: u32 = 0 as u32;
    let mut expected_field_info_size: u32 = 0 as u32;
    let mut field_info: *mut wifi_pos_field_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_field_info);
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (5 as i32), ((data) as *const nlattr), len, (core::ptr::null_mut::<core::ffi::c_void>() as *const nla_policy))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid data in request\0".as_ptr()) as *const u8), ((b"wifi_pos_parse_ani_req\0".as_ptr()) as *const u8));
        return (5 as i32);
    }
    msg_len = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as u32);
    if ((((msg_len) as u64)) < ((4u64))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient length for msg_hdr: %u\0".as_ptr()) as *const u8), ((b"wifi_pos_parse_ani_req\0".as_ptr()) as *const u8), msg_len);
        return (6 as i32);
    }
    msg_hdr = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as *mut sAniHdr);
    (*(req)).msg_type = map_ani_msg_req_to_wifi_pos_cmd((((*(msg_hdr)).r#type) as u32));
    (*(req)).rsp_version = (((1 as i32)) as u32);
    if ((((msg_len) as u64)) < ((((4u64)).wrapping_add((((*(msg_hdr)).length) as u64))))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient length for msg_hdr buffer: %u\0".as_ptr()) as *const u8), ((b"wifi_pos_parse_ani_req\0".as_ptr()) as *const u8), msg_len);
        return (6 as i32);
    }
    (*(req)).buf_len = (((*(msg_hdr)).length) as u32);
    (*(req)).buf = ((((((msg_hdr).wrapping_offset(((1 as i32)) as isize))) as *mut sAniHdr)) as *mut u8);
    (*(req)).pid = ((pid) as u32);
    id = (((3 as i32)) as u32);
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))).is_null())) {
        return (0 as i32);
    }
    nl_field_info_size = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))) as *const nlattr))) as u32);
    if ((((nl_field_info_size) as u64)) < ((16u64))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient length for field_info_buf: %u\0".as_ptr()) as *const u8), ((b"wifi_pos_parse_ani_req\0".as_ptr()) as *const u8), nl_field_info_size);
        return (6 as i32);
    }
    field_info = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))) as *const nlattr))) as *mut wifi_pos_field_info);
    if (!(((*(field_info)).count) != 0)) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"field_info->count is zero, ignoring META_DATA\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    if (((((((*(field_info)).count).wrapping_sub((((1 as i32)) as u32)))) as u64)) > ((357913939 as u64))) {
        return (6 as i32);
    }
    expected_field_info_size = (((((16u64)).wrapping_add((((((((*(field_info)).count).wrapping_sub((((1 as i32)) as u32)))) as u64)).wrapping_mul((12u64)))))) as u32);
    if ((nl_field_info_size) < (expected_field_info_size)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient len for total no.of %u fields\0".as_ptr()) as *const u8), ((b"wifi_pos_parse_ani_req\0".as_ptr()) as *const u8), (*(field_info)).count);
        return (6 as i32);
    }
    (*(req)).field_info_buf = field_info;
    (*(req)).field_info_buf_len = nl_field_info_size;
    return (0 as i32);
}

// source line 735
unsafe extern "C" fn wifi_pos_parse_req(mut data: *const core::ffi::c_void, mut len: i32, mut pid: i32, mut req: *mut wifi_pos_req_msg) -> i32 {
    let mut status: i32 = (0 as i32);
    let mut tb: [*mut nlattr; 6] = core::mem::zeroed::<[*mut nlattr; 6]>();
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (5 as i32), ((data) as *const nlattr), len, (core::ptr::null_mut::<core::ffi::c_void>() as *const nla_policy))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid data in request\0".as_ptr()) as *const u8), ((b"wifi_pos_parse_req\0".as_ptr()) as *const u8));
        return (5 as i32);
    }
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null() {
        status = wifi_pos_parse_ani_req(data, len, pid, req);
    } else {
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))).is_null() {
            status = wifi_pos_parse_nla_req(data, len, pid, req);
        } else {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Valid CLD80211 ATTR not present\0".as_ptr()) as *const u8), ((b"wifi_pos_parse_req\0".as_ptr()) as *const u8));
            return (5 as i32);
        }
    }
    return status;
}

// source line 873
unsafe extern "C" fn __os_if_wifi_pos_callback(mut data: *const core::ffi::c_void, mut data_len: i32, mut ctx: *mut core::ffi::c_void, mut pid: i32) {
    let mut err: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut req: wifi_pos_req_msg = core::mem::zeroed::<wifi_pos_req_msg>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    '__lbl_release_psoc_ref: {
        req = { let mut __init: wifi_pos_req_msg = core::mem::zeroed();
__init.msg_type = (0 as u32);
__init };
        psoc = wifi_pos_get_psoc();
        __qdf_trace_noop((((72 as i32)) as u32), ((b"enter: pid %d\0".as_ptr()) as *const u8), pid);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: global psoc object not registered yet.\0".as_ptr()) as *const u8), ((b"__os_if_wifi_pos_callback\0".as_ptr()) as *const u8));
            return;
        }
        wlan_objmgr_psoc_get_ref(psoc, (((40 as i32)) as u32));
        err = ((wifi_pos_parse_req(data, data_len, pid, (((&raw mut (req))) as *mut wifi_pos_req_msg))) as u8);
        if (err) != 0 {
            os_if_wifi_pos_send_rsp(psoc, wifi_pos_get_app_pid(psoc), (((6 as i32)) as u32), (((1u64)) as u32), (((&raw mut (err))) as *mut u8));
            status = (((4 as i32)) as u32);
            break '__lbl_release_psoc_ref;
        }
        status = ucfg_wifi_pos_process_req(psoc, (((&raw mut (req))) as *mut wifi_pos_req_msg), Some(os_if_wifi_pos_send_rsp));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_wifi_pos_process_req failed. status: %d\0".as_ptr()) as *const u8), ((b"__os_if_wifi_pos_callback\0".as_ptr()) as *const u8), status);
        }
    } // label: release_psoc_ref
    wlan_objmgr_psoc_release_ref(psoc, (((40 as i32)) as u32));
}

// source line 905
unsafe extern "C" fn os_if_wifi_pos_callback(mut data: *const core::ffi::c_void, mut data_len: i32, mut ctx: *mut core::ffi::c_void, mut pid: i32) {
    let mut op_sync: *mut qdf_op_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_op_sync);
    if (__qdf_op_protect((((&raw mut (op_sync))) as *mut *mut qdf_op_sync), ((b"os_if_wifi_pos_callback\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    __os_if_wifi_pos_callback(data, data_len, ctx, pid);
    __qdf_op_unprotect(op_sync, ((b"os_if_wifi_pos_callback\0".as_ptr()) as *const u8));
}

// source line 976
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_wifi_pos_register_nl() -> i32 {
    let mut ret: i32 = register_cld_cmd_cb((((25 as i32)) as u8), Some(os_if_wifi_pos_callback), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (ret) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: register_cld_cmd_cb failed\0".as_ptr()) as *const u8), ((b"os_if_wifi_pos_register_nl\0".as_ptr()) as *const u8));
    }
    return ret;
}

// source line 994
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_wifi_pos_deregister_nl() -> i32 {
    let mut ret: i32 = deregister_cld_cmd_cb((((25 as i32)) as u8));
    if (ret) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: deregister_cld_cmd_cb failed\0".as_ptr()) as *const u8), ((b"os_if_wifi_pos_deregister_nl\0".as_ptr()) as *const u8));
    }
    return ret;
}

// source line 1009
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_wifi_pos_send_peer_status(mut peer_mac: *mut qdf_mac_addr, mut peer_status: u8, mut peer_timing_meas_cap: u8, mut session_id: u8, mut chan_info: *mut wifi_pos_ch_info, mut dev_mode: u32) {
    let mut psoc: *mut wlan_objmgr_psoc = wifi_pos_get_psoc();
    let mut peer_info: *mut wifi_pos_peer_status_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_peer_status_info);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: global wifi_pos psoc object not registered\0".as_ptr()) as *const u8), ((b"os_if_wifi_pos_send_peer_status\0".as_ptr()) as *const u8));
        return;
    }
    if (((!(wifi_pos_is_app_registered(psoc)))) || (((wifi_pos_get_app_pid(psoc)) == ((0 as u32))))) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"app is not registered or pid is invalid\0".as_ptr()) as *const u8));
        return;
    }
    peer_info = ((__qdf_mem_malloc((48u64), ((b"os_if_wifi_pos_send_peer_status\0".as_ptr()) as *const u8), (((1030 as i32)) as u32))) as *mut wifi_pos_peer_status_info);
    if (!(!(peer_info).is_null())) {
        return;
    }
    qdf_mem_copy((((((&raw mut (*(peer_info)).peer_mac_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(peer_mac)).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(peer_info)).peer_status)) as *mut u8, peer_status);
    core::ptr::write_unaligned(((&raw mut (*(peer_info)).vdev_id)) as *mut u8, session_id);
    core::ptr::write_unaligned(((&raw mut (*(peer_info)).peer_capability)) as *mut u32, ((peer_timing_meas_cap) as u32));
    core::ptr::write_unaligned(((&raw mut (*(peer_info)).reserved0)) as *mut u32, (0 as u32));
    if (((0 as u32)) == (dev_mode)) {
        { let __up = ((&raw mut (*(peer_info)).reserved0)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((1 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if !(chan_info).is_null() {
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(peer_info)).peer_chan_info)) as *mut wifi_pos_ch_info_rsp)).chan_id)) as *mut u32, (((*(chan_info)).chan_id) as u32));
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(peer_info)).peer_chan_info)) as *mut wifi_pos_ch_info_rsp)).reserved0)) as *mut u32, (0 as u32));
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(peer_info)).peer_chan_info)) as *mut wifi_pos_ch_info_rsp)).mhz)) as *mut u32, (*(chan_info)).mhz);
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(peer_info)).peer_chan_info)) as *mut wifi_pos_ch_info_rsp)).band_center_freq1)) as *mut u32, (*(chan_info)).band_center_freq1);
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(peer_info)).peer_chan_info)) as *mut wifi_pos_ch_info_rsp)).band_center_freq2)) as *mut u32, (*(chan_info)).band_center_freq2);
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(peer_info)).peer_chan_info)) as *mut wifi_pos_ch_info_rsp)).info)) as *mut u32, (*(chan_info)).info);
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(peer_info)).peer_chan_info)) as *mut wifi_pos_ch_info_rsp)).reg_info_1)) as *mut u32, (*(chan_info)).reg_info_1);
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(peer_info)).peer_chan_info)) as *mut wifi_pos_ch_info_rsp)).reg_info_2)) as *mut u32, (*(chan_info)).reg_info_2);
    }
    os_if_wifi_pos_send_rsp(psoc, wifi_pos_get_app_pid(psoc), (((7 as i32)) as u32), (((48u64)) as u32), ((peer_info) as *mut u8));
    __qdf_mem_free(((peer_info) as *mut core::ffi::c_void));
}

// source line 1063
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_wifi_pos_populate_caps(mut psoc: *mut wlan_objmgr_psoc, mut caps: *mut wifi_pos_driver_caps) -> i32 {
    if (((!(!(psoc).is_null()))) || ((!(!(caps).is_null())))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc or caps buffer is null\0".as_ptr()) as *const u8), ((b"os_if_wifi_pos_populate_caps\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return qdf_status_to_os_return(wifi_pos_populate_caps(psoc, caps));
}

// source line 1076
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_wifi_pos_initiate_pasn_auth(mut vdev: *mut wlan_objmgr_vdev, mut pasn_peer: *mut wlan_pasn_request, mut num_pasn_peers: u8, mut is_initiate_pasn: bool) -> u32 {
    let mut netdev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut nest_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut action: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut record_size: u16 = 0 as u16;
    let mut len: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    '__lbl_nla_put_failure: {
        index = (55 as i32);
        status = (0 as u32);
        osif_priv = wlan_vdev_get_ospriv(vdev);
        if (!(!(osif_priv).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: OSIF priv is NULL\0".as_ptr()) as *const u8), ((b"os_if_wifi_pos_initiate_pasn_auth\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        netdev = (*((*(osif_priv)).wdev)).netdev;
        len = (((((16 as u64)) as i32)) as u32);
        { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
        record_size = ((nla_total_size((((2 as i32)).wrapping_mul(nla_total_size((6 as i32)))))) as u16);
        if ((((num_pasn_peers) as i32)) > ((16 as i32))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid num_pasn_peers: %d, max: %d)\0".as_ptr()) as *const u8), ((b"os_if_wifi_pos_initiate_pasn_auth\0".as_ptr()) as *const u8), ((num_pasn_peers) as i32), (16 as i32));
            return (((4 as i32)) as u32);
        }
        { let __old = len; let __nv = __old.wrapping_add(((nla_total_size(((((num_pasn_peers) as i32)).wrapping_mul(((record_size) as i32))))) as u32)); len = __nv; __nv };
        skb = cfg80211_vendor_event_alloc((*((*(osif_priv)).wdev)).wiphy, (*(osif_priv)).wdev, ((len) as i32), index, (2080 as u32));
        if (!(!(skb).is_null())) {
            return (((2 as i32)) as u32);
        }
        action = (((if (((is_initiate_pasn) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u32);
        if (nla_put_u32(skb, (1 as i32), action)) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NLA put failed\0".as_ptr()) as *const u8), ((b"os_if_wifi_pos_initiate_pasn_auth\0".as_ptr()) as *const u8));
            break '__lbl_nla_put_failure;
        }
        attr = nla_nest_start(skb, (2 as i32));
        if (!(!(attr).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NLA nest failed\0".as_ptr()) as *const u8), ((b"os_if_wifi_pos_initiate_pasn_auth\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_nla_put_failure;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((num_pasn_peers) as i32)))) { break '__kf_loop_1; }
                __qdf_trace_noop((((72 as i32)) as u32), ((b"PASN peer_mac[%d]: %pM src_mac: %pM\0".as_ptr()) as *const u8), i, (((&raw mut (((*(pasn_peer).wrapping_offset((i) as isize))).peer_mac).bytes)) as *mut u8), (((&raw mut (((*(pasn_peer).wrapping_offset((i) as isize))).self_mac).bytes)) as *mut u8));
                nest_attr = nla_nest_start(skb, i);
                if (!(!(nest_attr).is_null())) {
                    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NLA nest failed for iter:%d\0".as_ptr()) as *const u8), ((b"os_if_wifi_pos_initiate_pasn_auth\0".as_ptr()) as *const u8), i);
                    status = (((16 as i32)) as u32);
                    break '__lbl_nla_put_failure;
                }
                if (nla_put(skb, (2 as i32), (6 as i32), (((((&raw mut (((*(pasn_peer).wrapping_offset((i) as isize))).peer_mac).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
                    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NLA put failed\0".as_ptr()) as *const u8), ((b"os_if_wifi_pos_initiate_pasn_auth\0".as_ptr()) as *const u8));
                    status = (((16 as i32)) as u32);
                    break '__lbl_nla_put_failure;
                }
                if (((!(qdf_is_macaddr_zero((((((&raw mut ((*(pasn_peer).wrapping_offset((i) as isize))).self_mac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))))) && ((nla_put(skb, (1 as i32), (6 as i32), (((((&raw mut (((*(pasn_peer).wrapping_offset((i) as isize))).self_mac).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0)) {
                    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NLA put failed\0".as_ptr()) as *const u8), ((b"os_if_wifi_pos_initiate_pasn_auth\0".as_ptr()) as *const u8));
                    status = (((16 as i32)) as u32);
                    break '__lbl_nla_put_failure;
                }
                nla_nest_end(skb, nest_attr);
            }
        }
        nla_nest_end(skb, attr);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"action:%d num_pasn_peers:%d\0".as_ptr()) as *const u8), action, ((num_pasn_peers) as i32));
        cfg80211_vendor_event(skb, (2080 as u32));
        return status;
    } // label: nla_put_failure
    kfree_skb(skb);
    return status;
    0 as u32
}

