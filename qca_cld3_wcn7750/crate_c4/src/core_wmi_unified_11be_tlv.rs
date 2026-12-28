// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_11be_tlv
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_11be_tlv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 27
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vdev_create_mlo_params_size(mut param: *mut vdev_create_params) -> u64 {
    if qdf_is_macaddr_zero((((((((&raw mut (*(param)).mlo_mac)) as *mut u8)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        return (4 as u64);
    }
    return (16 as u64);
}

// source line 35
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vdev_create_add_mlo_params(mut buf_ptr: *mut u8, mut param: *mut vdev_create_params) -> *mut u8 {
    let mut mlo_params: *mut wmi_vdev_create_mlo_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_create_mlo_params);
    if qdf_is_macaddr_zero((((((((&raw mut (*(param)).mlo_mac)) as *mut u8)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
        return (buf_ptr).wrapping_offset(((4 as u64)) as isize);
    }
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179660 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4u64)) as isize); buf_ptr = __nv; __nv };
    mlo_params = ((buf_ptr) as *mut wmi_vdev_create_mlo_params);
    (*((((&raw mut (*(mlo_params)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (64421896 as u32);
    {
        (*((((&raw mut (*(mlo_params)).mld_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut (*(param)).mlo_mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut (*(param)).mlo_mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (*(param)).mlo_mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (*(param)).mlo_mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(mlo_params)).mld_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut (*(param)).mlo_mac)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (*(param)).mlo_mac)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"MLD Addr = %pM\0".as_ptr()) as *const u8), (((&raw mut (*(param)).mlo_mac)) as *mut u8));
    return (buf_ptr).wrapping_offset(((12u64)) as isize);
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vdev_start_mlo_params_size(mut req: *mut vdev_start_params) -> u64 {
    let mut vdev_start_mlo_size: u64 = (((((20 as u64)).wrapping_add(((((((*(req)).mlo_partner).num_links) as u64)).wrapping_mul((28u64)))))).wrapping_add((4 as u64)));
    return vdev_start_mlo_size;
}

// source line 85
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vdev_start_add_mlo_params(mut buf_ptr: *mut u8, mut req: *mut vdev_start_params) -> *mut u8 {
    let mut mlo_params: *mut wmi_vdev_start_mlo_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_start_mlo_params);
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179664 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4u64)) as isize); buf_ptr = __nv; __nv };
    mlo_params = ((buf_ptr) as *mut wmi_vdev_start_mlo_params);
    (*((((&raw mut (*(mlo_params)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (64356364 as u32);
    ((*(mlo_params)).mlo_flags).mlo_flags = (0 as u32);
    {
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (((mlo_vdev_start_flags::__bf_get_mlo_enabled((((&raw mut (*(req)).mlo_flags)) as *const mlo_vdev_start_flags))) & ((1 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((mlo_vdev_start_flags::__bf_get_mlo_assoc_link((((&raw mut (*(req)).mlo_flags)) as *const mlo_vdev_start_flags))) & ((1 as u32)))) << (((1 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((256 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((mlo_vdev_start_flags::__bf_get_mlo_link_add((((&raw mut (*(req)).mlo_flags)) as *const mlo_vdev_start_flags))) & ((1 as u32)))) << (((8 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16384 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((mlo_vdev_start_flags::__bf_get_is_bridge_vdev((((&raw mut (*(req)).mlo_flags)) as *const mlo_vdev_start_flags))) & ((1 as u32)))) << (((14 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    wmi_mlo_flags::__bf_set_emlsr_support((((&raw mut (*(mlo_params)).mlo_flags)) as *mut wmi_mlo_flags), mlo_vdev_start_flags::__bf_get_emlsr_support((((&raw mut (*(req)).mlo_flags)) as *const mlo_vdev_start_flags)));
    qdf_trace_msg((((49 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: mlo_flags 0x%x emlsr_support %d \0".as_ptr()) as *const u8), ((b"vdev_start_add_mlo_params\0".as_ptr()) as *const u8), ((*(mlo_params)).mlo_flags).mlo_flags, ((wmi_mlo_flags::__bf_get_emlsr_support((((&raw mut (*(mlo_params)).mlo_flags)) as *const wmi_mlo_flags))) as i32));
    return (buf_ptr).wrapping_offset(((16u64)) as isize);
}

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vdev_start_add_ml_partner_links(mut buf_ptr: *mut u8, mut req: *mut vdev_start_params) -> *mut u8 {
    let mut ml_partner_link: *mut wmi_partner_link_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_partner_link_params);
    let mut req_partner: *mut mlo_vdev_start_partner_links = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_vdev_start_partner_links);
    let mut i: u8 = 0 as u8;
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1179648 as i32)) as u64)) | (((((((((*(req)).mlo_partner).num_links) as u64)).wrapping_mul((28u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4u64)) as isize); buf_ptr = __nv; __nv };
    req_partner = (((&raw mut (*(req)).mlo_partner)) as *mut mlo_vdev_start_partner_links);
    ml_partner_link = ((buf_ptr) as *mut wmi_partner_link_params);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(req)).mlo_partner).num_links) as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(ml_partner_link)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (63373336 as u32);
            (*(ml_partner_link)).vdev_id = ((*((((&raw mut (*(req_partner)).partner_info)) as *mut ml_vdev_start_partner_info)).wrapping_offset((i) as isize))).vdev_id;
            (*(ml_partner_link)).hw_link_id = ((*((((&raw mut (*(req_partner)).partner_info)) as *mut ml_vdev_start_partner_info)).wrapping_offset((i) as isize))).hw_mld_link_id;
            {
                { let __lp = ((&raw mut ((*(ml_partner_link)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16384 as u32))))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(ml_partner_link)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((*((((&raw mut (*(req_partner)).partner_info)) as *mut ml_vdev_start_partner_info)).wrapping_offset((i) as isize))).is_bridge_vdev) as u32)) & ((1 as u32)))) << (((14 as i32)) as u32)))); *__lp = __nv; __nv };
            }
            {
                (*((((&raw mut (*(ml_partner_link)).vdev_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut ((*((((&raw mut (*(req_partner)).partner_info)) as *mut ml_vdev_start_partner_info)).wrapping_offset((i) as isize))).mac_addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut ((*((((&raw mut (*(req_partner)).partner_info)) as *mut ml_vdev_start_partner_info)).wrapping_offset((i) as isize))).mac_addr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut ((*((((&raw mut (*(req_partner)).partner_info)) as *mut ml_vdev_start_partner_info)).wrapping_offset((i) as isize))).mac_addr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut ((*((((&raw mut (*(req_partner)).partner_info)) as *mut ml_vdev_start_partner_info)).wrapping_offset((i) as isize))).mac_addr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
                (*((((&raw mut (*(ml_partner_link)).vdev_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut ((*((((&raw mut (*(req_partner)).partner_info)) as *mut ml_vdev_start_partner_info)).wrapping_offset((i) as isize))).mac_addr)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut ((*((((&raw mut (*(req_partner)).partner_info)) as *mut ml_vdev_start_partner_info)).wrapping_offset((i) as isize))).mac_addr)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
            }
            qdf_trace_msg((((49 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev_id %d hw_link_id %d is bridge vdev %d MAC addr %pM\0".as_ptr()) as *const u8), ((b"vdev_start_add_ml_partner_links\0".as_ptr()) as *const u8), (*(ml_partner_link)).vdev_id, (*(ml_partner_link)).hw_link_id, ((((*((((&raw mut (*(req_partner)).partner_info)) as *mut ml_vdev_start_partner_info)).wrapping_offset((i) as isize))).is_bridge_vdev) as i32), (((&raw mut ((*((((&raw mut (*(req_partner)).partner_info)) as *mut ml_vdev_start_partner_info)).wrapping_offset((i) as isize))).mac_addr)) as *mut u8));
            { let __old = ml_partner_link; let __nv = (__old).wrapping_offset(1); ml_partner_link = __nv; __old };
        }
    }
    return (buf_ptr).wrapping_offset((((((((*(req)).mlo_partner).num_links) as u64)).wrapping_mul((28u64)))) as isize);
}

// source line 157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bcn_tmpl_mlo_param_size(mut param: *mut beacon_tmpl_params) -> u64 {
    return (4 as u64);
}

// source line 162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bcn_tmpl_add_ml_partner_links(mut buf_ptr: *mut u8, mut param: *mut beacon_tmpl_params) -> *mut u8 {
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
    return (buf_ptr).wrapping_offset(((4 as u64)) as isize);
}

// source line 169
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bcn_tmpl_ml_info_size(mut param: *mut beacon_tmpl_params) -> u64 {
    return (28 as u64);
}

// source line 174
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bcn_tmpl_add_ml_info(mut buf_ptr: *mut u8, mut param: *mut beacon_tmpl_params) -> *mut u8 {
    let mut ml_info: *mut wmi_bcn_tmpl_ml_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_bcn_tmpl_ml_info);
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179672 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    ml_info = ((buf_ptr) as *mut wmi_bcn_tmpl_ml_info);
    (*((((&raw mut (*(ml_info)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (70647828 as u32);
    (*(ml_info)).hw_link_id = ((*(param)).cu_ml_info).hw_link_id;
    (*(ml_info)).cu_vdev_map_cat1_lo = ((*(param)).cu_ml_info).cu_vdev_map_cat1_lo;
    (*(ml_info)).cu_vdev_map_cat1_hi = ((*(param)).cu_ml_info).cu_vdev_map_cat1_hi;
    (*(ml_info)).cu_vdev_map_cat2_lo = ((*(param)).cu_ml_info).cu_vdev_map_cat2_lo;
    (*(ml_info)).cu_vdev_map_cat2_hi = ((*(param)).cu_ml_info).cu_vdev_map_cat2_hi;
    return (buf_ptr).wrapping_offset(((24u64)) as isize);
}

// source line 198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prb_resp_tmpl_ml_info_size(mut param: *mut wmi_probe_resp_params) -> u64 {
    return (28 as u64);
}

// source line 203
#[unsafe(no_mangle)]
pub unsafe extern "C" fn prb_resp_tmpl_add_ml_info(mut buf_ptr: *mut u8, mut param: *mut wmi_probe_resp_params) -> *mut u8 {
    let mut ml_info: *mut wmi_prb_resp_tmpl_ml_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_prb_resp_tmpl_ml_info);
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179672 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    ml_info = ((buf_ptr) as *mut wmi_prb_resp_tmpl_ml_info);
    (*((((&raw mut (*(ml_info)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (73400340 as u32);
    (*(ml_info)).hw_link_id = ((*(param)).cu_ml_info).hw_link_id;
    (*(ml_info)).cu_vdev_map_cat1_lo = ((*(param)).cu_ml_info).cu_vdev_map_cat1_lo;
    (*(ml_info)).cu_vdev_map_cat1_hi = ((*(param)).cu_ml_info).cu_vdev_map_cat1_hi;
    (*(ml_info)).cu_vdev_map_cat2_lo = ((*(param)).cu_ml_info).cu_vdev_map_cat2_lo;
    (*(ml_info)).cu_vdev_map_cat2_hi = ((*(param)).cu_ml_info).cu_vdev_map_cat2_hi;
    return (buf_ptr).wrapping_offset(((24u64)) as isize);
}

// source line 227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn peer_create_mlo_params_size(mut req: *mut peer_create_params) -> u64 {
    return (12 as u64);
}

// source line 232
#[unsafe(no_mangle)]
pub unsafe extern "C" fn peer_create_add_mlo_params(mut buf_ptr: *mut u8, mut req: *mut peer_create_params) -> *mut u8 {
    let mut mlo_params: *mut wmi_peer_create_mlo_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_create_mlo_params);
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179656 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4u64)) as isize); buf_ptr = __nv; __nv };
    mlo_params = ((buf_ptr) as *mut wmi_peer_create_mlo_params);
    (*((((&raw mut (*(mlo_params)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (64290820 as u32);
    ((*(mlo_params)).mlo_flags).mlo_flags = (0 as u32);
    {
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(req)).mlo_enabled) as u32)) & ((1 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1024 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(req)).mlo_bridge_peer) as u32)) & ((1 as u32)))) << (((10 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    return (buf_ptr).wrapping_offset(((8u64)) as isize);
}

// source line 255
#[unsafe(no_mangle)]
pub unsafe extern "C" fn peer_assoc_mlo_params_size(mut req: *mut peer_assoc_params) -> u64 {
    let mut peer_assoc_mlo_size: u64 = (((((84 as u64)).wrapping_add(((((((*(req)).ml_links).num_links) as u64)).wrapping_mul((76u64)))))).wrapping_add((4 as u64)));
    if (*(req)).is_assoc_vdev {
        peer_assoc_mlo_size = ((peer_assoc_mlo_size).wrapping_add((76u64)));
    }
    return peer_assoc_mlo_size;
}

// source line 270
#[unsafe(no_mangle)]
pub unsafe extern "C" fn peer_assoc_add_mlo_params(mut buf_ptr: *mut u8, mut req: *mut peer_assoc_params) -> *mut u8 {
    let mut mlo_params: *mut wmi_peer_assoc_mlo_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_assoc_mlo_params);
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179728 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4u64)) as isize); buf_ptr = __nv; __nv };
    mlo_params = ((buf_ptr) as *mut wmi_peer_assoc_mlo_params);
    (*((((&raw mut (*(mlo_params)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (63963212 as u32);
    ((*(mlo_params)).mlo_flags).mlo_flags = (0 as u32);
    {
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (((peer_assoc_mlo_params::__bf_get_mlo_enabled((((&raw mut (*(req)).mlo_params)) as *const peer_assoc_mlo_params))) & ((1 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((peer_assoc_mlo_params::__bf_get_mlo_assoc_link((((&raw mut (*(req)).mlo_params)) as *const peer_assoc_mlo_params))) & ((1 as u32)))) << (((1 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((peer_assoc_mlo_params::__bf_get_mlo_primary_umac((((&raw mut (*(req)).mlo_params)) as *const peer_assoc_mlo_params))) & ((1 as u32)))) << (((2 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((peer_assoc_mlo_params::__bf_get_mlo_logical_link_index_valid((((&raw mut (*(req)).mlo_params)) as *const peer_assoc_mlo_params))) & ((1 as u32)))) << (((3 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((peer_assoc_mlo_params::__bf_get_mlo_peer_id_valid((((&raw mut (*(req)).mlo_params)) as *const peer_assoc_mlo_params))) & ((1 as u32)))) << (((4 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1024 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((peer_assoc_mlo_params::__bf_get_mlo_bridge_peer((((&raw mut (*(req)).mlo_params)) as *const peer_assoc_mlo_params))) & ((1 as u32)))) << (((10 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    wmi_mlo_flags::__bf_set_emlsr_support((((&raw mut (*(mlo_params)).mlo_flags)) as *mut wmi_mlo_flags), peer_assoc_mlo_params::__bf_get_emlsr_support((((&raw mut (*(req)).mlo_params)) as *const peer_assoc_mlo_params)));
    wmi_mlo_flags::__bf_set_mlo_force_link_inactive((((&raw mut (*(mlo_params)).mlo_flags)) as *mut wmi_mlo_flags), peer_assoc_mlo_params::__bf_get_mlo_force_link_inactive((((&raw mut (*(req)).mlo_params)) as *const peer_assoc_mlo_params)));
    {
        (*((((&raw mut (*(mlo_params)).mld_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut ((*(req)).mlo_params).mld_mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut ((*(req)).mlo_params).mld_mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut ((*(req)).mlo_params).mld_mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut ((*(req)).mlo_params).mld_mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(mlo_params)).mld_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut ((*(req)).mlo_params).mld_mac)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut ((*(req)).mlo_params).mld_mac)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    (*(mlo_params)).logical_link_index = ((*(req)).mlo_params).logical_link_index;
    (*(mlo_params)).mld_peer_id = ((*(req)).mlo_params).ml_peer_id;
    (*(mlo_params)).ieee_link_id = ((*(req)).mlo_params).ieee_link_id;
    (*(mlo_params)).emlsr_trans_timeout_us = ((*(req)).mlo_params).trans_timeout_us;
    (*(mlo_params)).emlsr_trans_delay_us = ((((*(req)).mlo_params).emlsr_trans_delay_us) as u32);
    (*(mlo_params)).emlsr_padding_delay_us = ((((*(req)).mlo_params).emlsr_pad_delay_us) as u32);
    (*(mlo_params)).msd_dur_subfield = ((((*(req)).mlo_params).medium_sync_duration) as u32);
    (*(mlo_params)).msd_ofdm_ed_thr = ((((*(req)).mlo_params).medium_sync_ofdm_ed_thresh) as u32);
    (*(mlo_params)).msd_max_num_txops = ((((*(req)).mlo_params).medium_sync_max_txop_num) as u32);
    (*(mlo_params)).max_num_simultaneous_links = ((((*(req)).mlo_params).max_num_simultaneous_links) as u32);
    wmi_mlo_flags::__bf_set_nstr_bitmap_present((((&raw mut (*(mlo_params)).mlo_flags)) as *mut wmi_mlo_flags), peer_assoc_mlo_params::__bf_get_nstr_bitmap_present((((&raw mut (*(req)).mlo_params)) as *const peer_assoc_mlo_params)));
    wmi_mlo_flags::__bf_set_nstr_bitmap_size((((&raw mut (*(mlo_params)).mlo_flags)) as *mut wmi_mlo_flags), peer_assoc_mlo_params::__bf_get_nstr_bitmap_size((((&raw mut (*(req)).mlo_params)) as *const peer_assoc_mlo_params)));
    wmi_mlo_flags::__bf_set_mlo_link_switch((((&raw mut (*(mlo_params)).mlo_flags)) as *mut wmi_mlo_flags), peer_assoc_mlo_params::__bf_get_link_switch_in_progress((((&raw mut (*(req)).mlo_params)) as *const peer_assoc_mlo_params)));
    (*(mlo_params)).nstr_indication_bitmap = ((*(req)).mlo_params).nstr_indication_bitmap;
    (*(mlo_params)).recommended_max_num_simultaneous_links = ((((*(req)).mlo_params).rec_max_simultaneous_links) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"emlsr_support %d mlo_flags 0x%x logical_link_index %d mld_peer_id %d ieee_link_id %d emlsr_trans_timeout_us %d emlsr_trans_delay_us %d emlsr_padding_delay_us %d msd_dur_subfield %d msd_ofdm_ed_thr %d msd_max_num_txops %d max_num_simultaneous_links %d nstr_bitmap_present %d nstr_bitmap_size %d mlo_link_switch %d nstr_indication_bitmap 0x%x MLD addr %pM\0".as_ptr()) as *const u8), ((wmi_mlo_flags::__bf_get_emlsr_support((((&raw mut (*(mlo_params)).mlo_flags)) as *const wmi_mlo_flags))) as i32), ((*(mlo_params)).mlo_flags).mlo_flags, (*(mlo_params)).logical_link_index, (*(mlo_params)).mld_peer_id, (*(mlo_params)).ieee_link_id, (*(mlo_params)).emlsr_trans_timeout_us, (*(mlo_params)).emlsr_trans_delay_us, (*(mlo_params)).emlsr_padding_delay_us, (*(mlo_params)).msd_dur_subfield, (*(mlo_params)).msd_ofdm_ed_thr, (*(mlo_params)).msd_max_num_txops, (*(mlo_params)).max_num_simultaneous_links, ((wmi_mlo_flags::__bf_get_nstr_bitmap_present((((&raw mut (*(mlo_params)).mlo_flags)) as *const wmi_mlo_flags))) as i32), ((wmi_mlo_flags::__bf_get_nstr_bitmap_size((((&raw mut (*(mlo_params)).mlo_flags)) as *const wmi_mlo_flags))) as i32), ((wmi_mlo_flags::__bf_get_mlo_link_switch((((&raw mut (*(mlo_params)).mlo_flags)) as *const wmi_mlo_flags))) as i32), (*(mlo_params)).nstr_indication_bitmap, (((&raw mut ((*(req)).mlo_params).mld_mac)) as *mut u8));
    return (buf_ptr).wrapping_offset(((80u64)) as isize);
}

// source line 356
#[inline(always)]
unsafe extern "C" fn wmi_copy_chan_info(mut dst_chan: *mut wmi_channel, mut src_chan: *mut wlan_channel) {
    let mut fw_phy_mode: u32 = 0 as u32;
    (*(dst_chan)).mhz = (((*(src_chan)).ch_freq) as u32);
    (*(dst_chan)).band_center_freq1 = (*(src_chan)).ch_cfreq1;
    (*(dst_chan)).band_center_freq2 = (*(src_chan)).ch_cfreq2;
    fw_phy_mode = wmi_host_to_fw_phymode((*(src_chan)).ch_phymode);
    {
        { let __lp = ((&raw mut (*(dst_chan)).info)) as *mut u32; let __old = *__lp; let __nv = (__old & ((4294967232 as u32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(dst_chan)).info)) as *mut u32; let __old = *__lp; let __nv = (__old | (fw_phy_mode)); *__lp = __nv; __nv };
    }
}

// source line 369
#[inline(always)]
unsafe extern "C" fn peer_assoc_update_assoc_link_info(mut buf_ptr: *mut *mut u8, mut req: *mut peer_assoc_params) {
    let mut ml_partner_link: *mut wmi_peer_assoc_mlo_partner_link_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_assoc_mlo_partner_link_params);
    if (!((*(req)).is_assoc_vdev)) {
        return;
    }
    ml_partner_link = (((*(buf_ptr))) as *mut wmi_peer_assoc_mlo_partner_link_params);
    (*((((&raw mut (*(ml_partner_link)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (63438920 as u32);
    (*(ml_partner_link)).vdev_id = ((*(req)).mlo_params).vdev_id;
    (*(ml_partner_link)).ieee_link_id = ((*(req)).mlo_params).ieee_link_id;
    {
        (*((((&raw mut (*(ml_partner_link)).bss_id)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut (((*(req)).mlo_params).bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut (((*(req)).mlo_params).bssid).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (((*(req)).mlo_params).bssid).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (((*(req)).mlo_params).bssid).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(ml_partner_link)).bss_id)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut (((*(req)).mlo_params).bssid).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (((*(req)).mlo_params).bssid).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    {
        (*((((&raw mut (*(ml_partner_link)).self_mac)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut (((*(req)).mlo_params).mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut (((*(req)).mlo_params).mac_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (((*(req)).mlo_params).mac_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (((*(req)).mlo_params).mac_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(ml_partner_link)).self_mac)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut (((*(req)).mlo_params).mac_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (((*(req)).mlo_params).mac_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    wmi_copy_chan_info((((&raw mut (*(ml_partner_link)).wmi_chan)) as *mut wmi_channel), (((&raw mut ((*(req)).mlo_params).chan)) as *mut wlan_channel));
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Send Link info with link_id: %d vdev_id: %d freq %d AP link addr: %pM, STA addr: %pM\0".as_ptr()) as *const u8), (*(ml_partner_link)).ieee_link_id, (*(ml_partner_link)).vdev_id, (((((*(req)).mlo_params).chan).ch_freq) as i32), (((&raw mut (((*(req)).mlo_params).bssid).bytes)) as *mut u8), (((&raw mut (((*(req)).mlo_params).mac_addr).bytes)) as *mut u8));
    { let __old = ml_partner_link; let __nv = (__old).wrapping_offset(1); ml_partner_link = __nv; __old };
    (*(buf_ptr)) = ((ml_partner_link) as *mut u8);
}

// source line 401
#[unsafe(no_mangle)]
pub unsafe extern "C" fn peer_assoc_add_ml_partner_links(mut buf_ptr: *mut u8, mut req: *mut peer_assoc_params) -> *mut u8 {
    let mut ml_partner_link: *mut wmi_peer_assoc_mlo_partner_link_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_assoc_mlo_partner_link_params);
    let mut partner_info: *mut ml_partner_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_partner_info);
    let mut i: u8 = 0 as u8;
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1179648 as i32)) as u64)) | (((((((((((((*(req)).ml_links).num_links) as i32)).wrapping_add((((*(req)).is_assoc_vdev) as i32)))) as u64)).wrapping_mul((76u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4u64)) as isize); buf_ptr = __nv; __nv };
    ml_partner_link = ((buf_ptr) as *mut wmi_peer_assoc_mlo_partner_link_params);
    peer_assoc_update_assoc_link_info((((((&raw mut (ml_partner_link))) as *mut *mut wmi_peer_assoc_mlo_partner_link_params)) as *mut *mut u8), req);
    partner_info = (((&raw mut ((*(req)).ml_links).partner_info)) as *mut ml_partner_info);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(req)).ml_links).num_links) as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(ml_partner_link)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (63438920 as u32);
            (*(ml_partner_link)).vdev_id = ((*(partner_info).wrapping_offset((i) as isize))).vdev_id;
            (*(ml_partner_link)).hw_mld_link_id = ((*(partner_info).wrapping_offset((i) as isize))).hw_mld_link_id;
            {
                { let __lp = ((&raw mut ((*(ml_partner_link)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1 as u32))))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(ml_partner_link)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (((ml_partner_info::__bf_get_mlo_enabled(((((partner_info).wrapping_offset((i) as isize))) as *const ml_partner_info))) & ((1 as u32))))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut ((*(ml_partner_link)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(ml_partner_link)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((ml_partner_info::__bf_get_mlo_assoc_link(((((partner_info).wrapping_offset((i) as isize))) as *const ml_partner_info))) & ((1 as u32)))) << (((1 as i32)) as u32)))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut ((*(ml_partner_link)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4 as u32))))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(ml_partner_link)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((ml_partner_info::__bf_get_mlo_primary_umac(((((partner_info).wrapping_offset((i) as isize))) as *const ml_partner_info))) & ((1 as u32)))) << (((2 as i32)) as u32)))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut ((*(ml_partner_link)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8 as u32))))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(ml_partner_link)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((ml_partner_info::__bf_get_mlo_logical_link_index_valid(((((partner_info).wrapping_offset((i) as isize))) as *const ml_partner_info))) & ((1 as u32)))) << (((3 as i32)) as u32)))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut ((*(ml_partner_link)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1024 as u32))))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(ml_partner_link)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((ml_partner_info::__bf_get_mlo_bridge_peer(((((partner_info).wrapping_offset((i) as isize))) as *const ml_partner_info))) & ((1 as u32)))) << (((10 as i32)) as u32)))); *__lp = __nv; __nv };
            }
            wmi_mlo_flags::__bf_set_emlsr_support((((&raw mut (*(ml_partner_link)).mlo_flags)) as *mut wmi_mlo_flags), ml_partner_info::__bf_get_emlsr_support(((((partner_info).wrapping_offset((i) as isize))) as *const ml_partner_info)));
            (*(ml_partner_link)).logical_link_index = ((*(partner_info).wrapping_offset((i) as isize))).logical_link_index;
            (*(ml_partner_link)).ieee_link_id = ((*(partner_info).wrapping_offset((i) as isize))).link_id;
            {
                (*((((&raw mut (*(ml_partner_link)).bss_id)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut (((*(partner_info).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut (((*(partner_info).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (((*(partner_info).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (((*(partner_info).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
                (*((((&raw mut (*(ml_partner_link)).bss_id)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut (((*(partner_info).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (((*(partner_info).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
            }
            {
                (*((((&raw mut (*(ml_partner_link)).self_mac)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut (((*(partner_info).wrapping_offset((i) as isize))).mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut (((*(partner_info).wrapping_offset((i) as isize))).mac_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (((*(partner_info).wrapping_offset((i) as isize))).mac_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (((*(partner_info).wrapping_offset((i) as isize))).mac_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
                (*((((&raw mut (*(ml_partner_link)).self_mac)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut (((*(partner_info).wrapping_offset((i) as isize))).mac_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (((*(partner_info).wrapping_offset((i) as isize))).mac_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
            }
            __qdf_trace_noop((((49 as i32)) as u32), ((b"Send Link info with link_id: %d vdev_id: %d freq %d AP link addr: %pM, STA addr: %pM\0".as_ptr()) as *const u8), (*(ml_partner_link)).ieee_link_id, (*(ml_partner_link)).vdev_id, (((((*(partner_info).wrapping_offset((i) as isize))).chan).ch_freq) as i32), (((&raw mut (((*(partner_info).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8), (((&raw mut (((*(partner_info).wrapping_offset((i) as isize))).mac_addr).bytes)) as *mut u8));
            wmi_copy_chan_info((((&raw mut (*(ml_partner_link)).wmi_chan)) as *mut wmi_channel), (((&raw mut ((*(partner_info).wrapping_offset((i) as isize))).chan)) as *mut wlan_channel));
            { let __old = ml_partner_link; let __nv = (__old).wrapping_offset(1); ml_partner_link = __nv; __old };
        }
    }
    return (buf_ptr).wrapping_offset((((((((((((*(req)).ml_links).num_links) as i32)).wrapping_add((((*(req)).is_assoc_vdev) as i32)))) as u64)).wrapping_mul((76u64)))) as isize);
}

// source line 457
#[unsafe(no_mangle)]
pub unsafe extern "C" fn peer_delete_mlo_params_size(mut req: *mut peer_delete_cmd_params) -> u64 {
    if (((!(((*(req)).hw_link_id_bitmap) != 0))) && ((!((*(req)).is_mlo_link_switch)))) {
        return (4 as u64);
    }
    return (16 as u64);
}

// source line 465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn peer_delete_add_mlo_params(mut buf_ptr: *mut u8, mut req: *mut peer_delete_cmd_params) -> *mut u8 {
    let mut mlo_params: *mut wmi_peer_delete_mlo_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_delete_mlo_params);
    if (((!(((*(req)).hw_link_id_bitmap) != 0))) && ((!((*(req)).is_mlo_link_switch)))) {
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
        return (buf_ptr).wrapping_offset(((4 as u64)) as isize);
    }
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179660 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4u64)) as isize); buf_ptr = __nv; __nv };
    mlo_params = ((buf_ptr) as *mut wmi_peer_delete_mlo_params);
    (*((((&raw mut (*(mlo_params)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (71172104 as u32);
    (*(mlo_params)).mlo_hw_link_id_bitmap = (*(req)).hw_link_id_bitmap;
    {
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8192 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(req)).is_mlo_link_switch) as u32)) & ((1 as u32)))) << (((13 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    return (buf_ptr).wrapping_offset(((12u64)) as isize);
}

// source line 490
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vdev_stop_mlo_params_size(mut params: *mut vdev_stop_params) -> u64 {
    if (!((*(params)).is_mlo_link_switch)) {
        return (4 as u64);
    }
    return (12 as u64);
}

// source line 498
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vdev_stop_add_mlo_params(mut buf_ptr: *mut u8, mut params: *mut vdev_stop_params) -> *mut u8 {
    let mut mlo_params: *mut wmi_vdev_stop_mlo_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_stop_mlo_params);
    if (!((*(params)).is_mlo_link_switch)) {
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
        return (buf_ptr).wrapping_offset(((4 as u64)) as isize);
    }
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179656 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    mlo_params = ((buf_ptr) as *mut wmi_vdev_stop_mlo_params);
    (*((((&raw mut (*(mlo_params)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (79364100 as u32);
    {
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8192 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(mlo_params)).mlo_flags).mlo_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(params)).is_mlo_link_switch) as u32)) & ((1 as u32)))) << (((13 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    return (buf_ptr).wrapping_offset(((8u64)) as isize);
}

// source line 531
#[inline(always)]
unsafe extern "C" fn force_mode_host_to_fw(mut host_mode: u32, mut fw_mode: *mut u32) -> u32 {
    match ((host_mode) as i128) {
        1 => '__kf_sw_1: {
            (*(fw_mode)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(fw_mode)) = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            (*(fw_mode)) = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(fw_mode)) = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(fw_mode)) = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            (*(fw_mode)) = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            (*(fw_mode)) = (((7 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid force mode: %d\0".as_ptr()) as *const u8), ((b"force_mode_host_to_fw\0".as_ptr()) as *const u8), host_mode);
            return (((4 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 573
#[inline(always)]
unsafe extern "C" fn force_reason_host_to_fw(mut host_reason: u32, mut fw_reason: *mut u32) -> u32 {
    match ((host_reason) as i128) {
        1 => '__kf_sw_1: {
            (*(fw_reason)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(fw_reason)) = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(fw_reason)) = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(fw_reason)) = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid force reason: %d\0".as_ptr()) as *const u8), ((b"force_reason_host_to_fw\0".as_ptr()) as *const u8), host_reason);
            return (((4 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 598
unsafe extern "C" fn populate_disallowed_mode_bmap(mut buf_ptr: *mut u8, mut param: *mut mlo_link_set_active_param, mut tlv_len: *mut u32) -> *mut u8 {
    let mut i: u8 = 0 as u8;
    let mut disallow_mode_bmap: *mut wmi_disallowed_mlo_mode_bitmap_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_disallowed_mlo_mode_bitmap_param);
    let mut disallow_mode_link_bmap: *mut ml_link_disallow_mode_bitmap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_link_disallow_mode_bitmap);
    if (!(!(buf_ptr).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Buffer pointer is NULL\0".as_ptr()) as *const u8), ((b"populate_disallowed_mode_bmap\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if (((((*(param)).num_disallow_mode_comb) as u64)) > ((4 as u64))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid num_disallow_mode_comb %d\0".as_ptr()) as *const u8), ((b"populate_disallowed_mode_bmap\0".as_ptr()) as *const u8), (*(param)).num_disallow_mode_comb);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    disallow_mode_link_bmap = (((((((&raw mut (*(param)).disallow_mode_link_bmap)) as *mut ml_link_disallow_mode_bitmap)).wrapping_offset(((0 as i32)) as isize))) as *mut ml_link_disallow_mode_bitmap);
    disallow_mode_bmap = ((buf_ptr) as *mut wmi_disallowed_mlo_mode_bitmap_param);
    (*(tlv_len)) = (((8 as u64)) as u32);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(param)).num_disallow_mode_comb))) { break '__kf_loop_1; }
            (*((((&raw mut (*(disallow_mode_bmap)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((0 as u32)) | ((((*(tlv_len))) & ((((65535 as i32)) as u32)))));
            (*(disallow_mode_bmap)).disallowed_mode_bitmap = (*(disallow_mode_link_bmap)).disallowed_mode;
            (*(disallow_mode_bmap)).ieee_link_id_comb = (*(disallow_mode_link_bmap)).ieee_link_id_comb;
            {
                { let __lp = ((&raw mut (*(disallow_mode_bmap)).ieee_link_id_comb)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((255 as u32))))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(disallow_mode_bmap)).ieee_link_id_comb)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(((ml_link_disallow_mode_bitmap::__fld_ptr_ieee_link_id(((disallow_mode_link_bmap) as *mut ml_link_disallow_mode_bitmap))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) & ((255 as u32))))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut (*(disallow_mode_bmap)).ieee_link_id_comb)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((65280 as u32))))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(disallow_mode_bmap)).ieee_link_id_comb)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(((ml_link_disallow_mode_bitmap::__fld_ptr_ieee_link_id(((disallow_mode_link_bmap) as *mut ml_link_disallow_mode_bitmap))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) & ((255 as u32)))) << (((8 as i32)) as u32)))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut (*(disallow_mode_bmap)).ieee_link_id_comb)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16711680 as u32))))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(disallow_mode_bmap)).ieee_link_id_comb)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(((ml_link_disallow_mode_bitmap::__fld_ptr_ieee_link_id(((disallow_mode_link_bmap) as *mut ml_link_disallow_mode_bitmap))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) & ((255 as u32)))) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut (*(disallow_mode_bmap)).ieee_link_id_comb)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4278190080 as u32))))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(disallow_mode_bmap)).ieee_link_id_comb)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(((ml_link_disallow_mode_bitmap::__fld_ptr_ieee_link_id(((disallow_mode_link_bmap) as *mut ml_link_disallow_mode_bitmap))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) & ((255 as u32)))) << (((24 as i32)) as u32)))); *__lp = __nv; __nv };
            }
            __qdf_trace_noop((((49 as i32)) as u32), ((b"entry[%d]: disallowed_mode %d ieee_link_id_comb 0x%x\0".as_ptr()) as *const u8), ((i) as i32), (*(disallow_mode_bmap)).disallowed_mode_bitmap, (*(disallow_mode_bmap)).ieee_link_id_comb);
            { let __old = disallow_mode_bmap; let __nv = (__old).wrapping_offset(1); disallow_mode_bmap = __nv; __old };
            { let __old = disallow_mode_link_bmap; let __nv = (__old).wrapping_offset(1); disallow_mode_link_bmap = __nv; __old };
        }
    }
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((((12u64)).wrapping_mul((((*(param)).num_disallow_mode_comb) as u64)))) as isize); buf_ptr = __nv; __nv };
    return buf_ptr;
}

// source line 672
unsafe extern "C" fn send_mlo_link_set_active_id_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut param: *mut mlo_link_set_active_param) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut cmd: *mut wmi_mlo_link_set_active_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_link_set_active_cmd);
    let mut link_num_param: *mut wmi_mlo_set_active_link_number_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_set_active_link_number_param);
    let mut disallowed_mode_bmap: *mut wmi_disallowed_mlo_mode_bitmap_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_disallowed_mlo_mode_bitmap_param);
    let mut link_bitmap: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_link_num_param: u32 = (0 as u32);
    let mut num_link_bitmap: u32 = (0 as u32);
    let mut tlv_len: u32 = 0 as u32;
    let mut num_inactive_link_bitmap: u32 = (0 as u32);
    let mut num_disallow_mode_comb: u32 = (0 as u32);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut tag_id: u32 = 0 as u32;
    let mut force_mode: u32 = 0 as u32;
    let mut force_reason: u32 = 0 as u32;
    status = force_mode_host_to_fw((*(param)).force_mode, (((&raw mut (force_mode))) as *mut u32));
    if (((0 as u32)) != (status)) {
        return (((4 as i32)) as u32);
    }
    status = force_reason_host_to_fw((*(param)).reason, (((&raw mut (force_reason))) as *mut u32));
    if (((0 as u32)) != (status)) {
        return (((4 as i32)) as u32);
    }
    let __kf_sw_s_1: usize = match ((force_mode) as i128) {
        3 => 0,
        4 => 1,
        1 => 2,
        2 => 3,
        5 => 4,
        6 => 5,
        7 => 6,
        _ => 7,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 1 {
            num_link_num_param = (((1 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 4 {
            num_link_bitmap = (((1 as i32)) as u32);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 5 {
            num_link_bitmap = (((1 as i32)) as u32);
            num_inactive_link_bitmap = (((1 as i32)) as u32);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 6 {
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 7 {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid force reason: %d\0".as_ptr()) as *const u8), ((b"send_mlo_link_set_active_id_cmd_tlv\0".as_ptr()) as *const u8), force_mode);
            return (((4 as i32)) as u32);
        }
    }
    num_disallow_mode_comb = (*(param)).num_disallow_mode_comb;
    len = (((((((((((((((40 as u64)).wrapping_add((((20u64)).wrapping_mul(((num_link_num_param) as u64)))))).wrapping_add((4 as u64)))).wrapping_add((((4u64)).wrapping_mul(((num_link_bitmap) as u64)))))).wrapping_add((4 as u64)))).wrapping_add((4 as u64)))).wrapping_add((((12u64)).wrapping_mul(((num_disallow_mode_comb) as u64)))))) as u32);
    if ((force_mode) == ((((6 as i32)) as u32))) {
        { let __old = len; let __nv = __old.wrapping_add((((((4u64)).wrapping_mul(((num_inactive_link_bitmap) as u64)))) as u32)); len = __nv; __nv };
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"num_disallow_mode_comb %d len: %d\0".as_ptr()) as *const u8), num_disallow_mode_comb, len);
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_mlo_link_set_active_id_cmd_tlv\0".as_ptr()) as *const u8), (((731 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_mlo_link_set_active_cmd);
    tlv_len = (((24 as u64)) as u32);
    tag_id = (((958 as i32)) as u32);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((tag_id) << (((16 as i32)) as u32))) | (((tlv_len) & ((((65535 as i32)) as u32)))));
    (*(cmd)).force_mode = force_mode;
    (*(cmd)).reason = force_reason;
    (*(cmd)).use_ieee_link_id_bitmap = (((1 as i32)) as u32);
    {
        (*((((&raw mut (*(cmd)).ap_mld_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut (((*(param)).force_cmd).ap_mld_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut (((*(param)).force_cmd).ap_mld_mac_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (((*(param)).force_cmd).ap_mld_mac_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (((*(param)).force_cmd).ap_mld_mac_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).ap_mld_mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut (((*(param)).force_cmd).ap_mld_mac_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (((*(param)).force_cmd).ap_mld_mac_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    if ((force_mode) == ((((1 as i32)) as u32))) {
        wmi_mlo_control_flags::__bf_set_overwrite_force_active_bitmap((((&raw mut (*(cmd)).ctrl_flags)) as *mut wmi_mlo_control_flags), ((((*(param)).control_flags).overwrite_force_active_bitmap) as u32));
    } else {
        if ((force_mode) == ((((2 as i32)) as u32))) {
            wmi_mlo_control_flags::__bf_set_overwrite_force_inactive_bitmap((((&raw mut (*(cmd)).ctrl_flags)) as *mut wmi_mlo_control_flags), ((((*(param)).control_flags).overwrite_force_inactive_bitmap) as u32));
        } else {
            if ((force_mode) == ((((6 as i32)) as u32))) {
                wmi_mlo_control_flags::__bf_set_overwrite_force_active_bitmap((((&raw mut (*(cmd)).ctrl_flags)) as *mut wmi_mlo_control_flags), ((((*(param)).control_flags).overwrite_force_active_bitmap) as u32));
                wmi_mlo_control_flags::__bf_set_overwrite_force_inactive_bitmap((((&raw mut (*(cmd)).ctrl_flags)) as *mut wmi_mlo_control_flags), ((((*(param)).control_flags).overwrite_force_inactive_bitmap) as u32));
            } else {
                wmi_mlo_control_flags::__bf_set_dynamic_force_link_num((((&raw mut (*(cmd)).ctrl_flags)) as *mut wmi_mlo_control_flags), ((((*(param)).control_flags).dynamic_force_link_num) as u32));
            }
        }
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"mode %d reason %d num_link_num_param %d num_link_bitmap %d num_inactive %d overwrite %d %d %d\0".as_ptr()) as *const u8), (*(cmd)).force_mode, (*(cmd)).reason, num_link_num_param, num_link_bitmap, num_inactive_link_bitmap, ((wmi_mlo_control_flags::__bf_get_overwrite_force_active_bitmap((((&raw mut (*(cmd)).ctrl_flags)) as *const wmi_mlo_control_flags))) as i32), ((wmi_mlo_control_flags::__bf_get_overwrite_force_inactive_bitmap((((&raw mut (*(cmd)).ctrl_flags)) as *const wmi_mlo_control_flags))) as i32), ((wmi_mlo_control_flags::__bf_get_dynamic_force_link_num((((&raw mut (*(cmd)).ctrl_flags)) as *const wmi_mlo_control_flags))) as i32));
    __qdf_trace_noop((((49 as i32)) as u32), ((b"ap mld mac addr: %pM\0".as_ptr()) as *const u8), (((&raw mut (((*(param)).force_cmd).ap_mld_mac_addr).bytes)) as *mut u8));
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((28u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1179648 as i32)) as u64)) | ((((((20u64)).wrapping_mul(((num_link_num_param) as u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    if (num_link_num_param) != 0 {
        link_num_param = ((buf_ptr) as *mut wmi_mlo_set_active_link_number_param);
        tlv_len = (((16 as u64)) as u32);
        (*((((&raw mut (*(link_num_param)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((0 as u32)) | (((tlv_len) & ((((65535 as i32)) as u32)))));
        (*(link_num_param)).num_of_link = ((((*(param)).force_cmd).link_num) as u32);
        __qdf_trace_noop((((49 as i32)) as u32), ((b"entry[0]: num_of_link %d\0".as_ptr()) as *const u8), (*(link_num_param)).num_of_link);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((20 as u64)) as isize); buf_ptr = __nv; __nv };
    }
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1048576 as i32)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1048576 as i32)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1048576 as i32)) as u64)) | ((((((4u64)).wrapping_mul(((num_link_bitmap) as u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    if (num_link_bitmap) != 0 {
        link_bitmap = ((buf_ptr) as *mut u32);
        (*(link_bitmap).wrapping_offset(((0 as i32)) as isize)) = ((((*(param)).force_cmd).ieee_link_id_bitmap) as u32);
        __qdf_trace_noop((((49 as i32)) as u32), ((b"entry[0]: link_bitmap 0x%x \0".as_ptr()) as *const u8), (*(link_bitmap).wrapping_offset(((0 as i32)) as isize)));
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    }
    if ((force_mode) == ((((6 as i32)) as u32))) {
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1048576 as i32)) as u64)) | ((((((4u64)).wrapping_mul(((num_inactive_link_bitmap) as u64)))) & ((((65535 as i32)) as u64)))))) as u32);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
        if (num_inactive_link_bitmap) != 0 {
            link_bitmap = ((buf_ptr) as *mut u32);
            (*(link_bitmap).wrapping_offset(((0 as i32)) as isize)) = ((((*(param)).force_cmd).ieee_link_id_bitmap2) as u32);
            __qdf_trace_noop((((49 as i32)) as u32), ((b"entry[0]: link_bitmap2 0x%x \0".as_ptr()) as *const u8), (*(link_bitmap).wrapping_offset(((0 as i32)) as isize)));
            { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
        }
    } else {
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1048576 as i32)) as u32);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    }
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1179648 as i32)) as u64)) | ((((((12u64)).wrapping_mul((((*(param)).num_disallow_mode_comb) as u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    buf_ptr = populate_disallowed_mode_bmap(buf_ptr, param, (((&raw mut (tlv_len))) as *mut u32));
    wmi_mtrace((((294913 as i32)) as u32), (0 as u16), (*(cmd)).force_mode);
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((294913 as i32)) as u32), ((b"send_mlo_link_set_active_id_cmd_tlv\0".as_ptr()) as *const u8), (((839 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send MLO link set active command to FW: %d\0".as_ptr()) as *const u8), ((b"send_mlo_link_set_active_id_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 857
unsafe extern "C" fn send_mlo_link_set_active_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut param: *mut mlo_link_set_active_param) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut cmd: *mut wmi_mlo_link_set_active_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_link_set_active_cmd);
    let mut link_num_param: *mut wmi_mlo_set_active_link_number_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_set_active_link_number_param);
    let mut disallowed_mode_bmap: *mut wmi_disallowed_mlo_mode_bitmap_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_disallowed_mlo_mode_bitmap_param);
    let mut vdev_bitmap: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_link_num_param: u32 = (0 as u32);
    let mut num_vdev_bitmap: u32 = (0 as u32);
    let mut tlv_len: u32 = 0 as u32;
    let mut num_disallow_mode_comb: u32 = (0 as u32);
    let mut num_inactive_vdev_bitmap: u32 = (0 as u32);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut tag_id: u32 = 0 as u32;
    let mut force_mode: u32 = 0 as u32;
    let mut force_reason: u32 = 0 as u32;
    if (*(param)).use_ieee_link_id {
        return send_mlo_link_set_active_id_cmd_tlv(wmi_handle, param);
    }
    if (((!(((*(param)).num_vdev_bitmap) != 0))) && ((!(((*(param)).num_link_entry) != 0)))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No entry is provided vdev bit map %d link entry %d\0".as_ptr()) as *const u8), ((b"send_mlo_link_set_active_cmd_tlv\0".as_ptr()) as *const u8), (*(param)).num_vdev_bitmap, (*(param)).num_link_entry);
        return (((4 as i32)) as u32);
    }
    status = force_mode_host_to_fw((*(param)).force_mode, (((&raw mut (force_mode))) as *mut u32));
    if (((0 as u32)) != (status)) {
        return (((4 as i32)) as u32);
    }
    status = force_reason_host_to_fw((*(param)).reason, (((&raw mut (force_reason))) as *mut u32));
    if (((0 as u32)) != (status)) {
        return (((4 as i32)) as u32);
    }
    let __kf_sw_s_1: usize = match ((force_mode) as i128) {
        3 => 0,
        4 => 1,
        1 => 2,
        2 => 3,
        5 => 4,
        6 => 5,
        _ => 6,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 1 {
            num_link_num_param = (*(param)).num_link_entry;
        }
        if __kf_sw_s_1 <= 4 {
            num_vdev_bitmap = (*(param)).num_vdev_bitmap;
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 5 {
            num_vdev_bitmap = (*(param)).num_vdev_bitmap;
            num_inactive_vdev_bitmap = (*(param)).num_inactive_vdev_bitmap;
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 6 {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid force reason: %d\0".as_ptr()) as *const u8), ((b"send_mlo_link_set_active_cmd_tlv\0".as_ptr()) as *const u8), force_mode);
            return (((4 as i32)) as u32);
        }
    }
    num_disallow_mode_comb = (*(param)).num_disallow_mode_comb;
    len = (((((((((((((32 as u64)).wrapping_add((((20u64)).wrapping_mul(((num_link_num_param) as u64)))))).wrapping_add((4 as u64)))).wrapping_add((((4u64)).wrapping_mul(((num_vdev_bitmap) as u64)))))).wrapping_add((4 as u64)))).wrapping_add((((12u64)).wrapping_mul(((num_disallow_mode_comb) as u64)))))) as u32);
    if ((force_mode) == ((((6 as i32)) as u32))) {
        { let __old = len; let __nv = __old.wrapping_add((((((4 as u64)).wrapping_add((((4u64)).wrapping_mul(((num_inactive_vdev_bitmap) as u64)))))) as u32)); len = __nv; __nv };
    }
    buf = wmi_buf_alloc_fl(wmi_handle, len, ((b"send_mlo_link_set_active_cmd_tlv\0".as_ptr()) as *const u8), (((929 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_mlo_link_set_active_cmd);
    tlv_len = (((24 as u64)) as u32);
    tag_id = (((958 as i32)) as u32);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((tag_id) << (((16 as i32)) as u32))) | (((tlv_len) & ((((65535 as i32)) as u32)))));
    (*(cmd)).force_mode = force_mode;
    (*(cmd)).reason = force_reason;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"mode %d reason %d num_link_num_param %d num_vdev_bitmap %d inactive %d num_disallow_mode_comb %d\0".as_ptr()) as *const u8), (*(cmd)).force_mode, (*(cmd)).reason, num_link_num_param, num_vdev_bitmap, num_inactive_vdev_bitmap, num_disallow_mode_comb);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((28u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1179648 as i32)) as u64)) | ((((((20u64)).wrapping_mul(((num_link_num_param) as u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    if (num_link_num_param) != 0 {
        wmi_mlo_control_flags::__bf_set_dynamic_force_link_num((((&raw mut (*(cmd)).ctrl_flags)) as *mut wmi_mlo_control_flags), ((((*(param)).control_flags).dynamic_force_link_num) as u32));
        link_num_param = ((buf_ptr) as *mut wmi_mlo_set_active_link_number_param);
        tlv_len = (((16 as u64)) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_link_num_param))) { break '__kf_loop_2; }
                (*((((&raw mut (*(link_num_param)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((0 as u32)) | (((tlv_len) & ((((65535 as i32)) as u32)))));
                (*(link_num_param)).num_of_link = ((*((((&raw mut (*(param)).link_num)) as *mut mlo_link_num_param)).wrapping_offset((i) as isize))).num_of_link;
                (*(link_num_param)).vdev_type = ((*((((&raw mut (*(param)).link_num)) as *mut mlo_link_num_param)).wrapping_offset((i) as isize))).vdev_type;
                (*(link_num_param)).vdev_subtype = ((*((((&raw mut (*(param)).link_num)) as *mut mlo_link_num_param)).wrapping_offset((i) as isize))).vdev_subtype;
                (*(link_num_param)).home_freq = ((*((((&raw mut (*(param)).link_num)) as *mut mlo_link_num_param)).wrapping_offset((i) as isize))).home_freq;
                __qdf_trace_noop((((49 as i32)) as u32), ((b"entry[%d]: num_of_link %d vdev type %d subtype %d freq %d, control_flags:%d\0".as_ptr()) as *const u8), i, (*(link_num_param)).num_of_link, (*(link_num_param)).vdev_type, (*(link_num_param)).vdev_subtype, (*(link_num_param)).home_freq, ((*(cmd)).ctrl_flags).control_flags);
                { let __old = link_num_param; let __nv = (__old).wrapping_offset(1); link_num_param = __nv; __old };
            }
        }
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((((20u64)).wrapping_mul(((num_link_num_param) as u64)))) as isize); buf_ptr = __nv; __nv };
    }
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1048576 as i32)) as u64)) | ((((((4u64)).wrapping_mul(((num_vdev_bitmap) as u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    if (num_vdev_bitmap) != 0 {
        vdev_bitmap = ((buf_ptr) as *mut u32);
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_vdev_bitmap))) { break '__kf_loop_3; }
                (*(vdev_bitmap).wrapping_offset((i) as isize)) = (*((((&raw mut (*(param)).vdev_bitmap)) as *mut u32)).wrapping_offset((i) as isize));
                __qdf_trace_noop((((49 as i32)) as u32), ((b"entry[%d]: vdev_id_bitmap 0x%x \0".as_ptr()) as *const u8), i, (*(vdev_bitmap).wrapping_offset((i) as isize)));
            }
        }
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((((4u64)).wrapping_mul(((num_vdev_bitmap) as u64)))) as isize); buf_ptr = __nv; __nv };
    }
    if ((force_mode) == ((((6 as i32)) as u32))) {
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1048576 as i32)) as u64)) | ((((((4u64)).wrapping_mul(((num_inactive_vdev_bitmap) as u64)))) & ((((65535 as i32)) as u64)))))) as u32);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
        if (num_inactive_vdev_bitmap) != 0 {
            vdev_bitmap = ((buf_ptr) as *mut u32);
            {
                i = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (num_inactive_vdev_bitmap))) { break '__kf_loop_4; }
                    (*(vdev_bitmap).wrapping_offset((i) as isize)) = (*((((&raw mut (*(param)).inactive_vdev_bitmap)) as *mut u32)).wrapping_offset((i) as isize));
                    __qdf_trace_noop((((49 as i32)) as u32), ((b"entry[%d]: inactive_vdev_id_bitmap 0x%x \0".as_ptr()) as *const u8), i, (*(vdev_bitmap).wrapping_offset((i) as isize)));
                }
            }
            { let __old = buf_ptr; let __nv = __old.wrapping_offset(((((4u64)).wrapping_mul(((num_inactive_vdev_bitmap) as u64)))) as isize); buf_ptr = __nv; __nv };
        }
    } else {
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1048576 as i32)) as u32);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    }
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1179648 as i32)) as u64)) | ((((((12u64)).wrapping_mul((((*(param)).num_disallow_mode_comb) as u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    buf_ptr = populate_disallowed_mode_bmap(buf_ptr, param, (((&raw mut (tlv_len))) as *mut u32));
    wmi_mtrace((((294913 as i32)) as u32), (0 as u16), (*(cmd)).force_mode);
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, len, (((294913 as i32)) as u32), ((b"send_mlo_link_set_active_cmd_tlv\0".as_ptr()) as *const u8), (((1025 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send MLO link set active command to FW: %d\0".as_ptr()) as *const u8), ((b"send_mlo_link_set_active_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 1045
unsafe extern "C" fn extract_mlo_link_set_active_resp_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut resp: *mut mlo_link_set_active_resp) -> u32 {
    let mut evt: *mut wmi_mlo_link_set_active_resp_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_link_set_active_resp_event);
    let mut param_buf: *mut WMI_MLO_LINK_SET_ACTIVE_RESP_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_MLO_LINK_SET_ACTIVE_RESP_EVENTID_param_tlvs);
    let mut entry_num: u32 = 0 as u32;
    let mut bitmap: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: i32 = 0 as i32;
    param_buf = ((evt_buf) as *mut WMI_MLO_LINK_SET_ACTIVE_RESP_EVENTID_param_tlvs);
    if (((!(!(param_buf).is_null()))) || ((!(!(resp).is_null())))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid param\0".as_ptr()) as *const u8), ((b"extract_mlo_link_set_active_resp_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    evt = (*(param_buf)).fixed_param;
    (*(resp)).status = (*(evt)).status;
    {
        (*((((&raw mut ((*(resp)).ap_mld_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(evt)).ap_mld_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(resp)).ap_mld_mac_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(evt)).ap_mld_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(resp)).ap_mld_mac_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(evt)).ap_mld_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(resp)).ap_mld_mac_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(evt)).ap_mld_mac_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(resp)).ap_mld_mac_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(evt)).ap_mld_mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(resp)).ap_mld_mac_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(evt)).ap_mld_mac_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"status: %u use linkid %d ap mld:%pM\0".as_ptr()) as *const u8), (*(resp)).status, (*(evt)).use_ieee_link_id_bitmap, (((&raw mut ((*(resp)).ap_mld_mac_addr).bytes)) as *mut u8));
    bitmap = (*(param_buf)).current_active_ieee_link_id_bitmap;
    if ((!(bitmap).is_null()) && ((((*(param_buf)).num_current_active_ieee_link_id_bitmap) > ((0 as u32))))) {
        (*(resp)).curr_active_linkid_bitmap = (*(bitmap).wrapping_offset(((0 as i32)) as isize));
    }
    bitmap = (*(param_buf)).current_inactive_ieee_link_id_bitmap;
    if ((!(bitmap).is_null()) && ((((*(param_buf)).num_current_inactive_ieee_link_id_bitmap) > ((0 as u32))))) {
        (*(resp)).curr_inactive_linkid_bitmap = (*(bitmap).wrapping_offset(((0 as i32)) as isize));
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"curr active links: 0x%x inactive links: 0x%x num: %x %x\0".as_ptr()) as *const u8), (*(resp)).curr_active_linkid_bitmap, (*(resp)).curr_inactive_linkid_bitmap, (*(param_buf)).num_current_active_ieee_link_id_bitmap, (*(param_buf)).num_current_inactive_ieee_link_id_bitmap);
    if ((*(evt)).use_ieee_link_id_bitmap) != 0 {
        bitmap = (*(param_buf)).force_active_ieee_link_id_bitmap;
        if ((!(bitmap).is_null()) && ((((*(param_buf)).num_force_active_ieee_link_id_bitmap) > ((0 as u32))))) {
            (*(resp)).active_linkid_bitmap = (*(bitmap).wrapping_offset(((0 as i32)) as isize));
        }
        bitmap = (*(param_buf)).force_inactive_ieee_link_id_bitmap;
        if ((!(bitmap).is_null()) && ((((*(param_buf)).num_force_inactive_ieee_link_id_bitmap) > ((0 as u32))))) {
            (*(resp)).inactive_linkid_bitmap = (*(bitmap).wrapping_offset(((0 as i32)) as isize));
        }
        (*(resp)).use_ieee_link_id = ((1 as i32)) != 0;
        __qdf_trace_noop((((49 as i32)) as u32), ((b"forced active links: 0x%x inactive links: 0x%x num: %x %x\0".as_ptr()) as *const u8), (*(resp)).active_linkid_bitmap, (*(resp)).inactive_linkid_bitmap, (*(param_buf)).num_force_active_ieee_link_id_bitmap, (*(param_buf)).num_force_inactive_ieee_link_id_bitmap);
        return (0 as u32);
    }
    bitmap = (*(param_buf)).force_active_vdev_bitmap;
    entry_num = { let mut __UNIQUE_ID_x__1180: u32 = (*(param_buf)).num_force_active_vdev_bitmap;
let mut __UNIQUE_ID_y__1181: u32 = (((2 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1180) < (__UNIQUE_ID_y__1181)) { __UNIQUE_ID_x__1180 } else { __UNIQUE_ID_y__1181 }) };
    (*(resp)).active_sz = entry_num;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (entry_num))) { break '__kf_loop_1; }
            (*((((&raw mut (*(resp)).active)) as *mut u32)).wrapping_offset((i) as isize)) = (*(bitmap).wrapping_offset((i) as isize));
            __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev active[%d]: 0x%x\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(resp)).active)) as *mut u32)).wrapping_offset((i) as isize)));
        }
    }
    bitmap = (*(param_buf)).force_inactive_vdev_bitmap;
    entry_num = { let mut __UNIQUE_ID_x__1183: u32 = (*(param_buf)).num_force_inactive_vdev_bitmap;
let mut __UNIQUE_ID_y__1184: u32 = (((2 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1183) < (__UNIQUE_ID_y__1184)) { __UNIQUE_ID_x__1183 } else { __UNIQUE_ID_y__1184 }) };
    (*(resp)).inactive_sz = entry_num;
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (entry_num))) { break '__kf_loop_2; }
            (*((((&raw mut (*(resp)).inactive)) as *mut u32)).wrapping_offset((i) as isize)) = (*(bitmap).wrapping_offset((i) as isize));
            __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev inactive[%d]: 0x%x\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(resp)).inactive)) as *mut u32)).wrapping_offset((i) as isize)));
        }
    }
    return (0 as u32);
}

// source line 1129
unsafe extern "C" fn send_mlo_link_removal_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut params: *const mlo_link_removal_cmd_params) -> u32 {
    let mut fixed_params: *mut wmi_mlo_link_removal_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_link_removal_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_len: u32 = (0 as u32);
    let mut ie_len_aligned: u32 = (0 as u32);
    let mut ret: u32 = 0 as u32;
    if (!(!(params).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: command params is NULL\0".as_ptr()) as *const u8), ((b"send_mlo_link_removal_cmd_tlv\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    ie_len_aligned = (({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((((*(params)).reconfig_ml_ie_size) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as u32);
    buf_len = (((((16 as u64)).wrapping_add(((ie_len_aligned) as u64)))) as u32);
    buf = wmi_buf_alloc_fl(wmi_handle, buf_len, ((b"send_mlo_link_removal_cmd_tlv\0".as_ptr()) as *const u8), (((1150 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi buf alloc failed for link removal cmd: psoc (%pK) vdev(%u)\0".as_ptr()) as *const u8), ((b"send_mlo_link_removal_cmd_tlv\0".as_ptr()) as *const u8), (*((*(wmi_handle)).soc)).wmi_psoc, (((*(params)).vdev_id) as i32));
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    fixed_params = ((buf_ptr) as *mut wmi_mlo_link_removal_cmd_fixed_param);
    (*((((&raw mut (*(fixed_params)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (73662472 as u32);
    (*(fixed_params)).vdev_id = (((*(params)).vdev_id) as u32);
    (*(fixed_params)).reconfig_ml_ie_num_bytes_valid = (*(params)).reconfig_ml_ie_size;
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((12u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1114112 as i32)) as u32)) | (((ie_len_aligned) & ((((65535 as i32)) as u32)))));
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    qdf_mem_copy(((buf_ptr) as *mut core::ffi::c_void), (((*(params)).reconfig_ml_ie) as *const core::ffi::c_void), (*(params)).reconfig_ml_ie_size);
    wmi_mtrace((((294918 as i32)) as u32), (((*(fixed_params)).vdev_id) as u16), (0 as u32));
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, buf_len, (((294918 as i32)) as u32), ((b"send_mlo_link_removal_cmd_tlv\0".as_ptr()) as *const u8), (((1180 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send MLO link removal cmd: psoc (%pK) vdev(%u)\0".as_ptr()) as *const u8), ((b"send_mlo_link_removal_cmd_tlv\0".as_ptr()) as *const u8), (*((*(wmi_handle)).soc)).wmi_psoc, (((*(params)).vdev_id) as i32));
        wmi_buf_free(buf);
    }
    return ret;
}

// source line 1197
unsafe extern "C" fn send_mlo_vdev_pause_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut info: *mut mlo_vdev_pause) -> u32 {
    let mut fixed_params: *mut wmi_vdev_pause_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_pause_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_len: u32 = (0 as u32);
    let mut ret: u32 = 0 as u32;
    if (!(!(info).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML vdev pause info is NULL\0".as_ptr()) as *const u8), ((b"send_mlo_vdev_pause_cmd_tlv\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    buf_len = (((16u64)) as u32);
    buf = wmi_buf_alloc_fl(wmi_handle, buf_len, ((b"send_mlo_vdev_pause_cmd_tlv\0".as_ptr()) as *const u8), (((1212 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi buf alloc failed for vdev pause cmd: psoc (%pK) vdev(%u)\0".as_ptr()) as *const u8), ((b"send_mlo_vdev_pause_cmd_tlv\0".as_ptr()) as *const u8), (*((*(wmi_handle)).soc)).wmi_psoc, (((*(info)).vdev_id) as i32));
        return (((2 as i32)) as u32);
    }
    fixed_params = ((qdf_nbuf_data(buf)) as *mut wmi_vdev_pause_cmd_fixed_param);
    (*((((&raw mut (*(fixed_params)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (77201420 as u32);
    (*(fixed_params)).vdev_id = (((*(info)).vdev_id) as u32);
    (*(fixed_params)).pause_dur_ms = (*(info)).vdev_pause_duration;
    (*(fixed_params)).pause_type = (((1 as i32)) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev id: %d pause duration: %d pause type %d\0".as_ptr()) as *const u8), (*(fixed_params)).vdev_id, (*(fixed_params)).pause_dur_ms, (*(fixed_params)).pause_type);
    wmi_mtrace((((20533 as i32)) as u32), (((*(fixed_params)).vdev_id) as u16), (0 as u32));
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, buf_len, (((20533 as i32)) as u32), ((b"send_mlo_vdev_pause_cmd_tlv\0".as_ptr()) as *const u8), (((1233 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send vdev pause cmd: psoc (%pK) vdev(%u)\0".as_ptr()) as *const u8), ((b"send_mlo_vdev_pause_cmd_tlv\0".as_ptr()) as *const u8), (*((*(wmi_handle)).soc)).wmi_psoc, (((*(info)).vdev_id) as i32));
        wmi_buf_free(buf);
    }
    return ret;
}

// source line 1253
unsafe extern "C" fn extract_mlo_link_removal_evt_fixed_param_tlv(mut wmi_handle: *mut wmi_unified, mut buf: *mut core::ffi::c_void, mut params: *mut mlo_link_removal_evt_params) -> u32 {
    let mut param_buf: *mut WMI_MLO_LINK_REMOVAL_EVENTID_param_tlvs = ((buf) as *mut WMI_MLO_LINK_REMOVAL_EVENTID_param_tlvs);
    let mut ev: *mut wmi_mlo_link_removal_evt_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_link_removal_evt_fixed_param);
    if (!(!(param_buf).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Param_buf is NULL\0".as_ptr()) as *const u8), ((b"extract_mlo_link_removal_evt_fixed_param_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((29 as i32)) as u32);
    }
    if (!(!(params).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: params is NULL\0".as_ptr()) as *const u8), ((b"extract_mlo_link_removal_evt_fixed_param_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((29 as i32)) as u32);
    }
    ev = (*(param_buf)).fixed_param;
    (*(params)).vdev_id = (((*(ev)).vdev_id) as u8);
    return (0 as u32);
}

// source line 1287
unsafe extern "C" fn extract_mlo_3_link_tlt_selection_fixed_param_tlv(mut wmi_handle: *mut wmi_unified, mut buf: *mut core::ffi::c_void, mut params: *mut mlo_tlt_selection_evt_params) -> u32 {
    let mut param_buf: *mut WMI_MLO_TLT_SELECTION_FOR_TID_SPRAY_EVENTID_param_tlvs = ((buf) as *mut WMI_MLO_TLT_SELECTION_FOR_TID_SPRAY_EVENTID_param_tlvs);
    let mut ev: *mut wmi_mlo_tlt_selection_for_tid_spray_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_tlt_selection_for_tid_spray_event_fixed_param);
    if (!(!(param_buf).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Param_buf is NULL\0".as_ptr()) as *const u8), ((b"extract_mlo_3_link_tlt_selection_fixed_param_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((29 as i32)) as u32);
    }
    if (!(!(params).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: params is NULL\0".as_ptr()) as *const u8), ((b"extract_mlo_3_link_tlt_selection_fixed_param_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((29 as i32)) as u32);
    }
    ev = (*(param_buf)).fixed_param;
    {
        (*((((&raw mut ((*(params)).mld_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).mld_mac)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).mld_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).mld_mac)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).mld_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).mld_mac)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).mld_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).mld_mac)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).mld_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).mld_mac)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).mld_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).mld_mac)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    qdf_mem_copy((((((&raw mut (*(params)).link_bmap)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(ev)).link_bmap)) as *mut u32)) as *const core::ffi::c_void), (((8u64)) as u32));
    qdf_mem_copy((((((&raw mut (*(params)).link_priority)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(ev)).hwlink_priority)) as *mut u32)) as *const core::ffi::c_void), (((20u64)) as u32));
    return (0 as u32);
}

// source line 1331
unsafe extern "C" fn extract_mlo_link_removal_tbtt_update_tlv(mut wmi_handle: *mut wmi_unified, mut buf: *mut core::ffi::c_void, mut tbtt_info: *mut mlo_link_removal_tbtt_info) -> u32 {
    let mut param_buf: *mut WMI_MLO_LINK_REMOVAL_EVENTID_param_tlvs = ((buf) as *mut WMI_MLO_LINK_REMOVAL_EVENTID_param_tlvs);
    let mut tlv: *mut wmi_mlo_link_removal_tbtt_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_link_removal_tbtt_update);
    if (!(!(param_buf).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Param_buf is NULL\0".as_ptr()) as *const u8), ((b"extract_mlo_link_removal_tbtt_update_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((29 as i32)) as u32);
    }
    if (!(!(tbtt_info).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Writable argument is NULL\0".as_ptr()) as *const u8), ((b"extract_mlo_link_removal_tbtt_update_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((29 as i32)) as u32);
    }
    tlv = (*(param_buf)).tbtt_update;
    (*(tbtt_info)).tbtt_count = (*(tlv)).tbtt_count;
    (*(tbtt_info)).tsf = (((((((*(tlv)).tsf_high) as u64)) << (((32 as i32)) as u32))) | ((((*(tlv)).tsf_low) as u64)));
    (*(tbtt_info)).qtimer_reading = (((((((*(tlv)).qtimer_ts_high) as u64)) << (((32 as i32)) as u32))) | ((((*(tlv)).qtimer_ts_low) as u64)));
    return (0 as u32);
}

// source line 1370
unsafe extern "C" fn extract_mgmt_rx_mlo_link_removal_info_tlv(mut wmi_handle: *mut wmi_unified, mut buf: *mut core::ffi::c_void, mut link_removal_info: *mut mgmt_rx_mlo_link_removal_info, mut num_link_removal_info: i32) -> u32 {
    let mut param_buf: *mut WMI_MGMT_RX_EVENTID_param_tlvs = ((buf) as *mut WMI_MGMT_RX_EVENTID_param_tlvs);
    let mut tlv_arr: *mut wmi_mlo_link_removal_tbtt_count = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_link_removal_tbtt_count);
    let mut tlv_idx: i32 = (0 as i32);
    let mut info: *mut mgmt_rx_mlo_link_removal_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_rx_mlo_link_removal_info);
    if (!(!(param_buf).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Param_buf is NULL\0".as_ptr()) as *const u8), ((b"extract_mgmt_rx_mlo_link_removal_info_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((29 as i32)) as u32);
    }
    if (!(!(link_removal_info).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Writable argument is NULL\0".as_ptr()) as *const u8), ((b"extract_mgmt_rx_mlo_link_removal_info_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((29 as i32)) as u32);
    }
    if ((((num_link_removal_info) as u32)) != ((*(param_buf)).num_link_removal_tbtt_count)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link_removal_info array size (%d) is not equal tonumber of corresponding TLVs(%d) present in event\0".as_ptr()) as *const u8), ((b"extract_mgmt_rx_mlo_link_removal_info_tlv\0".as_ptr()) as *const u8), num_link_removal_info, (*(param_buf)).num_link_removal_tbtt_count);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((46 as i32)) as u32);
    }
    tlv_arr = (*(param_buf)).link_removal_tbtt_count;
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = tlv_idx; let __nv = (__old).wrapping_add(1); tlv_idx = __nv; __old }; }
            if !(((((tlv_idx) as u32)) < ((*(param_buf)).num_link_removal_tbtt_count))) { break '__kf_loop_1; }
            info = ((((link_removal_info).wrapping_offset((tlv_idx) as isize))) as *mut mgmt_rx_mlo_link_removal_info);
            (*(info)).hw_link_id = ((((((((*(tlv_arr).wrapping_offset((tlv_idx) as isize))).tbtt_info) >> (((8 as i32)) as u32))) & ((255 as u32)))) as u8);
            (*(info)).vdev_id = ((((((*(tlv_arr).wrapping_offset((tlv_idx) as isize))).tbtt_info) & ((255 as u32)))) as u8);
            (*(info)).tbtt_count = ((((((((*(tlv_arr).wrapping_offset((tlv_idx) as isize))).tbtt_info) >> (((16 as i32)) as u32))) & ((65535 as u32)))) as u16);
        }
    }
    return (0 as u32);
}

// source line 1424
unsafe extern "C" fn extract_mlo_link_disable_request_evt_param_tlv(mut wmi_handle: *mut wmi_unified, mut buf: *mut core::ffi::c_void, mut params: *mut mlo_link_disable_request_evt_params) -> u32 {
    let mut param_buf: *mut WMI_MLO_LINK_DISABLE_REQUEST_EVENTID_param_tlvs = ((buf) as *mut WMI_MLO_LINK_DISABLE_REQUEST_EVENTID_param_tlvs);
    let mut ev: *mut wmi_mlo_link_disable_request_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_link_disable_request_event_fixed_param);
    if (!(!(param_buf).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Param_buf is NULL\0".as_ptr()) as *const u8), ((b"extract_mlo_link_disable_request_evt_param_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((29 as i32)) as u32);
    }
    if (!(!(params).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: params is NULL\0".as_ptr()) as *const u8), ((b"extract_mlo_link_disable_request_evt_param_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((29 as i32)) as u32);
    }
    ev = (*(param_buf)).fixed_param;
    {
        (*((((&raw mut ((*(params)).mld_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).mld_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).mld_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).mld_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).mld_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).mld_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).mld_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).mld_addr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).mld_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).mld_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut ((*(params)).mld_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).mld_addr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    (*(params)).link_id_bitmap = (*(ev)).linkid_bitmap;
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Link id bitmap 0x%x MLD addr %pM\0".as_ptr()) as *const u8), (*(params)).link_id_bitmap, (((&raw mut ((*(params)).mld_addr).bytes)) as *mut u8));
    return (0 as u32);
}

// source line 1457
unsafe extern "C" fn extract_mlo_link_state_switch_event_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut len: u8, mut info: *mut mlo_link_switch_state_info) -> u32 {
    let mut param_buf: *mut WMI_MLO_LINK_STATE_SWITCH_EVENTID_param_tlvs = ((evt_buf) as *mut WMI_MLO_LINK_STATE_SWITCH_EVENTID_param_tlvs);
    let mut fixed_param: *mut wmi_mlo_link_state_switch_req_evt_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_link_state_switch_req_evt_fixed_param);
    let mut lnk_switch_param: *mut wmi_mlo_link_state_switch_trigger_reason = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_link_state_switch_trigger_reason);
    let mut i: u8 = 0 as u8;
    let mut num_tlv: u8 = 0 as u8;
    let mut rem_len: u8 = 0 as u8;
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: param buf is NULL\0".as_ptr()) as *const u8), ((b"extract_mlo_link_state_switch_event_tlv\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    fixed_param = (*(param_buf)).fixed_param;
    if (!(!(fixed_param).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fixed param is NULL\0".as_ptr()) as *const u8), ((b"extract_mlo_link_state_switch_event_tlv\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    num_tlv = (((*(fixed_param)).link_state_switch_count) as u8);
    if ((((num_tlv) as u32)) > ((*(param_buf)).num_switch_trigger_reason)) {
        num_tlv = (((*(param_buf)).num_switch_trigger_reason) as u8);
    }
    if ((((num_tlv) as i32)) > ((5 as i32))) {
        num_tlv = (((5 as i32)) as u8);
    }
    rem_len = ((((((len) as u64)).wrapping_sub((8u64)))) as u8);
    if ((((rem_len) as u64)) < (((((num_tlv) as u64)).wrapping_mul((28u64))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid link state switch TLVs rem_len:%d num_tlv:%d\0".as_ptr()) as *const u8), ((b"extract_mlo_link_state_switch_event_tlv\0".as_ptr()) as *const u8), ((rem_len) as i32), ((num_tlv) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    lnk_switch_param = (*(param_buf)).switch_trigger_reason;
    if (!(!(lnk_switch_param).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No TLV is present\0".as_ptr()) as *const u8), ((b"extract_mlo_link_state_switch_event_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    (*(info)).num_params = num_tlv;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_tlv) as i32)))) { break '__kf_loop_1; }
            {
                (*((((&raw mut (((*((((&raw mut (*(info)).link_switch_param)) as *mut mlo_link_switch_params)).wrapping_offset((i) as isize))).mld_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(lnk_switch_param)).ml_bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (((*((((&raw mut (*(info)).link_switch_param)) as *mut mlo_link_switch_params)).wrapping_offset((i) as isize))).mld_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(lnk_switch_param)).ml_bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (((*((((&raw mut (*(info)).link_switch_param)) as *mut mlo_link_switch_params)).wrapping_offset((i) as isize))).mld_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(lnk_switch_param)).ml_bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (((*((((&raw mut (*(info)).link_switch_param)) as *mut mlo_link_switch_params)).wrapping_offset((i) as isize))).mld_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(lnk_switch_param)).ml_bssid)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (((*((((&raw mut (*(info)).link_switch_param)) as *mut mlo_link_switch_params)).wrapping_offset((i) as isize))).mld_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(lnk_switch_param)).ml_bssid)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (((*((((&raw mut (*(info)).link_switch_param)) as *mut mlo_link_switch_params)).wrapping_offset((i) as isize))).mld_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(lnk_switch_param)).ml_bssid)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            }
            ((*((((&raw mut (*(info)).link_switch_param)) as *mut mlo_link_switch_params)).wrapping_offset((i) as isize))).active_link_bitmap = (*(lnk_switch_param)).cur_active_ieee_bitmap;
            ((*((((&raw mut (*(info)).link_switch_param)) as *mut mlo_link_switch_params)).wrapping_offset((i) as isize))).prev_link_bitmap = (*(lnk_switch_param)).prev_active_ieee_bitmap;
            ((*((((&raw mut (*(info)).link_switch_param)) as *mut mlo_link_switch_params)).wrapping_offset((i) as isize))).fw_timestamp = (*(lnk_switch_param)).host_ref_fw_timestamp_ms;
            ((*((((&raw mut (*(info)).link_switch_param)) as *mut mlo_link_switch_params)).wrapping_offset((i) as isize))).reason_code = (*(lnk_switch_param)).reason_code;
            __qdf_trace_noop((((49 as i32)) as u32), ((b"i:%d active_link_bmap:0x%x prev_bmap:0x%x reason_code:%d MLD addr: %pM\0".as_ptr()) as *const u8), ((i) as i32), ((*((((&raw mut (*(info)).link_switch_param)) as *mut mlo_link_switch_params)).wrapping_offset((i) as isize))).active_link_bitmap, ((*((((&raw mut (*(info)).link_switch_param)) as *mut mlo_link_switch_params)).wrapping_offset((i) as isize))).prev_link_bitmap, ((*((((&raw mut (*(info)).link_switch_param)) as *mut mlo_link_switch_params)).wrapping_offset((i) as isize))).reason_code, (((&raw mut (((*((((&raw mut (*(info)).link_switch_param)) as *mut mlo_link_switch_params)).wrapping_offset((i) as isize))).mld_addr).bytes)) as *mut u8));
            { let __old = lnk_switch_param; let __nv = (__old).wrapping_offset(1); lnk_switch_param = __nv; __old };
        }
    }
    return (0 as u32);
}

// source line 1525
#[unsafe(no_mangle)]
pub unsafe extern "C" fn peer_assoc_t2lm_params_size(mut req: *mut peer_assoc_params) -> u64 {
    let mut peer_assoc_t2lm_size: u64 = (((4 as u64)).wrapping_add(((((((((((*(req)).t2lm_params).num_dir) as i32)).wrapping_mul((8 as i32)))) as u64)).wrapping_mul((8u64)))));
    return peer_assoc_t2lm_size;
}

// source line 1534
unsafe extern "C" fn peer_assoc_populate_t2lm_tlv(mut cmd: *mut wmi_peer_assoc_tid_to_link_map, mut t2lm: *mut wlan_host_t2lm_of_tids, mut tid_num: u8) {
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (71106564 as u32);
    {
        { let __lp = ((&raw mut (*(cmd)).tid_to_link_map_info)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((31 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).tid_to_link_map_info)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((tid_num) as u32)) & ((31 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).tid_to_link_map_info)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((96 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).tid_to_link_map_info)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(t2lm)).direction) & ((3 as u32)))) << (((5 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).tid_to_link_map_info)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((128 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).tid_to_link_map_info)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(t2lm)).default_link_mapping) as u32)) & ((1 as u32)))) << (((7 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(cmd)).tid_to_link_map_info)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16776960 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(cmd)).tid_to_link_map_info)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*((((&raw mut (*(t2lm)).t2lm_provisioned_links)) as *mut u16)).wrapping_offset((tid_num) as isize))) as u32)) & ((65535 as u32)))) << (((8 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"Add T2LM TLV: tid_to_link_map_info:%x\0".as_ptr()) as *const u8), (*(cmd)).tid_to_link_map_info);
}

// source line 1566
#[unsafe(no_mangle)]
pub unsafe extern "C" fn peer_assoc_add_tid_to_link_map(mut buf_ptr: *mut u8, mut req: *mut peer_assoc_params) -> *mut u8 {
    let mut t2lm_params: *mut wmi_host_tid_to_link_map_params = (((&raw mut (*(req)).t2lm_params)) as *mut wmi_host_tid_to_link_map_params);
    let mut cmd: *mut wmi_peer_assoc_tid_to_link_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_assoc_tid_to_link_map);
    let mut dir: u8 = (0 as u8);
    let mut tid_num: u8 = (0 as u8);
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1179648 as i32)) as u64)) | (((((((((((((*(req)).t2lm_params).num_dir) as i32)).wrapping_mul((8 as i32)))) as u64)).wrapping_mul((8u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4u64)) as isize); buf_ptr = __nv; __nv };
    {
        dir = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = dir; let __nv = (__old).wrapping_add(1); dir = __nv; __old }; }
            if !(((((dir) as i32)) < ((((*(t2lm_params)).num_dir) as i32)))) { break '__kf_loop_1; }
            __qdf_trace_noop((((49 as i32)) as u32), ((b"Add T2LM TLV for peer: %pM direction:%d\0".as_ptr()) as *const u8), (((&raw mut (*(t2lm_params)).peer_macaddr)) as *mut u8), ((*((((&raw mut (*(t2lm_params)).t2lm_info)) as *mut wlan_host_t2lm_of_tids)).wrapping_offset((dir) as isize))).direction);
            {
                tid_num = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = tid_num; let __nv = (__old).wrapping_add(1); tid_num = __nv; __old }; }
                    if !(((((tid_num) as i32)) < ((8 as i32)))) { break '__kf_loop_2; }
                    cmd = ((buf_ptr) as *mut wmi_peer_assoc_tid_to_link_map);
                    peer_assoc_populate_t2lm_tlv(cmd, (((((((&raw mut (*(t2lm_params)).t2lm_info)) as *mut wlan_host_t2lm_of_tids)).wrapping_offset((dir) as isize))) as *mut wlan_host_t2lm_of_tids), tid_num);
                    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((8u64)) as isize); buf_ptr = __nv; __nv };
                }
            }
        }
    }
    return buf_ptr;
}

// source line 1692
unsafe extern "C" fn find_buf_len_pref_link(mut params: *mut wmi_host_tid_to_link_map_params, mut t2lm_info: bool) -> u32 {
    let mut buf_len: u32 = (0 as u32);
    buf_len = (((((28 as u64)).wrapping_add((((((((((*(params)).num_dir) as i32)).wrapping_mul((8 as i32)))) as u64)).wrapping_mul((8u64)))))) as u32);
    return buf_len;
}

// source line 1704
unsafe extern "C" fn populate_link_control_tlv(mut buf_ptr: *mut u8, mut params: *mut wmi_host_tid_to_link_map_params) -> *mut u8 {
    return buf_ptr;
}

// source line 1712
unsafe extern "C" fn populate_fill_t2lm_timer_tlv(mut cmd: *mut wmi_peer_tid_to_link_map_fixed_param, mut params: *mut wmi_host_tid_to_link_map_params) {
    (*(cmd)).mapping_switch_time = (((*(params)).mapping_switch_time) as u32);
    (*(cmd)).expected_duration = (*(params)).expected_duration;
}

// source line 1731
unsafe extern "C" fn extract_mlo_link_switch_request_event_tlv(mut wmi_handle: *mut wmi_unified, mut buf: *mut core::ffi::c_void, mut req: *mut wlan_mlo_link_switch_req) -> u32 {
    let mut param_buf: *mut WMI_MLO_LINK_SWITCH_REQUEST_EVENTID_param_tlvs = ((buf) as *mut WMI_MLO_LINK_SWITCH_REQUEST_EVENTID_param_tlvs);
    let mut ev: *mut wmi_mlo_link_switch_req_evt_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_link_switch_req_evt_fixed_param);
    if (!(!(param_buf).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: buf is NULL\0".as_ptr()) as *const u8), ((b"extract_mlo_link_switch_request_event_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((29 as i32)) as u32);
    }
    if (!(!(req).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: req is NULL\0".as_ptr()) as *const u8), ((b"extract_mlo_link_switch_request_event_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((29 as i32)) as u32);
    }
    ev = (*(param_buf)).fixed_param;
    (*(req)).vdev_id = (((*(ev)).vdev_id) as u8);
    (*(req)).curr_ieee_link_id = (((*(ev)).curr_ieee_link_id) as u8);
    (*(req)).new_ieee_link_id = (((*(ev)).new_ieee_link_id) as u8);
    (*(req)).new_primary_freq = (*(ev)).new_primary_freq;
    (*(req)).new_phymode = (*(ev)).new_phymode;
    (*(req)).reason = (*(ev)).reason;
    return (0 as u32);
}

// source line 1760
unsafe extern "C" fn send_link_switch_request_cnf_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut wlan_mlo_link_switch_cnf) -> u32 {
    let mut cmd: *mut wmi_mlo_link_switch_cnf_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_link_switch_cnf_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: u32 = (0 as u32);
    let mut buf_len: u32 = (((16u64)) as u32);
    buf = wmi_buf_alloc_fl(wmi_handle, buf_len, ((b"send_link_switch_request_cnf_cmd_tlv\0".as_ptr()) as *const u8), (((1771 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi buf alloc failed for vdev id %d while link state cmd send: \0".as_ptr()) as *const u8), ((b"send_link_switch_request_cnf_cmd_tlv\0".as_ptr()) as *const u8), (*(params)).vdev_id);
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_mlo_link_switch_cnf_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (77725708 as u32);
    (*(cmd)).vdev_id = (*(params)).vdev_id;
    (*(cmd)).status = (*(params)).status;
    (*(cmd)).reason = (*(params)).reason;
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((16u64)) as isize); buf_ptr = __nv; __nv };
    wmi_mtrace((((294922 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, buf_len, (((294922 as i32)) as u32), ((b"send_link_switch_request_cnf_cmd_tlv\0".as_ptr()) as *const u8), (((1793 as i32)) as u32));
    if (ret) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send ml link switch cnf command to FW: %d vdev id %d\0".as_ptr()) as *const u8), ((b"send_link_switch_request_cnf_cmd_tlv\0".as_ptr()) as *const u8), ret, (*(cmd)).vdev_id);
        wmi_buf_free(buf);
    }
    return ret;
}

// source line 1804
unsafe extern "C" fn send_link_state_request_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut wmi_host_link_state_params) -> u32 {
    let mut cmd: *mut wmi_mlo_vdev_get_link_info_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_vdev_get_link_info_cmd_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: u32 = (0 as u32);
    let mut buf_len: u32 = (0 as u32);
    buf_len = (((16u64)) as u32);
    buf = wmi_buf_alloc_fl(wmi_handle, buf_len, ((b"send_link_state_request_cmd_tlv\0".as_ptr()) as *const u8), (((1815 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi buf alloc failed for vdev id %d while link state cmd send: \0".as_ptr()) as *const u8), ((b"send_link_state_request_cmd_tlv\0".as_ptr()) as *const u8), (((*(params)).vdev_id) as i32));
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_mlo_vdev_get_link_info_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (76087308 as u32);
    (*(cmd)).vdev_id = (((*(params)).vdev_id) as u32);
    {
        (*((((&raw mut (*(cmd)).mld_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut (*(params)).mld_mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut (*(params)).mld_mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (*(params)).mld_mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (*(params)).mld_mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).mld_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut (*(params)).mld_mac)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (*(params)).mld_mac)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((16u64)) as isize); buf_ptr = __nv; __nv };
    wmi_mtrace((((294920 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, buf_len, (((294920 as i32)) as u32), ((b"send_link_state_request_cmd_tlv\0".as_ptr()) as *const u8), (((1836 as i32)) as u32));
    if (ret) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send ml link state command to FW: %d vdev id %d\0".as_ptr()) as *const u8), ((b"send_link_state_request_cmd_tlv\0".as_ptr()) as *const u8), ret, (*(cmd)).vdev_id);
        wmi_buf_free(buf);
    }
    return ret;
}

// source line 1846
unsafe extern "C" fn send_link_set_bss_params_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut wmi_host_link_bss_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmd: *mut wmi_mlo_set_link_bss_params_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_set_link_bss_params_cmd_fixed_param);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut bss_param: *mut wmi_mlo_link_bss_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_link_bss_param);
    let mut fw_phy_mode: u32 = 0 as u32;
    let mut len: u64 = 0 as u64;
    if (!((((*(params)).chan).ch_freq) != 0)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ch_freq 0 for link %d\0".as_ptr()) as *const u8), ((b"send_link_set_bss_params_cmd_tlv\0".as_ptr()) as *const u8), (((*(params)).link_id) as i32));
        return (((16 as i32)) as u32);
    }
    len = (76 as u64);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"send_link_set_bss_params_cmd_tlv\0".as_ptr()) as *const u8), (((1866 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_buf_alloc failed\0".as_ptr()) as *const u8), ((b"send_link_set_bss_params_cmd_tlv\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_mlo_set_link_bss_params_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (77594636 as u32);
    {
        (*((((&raw mut (*(cmd)).ap_mld_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut (*(params)).ap_mld_mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut (*(params)).ap_mld_mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (*(params)).ap_mld_mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (*(params)).ap_mld_mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).ap_mld_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut (*(params)).ap_mld_mac)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (*(params)).ap_mld_mac)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((16u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179704 as u64)) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4 as u64)) as isize); buf_ptr = __nv; __nv };
    bss_param = ((buf_ptr) as *mut wmi_mlo_link_bss_param);
    (*((((&raw mut (*(bss_param)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (77529140 as u32);
    (*(bss_param)).ieee_link_id = (((*(params)).link_id) as u32);
    ((*(bss_param)).wmi_chan).mhz = ((((*(params)).chan).ch_freq) as u32);
    ((*(bss_param)).wmi_chan).band_center_freq1 = ((*(params)).chan).ch_cfreq1;
    ((*(bss_param)).wmi_chan).band_center_freq2 = ((*(params)).chan).ch_cfreq2;
    fw_phy_mode = wmi_host_to_fw_phymode(((*(params)).chan).ch_phymode);
    {
        { let __lp = ((&raw mut (*((((&raw mut (*(bss_param)).wmi_chan)) as *mut wmi_channel))).info)) as *mut u32; let __old = *__lp; let __nv = (__old & ((4294967232 as u32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*((((&raw mut (*(bss_param)).wmi_chan)) as *mut wmi_channel))).info)) as *mut u32; let __old = *__lp; let __nv = (__old | (fw_phy_mode)); *__lp = __nv; __nv };
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"ap mld mac: %pM link id %d chan freq %d cfreq1 %d cfreq2 %d fw phymode %d\0".as_ptr()) as *const u8), (((&raw mut (*(params)).ap_mld_mac)) as *mut u8), (*(bss_param)).ieee_link_id, ((*(bss_param)).wmi_chan).mhz, ((*(bss_param)).wmi_chan).band_center_freq1, ((*(bss_param)).wmi_chan).band_center_freq2, fw_phy_mode);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((56u64)) as isize); buf_ptr = __nv; __nv };
    wmi_mtrace((((294921 as i32)) as u32), (0 as u16), (0 as u32));
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((294921 as i32)) as u32), ((b"send_link_set_bss_params_cmd_tlv\0".as_ptr()) as *const u8), (((1913 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send link set bss command ret = %d\0".as_ptr()) as *const u8), ((b"send_link_set_bss_params_cmd_tlv\0".as_ptr()) as *const u8), status);
        wmi_buf_free(buf);
    }
    return status;
}

// source line 1923
unsafe extern "C" fn extract_mlo_link_state_event_tlv(mut wmi_handle: *mut wmi_unified, mut buf: *mut core::ffi::c_void, mut params: *mut ml_link_state_info_event) -> u32 {
    let mut param_buf: *mut WMI_MLO_VDEV_LINK_INFO_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_MLO_VDEV_LINK_INFO_EVENTID_param_tlvs);
    let mut ev: *mut wmi_mlo_vdev_link_info_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_vdev_link_info_event_fixed_param);
    let mut link_info: *mut wmi_mlo_vdev_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_vdev_link_info);
    let mut num_info: i32 = (0 as i32);
    let mut mld_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut num_link_info: u32 = (0 as u32);
    param_buf = ((buf) as *mut WMI_MLO_VDEV_LINK_INFO_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Param_buf is NULL\0".as_ptr()) as *const u8), ((b"extract_mlo_link_state_event_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    ev = (*(param_buf)).fixed_param;
    link_info = (*(param_buf)).mlo_vdev_link_info;
    num_link_info = (*(param_buf)).num_mlo_vdev_link_info;
    (*(params)).status = (*(ev)).status;
    (*(params)).vdev_id = (((*(ev)).vdev_id) as u8);
    (*(params)).hw_mode_index = (*(ev)).hw_mode_index;
    (*(params)).num_mlo_vdev_link_info = ((num_link_info) as u16);
    mld_addr = (((&raw mut ((*(params)).mldaddr).bytes)) as *mut u8);
    {
        (*(mld_addr).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).mld_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*(mld_addr).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).mld_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*(mld_addr).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).mld_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*(mld_addr).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).mld_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*(mld_addr).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(ev)).mld_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*(mld_addr).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(ev)).mld_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    if (((((*(params)).num_mlo_vdev_link_info) as i32)) > ((3 as i32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid number of vdev link info\0".as_ptr()) as *const u8), ((b"extract_mlo_link_state_event_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    {
        num_info = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = num_info; let __nv = (__old).wrapping_add(1); num_info = __nv; __old }; }
            if !(((((num_info) as u32)) < (num_link_info))) { break '__kf_loop_1; }
            ml_link_info::__bf_set_vdev_id((((((((&raw mut (*(params)).link_info)) as *mut ml_link_info)).wrapping_offset((num_info) as isize))) as *mut ml_link_info), (((*(link_info)).link_info) & ((255 as u32))));
            ml_link_info::__bf_set_link_id((((((((&raw mut (*(params)).link_info)) as *mut ml_link_info)).wrapping_offset((num_info) as isize))) as *mut ml_link_info), (((((*(link_info)).link_info) >> (((8 as i32)) as u32))) & ((255 as u32))));
            ml_link_info::__bf_set_link_status((((((((&raw mut (*(params)).link_info)) as *mut ml_link_info)).wrapping_offset((num_info) as isize))) as *mut ml_link_info), (((((*(link_info)).link_info) >> (((16 as i32)) as u32))) & ((3 as u32))));
            ((*((((&raw mut (*(params)).link_info)) as *mut ml_link_info)).wrapping_offset((num_info) as isize))).chan_freq = (*(link_info)).chan_freq;
            { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
        }
    }
    return (0 as u32);
}

// source line 1977
unsafe extern "C" fn send_mlo_peer_tid_to_link_map_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut wmi_host_tid_to_link_map_params, mut t2lm_info: bool) -> u32 {
    let mut cmd: *mut wmi_peer_tid_to_link_map_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_tid_to_link_map_fixed_param);
    let mut t2lm: *mut wmi_tid_to_link_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_tid_to_link_map);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: u32 = (0 as u32);
    let mut buf_len: u32 = (0 as u32);
    let mut dir: u8 = (0 as u8);
    let mut tid_num: u8 = (0 as u8);
    buf_len = find_buf_len_pref_link(params, t2lm_info);
    buf = wmi_buf_alloc_fl(wmi_handle, buf_len, ((b"send_mlo_peer_tid_to_link_map_cmd_tlv\0".as_ptr()) as *const u8), (((1992 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi buf alloc failed for mlo_peer_mac: %pM\0".as_ptr()) as *const u8), ((b"send_mlo_peer_tid_to_link_map_cmd_tlv\0".as_ptr()) as *const u8), (((&raw mut (*(params)).peer_macaddr)) as *mut u8));
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_peer_tid_to_link_map_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (71041044 as u32);
    (*(cmd)).pdev_id = (((*((*(wmi_handle)).ops)).convert_pdev_id_host_to_target).unwrap_unchecked())(wmi_handle, (((*(params)).pdev_id) as u32));
    {
        (*((((&raw mut (*(cmd)).link_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut (*(params)).peer_macaddr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut (*(params)).peer_macaddr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut (*(params)).peer_macaddr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (*(params)).peer_macaddr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (*(cmd)).link_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut (*(params)).peer_macaddr)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (*(params)).peer_macaddr)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((24u64)) as isize); buf_ptr = __nv; __nv };
    populate_fill_t2lm_timer_tlv(cmd, params);
    if t2lm_info {
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1179648 as i32)) as u64)) | ((((((((((((*(params)).num_dir) as i32)).wrapping_mul((8 as i32)))) as u64)).wrapping_mul((8u64)))) & ((((65535 as i32)) as u64)))))) as u32);
        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4u64)) as isize); buf_ptr = __nv; __nv };
        {
            dir = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = dir; let __nv = (__old).wrapping_add(1); dir = __nv; __old }; }
                if !(((((dir) as i32)) < ((((*(params)).num_dir) as i32)))) { break '__kf_loop_1; }
                __qdf_trace_noop((((49 as i32)) as u32), ((b"Add T2LM TLV for peer: %pM direction:%d\0".as_ptr()) as *const u8), (((&raw mut (*(params)).peer_macaddr)) as *mut u8), ((*((((&raw mut (*(params)).t2lm_info)) as *mut wlan_host_t2lm_of_tids)).wrapping_offset((dir) as isize))).direction);
                {
                    tid_num = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = tid_num; let __nv = (__old).wrapping_add(1); tid_num = __nv; __old }; }
                        if !(((((tid_num) as i32)) < ((8 as i32)))) { break '__kf_loop_2; }
                        t2lm = ((buf_ptr) as *mut wmi_tid_to_link_map);
                        (*((((&raw mut (*(t2lm)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (70975492 as u32);
                        {
                            { let __lp = ((&raw mut (*(t2lm)).tid_to_link_map_info)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((31 as u32))))); *__lp = __nv; __nv };
                            { let __lp = ((&raw mut (*(t2lm)).tid_to_link_map_info)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((tid_num) as u32)) & ((31 as u32))))); *__lp = __nv; __nv };
                        }
                        {
                            { let __lp = ((&raw mut (*(t2lm)).tid_to_link_map_info)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((96 as u32))))); *__lp = __nv; __nv };
                            { let __lp = ((&raw mut (*(t2lm)).tid_to_link_map_info)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((*((((&raw mut (*(params)).t2lm_info)) as *mut wlan_host_t2lm_of_tids)).wrapping_offset((dir) as isize))).direction) & ((3 as u32)))) << (((5 as i32)) as u32)))); *__lp = __nv; __nv };
                        }
                        {
                            { let __lp = ((&raw mut (*(t2lm)).tid_to_link_map_info)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((128 as u32))))); *__lp = __nv; __nv };
                            { let __lp = ((&raw mut (*(t2lm)).tid_to_link_map_info)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((*((((&raw mut (*(params)).t2lm_info)) as *mut wlan_host_t2lm_of_tids)).wrapping_offset((dir) as isize))).default_link_mapping) as u32)) & ((1 as u32)))) << (((7 as i32)) as u32)))); *__lp = __nv; __nv };
                        }
                        {
                            { let __lp = ((&raw mut (*(t2lm)).tid_to_link_map_info)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16776960 as u32))))); *__lp = __nv; __nv };
                            { let __lp = ((&raw mut (*(t2lm)).tid_to_link_map_info)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*((((&raw mut ((*((((&raw mut (*(params)).t2lm_info)) as *mut wlan_host_t2lm_of_tids)).wrapping_offset((dir) as isize))).t2lm_provisioned_links)) as *mut u16)).wrapping_offset((tid_num) as isize))) as u32)) & ((65535 as u32)))) << (((8 as i32)) as u32)))); *__lp = __nv; __nv };
                        }
                        { let __old = buf_ptr; let __nv = __old.wrapping_offset(((8u64)) as isize); buf_ptr = __nv; __nv };
                        __qdf_trace_noop((((49 as i32)) as u32), ((b"Add T2LM TLV: tid_to_link_map_info:%x\0".as_ptr()) as *const u8), (*(t2lm)).tid_to_link_map_info);
                    }
                }
            }
        }
    } else {
        (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1179648 as i32)) as u32);
        buf_ptr = (buf_ptr).wrapping_offset(((4 as u64)) as isize);
    }
    buf_ptr = populate_link_control_tlv(buf_ptr, params);
    wmi_mtrace((((294917 as i32)) as u32), (((*(cmd)).pdev_id) as u16), (0 as u32));
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, buf_len, (((294917 as i32)) as u32), ((b"send_mlo_peer_tid_to_link_map_cmd_tlv\0".as_ptr()) as *const u8), (((2070 as i32)) as u32));
    if (ret) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send T2LM command to FW: %d mlo_peer_mac: %pM\0".as_ptr()) as *const u8), ((b"send_mlo_peer_tid_to_link_map_cmd_tlv\0".as_ptr()) as *const u8), ret, (((&raw mut (*(params)).peer_macaddr)) as *mut u8));
        wmi_buf_free(buf);
    }
    return ret;
}

// source line 2080
unsafe extern "C" fn update_t2lm_ie_info_params(mut info: *mut wmi_mlo_ap_vdev_tid_to_link_map_ie_info, mut params: *mut wlan_mlo_t2lm_ie) {
    {
        { let __lp = ((&raw mut (*(info)).tid_to_link_map_ctrl)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((3 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(info)).tid_to_link_map_ctrl)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((*(params)).t2lm).direction) & ((3 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(info)).tid_to_link_map_ctrl)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(info)).tid_to_link_map_ctrl)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((*(params)).t2lm).default_link_mapping) as u32)) & ((1 as u32)))) << (((2 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    (*(info)).map_switch_time = ((((*(params)).t2lm).mapping_switch_time) as u32);
    {
        { let __lp = ((&raw mut (*(info)).tid_to_link_map_ctrl)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(info)).tid_to_link_map_ctrl)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((*(params)).t2lm).mapping_switch_time_present) as u32)) & ((1 as u32)))) << (((3 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    (*(info)).expected_duration = ((*(params)).t2lm).expected_duration;
    {
        { let __lp = ((&raw mut (*(info)).tid_to_link_map_ctrl)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(info)).tid_to_link_map_ctrl)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((*(params)).t2lm).expected_duration_present) as u32)) & ((1 as u32)))) << (((4 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    (*(info)).disabled_link_bitmap = (((*(params)).disabled_link_bitmap) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"disabled_link_bitmap:%d\0".as_ptr()) as *const u8), (*(info)).disabled_link_bitmap);
    {
        { let __lp = ((&raw mut (*(info)).tid_to_link_map_ctrl)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((32 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(info)).tid_to_link_map_ctrl)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((*(params)).t2lm).link_mapping_size) as u32)) & ((1 as u32)))) << (((5 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"tid_to_link_map_ctrl:%x map_switch_time:%d expected_duration:%d\0".as_ptr()) as *const u8), (*(info)).tid_to_link_map_ctrl, (*(info)).map_switch_time, (*(info)).expected_duration);
    if ((*(params)).t2lm).default_link_mapping {
        return;
    }
    {
        { let __lp = ((&raw mut (*(info)).tid_to_link_map_ctrl)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((65280 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(info)).tid_to_link_map_ctrl)) as *mut u32; let __old = *__lp; let __nv = (__old | ((65280 as u32))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(info)).ieee_tid_0_1_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((32767 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(info)).ieee_tid_0_1_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*((((&raw mut ((*(params)).t2lm).ieee_link_map_tid)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as u32)) & ((32767 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(info)).ieee_tid_0_1_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2147418112 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(info)).ieee_tid_0_1_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*((((&raw mut ((*(params)).t2lm).ieee_link_map_tid)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as u32)) & ((32767 as u32)))) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(info)).ieee_tid_2_3_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((32767 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(info)).ieee_tid_2_3_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*((((&raw mut ((*(params)).t2lm).ieee_link_map_tid)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as u32)) & ((32767 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(info)).ieee_tid_2_3_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2147418112 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(info)).ieee_tid_2_3_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*((((&raw mut ((*(params)).t2lm).ieee_link_map_tid)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as u32)) & ((32767 as u32)))) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(info)).ieee_tid_4_5_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((32767 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(info)).ieee_tid_4_5_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*((((&raw mut ((*(params)).t2lm).ieee_link_map_tid)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as u32)) & ((32767 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(info)).ieee_tid_4_5_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2147418112 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(info)).ieee_tid_4_5_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*((((&raw mut ((*(params)).t2lm).ieee_link_map_tid)) as *mut u16)).wrapping_offset(((5 as i32)) as isize))) as u32)) & ((32767 as u32)))) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(info)).ieee_tid_6_7_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((32767 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(info)).ieee_tid_6_7_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*((((&raw mut ((*(params)).t2lm).ieee_link_map_tid)) as *mut u16)).wrapping_offset(((6 as i32)) as isize))) as u32)) & ((32767 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(info)).ieee_tid_6_7_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2147418112 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(info)).ieee_tid_6_7_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*((((&raw mut ((*(params)).t2lm).ieee_link_map_tid)) as *mut u16)).wrapping_offset(((7 as i32)) as isize))) as u32)) & ((32767 as u32)))) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(info)).hw_tid_0_1_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((65535 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(info)).hw_tid_0_1_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*((((&raw mut ((*(params)).t2lm).hw_link_map_tid)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as u32)) & ((65535 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(info)).hw_tid_0_1_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4294901760 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(info)).hw_tid_0_1_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*((((&raw mut ((*(params)).t2lm).hw_link_map_tid)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as u32)) & ((65535 as u32)))) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(info)).hw_tid_2_3_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((65535 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(info)).hw_tid_2_3_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*((((&raw mut ((*(params)).t2lm).hw_link_map_tid)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as u32)) & ((65535 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(info)).hw_tid_2_3_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4294901760 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(info)).hw_tid_2_3_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*((((&raw mut ((*(params)).t2lm).hw_link_map_tid)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as u32)) & ((65535 as u32)))) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(info)).hw_tid_4_5_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((65535 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(info)).hw_tid_4_5_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*((((&raw mut ((*(params)).t2lm).hw_link_map_tid)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as u32)) & ((65535 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(info)).hw_tid_4_5_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4294901760 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(info)).hw_tid_4_5_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*((((&raw mut ((*(params)).t2lm).hw_link_map_tid)) as *mut u16)).wrapping_offset(((5 as i32)) as isize))) as u32)) & ((65535 as u32)))) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(info)).hw_tid_6_7_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((65535 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(info)).hw_tid_6_7_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*((((&raw mut ((*(params)).t2lm).hw_link_map_tid)) as *mut u16)).wrapping_offset(((6 as i32)) as isize))) as u32)) & ((65535 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((&raw mut (*(info)).hw_tid_6_7_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4294901760 as u32))))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(info)).hw_tid_6_7_link_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*((((&raw mut ((*(params)).t2lm).hw_link_map_tid)) as *mut u16)).wrapping_offset(((7 as i32)) as isize))) as u32)) & ((65535 as u32)))) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    __qdf_trace_noop((((49 as i32)) as u32), ((b"tid_to_link_map_ctrl:%x\0".as_ptr()) as *const u8), (*(info)).tid_to_link_map_ctrl);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"ieee_link_map: tid_0_1:%x tid_2_3:%x tid_4_5:%x tid_6_7:%x\0".as_ptr()) as *const u8), (*(info)).ieee_tid_0_1_link_map, (*(info)).ieee_tid_2_3_link_map, (*(info)).ieee_tid_4_5_link_map, (*(info)).ieee_tid_6_7_link_map);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"hw_link_map: tid_0_1:%x tid_2_3:%x tid_4_5:%x tid_6_7:%x\0".as_ptr()) as *const u8), (*(info)).hw_tid_0_1_link_map, (*(info)).hw_tid_2_3_link_map, (*(info)).hw_tid_4_5_link_map, (*(info)).hw_tid_6_7_link_map);
}

// source line 2193
unsafe extern "C" fn send_mlo_vdev_tid_to_link_map_cmd_tlv(mut wmi_handle: *mut wmi_unified, mut params: *mut wmi_host_tid_to_link_map_ap_params) -> u32 {
    let mut cmd: *mut wmi_mlo_ap_vdev_tid_to_link_map_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_ap_vdev_tid_to_link_map_cmd_fixed_param);
    let mut info: *mut wmi_mlo_ap_vdev_tid_to_link_map_ie_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_ap_vdev_tid_to_link_map_ie_info);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: u32 = (0 as u32);
    let mut buf_len: u32 = (0 as u32);
    let mut num_info: u32 = (0 as u32);
    if (((((*(params)).num_t2lm_info) as i32)) > ((2 as i32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send T2LM command to FW for vdev id %d as t2lm info %d is greater than max %d\0".as_ptr()) as *const u8), ((b"send_mlo_vdev_tid_to_link_map_cmd_tlv\0".as_ptr()) as *const u8), (((*(params)).vdev_id) as i32), (((*(params)).num_t2lm_info) as i32), (2 as i32));
        return (((4 as i32)) as u32);
    }
    buf_len = (((((20 as u64)).wrapping_add((((((*(params)).num_t2lm_info) as u64)).wrapping_mul((52u64)))))) as u32);
    buf = wmi_buf_alloc_fl(wmi_handle, buf_len, ((b"send_mlo_vdev_tid_to_link_map_cmd_tlv\0".as_ptr()) as *const u8), (((2217 as i32)) as u32));
    if (!(!(buf).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi buf alloc failed for vdev id %d while t2lm map cmd send: \0".as_ptr()) as *const u8), ((b"send_mlo_vdev_tid_to_link_map_cmd_tlv\0".as_ptr()) as *const u8), (((*(params)).vdev_id) as i32));
        return (((2 as i32)) as u32);
    }
    buf_ptr = qdf_nbuf_data(buf);
    cmd = ((buf_ptr) as *mut wmi_mlo_ap_vdev_tid_to_link_map_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (74579980 as u32);
    (*(cmd)).pdev_id = (((*((*(wmi_handle)).ops)).convert_pdev_id_host_to_target).unwrap_unchecked())(wmi_handle, (((*(params)).pdev_id) as u32));
    (*(cmd)).vdev_id = (((*(params)).vdev_id) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"pdev_id:%d vdev_id:%d num_t2lm_info:%d\0".as_ptr()) as *const u8), (*(cmd)).pdev_id, (*(cmd)).vdev_id, (((*(params)).num_t2lm_info) as i32));
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((16u64)) as isize); buf_ptr = __nv; __nv };
    (*(((buf_ptr) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((1179648 as i32)) as u64)) | ((((((((*(params)).num_t2lm_info) as u64)).wrapping_mul((52u64)))) & ((((65535 as i32)) as u64)))))) as u32);
    { let __old = buf_ptr; let __nv = __old.wrapping_offset(((4u64)) as isize); buf_ptr = __nv; __nv };
    {
        num_info = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = num_info; let __nv = (__old).wrapping_add(1); num_info = __nv; __old }; }
            if !(((num_info) < ((((*(params)).num_t2lm_info) as u32)))) { break '__kf_loop_1; }
            info = ((buf_ptr) as *mut wmi_mlo_ap_vdev_tid_to_link_map_ie_info);
            (*((((&raw mut (*(info)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (74711088 as u32);
            update_t2lm_ie_info_params(info, (((((((&raw mut (*(params)).info)) as *mut wlan_mlo_t2lm_ie)).wrapping_offset((num_info) as isize))) as *mut wlan_mlo_t2lm_ie));
            { let __old = buf_ptr; let __nv = __old.wrapping_offset(((52u64)) as isize); buf_ptr = __nv; __nv };
        }
    }
    wmi_mtrace((((294919 as i32)) as u32), (((*(cmd)).vdev_id) as u16), (0 as u32));
    ret = wmi_unified_cmd_send_fl(wmi_handle, buf, buf_len, (((294919 as i32)) as u32), ((b"send_mlo_vdev_tid_to_link_map_cmd_tlv\0".as_ptr()) as *const u8), (((2260 as i32)) as u32));
    if (ret) != 0 {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send T2LM command to FW: %d vdev id %d\0".as_ptr()) as *const u8), ((b"send_mlo_vdev_tid_to_link_map_cmd_tlv\0".as_ptr()) as *const u8), ret, (*(cmd)).vdev_id);
        wmi_buf_free(buf);
    }
    return ret;
}

// source line 2271
unsafe extern "C" fn extract_mlo_vdev_tid_to_link_map_event_tlv(mut wmi_handle: *mut wmi_unified, mut buf: *mut u8, mut params: *mut mlo_vdev_host_tid_to_link_map_resp) -> u32 {
    let mut param_buf: *mut WMI_MLO_AP_VDEV_TID_TO_LINK_MAP_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_MLO_AP_VDEV_TID_TO_LINK_MAP_EVENTID_param_tlvs);
    let mut ev: *mut wmi_mlo_ap_vdev_tid_to_link_map_evt_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_ap_vdev_tid_to_link_map_evt_fixed_param);
    param_buf = ((buf) as *mut WMI_MLO_AP_VDEV_TID_TO_LINK_MAP_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Param_buf is NULL\0".as_ptr()) as *const u8), ((b"extract_mlo_vdev_tid_to_link_map_event_tlv\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    ev = (*(param_buf)).fixed_param;
    (*(params)).vdev_id = (((*(ev)).vdev_id) as u8);
    (*(params)).status = (*(ev)).status_type;
    (*(params)).mapping_switch_tsf = (*(ev)).mapping_switch_tsf;
    return (0 as u32);
}

// source line 2296
unsafe extern "C" fn extract_mlo_vdev_bcast_tid_to_link_map_event_tlv(mut wmi_handle: *mut wmi_unified, mut buf: *mut core::ffi::c_void, mut bcast_info: *mut mlo_bcast_t2lm_info) -> u32 {
    let mut param_tlvs: *mut WMI_MGMT_RX_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_MGMT_RX_EVENTID_param_tlvs);
    let mut info: *mut wmi_mlo_bcast_t2lm_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mlo_bcast_t2lm_info);
    let mut i: i32 = 0 as i32;
    param_tlvs = ((buf) as *mut WMI_MGMT_RX_EVENTID_param_tlvs);
    if (!(!(param_tlvs).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  MGMT RX param_tlvs is NULL\0".as_ptr()) as *const u8), ((b"extract_mlo_vdev_bcast_tid_to_link_map_event_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(param_tlvs)).num_mlo_bcast_t2lm_info) > ((((16 as i32)) as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num_mlo_bcast_t2lm_info is greater than %d\0".as_ptr()) as *const u8), ((b"extract_mlo_vdev_bcast_tid_to_link_map_event_tlv\0".as_ptr()) as *const u8), (16 as i32));
        return (((4 as i32)) as u32);
    }
    info = (*(param_tlvs)).mlo_bcast_t2lm_info;
    if (!(!(info).is_null())) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"mlo_bcast_t2lm_info is not applicable\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    (*(bcast_info)).num_vdevs = (((*(param_tlvs)).num_mlo_bcast_t2lm_info) as u8);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"num_vdevs:%d\0".as_ptr()) as *const u8), (((*(bcast_info)).num_vdevs) as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(param_tlvs)).num_mlo_bcast_t2lm_info))) { break '__kf_loop_1; }
            (*((((&raw mut (*(bcast_info)).vdev_id)) as *mut u8)).wrapping_offset((i) as isize)) = (((((*(info)).vdev_id_expec_dur) & ((255 as u32)))) as u8);
            (*((((&raw mut (*(bcast_info)).expected_duration)) as *mut u32)).wrapping_offset((i) as isize)) = (((((*(info)).vdev_id_expec_dur) >> (((8 as i32)) as u32))) & ((16777215 as u32)));
            __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev_id:%d expected_duration:%d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(bcast_info)).vdev_id)) as *mut u8)).wrapping_offset((i) as isize))) as i32), (*((((&raw mut (*(bcast_info)).expected_duration)) as *mut u32)).wrapping_offset((i) as isize)));
        }
    }
    return (0 as u32);
}

// source line 2557
unsafe extern "C" fn wmi_11be_attach_mlo_setup_tlv(mut wmi_handle: *mut wmi_unified) {
}

// source line 2573
unsafe extern "C" fn extract_mgmt_rx_ml_cu_params_tlv(mut wmi_handle: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut cu_params: *mut mlo_mgmt_ml_info) -> u32 {
    let mut param_tlvs: *mut WMI_MLO_LINK_INFO_SYNC_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_MLO_LINK_INFO_SYNC_EVENTID_param_tlvs);
    let mut cu_params_tlv: *mut wmi_mgmt_ml_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mgmt_ml_info);
    let mut num_bpcc_bufp: u32 = 0 as u32;
    param_tlvs = ((evt_buf) as *mut WMI_MLO_LINK_INFO_SYNC_EVENTID_param_tlvs);
    if (!(!(param_tlvs).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  MGMT RX param_tlvs is NULL\0".as_ptr()) as *const u8), ((b"extract_mgmt_rx_ml_cu_params_tlv\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(cu_params).is_null())) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"MGMT Rx CU params is NULL\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    cu_params_tlv = (*(param_tlvs)).ml_info;
    if (!(!(cu_params_tlv).is_null())) {
        __qdf_trace_noop((((49 as i32)) as u32), ((b"mgmt_ml_info TLV is not sent by FW\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*((((&raw mut (*(cu_params)).cu_vdev_map)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (((((*(cu_params_tlv)).cu_vdev_map_1) & ((((65535 as i32)) as u32)))) as u16);
    (*((((&raw mut (*(cu_params)).cu_vdev_map)) as *mut u16)).wrapping_offset(((1 as i32)) as isize)) = (((((((*(cu_params_tlv)).cu_vdev_map_1) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32)))) as u16);
    (*((((&raw mut (*(cu_params)).cu_vdev_map)) as *mut u16)).wrapping_offset(((2 as i32)) as isize)) = (((((*(cu_params_tlv)).cu_vdev_map_2) & ((((65535 as i32)) as u32)))) as u16);
    (*((((&raw mut (*(cu_params)).cu_vdev_map)) as *mut u16)).wrapping_offset(((3 as i32)) as isize)) = (((((((*(cu_params_tlv)).cu_vdev_map_2) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32)))) as u16);
    (*((((&raw mut (*(cu_params)).cu_vdev_map)) as *mut u16)).wrapping_offset(((4 as i32)) as isize)) = (((((*(cu_params_tlv)).cu_vdev_map_3) & ((((65535 as i32)) as u32)))) as u16);
    (*((((&raw mut (*(cu_params)).cu_vdev_map)) as *mut u16)).wrapping_offset(((5 as i32)) as isize)) = (((((((*(cu_params_tlv)).cu_vdev_map_3) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32)))) as u16);
    num_bpcc_bufp = (*(param_tlvs)).num_bpcc_bufp;
    if (((((*(param_tlvs)).num_bpcc_bufp) as u64)) > ((96u64))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid num_bpcc_bufp:%u\0".as_ptr()) as *const u8), ((b"extract_mgmt_rx_ml_cu_params_tlv\0".as_ptr()) as *const u8), num_bpcc_bufp);
        return (((4 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut (*(cu_params)).vdev_bpcc)) as *mut u8)) as *mut core::ffi::c_void), (((*(param_tlvs)).bpcc_bufp) as *const core::ffi::c_void), num_bpcc_bufp);
    qdf_trace_hex_dump((((49 as i32)) as u32), (((8 as i32)) as u32), (((*(param_tlvs)).bpcc_bufp) as *mut core::ffi::c_void), ((num_bpcc_bufp) as i32));
    return (0 as u32);
}

// source line 2861
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_11be_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    wmi_11be_attach_mlo_setup_tlv(wmi_handle);
    (*(ops)).extract_mlo_link_set_active_resp = Some(extract_mlo_link_set_active_resp_tlv);
    (*(ops)).send_mlo_link_set_active_cmd = Some(send_mlo_link_set_active_cmd_tlv);
    (*(ops)).send_mlo_peer_tid_to_link_map = Some(send_mlo_peer_tid_to_link_map_cmd_tlv);
    (*(ops)).send_mlo_vdev_tid_to_link_map = Some(send_mlo_vdev_tid_to_link_map_cmd_tlv);
    (*(ops)).send_mlo_link_state_request = Some(send_link_state_request_cmd_tlv);
    (*(ops)).send_link_set_bss_params_cmd = Some(send_link_set_bss_params_cmd_tlv);
    (*(ops)).extract_mlo_vdev_tid_to_link_map_event = Some(extract_mlo_vdev_tid_to_link_map_event_tlv);
    (*(ops)).extract_mlo_vdev_bcast_tid_to_link_map_event = Some(extract_mlo_vdev_bcast_tid_to_link_map_event_tlv);
    (*(ops)).extract_mlo_link_state_event = Some(extract_mlo_link_state_event_tlv);
    (*(ops)).extract_mgmt_rx_ml_cu_params = Some(extract_mgmt_rx_ml_cu_params_tlv);
    (*(ops)).send_mlo_link_removal_cmd = Some(send_mlo_link_removal_cmd_tlv);
    (*(ops)).extract_mlo_link_removal_evt_fixed_param = Some(extract_mlo_link_removal_evt_fixed_param_tlv);
    (*(ops)).extract_mlo_3_link_tlt_selection_fixed_param = Some(extract_mlo_3_link_tlt_selection_fixed_param_tlv);
    (*(ops)).extract_mlo_link_removal_tbtt_update = Some(extract_mlo_link_removal_tbtt_update_tlv);
    (*(ops)).extract_mgmt_rx_mlo_link_removal_info = Some(extract_mgmt_rx_mlo_link_removal_info_tlv);
    (*(ops)).extract_mlo_link_disable_request_evt_param = Some(extract_mlo_link_disable_request_evt_param_tlv);
    (*(ops)).send_mlo_vdev_pause = Some(send_mlo_vdev_pause_cmd_tlv);
    (*(ops)).extract_mlo_link_switch_request_event = Some(extract_mlo_link_switch_request_event_tlv);
    (*(ops)).send_mlo_link_switch_req_cnf_cmd = Some(send_link_switch_request_cnf_cmd_tlv);
    (*(ops)).extract_mlo_link_state_switch_evt = Some(extract_mlo_link_state_switch_event_tlv);
}

