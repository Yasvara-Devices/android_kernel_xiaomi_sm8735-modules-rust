// ===========================================================================
// LAYER 1: Module Core Logic — wlan_nlink_srv
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/utils/nlink/src/wlan_nlink_srv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_nl_srv_bcast: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad nl_srv_bcast ; .previous");

// source line 275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cld80211_oem_send_reply(mut msg: *mut sk_buff, mut hdr: *mut core::ffi::c_void, mut nest: *mut nlattr, mut flags: i32) {
    let mut cld80211_fam: *mut genl_family = cld80211_get_genl_family();
    nla_nest_end(msg, nest);
    genlmsg_end(msg, hdr);
    genlmsg_multicast_netns(((cld80211_fam) as *const genl_family), (((&raw mut (init_net))) as *mut net), msg, (0 as u32), (((6 as i32)) as u32), ((flags) as u32));
}

// source line 288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cld80211_oem_rsp_alloc_skb(mut portid: u32, mut hdr: *mut *mut core::ffi::c_void, mut nest: *mut *mut nlattr, mut flags: *mut i32) -> *mut sk_buff {
    let mut msg: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut _flags: u64 = 0 as u64;
    '__lbl_nla_put_failure: {
        if (((((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0) || (((({ let mut _flags: u64 = 0 as u64;
{
    (1 as i32);
    _flags = arch_local_save_flags();
}
{ (1 as i32);
arch_irqs_disabled_flags(_flags) } }) as i32)) != 0))) || (((preempt_count()) != ((0 as i32))))) {
            (*(flags)) = (((2080 as u32)) as i32);
        }
        msg = nlmsg_new((7856 as u64), (((*(flags))) as u32));
        if (!(!(msg).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"nlmsg malloc fails\0".as_ptr()) as *const u8));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        }
        (*(hdr)) = nl80211hdr_put(msg, portid, (0 as u32), (*(flags)), (((25 as i32)) as u8));
        if (((*(hdr))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"nl80211 hdr put failed\0".as_ptr()) as *const u8));
            break '__lbl_nla_put_failure;
        }
        (*(nest)) = nla_nest_start(msg, (1 as i32));
        if (((*(nest))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"nla_nest_start failed\0".as_ptr()) as *const u8));
            break '__lbl_nla_put_failure;
        }
        return msg;
    } // label: nla_put_failure
    genlmsg_cancel(msg, (*(hdr)));
    nlmsg_free(msg);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)
}

// source line 324
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nl_srv_init(mut wiphy: *mut core::ffi::c_void, mut proto: i32) -> i32 {
    return (0 as i32);
}

// source line 329
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nl_srv_exit() {
}

// source line 333
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nl_srv_is_initialized() -> i32 {
    return (0 as i32);
}

// source line 339
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nl_srv_register(mut msg_type: u32, mut msg_handler: Option<unsafe extern "C" fn(*mut sk_buff) -> i32>) -> i32 {
    return (0 as i32);
}

// source line 344
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nl_srv_unregister(mut msg_type: u32, mut msg_handler: Option<unsafe extern "C" fn(*mut sk_buff) -> i32>) -> i32 {
    return (0 as i32);
}

// source line 349
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nl80211hdr_put(mut skb: *mut sk_buff, mut portid: u32, mut seq: u32, mut flags: i32, mut cmd: u8) -> *mut core::ffi::c_void {
    let mut cld80211_fam: *mut genl_family = cld80211_get_genl_family();
    return genlmsg_put(skb, portid, seq, ((cld80211_fam) as *const genl_family), flags, cmd);
}

// source line 371
unsafe extern "C" fn cld80211_fill_data(mut msg: *mut sk_buff, mut portid: u32, mut seq: u32, mut flags: i32, mut cmd: u8, mut buf: *mut u8, mut len: i32) -> i32 {
    let mut hdr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut nest: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    '__lbl_nla_put_failure: {
        hdr = nl80211hdr_put(msg, portid, seq, flags, cmd);
        if (!(!(hdr).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"nl80211 hdr put failed\0".as_ptr()) as *const u8));
            return ((1 as i32)).wrapping_neg();
        }
        nest = nla_nest_start(msg, (1 as i32));
        if (!(!(nest).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"nla_nest_start failed\0".as_ptr()) as *const u8));
            break '__lbl_nla_put_failure;
        }
        if (nla_put(msg, (2 as i32), len, ((buf) as *const core::ffi::c_void))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"nla_put failed\0".as_ptr()) as *const u8));
            break '__lbl_nla_put_failure;
        }
        nla_nest_end(msg, nest);
        genlmsg_end(msg, hdr);
        return (0 as i32);
    } // label: nla_put_failure
    genlmsg_cancel(msg, hdr);
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 419
unsafe extern "C" fn send_msg_to_cld80211(mut mcgroup_id: i32, mut pid: i32, mut app_id: i32, mut buf: *mut u8, mut len: i32) -> i32 {
    let mut msg: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cld80211_fam: *mut genl_family = cld80211_get_genl_family();
    let mut status: i32 = 0 as i32;
    let mut flags: i32 = (((3264 as u32)) as i32);
    if (((((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0) || (((({ let mut _flags: u64 = 0 as u64;
{
    (1 as i32);
    _flags = arch_local_save_flags();
}
{ (1 as i32);
arch_irqs_disabled_flags(_flags) } }) as i32)) != 0))) || (((preempt_count()) != ((0 as i32))))) {
        flags = (((2080 as u32)) as i32);
    }
    if ((((len) as u64)) > ((3760 as u64))) {
        if ((((len) as u64)) > ((7856 as u64))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"buf size:%d if more than max size: %d\0".as_ptr()) as *const u8), len, (((7856 as u64)) as i32));
            return ((12 as i32)).wrapping_neg();
        }
        msg = nlmsg_new((7856 as u64), ((flags) as u32));
    } else {
        msg = nlmsg_new((3760 as u64), ((flags) as u32));
    }
    if (!(!(msg).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"nlmsg malloc fails\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    status = cld80211_fill_data(msg, ((pid) as u32), (0 as u32), (0 as i32), ((app_id) as u8), buf, len);
    if (status) != 0 {
        nlmsg_free(msg);
        return ((1 as i32)).wrapping_neg();
    }
    return genlmsg_multicast_netns(((cld80211_fam) as *const genl_family), (((&raw mut (init_net))) as *mut net), msg, (0 as u32), ((mcgroup_id) as u32), ((flags) as u32));
}

// source line 468
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nl_srv_bcast(mut skb: *mut sk_buff, mut mcgroup_id: i32, mut app_id: i32) -> i32 {
    let mut nlh: *mut nlmsghdr = (((*(skb)).data) as *mut nlmsghdr);
    let mut msg: *mut core::ffi::c_void = (((((nlh) as *mut u8)).wrapping_offset(((((16 as u64)) as i32)) as isize)) as *mut core::ffi::c_void);
    let mut msg_len: u32 = ((nlmsg_len(((nlh) as *const nlmsghdr))) as u32);
    let mut status: i32 = send_msg_to_cld80211(mcgroup_id, (0 as i32), app_id, ((msg) as *mut u8), ((msg_len) as i32));
    if (status) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send msg to cld80211 fails for app id %d\0".as_ptr()) as *const u8), ((b"nl_srv_bcast\0".as_ptr()) as *const u8), app_id);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        consume_skb(skb);
        return status;
    }
    consume_skb(skb);
    return (0 as i32);
}

// source line 504
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nl_srv_ucast(mut skb: *mut sk_buff, mut dst_pid: i32, mut flag: i32, mut app_id: i32, mut mcgroup_id: i32) -> i32 {
    let mut nlh: *mut nlmsghdr = (((*(skb)).data) as *mut nlmsghdr);
    let mut msg: *mut core::ffi::c_void = (((((nlh) as *mut u8)).wrapping_offset(((((16 as u64)) as i32)) as isize)) as *mut core::ffi::c_void);
    let mut msg_len: u32 = ((nlmsg_len(((nlh) as *const nlmsghdr))) as u32);
    let mut status: i32 = send_msg_to_cld80211(mcgroup_id, dst_pid, app_id, ((msg) as *mut u8), ((msg_len) as i32));
    if (status) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"send msg to cld80211 fails for app id %d\0".as_ptr()) as *const u8), app_id);
        consume_skb(skb);
        return ((1 as i32)).wrapping_neg();
    }
    consume_skb(skb);
    return (0 as i32);
}

// source line 834
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nl_srv_ucast_oem(mut skb: *mut sk_buff, mut dst_pid: i32, mut flag: i32) {
    nl_srv_ucast(skb, dst_pid, flag, (25 as i32), (6 as i32));
}

