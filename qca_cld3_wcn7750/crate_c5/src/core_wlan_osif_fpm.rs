// ===========================================================================
// LAYER 1: Module Core Logic — wlan_osif_fpm
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/dp/src/wlan_osif_fpm.c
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
    pub static fpm_policy: [nla_policy; 6] = unsafe { { let mut __init: [nla_policy; 6] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init[2].r#type = (((4 as i32)) as u8);
__init[3].r#type = (((8 as i32)) as u8);
__init[4].r#type = (((8 as i32)) as u8);
__init[5].r#type = (((8 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static fpm_policy_param: [nla_policy; 10] = unsafe { { let mut __init: [nla_policy; 10] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init[9].r#type = (((1 as i32)) as u8);
__init[2].r#type = (((3 as i32)) as u8);
__init[3].r#type = (((11 as i32)) as u8);
__init[3].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[3], (((16u64)) as i16));
nla_policy::__fld_set_max(&raw mut __init[3], (((16u64)) as i16));
__init[4].r#type = (((2 as i32)) as u8);
__init[5].r#type = (((3 as i32)) as u8);
__init[6].r#type = (((11 as i32)) as u8);
__init[6].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[6], (((16u64)) as i16));
nla_policy::__fld_set_max(&raw mut __init[6], (((16u64)) as i16));
__init[7].r#type = (((2 as i32)) as u8);
__init[8].r#type = (((1 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static fpm_policy_config: [nla_policy; 3] = unsafe { { let mut __init: [nla_policy; 3] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init[2].r#type = (((1 as i32)) as u8);
__init } };
}
pub use __globals::fpm_policy;
pub use __globals::fpm_policy_param;
pub use __globals::fpm_policy_config;

// source line 61
unsafe extern "C" fn osif_fpm_convert_proto_uton(mut qca_proto: u32, mut proto: *mut u8) -> u32 {
    match ((qca_proto) as i128) {
        0 => '__kf_sw_1: {
            (*(proto)) = (((17 as i32)) as u8);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(proto)) = (((6 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid user proto\0".as_ptr()) as *const u8), ((b"osif_fpm_convert_proto_uton\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 80
unsafe extern "C" fn osif_fpm_convert_proto_ntou(mut proto: u8, mut qca_proto: *mut u8) -> u32 {
    match ((((proto) as i32)) as i128) {
        17 => '__kf_sw_1: {
            (*(qca_proto)) = (0 as u8);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            (*(qca_proto)) = (((1 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid user proto\0".as_ptr()) as *const u8), ((b"osif_fpm_convert_proto_ntou\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 97
unsafe extern "C" fn osif_fpm_parse_policy_params(mut tb: *mut *mut nlattr, mut policy: *mut dp_policy) -> i32 {
    let mut policy_type: u32 = 0 as u32;
    let mut attr_id: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    attr_id = (((9 as i32)) as u32);
    if !((*(tb).wrapping_offset((attr_id) as isize))).is_null() {
        (*(policy)).prio = nla_get_u8((((*(tb).wrapping_offset((attr_id) as isize))) as *const nlattr));
    } else {
        (*(policy)).prio = (((3 as i32)) as u8);
    }
    attr_id = (((1 as i32)) as u32);
    if !((*(tb).wrapping_offset((attr_id) as isize))).is_null() {
        policy_type = ((nla_get_u8((((*(tb).wrapping_offset((attr_id) as isize))) as *const nlattr))) as u32);
    } else {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: invalid policy type\0".as_ptr()) as *const u8), ((b"osif_fpm_parse_policy_params\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    match ((policy_type) as i128) {
        0 => '__kf_sw_1: {
            { let __lp = ((&raw mut ((*(policy)).flow).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
            attr_id = (((2 as i32)) as u32);
            if !((*(tb).wrapping_offset((attr_id) as isize))).is_null() {
                { let __lp = ((&raw mut ((*(policy)).flow).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as u64)) as u32))); *__lp = __nv; __nv };
                (((*(policy)).flow).src_ip).ipv4_addr = nla_get_u32((((*(tb).wrapping_offset((attr_id) as isize))) as *const nlattr));
            }
            attr_id = (((5 as i32)) as u32);
            if !((*(tb).wrapping_offset((attr_id) as isize))).is_null() {
                { let __lp = ((&raw mut ((*(policy)).flow).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as u64)) as u32))); *__lp = __nv; __nv };
                (((*(policy)).flow).dst_ip).ipv4_addr = nla_get_u32((((*(tb).wrapping_offset((attr_id) as isize))) as *const nlattr));
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            { let __lp = ((&raw mut ((*(policy)).flow).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
            attr_id = (((3 as i32)) as u32);
            if !((*(tb).wrapping_offset((attr_id) as isize))).is_null() {
                let mut saddr: in6_addr = nla_get_in6_addr((((*(tb).wrapping_offset((attr_id) as isize))) as *const nlattr));
                { let __lp = ((&raw mut ((*(policy)).flow).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as u64)) as u32))); *__lp = __nv; __nv };
                memcpy((((((&raw mut (((*(policy)).flow).src_ip).ipv6_addr)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut ((saddr).in6_u).u6_addr32)) as *mut u32)) as *const core::ffi::c_void), (16u64));
            }
            attr_id = (((6 as i32)) as u32);
            if !((*(tb).wrapping_offset((attr_id) as isize))).is_null() {
                let mut saddr: in6_addr = nla_get_in6_addr((((*(tb).wrapping_offset((attr_id) as isize))) as *const nlattr));
                { let __lp = ((&raw mut ((*(policy)).flow).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as u64)) as u32))); *__lp = __nv; __nv };
                memcpy((((((&raw mut (((*(policy)).flow).dst_ip).ipv6_addr)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut ((saddr).in6_u).u6_addr32)) as *mut u32)) as *const core::ffi::c_void), (16u64));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: invalid policy type\0".as_ptr()) as *const u8), ((b"osif_fpm_parse_policy_params\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        },
    }
    attr_id = (((4 as i32)) as u32);
    if !((*(tb).wrapping_offset((attr_id) as isize))).is_null() {
        { let __lp = ((&raw mut ((*(policy)).flow).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as u64)) as u32))); *__lp = __nv; __nv };
        ((*(policy)).flow).src_port = nla_get_u16((((*(tb).wrapping_offset((attr_id) as isize))) as *const nlattr));
    }
    attr_id = (((7 as i32)) as u32);
    if !((*(tb).wrapping_offset((attr_id) as isize))).is_null() {
        { let __lp = ((&raw mut ((*(policy)).flow).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32 as u64)) as u32))); *__lp = __nv; __nv };
        ((*(policy)).flow).dst_port = nla_get_u16((((*(tb).wrapping_offset((attr_id) as isize))) as *const nlattr));
    }
    attr_id = (((8 as i32)) as u32);
    if !((*(tb).wrapping_offset((attr_id) as isize))).is_null() {
        status = osif_fpm_convert_proto_uton(((nla_get_u8((((*(tb).wrapping_offset((attr_id) as isize))) as *const nlattr))) as u32), (((&raw mut ((*(policy)).flow).proto)) as *mut u8));
        if (((0 as u32)) == (status)) {
            { let __lp = ((&raw mut ((*(policy)).flow).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as u64)) as u32))); *__lp = __nv; __nv };
        } else {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: invalid proto\0".as_ptr()) as *const u8), ((b"osif_fpm_parse_policy_params\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 190
unsafe extern "C" fn osif_fpm_update(mut fpm: *mut fpm_table, mut fpm_policy_id_attr: *mut nlattr, mut fpm_config_attr: *mut nlattr) -> i32 {
    let mut tb: [*mut nlattr; 3] = core::mem::zeroed::<[*mut nlattr; 3]>();
    let mut policy: dp_policy = { let mut __init: dp_policy = core::mem::zeroed();
__init };
    let mut attr_id: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    attr_id = (((2 as i32)) as u32);
    if !(fpm_policy_id_attr).is_null() {
        (policy).policy_id = nla_get_u64(((fpm_policy_id_attr) as *const nlattr));
    } else {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: policy_id is mandatory for update\0".as_ptr()) as *const u8), ((b"osif_fpm_update\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ret = wlan_cfg80211_nla_parse_nested((((&raw mut (tb))) as *mut *mut nlattr), (2 as i32), ((fpm_config_attr) as *const nlattr), (((&raw const (fpm_policy_config))) as *const nla_policy));
    if (ret) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: nla_parse_nested failed\0".as_ptr()) as *const u8), ((b"osif_fpm_update\0".as_ptr()) as *const u8));
        return ret;
    }
    attr_id = (((1 as i32)) as u32);
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))).is_null() {
        { let __lp = ((&raw mut (policy).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
        (policy).target_tid = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))) as *const nlattr));
        if (((((policy).target_tid) as i32)) >= ((8 as i32))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: invalid tid value\0".as_ptr()) as *const u8), ((b"osif_fpm_update\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
    }
    attr_id = (((2 as i32)) as u32);
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))).is_null() {
        { let __lp = ((&raw mut (policy).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
        (policy).svc_id = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))) as *const nlattr));
    }
    if (!(((policy).flags) != 0)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: nothing to update\0".as_ptr()) as *const u8), ((b"osif_fpm_update\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = ucfg_fpm_policy_update(fpm, (((&raw mut (policy))) as *mut dp_policy));
    if ((status) != ((0 as u32))) {
        return qdf_status_to_os_return(status);
    }
    qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: fpm: policy-update: [flags:0x%x][prio:%d][policy_id:0x%llx][src_ip:%d][dst_ip:%d][src_port:%d][dst_port:%d][proto:%d][tid:%d][svc:%d]\0".as_ptr()) as *const u8), ((b"osif_fpm_update\0".as_ptr()) as *const u8), (policy).flags, (((policy).prio) as i32), (policy).policy_id, (((policy).flow).src_ip).ipv4_addr, (((policy).flow).dst_ip).ipv4_addr, ((((policy).flow).src_port) as i32), ((((policy).flow).dst_port) as i32), ((((policy).flow).proto) as i32), (((policy).target_tid) as i32), (((policy).svc_id) as i32));
    return (0 as i32);
}

// source line 252
unsafe extern "C" fn osif_fpm_add(mut fpm: *mut fpm_table, mut fpm_param_attr: *mut nlattr, mut fpm_config_attr: *mut nlattr, mut policy_id: *mut u64) -> i32 {
    let mut tb2: [*mut nlattr; 10] = core::mem::zeroed::<[*mut nlattr; 10]>();
    let mut tb3: [*mut nlattr; 3] = core::mem::zeroed::<[*mut nlattr; 3]>();
    let mut policy: dp_policy = { let mut __init: dp_policy = core::mem::zeroed();
__init };
    let mut attr_id: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    ret = wlan_cfg80211_nla_parse_nested((((&raw mut (tb2))) as *mut *mut nlattr), (9 as i32), ((fpm_param_attr) as *const nlattr), (((&raw const (fpm_policy_param))) as *const nla_policy));
    if (ret) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: nla_parse_nested failed\0".as_ptr()) as *const u8), ((b"osif_fpm_add\0".as_ptr()) as *const u8));
        return ret;
    }
    ret = osif_fpm_parse_policy_params((((&raw mut (tb2))) as *mut *mut nlattr), (((&raw mut (policy))) as *mut dp_policy));
    if (ret) != 0 {
        return ret;
    }
    ret = wlan_cfg80211_nla_parse_nested((((&raw mut (tb3))) as *mut *mut nlattr), (2 as i32), ((fpm_config_attr) as *const nlattr), (((&raw const (fpm_policy_config))) as *const nla_policy));
    if (ret) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: nla_parse_nested failed\0".as_ptr()) as *const u8), ((b"osif_fpm_add\0".as_ptr()) as *const u8));
        return ret;
    }
    attr_id = (((1 as i32)) as u32);
    if !((*((((&raw mut (tb3))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))).is_null() {
        { let __lp = ((&raw mut (policy).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
        (policy).target_tid = nla_get_u8((((*((((&raw mut (tb3))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))) as *const nlattr));
        if (((((policy).target_tid) as i32)) >= ((8 as i32))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: invalid tid value\0".as_ptr()) as *const u8), ((b"osif_fpm_add\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
    }
    attr_id = (((2 as i32)) as u32);
    if !((*((((&raw mut (tb3))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))).is_null() {
        { let __lp = ((&raw mut (policy).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
        (policy).svc_id = nla_get_u8((((*((((&raw mut (tb3))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))) as *const nlattr));
    }
    if (!(((policy).flags) != 0)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: no configs associated for given flow\0".as_ptr()) as *const u8), ((b"osif_fpm_add\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = ucfg_fpm_policy_add(fpm, (((&raw mut (policy))) as *mut dp_policy));
    if ((status) != ((0 as u32))) {
        return qdf_status_to_os_return(status);
    }
    qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: fpm: policy-add: [flags:0x%x][prio:%d][policy_id:0x%llx][src_ip:%d][dst_ip:%d][src_port:%d][dst_port:%d][proto:%d][tid:%d][svc:%d]\0".as_ptr()) as *const u8), ((b"osif_fpm_add\0".as_ptr()) as *const u8), (policy).flags, (((policy).prio) as i32), (policy).policy_id, (((policy).flow).src_ip).ipv4_addr, (((policy).flow).dst_ip).ipv4_addr, ((((policy).flow).src_port) as i32), ((((policy).flow).dst_port) as i32), ((((policy).flow).proto) as i32), (((policy).target_tid) as i32), (((policy).svc_id) as i32));
    (*(policy_id)) = (policy).policy_id;
    return (0 as i32);
}

// source line 319
unsafe extern "C" fn osif_send_policy_id(mut wiphy: *mut wiphy, mut policy_id: u64) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut attr: u32 = 0 as u32;
    '__lbl_put_failure: {
        skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, (((3760 as u64)) as i32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: alloc failed\0".as_ptr()) as *const u8), ((b"osif_send_policy_id\0".as_ptr()) as *const u8));
            return (2 as i32);
        }
        attr = (((2 as i32)) as u32);
        if (wlan_cfg80211_nla_put_u64(skb, ((attr) as i32), policy_id)) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: nla_put_u8 failed\0".as_ptr()) as *const u8), ((b"osif_send_policy_id\0".as_ptr()) as *const u8));
            break '__lbl_put_failure;
        }
        return cfg80211_vendor_cmd_reply(skb);
    } // label: put_failure
    kfree_skb(skb);
    return ((90 as i32)).wrapping_neg();
    0 as i32
}

// source line 343
unsafe extern "C" fn osif_fpm_del(mut fpm: *mut fpm_table, mut fpm_attr: *mut *mut nlattr) -> i32 {
    let mut policy_id: u64 = 0 as u64;
    let mut attr_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    attr_id = (((2 as i32)) as u8);
    if (!(!((*(fpm_attr).wrapping_offset((attr_id) as isize))).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: policy_id not present\0".as_ptr()) as *const u8), ((b"osif_fpm_del\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    policy_id = nla_get_u64((((*(fpm_attr).wrapping_offset((attr_id) as isize))) as *const nlattr));
    status = ucfg_fpm_policy_rem(fpm, policy_id);
    return qdf_status_to_os_return(status);
}

// source line 361
unsafe extern "C" fn osif_fpm_query(mut fpm: *mut fpm_table, mut wiphy: *mut wiphy) -> i32 {
    let mut policy: *mut dp_policy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy);
    let mut tab_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut entry_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut config_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut proto: u8 = 0 as u8;
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut attr: u32 = 0 as u32;
    let mut count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_free_skb: {
        '__lbl_nl_done: {
            skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, (((3760 as u64)) as i32));
            if (!(!(skb).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nl reply skb alloc failed\0".as_ptr()) as *const u8), ((b"osif_fpm_query\0".as_ptr()) as *const u8));
                return ((12 as i32)).wrapping_neg();
            }
            policy = ((__qdf_mem_malloc((3328 as u64), ((b"osif_fpm_query\0".as_ptr()) as *const u8), (((377 as i32)) as u32))) as *mut dp_policy);
            if (!(!(policy).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: policy memory alloc failed\0".as_ptr()) as *const u8), ((b"osif_fpm_query\0".as_ptr()) as *const u8));
                kfree_skb(skb);
                return ((12 as i32)).wrapping_neg();
            }
            count = ((ucfg_fpm_policy_get(fpm, policy, (((32 as i32)) as u8))) as i32);
            if (!((count) != 0)) {
                break '__lbl_nl_done;
            }
            attr = (((5 as i32)) as u32);
            tab_attr = nla_nest_start(skb, ((attr) as i32));
            if (!(!(tab_attr).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: nla_nest_start error\0".as_ptr()) as *const u8), ((b"osif_fpm_query\0".as_ptr()) as *const u8));
                break '__lbl_free_skb;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (count))) { break '__kf_loop_1; }
                    entry_attr = nla_nest_start(skb, ((i).wrapping_add((1 as i32))));
                    if (!(!(entry_attr).is_null())) {
                        break '__lbl_free_skb;
                    }
                    attr = (((2 as i32)) as u32);
                    if (wlan_cfg80211_nla_put_u64(skb, ((attr) as i32), ((*(policy).wrapping_offset((i) as isize))).policy_id)) != 0 {
                        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: nla_put_u8 failed\0".as_ptr()) as *const u8), ((b"osif_fpm_query\0".as_ptr()) as *const u8));
                        break '__lbl_free_skb;
                    }
                    attr = (((3 as i32)) as u32);
                    config_attr = nla_nest_start(skb, ((attr) as i32));
                    if (!(!(config_attr).is_null())) {
                        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: nla_nest_start error\0".as_ptr()) as *const u8), ((b"osif_fpm_query\0".as_ptr()) as *const u8));
                        break '__lbl_free_skb;
                    }
                    if ((((((((*(policy).wrapping_offset((i) as isize))).flow).flags) as u64)) & ((1 as u64)))) != 0 {
                        attr = (((1 as i32)) as u32);
                        if (nla_put_u8(skb, ((attr) as i32), (0 as u8))) != 0 {
                            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: nla_put_u8 failed\0".as_ptr()) as *const u8), ((b"osif_fpm_query\0".as_ptr()) as *const u8));
                            break '__lbl_free_skb;
                        }
                        attr = (((2 as i32)) as u32);
                        if ((((((((((*(policy).wrapping_offset((i) as isize))).flow).flags) as u64)) & ((4 as u64)))) != 0) && ((nla_put_u32(skb, ((attr) as i32), ((((*(policy).wrapping_offset((i) as isize))).flow).src_ip).ipv4_addr)) != 0)) {
                            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: nla_put_u8 failed\0".as_ptr()) as *const u8), ((b"osif_fpm_query\0".as_ptr()) as *const u8));
                            break '__lbl_free_skb;
                        }
                        attr = (((5 as i32)) as u32);
                        if ((((((((((*(policy).wrapping_offset((i) as isize))).flow).flags) as u64)) & ((8 as u64)))) != 0) && ((nla_put_u32(skb, ((attr) as i32), ((((*(policy).wrapping_offset((i) as isize))).flow).dst_ip).ipv4_addr)) != 0)) {
                            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: nla_put_u8 failed\0".as_ptr()) as *const u8), ((b"osif_fpm_query\0".as_ptr()) as *const u8));
                            break '__lbl_free_skb;
                        }
                    } else {
                        if ((((((((*(policy).wrapping_offset((i) as isize))).flow).flags) as u64)) & ((2 as u64)))) != 0 {
                            attr = (((1 as i32)) as u32);
                            if (nla_put_u8(skb, ((attr) as i32), (((1 as i32)) as u8))) != 0 {
                                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: nla_put_u8 failed\0".as_ptr()) as *const u8), ((b"osif_fpm_query\0".as_ptr()) as *const u8));
                                break '__lbl_free_skb;
                            }
                            attr = (((3 as i32)) as u32);
                            if ((((((((((*(policy).wrapping_offset((i) as isize))).flow).flags) as u64)) & ((4 as u64)))) != 0) && ((nla_put_in6_addr(skb, ((attr) as i32), (((((((&raw mut ((((*(policy).wrapping_offset((i) as isize))).flow).src_ip).ipv6_addr)) as *mut u32)) as *mut in6_addr)) as *const in6_addr))) != 0)) {
                                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: nla_put_u8 failed\0".as_ptr()) as *const u8), ((b"osif_fpm_query\0".as_ptr()) as *const u8));
                                break '__lbl_free_skb;
                            }
                            attr = (((6 as i32)) as u32);
                            if ((((((((((*(policy).wrapping_offset((i) as isize))).flow).flags) as u64)) & ((8 as u64)))) != 0) && ((nla_put_in6_addr(skb, ((attr) as i32), (((((((&raw mut ((((*(policy).wrapping_offset((i) as isize))).flow).dst_ip).ipv6_addr)) as *mut u32)) as *mut in6_addr)) as *const in6_addr))) != 0)) {
                                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: nla_put_u8 failed\0".as_ptr()) as *const u8), ((b"osif_fpm_query\0".as_ptr()) as *const u8));
                                break '__lbl_free_skb;
                            }
                        }
                    }
                    attr = (((4 as i32)) as u32);
                    if ((((((((((*(policy).wrapping_offset((i) as isize))).flow).flags) as u64)) & ((16 as u64)))) != 0) && ((nla_put_u16(skb, ((attr) as i32), (((*(policy).wrapping_offset((i) as isize))).flow).src_port)) != 0)) {
                        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: nla_put_u8 failed\0".as_ptr()) as *const u8), ((b"osif_fpm_query\0".as_ptr()) as *const u8));
                        break '__lbl_free_skb;
                    }
                    attr = (((7 as i32)) as u32);
                    if ((((((((((*(policy).wrapping_offset((i) as isize))).flow).flags) as u64)) & ((32 as u64)))) != 0) && ((nla_put_u16(skb, ((attr) as i32), (((*(policy).wrapping_offset((i) as isize))).flow).dst_port)) != 0)) {
                        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: nla_put_u8 failed\0".as_ptr()) as *const u8), ((b"osif_fpm_query\0".as_ptr()) as *const u8));
                        break '__lbl_free_skb;
                    }
                    attr = (((9 as i32)) as u32);
                    if (nla_put_u8(skb, ((attr) as i32), ((*(policy).wrapping_offset((i) as isize))).prio)) != 0 {
                        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: nla_put_u8 failed\0".as_ptr()) as *const u8), ((b"osif_fpm_query\0".as_ptr()) as *const u8));
                        break '__lbl_free_skb;
                    }
                    if ((((((((*(policy).wrapping_offset((i) as isize))).flow).flags) as u64)) & ((64 as u64)))) != 0 {
                        attr = (((8 as i32)) as u32);
                        if (((((0 as u32)) == (osif_fpm_convert_proto_ntou((((*(policy).wrapping_offset((i) as isize))).flow).proto, (((&raw mut (proto))) as *mut u8))))) && ((nla_put_u8(skb, ((attr) as i32), proto)) != 0)) {
                            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: nla_put_u8 failed\0".as_ptr()) as *const u8), ((b"osif_fpm_query\0".as_ptr()) as *const u8));
                            break '__lbl_free_skb;
                        }
                    }
                    nla_nest_end(skb, config_attr);
                    attr = (((4 as i32)) as u32);
                    config_attr = nla_nest_start(skb, ((attr) as i32));
                    if (!(!(config_attr).is_null())) {
                        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: nla_nest_start error\0".as_ptr()) as *const u8), ((b"osif_fpm_query\0".as_ptr()) as *const u8));
                        break '__lbl_free_skb;
                    }
                    attr = (((1 as i32)) as u32);
                    if (((((((((*(policy).wrapping_offset((i) as isize))).flags) as u64)) & ((1 as u64)))) != 0) && ((nla_put_u8(skb, ((attr) as i32), ((*(policy).wrapping_offset((i) as isize))).target_tid)) != 0)) {
                        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: nla_put_u8 failed\0".as_ptr()) as *const u8), ((b"osif_fpm_query\0".as_ptr()) as *const u8));
                        break '__lbl_free_skb;
                    }
                    attr = (((2 as i32)) as u32);
                    if (((((((((*(policy).wrapping_offset((i) as isize))).flags) as u64)) & ((2 as u64)))) != 0) && ((nla_put_u8(skb, ((attr) as i32), ((*(policy).wrapping_offset((i) as isize))).svc_id)) != 0)) {
                        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: nla_put_u8 failed\0".as_ptr()) as *const u8), ((b"osif_fpm_query\0".as_ptr()) as *const u8));
                        break '__lbl_free_skb;
                    }
                    nla_nest_end(skb, config_attr);
                    nla_nest_end(skb, entry_attr);
                }
            }
            nla_nest_end(skb, tab_attr);
        } // label: nl_done
        __qdf_mem_free(((policy) as *mut core::ffi::c_void));
        return cfg80211_vendor_cmd_reply(skb);
    } // label: free_skb
    __qdf_mem_free(((policy) as *mut core::ffi::c_void));
    kfree_skb(skb);
    return ((90 as i32)).wrapping_neg();
    0 as i32
}

// source line 529
unsafe extern "C" fn hdd_fpm_configure(mut wiphy: *mut wiphy, mut adapter: *mut hdd_adapter, mut tb: *mut *mut nlattr) -> i32 {
    let mut fpm_oper: u32 = 0 as u32;
    let mut fpm_oper_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut fpm_param_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut fpm_config_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut fpm_ctx: *mut fpm_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fpm_table);
    let mut fpm_policyid_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut policy_id: u64 = 0 as u64;
    let mut id: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    id = (((1 as i32)) as u32);
    fpm_oper_attr = (*(tb).wrapping_offset((id) as isize));
    if (!(!(fpm_oper_attr).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT operation NOT specified\0".as_ptr()) as *const u8), ((b"hdd_fpm_configure\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    fpm_oper = ((nla_get_u8(((fpm_oper_attr) as *const nlattr))) as u32);
    id = (((3 as i32)) as u32);
    fpm_param_attr = (*(tb).wrapping_offset((id) as isize));
    id = (((2 as i32)) as u32);
    fpm_policyid_attr = (*(tb).wrapping_offset((id) as isize));
    id = (((4 as i32)) as u32);
    fpm_config_attr = (*(tb).wrapping_offset((id) as isize));
    fpm_ctx = ucfg_fpm_policy_get_ctx_by_vdev((*((*(adapter)).deflink)).vdev);
    if (!(!(fpm_ctx).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm: fpm_ctx NULL\0".as_ptr()) as *const u8), ((b"hdd_fpm_configure\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"fpm Operation 0x%x\0".as_ptr()) as *const u8), fpm_oper);
    match ((fpm_oper) as i128) {
        0 => '__kf_sw_1: {
            if (((!(!(fpm_param_attr).is_null()))) || ((!(!(fpm_config_attr).is_null())))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm parameters NOT specified\0".as_ptr()) as *const u8), ((b"hdd_fpm_configure\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            ret = osif_fpm_add(fpm_ctx, fpm_param_attr, fpm_config_attr, (((&raw mut (policy_id))) as *mut u64));
            if (ret) != 0 {
                return ((22 as i32)).wrapping_neg();
            }
            return osif_send_policy_id(wiphy, policy_id);
        },
        2 => '__kf_sw_1: {
            if (((!(!(fpm_policyid_attr).is_null()))) || ((!(!(fpm_config_attr).is_null())))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm parameters NOT specified\0".as_ptr()) as *const u8), ((b"hdd_fpm_configure\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            return osif_fpm_update(fpm_ctx, fpm_policyid_attr, fpm_config_attr);
        },
        1 => '__kf_sw_1: {
            return osif_fpm_del(fpm_ctx, tb);
        },
        3 => '__kf_sw_1: {
            return osif_fpm_query(fpm_ctx, wiphy);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid FPM Operation\0".as_ptr()) as *const u8), ((b"hdd_fpm_configure\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 607
unsafe extern "C" fn __wlan_hdd_cfg80211_vendor_fpm(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut tb: [*mut nlattr; 6] = core::mem::zeroed::<[*mut nlattr; 6]>();
    let mut errno: i32 = 0 as i32;
    if ((hdd_get_conparam()) == ((((5 as i32)) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_vendor_fpm\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    errno = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_vendor_fpm\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __hdd_validate_adapter(adapter, ((b"__wlan_hdd_cfg80211_vendor_fpm\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (5 as i32), ((data) as *const nlattr), data_len, (((&raw const (fpm_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid fpm attr\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_vendor_fpm\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    errno = hdd_fpm_configure(wiphy, adapter, (((&raw mut (tb))) as *mut *mut nlattr));
    return errno;
}

// source line 654
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_vendor_fpm(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_vendor_fpm\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_vendor_fpm(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_vendor_fpm\0".as_ptr()) as *const u8));
    return errno;
}

