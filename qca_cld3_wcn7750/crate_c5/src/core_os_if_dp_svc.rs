// ===========================================================================
// LAYER 1: Module Core Logic — os_if_dp_svc
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/dp/src/os_if_dp_svc.c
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
    pub static set_service_class_cmd_policy: [nla_policy; 3] = unsafe { { let mut __init: [nla_policy; 3] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init[2].r#type = (((8 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static set_service_class_params_policy: [nla_policy; 20] = unsafe { { let mut __init: [nla_policy; 20] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init[2].r#type = (((3 as i32)) as u8);
__init[3].r#type = (((3 as i32)) as u8);
__init[4].r#type = (((3 as i32)) as u8);
__init[5].r#type = (((3 as i32)) as u8);
__init[6].r#type = (((3 as i32)) as u8);
__init[7].r#type = (((3 as i32)) as u8);
__init[8].r#type = (((3 as i32)) as u8);
__init[9].r#type = (((1 as i32)) as u8);
__init[10].r#type = (((3 as i32)) as u8);
__init[11].r#type = (((3 as i32)) as u8);
__init[12].r#type = (((3 as i32)) as u8);
__init[13].r#type = (((3 as i32)) as u8);
__init[14].r#type = (((3 as i32)) as u8);
__init[15].r#type = (((1 as i32)) as u8);
__init[16].r#type = (((1 as i32)) as u8);
__init[17].r#type = (((3 as i32)) as u8);
__init[18].r#type = (((1 as i32)) as u8);
__init[19].r#type = (((1 as i32)) as u8);
__init } };
}
pub use __globals::set_service_class_cmd_policy;
pub use __globals::set_service_class_params_policy;

// source line 56
unsafe extern "C" fn is_lapb_enabled() -> bool {
    let mut soc: *mut dp_soc = ((__cds_get_context((((71 as i32)) as u32), ((b"is_lapb_enabled\0".as_ptr()) as *const u8))) as *mut dp_soc);
    let mut cfg: *mut wlan_cfg_dp_soc_ctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cfg_dp_soc_ctxt);
    if (!(!(soc).is_null())) {
        return ((0 as i32)) != 0;
    }
    cfg = (*(soc)).wlan_cfg_ctx;
    return wlan_cfg_is_lapb_enabled(cfg);
}

// source line 68
unsafe extern "C" fn svc_validate_data(mut svc_data: *mut dp_svc_data) -> u32 {
    if (!(((((((*(svc_data)).flags) as u64)) & ((7 as u64)))) != 0)) {
        return (((4 as i32)) as u32);
    }
    if ((((((*(svc_data)).flags) as u64)) & ((1 as u64)))) != 0 {
        if (!(is_lapb_enabled())) {
            return (((4 as i32)) as u32);
        }
        if (((((*(svc_data)).buffer_latency_tolerance) < ((((1 as i32)) as u32)))) || ((((*(svc_data)).buffer_latency_tolerance) > ((((1000 as i32)) as u32))))) {
            return (((4 as i32)) as u32);
        }
    }
    if ((((((*(svc_data)).flags) as u64)) & ((2 as u64)))) != 0 {
        if (!(is_lapb_enabled())) {
            return (((4 as i32)) as u32);
        }
        if (((!(((((((*(svc_data)).flags) as u64)) & ((4 as u64)))) != 0))) || ((!(((((((*(svc_data)).flags) as u64)) & ((1 as u64)))) != 0)))) {
            return (((4 as i32)) as u32);
        }
        if (((((*(svc_data)).app_ind_default_dscp) as i32)) >= ((64 as i32))) {
            return (((4 as i32)) as u32);
        }
    }
    if ((((((*(svc_data)).flags) as u64)) & ((4 as u64)))) != 0 {
        if (!(is_lapb_enabled())) {
            return (((4 as i32)) as u32);
        }
        if (((!(((((((*(svc_data)).flags) as u64)) & ((2 as u64)))) != 0))) || ((!(((((((*(svc_data)).flags) as u64)) & ((1 as u64)))) != 0)))) {
            return (((4 as i32)) as u32);
        }
        if (((((*(svc_data)).app_ind_special_dscp) as i32)) >= ((64 as i32))) {
            return (((4 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 110
#[inline(always)]
unsafe extern "C" fn os_if_dp_service_class_set_cmd(mut svc_params: *mut *mut nlattr) -> u32 {
    let mut cmd_id: u32 = 0 as u32;
    let mut status: u32 = (0 as u32);
    let mut tb: [*mut nlattr; 33] = core::mem::zeroed::<[*mut nlattr; 33]>();
    let mut svc_data: dp_svc_data = core::mem::zeroed::<dp_svc_data>();
    let mut ret: i32 = 0 as i32;
    cmd_id = (((2 as i32)) as u32);
    if (!(!((*(svc_params).wrapping_offset((cmd_id) as isize))).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: service parameters not available\0".as_ptr()) as *const u8), ((b"os_if_dp_service_class_set_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ret = wlan_cfg80211_nla_parse_nested((((&raw mut (tb))) as *mut *mut nlattr), (19 as i32), (((*(svc_params).wrapping_offset((cmd_id) as isize))) as *const nlattr), (((&raw const (set_service_class_params_policy))) as *const nla_policy));
    if (ret) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla parse failed\0".as_ptr()) as *const u8), ((b"os_if_dp_service_class_set_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    cmd_id = (((1 as i32)) as u32);
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((cmd_id) as isize))).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: service class id is missing\0".as_ptr()) as *const u8), ((b"os_if_dp_service_class_set_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (svc_data).svc_id = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((cmd_id) as isize))) as *const nlattr));
    (svc_data).flags = (((8 as u64)) as u32);
    cmd_id = (((17 as i32)) as u32);
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((cmd_id) as isize))).is_null() {
        (svc_data).buffer_latency_tolerance = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((cmd_id) as isize))) as *const nlattr));
        { let __lp = ((&raw mut (svc_data).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
    }
    cmd_id = (((18 as i32)) as u32);
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((cmd_id) as isize))).is_null() {
        (svc_data).app_ind_default_dscp = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((cmd_id) as isize))) as *const nlattr));
        { let __lp = ((&raw mut (svc_data).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
    }
    cmd_id = (((19 as i32)) as u32);
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((cmd_id) as isize))).is_null() {
        (svc_data).app_ind_special_dscp = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((cmd_id) as isize))) as *const nlattr));
        { let __lp = ((&raw mut (svc_data).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as u64)) as u32))); *__lp = __nv; __nv };
    }
    status = svc_validate_data((((&raw mut (svc_data))) as *mut dp_svc_data));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input data\0".as_ptr()) as *const u8), ((b"os_if_dp_service_class_set_cmd\0".as_ptr()) as *const u8));
        return status;
    }
    return ucfg_dp_svc_add((((&raw mut (svc_data))) as *mut dp_svc_data));
}

// source line 170
#[inline(always)]
unsafe extern "C" fn os_if_dp_service_class_del_cmd(mut svc_params: *mut *mut nlattr) -> u32 {
    let mut cmd_id: u32 = 0 as u32;
    let mut tb: [*mut nlattr; 33] = core::mem::zeroed::<[*mut nlattr; 33]>();
    let mut svc_id: u8 = (((255 as i32)) as u8);
    let mut ret: i32 = 0 as i32;
    cmd_id = (((2 as i32)) as u32);
    if (!(!((*(svc_params).wrapping_offset((cmd_id) as isize))).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: service parameters not available\0".as_ptr()) as *const u8), ((b"os_if_dp_service_class_del_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ret = wlan_cfg80211_nla_parse_nested((((&raw mut (tb))) as *mut *mut nlattr), (19 as i32), (((*(svc_params).wrapping_offset((cmd_id) as isize))) as *const nlattr), (((&raw const (set_service_class_params_policy))) as *const nla_policy));
    if (ret) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla parse failed\0".as_ptr()) as *const u8), ((b"os_if_dp_service_class_del_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    cmd_id = (((1 as i32)) as u32);
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((cmd_id) as isize))).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: service_id not present\0".as_ptr()) as *const u8), ((b"os_if_dp_service_class_del_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    svc_id = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((cmd_id) as isize))) as *const nlattr));
    return ucfg_dp_svc_remove(svc_id);
}

// source line 204
#[inline(always)]
unsafe extern "C" fn os_if_dp_service_class_get_cmd(mut wiphy: *mut wiphy, mut svc_params: *mut *mut nlattr) -> u32 {
    let mut cmd_id: u32 = 0 as u32;
    let mut tb: [*mut nlattr; 33] = core::mem::zeroed::<[*mut nlattr; 33]>();
    let mut svc_id: u8 = (((255 as i32)) as u8);
    let mut svc_table: [dp_svc_data; 32] = { let mut __init: [dp_svc_data; 32] = core::mem::zeroed();
__init };
    let mut i: u8 = 0 as u8;
    let mut count: u8 = 0 as u8;
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut svc_info: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut svc_params_resp: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut ret: i32 = 0 as i32;
    cmd_id = (((2 as i32)) as u32);
    if !((*(svc_params).wrapping_offset((cmd_id) as isize))).is_null() {
        ret = wlan_cfg80211_nla_parse_nested((((&raw mut (tb))) as *mut *mut nlattr), (19 as i32), (((*(svc_params).wrapping_offset((cmd_id) as isize))) as *const nlattr), (((&raw const (set_service_class_params_policy))) as *const nla_policy));
        if (ret) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla parse failed\0".as_ptr()) as *const u8), ((b"os_if_dp_service_class_get_cmd\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        cmd_id = (((1 as i32)) as u32);
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((cmd_id) as isize))).is_null() {
            svc_id = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((cmd_id) as isize))) as *const nlattr));
        }
    }
    count = ucfg_dp_svc_get(svc_id, (((&raw mut (svc_table))) as *mut dp_svc_data), (((32 as i32)) as u16));
    if (((!((count) != 0))) && (((((svc_id) as i32)) != ((255 as i32))))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No service class found\0".as_ptr()) as *const u8), ((b"os_if_dp_service_class_get_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, (((3760 as u64)) as i32));
    if (!(!(skb).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: alloc failed\0".as_ptr()) as *const u8), ((b"os_if_dp_service_class_get_cmd\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    svc_params_resp = nla_nest_start(skb, (2 as i32));
    if (!(!(svc_params_resp).is_null())) {
        kfree_skb(skb);
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((count) as i32)))) { break '__kf_loop_1; }
            svc_info = nla_nest_start(skb, ((i) as i32));
            if (!(!(svc_info).is_null())) {
                kfree_skb(skb);
                return (((4 as i32)) as u32);
            }
            nla_put_u8(skb, (1 as i32), ((*((((&raw mut (svc_table))) as *mut dp_svc_data)).wrapping_offset((i) as isize))).svc_id);
            if (((((((*((((&raw mut (svc_table))) as *mut dp_svc_data)).wrapping_offset((i) as isize))).flags) as u64)) & ((1 as u64)))) != 0 {
                nla_put_u32(skb, (17 as i32), ((*((((&raw mut (svc_table))) as *mut dp_svc_data)).wrapping_offset((i) as isize))).buffer_latency_tolerance);
            }
            if (((((((*((((&raw mut (svc_table))) as *mut dp_svc_data)).wrapping_offset((i) as isize))).flags) as u64)) & ((2 as u64)))) != 0 {
                nla_put_u8(skb, (18 as i32), ((*((((&raw mut (svc_table))) as *mut dp_svc_data)).wrapping_offset((i) as isize))).app_ind_default_dscp);
            }
            if (((((((*((((&raw mut (svc_table))) as *mut dp_svc_data)).wrapping_offset((i) as isize))).flags) as u64)) & ((4 as u64)))) != 0 {
                nla_put_u8(skb, (19 as i32), ((*((((&raw mut (svc_table))) as *mut dp_svc_data)).wrapping_offset((i) as isize))).app_ind_special_dscp);
            }
            nla_nest_end(skb, svc_info);
        }
    }
    nla_nest_end(skb, svc_params_resp);
    cfg80211_vendor_cmd_reply(skb);
    return (0 as u32);
}

// source line 277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_dp_service_class_cmd(mut wiphy: *mut wiphy, mut data: *const core::ffi::c_void, mut data_len: i32) -> u32 {
    let mut tb: [*mut nlattr; 3] = core::mem::zeroed::<[*mut nlattr; 3]>();
    let mut status: u32 = (0 as u32);
    let mut cmd_id: u32 = 0 as u32;
    let mut op_type: u8 = 0 as u8;
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (2 as i32), ((data) as *const nlattr), data_len, (((&raw const (set_service_class_cmd_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid service class attr\0".as_ptr()) as *const u8), ((b"os_if_dp_service_class_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    cmd_id = (((1 as i32)) as u32);
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((cmd_id) as isize))).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: operation not specified\0".as_ptr()) as *const u8), ((b"os_if_dp_service_class_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    op_type = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((cmd_id) as isize))) as *const nlattr));
    match ((((op_type) as i32)) as i128) {
        0 => '__kf_sw_1: {
            status = os_if_dp_service_class_set_cmd((((&raw mut (tb))) as *mut *mut nlattr));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            status = os_if_dp_service_class_del_cmd((((&raw mut (tb))) as *mut *mut nlattr));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            status = os_if_dp_service_class_get_cmd(wiphy, (((&raw mut (tb))) as *mut *mut nlattr));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid operation type\0".as_ptr()) as *const u8), ((b"os_if_dp_service_class_cmd\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        },
    }
    return status;
}

