// ===========================================================================
// LAYER 1: Module Core Logic — wlan_ptt_sock_svc
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/utils/ptt/src/wlan_ptt_sock_svc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 79
unsafe extern "C" fn nl_srv_ucast_ptt(mut skb: *mut sk_buff, mut dst_pid: i32, mut flag: i32) -> i32 {
    return nl_srv_ucast(skb, dst_pid, flag, (17 as i32), (4 as i32));
}

// source line 98
unsafe extern "C" fn nl_srv_bcast_ptt(mut skb: *mut sk_buff) -> i32 {
    return nl_srv_bcast(skb, (4 as i32), (17 as i32));
}

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ptt_sock_send_msg_to_app(mut wmsg: *mut sAniHdr, mut radio: i32, mut src_mod: i32, mut pid: i32) -> i32 {
    let mut err: i32 = ((1 as i32)).wrapping_neg();
    let mut payload_len: i32 = 0 as i32;
    let mut tot_msg_len: i32 = 0 as i32;
    let mut wnl: *mut sAniNlMsg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sAniNlMsg);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nlh: *mut nlmsghdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlmsghdr);
    let mut wmsg_length: i32 = ((((((__fswab16((*(wmsg)).length)) as i32)) as u16)) as i32);
    static mut nlmsg_seq: i32 = 0 as i32;
    if ((((radio) < ((0 as i32)))) || (((radio) > ((3 as i32))))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid radio id [%d]\n\0".as_ptr()) as *const u8), ((b"ptt_sock_send_msg_to_app\0".as_ptr()) as *const u8), radio);
        return ((22 as i32)).wrapping_neg();
    }
    payload_len = ((((((((wmsg_length) as u64)).wrapping_add((4u64)))).wrapping_add((4u64)))) as i32);
    tot_msg_len = ((((((((((((payload_len).wrapping_add((((16 as u64)) as i32)))) as u32)).wrapping_add((4 as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((!((3 as u32)))))) as i32);
    skb = dev_alloc_skb(((tot_msg_len) as u32));
    if (!(!(skb).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dev_alloc_skb() failed for msg size[%d]\n\0".as_ptr()) as *const u8), ((b"ptt_sock_send_msg_to_app\0".as_ptr()) as *const u8), tot_msg_len);
        return ((12 as i32)).wrapping_neg();
    }
    nlh = nlmsg_put(skb, ((pid) as u32), (({ let __old = nlmsg_seq; let __nv = (__old).wrapping_add(1); nlmsg_seq = __nv; __old }) as u32), src_mod, payload_len, (1 as i32));
    if (!(!(nlh).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nlmsg_put() failed for msg size[%d]\n\0".as_ptr()) as *const u8), ((b"ptt_sock_send_msg_to_app\0".as_ptr()) as *const u8), tot_msg_len);
        kfree_skb(skb);
        return ((12 as i32)).wrapping_neg();
    }
    wnl = ((nlh) as *mut sAniNlMsg);
    (*(wnl)).radio = radio;
    memcpy((((nlmsg_data(((nlh) as *const nlmsghdr))) as *mut u8).wrapping_offset(((4u64)) as isize) as *mut core::ffi::c_void), ((wmsg) as *const core::ffi::c_void), ((wmsg_length) as u64));
    if ((pid) != (((1 as i32)).wrapping_neg())) {
        err = nl_srv_ucast_ptt(skb, pid, (64 as i32));
    } else {
        err = nl_srv_bcast_ptt(skb);
    }
    if ((((err) < ((0 as i32)))) && (((err) != (((3 as i32)).wrapping_neg())))) {
        qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s:Failed sending Msg Type [0x%X] to pid[%d]\n\0".as_ptr()) as *const u8), ((b"ptt_sock_send_msg_to_app\0".as_ptr()) as *const u8), ((((((__fswab16((*(wmsg)).r#type)) as i32)) as u16)) as i32), pid);
    }
    return err;
}

// source line 187
unsafe extern "C" fn ptt_cmd_handler(mut data: *const core::ffi::c_void, mut data_len: i32, mut ctx: *mut core::ffi::c_void, mut pid: i32) {
    let mut length: u16 = 0 as u16;
    let mut payload: *mut sptt_app_reg_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sptt_app_reg_req);
    let mut tb: [*mut nlattr; 7] = core::mem::zeroed::<[*mut nlattr; 7]>();
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (6 as i32), ((data) as *const nlattr), data_len, (core::ptr::null_mut::<core::ffi::c_void>() as *const nla_policy))) != 0 {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Invalid ATTR\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"attr ATTR_DATA failed\0".as_ptr()) as *const u8));
        return;
    }
    if ((((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as u64)) < ((8u64))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:attr length check fails\n\0".as_ptr()) as *const u8), ((b"ptt_cmd_handler\0".as_ptr()) as *const u8));
        return;
    }
    payload = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as *mut sptt_app_reg_req);
    length = ((((__fswab16(((*(payload)).wmsg).length)) as i32)) as u16);
    if (((((((((((!((0 as u32)))) as u16)) as i32)).wrapping_sub(((length) as i32)))) as u64)) < ((8 as u64))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"u16 overflow length %d %zu %zu\0".as_ptr()) as *const u8), ((length) as i32), (4u64), (4u64));
        return;
    }
    if ((((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as u64)) < (((((((length) as u64)).wrapping_add((4u64)))).wrapping_add((4u64))))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"ATTR_DATA len check failed\0".as_ptr()) as *const u8));
        return;
    }
    match ((((((*(payload)).wmsg).r#type) as i32)) as i128) {
        1 => '__kf_sw_1: {
            ptt_sock_send_msg_to_app((((&raw mut (*(payload)).wmsg)) as *mut sAniHdr), (*(payload)).radio, (17 as i32), pid);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"Unknown msg type %d\0".as_ptr()) as *const u8), ((((*(payload)).wmsg).r#type) as i32));
            break '__kf_sw_1;
        },
    }
}

// source line 244
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ptt_sock_activate_svc() {
    register_cld_cmd_cb((((17 as i32)) as u8), Some(ptt_cmd_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    register_cld_cmd_cb((((23 as i32)) as u8), Some(ptt_cmd_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 250
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ptt_sock_deactivate_svc() {
    deregister_cld_cmd_cb((((23 as i32)) as u8));
    deregister_cld_cmd_cb((((17 as i32)) as u8));
}

