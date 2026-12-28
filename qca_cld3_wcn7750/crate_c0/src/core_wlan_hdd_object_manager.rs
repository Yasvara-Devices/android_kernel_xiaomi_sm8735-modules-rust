// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_object_manager
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_object_manager.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 31
unsafe extern "C" fn hdd_init_pdev_os_priv(mut hdd_ctx: *mut hdd_context, mut os_priv: *mut pdev_osif_priv) {
    wlan_cfg80211_scan_priv_init((*(hdd_ctx)).pdev);
    os_if_spectral_netlink_init((*(hdd_ctx)).pdev);
}

// source line 39
unsafe extern "C" fn hdd_deinit_pdev_os_priv(mut pdev: *mut wlan_objmgr_pdev) {
    os_if_spectral_netlink_deinit(pdev);
    wlan_cfg80211_scan_priv_deinit(pdev);
}

// source line 44
unsafe extern "C" fn hdd_init_psoc_qdf_ctx(mut psoc: *mut wlan_objmgr_psoc) {
    let mut qdf_ctx: *mut __qdf_device = ((__cds_get_context((((64 as i32)) as u32), ((b"hdd_init_psoc_qdf_ctx\0".as_ptr()) as *const u8))) as *mut __qdf_device);
    if (!(!(qdf_ctx).is_null())) {
        return;
    }
    wlan_psoc_set_qdf_dev(psoc, qdf_ctx);
}

// source line 55
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_objmgr_create_and_store_psoc(mut hdd_ctx: *mut hdd_context, mut psoc_id: u8) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    '__lbl_psoc_destroy: {
        psoc = wlan_objmgr_psoc_obj_create(((psoc_id) as u32), (((1 as i32)) as u32));
        if (!(!(psoc).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        status = wlan_objmgr_psoc_try_get_ref(psoc, (((5 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to acquire psoc ref; status:%d\0".as_ptr()) as *const u8), ((b"hdd_objmgr_create_and_store_psoc\0".as_ptr()) as *const u8), status);
            {
                {
                }
            }
            break '__lbl_psoc_destroy;
        }
        hdd_init_psoc_qdf_ctx(psoc);
        (*(hdd_ctx)).psoc = psoc;
        return (0 as i32);
    } // label: psoc_destroy
    wlan_objmgr_psoc_obj_delete(psoc);
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 83
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_objmgr_release_and_destroy_psoc(mut hdd_ctx: *mut hdd_context) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (*(hdd_ctx)).psoc;
    (*(hdd_ctx)).psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    {
        if (!(!(psoc).is_null())) {
        }
    }
    if (!(!(psoc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    wlan_objmgr_print_ref_all_objects_per_psoc(psoc);
    status = wlan_objmgr_psoc_obj_delete(psoc);
    wlan_objmgr_psoc_release_ref(psoc, (((5 as i32)) as u32));
    return qdf_status_to_os_return(status);
}

// source line 102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_objmgr_update_tgt_max_vdev_psoc(mut hdd_ctx: *mut hdd_context, mut max_vdev: u8) {
    let mut psoc: *mut wlan_objmgr_psoc = (*(hdd_ctx)).psoc;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Psoc NULL\0".as_ptr()) as *const u8), ((b"hdd_objmgr_update_tgt_max_vdev_psoc\0".as_ptr()) as *const u8));
        return;
    }
    wlan_psoc_set_max_vdev_count(psoc, ((max_vdev) as u16));
}

// source line 115
unsafe extern "C" fn hdd_check_internal_netdev_state(mut netdev: *mut net_device) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    if (!(!(netdev).is_null())) {
        return (0 as i32);
    }
    adapter = ((netdev_priv(((netdev) as *const net_device))) as *mut hdd_adapter);
    if (!(!(adapter).is_null())) {
        return (0 as i32);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"netdev name %s, netdev flags 0x%x, event_flags %lu\0".as_ptr()) as *const u8), (((&raw mut (*(netdev)).name)) as *mut u8), (*(netdev)).flags, (*(adapter)).event_flags);
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as *const u64))) as i32) })) != 0) && (((((*(netdev)).flags) & ((((1 as i32)) as u32)))) != 0)) {
        return (1 as i32);
    } else {
        return (0 as i32);
    }
    0 as i32
}

// source line 135
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_objmgr_create_and_store_pdev(mut hdd_ctx: *mut hdd_context) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut r#priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut reg_cap_ptr: *mut wlan_psoc_host_hal_reg_capabilities_ext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_hal_reg_capabilities_ext);
    let mut low_2ghz_chan: u32 = 0 as u32;
    let mut high_2ghz_chan: u32 = 0 as u32;
    let mut low_5ghz_chan: u32 = 0 as u32;
    let mut high_5ghz_chan: u32 = 0 as u32;
    '__lbl_free_priv: {
        '__lbl_pdev_destroy: {
            psoc = (*(hdd_ctx)).psoc;
            low_2ghz_chan = (0 as u32);
            high_2ghz_chan = (0 as u32);
            low_5ghz_chan = (0 as u32);
            high_5ghz_chan = (0 as u32);
            if (!(!(psoc).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Psoc NULL\0".as_ptr()) as *const u8), ((b"hdd_objmgr_create_and_store_pdev\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            r#priv = ((__qdf_mem_malloc((40u64), ((b"hdd_objmgr_create_and_store_pdev\0".as_ptr()) as *const u8), (((152 as i32)) as u32))) as *mut pdev_osif_priv);
            if (!(!(r#priv).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            reg_cap_ptr = ucfg_reg_get_hal_reg_cap(psoc);
            if (!(!(reg_cap_ptr).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get reg capability\0".as_ptr()) as *const u8), ((b"hdd_objmgr_create_and_store_pdev\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_free_priv;
            }
            ucfg_mlme_get_phy_max_freq_range(psoc, (((&raw mut (low_2ghz_chan))) as *mut u32), (((&raw mut (high_2ghz_chan))) as *mut u32), (((&raw mut (low_5ghz_chan))) as *mut u32), (((&raw mut (high_5ghz_chan))) as *mut u32));
            (*(reg_cap_ptr)).phy_id = (0 as u32);
            (*(reg_cap_ptr)).low_2ghz_chan = low_2ghz_chan;
            (*(reg_cap_ptr)).high_2ghz_chan = high_2ghz_chan;
            (*(reg_cap_ptr)).low_5ghz_chan = low_5ghz_chan;
            (*(reg_cap_ptr)).high_5ghz_chan = high_5ghz_chan;
            __qdf_trace_noop((((51 as i32)) as u32), ((b"pdev freq range %d %d %d %d\0".as_ptr()) as *const u8), (*(reg_cap_ptr)).low_2ghz_chan, (*(reg_cap_ptr)).high_2ghz_chan, (*(reg_cap_ptr)).low_5ghz_chan, (*(reg_cap_ptr)).high_5ghz_chan);
            (*(r#priv)).osif_check_netdev_state = Some(hdd_check_internal_netdev_state);
            (*(r#priv)).wiphy = (*(hdd_ctx)).wiphy;
            (*(r#priv)).legacy_osif_priv = ((hdd_ctx) as *mut core::ffi::c_void);
            pdev = wlan_objmgr_pdev_obj_create(psoc, r#priv);
            if (!(!(pdev).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev obj create failed\0".as_ptr()) as *const u8), ((b"hdd_objmgr_create_and_store_pdev\0".as_ptr()) as *const u8));
                status = (((2 as i32)) as u32);
                break '__lbl_free_priv;
            }
            status = wlan_objmgr_pdev_try_get_ref(pdev, (((5 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to acquire pdev ref; status:%d\0".as_ptr()) as *const u8), ((b"hdd_objmgr_create_and_store_pdev\0".as_ptr()) as *const u8), status);
                {
                    {
                    }
                }
                break '__lbl_pdev_destroy;
            }
            status = target_if_alloc_pdev_tgt_info(pdev);
            if ((status) != ((0 as u32))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev tgt info alloc failed\0".as_ptr()) as *const u8), ((b"hdd_objmgr_create_and_store_pdev\0".as_ptr()) as *const u8));
                break '__lbl_pdev_destroy;
            }
            (*(hdd_ctx)).pdev = pdev;
            sme_store_pdev((*(hdd_ctx)).mac_handle, (*(hdd_ctx)).pdev);
            hdd_init_pdev_os_priv(hdd_ctx, r#priv);
            return (0 as i32);
        } // label: pdev_destroy
        wlan_objmgr_pdev_obj_delete(pdev);
    } // label: free_priv
    __qdf_mem_free(((r#priv) as *mut core::ffi::c_void));
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_objmgr_release_and_destroy_pdev(mut hdd_ctx: *mut hdd_context) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (*(hdd_ctx)).pdev;
    let mut osif_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    (*(hdd_ctx)).pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    {
        if (!(!(pdev).is_null())) {
        }
    }
    if (!(!(pdev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    target_if_free_pdev_tgt_info(pdev);
    hdd_deinit_pdev_os_priv(pdev);
    osif_priv = wlan_pdev_get_ospriv(pdev);
    wlan_pdev_reset_ospriv(pdev);
    __qdf_mem_free(((osif_priv) as *mut core::ffi::c_void));
    status = wlan_objmgr_pdev_obj_delete(pdev);
    wlan_objmgr_pdev_release_ref(pdev, (((5 as i32)) as u32));
    return qdf_status_to_os_return(status);
}

// source line 237
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_objmgr_set_peer_mlme_auth_state(mut vdev: *mut wlan_objmgr_vdev, mut is_authenticated: bool) -> i32 {
    let mut peer: *mut wlan_objmgr_peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((6 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"hdd_objmgr_set_peer_mlme_auth_state\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wlan_peer_obj_lock(peer);
    wlan_peer_mlme_set_auth_state(peer, is_authenticated);
    wlan_peer_obj_unlock(peer);
    wlan_objmgr_peer_release_ref(peer, (((6 as i32)) as u32));
    return (0 as i32);
}

// source line 256
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_objmgr_set_peer_mlme_state(mut vdev: *mut wlan_objmgr_vdev, mut peer_state: u32) -> i32 {
    let mut peer: *mut wlan_objmgr_peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((6 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"hdd_objmgr_set_peer_mlme_state\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wlan_peer_obj_lock(peer);
    wlan_peer_mlme_set_state(peer, (((4 as i32)) as u32));
    wlan_peer_obj_unlock(peer);
    wlan_objmgr_peer_release_ref(peer, (((6 as i32)) as u32));
    return (0 as i32);
}

// source line 301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __hdd_objmgr_get_vdev_by_user(mut link_info: *mut wlan_hdd_link_info, mut id: u32, mut func: *const u8) -> *mut wlan_objmgr_vdev {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    qdf_spin_lock_bh((((&raw mut (*(link_info)).vdev_lock)) as *mut qdf_spinlock), ((b"__hdd_objmgr_get_vdev_by_user\0".as_ptr()) as *const u8));
    vdev = (*(link_info)).vdev;
    if !(vdev).is_null() {
        status = wlan_objmgr_vdev_try_get_ref(vdev, id);
        if (((0 as u32)) != (status)) {
            vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(link_info)).vdev_lock)) as *mut qdf_spinlock));
    if (!(!(vdev).is_null())) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"VDEV is NULL (via %s, id %d)\0".as_ptr()) as *const u8), func, id);
    }
    return vdev;
}

// source line 339
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __hdd_objmgr_put_vdev_by_user(mut vdev: *mut wlan_objmgr_vdev, mut id: u32, mut func: *const u8) {
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL (via %s, id %d)\0".as_ptr()) as *const u8), ((b"__hdd_objmgr_put_vdev_by_user\0".as_ptr()) as *const u8), func, id);
        return;
    }
    wlan_objmgr_vdev_release_ref(vdev, id);
}

