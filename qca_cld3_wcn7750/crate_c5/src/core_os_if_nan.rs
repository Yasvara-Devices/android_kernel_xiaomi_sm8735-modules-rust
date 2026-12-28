// ===========================================================================
// LAYER 1: Module Core Logic — os_if_nan
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/nan/src/os_if_nan.c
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
    pub static nan_attr_policy: [nla_policy; 5] = unsafe { { let mut __init: [nla_policy; 5] = core::mem::zeroed();
__init[1].r#type = (((11 as i32)) as u8);
__init[1].len = (((2048 as i32)) as u16);
__init[2].r#type = (((3 as i32)) as u8);
__init[2].len = (((4u64)) as u16);
__init[3].r#type = (((3 as i32)) as u8);
__init[3].len = (((4u64)) as u16);
__init[4].r#type = (((3 as i32)) as u8);
__init[4].len = (((4u64)) as u16);
__init } };
    #[unsafe(no_mangle)]
    pub static vendor_attr_policy: [nla_policy; 34] = unsafe { { let mut __init: [nla_policy; 34] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[1].len = (((4u64)) as u16);
__init[2].r#type = (((2 as i32)) as u8);
__init[2].len = (((2u64)) as u16);
__init[6].r#type = (((10 as i32)) as u8);
__init[6].len = (((15 as i32)) as u16);
__init[3].r#type = (((3 as i32)) as u8);
__init[3].len = (((4u64)) as u16);
__init[4].r#type = (((3 as i32)) as u8);
__init[4].len = (((4u64)) as u16);
__init[5].r#type = (((11 as i32)) as u8);
__init[5].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[5], (((6 as i32)) as i16));
nla_policy::__fld_set_max(&raw mut __init[5], (((6 as i32)) as i16));
__init[7].r#type = (((2 as i32)) as u8);
__init[7].len = (((2u64)) as u16);
__init[8].r#type = (((3 as i32)) as u8);
__init[8].len = (((4u64)) as u16);
__init[9].r#type = (((11 as i32)) as u8);
__init[9].len = (((255 as i32)) as u16);
__init[10].r#type = (((3 as i32)) as u8);
__init[10].len = (((4u64)) as u16);
__init[12].r#type = (((3 as i32)) as u8);
__init[12].len = (((4u64)) as u16);
__init[13].r#type = (((11 as i32)) as u8);
__init[13].len = (((6 as i32)) as u16);
__init[11].r#type = (((11 as i32)) as u8);
__init[11].len = (((255 as i32)) as u16);
__init[16].r#type = (((3 as i32)) as u8);
__init[16].len = (((4u64)) as u16);
__init[17].r#type = (((3 as i32)) as u8);
__init[17].len = (((4u64)) as u16);
__init[18].r#type = (((11 as i32)) as u8);
__init[18].len = (((32 as i32)) as u16);
__init[19].r#type = (((11 as i32)) as u8);
__init[19].len = (((256 as i32)) as u16);
__init[14].r#type = (((3 as i32)) as u8);
__init[14].len = (((4u64)) as u16);
__init[15].r#type = (((3 as i32)) as u8);
__init[15].len = (((4u64)) as u16);
__init[20].r#type = (((11 as i32)) as u8);
__init[20].len = (((63 as i32)) as u16);
__init[21].r#type = (((11 as i32)) as u8);
__init[21].len = (((255 as i32)) as u16);
__init[26].r#type = (((11 as i32)) as u8);
__init[26].len = (((80 as u64)) as u16);
__init[23].r#type = (((3 as i32)) as u8);
__init[23].len = (((4u64)) as u16);
__init[27].r#type = (((11 as i32)) as u8);
__init[27].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[27], (((16 as i32)) as i16));
nla_policy::__fld_set_max(&raw mut __init[27], (((16 as i32)) as i16));
__init[28].r#type = (((2 as i32)) as u8);
__init[28].len = (((2u64)) as u16);
__init[29].r#type = (((1 as i32)) as u8);
__init[29].len = (((1u64)) as u16);
__init[31].r#type = (((1 as i32)) as u8);
__init[31].len = (((6 as i32)) as u16);
__init[32].r#type = (((1 as i32)) as u8);
__init[32].len = (((1u64)) as u16);
__init[33].r#type = (((6 as i32)) as u8);
__init } };
}
pub use __globals::nan_attr_policy;
pub use __globals::vendor_attr_policy;

// source line 190
unsafe extern "C" fn os_if_get_ndi_vdev_by_ifname_cb(mut psoc: *mut wlan_objmgr_psoc, mut obj: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((obj) as *mut wlan_objmgr_vdev);
    let mut filter: *mut ndi_find_vdev_filter = ((arg) as *mut ndi_find_vdev_filter);
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    if !((*(filter)).found_vdev).is_null() {
        return;
    }
    wlan_vdev_obj_lock(vdev);
    osif_priv = wlan_vdev_get_ospriv(vdev);
    if (!(!(osif_priv).is_null())) {
        wlan_vdev_obj_unlock(vdev);
        return;
    }
    if (!(!((*(osif_priv)).wdev).is_null())) {
        wlan_vdev_obj_unlock(vdev);
        return;
    }
    if (!((qdf_str_cmp((((((&raw mut (*((*((*(osif_priv)).wdev)).netdev)).name)) as *mut u8)) as *const u8), (*(filter)).ifname)) != 0)) {
        (*(filter)).found_vdev = vdev;
    }
    wlan_vdev_obj_unlock(vdev);
}

// source line 231
unsafe extern "C" fn os_if_get_ndi_vdev_by_ifname(mut psoc: *mut wlan_objmgr_psoc, mut ifname: *const u8) -> *mut wlan_objmgr_vdev {
    let mut status: u32 = 0 as u32;
    let mut filter: ndi_find_vdev_filter = { let mut __init: ndi_find_vdev_filter = core::mem::zeroed();
__init.ifname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init };
    (filter).ifname = ifname;
    wlan_objmgr_iterate_obj_list(psoc, (((2 as i32)) as u32), Some(os_if_get_ndi_vdev_by_ifname_cb), (((((&raw mut (filter))) as *mut ndi_find_vdev_filter)) as *mut core::ffi::c_void), (0 as u8), (((20 as i32)) as u32));
    if (!(!((filter).found_vdev).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    status = wlan_objmgr_vdev_try_get_ref((filter).found_vdev, (((20 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    return (filter).found_vdev;
}

// source line 259
unsafe extern "C" fn os_if_ndi_get_if_name(mut vdev: *mut wlan_objmgr_vdev) -> *const u8 {
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    wlan_vdev_obj_lock(vdev);
    osif_priv = wlan_vdev_get_ospriv(vdev);
    if (!(!(osif_priv).is_null())) {
        wlan_vdev_obj_unlock(vdev);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    }
    if (!(!((*(osif_priv)).wdev).is_null())) {
        wlan_vdev_obj_unlock(vdev);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    }
    wlan_vdev_obj_unlock(vdev);
    return (((((&raw mut (*((*((*(osif_priv)).wdev)).netdev)).name)) as *mut u8)) as *const u8);
}

// source line 283
unsafe extern "C" fn os_if_nan_ndi_open(mut psoc: *mut wlan_objmgr_psoc, mut iface_name: *const u8) -> i32 {
    return (0 as i32);
}

// source line 310
unsafe extern "C" fn __os_if_nan_process_ndi_create(mut psoc: *mut wlan_objmgr_psoc, mut iface_name: *const u8, mut tb: *mut *mut nlattr) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut transaction_id: u16 = 0 as u16;
    let mut nan_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut cb_obj: nan_callbacks = core::mem::zeroed::<nan_callbacks>();
    __qdf_trace_noop((((72 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    nan_vdev = os_if_get_ndi_vdev_by_ifname(psoc, iface_name);
    if !(nan_vdev).is_null() {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN data interface %s is already present\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndi_create\0".as_ptr()) as *const u8), iface_name);
        wlan_objmgr_vdev_release_ref(nan_vdev, (((20 as i32)) as u32));
        return ((17 as i32)).wrapping_neg();
    }
    if (!(!((*(tb).wrapping_offset(((2 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: transaction id is unavailable\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndi_create\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    transaction_id = nla_get_u16((((*(tb).wrapping_offset(((2 as i32)) as isize))) as *const nlattr));
    status = ucfg_nan_get_callbacks(psoc, (((&raw mut (cb_obj))) as *mut nan_callbacks));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't get callback object\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndi_create\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((((cb_obj).ndi_set_mode).unwrap_unchecked())(iface_name)) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NDI set mode fails\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndi_create\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ret = os_if_nan_ndi_open(psoc, iface_name);
    if (ret) != 0 {
        return ret;
    }
    return (((cb_obj).ndi_start).unwrap_unchecked())(iface_name, transaction_id);
}

// source line 356
unsafe extern "C" fn osif_nla_str(mut tb: *mut *mut nlattr, mut attr_id: u64, mut out_str: *mut *const u8) -> i32 {
    if (((!(!(tb).is_null()))) || ((!(!((*(tb).wrapping_offset((attr_id) as isize))).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(out_str)) = ((nla_data((((*(tb).wrapping_offset((attr_id) as isize))) as *const nlattr))) as *const u8);
    return (0 as i32);
}

// source line 366
unsafe extern "C" fn osif_net_dev_from_vdev(mut vdev: *mut wlan_objmgr_vdev, mut out_net_dev: *mut *mut net_device) -> i32 {
    let mut r#priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    if (!(!(vdev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = wlan_vdev_get_ospriv(vdev);
    if (((((!(!(r#priv).is_null()))) || ((!(!((*(r#priv)).wdev).is_null()))))) || ((!(!((*((*(r#priv)).wdev)).netdev).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(out_net_dev)) = (*((*(r#priv)).wdev)).netdev;
    return (0 as i32);
}

// source line 383
unsafe extern "C" fn osif_net_dev_from_ifname(mut psoc: *mut wlan_objmgr_psoc, mut iface_name: *const u8, mut out_net_dev: *mut *mut net_device) -> i32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut net_dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut errno: i32 = 0 as i32;
    vdev = os_if_get_ndi_vdev_by_ifname(psoc, iface_name);
    if (!(!(vdev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    errno = osif_net_dev_from_vdev(vdev, (((&raw mut (net_dev))) as *mut *mut net_device));
    wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
    if (errno) != 0 {
        return errno;
    }
    (*(out_net_dev)) = net_dev;
    return (0 as i32);
}

// source line 409
unsafe extern "C" fn os_if_nan_process_ndi_create(mut psoc: *mut wlan_objmgr_psoc, mut tb: *mut *mut nlattr, mut wdev: *mut wireless_dev) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut ifname: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut errno: i32 = 0 as i32;
    '__lbl_err: {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        errno = osif_nla_str(tb, (((6 as i32)) as u64), (((&raw mut (ifname))) as *mut *const u8));
        if (errno) != 0 {
            break '__lbl_err;
        }
        errno = __osif_vdev_sync_trans_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"os_if_nan_process_ndi_create\0".as_ptr()) as *const u8));
        if (errno) != 0 {
            break '__lbl_err;
        }
        errno = __os_if_nan_process_ndi_create(psoc, ifname, tb);
        if (errno) != 0 {
            osif_vdev_sync_trans_stop(vdev_sync);
            break '__lbl_err;
        }
        osif_vdev_sync_trans_stop(vdev_sync);
        return (0 as i32);
    } // label: err
    return errno;
    0 as i32
}

// source line 503
unsafe extern "C" fn __os_if_nan_process_ndi_delete(mut psoc: *mut wlan_objmgr_psoc, mut iface_name: *const u8, mut tb: *mut *mut nlattr) -> i32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut num_peers: u32 = 0 as u32;
    let mut transaction_id: u16 = 0 as u16;
    let mut cb_obj: nan_callbacks = core::mem::zeroed::<nan_callbacks>();
    let mut nan_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!((*(tb).wrapping_offset(((2 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Transaction id is unavailable\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndi_delete\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    nan_vdev = os_if_get_ndi_vdev_by_ifname(psoc, iface_name);
    if (!(!(nan_vdev).is_null())) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Nan datapath interface is not present\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    transaction_id = nla_get_u16((((*(tb).wrapping_offset(((2 as i32)) as isize))) as *const nlattr));
    vdev_id = wlan_vdev_get_id(nan_vdev);
    num_peers = ucfg_nan_get_active_peers(nan_vdev);
    wlan_objmgr_vdev_release_ref(nan_vdev, (((20 as i32)) as u32));
    if (num_peers) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NDP peers active: %d, active NDPs may not be terminated\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndi_delete\0".as_ptr()) as *const u8), num_peers);
    }
    status = ucfg_nan_get_callbacks(psoc, (((&raw mut (cb_obj))) as *mut nan_callbacks));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't get ballback object\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndi_delete\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (((cb_obj).ndi_delete).unwrap_unchecked())(vdev_id, iface_name, transaction_id);
}

// source line 551
unsafe extern "C" fn os_if_nan_process_ndi_delete(mut psoc: *mut wlan_objmgr_psoc, mut tb: *mut *mut nlattr) -> i32 {
    let mut net_dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut ifname: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut errno: i32 = 0 as i32;
    '__lbl_reregister: {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        errno = osif_nla_str(tb, (((6 as i32)) as u64), (((&raw mut (ifname))) as *mut *const u8));
        if (errno) != 0 {
            return errno;
        }
        errno = osif_net_dev_from_ifname(psoc, ifname, (((&raw mut (net_dev))) as *mut *mut net_device));
        if (errno) != 0 {
            return errno;
        }
        errno = __osif_vdev_sync_trans_start_wait(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"os_if_nan_process_ndi_delete\0".as_ptr()) as *const u8));
        if (errno) != 0 {
            return errno;
        }
        errno = __os_if_nan_process_ndi_delete(psoc, ifname, tb);
        if (errno) != 0 {
            break '__lbl_reregister;
        }
        osif_vdev_sync_trans_stop(vdev_sync);
        return (0 as i32);
    } // label: reregister
    osif_vdev_sync_trans_stop(vdev_sync);
    return errno;
    0 as i32
}

// source line 641
unsafe extern "C" fn os_if_nan_parse_security_params(mut tb: *mut *mut nlattr, mut ncs_sk_type: *mut u32, mut pmk: *mut nan_datapath_pmk, mut passphrase: *mut ndp_passphrase, mut service_name: *mut ndp_service_name, mut ndp_add_param: *mut ndp_additional_params) -> i32 {
    let mut attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    if (((((((!(!(ncs_sk_type).is_null()))) || ((!(!(pmk).is_null()))))) || ((!(!(passphrase).is_null()))))) || ((!(!(service_name).is_null())))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: out buffers for one or more parameters is null\0".as_ptr()) as *const u8), ((b"os_if_nan_parse_security_params\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if !((*(tb).wrapping_offset(((17 as i32)) as isize))).is_null() {
        (*(ncs_sk_type)) = nla_get_u32((((*(tb).wrapping_offset(((17 as i32)) as isize))) as *const nlattr));
    }
    if !((*(tb).wrapping_offset(((18 as i32)) as isize))).is_null() {
        (*(pmk)).pmk_len = ((nla_len((((*(tb).wrapping_offset(((18 as i32)) as isize))) as *const nlattr))) as u32);
        qdf_mem_copy((((((&raw mut (*(pmk)).pmk)) as *mut u8)) as *mut core::ffi::c_void), ((nla_data((((*(tb).wrapping_offset(((18 as i32)) as isize))) as *const nlattr))) as *const core::ffi::c_void), (*(pmk)).pmk_len);
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmk len: %d\0".as_ptr()) as *const u8), ((b"os_if_nan_parse_security_params\0".as_ptr()) as *const u8), (*(pmk)).pmk_len);
        qdf_trace_hex_dump((((51 as i32)) as u32), (((2 as i32)) as u32), (((((&raw mut (*(pmk)).pmk)) as *mut u8)) as *mut core::ffi::c_void), (((*(pmk)).pmk_len) as i32));
    }
    if !((*(tb).wrapping_offset(((20 as i32)) as isize))).is_null() {
        (*(passphrase)).passphrase_len = ((nla_len((((*(tb).wrapping_offset(((20 as i32)) as isize))) as *const nlattr))) as u32);
        qdf_mem_copy((((((&raw mut (*(passphrase)).passphrase)) as *mut u8)) as *mut core::ffi::c_void), ((nla_data((((*(tb).wrapping_offset(((20 as i32)) as isize))) as *const nlattr))) as *const core::ffi::c_void), (*(passphrase)).passphrase_len);
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: passphrase len: %d\0".as_ptr()) as *const u8), ((b"os_if_nan_parse_security_params\0".as_ptr()) as *const u8), (*(passphrase)).passphrase_len);
        qdf_trace_hex_dump((((51 as i32)) as u32), (((2 as i32)) as u32), (((((&raw mut (*(passphrase)).passphrase)) as *mut u8)) as *mut core::ffi::c_void), (((*(passphrase)).passphrase_len) as i32));
    }
    if !((*(tb).wrapping_offset(((21 as i32)) as isize))).is_null() {
        (*(service_name)).service_name_len = ((nla_len((((*(tb).wrapping_offset(((21 as i32)) as isize))) as *const nlattr))) as u32);
        qdf_mem_copy((((((&raw mut (*(service_name)).service_name)) as *mut u8)) as *mut core::ffi::c_void), ((nla_data((((*(tb).wrapping_offset(((21 as i32)) as isize))) as *const nlattr))) as *const core::ffi::c_void), (*(service_name)).service_name_len);
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: service_name len: %d\0".as_ptr()) as *const u8), ((b"os_if_nan_parse_security_params\0".as_ptr()) as *const u8), (*(service_name)).service_name_len);
        qdf_trace_hex_dump((((51 as i32)) as u32), (((2 as i32)) as u32), (((((&raw mut (*(service_name)).service_name)) as *mut u8)) as *mut core::ffi::c_void), (((*(service_name)).service_name_len) as i32));
    }
    attr = (*(tb).wrapping_offset(((32 as i32)) as isize));
    if !(attr).is_null() {
        (*(ndp_add_param)).csid_cap = ((nla_get_u8(((attr) as *const nlattr))) as u32);
    }
    (*(ndp_add_param)).gtk = ((nla_get_flag((((*(tb).wrapping_offset(((33 as i32)) as isize))) as *const nlattr))) as u32);
    return (0 as i32);
}

// source line 727
unsafe extern "C" fn __os_if_nan_process_ndp_initiator_req(mut psoc: *mut wlan_objmgr_psoc, mut iface_name: *const u8, mut tb: *mut *mut nlattr) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut state: i32 = 0 as i32;
    let mut nan_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut req: nan_datapath_initiator_req = core::mem::zeroed::<nan_datapath_initiator_req>();
    '__lbl_initiator_req_failed: {
        ret = (0 as i32);
        req = { let mut __init: nan_datapath_initiator_req = core::mem::zeroed();
__init.vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
        nan_vdev = os_if_get_ndi_vdev_by_ifname(psoc, iface_name);
        if (!(!(nan_vdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN data interface %s not available\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndp_initiator_req\0".as_ptr()) as *const u8), iface_name);
            return ((22 as i32)).wrapping_neg();
        }
        if ((((*(nan_vdev)).vdev_mlme).vdev_opmode) != ((((11 as i32)) as u32))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Interface found is not NDI\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndp_initiator_req\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_initiator_req_failed;
        }
        state = ucfg_nan_get_ndi_state(nan_vdev);
        if ((((((state) == ((3 as i32)))) || (((state) == ((2 as i32)))))) || (((state) == ((0 as i32))))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Data request not allowed in NDI current state: %d\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndp_initiator_req\0".as_ptr()) as *const u8), state);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_initiator_req_failed;
        }
        if (!(ucfg_nan_is_sta_ndp_concurrency_allowed(psoc, nan_vdev))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NDP creation not allowed\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndp_initiator_req\0".as_ptr()) as *const u8));
            ret = ((95 as i32)).wrapping_neg();
            break '__lbl_initiator_req_failed;
        }
        if (!(!((*(tb).wrapping_offset(((2 as i32)) as isize))).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Transaction ID is unavailable\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndp_initiator_req\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_initiator_req_failed;
        }
        (req).transaction_id = ((nla_get_u16((((*(tb).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as u32);
        if !((*(tb).wrapping_offset(((4 as i32)) as isize))).is_null() {
            (req).channel = nla_get_u32((((*(tb).wrapping_offset(((4 as i32)) as isize))) as *const nlattr));
            if !((*(tb).wrapping_offset(((16 as i32)) as isize))).is_null() {
                (req).channel_cfg = nla_get_u32((((*(tb).wrapping_offset(((16 as i32)) as isize))) as *const nlattr));
            } else {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Channel config is unavailable\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndp_initiator_req\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_initiator_req_failed;
            }
        }
        if (!(!((*(tb).wrapping_offset(((3 as i32)) as isize))).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NDP service instance ID is unavailable\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndp_initiator_req\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_initiator_req_failed;
        }
        (req).service_instance_id = nla_get_u32((((*(tb).wrapping_offset(((3 as i32)) as isize))) as *const nlattr));
        qdf_mem_copy((((((&raw mut ((req).self_ndi_mac_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_macaddr(nan_vdev)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        if (!(!((*(tb).wrapping_offset(((5 as i32)) as isize))).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NDI peer discovery mac addr is unavailable\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndp_initiator_req\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_initiator_req_failed;
        }
        qdf_mem_copy((((((&raw mut ((req).peer_discovery_mac_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((nla_data((((*(tb).wrapping_offset(((5 as i32)) as isize))) as *const nlattr))) as *const core::ffi::c_void), (((6 as i32)) as u32));
        if !((*(tb).wrapping_offset(((9 as i32)) as isize))).is_null() {
            ((req).ndp_info).ndp_app_info_len = ((nla_len((((*(tb).wrapping_offset(((9 as i32)) as isize))) as *const nlattr))) as u32);
            qdf_mem_copy((((((&raw mut ((req).ndp_info).ndp_app_info)) as *mut u8)) as *mut core::ffi::c_void), ((nla_data((((*(tb).wrapping_offset(((9 as i32)) as isize))) as *const nlattr))) as *const core::ffi::c_void), ((req).ndp_info).ndp_app_info_len);
        }
        if !((*(tb).wrapping_offset(((8 as i32)) as isize))).is_null() {
            ((req).ndp_config).ndp_cfg_len = (((4 as i32)) as u32);
            (*((((((&raw mut ((req).ndp_config).ndp_cfg)) as *mut u8)) as *mut u32))) = nla_get_u32((((*(tb).wrapping_offset(((8 as i32)) as isize))) as *const nlattr));
        }
        if !((*(tb).wrapping_offset(((27 as i32)) as isize))).is_null() {
            (req).is_ipv6_addr_present = ((1 as i32)) != 0;
            qdf_mem_copy((((((&raw mut (req).ipv6_addr)) as *mut u8)) as *mut core::ffi::c_void), ((nla_data((((*(tb).wrapping_offset(((27 as i32)) as isize))) as *const nlattr))) as *const core::ffi::c_void), (((16 as i32)) as u32));
        }
        if (os_if_nan_parse_security_params(tb, (((&raw mut (req).ncs_sk_type)) as *mut u32), (((&raw mut (req).pmk)) as *mut nan_datapath_pmk), (((&raw mut (req).passphrase)) as *mut ndp_passphrase), (((&raw mut (req).service_name)) as *mut ndp_service_name), (((&raw mut (req).ndp_add_params)) as *mut ndp_additional_params))) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: inconsistent security params in request.\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndp_initiator_req\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_initiator_req_failed;
        }
        (req).vdev = nan_vdev;
        os_if_cstats_log_ndp_initiator_req_evt((((&raw mut (req))) as *mut nan_datapath_initiator_req));
        status = ucfg_nan_req_processor(nan_vdev, (((((&raw mut (req))) as *mut nan_datapath_initiator_req)) as *mut core::ffi::c_void), (((4 as i32)) as u32));
        ret = qdf_status_to_os_return(status);
    } // label: initiator_req_failed
    if (ret) != 0 {
        wlan_objmgr_vdev_release_ref(nan_vdev, (((20 as i32)) as u32));
    }
    return ret;
    0 as i32
}

// source line 851
unsafe extern "C" fn os_if_nan_process_ndp_initiator_req(mut psoc: *mut wlan_objmgr_psoc, mut tb: *mut *mut nlattr) -> i32 {
    let mut net_dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut ifname: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut errno: i32 = osif_nla_str(tb, (((6 as i32)) as u64), (((&raw mut (ifname))) as *mut *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = osif_net_dev_from_ifname(psoc, ifname, (((&raw mut (net_dev))) as *mut *mut net_device));
    if (errno) != 0 {
        return errno;
    }
    errno = __osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"os_if_nan_process_ndp_initiator_req\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __os_if_nan_process_ndp_initiator_req(psoc, ifname, tb);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"os_if_nan_process_ndp_initiator_req\0".as_ptr()) as *const u8));
    return errno;
}

// source line 897
unsafe extern "C" fn __os_if_nan_process_ndp_responder_req(mut psoc: *mut wlan_objmgr_psoc, mut tb: *mut *mut nlattr) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut state: i32 = 0 as i32;
    let mut nan_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut req: nan_datapath_responder_req = core::mem::zeroed::<nan_datapath_responder_req>();
    let mut iface_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut errno: i32 = 0 as i32;
    '__lbl_responder_req_failed: {
        ret = (0 as i32);
        nan_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        req = { let mut __init: nan_datapath_responder_req = core::mem::zeroed();
__init.vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
        if (!(!((*(tb).wrapping_offset(((12 as i32)) as isize))).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ndp_rsp is unavailable\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndp_responder_req\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        (req).ndp_rsp = nla_get_u32((((*(tb).wrapping_offset(((12 as i32)) as isize))) as *const nlattr));
        if (((req).ndp_rsp) == ((0 as u32))) {
            errno = osif_nla_str(tb, (((6 as i32)) as u64), (((&raw mut (iface_name))) as *mut *const u8));
            if (errno) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN data iface not provided\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndp_responder_req\0".as_ptr()) as *const u8));
                return errno;
            }
            nan_vdev = os_if_get_ndi_vdev_by_ifname(psoc, iface_name);
            if (!(!(nan_vdev).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN data iface %s not available\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndp_responder_req\0".as_ptr()) as *const u8), iface_name);
                return ((19 as i32)).wrapping_neg();
            }
            if ((((*(nan_vdev)).vdev_mlme).vdev_opmode) != ((((11 as i32)) as u32))) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Interface found is not NDI\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndp_responder_req\0".as_ptr()) as *const u8));
                ret = ((19 as i32)).wrapping_neg();
                break '__lbl_responder_req_failed;
            }
            if (!(ucfg_nan_is_sta_ndp_concurrency_allowed(psoc, nan_vdev))) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NDP creation not allowed\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndp_responder_req\0".as_ptr()) as *const u8));
                ret = ((95 as i32)).wrapping_neg();
                break '__lbl_responder_req_failed;
            }
        } else {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"ndp rsp rejected, using first NDI\0".as_ptr()) as *const u8));
            nan_vdev = wlan_objmgr_get_vdev_by_opmode_from_psoc(psoc, (((11 as i32)) as u32), (((20 as i32)) as u32));
            if (!(!(nan_vdev).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN data iface is not available\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndp_responder_req\0".as_ptr()) as *const u8));
                return ((19 as i32)).wrapping_neg();
            }
        }
        state = ucfg_nan_get_ndi_state(nan_vdev);
        if ((((((state) == ((3 as i32)))) || (((state) == ((2 as i32)))))) || (((state) == ((0 as i32))))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Data request not allowed in current NDI state:%d\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndp_responder_req\0".as_ptr()) as *const u8), state);
            ret = ((11 as i32)).wrapping_neg();
            break '__lbl_responder_req_failed;
        }
        if (!(!((*(tb).wrapping_offset(((2 as i32)) as isize))).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Transaction ID is unavailable\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndp_responder_req\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_responder_req_failed;
        }
        (req).transaction_id = ((nla_get_u16((((*(tb).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as u32);
        if (!(!((*(tb).wrapping_offset(((10 as i32)) as isize))).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Instance ID is unavailable\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndp_responder_req\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_responder_req_failed;
        }
        (req).ndp_instance_id = nla_get_u32((((*(tb).wrapping_offset(((10 as i32)) as isize))) as *const nlattr));
        if !((*(tb).wrapping_offset(((9 as i32)) as isize))).is_null() {
            ((req).ndp_info).ndp_app_info_len = ((nla_len((((*(tb).wrapping_offset(((9 as i32)) as isize))) as *const nlattr))) as u32);
            qdf_mem_copy((((((&raw mut ((req).ndp_info).ndp_app_info)) as *mut u8)) as *mut core::ffi::c_void), ((nla_data((((*(tb).wrapping_offset(((9 as i32)) as isize))) as *const nlattr))) as *const core::ffi::c_void), ((req).ndp_info).ndp_app_info_len);
        } else {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"NDP app info is unavailable\0".as_ptr()) as *const u8));
        }
        if !((*(tb).wrapping_offset(((8 as i32)) as isize))).is_null() {
            ((req).ndp_config).ndp_cfg_len = (((4 as i32)) as u32);
            (*((((((&raw mut ((req).ndp_config).ndp_cfg)) as *mut u8)) as *mut u32))) = nla_get_u32((((*(tb).wrapping_offset(((8 as i32)) as isize))) as *const nlattr));
        } else {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"NDP config data is unavailable\0".as_ptr()) as *const u8));
        }
        if !((*(tb).wrapping_offset(((27 as i32)) as isize))).is_null() {
            (req).is_ipv6_addr_present = ((1 as i32)) != 0;
            qdf_mem_copy((((((&raw mut (req).ipv6_addr)) as *mut u8)) as *mut core::ffi::c_void), ((nla_data((((*(tb).wrapping_offset(((27 as i32)) as isize))) as *const nlattr))) as *const core::ffi::c_void), (((16 as i32)) as u32));
        }
        if !((*(tb).wrapping_offset(((28 as i32)) as isize))).is_null() {
            (req).is_port_present = ((1 as i32)) != 0;
            (req).port = nla_get_u16((((*(tb).wrapping_offset(((28 as i32)) as isize))) as *const nlattr));
        }
        if !((*(tb).wrapping_offset(((29 as i32)) as isize))).is_null() {
            (req).is_protocol_present = ((1 as i32)) != 0;
            (req).protocol = nla_get_u8((((*(tb).wrapping_offset(((29 as i32)) as isize))) as *const nlattr));
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"ipv6 addr present: %d, addr: %pI6\0".as_ptr()) as *const u8), (((req).is_ipv6_addr_present) as i32), (((&raw mut (req).ipv6_addr)) as *mut u8));
        __qdf_trace_noop((((72 as i32)) as u32), ((b"port %d,  present: %d protocol %d,  present: %d\0".as_ptr()) as *const u8), (((req).port) as i32), (((req).is_port_present) as i32), (((req).protocol) as i32), (((req).is_protocol_present) as i32));
        if (os_if_nan_parse_security_params(tb, (((&raw mut (req).ncs_sk_type)) as *mut u32), (((&raw mut (req).pmk)) as *mut nan_datapath_pmk), (((&raw mut (req).passphrase)) as *mut ndp_passphrase), (((&raw mut (req).service_name)) as *mut ndp_service_name), (((&raw mut (req).ndp_add_params)) as *mut ndp_additional_params))) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: inconsistent security params in request.\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndp_responder_req\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_responder_req_failed;
        }
        os_if_cstats_log_ndp_responder_req_evt(nan_vdev, (((&raw mut (req))) as *mut nan_datapath_responder_req));
        __qdf_trace_noop((((72 as i32)) as u32), ((b"vdev_id: %d, transaction_id: %d, ndp_rsp %d, ndp_instance_id: %d, ndp_app_info_len: %d, csid: %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(nan_vdev)) as i32), (req).transaction_id, (req).ndp_rsp, (req).ndp_instance_id, ((req).ndp_info).ndp_app_info_len, (req).ncs_sk_type);
        (req).vdev = nan_vdev;
        status = ucfg_nan_req_processor(nan_vdev, (((((&raw mut (req))) as *mut nan_datapath_responder_req)) as *mut core::ffi::c_void), (((6 as i32)) as u32));
        ret = qdf_status_to_os_return(status);
    } // label: responder_req_failed
    if (ret) != 0 {
        wlan_objmgr_vdev_release_ref(nan_vdev, (((20 as i32)) as u32));
    }
    return ret;
    0 as i32
}

// source line 1051
unsafe extern "C" fn os_if_nan_process_ndp_responder_req(mut psoc: *mut wlan_objmgr_psoc, mut tb: *mut *mut nlattr, mut wdev: *mut wireless_dev) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"os_if_nan_process_ndp_responder_req\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __os_if_nan_process_ndp_responder_req(psoc, tb);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"os_if_nan_process_ndp_responder_req\0".as_ptr()) as *const u8));
    return errno;
}

// source line 1079
unsafe extern "C" fn __os_if_nan_process_ndp_end_req(mut psoc: *mut wlan_objmgr_psoc, mut tb: *mut *mut nlattr) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut status: u32 = 0 as u32;
    let mut nan_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut req: nan_datapath_end_req = { let mut __init: nan_datapath_end_req = core::mem::zeroed();
__init.vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
    if (!(!((*(tb).wrapping_offset(((2 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Transaction ID is unavailable\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndp_end_req\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (req).transaction_id = ((nla_get_u16((((*(tb).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as u32);
    if (!(!((*(tb).wrapping_offset(((11 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NDP instance ID array is unavailable\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndp_end_req\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (req).num_ndp_instances = (({ let __a: u64 = ((nla_len((((*(tb).wrapping_offset(((11 as i32)) as isize))) as *const nlattr))) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    if (((0 as u32)) >= ((req).num_ndp_instances)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Num NDP instances is 0\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndp_end_req\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mem_copy((((((&raw mut (req).ndp_ids)) as *mut u32)) as *mut core::ffi::c_void), ((nla_data((((*(tb).wrapping_offset(((11 as i32)) as isize))) as *const nlattr))) as *const core::ffi::c_void), (((((((req).num_ndp_instances) as u64)).wrapping_mul((4u64)))) as u32));
    __qdf_trace_noop((((72 as i32)) as u32), ((b"sending ndp_end_req to SME, transaction_id: %d\0".as_ptr()) as *const u8), (req).transaction_id);
    nan_vdev = wlan_objmgr_get_vdev_by_opmode_from_psoc(psoc, (((11 as i32)) as u32), (((20 as i32)) as u32));
    if (!(!(nan_vdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN data interface is not available\0".as_ptr()) as *const u8), ((b"__os_if_nan_process_ndp_end_req\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (req).vdev = nan_vdev;
    os_if_cstats_log_ndp_end_req_evt(nan_vdev, (((&raw mut (req))) as *mut nan_datapath_end_req));
    status = ucfg_nan_req_processor(nan_vdev, (((((&raw mut (req))) as *mut nan_datapath_end_req)) as *mut core::ffi::c_void), (((8 as i32)) as u32));
    ret = qdf_status_to_os_return(status);
    if (ret) != 0 {
        wlan_objmgr_vdev_release_ref(nan_vdev, (((20 as i32)) as u32));
    }
    return ret;
}

// source line 1132
unsafe extern "C" fn os_if_nan_process_ndp_end_req(mut psoc: *mut wlan_objmgr_psoc, mut tb: *mut *mut nlattr) -> i32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut net_dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = 0 as i32;
    vdev = wlan_objmgr_get_vdev_by_opmode_from_psoc(psoc, (((11 as i32)) as u32), (((20 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    errno = osif_net_dev_from_vdev(vdev, (((&raw mut (net_dev))) as *mut *mut net_device));
    wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
    if (errno) != 0 {
        return errno;
    }
    errno = __osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"os_if_nan_process_ndp_end_req\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __os_if_nan_process_ndp_end_req(psoc, tb);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"os_if_nan_process_ndp_end_req\0".as_ptr()) as *const u8));
    return errno;
}

// source line 1163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_nan_process_ndp_cmd(mut psoc: *mut wlan_objmgr_psoc, mut data: *const core::ffi::c_void, mut data_len: i32, mut is_ndp_allowed: bool, mut wdev: *mut wireless_dev) -> i32 {
    let mut ndp_cmd_type: u32 = 0 as u32;
    let mut transaction_id: u16 = 0 as u16;
    let mut tb: [*mut nlattr; 34] = core::mem::zeroed::<[*mut nlattr; 34]>();
    let mut iface_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (33 as i32), ((data) as *const nlattr), data_len, (((&raw const (vendor_attr_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid NDP vendor command attributes\0".as_ptr()) as *const u8), ((b"os_if_nan_process_ndp_cmd\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN datapath cmd type failed\0".as_ptr()) as *const u8), ((b"os_if_nan_process_ndp_cmd\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ndp_cmd_type = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr transaction id failed\0".as_ptr()) as *const u8), ((b"os_if_nan_process_ndp_cmd\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    transaction_id = nla_get_u16((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr));
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((6 as i32)) as isize))).is_null() {
        iface_name = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((6 as i32)) as isize))) as *const nlattr))) as *mut u8);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Transaction Id: %u NDPCmd: %u iface_name: %s\0".as_ptr()) as *const u8), ((transaction_id) as i32), ndp_cmd_type, iface_name);
    } else {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Transaction Id: %u NDPCmd: %u iface_name: unspecified\0".as_ptr()) as *const u8), ((transaction_id) as i32), ndp_cmd_type);
    }
    match ((ndp_cmd_type) as i128) {
        1 => '__kf_sw_1: {
            if (((((ucfg_is_nan_conc_control_supported(psoc)) as i32)) != 0) && ((!(ucfg_is_nan_disc_active(psoc))))) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NDI creation is not allowed when NAN discovery is not running\0".as_ptr()) as *const u8), ((b"os_if_nan_process_ndp_cmd\0".as_ptr()) as *const u8));
                return ((95 as i32)).wrapping_neg();
            }
            return os_if_nan_process_ndi_create(psoc, (((&raw mut (tb))) as *mut *mut nlattr), wdev);
        },
        2 => '__kf_sw_1: {
            return os_if_nan_process_ndi_delete(psoc, (((&raw mut (tb))) as *mut *mut nlattr));
        },
        3 => '__kf_sw_1: {
            if (!(is_ndp_allowed)) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unsupported concurrency for NAN datapath\0".as_ptr()) as *const u8), ((b"os_if_nan_process_ndp_cmd\0".as_ptr()) as *const u8));
                return ((95 as i32)).wrapping_neg();
            }
            return os_if_nan_process_ndp_initiator_req(psoc, (((&raw mut (tb))) as *mut *mut nlattr));
        },
        5 => '__kf_sw_1: {
            if (!(is_ndp_allowed)) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unsupported concurrency for NAN datapath\0".as_ptr()) as *const u8), ((b"os_if_nan_process_ndp_cmd\0".as_ptr()) as *const u8));
                return ((95 as i32)).wrapping_neg();
            }
            return os_if_nan_process_ndp_responder_req(psoc, (((&raw mut (tb))) as *mut *mut nlattr), wdev);
        },
        7 => '__kf_sw_1: {
            if (!(is_ndp_allowed)) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unsupported concurrency for NAN datapath\0".as_ptr()) as *const u8), ((b"os_if_nan_process_ndp_cmd\0".as_ptr()) as *const u8));
                return ((95 as i32)).wrapping_neg();
            }
            return os_if_nan_process_ndp_end_req(psoc, (((&raw mut (tb))) as *mut *mut nlattr));
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unrecognized NDP vendor cmd %d\0".as_ptr()) as *const u8), ((b"os_if_nan_process_ndp_cmd\0".as_ptr()) as *const u8), ndp_cmd_type);
            return ((22 as i32)).wrapping_neg();
        },
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 1244
#[inline(always)]
unsafe extern "C" fn osif_ndp_get_ndp_initiator_rsp_len() -> u32 {
    let mut data_len: u32 = (((((16 as u64)) as i32)) as u32);
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((1 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((2 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((10 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((14 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((15 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    return data_len;
}

// source line 1277
unsafe extern "C" fn os_if_ndp_initiator_rsp_handler(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut nan_datapath_initiator_rsp) {
    let mut data_len: u32 = 0 as u32;
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut os_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut index: u32 = 0 as u32;
    '__lbl_ndp_initiator_rsp_nla_failed: {
        pdev = wlan_vdev_get_pdev(vdev);
        os_priv = wlan_pdev_get_ospriv(pdev);
        index = (((26 as i32)) as u32);
        if (!(!(rsp).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid NDP Initiator response\0".as_ptr()) as *const u8), ((b"os_if_ndp_initiator_rsp_handler\0".as_ptr()) as *const u8));
            return;
        }
        data_len = osif_ndp_get_ndp_initiator_rsp_len();
        vendor_event = cfg80211_vendor_event_alloc((*(os_priv)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev), ((data_len) as i32), ((index) as i32), (2080 as u32));
        if (!(!(vendor_event).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"os_if_ndp_initiator_rsp_handler\0".as_ptr()) as *const u8));
            return;
        }
        if (nla_put_u32(vendor_event, (1 as i32), (((4 as i32)) as u32))) != 0 {
            break '__lbl_ndp_initiator_rsp_nla_failed;
        }
        if (nla_put_u16(vendor_event, (2 as i32), (((*(rsp)).transaction_id) as u16))) != 0 {
            break '__lbl_ndp_initiator_rsp_nla_failed;
        }
        if (nla_put_u32(vendor_event, (10 as i32), (*(rsp)).ndp_instance_id)) != 0 {
            break '__lbl_ndp_initiator_rsp_nla_failed;
        }
        if (nla_put_u32(vendor_event, (14 as i32), (*(rsp)).status)) != 0 {
            break '__lbl_ndp_initiator_rsp_nla_failed;
        }
        if (nla_put_u32(vendor_event, (15 as i32), (*(rsp)).reason)) != 0 {
            break '__lbl_ndp_initiator_rsp_nla_failed;
        }
        os_if_cstats_log_ndp_initiator_resp_evt(vdev, rsp);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"NDP Initiator rsp sent, tid:%d, instance id:%d, status:%d, reason: %d\0".as_ptr()) as *const u8), (*(rsp)).transaction_id, (*(rsp)).ndp_instance_id, (*(rsp)).status, (*(rsp)).reason);
        cfg80211_vendor_event(vendor_event, (2080 as u32));
        return;
    } // label: ndp_initiator_rsp_nla_failed
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_put api failed\0".as_ptr()) as *const u8), ((b"os_if_ndp_initiator_rsp_handler\0".as_ptr()) as *const u8));
    kfree_skb(vendor_event);
}

// source line 1335
#[inline(always)]
unsafe extern "C" fn osif_ndp_get_ndp_responder_rsp_len() -> u32 {
    let mut data_len: u32 = (((((16 as u64)) as i32)) as u32);
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((1 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((2 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((14 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((15 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    return data_len;
}

// source line 1365
unsafe extern "C" fn os_if_ndp_responder_rsp_handler(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut nan_datapath_responder_rsp) {
    let mut data_len: u16 = 0 as u16;
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut os_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut index: u32 = 0 as u32;
    '__lbl_ndp_responder_rsp_nla_failed: {
        pdev = wlan_vdev_get_pdev(vdev);
        os_priv = wlan_pdev_get_ospriv(pdev);
        index = (((26 as i32)) as u32);
        if (!(!(rsp).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid NDP Responder response\0".as_ptr()) as *const u8), ((b"os_if_ndp_responder_rsp_handler\0".as_ptr()) as *const u8));
            return;
        }
        data_len = ((osif_ndp_get_ndp_responder_rsp_len()) as u16);
        vendor_event = cfg80211_vendor_event_alloc((*(os_priv)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev), ((data_len) as i32), ((index) as i32), (2080 as u32));
        if (!(!(vendor_event).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"os_if_ndp_responder_rsp_handler\0".as_ptr()) as *const u8));
            return;
        }
        if (nla_put_u32(vendor_event, (1 as i32), (((6 as i32)) as u32))) != 0 {
            break '__lbl_ndp_responder_rsp_nla_failed;
        }
        if (nla_put_u16(vendor_event, (2 as i32), (((*(rsp)).transaction_id) as u16))) != 0 {
            break '__lbl_ndp_responder_rsp_nla_failed;
        }
        if (nla_put_u32(vendor_event, (14 as i32), (*(rsp)).status)) != 0 {
            break '__lbl_ndp_responder_rsp_nla_failed;
        }
        if (nla_put_u32(vendor_event, (15 as i32), (*(rsp)).reason)) != 0 {
            break '__lbl_ndp_responder_rsp_nla_failed;
        }
        os_if_cstats_log_ndp_responder_resp_evt(vdev, rsp);
        cfg80211_vendor_event(vendor_event, (2080 as u32));
        return;
    } // label: ndp_responder_rsp_nla_failed
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_put api failed\0".as_ptr()) as *const u8), ((b"os_if_ndp_responder_rsp_handler\0".as_ptr()) as *const u8));
    kfree_skb(vendor_event);
}

// source line 1416
#[inline(always)]
unsafe extern "C" fn osif_ndp_get_ndp_req_ind_len(mut event: *mut nan_datapath_indication_event) -> u32 {
    let mut data_len: u32 = (((((16 as u64)) as i32)) as u32);
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((1 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((3 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((10 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((8 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((17 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((6 as i32)) as isize))).len) as i32)).wrapping_add((1 as i32))))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((13 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((5 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    if (*(event)).is_ipv6_addr_present {
        { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((27 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    }
    if (((*(event)).scid).scid_len) != 0 {
        { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*(event)).scid).scid_len) as i32))) as u32)); data_len = __nv; __nv };
    }
    if (((*(event)).ndp_info).ndp_app_info_len) != 0 {
        { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*(event)).ndp_info).ndp_app_info_len) as i32))) as u32)); data_len = __nv; __nv };
    }
    if (*(event)).is_service_id_present {
        { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((31 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    }
    if (((*(event)).ndp_add_params).csid_cap) != 0 {
        { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((32 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    }
    if (((*(event)).ndp_add_params).gtk) != 0 {
        { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((33 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    }
    return data_len;
}

// source line 1480
unsafe extern "C" fn os_if_ndp_indication_handler(mut vdev: *mut wlan_objmgr_vdev, mut event: *mut nan_datapath_indication_event) {
    let mut ifname: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut data_len: u16 = 0 as u16;
    let mut ifname_len: u64 = 0 as u64;
    let mut ndp_qos_config: u32 = 0 as u32;
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut state: i32 = 0 as i32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut os_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut index: u32 = 0 as u32;
    '__lbl_ndp_indication_nla_failed: {
        pdev = wlan_vdev_get_pdev(vdev);
        os_priv = wlan_pdev_get_ospriv(pdev);
        index = (((26 as i32)) as u32);
        if (!(!(event).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid NDP Indication\0".as_ptr()) as *const u8), ((b"os_if_ndp_indication_handler\0".as_ptr()) as *const u8));
            return;
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"NDP Indication, policy: %d\0".as_ptr()) as *const u8), (*(event)).policy);
        state = ucfg_nan_get_ndi_state(vdev);
        if ((((((state) == ((3 as i32)))) || (((state) == ((2 as i32)))))) || (((state) == ((0 as i32))))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Data request not allowed in current NDI state: %d\0".as_ptr()) as *const u8), ((b"os_if_ndp_indication_handler\0".as_ptr()) as *const u8), state);
            return;
        }
        ifname = os_if_ndi_get_if_name(vdev);
        if (!(!(ifname).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ifname is null\0".as_ptr()) as *const u8), ((b"os_if_ndp_indication_handler\0".as_ptr()) as *const u8));
            return;
        }
        ifname_len = qdf_str_len(ifname);
        if ((ifname_len) > ((((16 as i32)) as u64))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ifname(%zu) too long\0".as_ptr()) as *const u8), ((b"os_if_ndp_indication_handler\0".as_ptr()) as *const u8), ifname_len);
            return;
        }
        data_len = ((osif_ndp_get_ndp_req_ind_len(event)) as u16);
        vendor_event = cfg80211_vendor_event_alloc((*(os_priv)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev), ((data_len) as i32), ((index) as i32), (2080 as u32));
        if (!(!(vendor_event).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"os_if_ndp_indication_handler\0".as_ptr()) as *const u8));
            return;
        }
        if (nla_put_u32(vendor_event, (1 as i32), (((9 as i32)) as u32))) != 0 {
            break '__lbl_ndp_indication_nla_failed;
        }
        if (nla_put(vendor_event, (6 as i32), ((ifname_len) as i32), ((ifname) as *const core::ffi::c_void))) != 0 {
            break '__lbl_ndp_indication_nla_failed;
        }
        if (nla_put_u32(vendor_event, (3 as i32), (*(event)).service_instance_id)) != 0 {
            break '__lbl_ndp_indication_nla_failed;
        }
        if (nla_put(vendor_event, (13 as i32), (6 as i32), (((((&raw mut ((*(event)).peer_mac_addr).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
            break '__lbl_ndp_indication_nla_failed;
        }
        if (nla_put(vendor_event, (5 as i32), (6 as i32), (((((&raw mut ((*(event)).peer_discovery_mac_addr).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
            break '__lbl_ndp_indication_nla_failed;
        }
        if (nla_put_u32(vendor_event, (10 as i32), (*(event)).ndp_instance_id)) != 0 {
            break '__lbl_ndp_indication_nla_failed;
        }
        if (((*(event)).ndp_info).ndp_app_info_len) != 0 {
            if (nla_put(vendor_event, (9 as i32), ((((*(event)).ndp_info).ndp_app_info_len) as i32), (((((&raw mut ((*(event)).ndp_info).ndp_app_info)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
                break '__lbl_ndp_indication_nla_failed;
            }
        }
        if (((*(event)).ndp_config).ndp_cfg_len) != 0 {
            ndp_qos_config = (*((((((&raw mut ((*(event)).ndp_config).ndp_cfg)) as *mut u8)) as *mut u32)));
            if (nla_put_u32(vendor_event, (8 as i32), ndp_qos_config)) != 0 {
                break '__lbl_ndp_indication_nla_failed;
            }
        }
        if (((*(event)).scid).scid_len) != 0 {
            if (nla_put_u32(vendor_event, (17 as i32), (*(event)).ncs_sk_type)) != 0 {
                break '__lbl_ndp_indication_nla_failed;
            }
            if (nla_put(vendor_event, (19 as i32), ((((*(event)).scid).scid_len) as i32), (((((&raw mut ((*(event)).scid).scid)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
                break '__lbl_ndp_indication_nla_failed;
            }
            __qdf_trace_noop((((72 as i32)) as u32), ((b"csid: %d, scid_len: %d\0".as_ptr()) as *const u8), (*(event)).ncs_sk_type, ((*(event)).scid).scid_len);
            qdf_trace_hex_dump((((51 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut ((*(event)).scid).scid)) as *mut u8)) as *mut core::ffi::c_void), ((((*(event)).scid).scid_len) as i32));
        }
        if (*(event)).is_ipv6_addr_present {
            if (nla_put(vendor_event, (27 as i32), (16 as i32), (((((&raw mut (*(event)).ipv6_addr)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
                break '__lbl_ndp_indication_nla_failed;
            }
        }
        if (*(event)).is_service_id_present {
            if (nla_put(vendor_event, (31 as i32), (6 as i32), (((((&raw mut (*(event)).service_id)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
                break '__lbl_ndp_indication_nla_failed;
            }
        }
        if (((*(event)).ndp_add_params).csid_cap) != 0 {
            if (nla_put_u8(vendor_event, (32 as i32), ((((*(event)).ndp_add_params).csid_cap) as u8))) != 0 {
                break '__lbl_ndp_indication_nla_failed;
            }
        }
        if (((*(event)).ndp_add_params).gtk) != 0 {
            if (nla_put_flag(vendor_event, (33 as i32))) != 0 {
                break '__lbl_ndp_indication_nla_failed;
            }
        }
        os_if_cstats_log_ndp_indication_evt(vdev, event);
        cfg80211_vendor_event(vendor_event, (2080 as u32));
        return;
    } // label: ndp_indication_nla_failed
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_put api failed\0".as_ptr()) as *const u8), ((b"os_if_ndp_indication_handler\0".as_ptr()) as *const u8));
    kfree_skb(vendor_event);
}

// source line 1626
#[inline(always)]
unsafe extern "C" fn osif_ndp_get_ndp_confirm_ind_len(mut ndp_confirm: *mut nan_datapath_confirm_event) -> u32 {
    let mut ch_info_len: u32 = (0 as u32);
    let mut data_len: u32 = (((((16 as u64)) as i32)) as u32);
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((1 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((10 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((13 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((6 as i32)) as isize))).len) as i32)).wrapping_add((1 as i32))))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((12 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((15 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    if (((*(ndp_confirm)).ndp_info).ndp_app_info_len) != 0 {
        { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*(ndp_confirm)).ndp_info).ndp_app_info_len) as i32))) as u32)); data_len = __nv; __nv };
    }
    if (*(ndp_confirm)).is_ipv6_addr_present {
        { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((27 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    }
    if (*(ndp_confirm)).is_port_present {
        { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((28 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    }
    if (*(ndp_confirm)).is_protocol_present {
        { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((29 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    }
    { let __old = ch_info_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((4 as i32)) as isize))).len) as i32))) as u32)); ch_info_len = __nv; __nv };
    { let __old = ch_info_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((25 as i32)) as isize))).len) as i32))) as u32)); ch_info_len = __nv; __nv };
    { let __old = ch_info_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((23 as i32)) as isize))).len) as i32))) as u32)); ch_info_len = __nv; __nv };
    if ((*(ndp_confirm)).num_channels) != 0 {
        { let __old = data_len; let __nv = __old.wrapping_add((((*(ndp_confirm)).num_channels).wrapping_mul(((nla_total_size(((ch_info_len) as i32))) as u32)))); data_len = __nv; __nv };
    }
    return data_len;
}

// source line 1674
unsafe extern "C" fn os_if_ndp_confirm_pack_ch_info(mut event: *mut sk_buff, mut ndp_confirm: *mut nan_datapath_confirm_event) -> u32 {
    let mut idx: i32 = (0 as i32);
    let mut ch_array: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut ch_element: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    if (!(((*(ndp_confirm)).num_channels) != 0)) {
        return (0 as u32);
    }
    ch_array = nla_nest_start(event, (26 as i32));
    if (!(!(ch_array).is_null())) {
        return (((5 as i32)) as u32);
    }
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as u32)) < ((*(ndp_confirm)).num_channels))) { break '__kf_loop_1; }
            ch_element = nla_nest_start(event, idx);
            if (!(!(ch_element).is_null())) {
                return (((5 as i32)) as u32);
            }
            if (nla_put_u32(event, (4 as i32), ((*((((&raw mut (*(ndp_confirm)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((idx) as isize))).freq)) != 0 {
                return (((5 as i32)) as u32);
            }
            if (nla_put_u32(event, (25 as i32), ((*((((&raw mut (*(ndp_confirm)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((idx) as isize))).ch_width)) != 0 {
                return (((5 as i32)) as u32);
            }
            if (nla_put_u32(event, (23 as i32), ((*((((&raw mut (*(ndp_confirm)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((idx) as isize))).nss)) != 0 {
                return (((5 as i32)) as u32);
            }
            nla_nest_end(event, ch_element);
        }
    }
    nla_nest_end(event, ch_array);
    return (0 as u32);
}

// source line 1731
unsafe extern "C" fn os_if_ndp_confirm_ind_handler(mut vdev: *mut wlan_objmgr_vdev, mut ndp_confirm: *mut nan_datapath_confirm_event) {
    let mut ifname: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut data_len: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut ifname_len: u64 = 0 as u64;
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut os_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut index: u32 = 0 as u32;
    '__lbl_ndp_confirm_nla_failed: {
        pdev = wlan_vdev_get_pdev(vdev);
        os_priv = wlan_pdev_get_ospriv(pdev);
        index = (((26 as i32)) as u32);
        if (!(!(ndp_confirm).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid NDP Initiator response\0".as_ptr()) as *const u8), ((b"os_if_ndp_confirm_ind_handler\0".as_ptr()) as *const u8));
            return;
        }
        ifname = os_if_ndi_get_if_name(vdev);
        if (!(!(ifname).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ifname is null\0".as_ptr()) as *const u8), ((b"os_if_ndp_confirm_ind_handler\0".as_ptr()) as *const u8));
            return;
        }
        ifname_len = qdf_str_len(ifname);
        if ((ifname_len) > ((((16 as i32)) as u64))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ifname(%zu) too long\0".as_ptr()) as *const u8), ((b"os_if_ndp_confirm_ind_handler\0".as_ptr()) as *const u8), ifname_len);
            return;
        }
        data_len = osif_ndp_get_ndp_confirm_ind_len(ndp_confirm);
        vendor_event = cfg80211_vendor_event_alloc((*(os_priv)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev), ((data_len) as i32), ((index) as i32), (2080 as u32));
        if (!(!(vendor_event).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"os_if_ndp_confirm_ind_handler\0".as_ptr()) as *const u8));
            return;
        }
        if (nla_put_u32(vendor_event, (1 as i32), (((10 as i32)) as u32))) != 0 {
            break '__lbl_ndp_confirm_nla_failed;
        }
        if (nla_put_u32(vendor_event, (10 as i32), (*(ndp_confirm)).ndp_instance_id)) != 0 {
            break '__lbl_ndp_confirm_nla_failed;
        }
        if (nla_put(vendor_event, (13 as i32), (6 as i32), (((((&raw mut ((*(ndp_confirm)).peer_ndi_mac_addr).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
            break '__lbl_ndp_confirm_nla_failed;
        }
        if (nla_put(vendor_event, (6 as i32), ((ifname_len) as i32), ((ifname) as *const core::ffi::c_void))) != 0 {
            break '__lbl_ndp_confirm_nla_failed;
        }
        if (((((*(ndp_confirm)).ndp_info).ndp_app_info_len) != 0) && ((nla_put(vendor_event, (9 as i32), ((((*(ndp_confirm)).ndp_info).ndp_app_info_len) as i32), (((((&raw mut ((*(ndp_confirm)).ndp_info).ndp_app_info)) as *mut u8)) as *const core::ffi::c_void))) != 0)) {
            break '__lbl_ndp_confirm_nla_failed;
        }
        if (nla_put_u32(vendor_event, (12 as i32), (*(ndp_confirm)).rsp_code)) != 0 {
            break '__lbl_ndp_confirm_nla_failed;
        }
        if (nla_put_u32(vendor_event, (15 as i32), (*(ndp_confirm)).reason_code)) != 0 {
            break '__lbl_ndp_confirm_nla_failed;
        }
        if (nla_put_u32(vendor_event, (24 as i32), (*(ndp_confirm)).num_channels)) != 0 {
            break '__lbl_ndp_confirm_nla_failed;
        }
        status = os_if_ndp_confirm_pack_ch_info(vendor_event, ndp_confirm);
        if (((0 as u32)) != (status)) {
            break '__lbl_ndp_confirm_nla_failed;
        }
        if (*(ndp_confirm)).is_ipv6_addr_present {
            if (nla_put(vendor_event, (27 as i32), (16 as i32), (((((&raw mut (*(ndp_confirm)).ipv6_addr)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
                break '__lbl_ndp_confirm_nla_failed;
            }
        }
        if (*(ndp_confirm)).is_port_present {
            if (nla_put_u16(vendor_event, (28 as i32), (*(ndp_confirm)).port)) != 0 {
                break '__lbl_ndp_confirm_nla_failed;
            }
        }
        if (*(ndp_confirm)).is_protocol_present {
            if (nla_put_u8(vendor_event, (29 as i32), (*(ndp_confirm)).protocol)) != 0 {
                break '__lbl_ndp_confirm_nla_failed;
            }
        }
        cfg80211_vendor_event(vendor_event, (2080 as u32));
        os_if_cstats_log_ndp_confirm_evt(vdev, ndp_confirm);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"NDP confim sent, ndp instance id: %d, peer addr: %pM rsp_code: %d, reason_code: %d\0".as_ptr()) as *const u8), (*(ndp_confirm)).ndp_instance_id, (((&raw mut ((*(ndp_confirm)).peer_ndi_mac_addr).bytes)) as *mut u8), (*(ndp_confirm)).rsp_code, (*(ndp_confirm)).reason_code);
        return;
    } // label: ndp_confirm_nla_failed
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_put api failed\0".as_ptr()) as *const u8), ((b"os_if_ndp_confirm_ind_handler\0".as_ptr()) as *const u8));
    kfree_skb(vendor_event);
}

// source line 1841
#[inline(always)]
unsafe extern "C" fn osif_ndp_get_ndp_end_rsp_len() -> u32 {
    let mut data_len: u32 = (((((16 as u64)) as i32)) as u32);
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((1 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((14 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((15 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((2 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    return data_len;
}

// source line 1871
unsafe extern "C" fn os_if_ndp_end_rsp_handler(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut nan_datapath_end_rsp_event) {
    let mut data_len: u32 = 0 as u32;
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut os_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut index: u32 = 0 as u32;
    '__lbl_ndp_end_rsp_nla_failed: {
        pdev = wlan_vdev_get_pdev(vdev);
        os_priv = wlan_pdev_get_ospriv(pdev);
        index = (((26 as i32)) as u32);
        if (!(!(rsp).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ndp end response\0".as_ptr()) as *const u8), ((b"os_if_ndp_end_rsp_handler\0".as_ptr()) as *const u8));
            return;
        }
        data_len = osif_ndp_get_ndp_end_rsp_len();
        vendor_event = cfg80211_vendor_event_alloc((*(os_priv)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev), ((data_len) as i32), ((index) as i32), (2080 as u32));
        if (!(!(vendor_event).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"os_if_ndp_end_rsp_handler\0".as_ptr()) as *const u8));
            return;
        }
        if (nla_put_u32(vendor_event, (1 as i32), (((8 as i32)) as u32))) != 0 {
            break '__lbl_ndp_end_rsp_nla_failed;
        }
        if (nla_put_u32(vendor_event, (14 as i32), (*(rsp)).status)) != 0 {
            break '__lbl_ndp_end_rsp_nla_failed;
        }
        if (nla_put_u32(vendor_event, (15 as i32), (*(rsp)).reason)) != 0 {
            break '__lbl_ndp_end_rsp_nla_failed;
        }
        if (nla_put_u16(vendor_event, (2 as i32), (((*(rsp)).transaction_id) as u16))) != 0 {
            break '__lbl_ndp_end_rsp_nla_failed;
        }
        os_if_cstats_log_ndp_end_rsp_evt(vdev, rsp);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"NDP End rsp sent, transaction id: %u, status: %u, reason: %u\0".as_ptr()) as *const u8), (*(rsp)).transaction_id, (*(rsp)).status, (*(rsp)).reason);
        cfg80211_vendor_event(vendor_event, (2080 as u32));
        return;
    } // label: ndp_end_rsp_nla_failed
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_put api failed\0".as_ptr()) as *const u8), ((b"os_if_ndp_end_rsp_handler\0".as_ptr()) as *const u8));
    kfree_skb(vendor_event);
}

// source line 1924
#[inline(always)]
unsafe extern "C" fn osif_ndp_get_ndp_end_ind_len(mut end_ind: *mut nan_datapath_end_indication_event) -> u32 {
    let mut data_len: u32 = (((((16 as u64)) as i32)) as u32);
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((1 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    if ((*(end_ind)).num_ndp_ids) != 0 {
        { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size((((((((*(end_ind)).num_ndp_ids) as u64)).wrapping_mul((4u64)))) as i32))) as u32)); data_len = __nv; __nv };
    }
    return data_len;
}

// source line 1950
unsafe extern "C" fn os_if_ndp_end_ind_handler(mut vdev: *mut wlan_objmgr_vdev, mut end_ind: *mut nan_datapath_end_indication_event) {
    let mut data_len: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut ndp_instance_array: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut os_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut index: u32 = 0 as u32;
    '__lbl_ndp_end_ind_nla_failed: {
        pdev = wlan_vdev_get_pdev(vdev);
        os_priv = wlan_pdev_get_ospriv(pdev);
        index = (((26 as i32)) as u32);
        if (!(!(end_ind).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ndp end indication\0".as_ptr()) as *const u8), ((b"os_if_ndp_end_ind_handler\0".as_ptr()) as *const u8));
            return;
        }
        ndp_instance_array = ((__qdf_mem_malloc((((((*(end_ind)).num_ndp_ids) as u64)).wrapping_mul((4u64))), ((b"os_if_ndp_end_ind_handler\0".as_ptr()) as *const u8), (((1967 as i32)) as u32))) as *mut u32);
        if (!(!(ndp_instance_array).is_null())) {
            return;
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(end_ind)).num_ndp_ids))) { break '__kf_loop_1; }
                (*(ndp_instance_array).wrapping_offset((i) as isize)) = ((*((((&raw mut (*(end_ind)).ndp_map)) as *mut peer_nan_datapath_map)).wrapping_offset((i) as isize))).ndp_instance_id;
            }
        }
        data_len = osif_ndp_get_ndp_end_ind_len(end_ind);
        vendor_event = cfg80211_vendor_event_alloc((*(os_priv)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev), ((data_len) as i32), ((index) as i32), (2080 as u32));
        if (!(!(vendor_event).is_null())) {
            __qdf_mem_free(((ndp_instance_array) as *mut core::ffi::c_void));
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"os_if_ndp_end_ind_handler\0".as_ptr()) as *const u8));
            return;
        }
        if (nla_put_u32(vendor_event, (1 as i32), (((11 as i32)) as u32))) != 0 {
            break '__lbl_ndp_end_ind_nla_failed;
        }
        if (nla_put(vendor_event, (11 as i32), (((((((*(end_ind)).num_ndp_ids) as u64)).wrapping_mul((4u64)))) as i32), ((ndp_instance_array) as *const core::ffi::c_void))) != 0 {
            break '__lbl_ndp_end_ind_nla_failed;
        }
        cfg80211_vendor_event(vendor_event, (2080 as u32));
        __qdf_mem_free(((ndp_instance_array) as *mut core::ffi::c_void));
        return;
    } // label: ndp_end_ind_nla_failed
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_put api failed\0".as_ptr()) as *const u8), ((b"os_if_ndp_end_ind_handler\0".as_ptr()) as *const u8));
    kfree_skb(vendor_event);
    __qdf_mem_free(((ndp_instance_array) as *mut core::ffi::c_void));
}

// source line 2010
unsafe extern "C" fn os_if_new_peer_ind_handler(mut vdev: *mut wlan_objmgr_vdev, mut peer_ind: *mut nan_datapath_peer_ind) {
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    let mut active_peers: u32 = ucfg_nan_get_active_peers(vdev);
    let mut cb_obj: nan_callbacks = core::mem::zeroed::<nan_callbacks>();
    if (!(!(peer_ind).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid new NDP peer params\0".as_ptr()) as *const u8), ((b"os_if_new_peer_ind_handler\0".as_ptr()) as *const u8));
        return;
    }
    status = ucfg_nan_get_callbacks(psoc, (((&raw mut (cb_obj))) as *mut nan_callbacks));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get callbacks\0".as_ptr()) as *const u8), ((b"os_if_new_peer_ind_handler\0".as_ptr()) as *const u8));
        return;
    }
    os_if_cstats_log_ndp_new_peer_evt(vdev, peer_ind);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"vdev_id: %d, peer_mac: %pM\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((&raw mut ((*(peer_ind)).peer_mac_addr).bytes)) as *mut u8));
    ret = (((cb_obj).new_peer_ind).unwrap_unchecked())(vdev_id, (*(peer_ind)).sta_id, (((&raw mut (*(peer_ind)).peer_mac_addr)) as *mut qdf_mac_addr), ((if ((active_peers) == ((0 as u32))) { (1 as i32) } else { (0 as i32) })) != 0);
    if (ret) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: new peer handling at HDD failed %d\0".as_ptr()) as *const u8), ((b"os_if_new_peer_ind_handler\0".as_ptr()) as *const u8), ret);
        return;
    }
    { let __old = active_peers; let __nv = (__old).wrapping_add(1); active_peers = __nv; __old };
    ucfg_nan_set_active_peers(vdev, active_peers);
    ucfg_nan_cache_ndp_peer_mac_addr(psoc, (((&raw mut (*(peer_ind)).peer_mac_addr)) as *mut qdf_mac_addr));
    __qdf_trace_noop((((72 as i32)) as u32), ((b"num_peers: %d\0".as_ptr()) as *const u8), active_peers);
}

// source line 2055
unsafe extern "C" fn os_if_ndp_end_all_handler(mut vdev: *mut wlan_objmgr_vdev) {
    let mut vdev_nan_obj: *mut nan_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_vdev_priv_obj);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    vdev_nan_obj = nan_get_vdev_priv_obj(vdev);
    if (!(!(vdev_nan_obj).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_nan_obj is NULL\0".as_ptr()) as *const u8), ((b"os_if_ndp_end_all_handler\0".as_ptr()) as *const u8));
        return;
    }
    request = osif_request_get((*(vdev_nan_obj)).disable_context);
    if (!(!(request).is_null())) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Obsolete request\0".as_ptr()) as *const u8));
        return;
    }
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 2083
unsafe extern "C" fn os_if_peer_departed_ind_handler(mut vdev: *mut wlan_objmgr_vdev, mut peer_ind: *mut nan_datapath_peer_ind) {
    let mut status: u32 = 0 as u32;
    let mut cb_obj: nan_callbacks = core::mem::zeroed::<nan_callbacks>();
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    let mut active_peers: u32 = ucfg_nan_get_active_peers(vdev);
    status = ucfg_nan_get_callbacks(psoc, (((&raw mut (cb_obj))) as *mut nan_callbacks));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get callbacks\0".as_ptr()) as *const u8), ((b"os_if_peer_departed_ind_handler\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(peer_ind).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid new NDP peer params\0".as_ptr()) as *const u8), ((b"os_if_peer_departed_ind_handler\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"vdev_id: %d, peer_mac: %pM\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((&raw mut ((*(peer_ind)).peer_mac_addr).bytes)) as *mut u8));
    { let __old = active_peers; let __nv = (__old).wrapping_sub(1); active_peers = __nv; __old };
    ucfg_nan_set_active_peers(vdev, active_peers);
    (((cb_obj).peer_departed_ind).unwrap_unchecked())(vdev_id, (*(peer_ind)).sta_id, (((&raw mut (*(peer_ind)).peer_mac_addr)) as *mut qdf_mac_addr), ((if ((active_peers) == ((0 as u32))) { (1 as i32) } else { (0 as i32) })) != 0);
    if (!((active_peers) != 0)) {
        os_if_ndp_end_all_handler(vdev);
    }
}

// source line 2115
#[inline(always)]
unsafe extern "C" fn osif_ndp_get_ndi_create_rsp_len() -> u32 {
    let mut data_len: u32 = (((((16 as u64)) as i32)) as u32);
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((1 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((2 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((14 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((15 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    return data_len;
}

// source line 2149
unsafe extern "C" fn os_if_ndp_iface_create_rsp_handler(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut rsp_params: *mut core::ffi::c_void) {
    let mut data_len: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut create_fail: bool = false;
    let mut cb_obj: nan_callbacks = core::mem::zeroed::<nan_callbacks>();
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut create_transaction_id: u16 = 0 as u16;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut os_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut create_status: u32 = 0 as u32;
    let mut create_reason: u32 = 0 as u32;
    let mut ndi_rsp: *mut nan_datapath_inf_create_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_datapath_inf_create_rsp);
    let mut index: u32 = 0 as u32;
    '__lbl_close_ndi: {
        '__lbl_nla_put_failure: {
            create_fail = ((0 as i32)) != 0;
            pdev = wlan_vdev_get_pdev(vdev);
            os_priv = wlan_pdev_get_ospriv(pdev);
            create_status = (((1 as i32)) as u32);
            create_reason = (((9001 as i32)) as u32);
            ndi_rsp = ((rsp_params) as *mut nan_datapath_inf_create_rsp);
            index = (((26 as i32)) as u32);
            status = ucfg_nan_get_callbacks(psoc, (((&raw mut (cb_obj))) as *mut nan_callbacks));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't get ballback object\0".as_ptr()) as *const u8), ((b"os_if_ndp_iface_create_rsp_handler\0".as_ptr()) as *const u8));
                return;
            }
            if !(ndi_rsp).is_null() {
                create_status = (*(ndi_rsp)).status;
                create_reason = (*(ndi_rsp)).reason;
            } else {
                __qdf_trace_noop((((72 as i32)) as u32), ((b"Invalid ndi create response\0".as_ptr()) as *const u8));
                create_fail = ((1 as i32)) != 0;
            }
            create_transaction_id = ucfg_nan_get_ndp_create_transaction_id(vdev);
            data_len = osif_ndp_get_ndi_create_rsp_len();
            vendor_event = cfg80211_vendor_event_alloc((*(os_priv)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev), ((data_len) as i32), ((index) as i32), (3264 as u32));
            if (!(!(vendor_event).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"os_if_ndp_iface_create_rsp_handler\0".as_ptr()) as *const u8));
                create_fail = ((1 as i32)) != 0;
                break '__lbl_close_ndi;
            }
            if (nla_put_u32(vendor_event, (1 as i32), (((1 as i32)) as u32))) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR_NDP_SUBCMD put fail\0".as_ptr()) as *const u8), ((b"os_if_ndp_iface_create_rsp_handler\0".as_ptr()) as *const u8));
                break '__lbl_nla_put_failure;
            }
            if (nla_put_u16(vendor_event, (2 as i32), create_transaction_id)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VENDOR_ATTR_NDP_TRANSACTION_ID put fail\0".as_ptr()) as *const u8), ((b"os_if_ndp_iface_create_rsp_handler\0".as_ptr()) as *const u8));
                break '__lbl_nla_put_failure;
            }
            if (nla_put_u32(vendor_event, (14 as i32), create_status)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VENDOR_ATTR_NDP_DRV_RETURN_TYPE put fail\0".as_ptr()) as *const u8), ((b"os_if_ndp_iface_create_rsp_handler\0".as_ptr()) as *const u8));
                break '__lbl_nla_put_failure;
            }
            if (nla_put_u32(vendor_event, (15 as i32), create_reason)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VENDOR_ATTR_NDP_DRV_RETURN_VALUE put fail\0".as_ptr()) as *const u8), ((b"os_if_ndp_iface_create_rsp_handler\0".as_ptr()) as *const u8));
                break '__lbl_nla_put_failure;
            }
            __qdf_trace_noop((((72 as i32)) as u32), ((b"transaction id: %u status code: %u Reason: %u\0".as_ptr()) as *const u8), ((create_transaction_id) as i32), create_status, create_reason);
            if (!(create_fail)) {
                (((cb_obj).drv_ndi_create_rsp_handler).unwrap_unchecked())(wlan_vdev_get_id(vdev), ndi_rsp);
                cfg80211_vendor_event(vendor_event, (3264 as u32));
            } else {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NDI interface creation failed with reason %d\0".as_ptr()) as *const u8), ((b"os_if_ndp_iface_create_rsp_handler\0".as_ptr()) as *const u8), create_reason);
                cfg80211_vendor_event(vendor_event, (3264 as u32));
                break '__lbl_close_ndi;
            }
            return;
        } // label: nla_put_failure
        kfree_skb(vendor_event);
    } // label: close_ndi
    (((cb_obj).ndi_close).unwrap_unchecked())(wlan_vdev_get_id(vdev));
    return;
}

// source line 2256
unsafe extern "C" fn os_if_ndp_iface_delete_rsp_handler(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut rsp_params: *mut core::ffi::c_void) {
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut ndi_rsp: *mut nan_datapath_inf_delete_rsp = ((rsp_params) as *mut nan_datapath_inf_delete_rsp);
    let mut cb_obj: nan_callbacks = core::mem::zeroed::<nan_callbacks>();
    if (!(!(ndi_rsp).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ndi delete response\0".as_ptr()) as *const u8), ((b"os_if_ndp_iface_delete_rsp_handler\0".as_ptr()) as *const u8));
        return;
    }
    status = ucfg_nan_get_callbacks(psoc, (((&raw mut (cb_obj))) as *mut nan_callbacks));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't get ballback object\0".as_ptr()) as *const u8), ((b"os_if_ndp_iface_delete_rsp_handler\0".as_ptr()) as *const u8));
        return;
    }
    if (((*(ndi_rsp)).status) == ((0 as u32))) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"NDI BSS successfully stopped\0".as_ptr()) as *const u8));
    } else {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"NDI BSS stop failed with reason %d\0".as_ptr()) as *const u8), (*(ndi_rsp)).reason);
    }
    os_if_cstats_log_ndi_delete_resp_evt(vdev, ndi_rsp);
    ucfg_nan_set_ndi_delete_rsp_reason(vdev, (*(ndi_rsp)).reason);
    ucfg_nan_set_ndi_delete_rsp_status(vdev, (*(ndi_rsp)).status);
    (((cb_obj).drv_ndi_delete_rsp_handler).unwrap_unchecked())(vdev_id);
}

// source line 2289
#[inline(always)]
unsafe extern "C" fn osif_ndp_get_ndp_sch_update_ind_len(mut sch_update: *mut nan_datapath_sch_update_event) -> u32 {
    let mut ch_info_len: u32 = (0 as u32);
    let mut data_len: u32 = (((((16 as u64)) as i32)) as u32);
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((1 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((5 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    if ((*(sch_update)).num_ndp_instances) != 0 {
        { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size((((((((*(sch_update)).num_ndp_instances) as u64)).wrapping_mul((4u64)))) as i32))) as u32)); data_len = __nv; __nv };
    }
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((22 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((24 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = ch_info_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((4 as i32)) as isize))).len) as i32))) as u32)); ch_info_len = __nv; __nv };
    { let __old = ch_info_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((25 as i32)) as isize))).len) as i32))) as u32)); ch_info_len = __nv; __nv };
    { let __old = ch_info_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((23 as i32)) as isize))).len) as i32))) as u32)); ch_info_len = __nv; __nv };
    if ((*(sch_update)).num_ndp_instances) != 0 {
        { let __old = data_len; let __nv = __old.wrapping_add((((*(sch_update)).num_ndp_instances).wrapping_mul(((nla_total_size(((ch_info_len) as i32))) as u32)))); data_len = __nv; __nv };
    }
    return data_len;
}

// source line 2321
unsafe extern "C" fn os_if_ndp_sch_update_pack_ch_info(mut event: *mut sk_buff, mut sch_update: *mut nan_datapath_sch_update_event) -> u32 {
    let mut idx: i32 = (0 as i32);
    let mut ch_array: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut ch_element: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"num_ch: %d\0".as_ptr()) as *const u8), (*(sch_update)).num_channels);
    if (!(((*(sch_update)).num_channels) != 0)) {
        return (0 as u32);
    }
    ch_array = nla_nest_start(event, (26 as i32));
    if (!(!(ch_array).is_null())) {
        return (((5 as i32)) as u32);
    }
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as u32)) < ((*(sch_update)).num_channels))) { break '__kf_loop_1; }
            __qdf_trace_noop((((72 as i32)) as u32), ((b"ch[%d]: freq: %d, width: %d, nss: %d\0".as_ptr()) as *const u8), idx, ((*((((&raw mut (*(sch_update)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((idx) as isize))).freq, ((*((((&raw mut (*(sch_update)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((idx) as isize))).ch_width, ((*((((&raw mut (*(sch_update)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((idx) as isize))).nss);
            ch_element = nla_nest_start(event, idx);
            if (!(!(ch_element).is_null())) {
                return (((5 as i32)) as u32);
            }
            if (nla_put_u32(event, (4 as i32), ((*((((&raw mut (*(sch_update)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((idx) as isize))).freq)) != 0 {
                return (((5 as i32)) as u32);
            }
            if (nla_put_u32(event, (25 as i32), ((*((((&raw mut (*(sch_update)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((idx) as isize))).ch_width)) != 0 {
                return (((5 as i32)) as u32);
            }
            if (nla_put_u32(event, (23 as i32), ((*((((&raw mut (*(sch_update)).ch)) as *mut nan_datapath_channel_info)).wrapping_offset((idx) as isize))).nss)) != 0 {
                return (((5 as i32)) as u32);
            }
            nla_nest_end(event, ch_element);
        }
    }
    nla_nest_end(event, ch_array);
    return (0 as u32);
}

// source line 2371
unsafe extern "C" fn os_if_ndp_sch_update_ind_handler(mut vdev: *mut wlan_objmgr_vdev, mut ind: *mut core::ffi::c_void) {
    let mut idx: i32 = 0 as i32;
    let mut ifname: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut status: u32 = 0 as u32;
    let mut data_len: u32 = 0 as u32;
    let mut ifname_len: u8 = 0 as u8;
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut sch_update: *mut nan_datapath_sch_update_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_datapath_sch_update_event);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut os_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut index: u32 = 0 as u32;
    '__lbl_ndp_sch_ind_nla_failed: {
        idx = (0 as i32);
        sch_update = ((ind) as *mut nan_datapath_sch_update_event);
        pdev = wlan_vdev_get_pdev(vdev);
        os_priv = wlan_pdev_get_ospriv(pdev);
        index = (((26 as i32)) as u32);
        if (!(!(sch_update).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid sch update params\0".as_ptr()) as *const u8), ((b"os_if_ndp_sch_update_ind_handler\0".as_ptr()) as *const u8));
            return;
        }
        ifname = os_if_ndi_get_if_name(vdev);
        if (!(!(ifname).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ifname is null\0".as_ptr()) as *const u8), ((b"os_if_ndp_sch_update_ind_handler\0".as_ptr()) as *const u8));
            return;
        }
        ifname_len = ((qdf_str_len(ifname)) as u8);
        if ((((ifname_len) as i32)) > ((16 as i32))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ifname(%d) too long\0".as_ptr()) as *const u8), ((b"os_if_ndp_sch_update_ind_handler\0".as_ptr()) as *const u8), ((ifname_len) as i32));
            return;
        }
        data_len = osif_ndp_get_ndp_sch_update_ind_len(sch_update);
        vendor_event = cfg80211_vendor_event_alloc((*(os_priv)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev), ((data_len) as i32), ((index) as i32), (2080 as u32));
        if (!(!(vendor_event).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"os_if_ndp_sch_update_ind_handler\0".as_ptr()) as *const u8));
            return;
        }
        if (nla_put_u32(vendor_event, (1 as i32), (((12 as i32)) as u32))) != 0 {
            break '__lbl_ndp_sch_ind_nla_failed;
        }
        if (nla_put(vendor_event, (5 as i32), (6 as i32), (((((&raw mut ((*(sch_update)).peer_addr).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
            break '__lbl_ndp_sch_ind_nla_failed;
        }
        if (nla_put(vendor_event, (11 as i32), (((((((*(sch_update)).num_ndp_instances) as u64)).wrapping_mul((4u64)))) as i32), (((((&raw mut (*(sch_update)).ndp_instances)) as *mut u32)) as *const core::ffi::c_void))) != 0 {
            break '__lbl_ndp_sch_ind_nla_failed;
        }
        if (nla_put_u32(vendor_event, (22 as i32), (*(sch_update)).flags)) != 0 {
            break '__lbl_ndp_sch_ind_nla_failed;
        }
        if (nla_put_u32(vendor_event, (24 as i32), (*(sch_update)).num_channels)) != 0 {
            break '__lbl_ndp_sch_ind_nla_failed;
        }
        status = os_if_ndp_sch_update_pack_ch_info(vendor_event, sch_update);
        if (((0 as u32)) != (status)) {
            break '__lbl_ndp_sch_ind_nla_failed;
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Flags: %d, num_instance_id: %d\0".as_ptr()) as *const u8), (*(sch_update)).flags, (*(sch_update)).num_ndp_instances);
        {
            idx = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((((idx) as u32)) < ((*(sch_update)).num_ndp_instances))) { break '__kf_loop_1; }
                __qdf_trace_noop((((72 as i32)) as u32), ((b"ndp_instance[%d]: %d\0".as_ptr()) as *const u8), idx, (*((((&raw mut (*(sch_update)).ndp_instances)) as *mut u32)).wrapping_offset((idx) as isize)));
            }
        }
        cfg80211_vendor_event(vendor_event, (2080 as u32));
        return;
    } // label: ndp_sch_ind_nla_failed
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_put api failed\0".as_ptr()) as *const u8), ((b"os_if_ndp_sch_update_ind_handler\0".as_ptr()) as *const u8));
    kfree_skb(vendor_event);
}

// source line 2453
unsafe extern "C" fn os_if_nan_datapath_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut r#type: u32, mut msg: *mut core::ffi::c_void) {
    match ((r#type) as i128) {
        1 => '__kf_sw_1: {
            os_if_ndp_iface_create_rsp_handler(psoc, vdev, msg);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            os_if_ndp_iface_delete_rsp_handler(psoc, vdev, msg);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            os_if_ndp_confirm_ind_handler(vdev, ((msg) as *mut nan_datapath_confirm_event));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            os_if_ndp_initiator_rsp_handler(vdev, ((msg) as *mut nan_datapath_initiator_rsp));
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            os_if_ndp_indication_handler(vdev, ((msg) as *mut nan_datapath_indication_event));
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            os_if_new_peer_ind_handler(vdev, ((msg) as *mut nan_datapath_peer_ind));
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            os_if_ndp_responder_rsp_handler(vdev, ((msg) as *mut nan_datapath_responder_rsp));
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            os_if_ndp_end_rsp_handler(vdev, ((msg) as *mut nan_datapath_end_rsp_event));
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            os_if_ndp_end_ind_handler(vdev, ((msg) as *mut nan_datapath_end_indication_event));
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            os_if_peer_departed_ind_handler(vdev, ((msg) as *mut nan_datapath_peer_ind));
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            os_if_ndp_sch_update_ind_handler(vdev, msg);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 2496
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_nan_register_lim_callbacks(mut psoc: *mut wlan_objmgr_psoc, mut cb_obj: *mut nan_callbacks) -> i32 {
    return ucfg_nan_register_lim_callbacks(psoc, cb_obj);
}

// source line 2502
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_nan_post_ndi_create_rsp(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut success: bool) {
    let mut rsp: nan_datapath_inf_create_rsp = { let mut __init: nan_datapath_inf_create_rsp = core::mem::zeroed();
__init.status = (0 as u32);
__init };
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((20 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"os_if_nan_post_ndi_create_rsp\0".as_ptr()) as *const u8));
        return;
    }
    if success {
        (rsp).status = (0 as u32);
        (rsp).reason = (0 as u32);
        os_if_nan_datapath_event_handler(psoc, vdev, (((1 as i32)) as u32), (((((&raw mut (rsp))) as *mut nan_datapath_inf_create_rsp)) as *mut core::ffi::c_void));
    } else {
        (rsp).status = (((1 as i32)) as u32);
        (rsp).reason = (((9001 as i32)) as u32);
        os_if_nan_datapath_event_handler(psoc, vdev, (((1 as i32)) as u32), (((((&raw mut (rsp))) as *mut nan_datapath_inf_create_rsp)) as *mut core::ffi::c_void));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
}

// source line 2530
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_nan_post_ndi_delete_rsp(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut success: bool) {
    let mut rsp: nan_datapath_inf_delete_rsp = { let mut __init: nan_datapath_inf_delete_rsp = core::mem::zeroed();
__init.status = (0 as u32);
__init };
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((20 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"os_if_nan_post_ndi_delete_rsp\0".as_ptr()) as *const u8));
        return;
    }
    if success {
        (rsp).status = (0 as u32);
        (rsp).reason = (0 as u32);
        os_if_nan_datapath_event_handler(psoc, vdev, (((3 as i32)) as u32), (((((&raw mut (rsp))) as *mut nan_datapath_inf_delete_rsp)) as *mut core::ffi::c_void));
    } else {
        (rsp).status = (((1 as i32)) as u32);
        (rsp).reason = (((9002 as i32)) as u32);
        os_if_nan_datapath_event_handler(psoc, vdev, (((3 as i32)) as u32), (((((&raw mut (rsp))) as *mut nan_datapath_inf_delete_rsp)) as *mut core::ffi::c_void));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
}

// source line 2557
#[inline(always)]
unsafe extern "C" fn osif_ndp_get_ndi_delete_rsp_len() -> u32 {
    let mut data_len: u32 = (((((16 as u64)) as i32)) as u32);
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((1 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((2 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((14 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*((((&raw const (vendor_attr_policy))) as *const nla_policy)).wrapping_offset(((15 as i32)) as isize))).len) as i32))) as u32)); data_len = __nv; __nv };
    return data_len;
}

// source line 2573
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_nan_ndi_session_end(mut vdev: *mut wlan_objmgr_vdev) {
    let mut data_len: u32 = 0 as u32;
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut os_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut state: i32 = 0 as i32;
    let mut index: u32 = 0 as u32;
    '__lbl_failure: {
        pdev = wlan_vdev_get_pdev(vdev);
        os_priv = wlan_pdev_get_ospriv(pdev);
        index = (((26 as i32)) as u32);
        state = ucfg_nan_get_ndi_state(vdev);
        if ((state) == ((1 as i32))) {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"NDI interface is just created: %u\0".as_ptr()) as *const u8), state);
            return;
        } else {
            if ((((state) != ((2 as i32)))) && (((state) != ((9 as i32))))) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NDI interface deleted: state: %u\0".as_ptr()) as *const u8), ((b"os_if_nan_ndi_session_end\0".as_ptr()) as *const u8), state);
                return;
            }
        }
        data_len = osif_ndp_get_ndi_delete_rsp_len();
        vendor_event = cfg80211_vendor_event_alloc((*(os_priv)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev), ((data_len) as i32), ((index) as i32), (3264 as u32));
        if (!(!(vendor_event).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"os_if_nan_ndi_session_end\0".as_ptr()) as *const u8));
            return;
        }
        if (nla_put_u32(vendor_event, (1 as i32), (((2 as i32)) as u32))) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VENDOR_ATTR_NDP_SUBCMD put fail\0".as_ptr()) as *const u8), ((b"os_if_nan_ndi_session_end\0".as_ptr()) as *const u8));
            break '__lbl_failure;
        }
        if (nla_put_u16(vendor_event, (2 as i32), ucfg_nan_get_ndp_delete_transaction_id(vdev))) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VENDOR_ATTR_NDP_TRANSACTION_ID put fail\0".as_ptr()) as *const u8), ((b"os_if_nan_ndi_session_end\0".as_ptr()) as *const u8));
            break '__lbl_failure;
        }
        if (nla_put_u32(vendor_event, (14 as i32), ucfg_nan_get_ndi_delete_rsp_status(vdev))) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VENDOR_ATTR_NDP_DRV_RETURN_TYPE put fail\0".as_ptr()) as *const u8), ((b"os_if_nan_ndi_session_end\0".as_ptr()) as *const u8));
            break '__lbl_failure;
        }
        if (nla_put_u32(vendor_event, (15 as i32), ucfg_nan_get_ndi_delete_rsp_reason(vdev))) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VENDOR_ATTR_NDP_DRV_RETURN_VALUE put fail\0".as_ptr()) as *const u8), ((b"os_if_nan_ndi_session_end\0".as_ptr()) as *const u8));
            break '__lbl_failure;
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"delete transaction id: %u, status code: %u reason: %u\0".as_ptr()) as *const u8), ((ucfg_nan_get_ndp_delete_transaction_id(vdev)) as i32), ucfg_nan_get_ndi_delete_rsp_status(vdev), ucfg_nan_get_ndi_delete_rsp_reason(vdev));
        ucfg_nan_set_ndp_delete_transaction_id(vdev, (0 as u16));
        __ucfg_nan_set_ndi_state(vdev, (3 as i32), ((b"os_if_nan_ndi_session_end\0".as_ptr()) as *const u8));
        ucfg_ndi_remove_entry_from_policy_mgr(vdev);
        cfg80211_vendor_event(vendor_event, (3264 as u32));
        return;
    } // label: failure
    kfree_skb(vendor_event);
}

// source line 2671
unsafe extern "C" fn os_if_nan_handle_sr_nan_concurrency(mut nan_evt: *mut nan_event_params) {
    let mut nan_sr_conc_callback: Option<unsafe extern "C" fn(*mut nan_event_params)> = (Option::<unsafe extern "C" fn(*mut nan_event_params)>::None);
    let mut psoc_obj: *mut nan_psoc_priv_obj = nan_get_psoc_priv_obj((*(nan_evt)).psoc);
    if (!(!(psoc_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"os_if_nan_handle_sr_nan_concurrency\0".as_ptr()) as *const u8));
        return;
    }
    nan_sr_conc_callback = ((*(psoc_obj)).cb_obj).nan_sr_concurrency_update;
    if (nan_sr_conc_callback).is_some() {
        ((nan_sr_conc_callback).unwrap_unchecked())(nan_evt);
    }
}

// source line 2699
unsafe extern "C" fn os_if_nan_discovery_event_handler(mut nan_evt: *mut nan_event_params) {
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut os_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut index: u32 = 0 as u32;
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_fail: {
        index = (((1 as i32)) as u32);
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        pdev = wlan_objmgr_get_pdev_by_id((*(nan_evt)).psoc, (0 as u8), (((20 as i32)) as u32));
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"os_if_nan_discovery_event_handler\0".as_ptr()) as *const u8));
            return;
        }
        os_if_nan_handle_sr_nan_concurrency(nan_evt);
        os_priv = wlan_pdev_get_ospriv(pdev);
        if (!(!(os_priv).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  pdev osif priv is null\0".as_ptr()) as *const u8), ((b"os_if_nan_discovery_event_handler\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, (*(nan_evt)).vdev_id, (((20 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"os_if_nan_discovery_event_handler\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        osif_priv = wlan_vdev_get_ospriv(vdev);
        if (!(!(osif_priv).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: osif_priv is null\0".as_ptr()) as *const u8), ((b"os_if_nan_discovery_event_handler\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        wdev = (*(osif_priv)).wdev;
        if (!(!(wdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wireless dev is null\0".as_ptr()) as *const u8), ((b"os_if_nan_discovery_event_handler\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        vendor_event = cfg80211_vendor_event_alloc((*(os_priv)).wiphy, wdev, (((((*(nan_evt)).buf_len).wrapping_add((((((16 as u64)) as i32)) as u32)))) as i32), ((index) as i32), (3264 as u32));
        if (!(!(vendor_event).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"os_if_nan_discovery_event_handler\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (nla_put(vendor_event, (2 as i32), (((*(nan_evt)).buf_len) as i32), (((((&raw mut (*(nan_evt)).buf)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR_NAN put failed\0".as_ptr()) as *const u8), ((b"os_if_nan_discovery_event_handler\0".as_ptr()) as *const u8));
            kfree_skb(vendor_event);
            break '__lbl_fail;
        }
        cfg80211_vendor_event(vendor_event, (3264 as u32));
    } // label: fail
    if !(vdev).is_null() {
        wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
    }
    wlan_objmgr_pdev_release_ref(pdev, (((20 as i32)) as u32));
}

// source line 2770
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_nan_register_hdd_callbacks(mut psoc: *mut wlan_objmgr_psoc, mut cb_obj: *mut nan_callbacks) -> i32 {
    (*(cb_obj)).os_if_ndp_event_handler = Some(os_if_nan_datapath_event_handler);
    (*(cb_obj)).os_if_nan_event_handler = Some(os_if_nan_discovery_event_handler);
    return ucfg_nan_register_hdd_callbacks(psoc, cb_obj);
}

// source line 2778
unsafe extern "C" fn os_if_nan_generic_req(mut psoc: *mut wlan_objmgr_psoc, mut tb: *mut *mut nlattr) -> i32 {
    let mut nan_req: *mut nan_generic_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_generic_req);
    let mut buf_len: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    buf_len = ((nla_len((((*(tb).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as u32);
    nan_req = ((__qdf_mem_malloc((((24u64)).wrapping_add(((buf_len) as u64))), ((b"os_if_nan_generic_req\0".as_ptr()) as *const u8), (((2787 as i32)) as u32))) as *mut nan_generic_req);
    if (!(!(nan_req).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    qdf_mem_zero(((nan_req) as *mut core::ffi::c_void), (((((24u64)).wrapping_add(((buf_len) as u64)))) as u32));
    (*(nan_req)).psoc = psoc;
    ((*(nan_req)).params).request_data_len = ((buf_len) as u16);
    nla_memcpy((((((&raw mut ((*(nan_req)).params).request_data)) as *mut u8)) as *mut core::ffi::c_void), (((*(tb).wrapping_offset(((1 as i32)) as isize))) as *const nlattr), ((buf_len) as i32));
    status = ucfg_nan_discovery_req(((nan_req) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) == (status)) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Successfully sent a NAN request\0".as_ptr()) as *const u8));
    } else {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to send a NAN request\0".as_ptr()) as *const u8), ((b"os_if_nan_generic_req\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((nan_req) as *mut core::ffi::c_void));
    return qdf_status_to_os_return(status);
}

// source line 2808
unsafe extern "C" fn os_if_process_nan_disable_req(mut psoc: *mut wlan_objmgr_psoc, mut tb: *mut *mut nlattr) -> i32 {
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut data_len: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    data = ((nla_data((((*(tb).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as *mut u8);
    data_len = ((nla_len((((*(tb).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as u32);
    status = ucfg_nan_cache_disable_req_info(psoc, (((1 as i32)) as u8));
    if (((0 as u32)) == (status)) {
        status = ucfg_disable_nan_discovery(psoc, data, data_len);
    }
    return qdf_status_to_os_return(status);
}

// source line 2825
unsafe extern "C" fn os_if_process_nan_enable_req(mut pdev: *mut wlan_objmgr_pdev, mut tb: *mut *mut nlattr, mut vdev_id: u8) -> i32 {
    let mut chan_freq_2g: u32 = 0 as u32;
    let mut chan_freq_5g: u32 = (0 as u32);
    let mut buf_len: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut fine_time_meas_cap: u32 = 0 as u32;
    let mut nan_req: *mut nan_enable_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_enable_req);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(!((*(tb).wrapping_offset(((3 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN Social channel for 2.4Gz is unavailable!\0".as_ptr()) as *const u8), ((b"os_if_process_nan_enable_req\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    chan_freq_2g = nla_get_u32((((*(tb).wrapping_offset(((3 as i32)) as isize))) as *const nlattr));
    if !((*(tb).wrapping_offset(((4 as i32)) as isize))).is_null() {
        chan_freq_5g = nla_get_u32((((*(tb).wrapping_offset(((4 as i32)) as isize))) as *const nlattr));
    }
    if (!(ucfg_is_nan_enable_allowed(psoc, chan_freq_2g, vdev_id))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN Enable not allowed at this moment for channel %d\0".as_ptr()) as *const u8), ((b"os_if_process_nan_enable_req\0".as_ptr()) as *const u8), chan_freq_2g);
        return ((22 as i32)).wrapping_neg();
    }
    buf_len = ((nla_len((((*(tb).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as u32);
    nan_req = ((__qdf_mem_malloc((((40u64)).wrapping_add(((buf_len) as u64))), ((b"os_if_process_nan_enable_req\0".as_ptr()) as *const u8), (((2855 as i32)) as u32))) as *mut nan_enable_req);
    if (!(!(nan_req).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(nan_req)).social_chan_2g_freq = chan_freq_2g;
    if (chan_freq_5g) != 0 {
        (*(nan_req)).social_chan_5g_freq = chan_freq_5g;
    }
    (*(nan_req)).psoc = psoc;
    (*(nan_req)).pdev = pdev;
    ((*(nan_req)).params).request_data_len = ((buf_len) as u16);
    ucfg_mlme_get_fine_time_meas_cap(psoc, (((&raw mut (fine_time_meas_cap))) as *mut u32));
    ((*(nan_req)).params).rtt_cap = fine_time_meas_cap;
    ((*(nan_req)).params).disable_6g_nan = ucfg_get_disable_6g_nan(psoc);
    nla_memcpy((((((&raw mut ((*(nan_req)).params).request_data)) as *mut u8)) as *mut core::ffi::c_void), (((*(tb).wrapping_offset(((1 as i32)) as isize))) as *const nlattr), ((buf_len) as i32));
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Sending NAN Enable Req. NAN Ch Freq: %d %d\0".as_ptr()) as *const u8), (*(nan_req)).social_chan_2g_freq, (*(nan_req)).social_chan_5g_freq);
    status = ucfg_nan_discovery_req(((nan_req) as *mut core::ffi::c_void), (((1 as i32)) as u32));
    if (((0 as u32)) == (status)) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Successfully sent NAN Enable request\0".as_ptr()) as *const u8));
        os_if_cstats_log_nan_disc_enable_req_evt(vdev_id, nan_req);
    } else {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to send NAN Enable request\0".as_ptr()) as *const u8), ((b"os_if_process_nan_enable_req\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((nan_req) as *mut core::ffi::c_void));
    return qdf_status_to_os_return(status);
}

// source line 2888
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_process_nan_req(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut nan_subcmd: u32 = 0 as u32;
    let mut tb: [*mut nlattr; 5] = core::mem::zeroed::<[*mut nlattr; 5]>();
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (4 as i32), ((data) as *const nlattr), data_len, (((&raw const (nan_attr_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid NAN vendor command attributes\0".as_ptr()) as *const u8), ((b"os_if_process_nan_req\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN cmd data missing!\0".as_ptr()) as *const u8), ((b"os_if_process_nan_req\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((((ucfg_is_nan_dbs_supported(psoc)) as i32)) != 0) || ((((ucfg_is_nan_conc_control_supported(psoc)) as i32)) != 0)))) {
        policy_mgr_check_and_stop_opportunistic_timer(psoc, vdev_id);
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null())) {
        return os_if_nan_generic_req(psoc, (((&raw mut (tb))) as *mut *mut nlattr));
    }
    nan_subcmd = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr));
    match ((nan_subcmd) as i128) {
        1 => '__kf_sw_1: {
            return os_if_process_nan_enable_req(pdev, (((&raw mut (tb))) as *mut *mut nlattr), vdev_id);
        },
        2 => '__kf_sw_1: {
            os_if_cstats_log_disable_nan_disc_evt(pdev, vdev_id);
            return os_if_process_nan_disable_req(psoc, (((&raw mut (tb))) as *mut *mut nlattr));
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unrecognized NAN subcmd type(%d)\0".as_ptr()) as *const u8), ((b"os_if_process_nan_req\0".as_ptr()) as *const u8), nan_subcmd);
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 2940
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_cstats_log_ndp_initiator_req_evt(mut req: *mut nan_datapath_initiator_req) {
    let mut stat: cstats_nan_ndp_initiator_req = { let mut __init: cstats_nan_ndp_initiator_req = core::mem::zeroed();
__init };
    let mut vdev: *mut wlan_objmgr_vdev = (*(req)).vdev;
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((37 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((36 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).transaction_id)) as *mut u16, (((*(req)).transaction_id) as u16));
    core::ptr::write_unaligned(((&raw mut (stat).channel)) as *mut u16, (((*(req)).channel) as u16));
    core::ptr::write_unaligned(((&raw mut (stat).channel_cfg)) as *mut u32, (*(req)).channel_cfg);
    core::ptr::write_unaligned(((&raw mut (stat).service_instance_id)) as *mut u16, (((*(req)).service_instance_id) as u16));
    {
        (*((((&raw mut (stat).self_ndi_mac_addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((*(req)).self_ndi_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (stat).self_ndi_mac_addr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*(req)).self_ndi_mac_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (stat).self_ndi_mac_addr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((*(req)).self_ndi_mac_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
        (*((((&raw mut (stat).self_ndi_mac_addr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut ((*(req)).self_ndi_mac_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize));
    }
    {
        (*((((&raw mut (stat).peer_discovery_mac_addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((*(req)).peer_discovery_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (stat).peer_discovery_mac_addr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*(req)).peer_discovery_mac_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (stat).peer_discovery_mac_addr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((*(req)).peer_discovery_mac_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
        (*((((&raw mut (stat).peer_discovery_mac_addr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut ((*(req)).peer_discovery_mac_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize));
    }
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_nan_ndp_initiator_req)) as *mut core::ffi::c_void), (((40u64)) as u32));
}

// source line 2968
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_cstats_log_ndp_responder_req_evt(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut nan_datapath_responder_req) {
    let mut stat: cstats_nan_ndp_responder_req = { let mut __init: cstats_nan_ndp_responder_req = core::mem::zeroed();
__init };
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((39 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((27 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).transaction_id)) as *mut u16, (((*(req)).transaction_id) as u16));
    core::ptr::write_unaligned(((&raw mut (stat).ndp_instance_id)) as *mut u16, (((*(req)).ndp_instance_id) as u16));
    core::ptr::write_unaligned(((&raw mut (stat).ndp_rsp)) as *mut u8, (((*(req)).ndp_rsp) as u8));
    core::ptr::write_unaligned(((&raw mut (stat).ncs_sk_type)) as *mut u32, (*(req)).ncs_sk_type);
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_nan_ndp_responder_req)) as *mut core::ffi::c_void), (((31u64)) as u32));
}

// source line 2989
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_cstats_log_ndp_end_req_evt(mut vdev: *mut wlan_objmgr_vdev, mut rq: *mut nan_datapath_end_req) {
    let mut stat: cstats_nan_ndp_end_req = { let mut __init: cstats_nan_ndp_end_req = core::mem::zeroed();
__init };
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((41 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((21 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).transaction_id)) as *mut u16, (((*(rq)).transaction_id) as u16));
    core::ptr::write_unaligned(((&raw mut (stat).num_ndp_instances)) as *mut u8, (((*(rq)).num_ndp_instances) as u8));
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_nan_ndp_end_req)) as *mut core::ffi::c_void), (((25u64)) as u32));
}

// source line 3008
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_cstats_log_ndp_initiator_resp_evt(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut nan_datapath_initiator_rsp) {
    let mut stat: cstats_nan_ndp_initiator_resp = { let mut __init: cstats_nan_ndp_initiator_resp = core::mem::zeroed();
__init };
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((38 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((24 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).status)) as *mut u8, (((*(rsp)).status) as u8));
    core::ptr::write_unaligned(((&raw mut (stat).reason)) as *mut u8, (((*(rsp)).reason) as u8));
    core::ptr::write_unaligned(((&raw mut (stat).transaction_id)) as *mut u16, (((*(rsp)).transaction_id) as u16));
    core::ptr::write_unaligned(((&raw mut (stat).service_instance_id)) as *mut u16, (((*(rsp)).ndp_instance_id) as u16));
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_nan_ndp_initiator_resp)) as *mut core::ffi::c_void), (((28u64)) as u32));
}

// source line 3030
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_cstats_log_ndp_responder_resp_evt(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut nan_datapath_responder_rsp) {
    let mut stat: cstats_nan_ndp_responder_resp = { let mut __init: cstats_nan_ndp_responder_resp = core::mem::zeroed();
__init };
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((40 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((34 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).status)) as *mut u8, (((*(rsp)).status) as u8));
    core::ptr::write_unaligned(((&raw mut (stat).reason)) as *mut u8, (((*(rsp)).reason) as u8));
    core::ptr::write_unaligned(((&raw mut (stat).transaction_id)) as *mut u16, (((*(rsp)).transaction_id) as u16));
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_nan_ndp_responder_resp)) as *mut core::ffi::c_void), (((26u64)) as u32));
}

// source line 3052
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_cstats_log_ndp_indication_evt(mut vdev: *mut wlan_objmgr_vdev, mut evt: *mut nan_datapath_indication_event) {
    let mut stat: cstats_nan_ndp_ind = { let mut __init: cstats_nan_ndp_ind = core::mem::zeroed();
__init };
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((44 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((32 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).ndp_instance_id)) as *mut u16, (((*(evt)).ndp_instance_id) as u16));
    core::ptr::write_unaligned(((&raw mut (stat).service_instance_id)) as *mut u32, (*(evt)).service_instance_id);
    {
        (*((((&raw mut (stat).peer_mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((*(evt)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (stat).peer_mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*(evt)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (stat).peer_mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((*(evt)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
        (*((((&raw mut (stat).peer_mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut ((*(evt)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize));
    }
    {
        (*((((&raw mut (stat).peer_discovery_mac_addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((*(evt)).peer_discovery_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (stat).peer_discovery_mac_addr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*(evt)).peer_discovery_mac_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (stat).peer_discovery_mac_addr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((*(evt)).peer_discovery_mac_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
        (*((((&raw mut (stat).peer_discovery_mac_addr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut ((*(evt)).peer_discovery_mac_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize));
    }
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_nan_ndp_ind)) as *mut core::ffi::c_void), (((36u64)) as u32));
}

// source line 3074
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_cstats_log_ndp_confirm_evt(mut vdev: *mut wlan_objmgr_vdev, mut nc: *mut nan_datapath_confirm_event) {
    let mut stat: cstats_nan_ndp_confirm_ind = { let mut __init: cstats_nan_ndp_confirm_ind = core::mem::zeroed();
__init };
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((43 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((29 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).instance_id)) as *mut u32, (*(nc)).ndp_instance_id);
    core::ptr::write_unaligned(((&raw mut (stat).rsp_code)) as *mut u8, (((*(nc)).rsp_code) as u8));
    core::ptr::write_unaligned(((&raw mut (stat).reason_code)) as *mut u16, (((*(nc)).reason_code) as u16));
    {
        (*((((&raw mut (stat).peer_addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((*(nc)).peer_ndi_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (stat).peer_addr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*(nc)).peer_ndi_mac_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (stat).peer_addr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((*(nc)).peer_ndi_mac_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
        (*((((&raw mut (stat).peer_addr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut ((*(nc)).peer_ndi_mac_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize));
    }
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_nan_ndp_confirm_ind)) as *mut core::ffi::c_void), (((33u64)) as u32));
}

// source line 3096
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_cstats_log_ndp_end_rsp_evt(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut nan_datapath_end_rsp_event) {
    let mut stat: cstats_nan_ndp_end_resp = { let mut __init: cstats_nan_ndp_end_resp = core::mem::zeroed();
__init };
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((42 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((22 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).status)) as *mut u8, (((*(rsp)).status) as u8));
    core::ptr::write_unaligned(((&raw mut (stat).reason)) as *mut u8, (((*(rsp)).reason) as u8));
    core::ptr::write_unaligned(((&raw mut (stat).transaction_id)) as *mut u16, (((*(rsp)).transaction_id) as u16));
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_nan_ndp_end_resp)) as *mut core::ffi::c_void), (((26u64)) as u32));
}

// source line 3116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_cstats_log_ndp_new_peer_evt(mut vdev: *mut wlan_objmgr_vdev, mut peer_ind: *mut nan_datapath_peer_ind) {
    let mut stat: cstats_nan_ndp_new_peer_ind = { let mut __init: cstats_nan_ndp_new_peer_ind = core::mem::zeroed();
__init };
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((45 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((24 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).sta_id)) as *mut u16, (*(peer_ind)).sta_id);
    {
        (*((((&raw mut (stat).peer_mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((*(peer_ind)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (stat).peer_mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*(peer_ind)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (stat).peer_mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((*(peer_ind)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
        (*((((&raw mut (stat).peer_mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut ((*(peer_ind)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize));
    }
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_nan_ndp_new_peer_ind)) as *mut core::ffi::c_void), (((28u64)) as u32));
}

// source line 3136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_cstats_log_ndi_delete_resp_evt(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut nan_datapath_inf_delete_rsp) {
    let mut stat: cstats_nan_ndi_delete_resp = { let mut __init: cstats_nan_ndi_delete_resp = core::mem::zeroed();
__init };
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((36 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((22 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).status)) as *mut u8, (((*(rsp)).status) as u8));
    core::ptr::write_unaligned(((&raw mut (stat).reason)) as *mut u8, (((*(rsp)).reason) as u8));
    core::ptr::write_unaligned(((&raw mut (stat).transaction_id)) as *mut u16, ucfg_nan_get_ndp_delete_transaction_id(vdev));
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_nan_ndi_delete_resp)) as *mut core::ffi::c_void), (((26u64)) as u32));
}

// source line 3157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_cstats_log_nan_disc_enable_req_evt(mut vdev_id: u8, mut nan_req: *mut nan_enable_req) {
    let mut stat: cstats_nan_disc_enable = { let mut __init: cstats_nan_disc_enable = core::mem::zeroed();
__init };
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_pdev((*(nan_req)).pdev, vdev_id, (((20 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"os_if_cstats_log_nan_disc_enable_req_evt\0".as_ptr()) as *const u8));
        return;
    }
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((29 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((27 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).social_chan_2g_freq)) as *mut u16, (((*(nan_req)).social_chan_2g_freq) as u16));
    core::ptr::write_unaligned(((&raw mut (stat).social_chan_5g_freq)) as *mut u16, (((*(nan_req)).social_chan_5g_freq) as u16));
    core::ptr::write_unaligned(((&raw mut (stat).rtt_cap)) as *mut u32, ((*(nan_req)).params).rtt_cap);
    core::ptr::write_unaligned(((&raw mut (stat).disable_6g_nan)) as *mut u8, ((((*(nan_req)).params).disable_6g_nan) as u8));
    wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_nan_disc_enable)) as *mut core::ffi::c_void), (((31u64)) as u32));
}

// source line 3190
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_cstats_log_disable_nan_disc_evt(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) {
    let mut stat: cstats_nan_disc_disable_req = { let mut __init: cstats_nan_disc_disable_req = core::mem::zeroed();
__init };
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((20 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"os_if_cstats_log_disable_nan_disc_evt\0".as_ptr()) as *const u8));
        return;
    }
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((31 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((20 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).disable_2g_discovery)) as *mut u8, (((1 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (stat).disable_5g_discovery)) as *mut u8, (((1 as i32)) as u8));
    wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_nan_disc_disable_req)) as *mut core::ffi::c_void), (((24u64)) as u32));
}

