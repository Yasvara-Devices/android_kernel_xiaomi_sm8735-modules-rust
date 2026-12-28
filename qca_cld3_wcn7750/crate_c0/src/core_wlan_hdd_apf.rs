// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_apf
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_apf.c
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
    pub static wlan_hdd_apf_offload_policy: [nla_policy; 8] = unsafe { { let mut __init: [nla_policy; 8] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[2].r#type = (((3 as i32)) as u8);
__init[3].r#type = (((3 as i32)) as u8);
__init[4].r#type = (((3 as i32)) as u8);
__init[5].r#type = (((3 as i32)) as u8);
__init[6].r#type = (((11 as i32)) as u8);
__init[6].len = (((4096 as i32)) as u16);
__init[7].r#type = (((3 as i32)) as u8);
__init } };
}
pub use __globals::wlan_hdd_apf_offload_policy;

// source line 65
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_apf_context_init(mut adapter: *mut hdd_adapter) {
    qdf_event_create((((&raw mut ((*(adapter)).apf_context).qdf_apf_event)) as *mut qdf_evt));
    qdf_spinlock_create((((&raw mut ((*(adapter)).apf_context).lock)) as *mut qdf_spinlock), ((b"hdd_apf_context_init\0".as_ptr()) as *const u8), (68 as i32));
    ((*(adapter)).apf_context).apf_enabled = ((1 as i32)) != 0;
}

// source line 72
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_apf_context_destroy(mut adapter: *mut hdd_adapter) {
    qdf_event_destroy((((&raw mut ((*(adapter)).apf_context).qdf_apf_event)) as *mut qdf_evt));
    qdf_spinlock_destroy((((&raw mut ((*(adapter)).apf_context).lock)) as *mut qdf_spinlock));
    qdf_mem_zero((((((&raw mut (*(adapter)).apf_context)) as *mut hdd_apf_context)) as *mut core::ffi::c_void), (((88u64)) as u32));
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_apf_capabilities_cb(mut context: *mut core::ffi::c_void, mut data: *mut sir_apf_get_offload) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut apf_offload_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut apf_offload_priv);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    request = osif_request_get(context);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"hdd_get_apf_capabilities_cb\0".as_ptr()) as *const u8));
        return;
    }
    r#priv = ((osif_request_priv(request)) as *mut apf_offload_priv);
    (*(r#priv)).apf_get_offload = (*(data));
    osif_request_complete(request);
    osif_request_put(request);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 114
unsafe extern "C" fn hdd_post_get_apf_capabilities_rsp(mut hdd_ctx: *mut hdd_context, mut apf_get_offload: *mut sir_apf_get_offload) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nl_buf_len: u32 = 0 as u32;
    '__lbl_nla_put_failure: {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        nl_buf_len = (((((16 as u64)) as i32)) as u32);
        { let __old = nl_buf_len; let __nv = __old.wrapping_add((((16 as u64)) as u32)); nl_buf_len = __nv; __nv };
        skb = cfg80211_vendor_cmd_alloc_reply_skb((*(hdd_ctx)).wiphy, ((nl_buf_len) as i32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"hdd_post_get_apf_capabilities_rsp\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        (*(hdd_ctx)).apf_version = (*(apf_get_offload)).apf_version;
        __qdf_trace_noop((((51 as i32)) as u32), ((b"APF Version: %u APF max bytes: %u\0".as_ptr()) as *const u8), (*(apf_get_offload)).apf_version, (*(apf_get_offload)).max_bytes_for_apf_inst);
        if (((nla_put_u32(skb, (4 as i32), (*(apf_get_offload)).max_bytes_for_apf_inst)) != 0) || ((nla_put_u32(skb, (2 as i32), (*(apf_get_offload)).apf_version)) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put failure\0".as_ptr()) as *const u8), ((b"hdd_post_get_apf_capabilities_rsp\0".as_ptr()) as *const u8));
            break '__lbl_nla_put_failure;
        }
        cfg80211_vendor_cmd_reply(skb);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
        return (0 as i32);
    } // label: nla_put_failure
    kfree_skb(skb);
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 160
unsafe extern "C" fn hdd_get_apf_capabilities(mut hdd_ctx: *mut hdd_context) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut apf_offload_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut apf_offload_priv);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((12u64)) as u32);
__init.timeout_ms = (((1000 as i32)) as u32);
__init } };
    '__lbl_cleanup: {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to allocate request\0".as_ptr()) as *const u8), ((b"hdd_get_apf_capabilities\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        cookie = osif_request_cookie(request);
        status = sme_get_apf_capabilities((*(hdd_ctx)).mac_handle, Some(hdd_get_apf_capabilities_cb), cookie);
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to retrieve APF caps\0".as_ptr()) as *const u8), ((b"hdd_get_apf_capabilities\0".as_ptr()) as *const u8));
            ret = qdf_status_to_os_return(status);
            break '__lbl_cleanup;
        }
        ret = osif_request_wait_for_response(request);
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Target response timed out\0".as_ptr()) as *const u8), ((b"hdd_get_apf_capabilities\0".as_ptr()) as *const u8));
            break '__lbl_cleanup;
        }
        r#priv = ((osif_request_priv(request)) as *mut apf_offload_priv);
        ret = hdd_post_get_apf_capabilities_rsp(hdd_ctx, (((&raw mut (*(r#priv)).apf_get_offload)) as *mut sir_apf_get_offload));
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to post get apf capabilities\0".as_ptr()) as *const u8), ((b"hdd_get_apf_capabilities\0".as_ptr()) as *const u8));
        }
    } // label: cleanup
    osif_request_put(request);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret;
    0 as i32
}

// source line 221
unsafe extern "C" fn hdd_set_reset_apf_offload(mut hdd_ctx: *mut hdd_context, mut tb: *mut *mut nlattr, mut adapter: *mut hdd_adapter) -> i32 {
    let mut apf_set_offload: sir_apf_set_offload = core::mem::zeroed::<sir_apf_set_offload>();
    let mut status: u32 = 0 as u32;
    let mut prog_len: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__lbl_fail: {
        '__lbl_post_sme: {
            apf_set_offload = { let mut __init: sir_apf_set_offload = core::mem::zeroed();
__init.session_id = (0 as u8);
__init };
            ret = (0 as i32);
            if (!(hdd_cm_is_vdev_associated((*(adapter)).deflink))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not in Connected state!\0".as_ptr()) as *const u8), ((b"hdd_set_reset_apf_offload\0".as_ptr()) as *const u8));
                return ((524 as i32)).wrapping_neg();
            }
            if (!(!((*(tb).wrapping_offset(((4 as i32)) as isize))).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr apf packet size failed\0".as_ptr()) as *const u8), ((b"hdd_set_reset_apf_offload\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            (apf_set_offload).session_id = (*((*(adapter)).deflink)).vdev_id;
            (apf_set_offload).total_length = nla_get_u32((((*(tb).wrapping_offset(((4 as i32)) as isize))) as *const nlattr));
            if (!(((apf_set_offload).total_length) != 0)) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"APF reset packet\0".as_ptr()) as *const u8));
                break '__lbl_post_sme;
            }
            if (!(!((*(tb).wrapping_offset(((6 as i32)) as isize))).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr apf program failed\0".as_ptr()) as *const u8), ((b"hdd_set_reset_apf_offload\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            prog_len = ((nla_len((((*(tb).wrapping_offset(((6 as i32)) as isize))) as *const nlattr))) as i32);
            (apf_set_offload).program = ((__qdf_mem_malloc((((1u64)).wrapping_mul(((prog_len) as u64))), ((b"hdd_set_reset_apf_offload\0".as_ptr()) as *const u8), (((258 as i32)) as u32))) as *mut u8);
            if (!(!((apf_set_offload).program).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            (apf_set_offload).current_length = ((prog_len) as u32);
            nla_memcpy((((apf_set_offload).program) as *mut core::ffi::c_void), (((*(tb).wrapping_offset(((6 as i32)) as isize))) as *const nlattr), prog_len);
            if (!(!((*(tb).wrapping_offset(((3 as i32)) as isize))).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr filter id failed\0".as_ptr()) as *const u8), ((b"hdd_set_reset_apf_offload\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            (apf_set_offload).filter_id = nla_get_u32((((*(tb).wrapping_offset(((3 as i32)) as isize))) as *const nlattr));
            if (!(!((*(tb).wrapping_offset(((5 as i32)) as isize))).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr current offset failed\0".as_ptr()) as *const u8), ((b"hdd_set_reset_apf_offload\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            (apf_set_offload).current_offset = nla_get_u32((((*(tb).wrapping_offset(((5 as i32)) as isize))) as *const nlattr));
        } // label: post_sme
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Posting, session_id: %d APF Version: %d filter ID: %d total_len: %d current_len: %d offset: %d\0".as_ptr()) as *const u8), (((apf_set_offload).session_id) as i32), (apf_set_offload).version, (apf_set_offload).filter_id, (apf_set_offload).total_length, (apf_set_offload).current_length, (apf_set_offload).current_offset);
        status = sme_set_apf_instructions((*(hdd_ctx)).mac_handle, (((&raw mut (apf_set_offload))) as *mut sir_apf_set_offload));
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sme_set_apf_instructions failed(err=%d)\0".as_ptr()) as *const u8), ((b"hdd_set_reset_apf_offload\0".as_ptr()) as *const u8), status);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    } // label: fail
    if ((apf_set_offload).current_length) != 0 {
        __qdf_mem_free((((apf_set_offload).program) as *mut core::ffi::c_void));
    }
    if (!((ret) != 0)) {
        (*(hdd_ctx)).apf_enabled_v2 = ((1 as i32)) != 0;
    }
    return ret;
    0 as i32
}

// source line 318
unsafe extern "C" fn hdd_enable_disable_apf(mut adapter: *mut hdd_adapter, mut apf_enable: bool) -> i32 {
    let mut status: u32 = sme_set_apf_enable_disable(hdd_adapter_get_mac_handle(adapter), (*((*(adapter)).deflink)).vdev_id, apf_enable);
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to post sme apf enable/disable message (status-%d)\0".as_ptr()) as *const u8), ((b"hdd_enable_disable_apf\0".as_ptr()) as *const u8), status);
        return ((22 as i32)).wrapping_neg();
    }
    ((*(adapter)).apf_context).apf_enabled = apf_enable;
    return (0 as i32);
}

// source line 347
unsafe extern "C" fn hdd_apf_write_memory(mut adapter: *mut hdd_adapter, mut tb: *mut *mut nlattr) -> i32 {
    let mut write_mem_params: wmi_apf_write_memory_params = { let mut __init: wmi_apf_write_memory_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = (0 as i32);
    (write_mem_params).vdev_id = (*((*(adapter)).deflink)).vdev_id;
    if ((*(adapter)).apf_context).apf_enabled {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Cannot get/set when APF interpreter is enabled\0".as_ptr()) as *const u8), ((b"hdd_apf_write_memory\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(tb).wrapping_offset(((7 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr program length failed\0".as_ptr()) as *const u8), ((b"hdd_apf_write_memory\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (write_mem_params).program_len = nla_get_u32((((*(tb).wrapping_offset(((7 as i32)) as isize))) as *const nlattr));
    if (!(!((*(tb).wrapping_offset(((5 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr apf packet size failed\0".as_ptr()) as *const u8), ((b"hdd_apf_write_memory\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (write_mem_params).addr_offset = nla_get_u32((((*(tb).wrapping_offset(((5 as i32)) as isize))) as *const nlattr));
    if (!(!((*(tb).wrapping_offset(((6 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr apf program failed\0".as_ptr()) as *const u8), ((b"hdd_apf_write_memory\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (write_mem_params).length = ((nla_len((((*(tb).wrapping_offset(((6 as i32)) as isize))) as *const nlattr))) as u32);
    if (!(((write_mem_params).length) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Program attr with empty data\0".as_ptr()) as *const u8), ((b"hdd_apf_write_memory\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (write_mem_params).buf = ((__qdf_mem_malloc((((1u64)).wrapping_mul((((write_mem_params).length) as u64))), ((b"hdd_apf_write_memory\0".as_ptr()) as *const u8), (((387 as i32)) as u32))) as *mut u8);
    if (!(!((write_mem_params).buf).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    nla_memcpy((((write_mem_params).buf) as *mut core::ffi::c_void), (((*(tb).wrapping_offset(((6 as i32)) as isize))) as *const nlattr), (((write_mem_params).length) as i32));
    (write_mem_params).apf_version = (*(hdd_ctx)).apf_version;
    status = sme_apf_write_work_memory(hdd_adapter_get_mac_handle(adapter), (((&raw mut (write_mem_params))) as *mut wmi_apf_write_memory_params));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to retrieve APF caps\0".as_ptr()) as *const u8), ((b"hdd_apf_write_memory\0".as_ptr()) as *const u8));
        ret = ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Writing successful into APF work memory from offset 0x%X:\0".as_ptr()) as *const u8), (write_mem_params).addr_offset);
    qdf_trace_hex_dump((((51 as i32)) as u32), (((8 as i32)) as u32), (((write_mem_params).buf) as *mut core::ffi::c_void), (((write_mem_params).length) as i32));
    if !((write_mem_params).buf).is_null() {
        __qdf_mem_free((((write_mem_params).buf) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 422
unsafe extern "C" fn hdd_apf_read_memory_callback(mut hdd_context: *mut core::ffi::c_void, mut evt: *mut wmi_apf_read_memory_resp_event_params) {
    let mut hdd_ctx: *mut hdd_context = ((hdd_context) as *mut hdd_context);
    let mut context: *mut hdd_apf_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_apf_context);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pkt_offset: u32 = 0 as u32;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (((__wlan_hdd_validate_context(hdd_ctx, ((b"hdd_apf_read_memory_callback\0".as_ptr()) as *const u8))) != 0) || ((!(!(evt).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD context is invalid or event buf(%pK) is null\0".as_ptr()) as *const u8), ((b"hdd_apf_read_memory_callback\0".as_ptr()) as *const u8), evt);
        return;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, (*(evt)).vdev_id);
    if (((!(!(link_info).is_null()))) || ((__hdd_validate_adapter((*(link_info)).adapter, ((b"hdd_apf_read_memory_callback\0".as_ptr()) as *const u8))) != 0)) {
        return;
    }
    context = (((&raw mut (*((*(link_info)).adapter)).apf_context)) as *mut hdd_apf_context);
    if (((*(context)).magic) != ((((72831828 as i32)) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Caller timed out or corrupt magic, simply return\0".as_ptr()) as *const u8), ((b"hdd_apf_read_memory_callback\0".as_ptr()) as *const u8));
        return;
    }
    if (((*(evt)).offset) < ((*(context)).offset)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Offset in read event(%d) smaller than offset in request(%d)!\0".as_ptr()) as *const u8), ((b"hdd_apf_read_memory_callback\0".as_ptr()) as *const u8), (*(evt)).offset, (*(context)).offset);
        return;
    }
    pkt_offset = (((*(evt)).offset).wrapping_sub((*(context)).offset));
    if ((((pkt_offset) > ((*(context)).buf_len))) || ((((((*(context)).buf_len).wrapping_sub(pkt_offset))) < ((*(evt)).length)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Read chunk exceeding allocated space\0".as_ptr()) as *const u8), ((b"hdd_apf_read_memory_callback\0".as_ptr()) as *const u8));
        return;
    }
    buf_ptr = ((*(context)).buf).wrapping_offset((pkt_offset) as isize);
    qdf_mem_copy(((buf_ptr) as *mut core::ffi::c_void), (((*(evt)).data) as *const core::ffi::c_void), (*(evt)).length);
    if (!((*(evt)).more_data)) {
        (*(context)).magic = (0 as u32);
        qdf_event_set((((&raw mut (*(context)).qdf_apf_event)) as *mut qdf_evt));
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 489
unsafe extern "C" fn hdd_apf_read_memory(mut adapter: *mut hdd_adapter, mut tb: *mut *mut nlattr) -> i32 {
    let mut read_mem_params: wmi_apf_read_memory_params = core::mem::zeroed::<wmi_apf_read_memory_params>();
    let mut context: *mut hdd_apf_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_apf_context);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut status: u32 = 0 as u32;
    let mut nl_buf_len: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut bufptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    '__lbl_fail: {
        read_mem_params = { let mut __init: wmi_apf_read_memory_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
        context = (((&raw mut (*(adapter)).apf_context)) as *mut hdd_apf_context);
        hdd_ctx = (*(adapter)).hdd_ctx;
        nl_buf_len = (((((16 as u64)) as i32)) as u64);
        ret = (0 as i32);
        skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        mac_handle = hdd_adapter_get_mac_handle(adapter);
        if (!(!(mac_handle).is_null())) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"mac ctx NULL\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (*(context)).apf_enabled {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Cannot get/set while interpreter is enabled\0".as_ptr()) as *const u8), ((b"hdd_apf_read_memory\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        (read_mem_params).vdev_id = (*((*(adapter)).deflink)).vdev_id;
        if (!(!((*(tb).wrapping_offset(((5 as i32)) as isize))).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr apf memory offset failed\0".as_ptr()) as *const u8), ((b"hdd_apf_read_memory\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        (read_mem_params).addr_offset = nla_get_u32((((*(tb).wrapping_offset(((5 as i32)) as isize))) as *const nlattr));
        if (((read_mem_params).addr_offset) > ((((4096 as i32)) as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr apf memory offset should be less than %d\0".as_ptr()) as *const u8), ((b"hdd_apf_read_memory\0".as_ptr()) as *const u8), (4096 as i32));
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!((*(tb).wrapping_offset(((4 as i32)) as isize))).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr apf packet size failed\0".as_ptr()) as *const u8), ((b"hdd_apf_read_memory\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        (read_mem_params).length = nla_get_u32((((*(tb).wrapping_offset(((4 as i32)) as isize))) as *const nlattr));
        if (!(((read_mem_params).length) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: apf read length cannot be zero!\0".as_ptr()) as *const u8), ((b"hdd_apf_read_memory\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        bufptr = ((__qdf_mem_malloc((((read_mem_params).length) as u64), ((b"hdd_apf_read_memory\0".as_ptr()) as *const u8), (((536 as i32)) as u32))) as *mut u8);
        if (!(!(bufptr).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        qdf_event_reset((((&raw mut (*(context)).qdf_apf_event)) as *mut qdf_evt));
        (*(context)).offset = (read_mem_params).addr_offset;
        (*(context)).buf = bufptr;
        (*(context)).buf_len = (read_mem_params).length;
        (*(context)).magic = (((72831828 as i32)) as u32);
        status = sme_apf_read_work_memory(mac_handle, (((&raw mut (read_mem_params))) as *mut wmi_apf_read_memory_params), Some(hdd_apf_read_memory_callback));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to post sme APF read memory message (status-%d)\0".as_ptr()) as *const u8), ((b"hdd_apf_read_memory\0".as_ptr()) as *const u8), status);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        status = qdf_wait_for_event_completion((((&raw mut (*(context)).qdf_apf_event)) as *mut qdf_evt), (((10000 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Target response timed out\0".as_ptr()) as *const u8), ((b"hdd_apf_read_memory\0".as_ptr()) as *const u8));
            (*(context)).magic = (0 as u32);
            ret = ((110 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        { let __old = nl_buf_len; let __nv = __old.wrapping_add((8 as u64)); nl_buf_len = __nv; __nv };
        { let __old = nl_buf_len; let __nv = __old.wrapping_add((((((*(context)).buf_len).wrapping_add((((((4 as u64)) as i32)) as u32)))) as u64)); nl_buf_len = __nv; __nv };
        skb = cfg80211_vendor_cmd_alloc_reply_skb((*(hdd_ctx)).wiphy, ((nl_buf_len) as i32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"hdd_apf_read_memory\0".as_ptr()) as *const u8));
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        if (((nla_put_u32(skb, (1 as i32), (((4 as i32)) as u32))) != 0) || ((nla_put(skb, (6 as i32), (((read_mem_params).length) as i32), (((*(context)).buf) as *const core::ffi::c_void))) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail\0".as_ptr()) as *const u8), ((b"hdd_apf_read_memory\0".as_ptr()) as *const u8));
            kfree_skb(skb);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        cfg80211_vendor_cmd_reply(skb);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Reading APF work memory from offset 0x%X:\0".as_ptr()) as *const u8), (read_mem_params).addr_offset);
        qdf_trace_hex_dump((((51 as i32)) as u32), (((8 as i32)) as u32), (((*(context)).buf) as *mut core::ffi::c_void), (((read_mem_params).length) as i32));
    } // label: fail
    if !((*(context)).buf).is_null() {
        __qdf_mem_free((((*(context)).buf) as *mut core::ffi::c_void));
        (*(context)).buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    return ret;
    0 as i32
}

// source line 609
unsafe extern "C" fn __wlan_hdd_cfg80211_apf_offload(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut tb: [*mut nlattr; 8] = core::mem::zeroed::<[*mut nlattr; 8]>();
    let mut ret_val: i32 = (0 as i32);
    let mut apf_subcmd: i32 = 0 as i32;
    let mut context: *mut hdd_apf_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_apf_context);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    if (!(!(adapter).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Adapter is null\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_apf_offload\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    context = (((&raw mut (*(adapter)).apf_context)) as *mut hdd_apf_context);
    ret_val = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_apf_offload\0".as_ptr()) as *const u8));
    if (ret_val) != 0 {
        return ret_val;
    }
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_apf_offload\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(ucfg_pmo_is_apf_enabled((*(hdd_ctx)).psoc))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: APF is not supported or disabled through INI\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_apf_offload\0".as_ptr()) as *const u8));
        return ((524 as i32)).wrapping_neg();
    }
    if (!((((((*(adapter)).device_mode) == ((0 as u32)))) || ((((*(adapter)).device_mode) == ((((2 as i32)) as u32))))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: APF only supported in STA or P2P CLI modes!\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_apf_offload\0".as_ptr()) as *const u8));
        return ((524 as i32)).wrapping_neg();
    }
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (7 as i32), ((data) as *const nlattr), data_len, (((&raw const (wlan_hdd_apf_offload_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ATTR\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_apf_offload\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr apf sub-command failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_apf_offload\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    apf_subcmd = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as i32);
    qdf_spin_lock((((&raw mut (*(context)).lock)) as *mut qdf_spinlock), ((b"__wlan_hdd_cfg80211_apf_offload\0".as_ptr()) as *const u8));
    if (*(context)).cmd_in_progress {
        qdf_spin_unlock((((&raw mut (*(context)).lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Another cmd in progress for same session!\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_apf_offload\0".as_ptr()) as *const u8));
        return ((11 as i32)).wrapping_neg();
    }
    (*(context)).cmd_in_progress = ((1 as i32)) != 0;
    qdf_spin_unlock((((&raw mut (*(context)).lock)) as *mut qdf_spinlock));
    match ((apf_subcmd) as i128) {
        1 => '__kf_sw_1: {
            ret_val = hdd_set_reset_apf_offload(hdd_ctx, (((&raw mut (tb))) as *mut *mut nlattr), adapter);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ret_val = hdd_get_apf_capabilities(hdd_ctx);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ret_val = hdd_apf_write_memory(adapter, (((&raw mut (tb))) as *mut *mut nlattr));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ret_val = hdd_apf_read_memory(adapter, (((&raw mut (tb))) as *mut *mut nlattr));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            ret_val = hdd_enable_disable_apf(adapter, ((1 as i32)) != 0);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret_val = hdd_enable_disable_apf(adapter, ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unknown APF Sub-command: %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_apf_offload\0".as_ptr()) as *const u8), apf_subcmd);
            ret_val = ((524 as i32)).wrapping_neg();
        },
    }
    qdf_spin_lock((((&raw mut (*(context)).lock)) as *mut qdf_spinlock), ((b"__wlan_hdd_cfg80211_apf_offload\0".as_ptr()) as *const u8));
    (*(context)).cmd_in_progress = ((0 as i32)) != 0;
    qdf_spin_unlock((((&raw mut (*(context)).lock)) as *mut qdf_spinlock));
    return ret_val;
}

// source line 707
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_apf_offload(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_apf_offload\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_apf_offload(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_apf_offload\0".as_ptr()) as *const u8));
    return errno;
}

