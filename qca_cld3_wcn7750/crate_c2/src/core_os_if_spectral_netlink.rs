// ===========================================================================
// LAYER 1: Module Core Logic — os_if_spectral_netlink
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/spectral/src/os_if_spectral_netlink.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_os_if_spectral_netlink_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad os_if_spectral_netlink_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_os_if_spectral_netlink_deinit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad os_if_spectral_netlink_deinit ; .previous");

// source line 45
#[inline(always)]
unsafe extern "C" fn os_if_spectral_remove_nbuf_debug_entry(mut nbuf: *mut sk_buff) {
    qdf_nbuf_count_dec(nbuf);
    qdf_net_buf_debug_release_skb(nbuf);
}

// source line 65
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_spectral_nl_data_ready(mut skb: *mut sk_buff) {
    __qdf_trace_noop((((86 as i32)) as u32), ((b"%d\0".as_ptr()) as *const u8), (67 as i32));
}

// source line 238
unsafe extern "C" fn os_if_spectral_init_nl(mut pdev: *mut wlan_objmgr_pdev) -> i32 {
    return (0 as i32);
}

// source line 244
unsafe extern "C" fn os_if_spectral_destroy_netlink(mut pdev: *mut wlan_objmgr_pdev) -> i32 {
    return (0 as i32);
}

// source line 251
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_spectral_prep_skb(mut pdev: *mut wlan_objmgr_pdev, mut smsg_type: u32, mut buf_type: u32) -> *mut core::ffi::c_void {
    let mut ps: *mut pdev_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_spectral);
    let mut spectral_nlh: *mut nlmsghdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlmsghdr);
    let mut buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL!\0".as_ptr()) as *const u8), ((b"os_if_spectral_prep_skb\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if ((smsg_type) >= ((((3 as i32)) as u32))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral message type %u\0".as_ptr()) as *const u8), ((b"os_if_spectral_prep_skb\0".as_ptr()) as *const u8), smsg_type);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if ((buf_type) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral message buffer type %u\0".as_ptr()) as *const u8), ((b"os_if_spectral_prep_skb\0".as_ptr()) as *const u8), buf_type);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    ps = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((19 as i32)) as u32))) as *mut pdev_spectral);
    if (!(!(ps).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV SPECTRAL object is NULL!\0".as_ptr()) as *const u8), ((b"os_if_spectral_prep_skb\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if ((buf_type) == ((0 as u32))) {
        {
            if (!((!(!((*((((&raw mut (*(ps)).skb)) as *mut *mut sk_buff)).wrapping_offset((smsg_type) as isize))).is_null())))) {
            }
        }
        (*((((&raw mut (*(ps)).skb)) as *mut *mut sk_buff)).wrapping_offset((smsg_type) as isize)) = qdf_nbuf_alloc_fl((core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device), (((3028 as i32)) as u64), (0 as i32), (0 as i32), (0 as i32), ((b"os_if_spectral_prep_skb\0".as_ptr()) as *const u8), (((287 as i32)) as u32));
        if (!(!((*((((&raw mut (*(ps)).skb)) as *mut *mut sk_buff)).wrapping_offset((smsg_type) as isize))).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: alloc skb (len=%u, msg_type=%u) failed\0".as_ptr()) as *const u8), ((b"os_if_spectral_prep_skb\0".as_ptr()) as *const u8), (3028 as i32), smsg_type);
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        qdf_nbuf_put_tail((*((((&raw mut (*(ps)).skb)) as *mut *mut sk_buff)).wrapping_offset((smsg_type) as isize)), (((3028 as i32)) as u64));
        spectral_nlh = (((*((*((((&raw mut (*(ps)).skb)) as *mut *mut sk_buff)).wrapping_offset((smsg_type) as isize)))).data) as *mut nlmsghdr);
        qdf_mem_zero(((spectral_nlh) as *mut core::ffi::c_void), (((16u64)) as u32));
        (*(spectral_nlh)).nlmsg_len = (((1792 as u64)) as u32);
        (*(spectral_nlh)).nlmsg_pid = (0 as u32);
        (*(spectral_nlh)).nlmsg_flags = (0 as u16);
        (*(spectral_nlh)).nlmsg_type = (((29 as i32)) as u16);
        qdf_mem_zero((((((spectral_nlh) as *mut u8)).wrapping_offset(((((16 as u64)) as i32)) as isize)) as *mut core::ffi::c_void), (((1773u64)) as u32));
        buf = (((((spectral_nlh) as *mut u8)).wrapping_offset(((((16 as u64)) as i32)) as isize)) as *mut core::ffi::c_void);
    } else {
        if ((buf_type) == ((((1 as i32)) as u32))) {
            {
                if (!(!((*((((&raw mut (*(ps)).skb)) as *mut *mut sk_buff)).wrapping_offset((smsg_type) as isize))).is_null())) {
                }
            }
            spectral_nlh = (((*((*((((&raw mut (*(ps)).skb)) as *mut *mut sk_buff)).wrapping_offset((smsg_type) as isize)))).data) as *mut nlmsghdr);
            buf = (((((spectral_nlh) as *mut u8)).wrapping_offset(((((16 as u64)) as i32)) as isize)) as *mut core::ffi::c_void);
        } else {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get spectral report buffer\0".as_ptr()) as *const u8), ((b"os_if_spectral_prep_skb\0".as_ptr()) as *const u8));
            buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
    }
    return buf;
}

// source line 352
#[inline(always)]
unsafe extern "C" fn os_if_init_spectral_skb_pid_portid(mut skb: *mut sk_buff) {
    ((*((((((&raw mut (*(skb)).cb)) as *mut [u8; 48])) as *mut netlink_skb_parms)))).portid = (0 as u32);
}

// source line 426
unsafe extern "C" fn os_if_spectral_nl_unicast_msg(mut pdev: *mut wlan_objmgr_pdev, mut smsg_type: u32) -> i32 {
    let mut ps: *mut pdev_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_spectral);
    let mut status: i32 = 0 as i32;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL!\0".as_ptr()) as *const u8), ((b"os_if_spectral_nl_unicast_msg\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((smsg_type) >= ((((3 as i32)) as u32))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral message type %u\0".as_ptr()) as *const u8), ((b"os_if_spectral_nl_unicast_msg\0".as_ptr()) as *const u8), smsg_type);
        return ((22 as i32)).wrapping_neg();
    }
    ps = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((19 as i32)) as u32))) as *mut pdev_spectral);
    if (!(!(ps).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV SPECTRAL object is NULL!\0".as_ptr()) as *const u8), ((b"os_if_spectral_nl_unicast_msg\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (*(ps)).skb)) as *mut *mut sk_buff)).wrapping_offset((smsg_type) as isize))).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Socket buffer is null, msg_type= %u\0".as_ptr()) as *const u8), ((b"os_if_spectral_nl_unicast_msg\0".as_ptr()) as *const u8), smsg_type);
        return ((22 as i32)).wrapping_neg();
    }
    os_if_init_spectral_skb_pid_portid((*((((&raw mut (*(ps)).skb)) as *mut *mut sk_buff)).wrapping_offset((smsg_type) as isize)));
    os_if_spectral_remove_nbuf_debug_entry((*((((&raw mut (*(ps)).skb)) as *mut *mut sk_buff)).wrapping_offset((smsg_type) as isize)));
    status = nl_srv_ucast((*((((&raw mut (*(ps)).skb)) as *mut *mut sk_buff)).wrapping_offset((smsg_type) as isize)), (((*(ps)).spectral_pid) as i32), (64 as i32), (29 as i32), (6 as i32));
    if ((status) < ((0 as i32))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send to spectral scan app\0".as_ptr()) as *const u8), ((b"os_if_spectral_nl_unicast_msg\0".as_ptr()) as *const u8));
    }
    (*((((&raw mut (*(ps)).skb)) as *mut *mut sk_buff)).wrapping_offset((smsg_type) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    return status;
}

// source line 480
unsafe extern "C" fn os_if_spectral_nl_bcast_msg(mut pdev: *mut wlan_objmgr_pdev, mut smsg_type: u32) -> i32 {
    let mut status: i32 = 0 as i32;
    let mut ps: *mut pdev_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_spectral);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL!\0".as_ptr()) as *const u8), ((b"os_if_spectral_nl_bcast_msg\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((smsg_type) >= ((((3 as i32)) as u32))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral message type %u\0".as_ptr()) as *const u8), ((b"os_if_spectral_nl_bcast_msg\0".as_ptr()) as *const u8), smsg_type);
        return ((22 as i32)).wrapping_neg();
    }
    ps = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((19 as i32)) as u32))) as *mut pdev_spectral);
    if (!(!(ps).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV SPECTRAL object is NULL!\0".as_ptr()) as *const u8), ((b"os_if_spectral_nl_bcast_msg\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (*(ps)).skb)) as *mut *mut sk_buff)).wrapping_offset((smsg_type) as isize))).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Socket buffer is null, msg_type= %u\0".as_ptr()) as *const u8), ((b"os_if_spectral_nl_bcast_msg\0".as_ptr()) as *const u8), smsg_type);
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(ps)).spectral_sock).is_null())) {
        qdf_nbuf_free((*((((&raw mut (*(ps)).skb)) as *mut *mut sk_buff)).wrapping_offset((smsg_type) as isize)));
        (*((((&raw mut (*(ps)).skb)) as *mut *mut sk_buff)).wrapping_offset((smsg_type) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        return ((22 as i32)).wrapping_neg();
    }
    os_if_spectral_remove_nbuf_debug_entry((*((((&raw mut (*(ps)).skb)) as *mut *mut sk_buff)).wrapping_offset((smsg_type) as isize)));
    status = netlink_broadcast((*(ps)).spectral_sock, (*((((&raw mut (*(ps)).skb)) as *mut *mut sk_buff)).wrapping_offset((smsg_type) as isize)), (0 as u32), (((1 as i32)) as u32), (2080 as u32));
    (*((((&raw mut (*(ps)).skb)) as *mut *mut sk_buff)).wrapping_offset((smsg_type) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    return status;
}

// source line 543
unsafe extern "C" fn os_if_spectral_free_skb(mut pdev: *mut wlan_objmgr_pdev, mut smsg_type: u32) {
    let mut ps: *mut pdev_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_spectral);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL!\0".as_ptr()) as *const u8), ((b"os_if_spectral_free_skb\0".as_ptr()) as *const u8));
        return;
    }
    if ((smsg_type) >= ((((3 as i32)) as u32))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral message type %u\0".as_ptr()) as *const u8), ((b"os_if_spectral_free_skb\0".as_ptr()) as *const u8), smsg_type);
        return;
    }
    ps = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((19 as i32)) as u32))) as *mut pdev_spectral);
    if (!(!(ps).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV SPECTRAL object is NULL!\0".as_ptr()) as *const u8), ((b"os_if_spectral_free_skb\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!((*((((&raw mut (*(ps)).skb)) as *mut *mut sk_buff)).wrapping_offset((smsg_type) as isize))).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Socket buffer is null, msg_type= %u\0".as_ptr()) as *const u8), ((b"os_if_spectral_free_skb\0".as_ptr()) as *const u8), smsg_type);
        return;
    }
    qdf_nbuf_free((*((((&raw mut (*(ps)).skb)) as *mut *mut sk_buff)).wrapping_offset((smsg_type) as isize)));
    (*((((&raw mut (*(ps)).skb)) as *mut *mut sk_buff)).wrapping_offset((smsg_type) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
}

// source line 586
unsafe extern "C" fn os_if_spectral_nl_reset_tbuff(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return (0 as u32);
}

// source line 600
unsafe extern "C" fn os_if_spectral_netlink_get_buff_size(mut pdev: *mut wlan_objmgr_pdev, mut buff_size: *mut u32) -> u32 {
    if (!(!(buff_size).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: buff_size pointer is NULL!\0".as_ptr()) as *const u8), ((b"os_if_spectral_netlink_get_buff_size\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(buff_size)) = (((3028 as i32)) as u32);
    return (0 as u32);
}

// source line 614
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_spectral_netlink_init(mut pdev: *mut wlan_objmgr_pdev) {
    let mut spectral_buf_cb: spectral_buffer_cb = { let mut __init: spectral_buffer_cb = core::mem::zeroed();
__init.get_sbuff = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u32, u32) -> *mut core::ffi::c_void>::None);
__init };
    let mut sptrl_ctx: *mut spectral_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_context);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL!\0".as_ptr()) as *const u8), ((b"os_if_spectral_netlink_init\0".as_ptr()) as *const u8));
        return;
    }
    if wlan_spectral_is_feature_disabled_pdev(pdev) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Spectral feature is disabled\0".as_ptr()) as *const u8));
        return;
    }
    sptrl_ctx = spectral_get_spectral_ctx_from_pdev(pdev);
    if (!(!(sptrl_ctx).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral context is NULL!\0".as_ptr()) as *const u8), ((b"os_if_spectral_netlink_init\0".as_ptr()) as *const u8));
        return;
    }
    os_if_spectral_init_nl(pdev);
    (spectral_buf_cb).get_sbuff = Some(os_if_spectral_prep_skb);
    (spectral_buf_cb).send_bcast = Some(os_if_spectral_nl_bcast_msg);
    (spectral_buf_cb).send_unicast = Some(os_if_spectral_nl_unicast_msg);
    (spectral_buf_cb).free_sbuff = Some(os_if_spectral_free_skb);
    (spectral_buf_cb).convert_to_phy_ch_width = Some(wlan_cfg80211_get_phy_ch_width);
    (spectral_buf_cb).convert_to_nl_ch_width = Some(wlan_cfg80211_get_nl80211_chwidth);
    (spectral_buf_cb).reset_transport_channel = Some(os_if_spectral_nl_reset_tbuff);
    (spectral_buf_cb).get_buff_size = Some(os_if_spectral_netlink_get_buff_size);
    if ((*(sptrl_ctx)).sptrlc_register_buffer_cb).is_some() {
        (((*(sptrl_ctx)).sptrlc_register_buffer_cb).unwrap_unchecked())(pdev, (((&raw mut (spectral_buf_cb))) as *mut spectral_buffer_cb));
    }
}

// source line 655
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_spectral_netlink_deinit(mut pdev: *mut wlan_objmgr_pdev) {
    let mut sptrl_ctx: *mut spectral_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_context);
    let mut msg_type: u32 = (0 as u32);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL!\0".as_ptr()) as *const u8), ((b"os_if_spectral_netlink_deinit\0".as_ptr()) as *const u8));
        return;
    }
    if wlan_spectral_is_feature_disabled_pdev(pdev) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral feature is disabled\0".as_ptr()) as *const u8), ((b"os_if_spectral_netlink_deinit\0".as_ptr()) as *const u8));
        return;
    }
    sptrl_ctx = spectral_get_spectral_ctx_from_pdev(pdev);
    if (!(!(sptrl_ctx).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral context is NULL!\0".as_ptr()) as *const u8), ((b"os_if_spectral_netlink_deinit\0".as_ptr()) as *const u8));
        return;
    }
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = msg_type; let __nv = (__old).wrapping_add(1); msg_type = __nv; __old }; }
            if !(((msg_type) < ((((3 as i32)) as u32)))) { break '__kf_loop_1; }
            os_if_spectral_free_skb(pdev, msg_type);
        }
    }
    if ((*(sptrl_ctx)).sptrlc_deregister_buffer_cb).is_some() {
        (((*(sptrl_ctx)).sptrlc_deregister_buffer_cb).unwrap_unchecked())(pdev);
    }
    os_if_spectral_destroy_netlink(pdev);
}

