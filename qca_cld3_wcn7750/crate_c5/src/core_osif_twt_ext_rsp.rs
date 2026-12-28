// ===========================================================================
// LAYER 1: Module Core Logic — osif_twt_ext_rsp
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/twt/src/osif_twt_ext_rsp.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 47
unsafe extern "C" fn osif_twt_get_setup_event_len(mut additional_params_present: bool) -> u32 {
    let mut len: u32 = (0 as u32);
    { let __old = len; let __nv = __old.wrapping_add((((((16 as u64)) as i32)) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((((4 as u64)) as i32)) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    if (!(additional_params_present)) {
        return len;
    }
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((8u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((6 as i32))) as u32)); len = __nv; __nv };
    return len;
}

// source line 102
unsafe extern "C" fn osif_twt_get_event_len() -> u32 {
    let mut len: u32 = (0 as u32);
    { let __old = len; let __nv = __old.wrapping_add((((((16 as u64)) as i32)) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((6 as i32))) as u32)); len = __nv; __nv };
    return len;
}

// source line 126
unsafe extern "C" fn twt_add_status_to_vendor_twt_status(mut status: u32) -> u32 {
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((11 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((15 as i32)) as u32);
        },
        11 => '__kf_sw_1: {
            return (((14 as i32)) as u32);
        },
        12 => '__kf_sw_1: {
            return (((19 as i32)) as u32);
        },
        13 => '__kf_sw_1: {
            return (((20 as i32)) as u32);
        },
        14 => '__kf_sw_1: {
            return (((21 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 173
unsafe extern "C" fn twt_del_status_to_vendor_twt_status(mut status: u32) -> u32 {
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((16 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((17 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((18 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((20 as i32)) as u32);
        },
        11 => '__kf_sw_1: {
            return (((21 as i32)) as u32);
        },
        12 => '__kf_sw_1: {
            return (((22 as i32)) as u32);
        },
        13 => '__kf_sw_1: {
            return (((25 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 218
unsafe extern "C" fn twt_resume_status_to_vendor_twt_status(mut status: u32) -> i32 {
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            return (0 as i32);
        },
        1 => '__kf_sw_1: {
            return (4 as i32);
        },
        2 => '__kf_sw_1: {
            return (6 as i32);
        },
        3 => '__kf_sw_1: {
            return (3 as i32);
        },
        4 => '__kf_sw_1: {
            return (5 as i32);
        },
        5 => '__kf_sw_1: {
            return (8 as i32);
        },
        6 => '__kf_sw_1: {
            return (9 as i32);
        },
        7 => '__kf_sw_1: {
            return (12 as i32);
        },
        8 => '__kf_sw_1: {
            return (20 as i32);
        },
        9 => '__kf_sw_1: {
            return (19 as i32);
        },
        10 => '__kf_sw_1: {
            return (21 as i32);
        },
        _ => '__kf_sw_1: {
            return (12 as i32);
        },
    }
    0 as i32
}

// source line 257
unsafe extern "C" fn twt_nudge_status_to_vendor_twt_status(mut status: u32) -> i32 {
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            return (0 as i32);
        },
        1 => '__kf_sw_1: {
            return (4 as i32);
        },
        2 => '__kf_sw_1: {
            return (6 as i32);
        },
        3 => '__kf_sw_1: {
            return (3 as i32);
        },
        4 => '__kf_sw_1: {
            return (8 as i32);
        },
        5 => '__kf_sw_1: {
            return (9 as i32);
        },
        6 => '__kf_sw_1: {
            return (12 as i32);
        },
        7 => '__kf_sw_1: {
            return (13 as i32);
        },
        8 => '__kf_sw_1: {
            return (20 as i32);
        },
        _ => '__kf_sw_1: {
            return (12 as i32);
        },
    }
    0 as i32
}

// source line 292
unsafe extern "C" fn twt_add_cmd_to_vendor_twt_resp_type(mut r#type: u32) -> i32 {
    match ((r#type) as i128) {
        4 => '__kf_sw_1: {
            return (4 as i32);
        },
        5 => '__kf_sw_1: {
            return (1 as i32);
        },
        6 => '__kf_sw_1: {
            return (2 as i32);
        },
        7 => '__kf_sw_1: {
            return (3 as i32);
        },
        _ => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 327
unsafe extern "C" fn osif_twt_setup_pack_resp_nlmsg(mut reply_skb: *mut sk_buff, mut event: *mut twt_add_dialog_complete_event) -> u32 {
    let mut config_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut sp_offset_tsf: u64 = 0 as u64;
    let mut vendor_status: u32 = 0 as u32;
    let mut response_type: i32 = 0 as i32;
    let mut attr: i32 = 0 as i32;
    let mut wake_duration: u32 = 0 as u32;
    let mut wake_intvl_mantis_us: u32 = 0 as u32;
    let mut wake_intvl_mantis_tu: u32 = 0 as u32;
    if (nla_put_u8(reply_skb, (1 as i32), (0 as u8))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put TWT operation\0".as_ptr()) as *const u8), ((b"osif_twt_setup_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    config_attr = nla_nest_start(reply_skb, (2 as i32));
    if (!(!(config_attr).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start error\0".as_ptr()) as *const u8), ((b"osif_twt_setup_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    sp_offset_tsf = ((((*(event)).additional_params).sp_tsf_us_hi) as u64);
    sp_offset_tsf = ((((sp_offset_tsf) << (((32 as i32)) as u32))) | (((((*(event)).additional_params).sp_tsf_us_lo) as u64)));
    attr = (5 as i32);
    if (nla_put_u8(reply_skb, attr, ((((*(event)).params).dialog_id) as u8))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put dialog_id\0".as_ptr()) as *const u8), ((b"osif_twt_setup_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    attr = (11 as i32);
    vendor_status = twt_add_status_to_vendor_twt_status(((*(event)).params).status);
    if (nla_put_u8(reply_skb, attr, ((vendor_status) as u8))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put setup status\0".as_ptr()) as *const u8), ((b"osif_twt_setup_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((((*(event)).params).num_additional_twt_params) == ((0 as u32))) {
        nla_nest_end(reply_skb, config_attr);
        return (0 as u32);
    }
    response_type = twt_add_cmd_to_vendor_twt_resp_type(twt_add_dialog_additional_params::__bf_get_twt_cmd((((&raw mut (*(event)).additional_params)) as *const twt_add_dialog_additional_params)));
    if ((response_type) == (((22 as i32)).wrapping_neg())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid response type from firmware\0".as_ptr()) as *const u8), ((b"osif_twt_setup_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    attr = (12 as i32);
    if (nla_put_u8(reply_skb, attr, ((response_type) as u8))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put setup response type\0".as_ptr()) as *const u8), ((b"osif_twt_setup_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    attr = (4 as i32);
    if (nla_put_u8(reply_skb, attr, ((twt_add_dialog_additional_params::__bf_get_announce((((&raw mut (*(event)).additional_params)) as *const twt_add_dialog_additional_params))) as u8))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put setup flow type\0".as_ptr()) as *const u8), ((b"osif_twt_setup_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"wake_dur_us %d\0".as_ptr()) as *const u8), ((*(event)).additional_params).wake_dur_us);
    wake_duration = { let __a: u32 = ((*(event)).additional_params).wake_dur_us; let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    attr = (9 as i32);
    if (nla_put_u32(reply_skb, attr, wake_duration)) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put wake duration\0".as_ptr()) as *const u8), ((b"osif_twt_setup_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wake_intvl_mantis_us = ((*(event)).additional_params).wake_intvl_us;
    if (nla_put_u32(reply_skb, (21 as i32), wake_intvl_mantis_us)) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put wake interval mantissa in us\0".as_ptr()) as *const u8), ((b"osif_twt_setup_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wake_intvl_mantis_tu = { let __a: u32 = ((*(event)).additional_params).wake_intvl_us; let __b: u32 = (((1024 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    attr = (10 as i32);
    if (nla_put_u32(reply_skb, attr, wake_intvl_mantis_tu)) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put wake interval mantissa in tu\0".as_ptr()) as *const u8), ((b"osif_twt_setup_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Send mantissa_us:%d, mantissa_tu:%d to userspace\0".as_ptr()) as *const u8), wake_intvl_mantis_us, wake_intvl_mantis_tu);
    attr = (6 as i32);
    if (nla_put_u8(reply_skb, attr, (0 as u8))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put wake interval exp\0".as_ptr()) as *const u8), ((b"osif_twt_setup_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    attr = (13 as i32);
    if (wlan_cfg80211_nla_put_u64(reply_skb, attr, sp_offset_tsf)) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put sp_offset_tsf\0".as_ptr()) as *const u8), ((b"osif_twt_setup_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    attr = (8 as i32);
    if (nla_put_u32(reply_skb, attr, ((*(event)).additional_params).sp_offset_us)) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put sp_offset_us\0".as_ptr()) as *const u8), ((b"osif_twt_setup_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (twt_add_dialog_additional_params::__bf_get_trig_en((((&raw mut (*(event)).additional_params)) as *const twt_add_dialog_additional_params))) != 0 {
        attr = (3 as i32);
        if (nla_put_flag(reply_skb, attr)) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put trig type\0".as_ptr()) as *const u8), ((b"osif_twt_setup_pack_resp_nlmsg\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
    }
    if (twt_add_dialog_additional_params::__bf_get_protection((((&raw mut (*(event)).additional_params)) as *const twt_add_dialog_additional_params))) != 0 {
        attr = (7 as i32);
        if (nla_put_flag(reply_skb, attr)) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put protection flag\0".as_ptr()) as *const u8), ((b"osif_twt_setup_pack_resp_nlmsg\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
    }
    if (twt_add_dialog_additional_params::__bf_get_bcast((((&raw mut (*(event)).additional_params)) as *const twt_add_dialog_additional_params))) != 0 {
        attr = (1 as i32);
        if (nla_put_flag(reply_skb, attr)) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put bcast flag\0".as_ptr()) as *const u8), ((b"osif_twt_setup_pack_resp_nlmsg\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
    }
    if (!((twt_add_dialog_additional_params::__bf_get_info_frame_disabled((((&raw mut (*(event)).additional_params)) as *const twt_add_dialog_additional_params))) != 0)) {
        attr = (14 as i32);
        if (nla_put_flag(reply_skb, attr)) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put twt info enable flag\0".as_ptr()) as *const u8), ((b"osif_twt_setup_pack_resp_nlmsg\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
    }
    if (twt_add_dialog_additional_params::__bf_get_implicit((((&raw mut (*(event)).additional_params)) as *const twt_add_dialog_additional_params))) != 0 {
        attr = (32 as i32);
        if (nla_put_u8(reply_skb, attr, ((twt_add_dialog_additional_params::__bf_get_implicit((((&raw mut (*(event)).additional_params)) as *const twt_add_dialog_additional_params))) as u8))) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: fail to put twt setup implicit param\0".as_ptr()) as *const u8), ((b"osif_twt_setup_pack_resp_nlmsg\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
    }
    if (twt_add_dialog_additional_params::__bf_get_renegotiate((((&raw mut (*(event)).additional_params)) as *const twt_add_dialog_additional_params))) != 0 {
        attr = (31 as i32);
        if (nla_put_u8(reply_skb, attr, ((twt_add_dialog_additional_params::__bf_get_renegotiate((((&raw mut (*(event)).additional_params)) as *const twt_add_dialog_additional_params))) as u8))) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: fail to put twt setup updatable param\0".as_ptr()) as *const u8), ((b"osif_twt_setup_pack_resp_nlmsg\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
    }
    attr = (15 as i32);
    if (nla_put(reply_skb, attr, (6 as i32), (((((&raw mut (((*(event)).params).peer_macaddr).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put mac_addr\0".as_ptr()) as *const u8), ((b"osif_twt_setup_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    nla_nest_end(reply_skb, config_attr);
    return (0 as u32);
}

// source line 511
unsafe extern "C" fn twt_notify_status_to_vendor_twt_status(mut status: u32) -> u32 {
    match ((status) as i128) {
        1 => '__kf_sw_1: {
            return (((23 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((24 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((24 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 532
unsafe extern "C" fn osif_twt_notify_pack_nlmsg(mut reply_skb: *mut sk_buff, mut event: *mut twt_notify_event_param) -> u32 {
    let mut attr: i32 = 0 as i32;
    let mut vendor_status: u32 = 0 as u32;
    let mut twt_op: u32 = 0 as u32;
    if (((*(event)).status) == ((0 as u32))) {
        twt_op = (((9 as i32)) as u32);
    } else {
        twt_op = (((11 as i32)) as u32);
    }
    if (nla_put_u8(reply_skb, (1 as i32), ((twt_op) as u8))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put TWT notify operation\0".as_ptr()) as *const u8), ((b"osif_twt_notify_pack_nlmsg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((*(event)).status) != ((0 as u32))) {
        attr = (3 as i32);
        vendor_status = twt_notify_status_to_vendor_twt_status((*(event)).status);
        if (nla_put_u8(reply_skb, attr, ((vendor_status) as u8))) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put notify status\0".as_ptr()) as *const u8), ((b"osif_twt_notify_pack_nlmsg\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 572
unsafe extern "C" fn osif_twt_teardown_pack_resp_nlmsg(mut reply_skb: *mut sk_buff, mut event: *mut twt_del_dialog_complete_event_param) -> u32 {
    let mut config_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut vendor_status: u32 = 0 as u32;
    let mut attr: i32 = 0 as i32;
    if (nla_put_u8(reply_skb, (1 as i32), (((2 as i32)) as u8))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put TWT operation\0".as_ptr()) as *const u8), ((b"osif_twt_teardown_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    config_attr = nla_nest_start(reply_skb, (2 as i32));
    if (!(!(config_attr).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start error\0".as_ptr()) as *const u8), ((b"osif_twt_teardown_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    attr = (5 as i32);
    if (nla_put_u8(reply_skb, attr, (((*(event)).dialog_id) as u8))) != 0 {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Failed to put dialog_id\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    attr = (11 as i32);
    vendor_status = twt_del_status_to_vendor_twt_status((*(event)).status);
    if (nla_put_u8(reply_skb, attr, ((vendor_status) as u8))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put QCA_WLAN_TWT_TERMINATE\0".as_ptr()) as *const u8), ((b"osif_twt_teardown_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    attr = (15 as i32);
    if (nla_put(reply_skb, attr, (6 as i32), (((((&raw mut ((*(event)).peer_macaddr).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put mac_addr\0".as_ptr()) as *const u8), ((b"osif_twt_teardown_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    nla_nest_end(reply_skb, config_attr);
    return (0 as u32);
}

// source line 626
unsafe extern "C" fn osif_twt_resume_pack_resp_nlmsg(mut reply_skb: *mut sk_buff, mut event: *mut twt_resume_dialog_complete_event_param) -> u32 {
    let mut config_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut vendor_status: i32 = 0 as i32;
    let mut attr: i32 = 0 as i32;
    if (nla_put_u8(reply_skb, (1 as i32), (((4 as i32)) as u8))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put TWT operation\0".as_ptr()) as *const u8), ((b"osif_twt_resume_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    config_attr = nla_nest_start(reply_skb, (2 as i32));
    if (!(!(config_attr).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start error\0".as_ptr()) as *const u8), ((b"osif_twt_resume_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    attr = (3 as i32);
    if (nla_put_u8(reply_skb, attr, (((*(event)).dialog_id) as u8))) != 0 {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Failed to put dialog_id\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    attr = (11 as i32);
    vendor_status = twt_resume_status_to_vendor_twt_status((*(event)).status);
    if (nla_put_u8(reply_skb, attr, ((vendor_status) as u8))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put QCA_WLAN_TWT_RESUME status\0".as_ptr()) as *const u8), ((b"osif_twt_resume_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    attr = (5 as i32);
    if (nla_put(reply_skb, attr, (6 as i32), (((((&raw mut ((*(event)).peer_macaddr).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put mac_addr\0".as_ptr()) as *const u8), ((b"osif_twt_resume_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    nla_nest_end(reply_skb, config_attr);
    return (0 as u32);
}

// source line 679
unsafe extern "C" fn osif_twt_nudge_pack_resp_nlmsg(mut reply_skb: *mut sk_buff, mut event: *mut twt_nudge_dialog_complete_event_param) -> u32 {
    let mut config_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut vendor_status: i32 = 0 as i32;
    let mut attr: i32 = 0 as i32;
    let mut tsf_val: u64 = 0 as u64;
    if (nla_put_u8(reply_skb, (1 as i32), (((5 as i32)) as u8))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put TWT operation\0".as_ptr()) as *const u8), ((b"osif_twt_nudge_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    config_attr = nla_nest_start(reply_skb, (2 as i32));
    if (!(!(config_attr).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start error\0".as_ptr()) as *const u8), ((b"osif_twt_nudge_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    attr = (1 as i32);
    if (nla_put_u8(reply_skb, attr, (((*(event)).dialog_id) as u8))) != 0 {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Failed to put dialog_id\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    tsf_val = (((*(event)).next_twt_tsf_us_hi) as u64);
    tsf_val = ((((tsf_val) << (((32 as i32)) as u32))) | ((((*(event)).next_twt_tsf_us_lo) as u64)));
    if (wlan_cfg80211_nla_put_u64(reply_skb, (5 as i32), tsf_val)) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_params failed to put TSF Value\0".as_ptr()) as *const u8), ((b"osif_twt_nudge_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    attr = (11 as i32);
    vendor_status = twt_nudge_status_to_vendor_twt_status((*(event)).status);
    if (nla_put_u8(reply_skb, attr, ((vendor_status) as u8))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put QCA_WLAN_TWT_NUDGE status\0".as_ptr()) as *const u8), ((b"osif_twt_nudge_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    attr = (4 as i32);
    if (nla_put(reply_skb, attr, (6 as i32), (((((&raw mut ((*(event)).peer_macaddr).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put mac_addr\0".as_ptr()) as *const u8), ((b"osif_twt_nudge_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    nla_nest_end(reply_skb, config_attr);
    return (0 as u32);
}

// source line 734
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_send_get_capabilities_response(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut config_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut reply_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut skb_len: u64 = 0 as u64;
    let mut qdf_status: u32 = 0 as u32;
    let mut connected_band: u32 = 0 as u32;
    let mut peer_cap: u8 = 0 as u8;
    let mut self_cap: u8 = 0 as u8;
    let mut twt_req: bool = false;
    let mut twt_bcast_req: bool = false;
    let mut is_twt_24ghz_allowed: bool = false;
    let mut val: bool = false;
    let mut peer_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut ret: i32 = 0 as i32;
    let mut is_sta_connected: bool = false;
    let mut vdev_id: u8 = 0 as u8;
    let mut min_wake_dur: u32 = 0 as u32;
    let mut max_wake_dur: u32 = 0 as u32;
    let mut min_wake_intvl: u32 = 0 as u32;
    let mut max_wake_intvl: u32 = 0 as u32;
    '__lbl_free_skb: {
        skb_len = (((((16 as u64)) as i32)) as u64);
        qdf_status = (0 as u32);
        peer_cap = (0 as u8);
        self_cap = (0 as u8);
        twt_req = ((0 as i32)) != 0;
        twt_bcast_req = ((0 as i32)) != 0;
        is_twt_24ghz_allowed = ((0 as i32)) != 0;
        min_wake_dur = (0 as u32);
        max_wake_dur = (0 as u32);
        min_wake_intvl = (0 as u32);
        max_wake_intvl = (0 as u32);
        vdev_id = wlan_vdev_get_id(vdev);
        ucfg_twt_cfg_get_requestor(psoc, (((&raw mut (twt_req))) as *mut bool));
        __qdf_trace_noop((((72 as i32)) as u32), ((b"twt_req: %d\0".as_ptr()) as *const u8), ((twt_req) as i32));
        if twt_req {
            { let __old = self_cap; let __nv = (__old | ((((1 as i32)) as u8))); self_cap = __nv; __nv };
        }
        ucfg_twt_cfg_get_bcast_requestor(psoc, (((&raw mut (twt_bcast_req))) as *mut bool));
        __qdf_trace_noop((((72 as i32)) as u32), ((b"twt_bcast_req: %d\0".as_ptr()) as *const u8), ((twt_bcast_req) as i32));
        { let __old = self_cap; let __nv = (__old | ((((if (((twt_bcast_req) as i32)) != 0 { (4 as i32) } else { (0 as i32) })) as u8))); self_cap = __nv; __nv };
        ucfg_twt_cfg_get_flex_sched(psoc, (((&raw mut (val))) as *mut bool));
        __qdf_trace_noop((((72 as i32)) as u32), ((b"flex sched: %d\0".as_ptr()) as *const u8), ((val) as i32));
        if val {
            { let __old = self_cap; let __nv = (__old | ((((8 as i32)) as u8))); self_cap = __nv; __nv };
        }
        is_sta_connected = wlan_cm_is_vdev_connected(vdev);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"is_sta_connected:%d self_cap: 0x%x\0".as_ptr()) as *const u8), ((is_sta_connected) as i32), ((self_cap) as i32));
        if is_sta_connected {
            if wlan_cm_host_roam_in_progress(psoc, vdev_id) {
                __qdf_trace_noop((((72 as i32)) as u32), ((b"vdev_id:%d sta connected, roam in progress\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                return ((((16 as i32)).wrapping_neg()) as u32);
            }
            connected_band = ucfg_cm_get_connected_band(vdev);
            ucfg_twt_cfg_get_24ghz_enabled(psoc, (((&raw mut (val))) as *mut bool));
            if ((((connected_band) == ((((1 as i32)) as u32)))) && ((((val) as i32)) != 0)) {
                is_twt_24ghz_allowed = ((1 as i32)) != 0;
            }
            __qdf_trace_noop((((72 as i32)) as u32), ((b"connected_band:%d val:%d is_twt_24ghz_allowed:%d\0".as_ptr()) as *const u8), connected_band, ((val) as i32), ((is_twt_24ghz_allowed) as i32));
            if (((((twt_req) as i32)) != 0) && ((((is_twt_24ghz_allowed) as i32)) != 0)) {
                { let __old = self_cap; let __nv = (__old | ((((1 as i32)) as u8))); self_cap = __nv; __nv };
            }
            ret = osif_fill_peer_macaddr(vdev, (((&raw mut (peer_mac).bytes)) as *mut u8));
            if (ret) != 0 {
                return (((4 as i32)) as u32);
            }
            qdf_status = ucfg_twt_get_peer_capabilities(psoc, (((&raw mut (peer_mac))) as *mut qdf_mac_addr), (((&raw mut (peer_cap))) as *mut u8));
            if (((0 as u32)) != (qdf_status)) {
                return qdf_status;
            }
            __qdf_trace_noop((((72 as i32)) as u32), ((b"peer_cap: 0x%x\0".as_ptr()) as *const u8), ((peer_cap) as i32));
        }
        ucfg_twt_tgt_caps_get_wake_dur_and_wake_intvl(psoc, (((&raw mut (min_wake_dur))) as *mut u32), (((&raw mut (max_wake_dur))) as *mut u32), (((&raw mut (min_wake_intvl))) as *mut u32), (((&raw mut (max_wake_intvl))) as *mut u32));
        __qdf_trace_noop((((72 as i32)) as u32), ((b"min_wake_dur:%u max_wake_dur:%u min_wake_intvl:%u max_wake_intvl:%u\0".as_ptr()) as *const u8), min_wake_dur, max_wake_dur, min_wake_intvl, max_wake_intvl);
        osif_priv = wlan_vdev_get_ospriv(vdev);
        { let __old = skb_len; let __nv = __old.wrapping_add((((if (((is_sta_connected) as i32)) != 0 { (((((6 as i32)).wrapping_mul(nla_total_size((((2u64)) as i32))))).wrapping_add((((4 as u64)) as i32))) } else { (((((5 as i32)).wrapping_mul(nla_total_size((((2u64)) as i32))))).wrapping_add((((4 as u64)) as i32))) })) as u64)); skb_len = __nv; __nv };
        reply_skb = cfg80211_vendor_cmd_alloc_reply_skb((*((*(osif_priv)).wdev)).wiphy, ((skb_len) as i32));
        if (!(!(reply_skb).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: get_caps alloc reply skb failed\0".as_ptr()) as *const u8), ((b"osif_twt_send_get_capabilities_response\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
        config_attr = nla_nest_start(reply_skb, (2 as i32));
        if (!(!(config_attr).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: nla_nest_start error\0".as_ptr()) as *const u8), ((b"osif_twt_send_get_capabilities_response\0".as_ptr()) as *const u8));
            qdf_status = (((16 as i32)) as u32);
            break '__lbl_free_skb;
        }
        if (nla_put_u16(reply_skb, (2 as i32), ((self_cap) as u16))) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: Failed to fill capabilities\0".as_ptr()) as *const u8), ((b"osif_twt_send_get_capabilities_response\0".as_ptr()) as *const u8));
            qdf_status = (((16 as i32)) as u32);
            break '__lbl_free_skb;
        }
        if (((((is_sta_connected) as i32)) != 0) && ((nla_put_u16(reply_skb, (3 as i32), ((peer_cap) as u16))) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: Failed to fill capabilities\0".as_ptr()) as *const u8), ((b"osif_twt_send_get_capabilities_response\0".as_ptr()) as *const u8));
            qdf_status = (((16 as i32)) as u32);
            break '__lbl_free_skb;
        }
        if (min_wake_intvl) != 0 {
            if (nla_put_u32(reply_skb, (4 as i32), min_wake_intvl)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: Failed to fill min_wake_intvl capabilities\0".as_ptr()) as *const u8), ((b"osif_twt_send_get_capabilities_response\0".as_ptr()) as *const u8));
                qdf_status = (((16 as i32)) as u32);
                break '__lbl_free_skb;
            }
        }
        if (max_wake_intvl) != 0 {
            if (nla_put_u32(reply_skb, (5 as i32), max_wake_intvl)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: Failed to fill max_wake_intvl capabilities\0".as_ptr()) as *const u8), ((b"osif_twt_send_get_capabilities_response\0".as_ptr()) as *const u8));
                qdf_status = (((16 as i32)) as u32);
                break '__lbl_free_skb;
            }
        }
        if (min_wake_dur) != 0 {
            if (nla_put_u32(reply_skb, (6 as i32), min_wake_dur)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: Failed to fill min_wake_duration capabilities\0".as_ptr()) as *const u8), ((b"osif_twt_send_get_capabilities_response\0".as_ptr()) as *const u8));
                qdf_status = (((16 as i32)) as u32);
                break '__lbl_free_skb;
            }
        }
        if (max_wake_dur) != 0 {
            if (nla_put_u32(reply_skb, (7 as i32), max_wake_dur)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: Failed to fill max_wake_duration capabilities\0".as_ptr()) as *const u8), ((b"osif_twt_send_get_capabilities_response\0".as_ptr()) as *const u8));
                qdf_status = (((16 as i32)) as u32);
                break '__lbl_free_skb;
            }
        }
        nla_nest_end(reply_skb, config_attr);
        if (cfg80211_vendor_cmd_reply(reply_skb)) != 0 {
            qdf_status = (((4 as i32)) as u32);
        }
        return qdf_status;
    } // label: free_skb
    kfree_skb(reply_skb);
    return qdf_status;
    0 as u32
}

// source line 921
unsafe extern "C" fn osif_twt_setup_response(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_add_dialog_complete_event) {
    let mut twt_vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut data_len: u64 = 0 as u64;
    let mut status: u32 = 0 as u32;
    let mut additional_params_present: bool = false;
    '__lbl_fail: {
        additional_params_present = ((0 as i32)) != 0;
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((((*(event)).params).vdev_id) as u8), (((94 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"osif_twt_setup_response\0".as_ptr()) as *const u8));
            return;
        }
        osif_priv = wlan_vdev_get_ospriv(vdev);
        if (!(!(osif_priv).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: osif_priv is null\0".as_ptr()) as *const u8), ((b"osif_twt_setup_response\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        wdev = (*(osif_priv)).wdev;
        if (!(!(wdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wireless dev is null\0".as_ptr()) as *const u8), ((b"osif_twt_setup_response\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if ((((*(event)).params).num_additional_twt_params) != ((0 as u32))) {
            additional_params_present = ((1 as i32)) != 0;
        }
        data_len = ((osif_twt_get_setup_event_len(additional_params_present)) as u64);
        twt_vendor_event = cfg80211_vendor_event_alloc((*(wdev)).wiphy, wdev, ((data_len) as i32), (49 as i32), (3264 as u32));
        if (!(!(twt_vendor_event).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: Alloc setup resp skb fail\0".as_ptr()) as *const u8), ((b"osif_twt_setup_response\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        status = osif_twt_setup_pack_resp_nlmsg(twt_vendor_event, event);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to pack nl add dialog response\0".as_ptr()) as *const u8), ((b"osif_twt_setup_response\0".as_ptr()) as *const u8));
            kfree_skb(twt_vendor_event);
            break '__lbl_fail;
        }
        cfg80211_vendor_event(twt_vendor_event, (3264 as u32));
    } // label: fail
    wlan_objmgr_vdev_release_ref(vdev, (((94 as i32)) as u32));
}

// source line 979
unsafe extern "C" fn osif_twt_teardown_response(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_del_dialog_complete_event_param) {
    let mut twt_vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut data_len: u64 = 0 as u64;
    let mut status: u32 = 0 as u32;
    '__lbl_fail: {
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(event)).vdev_id) as u8), (((94 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"osif_twt_teardown_response\0".as_ptr()) as *const u8));
            return;
        }
        osif_priv = wlan_vdev_get_ospriv(vdev);
        if (!(!(osif_priv).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: osif_priv is null\0".as_ptr()) as *const u8), ((b"osif_twt_teardown_response\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        wdev = (*(osif_priv)).wdev;
        if (!(!(wdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wireless dev is null\0".as_ptr()) as *const u8), ((b"osif_twt_teardown_response\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        data_len = ((((osif_twt_get_event_len()).wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)))) as u64);
        { let __old = data_len; let __nv = __old.wrapping_add((((((4 as u64)) as i32)) as u64)); data_len = __nv; __nv };
        twt_vendor_event = cfg80211_vendor_event_alloc((*(wdev)).wiphy, wdev, ((data_len) as i32), (49 as i32), (3264 as u32));
        if (!(!(twt_vendor_event).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: Alloc teardown resp skb fail\0".as_ptr()) as *const u8), ((b"osif_twt_teardown_response\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        status = osif_twt_teardown_pack_resp_nlmsg(twt_vendor_event, event);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to pack nl del dialog response\0".as_ptr()) as *const u8), ((b"osif_twt_teardown_response\0".as_ptr()) as *const u8));
            kfree_skb(twt_vendor_event);
            break '__lbl_fail;
        }
        cfg80211_vendor_event(twt_vendor_event, (3264 as u32));
    } // label: fail
    wlan_objmgr_vdev_release_ref(vdev, (((94 as i32)) as u32));
}

// source line 1033
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_setup_complete_cb(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_add_dialog_complete_event, mut renego_fail: bool) -> u32 {
    let mut vdev_id: u32 = ((*(event)).params).vdev_id;
    __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT: add dialog_id:%d, status:%d vdev_id:%d renego_fail:%d peer mac_addr %pM\0".as_ptr()) as *const u8), ((*(event)).params).dialog_id, ((*(event)).params).status, vdev_id, ((renego_fail) as i32), (((&raw mut (((*(event)).params).peer_macaddr).bytes)) as *mut u8));
    osif_twt_setup_response(psoc, event);
    if renego_fail {
        osif_twt_handle_renego_failure(psoc, event);
    }
    return (0 as u32);
}

// source line 1053
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_teardown_complete_cb(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_del_dialog_complete_event_param) -> u32 {
    let mut vdev_id: u32 = (*(event)).vdev_id;
    __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT: del dialog_id:%d status:%d vdev_id:%d peer mac_addr %pM\0".as_ptr()) as *const u8), (*(event)).dialog_id, (*(event)).status, vdev_id, (((&raw mut ((*(event)).peer_macaddr).bytes)) as *mut u8));
    osif_twt_teardown_response(psoc, event);
    return (0 as u32);
}

// source line 1069
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_resume_complete_cb(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_resume_dialog_complete_event_param) -> u32 {
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u32 = 0 as u32;
    let mut twt_vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut data_len: u64 = 0 as u64;
    let mut status: u32 = 0 as u32;
    '__lbl_fail: {
        vdev_id = (*(event)).vdev_id;
        status = (((16 as i32)) as u32);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(event)).vdev_id) as u8), (((94 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"osif_twt_resume_complete_cb\0".as_ptr()) as *const u8));
            return status;
        }
        osif_priv = wlan_vdev_get_ospriv(vdev);
        if (!(!(osif_priv).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: osif_priv is null\0".as_ptr()) as *const u8), ((b"osif_twt_resume_complete_cb\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        wdev = (*(osif_priv)).wdev;
        if (!(!(wdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wireless dev is null\0".as_ptr()) as *const u8), ((b"osif_twt_resume_complete_cb\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT: resume dialog_id:%d status:%d vdev_id:%d peer macaddr %pM\0".as_ptr()) as *const u8), (*(event)).dialog_id, (*(event)).status, vdev_id, (((&raw mut ((*(event)).peer_macaddr).bytes)) as *mut u8));
        data_len = ((((osif_twt_get_event_len()).wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)))) as u64);
        { let __old = data_len; let __nv = __old.wrapping_add((((((4 as u64)) as i32)) as u64)); data_len = __nv; __nv };
        twt_vendor_event = cfg80211_vendor_event_alloc((*(wdev)).wiphy, wdev, ((data_len) as i32), (49 as i32), (3264 as u32));
        if (!(!(twt_vendor_event).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: Alloc resume resp skb fail\0".as_ptr()) as *const u8), ((b"osif_twt_resume_complete_cb\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        status = osif_twt_resume_pack_resp_nlmsg(twt_vendor_event, event);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to pack nl resume dialog response\0".as_ptr()) as *const u8), ((b"osif_twt_resume_complete_cb\0".as_ptr()) as *const u8));
            kfree_skb(twt_vendor_event);
            break '__lbl_fail;
        }
        cfg80211_vendor_event(twt_vendor_event, (3264 as u32));
    } // label: fail
    wlan_objmgr_vdev_release_ref(vdev, (((94 as i32)) as u32));
    return status;
    0 as u32
}

// source line 1130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_nudge_complete_cb(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_nudge_dialog_complete_event_param) -> u32 {
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u32 = 0 as u32;
    let mut twt_vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut data_len: u64 = 0 as u64;
    let mut status: u32 = 0 as u32;
    '__lbl_fail: {
        vdev_id = (*(event)).vdev_id;
        status = (((16 as i32)) as u32);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(event)).vdev_id) as u8), (((94 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"osif_twt_nudge_complete_cb\0".as_ptr()) as *const u8));
            return status;
        }
        osif_priv = wlan_vdev_get_ospriv(vdev);
        if (!(!(osif_priv).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: osif_priv is null\0".as_ptr()) as *const u8), ((b"osif_twt_nudge_complete_cb\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        wdev = (*(osif_priv)).wdev;
        if (!(!(wdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wireless dev is null\0".as_ptr()) as *const u8), ((b"osif_twt_nudge_complete_cb\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT: nudge dialog_id:%d status:%d vdev_id:%d peer macaddr %pM\0".as_ptr()) as *const u8), (*(event)).dialog_id, (*(event)).status, vdev_id, (((&raw mut ((*(event)).peer_macaddr).bytes)) as *mut u8));
        data_len = ((((((osif_twt_get_event_len()).wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)))).wrapping_add(((nla_total_size((((8u64)) as i32))) as u32)))) as u64);
        { let __old = data_len; let __nv = __old.wrapping_add((((((4 as u64)) as i32)) as u64)); data_len = __nv; __nv };
        twt_vendor_event = cfg80211_vendor_event_alloc((*(wdev)).wiphy, wdev, ((data_len) as i32), (49 as i32), (3264 as u32));
        if (!(!(twt_vendor_event).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: Alloc nudge resp skb fail\0".as_ptr()) as *const u8), ((b"osif_twt_nudge_complete_cb\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        status = osif_twt_nudge_pack_resp_nlmsg(twt_vendor_event, event);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to pack nl add dialog response\0".as_ptr()) as *const u8), ((b"osif_twt_nudge_complete_cb\0".as_ptr()) as *const u8));
            kfree_skb(twt_vendor_event);
            break '__lbl_fail;
        }
        cfg80211_vendor_event(twt_vendor_event, (3264 as u32));
    } // label: fail
    wlan_objmgr_vdev_release_ref(vdev, (((94 as i32)) as u32));
    return status;
    0 as u32
}

// source line 1199
unsafe extern "C" fn osif_twt_get_notify_event_len() -> u32 {
    let mut len: u32 = (0 as u32);
    { let __old = len; let __nv = __old.wrapping_add((((((16 as u64)) as i32)) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    return len;
}

// source line 1215
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_notify_complete_cb(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_notify_event_param) -> u32 {
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    let mut twt_vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut data_len: u64 = 0 as u64;
    let mut status: u32 = 0 as u32;
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_end: {
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(event)).vdev_id) as u8), (((94 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"osif_twt_notify_complete_cb\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        osif_priv = wlan_vdev_get_ospriv(vdev);
        if (!(!(osif_priv).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: osif_priv is null\0".as_ptr()) as *const u8), ((b"osif_twt_notify_complete_cb\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_end;
        }
        wdev = (*(osif_priv)).wdev;
        if (!(!(wdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wireless dev is null\0".as_ptr()) as *const u8), ((b"osif_twt_notify_complete_cb\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_end;
        }
        data_len = ((osif_twt_get_notify_event_len()) as u64);
        { let __old = data_len; let __nv = __old.wrapping_add((((((4 as u64)) as i32)) as u64)); data_len = __nv; __nv };
        twt_vendor_event = cfg80211_vendor_event_alloc((*(wdev)).wiphy, wdev, ((data_len) as i32), (49 as i32), (3264 as u32));
        if (!(!(twt_vendor_event).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Notify skb alloc failed\0".as_ptr()) as *const u8), ((b"osif_twt_notify_complete_cb\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_end;
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT: twt Notify vdev_id: %d, status: %d\0".as_ptr()) as *const u8), (*(event)).vdev_id, (*(event)).status);
        status = osif_twt_notify_pack_nlmsg(twt_vendor_event, event);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to pack nl notify event\0".as_ptr()) as *const u8), ((b"osif_twt_notify_complete_cb\0".as_ptr()) as *const u8));
            kfree_skb(twt_vendor_event);
            status = (((4 as i32)) as u32);
            break '__lbl_end;
        }
        cfg80211_vendor_event(twt_vendor_event, (3264 as u32));
        status = (0 as u32);
    } // label: end
    wlan_objmgr_vdev_release_ref(vdev, (((94 as i32)) as u32));
    return status;
    0 as u32
}

// source line 1287
unsafe extern "C" fn twt_pause_status_to_vendor_twt_status(mut status: u32) -> i32 {
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            return (0 as i32);
        },
        1 => '__kf_sw_1: {
            return (4 as i32);
        },
        2 => '__kf_sw_1: {
            return (6 as i32);
        },
        3 => '__kf_sw_1: {
            return (3 as i32);
        },
        7 => '__kf_sw_1: {
            return (13 as i32);
        },
        4 => '__kf_sw_1: {
            return (8 as i32);
        },
        5 => '__kf_sw_1: {
            return (9 as i32);
        },
        6 => '__kf_sw_1: {
            return (12 as i32);
        },
        8 => '__kf_sw_1: {
            return (20 as i32);
        },
        9 => '__kf_sw_1: {
            return (19 as i32);
        },
        _ => '__kf_sw_1: {
            return (12 as i32);
        },
    }
    0 as i32
}

// source line 1324
unsafe extern "C" fn osif_twt_pause_pack_resp_nlmsg(mut reply_skb: *mut sk_buff, mut event: *mut twt_pause_dialog_complete_event_param) -> u32 {
    let mut config_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut vendor_status: i32 = 0 as i32;
    let mut attr: i32 = 0 as i32;
    if (nla_put_u8(reply_skb, (1 as i32), (((3 as i32)) as u8))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put TWT operation\0".as_ptr()) as *const u8), ((b"osif_twt_pause_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    config_attr = nla_nest_start(reply_skb, (2 as i32));
    if (!(!(config_attr).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start error\0".as_ptr()) as *const u8), ((b"osif_twt_pause_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    attr = (5 as i32);
    if (nla_put_u8(reply_skb, attr, (((*(event)).dialog_id) as u8))) != 0 {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Failed to put dialog_id\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    attr = (11 as i32);
    vendor_status = twt_pause_status_to_vendor_twt_status((*(event)).status);
    if (nla_put_u8(reply_skb, attr, ((vendor_status) as u8))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put QCA_WLAN_TWT_PAUSE status\0".as_ptr()) as *const u8), ((b"osif_twt_pause_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    attr = (15 as i32);
    if (nla_put(reply_skb, attr, (6 as i32), (((((&raw mut ((*(event)).peer_macaddr).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put mac_addr\0".as_ptr()) as *const u8), ((b"osif_twt_pause_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    nla_nest_end(reply_skb, config_attr);
    return (0 as u32);
}

// source line 1369
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_pause_complete_cb(mut psoc: *mut wlan_objmgr_psoc, mut event: *mut twt_pause_dialog_complete_event_param) -> u32 {
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u32 = 0 as u32;
    let mut twt_vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut data_len: u64 = 0 as u64;
    let mut status: u32 = 0 as u32;
    '__lbl_fail: {
        vdev_id = (*(event)).vdev_id;
        status = (((16 as i32)) as u32);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(event)).vdev_id) as u8), (((94 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"osif_twt_pause_complete_cb\0".as_ptr()) as *const u8));
            return status;
        }
        osif_priv = wlan_vdev_get_ospriv(vdev);
        if (!(!(osif_priv).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: osif_priv is null\0".as_ptr()) as *const u8), ((b"osif_twt_pause_complete_cb\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        wdev = (*(osif_priv)).wdev;
        if (!(!(wdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wireless dev is null\0".as_ptr()) as *const u8), ((b"osif_twt_pause_complete_cb\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"TWT: pause dialog_id:%d status:%d vdev_id:%d peer macaddr %pM\0".as_ptr()) as *const u8), (*(event)).dialog_id, (*(event)).status, vdev_id, (((&raw mut ((*(event)).peer_macaddr).bytes)) as *mut u8));
        data_len = ((((osif_twt_get_event_len()).wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)))) as u64);
        { let __old = data_len; let __nv = __old.wrapping_add((((((4 as u64)) as i32)) as u64)); data_len = __nv; __nv };
        twt_vendor_event = cfg80211_vendor_event_alloc((*(wdev)).wiphy, wdev, ((data_len) as i32), (49 as i32), (3264 as u32));
        if (!(!(twt_vendor_event).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT: Alloc pause resp skb fail\0".as_ptr()) as *const u8), ((b"osif_twt_pause_complete_cb\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        status = osif_twt_pause_pack_resp_nlmsg(twt_vendor_event, event);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to pack nl add dialog response\0".as_ptr()) as *const u8), ((b"osif_twt_pause_complete_cb\0".as_ptr()) as *const u8));
            kfree_skb(twt_vendor_event);
            break '__lbl_fail;
        }
        cfg80211_vendor_event(twt_vendor_event, (3264 as u32));
    } // label: fail
    wlan_objmgr_vdev_release_ref(vdev, (((94 as i32)) as u32));
    return status;
    0 as u32
}

// source line 1431
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_ack_complete_cb(mut psoc: *mut wlan_objmgr_psoc, mut params: *mut twt_ack_complete_event_param, mut context: *mut core::ffi::c_void) -> u32 {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut status_priv: *mut twt_ack_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_ack_context);
    request = osif_request_get(context);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: obsolete request\0".as_ptr()) as *const u8), ((b"osif_twt_ack_complete_cb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status_priv = ((osif_request_priv(request)) as *mut twt_ack_context);
    if (!(!(status_priv).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: obsolete status_priv\0".as_ptr()) as *const u8), ((b"osif_twt_ack_complete_cb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((*(status_priv)).twt_cmd_ack) == ((*(params)).twt_cmd_ack)) {
        (*(status_priv)).vdev_id = (*(params)).vdev_id;
        qdf_copy_macaddr((((&raw mut (*(status_priv)).peer_macaddr)) as *mut qdf_mac_addr), (((((&raw mut (*(params)).peer_macaddr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        (*(status_priv)).dialog_id = (*(params)).dialog_id;
        (*(status_priv)).status = (*(params)).status;
        osif_request_complete(request);
    } else {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid TWT ack. Expected cmd: %d Actual cmd: %d\0".as_ptr()) as *const u8), ((b"osif_twt_ack_complete_cb\0".as_ptr()) as *const u8), (*(status_priv)).twt_cmd_ack, (*(params)).twt_cmd_ack);
    }
    osif_request_put(request);
    return (0 as u32);
}

// source line 1467
unsafe extern "C" fn osif_get_session_wake_duration(mut vdev: *mut wlan_objmgr_vdev, mut dialog_id: u32, mut peer_macaddr: *mut qdf_mac_addr) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut params: twt_session_stats_info = { let mut __init: twt_session_stats_info = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut num_twt_session: i32 = (0 as i32);
    psoc = wlan_vdev_get_psoc(vdev);
    (params).dialog_id = dialog_id;
    qdf_copy_macaddr((((&raw mut (params).peer_mac)) as *mut qdf_mac_addr), ((peer_macaddr) as *const qdf_mac_addr));
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Get_params peer mac_addr %pM\0".as_ptr()) as *const u8), (((&raw mut ((params).peer_mac).bytes)) as *mut u8));
    num_twt_session = ucfg_cp_stats_twt_get_peer_session_params(psoc, (((&raw mut (params))) as *mut twt_session_stats_info));
    if (num_twt_session) != 0 {
        return (params).wake_dura_us;
    }
    return (0 as u32);
}

// source line 1491
unsafe extern "C" fn twt_get_stats_status_to_vendor_twt_status(mut status: u32) -> i32 {
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            return (0 as i32);
        },
        1 => '__kf_sw_1: {
            return (4 as i32);
        },
        2 => '__kf_sw_1: {
            return (6 as i32);
        },
        _ => '__kf_sw_1: {
            return (12 as i32);
        },
    }
    0 as i32
}

// source line 1515
unsafe extern "C" fn osif_twt_pack_get_stats_resp_nlmsg(mut vdev: *mut wlan_objmgr_vdev, mut reply_skb: *mut sk_buff, mut params: *mut twt_infra_cp_stats_event, mut num_session_stats: u32) -> u32 {
    let mut config_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut nla_params: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut i: i32 = 0 as i32;
    let mut attr: i32 = 0 as i32;
    let mut vendor_status: i32 = 0 as i32;
    let mut duration: u32 = 0 as u32;
    config_attr = nla_nest_start(reply_skb, (2 as i32));
    if (!(!(config_attr).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_params nla_nest_start error\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_stats_resp_nlmsg\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_session_stats))) { break '__kf_loop_1; }
            nla_params = nla_nest_start(reply_skb, i);
            if (!(!(nla_params).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_stats nla_nest_start error\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_stats_resp_nlmsg\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            attr = (2 as i32);
            if (nla_put(reply_skb, attr, (6 as i32), (((((&raw mut (((*(params).wrapping_offset((i) as isize))).peer_macaddr).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_stats failed to put mac_addr\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_stats_resp_nlmsg\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            __qdf_trace_noop((((72 as i32)) as u32), ((b"get_stats peer mac_addr %pM\0".as_ptr()) as *const u8), (((&raw mut (((*(params).wrapping_offset((i) as isize))).peer_macaddr).bytes)) as *mut u8));
            attr = (1 as i32);
            if (nla_put_u8(reply_skb, attr, ((((*(params).wrapping_offset((i) as isize))).dialog_id) as u8))) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_stats failed to put dialog_id\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_stats_resp_nlmsg\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            duration = osif_get_session_wake_duration(vdev, ((*(params).wrapping_offset((i) as isize))).dialog_id, (((&raw mut ((*(params).wrapping_offset((i) as isize))).peer_macaddr)) as *mut qdf_mac_addr));
            attr = (3 as i32);
            if (nla_put_u32(reply_skb, attr, duration)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_params failed to put Wake duration\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_stats_resp_nlmsg\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            __qdf_trace_noop((((72 as i32)) as u32), ((b"dialog_id %d wake duration %d num sp cycles %d\0".as_ptr()) as *const u8), ((*(params).wrapping_offset((i) as isize))).dialog_id, duration, ((*(params).wrapping_offset((i) as isize))).num_sp_cycles);
            attr = (5 as i32);
            if (nla_put_u32(reply_skb, attr, ((*(params).wrapping_offset((i) as isize))).num_sp_cycles)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_params failed to put num_sp_cycles\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_stats_resp_nlmsg\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            attr = (4 as i32);
            if (nla_put_u32(reply_skb, attr, ((*(params).wrapping_offset((i) as isize))).avg_sp_dur_us)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_params failed to put avg_sp_dur_us\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_stats_resp_nlmsg\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            attr = (6 as i32);
            if (nla_put_u32(reply_skb, attr, ((*(params).wrapping_offset((i) as isize))).min_sp_dur_us)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_params failed to put min_sp_dur_us\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_stats_resp_nlmsg\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            attr = (7 as i32);
            if (nla_put_u32(reply_skb, attr, ((*(params).wrapping_offset((i) as isize))).max_sp_dur_us)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_params failed to put max_sp_dur_us\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_stats_resp_nlmsg\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            attr = (8 as i32);
            if (nla_put_u32(reply_skb, attr, ((*(params).wrapping_offset((i) as isize))).tx_mpdu_per_sp)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_params failed to put tx_mpdu_per_sp\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_stats_resp_nlmsg\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            attr = (9 as i32);
            if (nla_put_u32(reply_skb, attr, ((*(params).wrapping_offset((i) as isize))).rx_mpdu_per_sp)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_params failed to put rx_mpdu_per_sp\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_stats_resp_nlmsg\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            attr = (10 as i32);
            if (nla_put_u32(reply_skb, attr, ((*(params).wrapping_offset((i) as isize))).tx_bytes_per_sp)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_params failed to put tx_bytes_per_sp\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_stats_resp_nlmsg\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            attr = (11 as i32);
            if (nla_put_u32(reply_skb, attr, ((*(params).wrapping_offset((i) as isize))).rx_bytes_per_sp)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_params failed to put rx_bytes_per_sp\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_stats_resp_nlmsg\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            attr = (12 as i32);
            vendor_status = twt_get_stats_status_to_vendor_twt_status(((*(params).wrapping_offset((i) as isize))).status);
            if (nla_put_u32(reply_skb, attr, ((vendor_status) as u32))) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_params failed to put status\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_stats_resp_nlmsg\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            attr = (13 as i32);
            if (nla_put_u32(reply_skb, attr, ((*(params).wrapping_offset((i) as isize))).avg_eosp_sp_dur_us)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_params failed to put avg_eosp_sp_dur_us\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_stats_resp_nlmsg\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            attr = (14 as i32);
            if (nla_put_u32(reply_skb, attr, ((*(params).wrapping_offset((i) as isize))).eosp_sp_count)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_params failed to put eosp_sp_count\0".as_ptr()) as *const u8), ((b"osif_twt_pack_get_stats_resp_nlmsg\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            nla_nest_end(reply_skb, nla_params);
        }
    }
    nla_nest_end(reply_skb, config_attr);
    return (0 as u32);
}

// source line 1652
unsafe extern "C" fn osif_get_twt_get_stats_event_len() -> u32 {
    let mut len: u32 = (0 as u32);
    { let __old = len; let __nv = __old.wrapping_add((((((16 as u64)) as i32)) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    return len;
}

// source line 1667
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_twt_get_stats_response(mut vdev: *mut wlan_objmgr_vdev, mut params: *mut twt_infra_cp_stats_event, mut num_session_stats: u32) -> u32 {
    let mut skb_len: i32 = 0 as i32;
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    let mut status: u32 = (((4 as i32)) as u32);
    let mut reply_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut ret: i32 = 0 as i32;
    osif_priv = wlan_vdev_get_ospriv(vdev);
    if (!(!(osif_priv).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: osif_priv is null\0".as_ptr()) as *const u8), ((b"osif_twt_get_stats_response\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wdev = (*(osif_priv)).wdev;
    if (!(!(wdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wireless dev is null\0".as_ptr()) as *const u8), ((b"osif_twt_get_stats_response\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    skb_len = ((osif_get_twt_get_stats_event_len()) as i32);
    reply_skb = cfg80211_vendor_cmd_alloc_reply_skb((*(wdev)).wiphy, skb_len);
    if (!(!(reply_skb).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get stats - alloc reply_skb failed\0".as_ptr()) as *const u8), ((b"osif_twt_get_stats_response\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    status = osif_twt_pack_get_stats_resp_nlmsg(vdev, reply_skb, params, num_session_stats);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get stats - Failed to pack nl response\0".as_ptr()) as *const u8), ((b"osif_twt_get_stats_response\0".as_ptr()) as *const u8));
        kfree_skb(reply_skb);
        return ((qdf_status_to_os_return(status)) as u32);
    }
    ret = cfg80211_vendor_cmd_reply(reply_skb);
    return qdf_status_from_os_return(ret);
}

