// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cfg80211_coap
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/coap/src/wlan_cfg80211_coap.c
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
    pub static coap_offload_filter_policy: [nla_policy; 7] = unsafe { { let mut __init: [nla_policy; 7] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[2].r#type = (((6 as i32)) as u8);
__init[4].r#type = (((2 as i32)) as u8);
__init[5].r#type = (((3 as i32)) as u8);
__init[6].r#type = (((11 as i32)) as u8);
__init[6].len = (((16 as i32)) as u16);
__init } };
    pub static coap_offload_tx_ipv4_policy: [nla_policy; 6] = unsafe { { let mut __init: [nla_policy; 6] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[2].r#type = (((2 as i32)) as u8);
__init[3].r#type = (((3 as i32)) as u8);
__init[4].r#type = (((6 as i32)) as u8);
__init[5].r#type = (((2 as i32)) as u8);
__init } };
    pub static coap_offload_reply_policy: [nla_policy; 6] = unsafe { { let mut __init: [nla_policy; 6] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[3].r#type = (((8 as i32)) as u8);
__init[3].nested_policy = (((&raw const (coap_offload_filter_policy))) as *const nla_policy);
__init[3].len = (((6 as u64)) as u16);
__init[4].r#type = (((11 as i32)) as u8);
__init[4].len = (((1152 as i32)) as u16);
__init[5].r#type = (((3 as i32)) as u8);
__init } };
    pub static coap_offload_periodic_tx_policy: [nla_policy; 5] = unsafe { { let mut __init: [nla_policy; 5] = core::mem::zeroed();
__init[1].r#type = (((8 as i32)) as u8);
__init[1].nested_policy = (((&raw const (coap_offload_tx_ipv4_policy))) as *const nla_policy);
__init[1].len = (((5 as u64)) as u16);
__init[3].r#type = (((3 as i32)) as u8);
__init[4].r#type = (((11 as i32)) as u8);
__init[4].len = (((1152 as i32)) as u16);
__init } };
    #[unsafe(no_mangle)]
    pub static coap_offload_policy: [nla_policy; 6] = unsafe { { let mut __init: [nla_policy; 6] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[2].r#type = (((3 as i32)) as u8);
__init[3].r#type = (((8 as i32)) as u8);
__init[3].nested_policy = (((&raw const (coap_offload_reply_policy))) as *const nla_policy);
__init[3].len = (((5 as u64)) as u16);
__init[4].r#type = (((8 as i32)) as u8);
__init[4].nested_policy = (((&raw const (coap_offload_periodic_tx_policy))) as *const nla_policy);
__init[4].len = (((4 as u64)) as u16);
__init } };
}
use __globals::coap_offload_filter_policy;
use __globals::coap_offload_tx_ipv4_policy;
use __globals::coap_offload_reply_policy;
use __globals::coap_offload_periodic_tx_policy;
pub use __globals::coap_offload_policy;

// source line 93
unsafe extern "C" fn wlan_cfg80211_coap_offload_reply_fill_filter(mut attr_filter: *mut nlattr, mut params: *mut coap_offload_reply_param) -> i32 {
    let mut tb: [*mut nlattr; 7] = core::mem::zeroed::<[*mut nlattr; 7]>();
    if (!(!(attr_filter).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No ATTR filter\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_reply_fill_filter\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(nla_data(((attr_filter) as *const nlattr))).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid filter\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_reply_fill_filter\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (wlan_cfg80211_nla_parse_nested((((&raw mut (tb))) as *mut *mut nlattr), (6 as i32), ((attr_filter) as *const nlattr), (((&raw const (coap_offload_filter_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ATTR\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_reply_fill_filter\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no ATTR dest IPv4\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_reply_fill_filter\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(params)).dest_ip_v4 = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
    (*(params)).dest_ip_v4_is_bc = (nla_get_flag((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) != 0;
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no ATTR dest IPv4 port\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_reply_fill_filter\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(params)).dest_udp_port = nla_get_u16((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))) as *const nlattr));
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no ATTR match offset\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_reply_fill_filter\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(params)).verify_offset = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))) as *const nlattr));
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((6 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no ATTR match data\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_reply_fill_filter\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(params)).verify_len = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((6 as i32)) as isize))) as *const nlattr))) as u32);
    if (!(((*(params)).verify_len) != 0)) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid match data len\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_reply_fill_filter\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(params)).verify = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((6 as i32)) as isize))) as *const nlattr))) as *mut u8);
    return (0 as i32);
}

// source line 163
unsafe extern "C" fn wlan_cfg80211_coap_offload_reply_enable(mut vdev: *mut wlan_objmgr_vdev, mut req_id: u32, mut attr_reply: *mut nlattr) -> i32 {
    let mut tb: [*mut nlattr; 6] = core::mem::zeroed::<[*mut nlattr; 6]>();
    let mut params: coap_offload_reply_param = { let mut __init: coap_offload_reply_param = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (!(!(attr_reply).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No ATTR reply\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_reply_enable\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (wlan_cfg80211_nla_parse_nested((((&raw mut (tb))) as *mut *mut nlattr), (5 as i32), ((attr_reply) as *const nlattr), (((&raw const (coap_offload_reply_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ATTR\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_reply_enable\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    attr = (*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize));
    if (!(!(attr).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No ATTR IPv4\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_reply_enable\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (params).pattern_id = req_id;
    (params).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
    (params).src_ip_v4 = nla_get_u32(((attr) as *const nlattr));
    attr = (*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize));
    ret = wlan_cfg80211_coap_offload_reply_fill_filter(attr, (((&raw mut (params))) as *mut coap_offload_reply_param));
    if (ret) != 0 {
        return ret;
    }
    attr = (*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize));
    if (!(!(attr).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No ATTR msg\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_reply_enable\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (params).coapmsg_len = ((nla_len(((attr) as *const nlattr))) as u32);
    (params).coapmsg = ((nla_data(((attr) as *const nlattr))) as *mut u8);
    attr = (*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize));
    if (!(!(attr).is_null())) {
        (params).cache_timeout = (((40000 as i32)) as u32);
    } else {
        (params).cache_timeout = nla_get_u32(((attr) as *const nlattr));
    }
    status = ucfg_coap_offload_reply_enable(vdev, (((&raw mut (params))) as *mut coap_offload_reply_param));
    ret = qdf_status_to_os_return(status);
    return ret;
}

// source line 229
unsafe extern "C" fn wlan_cfg80211_coap_offload_fill_tx_ipv4(mut attr_ipv4: *mut nlattr, mut params: *mut coap_offload_periodic_tx_param) -> i32 {
    let mut tb: [*mut nlattr; 6] = core::mem::zeroed::<[*mut nlattr; 6]>();
    if (!(!(attr_ipv4).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No ATTR TX IPv4\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_fill_tx_ipv4\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (wlan_cfg80211_nla_parse_nested((((&raw mut (tb))) as *mut *mut nlattr), (5 as i32), ((attr_ipv4) as *const nlattr), (((&raw const (coap_offload_tx_ipv4_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ATTR\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_fill_tx_ipv4\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no ATTR src addr\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_fill_tx_ipv4\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(params)).src_ip_v4 = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null() {
        (*(params)).src_udp_port = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as u16);
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no ATTR IPv4 dest addr\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_fill_tx_ipv4\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(params)).dest_ip_v4 = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))) as *const nlattr));
    (*(params)).dest_ip_v4_is_bc = (nla_get_flag((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))) as *const nlattr))) != 0;
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no ATTR dest IPv4 port\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_fill_tx_ipv4\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(params)).dest_udp_port = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))) as *const nlattr))) as u16);
    return (0 as i32);
}

// source line 285
unsafe extern "C" fn wlan_cfg80211_coap_offload_periodic_tx_enable(mut vdev: *mut wlan_objmgr_vdev, mut req_id: u32, mut attr_periodic_tx: *mut nlattr) -> i32 {
    let mut tb: [*mut nlattr; 5] = core::mem::zeroed::<[*mut nlattr; 5]>();
    let mut param: coap_offload_periodic_tx_param = { let mut __init: coap_offload_periodic_tx_param = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut attr_ipv4: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (!(!(attr_periodic_tx).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No ATTR periodic tx\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_periodic_tx_enable\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (wlan_cfg80211_nla_parse_nested((((&raw mut (tb))) as *mut *mut nlattr), (4 as i32), ((attr_periodic_tx) as *const nlattr), (((&raw const (coap_offload_periodic_tx_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ATTR\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_periodic_tx_enable\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no ATTR period\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_periodic_tx_enable\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (param).timeout = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))) as *const nlattr));
    attr_ipv4 = (*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize));
    ret = wlan_cfg80211_coap_offload_fill_tx_ipv4(attr_ipv4, (((&raw mut (param))) as *mut coap_offload_periodic_tx_param));
    if (ret) != 0 {
        return ret;
    }
    (param).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
    (param).pattern_id = req_id;
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no ATTR msg\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_periodic_tx_enable\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (param).coapmsg_len = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))) as *const nlattr))) as u32);
    (param).coapmsg = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))) as *const nlattr))) as *mut u8);
    status = ucfg_coap_offload_periodic_tx_enable(vdev, (((&raw mut (param))) as *mut coap_offload_periodic_tx_param));
    return qdf_status_to_os_return(status);
}

// source line 340
unsafe extern "C" fn wlan_cfg80211_coap_offload_periodic_tx_disable(mut vdev: *mut wlan_objmgr_vdev, mut req_id: u32) -> i32 {
    let mut status: u32 = ucfg_coap_offload_periodic_tx_disable(vdev, req_id);
    return qdf_status_to_os_return(status);
}

// source line 356
unsafe extern "C" fn wlan_cfg80211_dealloc_coap_buf_info(mut r#priv: *mut core::ffi::c_void) {
    let mut info: *mut coap_buf_info = ((r#priv) as *mut coap_buf_info);
    let mut cur: *mut coap_buf_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut coap_buf_node);
    let mut next: *mut coap_buf_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut coap_buf_node);
    if (!(!(info).is_null())) {
        return;
    }
    {
        { { let __v: *mut coap_buf_node = { {
}
((((((((*((((&raw mut (*((((&raw mut (*(info)).info_list)) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut coap_buf_node) }; cur = __v; __v }; { let __v: *mut coap_buf_node = { {
}
(((((((((*(cur)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut coap_buf_node) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut coap_buf_node = next; cur = __v; __v }; { let __v: *mut coap_buf_node = { {
}
(((((((((*(next)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut coap_buf_node) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(cur)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut (*(info)).info_list)) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            qdf_list_remove_node((((&raw mut (*(info)).info_list)) as *mut qdf_list_s), (((&raw mut (*(cur)).node)) as *mut list_head));
            __qdf_mem_free((((*(cur)).payload) as *mut core::ffi::c_void));
            __qdf_mem_free(((cur) as *mut core::ffi::c_void));
        }
    }
    qdf_list_destroy((((&raw mut (*(info)).info_list)) as *mut qdf_list_s));
}

// source line 374
unsafe extern "C" fn wlan_cfg80211_coap_cache_get_cbk(mut context: *mut core::ffi::c_void, mut info: *mut coap_buf_info) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut priv_info: *mut coap_buf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut coap_buf_info);
    if (((!(!(context).is_null()))) || ((!(!(info).is_null())))) {
        return;
    }
    request = osif_request_get(context);
    if (!(!(request).is_null())) {
        return;
    }
    priv_info = ((osif_request_priv(request)) as *mut coap_buf_info);
    if (((*(info)).req_id) == ((*(priv_info)).req_id)) {
        qdf_list_join((((&raw mut (*(priv_info)).info_list)) as *mut qdf_list_s), (((&raw mut (*(info)).info_list)) as *mut qdf_list_s));
        if (!((*(info)).more_info)) {
            osif_request_complete(request);
        }
    }
    osif_request_put(request);
}

// source line 405
unsafe extern "C" fn wlan_cfg80211_coap_fill_buf_info(mut reply_skb: *mut sk_buff, mut info: *mut coap_buf_node, mut index: i32) -> i32 {
    let mut attr: *mut nlattr = nla_nest_start(reply_skb, index);
    if (!(!(attr).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_fill_buf_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((hdd_wlan_nla_put_u64(reply_skb, (1 as i32), (*(info)).tsf)) != 0) || ((nla_put_u32(reply_skb, (2 as i32), (*(info)).src_ip)) != 0))) || ((nla_put(reply_skb, (4 as i32), (((*(info)).len) as i32), (((*(info)).payload) as *const core::ffi::c_void))) != 0)) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_put failed\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_fill_buf_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    nla_nest_end(reply_skb, attr);
    return (0 as i32);
}

// source line 438
unsafe extern "C" fn wlan_cfg80211_coap_offload_cache_deliver(mut wiphy: *mut wiphy, mut cache_list: *mut qdf_list_s) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut skb_len: u32 = (((((16 as u64)) as i32)) as u32);
    let mut cur: *mut coap_buf_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut coap_buf_node);
    let mut next: *mut coap_buf_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut coap_buf_node);
    let mut attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = 0 as i32;
    { let __old = skb_len; let __nv = __old.wrapping_add(((nla_total_size((0 as i32))) as u32)); skb_len = __nv; __nv };
    {
        { { let __v: *mut coap_buf_node = { {
}
((((((((*((((&raw mut (*(cache_list)).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut coap_buf_node) }; cur = __v; __v }; { let __v: *mut coap_buf_node = { {
}
(((((((((*(cur)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut coap_buf_node) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut coap_buf_node = next; cur = __v; __v }; { let __v: *mut coap_buf_node = { {
}
(((((((((*(next)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut coap_buf_node) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(cur)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cache_list)).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((!(((*(cur)).len) != 0))) || ((!(!((*(cur)).payload).is_null())))) {
                continue '__kf_loop_1;
            }
            { let __old = skb_len; let __nv = __old.wrapping_add(((nla_total_size((0 as i32))) as u32)); skb_len = __nv; __nv };
            { let __old = skb_len; let __nv = __old.wrapping_add(((nla_total_size((((8u64)) as i32))) as u32)); skb_len = __nv; __nv };
            { let __old = skb_len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); skb_len = __nv; __nv };
            { let __old = skb_len; let __nv = __old.wrapping_add(((nla_total_size((((*(cur)).len) as i32))) as u32)); skb_len = __nv; __nv };
        }
    }
    skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, ((skb_len) as i32));
    attr = nla_nest_start(skb, (5 as i32));
    if (!(!(attr).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_cache_deliver\0".as_ptr()) as *const u8));
        kfree_skb(skb);
        return ((22 as i32)).wrapping_neg();
    }
    {
        { { let __v: *mut coap_buf_node = { {
}
((((((((*((((&raw mut (*(cache_list)).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut coap_buf_node) }; cur = __v; __v }; { let __v: *mut coap_buf_node = { {
}
(((((((((*(cur)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut coap_buf_node) }; next = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut coap_buf_node = next; cur = __v; __v }; { let __v: *mut coap_buf_node = { {
}
(((((((((*(next)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut coap_buf_node) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(cur)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cache_list)).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if (((!(((*(cur)).len) != 0))) || ((!(!((*(cur)).payload).is_null())))) {
                continue '__kf_loop_2;
            }
            qdf_list_remove_node(cache_list, (((&raw mut (*(cur)).node)) as *mut list_head));
            ret = wlan_cfg80211_coap_fill_buf_info(skb, cur, { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old });
            if (ret) != 0 {
                kfree_skb(skb);
                return ((22 as i32)).wrapping_neg();
            }
            __qdf_mem_free((((*(cur)).payload) as *mut core::ffi::c_void));
            __qdf_mem_free(((cur) as *mut core::ffi::c_void));
        }
    }
    nla_nest_end(skb, attr);
    return cfg80211_vendor_cmd_reply(skb);
}

// source line 502
unsafe extern "C" fn wlan_cfg80211_coap_offload_cache_get(mut wiphy: *mut wiphy, mut vdev: *mut wlan_objmgr_vdev, mut req_id: u32) -> i32 {
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut buf_info: *mut coap_buf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut coap_buf_info);
    let mut ret: i32 = 0 as i32;
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((40u64)) as u32);
__init.timeout_ms = (((2000 as i32)) as u32);
__init.dealloc = Some(wlan_cfg80211_dealloc_coap_buf_info);
__init } };
    '__lbl_out: {
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_cache_get\0".as_ptr()) as *const u8));
            status = (((2 as i32)) as u32);
            break '__lbl_out;
        }
        buf_info = ((osif_request_priv(request)) as *mut coap_buf_info);
        qdf_list_create((((&raw mut (*(buf_info)).info_list)) as *mut qdf_list_s), (0 as u32));
        (*(buf_info)).req_id = req_id;
        (*(buf_info)).vdev_id = wlan_vdev_get_id(vdev);
        cookie = osif_request_cookie(request);
        status = ucfg_coap_offload_cache_get(vdev, req_id, Some(wlan_cfg80211_coap_cache_get_cbk), cookie);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get cache\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_cache_get\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        ret = osif_request_wait_for_response(request);
        if (ret) != 0 {
            qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Target response timed out\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_cache_get\0".as_ptr()) as *const u8));
            status = qdf_status_from_os_return(ret);
            break '__lbl_out;
        }
        ret = wlan_cfg80211_coap_offload_cache_deliver(wiphy, (((&raw mut (*(buf_info)).info_list)) as *mut qdf_list_s));
        if (ret) != 0 {
            qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to deliver buf info\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_cache_get\0".as_ptr()) as *const u8));
            status = qdf_status_from_os_return(ret);
            break '__lbl_out;
        }
    } // label: out
    if !(request).is_null() {
        osif_request_put(request);
    }
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 568
unsafe extern "C" fn wlan_cfg80211_coap_offload_reply_disable(mut wiphy: *mut wiphy, mut vdev: *mut wlan_objmgr_vdev, mut req_id: u32) -> i32 {
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut buf_info: *mut coap_buf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut coap_buf_info);
    let mut ret: i32 = 0 as i32;
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((40u64)) as u32);
__init.timeout_ms = (((2000 as i32)) as u32);
__init.dealloc = Some(wlan_cfg80211_dealloc_coap_buf_info);
__init } };
    '__lbl_out: {
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_reply_disable\0".as_ptr()) as *const u8));
            status = (((2 as i32)) as u32);
            break '__lbl_out;
        }
        buf_info = ((osif_request_priv(request)) as *mut coap_buf_info);
        qdf_list_create((((&raw mut (*(buf_info)).info_list)) as *mut qdf_list_s), (0 as u32));
        (*(buf_info)).req_id = req_id;
        (*(buf_info)).vdev_id = wlan_vdev_get_id(vdev);
        cookie = osif_request_cookie(request);
        status = ucfg_coap_offload_reply_disable(vdev, req_id, Some(wlan_cfg80211_coap_cache_get_cbk), cookie);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to disable offload reply\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_reply_disable\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        ret = osif_request_wait_for_response(request);
        if (ret) != 0 {
            qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Target response timed out\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_reply_disable\0".as_ptr()) as *const u8));
            status = qdf_status_from_os_return(ret);
            break '__lbl_out;
        }
        ret = wlan_cfg80211_coap_offload_cache_deliver(wiphy, (((&raw mut (*(buf_info)).info_list)) as *mut qdf_list_s));
        if (ret) != 0 {
            qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to deliver buf info\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload_reply_disable\0".as_ptr()) as *const u8));
            status = qdf_status_from_os_return(ret);
            break '__lbl_out;
        }
    } // label: out
    if !(request).is_null() {
        osif_request_put(request);
    }
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 625
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_coap_offload(mut wiphy: *mut wiphy, mut vdev: *mut wlan_objmgr_vdev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut tb: [*mut nlattr; 6] = core::mem::zeroed::<[*mut nlattr; 6]>();
    let mut attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut action: u32 = 0 as u32;
    let mut req_id: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (5 as i32), ((data) as *const nlattr), data_len, (((&raw const (coap_offload_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ATTR\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no attr action\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((156 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no attr req id\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coap_offload\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    action = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
    req_id = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr));
    match ((action) as i128) {
        0 => '__kf_sw_1: {
            attr = (*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize));
            ret = wlan_cfg80211_coap_offload_reply_enable(vdev, req_id, attr);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ret = wlan_cfg80211_coap_offload_reply_disable(wiphy, vdev, req_id);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            attr = (*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize));
            ret = wlan_cfg80211_coap_offload_periodic_tx_enable(vdev, req_id, attr);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ret = wlan_cfg80211_coap_offload_periodic_tx_disable(vdev, req_id);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ret = wlan_cfg80211_coap_offload_cache_get(wiphy, vdev, req_id);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    __qdf_trace_noop((((156 as i32)) as u32), ((b"vdev_id %u action %u req id %u ret %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), action, req_id, ret);
    return ret;
}

