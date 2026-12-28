// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_disa
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_disa.c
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
    pub static encrypt_decrypt_policy: [nla_policy; 7] = unsafe { { let mut __init: [nla_policy; 7] = core::mem::zeroed();
__init[1].r#type = (((6 as i32)) as u8);
__init[2].r#type = (((3 as i32)) as u8);
__init[3].r#type = (((1 as i32)) as u8);
__init } };
}
pub use __globals::encrypt_decrypt_policy;

// source line 57
unsafe extern "C" fn hdd_encrypt_decrypt_msg_cb(mut cookie: *mut core::ffi::c_void, mut resp: *mut disa_encrypt_decrypt_resp_params) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut context: *mut hdd_encrypt_decrypt_msg_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_encrypt_decrypt_msg_context);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (!(!(resp).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rsp params is NULL\0".as_ptr()) as *const u8), ((b"hdd_encrypt_decrypt_msg_cb\0".as_ptr()) as *const u8));
        return;
    }
    request = osif_request_get(cookie);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"hdd_encrypt_decrypt_msg_cb\0".as_ptr()) as *const u8));
        return;
    }
    print_hex_dump(((b"\x016\0".as_ptr()) as *const u8), ((b"Data in hdd_encrypt_decrypt_msg_cb: \0".as_ptr()) as *const u8), (0 as i32), (16 as i32), (1 as i32), (((*(resp)).data) as *const core::ffi::c_void), (((*(resp)).data_len) as u64), ((0 as i32)) != 0);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev_id: %d status:%d data_length: %d\0".as_ptr()) as *const u8), (*(resp)).vdev_id, (*(resp)).status, (*(resp)).data_len);
    context = ((osif_request_priv(request)) as *mut hdd_encrypt_decrypt_msg_context);
    (*(context)).response = (*(resp));
    (*(context)).status = (0 as i32);
    if ((*(resp)).data_len) != 0 {
        ((*(context)).response).data = ((__qdf_mem_malloc((((1u64)).wrapping_mul((((*(resp)).data_len) as u64))), ((b"hdd_encrypt_decrypt_msg_cb\0".as_ptr()) as *const u8), (((92 as i32)) as u32))) as *mut u8);
        if (!(!(((*(context)).response).data).is_null())) {
            (*(context)).status = ((12 as i32)).wrapping_neg();
        } else {
            qdf_mem_copy(((((*(context)).response).data) as *mut core::ffi::c_void), (((*(resp)).data) as *const core::ffi::c_void), (*(resp)).data_len);
        }
    } else {
        ((*(context)).response).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    osif_request_complete(request);
    osif_request_put(request);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 117
unsafe extern "C" fn hdd_post_encrypt_decrypt_msg_rsp(mut hdd_ctx: *mut hdd_context, mut resp: *mut disa_encrypt_decrypt_resp_params) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nl_buf_len: u32 = 0 as u32;
    '__lbl_nla_put_failure: {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        nl_buf_len = (((*(resp)).data_len).wrapping_add((((((4 as u64)) as i32)) as u32)));
        skb = cfg80211_vendor_cmd_alloc_reply_skb((*(hdd_ctx)).wiphy, ((nl_buf_len) as i32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"hdd_post_encrypt_decrypt_msg_rsp\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        if ((*(resp)).data_len) != 0 {
            if (nla_put(skb, (6 as i32), (((*(resp)).data_len) as i32), (((*(resp)).data) as *const core::ffi::c_void))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail\0".as_ptr()) as *const u8), ((b"hdd_post_encrypt_decrypt_msg_rsp\0".as_ptr()) as *const u8));
                break '__lbl_nla_put_failure;
            }
        }
        cfg80211_vendor_cmd_reply(skb);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
        return (0 as i32);
    } // label: nla_put_failure
    kfree_skb(skb);
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 171
unsafe extern "C" fn hdd_fill_encrypt_decrypt_params(mut encrypt_decrypt_params: *mut disa_encrypt_decrypt_req_params, mut adapter: *mut hdd_adapter, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut tb: [*mut nlattr; 7] = core::mem::zeroed::<[*mut nlattr; 7]>();
    let mut len: u8 = 0 as u8;
    let mut mac_hdr_len: u8 = 0 as u8;
    let mut tmp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut fc: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (6 as i32), ((data) as *const nlattr), data_len, (((&raw const (encrypt_decrypt_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ATTR\0".as_ptr()) as *const u8), ((b"hdd_fill_encrypt_decrypt_params\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(encrypt_decrypt_params)).vdev_id = (((*((*(adapter)).deflink)).vdev_id) as u32);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev_id: %d\0".as_ptr()) as *const u8), (*(encrypt_decrypt_params)).vdev_id);
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr flag NEEDS_DECRYPTION not present\0".as_ptr()) as *const u8), ((b"hdd_fill_encrypt_decrypt_params\0".as_ptr()) as *const u8));
        (*(encrypt_decrypt_params)).key_flag = (((1 as i32)) as u8);
    } else {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr flag NEEDS_DECRYPTION present\0".as_ptr()) as *const u8), ((b"hdd_fill_encrypt_decrypt_params\0".as_ptr()) as *const u8));
        (*(encrypt_decrypt_params)).key_flag = (((2 as i32)) as u8);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Key flag: %d\0".as_ptr()) as *const u8), (((*(encrypt_decrypt_params)).key_flag) as i32));
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr key id failed\0".as_ptr()) as *const u8), ((b"hdd_fill_encrypt_decrypt_params\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(encrypt_decrypt_params)).key_idx = ((nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))) as *const nlattr))) as u32);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Key Idx: %d\0".as_ptr()) as *const u8), (*(encrypt_decrypt_params)).key_idx);
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr Cipher failed\0".as_ptr()) as *const u8), ((b"hdd_fill_encrypt_decrypt_params\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(encrypt_decrypt_params)).key_cipher = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"key_cipher: %d\0".as_ptr()) as *const u8), (*(encrypt_decrypt_params)).key_cipher);
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr TK failed\0".as_ptr()) as *const u8), ((b"hdd_fill_encrypt_decrypt_params\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(encrypt_decrypt_params)).key_len = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))) as *const nlattr))) as u32);
    if (!(((*(encrypt_decrypt_params)).key_len) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid TK length\0".as_ptr()) as *const u8), ((b"hdd_fill_encrypt_decrypt_params\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Key len: %d\0".as_ptr()) as *const u8), (*(encrypt_decrypt_params)).key_len);
    if (((*(encrypt_decrypt_params)).key_len) > ((((32 as i32)) as u32))) {
        (*(encrypt_decrypt_params)).key_len = (((32 as i32)) as u32);
    }
    tmp = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))) as *const nlattr))) as *mut u8);
    qdf_mem_copy((((((&raw mut (*(encrypt_decrypt_params)).key_data)) as *mut u8)) as *mut core::ffi::c_void), ((tmp) as *const core::ffi::c_void), (*(encrypt_decrypt_params)).key_len);
    print_hex_dump(((b"\x016\0".as_ptr()) as *const u8), ((b"Key : \0".as_ptr()) as *const u8), (0 as i32), (16 as i32), (1 as i32), (((((&raw mut (*(encrypt_decrypt_params)).key_data)) as *mut [u8; 32])) as *const core::ffi::c_void), (((*(encrypt_decrypt_params)).key_len) as u64), ((0 as i32)) != 0);
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr PN failed\0".as_ptr()) as *const u8), ((b"hdd_fill_encrypt_decrypt_params\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    len = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))) as *const nlattr))) as u8);
    if (((!((len) != 0))) || (((((len) as u64)) > ((8u64))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PN length %u\0".as_ptr()) as *const u8), ((b"hdd_fill_encrypt_decrypt_params\0".as_ptr()) as *const u8), ((len) as i32));
        return ((22 as i32)).wrapping_neg();
    }
    tmp = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))) as *const nlattr))) as *mut u8);
    qdf_mem_copy((((((&raw mut (*(encrypt_decrypt_params)).pn)) as *mut u8)) as *mut core::ffi::c_void), ((tmp) as *const core::ffi::c_void), ((len) as u32));
    print_hex_dump(((b"\x016\0".as_ptr()) as *const u8), ((b"PN received : \0".as_ptr()) as *const u8), (0 as i32), (16 as i32), (1 as i32), (((((&raw mut (*(encrypt_decrypt_params)).pn)) as *mut [u8; 8])) as *const core::ffi::c_void), ((len) as u64), ((0 as i32)) != 0);
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((6 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr header failed\0".as_ptr()) as *const u8), ((b"hdd_fill_encrypt_decrypt_params\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    len = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((6 as i32)) as isize))) as *const nlattr))) as u8);
    if ((((len) as i32)) < ((24 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid header and payload length %u\0".as_ptr()) as *const u8), ((b"hdd_fill_encrypt_decrypt_params\0".as_ptr()) as *const u8), ((len) as i32));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Header and Payload length: %d\0".as_ptr()) as *const u8), ((len) as i32));
    tmp = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((6 as i32)) as isize))) as *const nlattr))) as *mut u8);
    print_hex_dump(((b"\x016\0".as_ptr()) as *const u8), ((b"Header and Payload received: \0".as_ptr()) as *const u8), (0 as i32), (16 as i32), (1 as i32), ((tmp) as *const core::ffi::c_void), ((len) as u64), ((0 as i32)) != 0);
    mac_hdr_len = (((24 as i32)) as u8);
    (*((((&raw mut (fc))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*(tmp));
    (*((((&raw mut (fc))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((tmp).wrapping_offset(((1 as i32)) as isize)));
    if (((((((*((((&raw mut (fc))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((3 as i32)))) == ((3 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Address 4 is present\0".as_ptr()) as *const u8), ((b"hdd_fill_encrypt_decrypt_params\0".as_ptr()) as *const u8));
        { let __old = mac_hdr_len; let __nv = __old.wrapping_add((((6 as i32)) as u8)); mac_hdr_len = __nv; __nv };
    }
    if ((((((*((((&raw mut (fc))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((128 as i32)))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Qos control is present\0".as_ptr()) as *const u8), ((b"hdd_fill_encrypt_decrypt_params\0".as_ptr()) as *const u8));
        { let __old = mac_hdr_len; let __nv = __old.wrapping_add((((2 as i32)) as u8)); mac_hdr_len = __nv; __nv };
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"mac_hdr_len: %d\0".as_ptr()) as *const u8), ((mac_hdr_len) as i32));
    if ((((len) as i32)) < (((mac_hdr_len) as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid header and payload length %u\0".as_ptr()) as *const u8), ((b"hdd_fill_encrypt_decrypt_params\0".as_ptr()) as *const u8), ((len) as i32));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mem_copy((((((&raw mut (*(encrypt_decrypt_params)).mac_header)) as *mut u8)) as *mut core::ffi::c_void), ((tmp) as *const core::ffi::c_void), ((mac_hdr_len) as u32));
    print_hex_dump(((b"\x016\0".as_ptr()) as *const u8), ((b"Header received in request: \0".as_ptr()) as *const u8), (0 as i32), (16 as i32), (1 as i32), (((((&raw mut (*(encrypt_decrypt_params)).mac_header)) as *mut u8)) as *const core::ffi::c_void), ((mac_hdr_len) as u64), ((0 as i32)) != 0);
    (*(encrypt_decrypt_params)).data_len = ((((((len) as i32)).wrapping_sub(((mac_hdr_len) as i32)))) as u32);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Payload length: %d\0".as_ptr()) as *const u8), (*(encrypt_decrypt_params)).data_len);
    if ((*(encrypt_decrypt_params)).data_len) != 0 {
        (*(encrypt_decrypt_params)).data = ((__qdf_mem_malloc((((1u64)).wrapping_mul((((*(encrypt_decrypt_params)).data_len) as u64))), ((b"hdd_fill_encrypt_decrypt_params\0".as_ptr()) as *const u8), (((321 as i32)) as u32))) as *mut u8);
        if (!(!((*(encrypt_decrypt_params)).data).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        qdf_mem_copy((((*(encrypt_decrypt_params)).data) as *mut core::ffi::c_void), (((tmp).wrapping_offset((((mac_hdr_len) as i32)) as isize)) as *const core::ffi::c_void), (*(encrypt_decrypt_params)).data_len);
        print_hex_dump(((b"\x016\0".as_ptr()) as *const u8), ((b"Data received in request: \0".as_ptr()) as *const u8), (0 as i32), (16 as i32), (1 as i32), (((*(encrypt_decrypt_params)).data) as *const core::ffi::c_void), (((*(encrypt_decrypt_params)).data_len) as u64), ((0 as i32)) != 0);
    }
    return (0 as i32);
}

// source line 339
unsafe extern "C" fn hdd_encrypt_decrypt_context_dealloc(mut r#priv: *mut core::ffi::c_void) {
    let mut context: *mut hdd_encrypt_decrypt_msg_context = ((r#priv) as *mut hdd_encrypt_decrypt_msg_context);
    __qdf_mem_free(((((*(context)).request).data) as *mut core::ffi::c_void));
    __qdf_mem_free(((((*(context)).response).data) as *mut core::ffi::c_void));
}

// source line 356
unsafe extern "C" fn hdd_encrypt_decrypt_msg(mut adapter: *mut hdd_adapter, mut hdd_ctx: *mut hdd_context, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut context: *mut hdd_encrypt_decrypt_msg_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_encrypt_decrypt_msg_context);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((144u64)) as u32);
__init.timeout_ms = (((1000 as i32)) as u32);
__init.dealloc = Some(hdd_encrypt_decrypt_context_dealloc);
__init } };
    '__lbl_cleanup: {
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"hdd_encrypt_decrypt_msg\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        context = ((osif_request_priv(request)) as *mut hdd_encrypt_decrypt_msg_context);
        ret = hdd_fill_encrypt_decrypt_params((((&raw mut (*(context)).request)) as *mut disa_encrypt_decrypt_req_params), adapter, data, data_len);
        if (ret) != 0 {
            break '__lbl_cleanup;
        }
        cookie = osif_request_cookie(request);
        qdf_status = ucfg_disa_encrypt_decrypt_req((*(hdd_ctx)).psoc, (((&raw mut (*(context)).request)) as *mut disa_encrypt_decrypt_req_params), Some(hdd_encrypt_decrypt_msg_cb), cookie);
        if (!((((0 as u32)) == (qdf_status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to post encrypt/decrypt message\0".as_ptr()) as *const u8), ((b"hdd_encrypt_decrypt_msg\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_cleanup;
        }
        ret = osif_request_wait_for_response(request);
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Target response timed out\0".as_ptr()) as *const u8), ((b"hdd_encrypt_decrypt_msg\0".as_ptr()) as *const u8));
            break '__lbl_cleanup;
        }
        ret = (*(context)).status;
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Target response processing failed\0".as_ptr()) as *const u8), ((b"hdd_encrypt_decrypt_msg\0".as_ptr()) as *const u8));
            break '__lbl_cleanup;
        }
        ret = hdd_post_encrypt_decrypt_msg_rsp(hdd_ctx, (((&raw mut (*(context)).response)) as *mut disa_encrypt_decrypt_resp_params));
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to post encrypt/decrypt message response\0".as_ptr()) as *const u8), ((b"hdd_encrypt_decrypt_msg\0".as_ptr()) as *const u8));
        }
    } // label: cleanup
    osif_request_put(request);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret;
    0 as i32
}

// source line 429
unsafe extern "C" fn __wlan_hdd_cfg80211_encrypt_decrypt_msg(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut ret: i32 = 0 as i32;
    let mut is_bmps_enabled: bool = false;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_encrypt_decrypt_msg\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_encrypt_decrypt_msg\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    ucfg_mlme_is_bmps_enabled((*(hdd_ctx)).psoc, (((&raw mut (is_bmps_enabled))) as *mut bool));
    if is_bmps_enabled {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"DISA is not supported when PS is enabled\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ret = hdd_encrypt_decrypt_msg(adapter, hdd_ctx, data, data_len);
    return ret;
}

// source line 473
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_encrypt_decrypt_msg(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_encrypt_decrypt_msg\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_encrypt_decrypt_msg(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_encrypt_decrypt_msg\0".as_ptr()) as *const u8));
    return errno;
}

