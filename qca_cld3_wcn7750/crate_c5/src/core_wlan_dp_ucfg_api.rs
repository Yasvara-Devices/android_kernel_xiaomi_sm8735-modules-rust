// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/src/wlan_dp_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 67
#[inline(always)]
unsafe extern "C" fn wlan_dp_set_vdev_direct_link_cfg(mut psoc: *mut wlan_objmgr_psoc, mut dp_intf: *mut wlan_dp_intf) -> u32 {
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut dp_link_next: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut vdev_param: cdp_config_param_t = { let mut __init: cdp_config_param_t = core::mem::zeroed();
__init.cdp_peer_param_nawds = ((0 as i32)) != 0;
__init };
    let mut status: u32 = 0 as u32;
    if (((((*(dp_intf)).device_mode) != ((((1 as i32)) as u32)))) || ((!(!((*((*(dp_intf)).dp_ctx)).dp_direct_link_ctx).is_null())))) {
        return (0 as u32);
    }
    {
        { { { qdf_spin_lock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock), ((b"wlan_dp_set_vdev_direct_link_cfg\0".as_ptr()) as *const u8)); dp_get_front_link_no_lock(dp_intf, (((&raw mut (dp_link))) as *mut *mut wlan_dp_link)) }; dp_get_next_link_no_lock(dp_intf, dp_link, (((&raw mut (dp_link_next))) as *mut *mut wlan_dp_link)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { qdf_spin_lock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock), ((b"wlan_dp_set_vdev_direct_link_cfg\0".as_ptr()) as *const u8)); { let __v: *mut wlan_dp_link = dp_link_next; dp_link = __v; __v } }; dp_get_next_link_no_lock(dp_intf, dp_link, (((&raw mut (dp_link_next))) as *mut *mut wlan_dp_link)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(dp_link).is_null()))))) { break '__kf_loop_1; }
            (vdev_param).cdp_vdev_tx_to_fw = ((*(dp_intf)).direct_link_config).config_set;
            status = cdp_txrx_set_vdev_param(((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t), (*(dp_link)).link_id, (((29 as i32)) as u32), vdev_param);
            if (((0 as u32)) != (status)) {
                break '__kf_loop_1;
            }
        }
    }
    return status;
}

// source line 101
#[inline(always)]
unsafe extern "C" fn wlan_dp_update_vdev_mac_addr(mut dp_ctx: *mut wlan_dp_psoc_context, mut dp_link: *mut wlan_dp_link, mut new_mac_addr: *mut qdf_mac_addr) -> u32 {
    let mut vdev_param: cdp_config_param_t = { let mut __init: cdp_config_param_t = core::mem::zeroed();
__init.cdp_peer_param_nawds = ((0 as i32)) != 0;
__init };
    qdf_mem_copy((((((&raw mut (vdev_param).mac_addr)) as *mut [u8; 6])) as *mut core::ffi::c_void), ((new_mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    return cdp_txrx_set_vdev_param((*(dp_ctx)).cdp_soc, (*(dp_link)).link_id, (((30 as i32)) as u32), vdev_param);
}

// source line 114
unsafe extern "C" fn wlan_dp_register_link_switch_notifier() -> u32 {
    return wlan_mlo_mgr_register_link_switch_notifier((((46 as i32)) as u32), Some(dp_link_switch_notification));
}

// source line 121
unsafe extern "C" fn wlan_dp_unregister_link_switch_notifier() -> u32 {
    return wlan_mlo_mgr_unregister_link_switch_notifier((((46 as i32)) as u32));
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_update_link_mac_addr(mut vdev: *mut wlan_objmgr_vdev, mut new_mac_addr: *mut qdf_mac_addr, mut is_link_switch: bool) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut status: u32 = (0 as u32);
    dp_ctx = dp_get_context();
    dp_link = dp_get_vdev_priv_obj(vdev);
    if (!(is_dp_link_valid(dp_link))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp_link from vdev %pK is invalid\0".as_ptr()) as *const u8), ((b"ucfg_dp_update_link_mac_addr\0".as_ptr()) as *const u8), vdev);
        return (((4 as i32)) as u32);
    }
    qdf_copy_macaddr((((&raw mut (*(dp_link)).mac_addr)) as *mut qdf_mac_addr), ((new_mac_addr) as *const qdf_mac_addr));
    if is_link_switch {
        status = wlan_dp_update_vdev_mac_addr(dp_ctx, dp_link, new_mac_addr);
    }
    return status;
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_update_def_link(mut psoc: *mut wlan_objmgr_psoc, mut intf_mac: *mut qdf_mac_addr, mut vdev: *mut wlan_objmgr_vdev) {
    __wlan_dp_update_def_link(psoc, intf_mac, vdev);
}

// source line 181
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_update_intf_mac(mut psoc: *mut wlan_objmgr_psoc, mut cur_mac: *mut qdf_mac_addr, mut new_mac: *mut qdf_mac_addr, mut vdev: *mut wlan_objmgr_vdev) {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    dp_intf = dp_get_intf_by_macaddr(dp_ctx, cur_mac);
    if (!(!(dp_intf).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP interface not found addr:%pM\0".as_ptr()) as *const u8), ((b"ucfg_dp_update_intf_mac\0".as_ptr()) as *const u8), (((&raw mut (*(cur_mac)).bytes)) as *mut u8));
        {
            {
            }
        }
        return;
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: MAC update from %pM to %pM\0".as_ptr()) as *const u8), ((b"ucfg_dp_update_intf_mac\0".as_ptr()) as *const u8), (((&raw mut (*(cur_mac)).bytes)) as *mut u8), (((&raw mut (*(new_mac)).bytes)) as *mut u8));
    qdf_copy_macaddr((((&raw mut (*(dp_intf)).mac_addr)) as *mut qdf_mac_addr), ((new_mac) as *const qdf_mac_addr));
    dp_link = dp_get_vdev_priv_obj(vdev);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Try def_link update for dp_intf %pK from %pK to %pK (intf %pK id %d)\0".as_ptr()) as *const u8), ((b"ucfg_dp_update_intf_mac\0".as_ptr()) as *const u8), dp_intf, (*(dp_intf)).def_link, dp_link, (if !(dp_link).is_null() { (*(dp_link)).dp_intf } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf) }), (if !(dp_link).is_null() { (((*(dp_link)).link_id) as i32) } else { (255 as i32) }));
    if ((!(dp_link).is_null()) && ((((*(dp_link)).dp_intf) == (dp_intf)))) {
        (*(dp_intf)).def_link = dp_link;
    }
    wlan_dp_set_vdev_direct_link_cfg(psoc, dp_intf);
}

// source line 225
#[inline(always)]
unsafe extern "C" fn wlan_dp_get_dp_intf_id(mut dp_ctx: *mut wlan_dp_psoc_context) -> u8 {
    let mut id: u8 = (0 as u8);
    '__kf_loop_1: while ((((id) as i32)) < ((6 as i32))) {
        if __qdf_test_bit(((id) as u32), (((&raw mut (*(dp_ctx)).wlan_dp_intf_id_map)) as *mut u64)) {
            { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old };
            continue '__kf_loop_1;
        }
        break '__kf_loop_1;
    }
    return id;
}

// source line 241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_create_intf(mut psoc: *mut wlan_objmgr_psoc, mut intf_addr: *mut qdf_mac_addr, mut ndev: *mut net_device) -> u32 {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut id: u8 = 0 as u8;
    dp_ctx = dp_get_context();
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DP interface create addr:%pM\0".as_ptr()) as *const u8), ((b"ucfg_dp_create_intf\0".as_ptr()) as *const u8), (((&raw mut (*(intf_addr)).bytes)) as *mut u8));
    dp_intf = ((__qdf_mem_malloc((3864u64), ((b"ucfg_dp_create_intf\0".as_ptr()) as *const u8), (((254 as i32)) as u32))) as *mut wlan_dp_intf);
    if (!(!(dp_intf).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP intf memory alloc failed addr:%pM\0".as_ptr()) as *const u8), ((b"ucfg_dp_create_intf\0".as_ptr()) as *const u8), (((&raw mut (*(intf_addr)).bytes)) as *mut u8));
        return (((16 as i32)) as u32);
    }
    (*(dp_intf)).def_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    (*(dp_intf)).dp_ctx = dp_ctx;
    (*(dp_intf)).dev = ndev;
    qdf_copy_macaddr((((&raw mut (*(dp_intf)).mac_addr)) as *mut qdf_mac_addr), ((intf_addr) as *const qdf_mac_addr));
    qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"ucfg_dp_create_intf\0".as_ptr()) as *const u8));
    id = wlan_dp_get_dp_intf_id(dp_ctx);
    if ((((id) as i32)) == ((6 as i32))) {
        qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Max dp interface already created\0".as_ptr()) as *const u8), ((b"ucfg_dp_create_intf\0".as_ptr()) as *const u8));
        __qdf_mem_free(((dp_intf) as *mut core::ffi::c_void));
        return (((4 as i32)) as u32);
    }
    (*(dp_intf)).id = id;
    __qdf_set_bit(((id) as u32), (((&raw mut (*(dp_ctx)).wlan_dp_intf_id_map)) as *mut u64));
    (*(dp_intf)).guid = { let __lp = ((&raw mut (*(dp_ctx)).intf_guid)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    (*((((&raw mut (*(dp_ctx)).dp_intf_list)) as *mut *mut wlan_dp_intf)).wrapping_offset((id) as isize)) = dp_intf;
    qdf_list_insert_front((((&raw mut (*(dp_ctx)).intf_list)) as *mut qdf_list_s), (((&raw mut (*(dp_intf)).node)) as *mut list_head));
    qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock));
    qdf_spinlock_create((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock), ((b"ucfg_dp_create_intf\0".as_ptr()) as *const u8), (282 as i32));
    qdf_list_create((((&raw mut (*(dp_intf)).dp_link_list)) as *mut qdf_list_s), (0 as u32));
    dp_periodic_sta_stats_init(dp_intf);
    dp_periodic_sta_stats_mutex_create(dp_intf);
    dp_nud_init_tracking(dp_intf);
    dp_mic_init_work(dp_intf);
    qdf_atomic_init((((&raw mut (*(dp_ctx)).num_latency_critical_clients)) as *mut atomic_t));
    qdf_atomic_init((((&raw mut (*(dp_intf)).gro_disallowed)) as *mut atomic_t));
    dp_softap_hlp_init(dp_intf);
    return (0 as u32);
}

// source line 296
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_destroy_intf(mut psoc: *mut wlan_objmgr_psoc, mut intf_addr: *mut qdf_mac_addr) -> u32 {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DP interface destroy addr:%pM\0".as_ptr()) as *const u8), ((b"ucfg_dp_destroy_intf\0".as_ptr()) as *const u8), (((&raw mut (*(intf_addr)).bytes)) as *mut u8));
    dp_intf = dp_get_intf_by_macaddr(dp_ctx, intf_addr);
    if (!(!(dp_intf).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP interface not found addr:%pM\0".as_ptr()) as *const u8), ((b"ucfg_dp_destroy_intf\0".as_ptr()) as *const u8), (((&raw mut (*(intf_addr)).bytes)) as *mut u8));
        return (((16 as i32)) as u32);
    }
    if (((*(dp_intf)).device_mode) == ((((1 as i32)) as u32))) {
        dp_config_direct_link(dp_intf, ((0 as i32)) != 0, ((0 as i32)) != 0);
    }
    dp_periodic_sta_stats_mutex_destroy(dp_intf);
    dp_nud_deinit_tracking(dp_intf);
    dp_mic_deinit_work(dp_intf);
    qdf_spinlock_destroy((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock));
    qdf_list_destroy((((&raw mut (*(dp_intf)).dp_link_list)) as *mut qdf_list_s));
    qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"ucfg_dp_destroy_intf\0".as_ptr()) as *const u8));
    qdf_list_remove_node((((&raw mut (*(dp_ctx)).intf_list)) as *mut qdf_list_s), (((&raw mut (*(dp_intf)).node)) as *mut list_head));
    __qdf_clear_bit((((*(dp_intf)).id) as u32), (((&raw mut (*(dp_ctx)).wlan_dp_intf_id_map)) as *mut u64));
    (*((((&raw mut (*(dp_ctx)).dp_intf_list)) as *mut *mut wlan_dp_intf)).wrapping_offset(((*(dp_intf)).id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock));
    dp_softap_hlp_deinit(dp_intf);
    __qdf_mem_free(((dp_intf) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 335
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_set_cmn_dp_handle(mut psoc: *mut wlan_objmgr_psoc, mut soc: *mut cdp_soc_t) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut soc_param: cdp_config_param_t = core::mem::zeroed::<cdp_config_param_t>();
    let mut status: u32 = 0 as u32;
    dp_ctx = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP context\0".as_ptr()) as *const u8), ((b"ucfg_dp_set_cmn_dp_handle\0".as_ptr()) as *const u8));
        return;
    }
    (*(dp_ctx)).cdp_soc = soc;
    (soc_param).hal_soc_hdl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    status = cdp_txrx_get_psoc_param((*(dp_ctx)).cdp_soc, (((11 as i32)) as u32), (((&raw mut (soc_param))) as *mut cdp_config_param_t));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to fetch hal soc handle\0".as_ptr()) as *const u8), ((b"ucfg_dp_set_cmn_dp_handle\0".as_ptr()) as *const u8));
        return;
    }
    (*(dp_ctx)).hal_soc = (soc_param).hal_soc_hdl;
}

// source line 362
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_set_hif_handle(mut psoc: *mut wlan_objmgr_psoc, mut hif_handle: *mut hif_opaque_softc) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP context\0".as_ptr()) as *const u8), ((b"ucfg_dp_set_hif_handle\0".as_ptr()) as *const u8));
        return;
    }
    (*(dp_ctx)).hif_handle = hif_handle;
}

// source line 377
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_update_num_rx_rings(mut psoc: *mut wlan_objmgr_psoc) {
    wlan_dp_fb_update_num_rx_rings(psoc);
}

// source line 383
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_fail_destroy_psoc: {
        '__lbl_fail_create_pdev: {
            '__lbl_fail_destroy_pdev: {
                '__lbl_fail_create_vdev: {
                    '__lbl_fail_destroy_vdev: {
                        '__lbl_fail_create_peer: {
                            '__lbl_fail_destroy_peer: {
                                '__lbl_fail_link_switch: {
                                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DP module dispatcher init\0".as_ptr()) as *const u8), ((b"ucfg_dp_init\0".as_ptr()) as *const u8));
                                    if ((dp_allocate_ctx()) != ((0 as u32))) {
                                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP ctx allocation failed\0".as_ptr()) as *const u8), ((b"ucfg_dp_init\0".as_ptr()) as *const u8));
                                        return (((5 as i32)) as u32);
                                    }
                                    status = wlan_objmgr_register_psoc_create_handler((((46 as i32)) as u32), Some(dp_psoc_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register psoc create handler for DP\0".as_ptr()) as *const u8), ((b"ucfg_dp_init\0".as_ptr()) as *const u8));
                                        return status;
                                    }
                                    status = wlan_objmgr_register_psoc_destroy_handler((((46 as i32)) as u32), Some(dp_psoc_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register psoc destroy handler for DP\0".as_ptr()) as *const u8), ((b"ucfg_dp_init\0".as_ptr()) as *const u8));
                                        break '__lbl_fail_destroy_psoc;
                                    }
                                    status = wlan_objmgr_register_pdev_create_handler((((46 as i32)) as u32), Some(dp_pdev_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register pdev create handler for DP\0".as_ptr()) as *const u8), ((b"ucfg_dp_init\0".as_ptr()) as *const u8));
                                        break '__lbl_fail_create_pdev;
                                    }
                                    status = wlan_objmgr_register_pdev_destroy_handler((((46 as i32)) as u32), Some(dp_pdev_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register pdev destroy handler for DP\0".as_ptr()) as *const u8), ((b"ucfg_dp_init\0".as_ptr()) as *const u8));
                                        break '__lbl_fail_destroy_pdev;
                                    }
                                    status = wlan_objmgr_register_vdev_create_handler((((46 as i32)) as u32), Some(dp_vdev_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register vdev create handler\0".as_ptr()) as *const u8), ((b"ucfg_dp_init\0".as_ptr()) as *const u8));
                                        break '__lbl_fail_create_vdev;
                                    }
                                    status = wlan_objmgr_register_vdev_destroy_handler((((46 as i32)) as u32), Some(dp_vdev_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register vdev destroy handler\0".as_ptr()) as *const u8), ((b"ucfg_dp_init\0".as_ptr()) as *const u8));
                                        break '__lbl_fail_destroy_vdev;
                                    }
                                    status = wlan_objmgr_register_peer_create_handler((((46 as i32)) as u32), Some(dp_peer_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_objmgr_register_peer_create_handler failed\0".as_ptr()) as *const u8), ((b"ucfg_dp_init\0".as_ptr()) as *const u8));
                                        break '__lbl_fail_create_peer;
                                    }
                                    status = wlan_objmgr_register_peer_destroy_handler((((46 as i32)) as u32), Some(dp_peer_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_objmgr_register_peer_destroy_handler failed\0".as_ptr()) as *const u8), ((b"ucfg_dp_init\0".as_ptr()) as *const u8));
                                        break '__lbl_fail_destroy_peer;
                                    }
                                    status = wlan_dp_register_link_switch_notifier();
                                    if (((0 as u32)) != (status)) {
                                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_mlomgr_register_link_switch_handler failed\0".as_ptr()) as *const u8), ((b"ucfg_dp_init\0".as_ptr()) as *const u8));
                                        break '__lbl_fail_link_switch;
                                    }
                                    return (0 as u32);
                                } // label: fail_link_switch
                                wlan_objmgr_unregister_peer_destroy_handler((((46 as i32)) as u32), Some(dp_peer_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                            } // label: fail_destroy_peer
                            wlan_objmgr_unregister_peer_create_handler((((46 as i32)) as u32), Some(dp_peer_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        } // label: fail_create_peer
                        wlan_objmgr_unregister_vdev_destroy_handler((((46 as i32)) as u32), Some(dp_vdev_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    } // label: fail_destroy_vdev
                    wlan_objmgr_unregister_vdev_create_handler((((46 as i32)) as u32), Some(dp_vdev_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                } // label: fail_create_vdev
                wlan_objmgr_unregister_pdev_destroy_handler((((46 as i32)) as u32), Some(dp_pdev_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            } // label: fail_destroy_pdev
            wlan_objmgr_unregister_pdev_create_handler((((46 as i32)) as u32), Some(dp_pdev_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        } // label: fail_create_pdev
        wlan_objmgr_unregister_psoc_destroy_handler((((46 as i32)) as u32), Some(dp_psoc_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: fail_destroy_psoc
    wlan_objmgr_unregister_psoc_create_handler((((46 as i32)) as u32), Some(dp_psoc_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    dp_free_ctx();
    return status;
    0 as u32
}

// source line 511
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_deinit() -> u32 {
    let mut status: u32 = 0 as u32;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DP module dispatcher deinit\0".as_ptr()) as *const u8), ((b"ucfg_dp_deinit\0".as_ptr()) as *const u8));
    wlan_dp_unregister_link_switch_notifier();
    status = wlan_objmgr_unregister_peer_destroy_handler((((46 as i32)) as u32), Some(dp_peer_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister DP peer destroy handler: %d\0".as_ptr()) as *const u8), ((b"ucfg_dp_deinit\0".as_ptr()) as *const u8), status);
    }
    status = wlan_objmgr_unregister_peer_create_handler((((46 as i32)) as u32), Some(dp_peer_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister DP peer create handler: %d\0".as_ptr()) as *const u8), ((b"ucfg_dp_deinit\0".as_ptr()) as *const u8), status);
    }
    status = wlan_objmgr_unregister_vdev_destroy_handler((((46 as i32)) as u32), Some(dp_vdev_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister vdev delete handler:%d\0".as_ptr()) as *const u8), ((b"ucfg_dp_deinit\0".as_ptr()) as *const u8), status);
    }
    status = wlan_objmgr_unregister_vdev_create_handler((((46 as i32)) as u32), Some(dp_vdev_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister vdev create handler:%d\0".as_ptr()) as *const u8), ((b"ucfg_dp_deinit\0".as_ptr()) as *const u8), status);
    }
    status = wlan_objmgr_unregister_pdev_destroy_handler((((46 as i32)) as u32), Some(dp_pdev_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister pdev destroy handler:%d\0".as_ptr()) as *const u8), ((b"ucfg_dp_deinit\0".as_ptr()) as *const u8), status);
    }
    status = wlan_objmgr_unregister_pdev_create_handler((((46 as i32)) as u32), Some(dp_pdev_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister pdev create handler:%d\0".as_ptr()) as *const u8), ((b"ucfg_dp_deinit\0".as_ptr()) as *const u8), status);
    }
    status = wlan_objmgr_unregister_psoc_destroy_handler((((46 as i32)) as u32), Some(dp_psoc_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister DP psoc delete handle:%d\0".as_ptr()) as *const u8), ((b"ucfg_dp_deinit\0".as_ptr()) as *const u8), status);
    }
    status = wlan_objmgr_unregister_psoc_create_handler((((46 as i32)) as u32), Some(dp_psoc_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister DP psoc create handle:%d\0".as_ptr()) as *const u8), ((b"ucfg_dp_deinit\0".as_ptr()) as *const u8), status);
    }
    dp_free_ctx();
    return status;
}

// source line 586
unsafe extern "C" fn ucfg_dp_suspend_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_intf_next: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut dp_link_next: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"ucfg_dp_suspend_handler\0".as_ptr()) as *const u8));
    let mut status: u32 = 0 as u32;
    dp_ctx = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP context not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_suspend_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (*(dp_ctx)).enable_dp_rx_threads {
        status = dp_txrx_suspend(((__cds_get_context((((71 as i32)) as u32), ((b"ucfg_dp_suspend_handler\0".as_ptr()) as *const u8))) as *mut cdp_soc_t));
        if ((status) != ((0 as u32))) {
            dp_txrx_resume(((__cds_get_context((((71 as i32)) as u32), ((b"ucfg_dp_suspend_handler\0".as_ptr()) as *const u8))) as *mut cdp_soc_t));
            return status;
        }
    }
    (*(dp_ctx)).is_suspend = ((1 as i32)) != 0;
    cdp_set_tx_pause(((soc) as *mut cdp_soc_t), ((1 as i32)) != 0);
    {
        { { { qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"ucfg_dp_suspend_handler\0".as_ptr()) as *const u8)); dp_get_front_intf_no_lock(dp_ctx, (((&raw mut (dp_intf))) as *mut *mut wlan_dp_intf)) }; dp_get_next_intf_no_lock(dp_ctx, dp_intf, (((&raw mut (dp_intf_next))) as *mut *mut wlan_dp_intf)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"ucfg_dp_suspend_handler\0".as_ptr()) as *const u8)); { let __v: *mut wlan_dp_intf = dp_intf_next; dp_intf = __v; __v } }; dp_get_next_intf_no_lock(dp_ctx, dp_intf, (((&raw mut (dp_intf_next))) as *mut *mut wlan_dp_intf)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(dp_intf).is_null()))))) { break '__kf_loop_1; }
            {
                { { { qdf_spin_lock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock), ((b"ucfg_dp_suspend_handler\0".as_ptr()) as *const u8)); dp_get_front_link_no_lock(dp_intf, (((&raw mut (dp_link))) as *mut *mut wlan_dp_link)) }; dp_get_next_link_no_lock(dp_intf, dp_link, (((&raw mut (dp_link_next))) as *mut *mut wlan_dp_link)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock)) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { { qdf_spin_lock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock), ((b"ucfg_dp_suspend_handler\0".as_ptr()) as *const u8)); { let __v: *mut wlan_dp_link = dp_link_next; dp_link = __v; __v } }; dp_get_next_link_no_lock(dp_intf, dp_link, (((&raw mut (dp_link_next))) as *mut *mut wlan_dp_link)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock)) }; }
                    if !((!((!(!(dp_link).is_null()))))) { break '__kf_loop_2; }
                    { let __lp = ((&raw mut (*(dp_link)).sap_tx_block_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
                    __qdf_trace_noop((((69 as i32)) as u32), ((b"sap_tx_block_mask 0x%x\0".as_ptr()) as *const u8), (*(dp_link)).sap_tx_block_mask);
                }
            }
            (*(dp_intf)).sap_tx_block_mask = ((1 as i32)) != 0;
        }
    }
    return (0 as u32);
}

// source line 630
unsafe extern "C" fn ucfg_dp_resume_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_intf_next: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut dp_link_next: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"ucfg_dp_resume_handler\0".as_ptr()) as *const u8));
    dp_ctx = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP context not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_resume_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(dp_ctx)).is_suspend = ((0 as i32)) != 0;
    cdp_set_tx_pause(((soc) as *mut cdp_soc_t), ((0 as i32)) != 0);
    {
        { { { qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"ucfg_dp_resume_handler\0".as_ptr()) as *const u8)); dp_get_front_intf_no_lock(dp_ctx, (((&raw mut (dp_intf))) as *mut *mut wlan_dp_intf)) }; dp_get_next_intf_no_lock(dp_ctx, dp_intf, (((&raw mut (dp_intf_next))) as *mut *mut wlan_dp_intf)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"ucfg_dp_resume_handler\0".as_ptr()) as *const u8)); { let __v: *mut wlan_dp_intf = dp_intf_next; dp_intf = __v; __v } }; dp_get_next_intf_no_lock(dp_ctx, dp_intf, (((&raw mut (dp_intf_next))) as *mut *mut wlan_dp_intf)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(dp_intf).is_null()))))) { break '__kf_loop_1; }
            {
                { { { qdf_spin_lock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock), ((b"ucfg_dp_resume_handler\0".as_ptr()) as *const u8)); dp_get_front_link_no_lock(dp_intf, (((&raw mut (dp_link))) as *mut *mut wlan_dp_link)) }; dp_get_next_link_no_lock(dp_intf, dp_link, (((&raw mut (dp_link_next))) as *mut *mut wlan_dp_link)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock)) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { { qdf_spin_lock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock), ((b"ucfg_dp_resume_handler\0".as_ptr()) as *const u8)); { let __v: *mut wlan_dp_link = dp_link_next; dp_link = __v; __v } }; dp_get_next_link_no_lock(dp_intf, dp_link, (((&raw mut (dp_link_next))) as *mut *mut wlan_dp_link)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock)) }; }
                    if !((!((!(!(dp_link).is_null()))))) { break '__kf_loop_2; }
                    { let __lp = ((&raw mut (*(dp_link)).sap_tx_block_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((8 as i32)))) as u32))); *__lp = __nv; __nv };
                    __qdf_trace_noop((((69 as i32)) as u32), ((b"sap_tx_block_mask 0x%x\0".as_ptr()) as *const u8), (*(dp_link)).sap_tx_block_mask);
                    if core::hint::likely((!(((*(dp_link)).sap_tx_block_mask) != 0))) {
                        (*(dp_intf)).sap_tx_block_mask = ((0 as i32)) != 0;
                    }
                }
            }
        }
    }
    if (*(dp_ctx)).enable_dp_rx_threads {
        dp_txrx_resume(((__cds_get_context((((71 as i32)) as u32), ((b"ucfg_dp_resume_handler\0".as_ptr()) as *const u8))) as *mut cdp_soc_t));
    }
    return (0 as u32);
}

// source line 666
#[inline(always)]
unsafe extern "C" fn dp_register_pmo_handler() {
    pmo_register_suspend_handler((((46 as i32)) as u32), Some(ucfg_dp_suspend_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    pmo_register_resume_handler((((46 as i32)) as u32), Some(ucfg_dp_resume_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 681
#[inline(always)]
unsafe extern "C" fn dp_unregister_pmo_handler() {
    pmo_unregister_suspend_handler((((46 as i32)) as u32), Some(ucfg_dp_suspend_handler));
    pmo_unregister_resume_handler((((46 as i32)) as u32), Some(ucfg_dp_resume_handler));
}

// source line 695
#[inline(always)]
unsafe extern "C" fn ucfg_dp_store_qdf_dev(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP context not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_store_qdf_dev\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(dp_ctx)).qdf_dev = wlan_psoc_get_qdf_dev(psoc);
    if (!(!((*(dp_ctx)).qdf_dev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QDF_DEV is NULL\0".as_ptr()) as *const u8), ((b"ucfg_dp_store_qdf_dev\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 714
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP context not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_psoc_open\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ucfg_dp_store_qdf_dev(psoc);
    dp_rtpm_tput_policy_init(psoc);
    dp_register_pmo_handler();
    dp_trace_init(psoc);
    dp_bus_bandwidth_init(psoc);
    wlan_dp_load_balancer_init(psoc);
    dp_haps_init(psoc);
    __qdf_wake_lock_create((((&raw mut (*(dp_ctx)).rx_wake_lock)) as *mut qdf_wake_lock), ((b"qcom_rx_wakelock\0".as_ptr()) as *const u8), ((b"ucfg_dp_psoc_open\0".as_ptr()) as *const u8), (((731 as i32)) as u32));
    return (0 as u32);
}

// source line 736
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_psoc_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP context not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_psoc_close\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    dp_rtpm_tput_policy_deinit(psoc);
    dp_unregister_pmo_handler();
    wlan_dp_load_balancer_deinit(psoc);
    dp_bus_bandwidth_deinit(psoc);
    __qdf_wake_lock_destroy((((&raw mut (*(dp_ctx)).rx_wake_lock)) as *mut qdf_wake_lock), ((b"ucfg_dp_psoc_close\0".as_ptr()) as *const u8), (((750 as i32)) as u32));
    return (0 as u32);
}

// source line 755
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_suspend_wlan(mut psoc: *mut wlan_objmgr_psoc) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP context not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_suspend_wlan\0".as_ptr()) as *const u8));
        return;
    }
    (*(dp_ctx)).is_wiphy_suspended = ((1 as i32)) != 0;
}

// source line 768
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_resume_wlan(mut psoc: *mut wlan_objmgr_psoc) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP context not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_resume_wlan\0".as_ptr()) as *const u8));
        return;
    }
    (*(dp_ctx)).is_wiphy_suspended = ((0 as i32)) != 0;
}

// source line 781
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_wait_complete_tasks() {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    dp_wait_complete_tasks(dp_ctx);
}

// source line 793
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_remove_conn_info(mut vdev: *mut wlan_objmgr_vdev) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_remove_conn_info\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_zero((((((&raw mut (*(dp_link)).conn_info)) as *mut wlan_dp_conn_info)) as *mut core::ffi::c_void), (((14u64)) as u32));
}

// source line 807
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_conn_info_set_bssid(mut vdev: *mut wlan_objmgr_vdev, mut bssid: *mut qdf_mac_addr) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_conn_info_set_bssid\0".as_ptr()) as *const u8));
        return;
    }
    qdf_copy_macaddr((((&raw mut ((*(dp_link)).conn_info).bssid)) as *mut qdf_mac_addr), ((bssid) as *const qdf_mac_addr));
}

// source line 821
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_conn_info_set_arp_service(mut vdev: *mut wlan_objmgr_vdev, mut proxy_arp_service: u8) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_conn_info_set_arp_service\0".as_ptr()) as *const u8));
        return;
    }
    ((*(dp_link)).conn_info).proxy_arp_service = proxy_arp_service;
}

// source line 835
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_conn_info_set_peer_authenticate(mut vdev: *mut wlan_objmgr_vdev, mut is_authenticated: u8) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_conn_info_set_peer_authenticate\0".as_ptr()) as *const u8));
        return;
    }
    ((*(dp_link)).conn_info).is_authenticated = is_authenticated;
}

// source line 849
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_conn_info_set_peer_mac(mut vdev: *mut wlan_objmgr_vdev, mut peer_mac: *mut qdf_mac_addr) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_conn_info_set_peer_mac\0".as_ptr()) as *const u8));
        return;
    }
    qdf_copy_macaddr((((&raw mut ((*(dp_link)).conn_info).peer_macaddr)) as *mut qdf_mac_addr), ((peer_mac) as *const qdf_mac_addr));
}

// source line 863
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_softap_check_wait_for_tx_eap_pkt(mut vdev: *mut wlan_objmgr_vdev, mut mac_addr: *mut qdf_mac_addr) {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_softap_check_wait_for_tx_eap_pkt\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    dp_softap_check_wait_for_tx_eap_pkt(dp_intf, mac_addr);
}

// source line 879
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_update_dhcp_state_on_disassoc(mut vdev: *mut wlan_objmgr_vdev, mut mac_addr: *mut qdf_mac_addr) {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut priv_ctx: *mut wlan_dp_peer_priv_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_peer_priv_context);
    let mut stainfo: *mut wlan_dp_sta_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_sta_info);
    dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_update_dhcp_state_on_disassoc\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    peer = wlan_objmgr_get_peer_by_mac((*((*(dp_intf)).dp_ctx)).psoc, (((&raw mut (*(mac_addr)).bytes)) as *mut u8), (((97 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found mac:%pM\0".as_ptr()) as *const u8), ((b"ucfg_dp_update_dhcp_state_on_disassoc\0".as_ptr()) as *const u8), (((&raw mut (*(mac_addr)).bytes)) as *mut u8));
        return;
    }
    priv_ctx = dp_get_peer_priv_obj(peer);
    if (!(!(priv_ctx).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((97 as i32)) as u32));
        return;
    }
    stainfo = (((&raw mut (*(priv_ctx)).sta_info)) as *mut wlan_dp_sta_info);
    (*(stainfo)).dhcp_phase = (0 as u32);
    if (((*(stainfo)).dhcp_nego_status) == ((((1 as i32)) as u32))) {
        dp_post_dhcp_ind(dp_link, (((&raw mut ((*(stainfo)).sta_mac).bytes)) as *mut u8), ((0 as i32)) != 0);
    }
    (*(stainfo)).dhcp_nego_status = (0 as u32);
    wlan_objmgr_peer_release_ref(peer, (((97 as i32)) as u32));
}

// source line 928
unsafe extern "C" fn ucfg_dp_update_intf_tx_block_mask(mut dp_intf: *mut wlan_dp_intf) {
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut dp_link_next: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    {
        { { { qdf_spin_lock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock), ((b"ucfg_dp_update_intf_tx_block_mask\0".as_ptr()) as *const u8)); dp_get_front_link_no_lock(dp_intf, (((&raw mut (dp_link))) as *mut *mut wlan_dp_link)) }; dp_get_next_link_no_lock(dp_intf, dp_link, (((&raw mut (dp_link_next))) as *mut *mut wlan_dp_link)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { qdf_spin_lock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock), ((b"ucfg_dp_update_intf_tx_block_mask\0".as_ptr()) as *const u8)); { let __v: *mut wlan_dp_link = dp_link_next; dp_link = __v; __v } }; dp_get_next_link_no_lock(dp_intf, dp_link, (((&raw mut (dp_link_next))) as *mut *mut wlan_dp_link)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(dp_link).is_null()))))) { break '__kf_loop_1; }
            if core::hint::likely((!(((*(dp_link)).sap_tx_block_mask) != 0))) {
                (*(dp_intf)).sap_tx_block_mask = ((0 as i32)) != 0;
            }
        }
    }
}

// source line 943
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_set_dfs_cac_tx(mut vdev: *mut wlan_objmgr_vdev, mut tx_block: bool) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_set_dfs_cac_tx\0".as_ptr()) as *const u8));
        return;
    }
    if tx_block {
        { let __lp = ((&raw mut (*(dp_link)).sap_tx_block_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
    } else {
        { let __lp = ((&raw mut (*(dp_link)).sap_tx_block_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((4 as i32)))) as u32))); *__lp = __nv; __nv };
    }
    ucfg_dp_update_intf_tx_block_mask((*(dp_link)).dp_intf);
}

// source line 960
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_set_bss_state_start(mut vdev: *mut wlan_objmgr_vdev, mut start: bool) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_set_bss_state_start\0".as_ptr()) as *const u8));
        return;
    }
    if start {
        { let __lp = ((&raw mut (*(dp_link)).sap_tx_block_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u32))); *__lp = __nv; __nv };
        (*(dp_link)).bss_state = (((1 as i32)) as u32);
    } else {
        { let __lp = ((&raw mut (*(dp_link)).sap_tx_block_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
        (*(dp_link)).bss_state = (0 as u32);
    }
    ucfg_dp_update_intf_tx_block_mask((*(dp_link)).dp_intf);
}

// source line 980
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_lro_set_reset(mut vdev: *mut wlan_objmgr_vdev, mut enable_flag: u8) -> u32 {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_lro_set_reset\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dp_intf = (*(dp_link)).dp_intf;
    return dp_lro_set_reset(dp_intf, enable_flag);
}

// source line 996
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_is_ol_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP context not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_is_ol_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((*(dp_ctx)).ol_enable) != 0;
}

// source line 1010
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_rx_handle_concurrency(mut psoc: *mut wlan_objmgr_psoc, mut disable: bool) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP context not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_rx_handle_concurrency\0".as_ptr()) as *const u8));
        return;
    }
    if disable {
        if (((*(dp_ctx)).dp_cfg).enable_tcp_delack) != 0 {
            let mut rx_tp_data: wlan_rx_tp_data = core::mem::zeroed::<wlan_rx_tp_data>();
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Enable TCP delack as LRO disabled in concurrency\0".as_ptr()) as *const u8), ((b"ucfg_dp_rx_handle_concurrency\0".as_ptr()) as *const u8));
            (rx_tp_data).rx_tp_flags = (((1 as i32)) as u16);
            (rx_tp_data).level = (((*(dp_ctx)).cur_rx_level) as u32);
            wlan_dp_update_tcp_rx_param(dp_ctx, (((&raw mut (rx_tp_data))) as *mut wlan_rx_tp_data));
            (*(dp_ctx)).en_tcp_delack_no_lro = ((1 as i32)) != 0;
        }
        qdf_atomic_set((((&raw mut (*(dp_ctx)).disable_rx_ol_in_concurrency)) as *mut atomic_t), (1 as i32));
    } else {
        if (((*(dp_ctx)).dp_cfg).enable_tcp_delack) != 0 {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Disable TCP delack as LRO is enabled\0".as_ptr()) as *const u8), ((b"ucfg_dp_rx_handle_concurrency\0".as_ptr()) as *const u8));
            (*(dp_ctx)).en_tcp_delack_no_lro = ((0 as i32)) != 0;
            dp_reset_tcp_delack(psoc);
        }
        qdf_atomic_set((((&raw mut (*(dp_ctx)).disable_rx_ol_in_concurrency)) as *mut atomic_t), (0 as i32));
    }
}

// source line 1043
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_rx_ol_init(mut psoc: *mut wlan_objmgr_psoc, mut is_wifi3_0_target: bool) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP context not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_rx_ol_init\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return dp_rx_ol_init(dp_ctx, is_wifi3_0_target);
}

// source line 1066
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_is_rx_common_thread_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP context not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_is_rx_common_thread_enabled\0".as_ptr()) as *const u8));
        return ((4 as i32)) != 0;
    }
    return (*(dp_ctx)).enable_rxthread;
}

// source line 1079
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_is_rx_threads_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP context not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_is_rx_threads_enabled\0".as_ptr()) as *const u8));
        return ((4 as i32)) != 0;
    }
    return (*(dp_ctx)).enable_dp_rx_threads;
}

// source line 1102
unsafe extern "C" fn dp_get_config_rx_softirq_limits(mut psoc: *mut wlan_objmgr_psoc, mut params: *mut cdp_config_params) {
    (*(params)).tx_comp_loop_pkt_limit = (*(cfg_psoc_get_values(psoc))).__CFG_DP_TX_COMP_LOOP_PKT_LIMIT_internal;
    (*(params)).rx_reap_loop_pkt_limit = (*(cfg_psoc_get_values(psoc))).__CFG_DP_RX_REAP_LOOP_PKT_LIMIT_internal;
    (*(params)).rx_hp_oos_update_limit = (*(cfg_psoc_get_values(psoc))).__CFG_DP_RX_HP_OOS_UPDATE_LIMIT_internal;
}

// source line 1130
unsafe extern "C" fn dp_get_config_queue_threshold(mut psoc: *mut wlan_objmgr_psoc, mut params: *mut cdp_config_params) {
    (*(params)).tx_flow_stop_queue_threshold = (((*(cfg_psoc_get_values(psoc))).__CFG_DP_TX_FLOW_STOP_QUEUE_TH_internal) as u8);
    (*(params)).tx_flow_start_queue_offset = (((*(cfg_psoc_get_values(psoc))).__CFG_DP_TX_FLOW_START_QUEUE_OFFSET_internal) as u8);
}

// source line 1147
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_update_config(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut wlan_dp_user_config) -> u32 {
    let mut params: cdp_config_params = { let mut __init: cdp_config_params = core::mem::zeroed();
cdp_config_params::__bf_set_tso_enable(&raw mut __init, (0 as u32));
__init };
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut status: u32 = 0 as u32;
    let mut soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    dp_ctx = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP context\0".as_ptr()) as *const u8), ((b"ucfg_dp_update_config\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(dp_ctx)).arp_connectivity_map = (*(req)).arp_connectivity_map;
    soc = __cds_get_context((((71 as i32)) as u32), ((b"ucfg_dp_update_config\0".as_ptr()) as *const u8));
    cdp_config_params::__bf_set_tso_enable((((&raw mut (params))) as *mut cdp_config_params), (((*(cfg_psoc_get_values(psoc))).__CFG_DP_TSO_internal) as u32));
    ((*(dp_ctx)).dp_cfg).lro_enable = (*(cfg_psoc_get_values(psoc))).__CFG_DP_LRO_internal;
    cdp_config_params::__bf_set_lro_enable((((&raw mut (params))) as *mut cdp_config_params), ((((*(dp_ctx)).dp_cfg).lro_enable) as u32));
    dp_get_config_queue_threshold(psoc, (((&raw mut (params))) as *mut cdp_config_params));
    cdp_config_params::__bf_set_flow_steering_enable((((&raw mut (params))) as *mut cdp_config_params), (((*(cfg_psoc_get_values(psoc))).__CFG_DP_FLOW_STEERING_ENABLED_internal) as u32));
    cdp_config_params::__bf_set_napi_enable((((&raw mut (params))) as *mut cdp_config_params), (((*(dp_ctx)).napi_enable) as u32));
    cdp_config_params::__bf_set_p2p_tcp_udp_checksumoffload((((&raw mut (params))) as *mut cdp_config_params), (((*(cfg_psoc_get_values(psoc))).__CFG_DP_P2P_TCP_UDP_CKSUM_OFFLOAD_internal) as u32));
    cdp_config_params::__bf_set_nan_tcp_udp_checksumoffload((((&raw mut (params))) as *mut cdp_config_params), (((*(cfg_psoc_get_values(psoc))).__CFG_DP_NAN_TCP_UDP_CKSUM_OFFLOAD_internal) as u32));
    cdp_config_params::__bf_set_tcp_udp_checksumoffload((((&raw mut (params))) as *mut cdp_config_params), (((*(cfg_psoc_get_values(psoc))).__CFG_DP_TCP_UDP_CKSUM_OFFLOAD_internal) as u32));
    cdp_config_params::__bf_set_ipa_enable((((&raw mut (params))) as *mut cdp_config_params), (((*(req)).ipa_enable) as u32));
    ((*(dp_ctx)).dp_cfg).gro_enable = ((*(cfg_psoc_get_values(psoc))).__CFG_DP_GRO_internal) != 0;
    ((*(dp_ctx)).dp_cfg).wlm_rx_aggr_control = (*(cfg_psoc_get_values(psoc))).__CFG_DP_WLM_RX_AGGR_CTRL_internal;
    cdp_config_params::__bf_set_gro_enable((((&raw mut (params))) as *mut cdp_config_params), ((((*(dp_ctx)).dp_cfg).gro_enable) as u32));
    (params).tx_comp_loop_pkt_limit = (*(cfg_psoc_get_values(psoc))).__CFG_DP_TX_COMP_LOOP_PKT_LIMIT_internal;
    (params).rx_reap_loop_pkt_limit = (*(cfg_psoc_get_values(psoc))).__CFG_DP_RX_REAP_LOOP_PKT_LIMIT_internal;
    (params).rx_hp_oos_update_limit = (*(cfg_psoc_get_values(psoc))).__CFG_DP_RX_HP_OOS_UPDATE_LIMIT_internal;
    dp_get_config_rx_softirq_limits(psoc, (((&raw mut (params))) as *mut cdp_config_params));
    status = cdp_update_config_parameters(((soc) as *mut cdp_soc_t), (((&raw mut (params))) as *mut cdp_config_params));
    if (status) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach config parameters\0".as_ptr()) as *const u8), ((b"ucfg_dp_update_config\0".as_ptr()) as *const u8));
        return status;
    }
    return (0 as u32);
}

// source line 1200
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_rx_softirq_yield_duration(mut psoc: *mut wlan_objmgr_psoc) -> u64 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP context\0".as_ptr()) as *const u8), ((b"ucfg_dp_get_rx_softirq_yield_duration\0".as_ptr()) as *const u8));
        return (0 as u64);
    }
    return ((*(dp_ctx)).dp_cfg).rx_softirq_max_yield_duration_ns;
}

// source line 1221
#[inline(always)]
unsafe extern "C" fn dp_rx_register_fisa_ops(mut txrx_ops: *mut ol_txrx_ops) {
    ((*(txrx_ops)).rx).osif_fisa_rx = Some(wlan_dp_rx_fisa_cbk);
    ((*(txrx_ops)).rx).osif_fisa_flush = Some(wlan_dp_rx_fisa_flush_by_ctx_id);
}

// source line 1248
unsafe extern "C" fn wlan_dp_get_tsf_time(mut dp_link_ctx: *mut core::ffi::c_void, mut input_time: u64, mut tsf_time: *mut u64) -> u32 {
    (*(tsf_time)) = (0 as u64);
    return (((11 as i32)) as u32);
}

// source line 1257
#[inline(always)]
unsafe extern "C" fn wlan_dp_add_cdp_vdev(mut dp_link: *mut wlan_dp_link, mut cdp_vdev: *mut cdp_vdev) {
    let mut dp_intf: *mut wlan_dp_intf = (*(dp_link)).dp_intf;
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_intf)).dp_ctx;
    qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).dp_link_del_lock)) as *mut qdf_spinlock), ((b"wlan_dp_add_cdp_vdev\0".as_ptr()) as *const u8));
    if (!(wlan_dp_link_check_cdp_vdev(dp_link, cdp_vdev))) {
        ((*(cdp_vdev)).cdp_vdev_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_vdev);
        ((*(cdp_vdev)).cdp_vdev_list_elem).tqe_prev = (*((((&raw mut (*(dp_link)).cdp_vdev_list)) as *mut __anon_rec_2dd3c106a710))).tqh_last;
        (*((*((((&raw mut (*(dp_link)).cdp_vdev_list)) as *mut __anon_rec_2dd3c106a710))).tqh_last)) = cdp_vdev;
        (*((((&raw mut (*(dp_link)).cdp_vdev_list)) as *mut __anon_rec_2dd3c106a710))).tqh_last = (((&raw mut ((*(cdp_vdev)).cdp_vdev_list_elem).tqe_next)) as *mut *mut cdp_vdev);
    }
    qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).dp_link_del_lock)) as *mut qdf_spinlock));
}

// source line 1270
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_sta_register_txrx_ops(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut txrx_ops: ol_txrx_ops = core::mem::zeroed::<ol_txrx_ops>();
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"ucfg_dp_sta_register_txrx_ops\0".as_ptr()) as *const u8));
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut cdp_vdev: *mut cdp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_vdev);
    dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_sta_register_txrx_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dp_intf = (*(dp_link)).dp_intf;
    qdf_mem_zero((((((&raw mut (txrx_ops))) as *mut ol_txrx_ops)) as *mut core::ffi::c_void), (((168u64)) as u32));
    if (*((*(dp_intf)).dp_ctx)).enable_dp_rx_threads {
        ((txrx_ops).rx).rx = Some(dp_rx_pkt_thread_enqueue_cbk);
        ((txrx_ops).rx).rx_stack = Some(dp_rx_packet_cbk);
        ((txrx_ops).rx).rx_flush = Some(dp_rx_flush_packet_cbk);
        ((txrx_ops).rx).rx_gro_flush = Some(dp_rx_thread_gro_flush_ind_cbk);
    } else {
        ((txrx_ops).rx).rx = Some(dp_rx_packet_cbk);
        ((txrx_ops).rx).rx_stack = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff) -> u32>::None);
        ((txrx_ops).rx).rx_flush = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u8) -> u32>::None);
        ((txrx_ops).rx).rx_gro_flush = Some(dp_rx_gro_flush_cbk);
    }
    if (((((wlan_dp_cfg_is_rx_fisa_enabled((((&raw mut (*((*(dp_intf)).dp_ctx)).dp_cfg)) as *mut wlan_dp_psoc_cfg))) as i32)) != 0) && ((((*(dp_intf)).device_mode) != ((((6 as i32)) as u32))))) {
        __qdf_trace_noop((((69 as i32)) as u32), ((b"FISA feature enabled\0".as_ptr()) as *const u8));
        dp_rx_register_fisa_ops((((&raw mut (txrx_ops))) as *mut ol_txrx_ops));
    }
    ((txrx_ops).rx).stats_rx = Some(dp_tx_rx_collect_connectivity_stats_info);
    ((txrx_ops).tx).tx_comp = Some(dp_sta_notify_tx_comp_cb);
    ((txrx_ops).tx).tx = (Option::<unsafe extern "C" fn(*mut cdp_soc_t, u8, *mut sk_buff) -> *mut sk_buff>::None);
    (txrx_ops).get_tsf_time = Some(wlan_dp_get_tsf_time);
    (txrx_ops).vdev_del_notify = Some(wlan_dp_link_cdp_vdev_delete_notification);
    cdp_vdev = cdp_vdev_register(((soc) as *mut cdp_soc_t), (*(dp_link)).link_id, ((dp_link) as *mut ol_osif_vdev_t), (((&raw mut (txrx_ops))) as *mut ol_txrx_ops));
    if (!((((txrx_ops).tx).tx).is_some())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev register fail\0".as_ptr()) as *const u8), ((b"ucfg_dp_sta_register_txrx_ops\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlan_dp_add_cdp_vdev(dp_link, cdp_vdev);
    (*(dp_intf)).txrx_ops = txrx_ops;
    return (0 as u32);
}

// source line 1326
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_tdlsta_register_txrx_ops(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut txrx_ops: ol_txrx_ops = core::mem::zeroed::<ol_txrx_ops>();
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"ucfg_dp_tdlsta_register_txrx_ops\0".as_ptr()) as *const u8));
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut cdp_vdev: *mut cdp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_vdev);
    dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_tdlsta_register_txrx_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dp_intf = (*(dp_link)).dp_intf;
    qdf_mem_zero((((((&raw mut (txrx_ops))) as *mut ol_txrx_ops)) as *mut core::ffi::c_void), (((168u64)) as u32));
    if (*((*(dp_intf)).dp_ctx)).enable_dp_rx_threads {
        ((txrx_ops).rx).rx = Some(dp_rx_pkt_thread_enqueue_cbk);
        ((txrx_ops).rx).rx_stack = Some(dp_rx_packet_cbk);
        ((txrx_ops).rx).rx_flush = Some(dp_rx_flush_packet_cbk);
        ((txrx_ops).rx).rx_gro_flush = Some(dp_rx_thread_gro_flush_ind_cbk);
    } else {
        ((txrx_ops).rx).rx = Some(dp_rx_packet_cbk);
        ((txrx_ops).rx).rx_stack = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff) -> u32>::None);
        ((txrx_ops).rx).rx_flush = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u8) -> u32>::None);
        ((txrx_ops).rx).rx_gro_flush = Some(dp_rx_gro_flush_cbk);
    }
    if (((((wlan_dp_cfg_is_rx_fisa_enabled((((&raw mut (*((*(dp_intf)).dp_ctx)).dp_cfg)) as *mut wlan_dp_psoc_cfg))) as i32)) != 0) && ((((*(dp_intf)).device_mode) != ((((6 as i32)) as u32))))) {
        __qdf_trace_noop((((69 as i32)) as u32), ((b"FISA feature enabled\0".as_ptr()) as *const u8));
        dp_rx_register_fisa_ops((((&raw mut (txrx_ops))) as *mut ol_txrx_ops));
    }
    ((txrx_ops).rx).stats_rx = Some(dp_tx_rx_collect_connectivity_stats_info);
    ((txrx_ops).tx).tx_comp = Some(dp_sta_notify_tx_comp_cb);
    ((txrx_ops).tx).tx = (Option::<unsafe extern "C" fn(*mut cdp_soc_t, u8, *mut sk_buff) -> *mut sk_buff>::None);
    (txrx_ops).vdev_del_notify = Some(wlan_dp_link_cdp_vdev_delete_notification);
    cdp_vdev = cdp_vdev_register(((soc) as *mut cdp_soc_t), (*(dp_link)).link_id, ((dp_link) as *mut ol_osif_vdev_t), (((&raw mut (txrx_ops))) as *mut ol_txrx_ops));
    if (!((((txrx_ops).tx).tx).is_some())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev register fail\0".as_ptr()) as *const u8), ((b"ucfg_dp_tdlsta_register_txrx_ops\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlan_dp_add_cdp_vdev(dp_link, cdp_vdev);
    (*(dp_intf)).txrx_ops = txrx_ops;
    return (0 as u32);
}

// source line 1381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_ocb_register_txrx_ops(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut txrx_ops: ol_txrx_ops = core::mem::zeroed::<ol_txrx_ops>();
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"ucfg_dp_ocb_register_txrx_ops\0".as_ptr()) as *const u8));
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut cdp_vdev: *mut cdp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_vdev);
    dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_ocb_register_txrx_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dp_intf = (*(dp_link)).dp_intf;
    qdf_mem_zero((((((&raw mut (txrx_ops))) as *mut ol_txrx_ops)) as *mut core::ffi::c_void), (((168u64)) as u32));
    ((txrx_ops).rx).rx = Some(dp_rx_packet_cbk);
    ((txrx_ops).rx).stats_rx = Some(dp_tx_rx_collect_connectivity_stats_info);
    (txrx_ops).vdev_del_notify = Some(wlan_dp_link_cdp_vdev_delete_notification);
    cdp_vdev = cdp_vdev_register(((soc) as *mut cdp_soc_t), (*(dp_link)).link_id, ((dp_link) as *mut ol_osif_vdev_t), (((&raw mut (txrx_ops))) as *mut ol_txrx_ops));
    if (!((((txrx_ops).tx).tx).is_some())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev register fail\0".as_ptr()) as *const u8), ((b"ucfg_dp_ocb_register_txrx_ops\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlan_dp_add_cdp_vdev(dp_link, cdp_vdev);
    (*(dp_intf)).txrx_ops = txrx_ops;
    qdf_copy_macaddr((((&raw mut ((*(dp_link)).conn_info).peer_macaddr)) as *mut qdf_mac_addr), (((((&raw mut (*(dp_link)).mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    return (0 as u32);
}

// source line 1419
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_mon_register_txrx_ops(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut txrx_ops: ol_txrx_ops = core::mem::zeroed::<ol_txrx_ops>();
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"ucfg_dp_mon_register_txrx_ops\0".as_ptr()) as *const u8));
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut cdp_vdev: *mut cdp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_vdev);
    dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_mon_register_txrx_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dp_intf = (*(dp_link)).dp_intf;
    qdf_mem_zero((((((&raw mut (txrx_ops))) as *mut ol_txrx_ops)) as *mut core::ffi::c_void), (((168u64)) as u32));
    ((txrx_ops).rx).rx = Some(dp_mon_rx_packet_cbk);
    dp_monitor_set_rx_monitor_cb((((&raw mut (txrx_ops))) as *mut ol_txrx_ops), Some(dp_rx_monitor_callback));
    (txrx_ops).vdev_del_notify = Some(wlan_dp_link_cdp_vdev_delete_notification);
    cdp_vdev = cdp_vdev_register(((soc) as *mut cdp_soc_t), (*(dp_link)).link_id, ((dp_link) as *mut ol_osif_vdev_t), (((&raw mut (txrx_ops))) as *mut ol_txrx_ops));
    wlan_dp_add_cdp_vdev(dp_link, cdp_vdev);
    (*(dp_intf)).txrx_ops = txrx_ops;
    return (0 as u32);
}

// source line 1483
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_softap_register_txrx_ops(mut vdev: *mut wlan_objmgr_vdev, mut txrx_ops: *mut ol_txrx_ops) -> u32 {
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"ucfg_dp_softap_register_txrx_ops\0".as_ptr()) as *const u8));
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut cdp_vdev: *mut cdp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_vdev);
    dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_softap_register_txrx_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dp_intf = (*(dp_link)).dp_intf;
    ((*(txrx_ops)).tx).tx_comp = Some(dp_softap_notify_tx_compl_cbk);
    if (*((*(dp_intf)).dp_ctx)).enable_dp_rx_threads {
        ((*(txrx_ops)).rx).rx = Some(dp_rx_pkt_thread_enqueue_cbk);
        ((*(txrx_ops)).rx).rx_stack = Some(dp_softap_rx_packet_cbk);
        ((*(txrx_ops)).rx).rx_flush = Some(dp_rx_flush_packet_cbk);
        ((*(txrx_ops)).rx).rx_gro_flush = Some(dp_rx_thread_gro_flush_ind_cbk);
    } else {
        ((*(txrx_ops)).rx).rx = Some(dp_softap_rx_packet_cbk);
        ((*(txrx_ops)).rx).rx_stack = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff) -> u32>::None);
        ((*(txrx_ops)).rx).rx_flush = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u8) -> u32>::None);
        ((*(txrx_ops)).rx).rx_gro_flush = Some(dp_rx_gro_flush_cbk);
    }
    if (((((((((wlan_dp_fb_enabled((*(dp_intf)).dp_ctx)) as i32)) != 0) || ((((wlan_dp_rx_is_latency_sensitive_reo_enabled()) as i32)) != 0))) && ((((wlan_dp_cfg_is_rx_fisa_enabled((((&raw mut (*((*(dp_intf)).dp_ctx)).dp_cfg)) as *mut wlan_dp_psoc_cfg))) as i32)) != 0))) && ((((*(dp_intf)).device_mode) != ((((6 as i32)) as u32))))) {
        __qdf_trace_noop((((69 as i32)) as u32), ((b"FISA feature enabled\0".as_ptr()) as *const u8));
        dp_rx_register_fisa_ops(txrx_ops);
    }
    (*(txrx_ops)).get_tsf_time = Some(wlan_dp_get_tsf_time);
    (*(txrx_ops)).vdev_del_notify = Some(wlan_dp_link_cdp_vdev_delete_notification);
    cdp_vdev = cdp_vdev_register(((soc) as *mut cdp_soc_t), (*(dp_link)).link_id, ((dp_link) as *mut ol_osif_vdev_t), txrx_ops);
    if (!((((*(txrx_ops)).tx).tx).is_some())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev register fail\0".as_ptr()) as *const u8), ((b"ucfg_dp_softap_register_txrx_ops\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlan_dp_add_cdp_vdev(dp_link, cdp_vdev);
    (*(dp_intf)).txrx_ops = (*(txrx_ops));
    { let __lp = ((&raw mut (*(dp_link)).sap_tx_block_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u32))); *__lp = __nv; __nv };
    return (0 as u32);
}

// source line 1538
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_register_pkt_capture_callbacks(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_register_pkt_capture_callbacks\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dp_intf = (*(dp_link)).dp_intf;
    return wlan_pkt_capture_register_callbacks(vdev, Some(dp_mon_rx_packet_cbk), ((dp_intf) as *mut core::ffi::c_void));
}

// source line 1555
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_start_xmit(mut nbuf: *mut sk_buff, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut tx_dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut status: u32 = 0 as u32;
    dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_start_xmit\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    dp_intf = (*(dp_link)).dp_intf;
    tx_dp_link = (*(dp_intf)).def_link;
    qdf_atomic_inc((((&raw mut (*(dp_intf)).num_active_task)) as *mut atomic_t));
    if core::hint::likely(((wlan_vdev_mlme_get_opmode(vdev)) != ((((17 as i32)) as u32)))) {
        status = dp_start_xmit(tx_dp_link, nbuf);
    } else {
        status = dp_start_xmit_passthru(tx_dp_link, nbuf);
    }
    qdf_atomic_dec((((&raw mut (*(dp_intf)).num_active_task)) as *mut atomic_t));
    return status;
}

// source line 1589
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_rx_packet_cbk(mut vdev: *mut wlan_objmgr_vdev, mut nbuf: *mut sk_buff) -> u32 {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_rx_packet_cbk\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    dp_intf = (*(dp_link)).dp_intf;
    return dp_rx_packet_cbk(((dp_link) as *mut core::ffi::c_void), nbuf);
}

// source line 1634
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_tx_timeout(mut vdev: *mut wlan_objmgr_vdev) {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_tx_timeout\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    dp_tx_timeout(dp_intf);
}

// source line 1650
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_softap_start_xmit(mut nbuf: *mut sk_buff, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut status: u32 = 0 as u32;
    dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_softap_start_xmit\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    dp_intf = (*(dp_link)).dp_intf;
    qdf_atomic_inc((((&raw mut (*(dp_intf)).num_active_task)) as *mut atomic_t));
    status = dp_softap_start_xmit(nbuf, dp_link);
    qdf_atomic_dec((((&raw mut (*(dp_intf)).num_active_task)) as *mut atomic_t));
    return status;
}

// source line 1670
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_softap_tx_timeout(mut vdev: *mut wlan_objmgr_vdev) {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_softap_tx_timeout\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    dp_softap_tx_timeout(dp_intf);
}

// source line 1685
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_dev_stats(mut dev: *mut net_device) -> *mut net_device_stats {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    dp_intf = dp_get_intf_by_netdev(dp_ctx, dev);
    if (!(!(dp_intf).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP interface not found dev: %s\0".as_ptr()) as *const u8), ((b"ucfg_dp_get_dev_stats\0".as_ptr()) as *const u8), qdf_netdev_get_devname(dev));
        {
            {
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device_stats);
    }
    return (((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats);
}

// source line 1703
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_inc_rx_pkt_stats(mut vdev: *mut wlan_objmgr_vdev, mut pkt_len: u32, mut delivered: bool) {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut stats: *mut dp_tx_rx_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_rx_stats);
    let mut cpu_index: u32 = 0 as u32;
    dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_inc_rx_pkt_stats\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    cpu_index = ((qdf_get_cpu()) as u32);
    stats = (((&raw mut ((*(dp_intf)).dp_stats).tx_rx_stats)) as *mut dp_tx_rx_stats);
    { let __lp = ((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((cpu_index) as isize))).rx_packets)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    qdf_net_stats_add_rx_pkts((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats), (((1 as i32)) as u32));
    qdf_net_stats_add_rx_bytes((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats), pkt_len);
    if delivered {
        { let __lp = ((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((cpu_index) as isize))).rx_delivered)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    } else {
        { let __lp = ((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((cpu_index) as isize))).rx_refused)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    }
}

// source line 1732
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_register_rx_mic_error_ind_handler(mut soc: *mut core::ffi::c_void) {
    cdp_register_rx_mic_error_ind_handler(((soc) as *mut cdp_soc_t), Some(dp_rx_mic_error_ind));
}

// source line 1739
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_is_roam_after_nud_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut dp_cfg: *mut wlan_dp_psoc_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_cfg);
    dp_ctx = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP context\0".as_ptr()) as *const u8), ((b"ucfg_dp_is_roam_after_nud_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    dp_cfg = (((&raw mut (*(dp_ctx)).dp_cfg)) as *mut wlan_dp_psoc_cfg);
    if (!(!(dp_cfg).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP config\0".as_ptr()) as *const u8), ((b"ucfg_dp_is_roam_after_nud_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((((((*(dp_cfg)).enable_nud_tracking) as i32)) == ((2 as i32)))) || ((((((*(dp_cfg)).enable_nud_tracking) as i32)) == ((3 as i32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1764
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_is_disconect_after_roam_fail(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut dp_cfg: *mut wlan_dp_psoc_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_cfg);
    dp_ctx = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP context\0".as_ptr()) as *const u8), ((b"ucfg_dp_is_disconect_after_roam_fail\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    dp_cfg = (((&raw mut (*(dp_ctx)).dp_cfg)) as *mut wlan_dp_psoc_cfg);
    if (!(!(dp_cfg).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP config\0".as_ptr()) as *const u8), ((b"ucfg_dp_is_disconect_after_roam_fail\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((((*(dp_cfg)).enable_nud_tracking) as i32)) == ((3 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1788
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_bbm_context_init(mut psoc: *mut wlan_objmgr_psoc) -> i32 {
    return dp_bbm_context_init(psoc);
}

// source line 1793
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_bbm_context_deinit(mut psoc: *mut wlan_objmgr_psoc) {
    dp_bbm_context_deinit(psoc);
}

// source line 1798
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_bbm_apply_independent_policy(mut psoc: *mut wlan_objmgr_psoc, mut params: *mut bbm_params) {
    dp_bbm_apply_independent_policy(psoc, params);
}

// source line 1804
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_set_rx_mode_rps(mut enable: bool) {
    dp_set_rx_mode_rps(enable);
}

// source line 1809
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_periodic_sta_stats_start(mut vdev: *mut wlan_objmgr_vdev) {
    dp_periodic_sta_stats_start(vdev);
}

// source line 1814
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_periodic_sta_stats_stop(mut vdev: *mut wlan_objmgr_vdev) {
    dp_periodic_sta_stats_stop(vdev);
}

// source line 1819
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_try_send_rps_ind(mut vdev: *mut wlan_objmgr_vdev) {
    dp_try_send_rps_ind(vdev);
}

// source line 1824
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_reg_ipa_rsp_ind(mut pdev: *mut wlan_objmgr_pdev) {
    ucfg_ipa_reg_rps_enable_cb(pdev, Some(dp_set_rps));
}

// source line 1829
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_try_set_rps_cpu_mask(mut psoc: *mut wlan_objmgr_psoc) {
    dp_try_set_rps_cpu_mask(psoc);
}

// source line 1834
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_add_latency_critical_client(mut vdev: *mut wlan_objmgr_vdev, mut phymode: u32) {
    dp_add_latency_critical_client(vdev, phymode);
}

// source line 1840
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_del_latency_critical_client(mut vdev: *mut wlan_objmgr_vdev, mut phymode: u32) {
    dp_del_latency_critical_client(vdev, phymode);
}

// source line 1846
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_reset_tcp_delack(mut psoc: *mut wlan_objmgr_psoc) {
    dp_reset_tcp_delack(psoc);
}

// source line 1852
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_set_current_throughput_level(mut psoc: *mut wlan_objmgr_psoc, mut next_vote_level: u32) {
    dp_set_current_throughput_level(psoc, next_vote_level);
}

// source line 1859
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_set_high_bus_bw_request(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut high_bus_bw: bool) {
    dp_set_high_bus_bw_request(psoc, vdev_id, high_bus_bw);
}

// source line 1866
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_wlan_dp_display_tx_rx_histogram(mut psoc: *mut wlan_objmgr_psoc) {
    wlan_dp_display_tx_rx_histogram(psoc);
}

// source line 1871
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_wlan_dp_clear_tx_rx_histogram(mut psoc: *mut wlan_objmgr_psoc) {
    wlan_dp_clear_tx_rx_histogram(psoc);
}

// source line 1876
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_bus_bw_compute_timer_start(mut psoc: *mut wlan_objmgr_psoc) {
    dp_bus_bw_compute_timer_start(psoc);
}

// source line 1881
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_bus_bw_compute_timer_try_start(mut psoc: *mut wlan_objmgr_psoc) {
    dp_bus_bw_compute_timer_try_start(psoc);
}

// source line 1886
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_bus_bw_compute_timer_stop(mut psoc: *mut wlan_objmgr_psoc) {
    dp_bus_bw_compute_timer_stop(psoc);
}

// source line 1891
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_bus_bw_compute_timer_try_stop(mut psoc: *mut wlan_objmgr_psoc) {
    dp_bus_bw_compute_timer_try_stop(psoc);
}

// source line 1896
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_bus_bw_compute_prev_txrx_stats(mut vdev: *mut wlan_objmgr_vdev) {
    dp_bus_bw_compute_prev_txrx_stats(vdev);
}

// source line 1902
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_bus_bw_compute_reset_prev_txrx_stats(mut vdev: *mut wlan_objmgr_vdev) {
    dp_bus_bw_compute_reset_prev_txrx_stats(vdev);
}

// source line 1907
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_nud_set_gateway_addr(mut vdev: *mut wlan_objmgr_vdev, mut gw_mac_addr: qdf_mac_addr) {
    dp_nud_set_gateway_addr(vdev, gw_mac_addr);
}

// source line 1913
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_nud_event(mut netdev_mac_addr: *mut qdf_mac_addr, mut gw_mac_addr: *mut qdf_mac_addr, mut nud_state: u8) {
    dp_nud_netevent_cb(netdev_mac_addr, gw_mac_addr, nud_state);
}

// source line 1920
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_arp_stats_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut rsp: *mut dp_rsp_stats) -> u32 {
    return dp_get_arp_stats_event_handler(psoc, rsp);
}

// source line 1926
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_arp_request_ctx(mut psoc: *mut wlan_objmgr_psoc) -> *mut core::ffi::c_void {
    return dp_get_arp_request_ctx(psoc);
}

// source line 1931
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_nud_reset_tracking(mut vdev: *mut wlan_objmgr_vdev) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_nud_reset_tracking\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    dp_nud_reset_tracking(dp_intf);
}

// source line 1945
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_nud_tracking_enabled(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP Context is NULL\0".as_ptr()) as *const u8), ((b"ucfg_dp_nud_tracking_enabled\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    return ((*(dp_ctx)).dp_cfg).enable_nud_tracking;
}

// source line 1956
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_nud_indicate_roam(mut vdev: *mut wlan_objmgr_vdev) {
    dp_nud_indicate_roam(vdev);
}

// source line 1973
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_haps_config(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (0 as u32);
}

// source line 1979
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_clear_arp_stats(mut vdev: *mut wlan_objmgr_vdev) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_clear_arp_stats\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    qdf_mem_zero((((((&raw mut ((*(dp_intf)).dp_stats).arp_stats)) as *mut dp_arp_stats)) as *mut core::ffi::c_void), (((20u64)) as u32));
}

// source line 1994
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_clear_dns_stats(mut vdev: *mut wlan_objmgr_vdev) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_clear_dns_stats\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    qdf_mem_zero((((((&raw mut ((*(dp_intf)).dp_stats).dns_stats)) as *mut dp_dns_stats)) as *mut core::ffi::c_void), (((16u64)) as u32));
}

// source line 2009
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_clear_tcp_stats(mut vdev: *mut wlan_objmgr_vdev) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_clear_tcp_stats\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    qdf_mem_zero((((((&raw mut ((*(dp_intf)).dp_stats).tcp_stats)) as *mut dp_tcp_stats)) as *mut core::ffi::c_void), (((28u64)) as u32));
}

// source line 2024
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_clear_icmpv4_stats(mut vdev: *mut wlan_objmgr_vdev) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_clear_icmpv4_stats\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    qdf_mem_zero((((((&raw mut ((*(dp_intf)).dp_stats).icmpv4_stats)) as *mut dp_icmpv4_stats)) as *mut core::ffi::c_void), (((18u64)) as u32));
}

// source line 2039
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_clear_dns_payload_value(mut vdev: *mut wlan_objmgr_vdev) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_clear_dns_payload_value\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    qdf_mem_zero((((((&raw mut (*(dp_intf)).dns_payload)) as *mut u8)) as *mut core::ffi::c_void), (*(dp_intf)).track_dns_domain_len);
}

// source line 2053
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_set_pkt_type_bitmap_value(mut vdev: *mut wlan_objmgr_vdev, mut value: u32) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_set_pkt_type_bitmap_value\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    (*(dp_intf)).pkt_type_bitmap = value;
}

// source line 2068
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_intf_get_pkt_type_bitmap_value(mut intf_ctx: *mut core::ffi::c_void) -> u32 {
    let mut dp_intf: *mut wlan_dp_intf = ((intf_ctx) as *mut wlan_dp_intf);
    if (!(!(dp_intf).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_intf_get_pkt_type_bitmap_value\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return (*(dp_intf)).pkt_type_bitmap;
}

// source line 2080
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_set_track_dest_ipv4_value(mut vdev: *mut wlan_objmgr_vdev, mut value: u32) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_set_track_dest_ipv4_value\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    (*(dp_intf)).track_dest_ipv4 = value;
}

// source line 2095
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_set_track_dest_port_value(mut vdev: *mut wlan_objmgr_vdev, mut value: u32) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_set_track_dest_port_value\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    (*(dp_intf)).track_dest_port = value;
}

// source line 2110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_set_track_src_port_value(mut vdev: *mut wlan_objmgr_vdev, mut value: u32) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_set_track_src_port_value\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    (*(dp_intf)).track_src_port = value;
}

// source line 2125
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_set_track_dns_domain_len_value(mut vdev: *mut wlan_objmgr_vdev, mut value: u32) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_set_track_dns_domain_len_value\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    (*(dp_intf)).track_dns_domain_len = value;
}

// source line 2140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_set_track_arp_ip_value(mut vdev: *mut wlan_objmgr_vdev, mut value: u32) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_set_track_arp_ip_value\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    (*(dp_intf)).track_arp_ip = value;
}

// source line 2155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_pkt_type_bitmap_value(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_get_pkt_type_bitmap_value\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    dp_intf = (*(dp_link)).dp_intf;
    return (*(dp_intf)).pkt_type_bitmap;
}

// source line 2169
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_dns_payload_value(mut vdev: *mut wlan_objmgr_vdev, mut dns_query: *mut u8) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_get_dns_payload_value\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    qdf_mem_copy(((dns_query) as *mut core::ffi::c_void), (((((&raw mut (*(dp_intf)).dns_payload)) as *mut u8)) as *const core::ffi::c_void), (*(dp_intf)).track_dns_domain_len);
}

// source line 2185
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_track_dns_domain_len_value(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_get_track_dns_domain_len_value\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    dp_intf = (*(dp_link)).dp_intf;
    return (*(dp_intf)).track_dns_domain_len;
}

// source line 2199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_track_dest_port_value(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_get_track_dest_port_value\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    dp_intf = (*(dp_link)).dp_intf;
    return (*(dp_intf)).track_dest_port;
}

// source line 2213
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_track_src_port_value(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_get_track_src_port_value\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    dp_intf = (*(dp_link)).dp_intf;
    return (*(dp_intf)).track_src_port;
}

// source line 2227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_track_dest_ipv4_value(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_get_track_dest_ipv4_value\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    dp_intf = (*(dp_link)).dp_intf;
    return (*(dp_intf)).track_dest_ipv4;
}

// source line 2241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_dad_value(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_get_dad_value\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    dp_intf = (*(dp_link)).dp_intf;
    return (*(dp_intf)).dad;
}

// source line 2255
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_con_status_value(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_get_con_status_value\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    dp_intf = (*(dp_link)).dp_intf;
    return (*(dp_intf)).con_status;
}

// source line 2269
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_link_id(mut vdev: *mut wlan_objmgr_vdev) -> u8 {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_get_link_id\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    return (*(dp_link)).link_id;
}

// source line 2281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_arp_stats(mut vdev: *mut wlan_objmgr_vdev) -> *mut dp_arp_stats {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_get_arp_stats\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_arp_stats);
    }
    dp_intf = (*(dp_link)).dp_intf;
    return (((&raw mut ((*(dp_intf)).dp_stats).arp_stats)) as *mut dp_arp_stats);
}

// source line 2295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_icmpv4_stats(mut vdev: *mut wlan_objmgr_vdev) -> *mut dp_icmpv4_stats {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_get_icmpv4_stats\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_icmpv4_stats);
    }
    dp_intf = (*(dp_link)).dp_intf;
    return (((&raw mut ((*(dp_intf)).dp_stats).icmpv4_stats)) as *mut dp_icmpv4_stats);
}

// source line 2309
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_tcp_stats(mut vdev: *mut wlan_objmgr_vdev) -> *mut dp_tcp_stats {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_get_tcp_stats\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tcp_stats);
    }
    dp_intf = (*(dp_link)).dp_intf;
    return (((&raw mut ((*(dp_intf)).dp_stats).tcp_stats)) as *mut dp_tcp_stats);
}

// source line 2323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_dns_stats(mut vdev: *mut wlan_objmgr_vdev) -> *mut dp_dns_stats {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_get_dns_stats\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_dns_stats);
    }
    dp_intf = (*(dp_link)).dp_intf;
    return (((&raw mut ((*(dp_intf)).dp_stats).dns_stats)) as *mut dp_dns_stats);
}

// source line 2337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_set_nud_stats_cb(mut psoc: *mut wlan_objmgr_psoc, mut cookie: *mut core::ffi::c_void) {
    let mut sb_ops: *mut wlan_dp_psoc_sb_ops = dp_intf_get_tx_ops(psoc);
    if (!(!(sb_ops).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get ops\0".as_ptr()) as *const u8), ((b"ucfg_dp_set_nud_stats_cb\0".as_ptr()) as *const u8));
        return;
    }
    (((*(sb_ops)).dp_arp_stats_register_event_handler).unwrap_unchecked())(psoc);
    (*(sb_ops)).arp_request_ctx = cookie;
}

// source line 2350
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_clear_nud_stats_cb(mut psoc: *mut wlan_objmgr_psoc) {
    let mut sb_ops: *mut wlan_dp_psoc_sb_ops = dp_intf_get_tx_ops(psoc);
    if (!(!(sb_ops).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get ops\0".as_ptr()) as *const u8), ((b"ucfg_dp_clear_nud_stats_cb\0".as_ptr()) as *const u8));
        return;
    }
    (((*(sb_ops)).dp_arp_stats_unregister_event_handler).unwrap_unchecked())(psoc);
}

// source line 2362
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_set_dump_dp_trace(mut cmd_type: u16, mut count: u16) {
    dp_set_dump_dp_trace(cmd_type, count);
}

// source line 2367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_current_throughput_level(mut psoc: *mut wlan_objmgr_psoc) -> i32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        return (0 as i32);
    }
    return ((dp_get_current_throughput_level(dp_ctx)) as i32);
}

// source line 2377
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_bus_bw_high_threshold(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        return (0 as u32);
    }
    return dp_get_bus_bw_high_threshold(dp_ctx);
}

// source line 2388
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_req_get_arp_stats(mut psoc: *mut wlan_objmgr_psoc, mut params: *mut dp_get_arp_stats_params) -> u32 {
    let mut sb_ops: *mut wlan_dp_psoc_sb_ops = dp_intf_get_tx_ops(psoc);
    if (!(!(sb_ops).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get ops\0".as_ptr()) as *const u8), ((b"ucfg_dp_req_get_arp_stats\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return (((*(sb_ops)).dp_get_arp_req_stats).unwrap_unchecked())(psoc, params);
}

// source line 2402
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_req_set_arp_stats(mut psoc: *mut wlan_objmgr_psoc, mut params: *mut dp_set_arp_stats_params) -> u32 {
    let mut sb_ops: *mut wlan_dp_psoc_sb_ops = dp_intf_get_tx_ops(psoc);
    if (!(!(sb_ops).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get ops\0".as_ptr()) as *const u8), ((b"ucfg_dp_req_set_arp_stats\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return (((*(sb_ops)).dp_set_arp_req_stats).unwrap_unchecked())(psoc, params);
}

// source line 2424
unsafe extern "C" fn ucfg_dp_register_direct_link_hdd_cbs(mut dp_ctx: *mut wlan_dp_psoc_context, mut cb_obj: *mut wlan_dp_psoc_callbacks) {
    ((*(dp_ctx)).dp_ops).dp_register_lpass_ssr_notifier = (*(cb_obj)).dp_register_lpass_ssr_notifier;
    ((*(dp_ctx)).dp_ops).dp_unregister_lpass_ssr_notifier = (*(cb_obj)).dp_unregister_lpass_ssr_notifier;
}

// source line 2450
#[inline(always)]
unsafe extern "C" fn ucfg_dp_register_ipa_wds_hdd_cbs(mut dp_ctx: *mut wlan_dp_psoc_context, mut cb_obj: *mut wlan_dp_psoc_callbacks) {
}

// source line 2458
#[inline(always)]
unsafe extern "C" fn ucfg_dp_register_stc_hdd_cbs(mut dp_ctx: *mut wlan_dp_psoc_context, mut cb_obj: *mut wlan_dp_psoc_callbacks) {
    ((*(dp_ctx)).dp_ops).send_flow_stats_event = (*(cb_obj)).send_flow_stats_event;
    ((*(dp_ctx)).dp_ops).send_flow_report_event = (*(cb_obj)).send_flow_report_event;
}

// source line 2472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_register_hdd_callbacks(mut psoc: *mut wlan_objmgr_psoc, mut cb_obj: *mut wlan_dp_psoc_callbacks) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP ctx is NULL\0".as_ptr()) as *const u8), ((b"ucfg_dp_register_hdd_callbacks\0".as_ptr()) as *const u8));
        return;
    }
    ((*(dp_ctx)).dp_ops).callback_ctx = (*(cb_obj)).callback_ctx;
    ((*(dp_ctx)).dp_ops).wlan_dp_sta_get_dot11mode = (*(cb_obj)).wlan_dp_sta_get_dot11mode;
    ((*(dp_ctx)).dp_ops).wlan_dp_get_ap_client_count = (*(cb_obj)).wlan_dp_get_ap_client_count;
    ((*(dp_ctx)).dp_ops).wlan_dp_sta_ndi_connected = (*(cb_obj)).wlan_dp_sta_ndi_connected;
    ((*(dp_ctx)).dp_ops).dp_any_adapter_connected = (*(cb_obj)).dp_any_adapter_connected;
    ((*(dp_ctx)).dp_ops).dp_send_svc_nlink_msg = (*(cb_obj)).dp_send_svc_nlink_msg;
    ((*(dp_ctx)).dp_ops).dp_pm_qos_update_request = (*(cb_obj)).dp_pm_qos_update_request;
    ((*(dp_ctx)).dp_ops).dp_pld_remove_pm_qos = (*(cb_obj)).dp_pld_remove_pm_qos;
    ((*(dp_ctx)).dp_ops).dp_pld_request_pm_qos = (*(cb_obj)).dp_pld_request_pm_qos;
    ((*(dp_ctx)).dp_ops).dp_pm_qos_add_request = (*(cb_obj)).dp_pm_qos_add_request;
    ((*(dp_ctx)).dp_ops).dp_pm_qos_remove_request = (*(cb_obj)).dp_pm_qos_remove_request;
    ((*(dp_ctx)).dp_ops).wlan_dp_display_tx_multiq_stats = (*(cb_obj)).wlan_dp_display_tx_multiq_stats;
    ((*(dp_ctx)).dp_ops).wlan_dp_display_netif_queue_history = (*(cb_obj)).wlan_dp_display_netif_queue_history;
    ((*(dp_ctx)).dp_ops).dp_send_mscs_action_frame = (*(cb_obj)).dp_send_mscs_action_frame;
    ((*(dp_ctx)).dp_ops).dp_pktlog_enable_disable = (*(cb_obj)).dp_pktlog_enable_disable;
    ((*(dp_ctx)).dp_ops).dp_is_roaming_in_progress = (*(cb_obj)).dp_is_roaming_in_progress;
    ((*(dp_ctx)).dp_ops).dp_is_ap_active = (*(cb_obj)).dp_is_ap_active;
    ((*(dp_ctx)).dp_ops).dp_disable_rx_ol_for_low_tput = (*(cb_obj)).dp_disable_rx_ol_for_low_tput;
    ((*(dp_ctx)).dp_ops).dp_napi_apply_throughput_policy = (*(cb_obj)).dp_napi_apply_throughput_policy;
    ((*(dp_ctx)).dp_ops).dp_is_link_adapter = (*(cb_obj)).dp_is_link_adapter;
    ((*(dp_ctx)).dp_ops).dp_get_pause_map = (*(cb_obj)).dp_get_pause_map;
    ((*(dp_ctx)).dp_ops).dp_nud_failure_work = (*(cb_obj)).dp_nud_failure_work;
    ((*(dp_ctx)).dp_ops).dp_get_tx_resource = (*(cb_obj)).dp_get_tx_resource;
    ((*(dp_ctx)).dp_ops).dp_get_tx_flow_low_watermark = (*(cb_obj)).dp_get_tx_flow_low_watermark;
    ((*(dp_ctx)).dp_ops).dp_get_tsf_time = (*(cb_obj)).dp_get_tsf_time;
    ((*(dp_ctx)).dp_ops).dp_tsf_timestamp_rx = (*(cb_obj)).dp_tsf_timestamp_rx;
    ((*(dp_ctx)).dp_ops).dp_fils_hlp_rx = (*(cb_obj)).dp_fils_hlp_rx;
    ((*(dp_ctx)).dp_ops).dp_gro_rx_legacy_get_napi = (*(cb_obj)).dp_gro_rx_legacy_get_napi;
    ((*(dp_ctx)).dp_ops).dp_get_netdev_by_vdev_mac = (*(cb_obj)).dp_get_netdev_by_vdev_mac;
    ((*(dp_ctx)).dp_ops).dp_nbuf_push_pkt = (*(cb_obj)).dp_nbuf_push_pkt;
    ((*(dp_ctx)).dp_ops).dp_rx_napi_gro_flush = (*(cb_obj)).dp_rx_napi_gro_flush;
    ((*(dp_ctx)).dp_ops).dp_rx_thread_napi_gro_flush = (*(cb_obj)).dp_rx_thread_napi_gro_flush;
    ((*(dp_ctx)).dp_ops).dp_rx_napi_gro_receive = (*(cb_obj)).dp_rx_napi_gro_receive;
    ((*(dp_ctx)).dp_ops).dp_lro_rx_cb = (*(cb_obj)).dp_lro_rx_cb;
    ((*(dp_ctx)).dp_ops).dp_register_rx_offld_flush_cb = (*(cb_obj)).dp_register_rx_offld_flush_cb;
    ((*(dp_ctx)).dp_ops).dp_rx_check_qdisc_configured = (*(cb_obj)).dp_rx_check_qdisc_configured;
    ((*(dp_ctx)).dp_ops).dp_is_gratuitous_arp_unsolicited_na = (*(cb_obj)).dp_is_gratuitous_arp_unsolicited_na;
    ((*(dp_ctx)).dp_ops).dp_send_rx_pkt_over_nl = (*(cb_obj)).dp_send_rx_pkt_over_nl;
    ((*(dp_ctx)).dp_ops).osif_dp_send_tcp_param_update_event = (*(cb_obj)).osif_dp_send_tcp_param_update_event;
    ((*(dp_ctx)).dp_ops).os_if_dp_nud_stats_info = (*(cb_obj)).os_if_dp_nud_stats_info;
    ((*(dp_ctx)).dp_ops).osif_dp_process_mic_error = (*(cb_obj)).osif_dp_process_mic_error;
    ((*(dp_ctx)).dp_ops).link_monitoring_cb = (*(cb_obj)).link_monitoring_cb;
    ((*(dp_ctx)).dp_ops).dp_get_ndev_by_vdev_id = (*(cb_obj)).dp_get_ndev_by_vdev_id;
    ucfg_dp_register_direct_link_hdd_cbs(dp_ctx, cb_obj);
    ucfg_dp_register_ipa_wds_hdd_cbs(dp_ctx, cb_obj);
    ucfg_dp_register_stc_hdd_cbs(dp_ctx, cb_obj);
    ((*(dp_ctx)).dp_ops).wlan_dp_haps_update_qtime_sync_period = (*(cb_obj)).wlan_dp_haps_update_qtime_sync_period;
}

// source line 2556
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_register_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut cb_obj: *mut wlan_dp_psoc_nb_ops) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP ctx is NULL\0".as_ptr()) as *const u8), ((b"ucfg_dp_register_event_handler\0".as_ptr()) as *const u8));
        return;
    }
    ((*(dp_ctx)).nb_ops).osif_dp_get_arp_stats_evt = (*(cb_obj)).osif_dp_get_arp_stats_evt;
}

// source line 2570
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_bus_bw_compute_interval(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP ctx is NULL\0".as_ptr()) as *const u8), ((b"ucfg_dp_get_bus_bw_compute_interval\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return ((*(dp_ctx)).dp_cfg).bus_bw_compute_interval;
}

// source line 2581
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_txrx_stats(mut vdev: *mut wlan_objmgr_vdev, mut dp_stats: *mut dp_tx_rx_stats) -> u32 {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut txrx_stats: *mut dp_tx_rx_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_rx_stats);
    let mut i: i32 = (0 as i32);
    let mut rx_mcast_drp: i32 = (0 as i32);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_get_txrx_stats\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dp_intf = (*(dp_link)).dp_intf;
    txrx_stats = (((&raw mut ((*(dp_intf)).dp_stats).tx_rx_stats)) as *mut dp_tx_rx_stats);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(dp_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_packets = ((*((((&raw mut (*(txrx_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_packets;
            ((*((((&raw mut (*(dp_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_dropped = ((*((((&raw mut (*(txrx_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_dropped;
            ((*((((&raw mut (*(dp_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_delivered = ((*((((&raw mut (*(txrx_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_delivered;
            ((*((((&raw mut (*(dp_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_refused = ((*((((&raw mut (*(txrx_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_refused;
            ((*((((&raw mut (*(dp_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).tx_called = ((*((((&raw mut (*(txrx_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).tx_called;
            ((*((((&raw mut (*(dp_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).tx_dropped = ((*((((&raw mut (*(txrx_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).tx_dropped;
            ((*((((&raw mut (*(dp_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).tx_orphaned = ((*((((&raw mut (*(txrx_stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).tx_orphaned;
        }
    }
    rx_mcast_drp = qdf_atomic_read((((&raw mut (*(txrx_stats)).rx_usolict_arp_n_mcast_drp)) as *mut atomic_t));
    qdf_atomic_set((((&raw mut (*(dp_stats)).rx_usolict_arp_n_mcast_drp)) as *mut atomic_t), rx_mcast_drp);
    (*(dp_stats)).rx_aggregated = (*(txrx_stats)).rx_aggregated;
    (*(dp_stats)).rx_gro_dropped = (*(txrx_stats)).rx_gro_dropped;
    (*(dp_stats)).rx_non_aggregated = (*(txrx_stats)).rx_non_aggregated;
    (*(dp_stats)).rx_gro_flush_skip = (*(txrx_stats)).rx_gro_flush_skip;
    (*(dp_stats)).rx_gro_low_tput_flush = (*(txrx_stats)).rx_gro_low_tput_flush;
    (*(dp_stats)).tx_timeout_cnt = (*(txrx_stats)).tx_timeout_cnt;
    (*(dp_stats)).cont_txtimeout_cnt = (*(txrx_stats)).cont_txtimeout_cnt;
    (*(dp_stats)).last_txtimeout = (*(txrx_stats)).last_txtimeout;
    return (0 as u32);
}

// source line 2620
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_net_dev_stats(mut vdev: *mut wlan_objmgr_vdev, mut stats: *mut net_device_stats) {
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_get_net_dev_stats\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    dp_get_net_dev_stats(dp_intf, stats);
}

// source line 2636
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_clear_net_dev_stats(mut dev: *mut net_device) {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    if core::hint::unlikely((!(!(dp_ctx).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP context not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_clear_net_dev_stats\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    dp_intf = dp_get_intf_by_netdev(dp_ctx, dev);
    if core::hint::unlikely((!(!(dp_intf).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP interface not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_clear_net_dev_stats\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    dp_clear_net_dev_stats(dp_intf);
}

// source line 2656
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_reset_cont_txtimeout_cnt(mut vdev: *mut wlan_objmgr_vdev) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_reset_cont_txtimeout_cnt\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    (((*(dp_intf)).dp_stats).tx_rx_stats).cont_txtimeout_cnt = (0 as u32);
}

// source line 2670
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_set_rx_thread_affinity(mut psoc: *mut wlan_objmgr_psoc) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    let mut cfg: *mut wlan_dp_psoc_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_cfg);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP ctx is NULL\0".as_ptr()) as *const u8), ((b"ucfg_dp_set_rx_thread_affinity\0".as_ptr()) as *const u8));
        return;
    }
    cfg = (((&raw mut (*(dp_ctx)).dp_cfg)) as *mut wlan_dp_psoc_cfg);
    if ((*(cfg)).rx_thread_affinity_mask) != 0 {
        cds_set_rx_thread_cpu_mask((((*(cfg)).rx_thread_affinity_mask) as u8));
    }
    if ((*(cfg)).rx_thread_ul_affinity_mask) != 0 {
        cds_set_rx_thread_ul_cpu_mask((((*(cfg)).rx_thread_ul_affinity_mask) as u8));
    }
}

// source line 2688
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_disable_rx_ol_val(mut psoc: *mut wlan_objmgr_psoc, mut disable_conc: *mut u8, mut disable_low_tput: *mut u8) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP context\0".as_ptr()) as *const u8), ((b"ucfg_dp_get_disable_rx_ol_val\0".as_ptr()) as *const u8));
        return;
    }
    (*(disable_conc)) = ((qdf_atomic_read((((&raw mut (*(dp_ctx)).disable_rx_ol_in_concurrency)) as *mut atomic_t))) as u8);
    (*(disable_low_tput)) = ((qdf_atomic_read((((&raw mut (*(dp_ctx)).disable_rx_ol_in_low_tput)) as *mut atomic_t))) as u8);
}

// source line 2702
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_rx_aggregation_val(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP context\0".as_ptr()) as *const u8), ((b"ucfg_dp_get_rx_aggregation_val\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return ((qdf_atomic_read((((&raw mut ((*(dp_ctx)).dp_agg_param).rx_aggregation)) as *mut atomic_t))) as u32);
}

// source line 2713
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_set_rx_aggregation_val(mut psoc: *mut wlan_objmgr_psoc, mut value: u32) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP context\0".as_ptr()) as *const u8), ((b"ucfg_dp_set_rx_aggregation_val\0".as_ptr()) as *const u8));
        return;
    }
    qdf_atomic_set((((&raw mut ((*(dp_ctx)).dp_agg_param).rx_aggregation)) as *mut atomic_t), (((!((!((value) != 0))))) as i32));
}

// source line 2725
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_set_tc_based_dyn_gro(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP ctx is NULL\0".as_ptr()) as *const u8), ((b"ucfg_dp_set_tc_based_dyn_gro\0".as_ptr()) as *const u8));
        return;
    }
    ((*(dp_ctx)).dp_agg_param).tc_based_dyn_gro = value;
}

// source line 2736
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_runtime_disable_rx_thread(mut vdev: *mut wlan_objmgr_vdev, mut value: bool) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut soc: *mut cdp_soc_t = ((__cds_get_context((((71 as i32)) as u32), ((b"ucfg_dp_runtime_disable_rx_thread\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_runtime_disable_rx_thread\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    if core::hint::unlikely((!(!(dp_intf).is_null()))) {
        return;
    }
    dp_ctx = (*(dp_intf)).dp_ctx;
    if core::hint::unlikely((!(!(dp_ctx).is_null()))) {
        return;
    }
    if (!((*(dp_ctx)).enable_dp_rx_threads)) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: rx_thread is not enabled\0".as_ptr()) as *const u8), ((b"ucfg_dp_runtime_disable_rx_thread\0".as_ptr()) as *const u8));
        return;
    }
    qdf_atomic_inc((((&raw mut (*(dp_intf)).num_active_task)) as *mut atomic_t));
    if (((((*(dp_intf)).runtime_disable_rx_thread) as i32)) != (((value) as i32))) {
        (*(dp_intf)).runtime_disable_rx_thread = value;
        dp_txrx_flush_pkts_by_vdev_id(soc, (*(dp_link)).link_id);
    }
    qdf_atomic_dec((((&raw mut (*(dp_intf)).num_active_task)) as *mut atomic_t));
}

// source line 2773
unsafe extern "C" fn dp_flush_fisa_entries_by_vdev(mut vdev: *mut wlan_objmgr_vdev) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (*(dp_link)).dp_intf;
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut soc: *mut cdp_soc_t = ((__cds_get_context((((71 as i32)) as u32), ((b"dp_flush_fisa_entries_by_vdev\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    if core::hint::unlikely((!(!(soc).is_null()))) {
        return;
    }
    dp_ctx = (*(dp_intf)).dp_ctx;
    if core::hint::unlikely((!(!(dp_ctx).is_null()))) {
        return;
    }
    qdf_atomic_inc((((&raw mut (*(dp_intf)).num_active_task)) as *mut atomic_t));
    if wlan_dp_cfg_is_rx_fisa_enabled((((&raw mut (*(dp_ctx)).dp_cfg)) as *mut wlan_dp_psoc_cfg)) {
        wlan_dp_rx_fisa_flush_by_vdev_id(((((soc) as *mut dp_soc)) as *mut core::ffi::c_void), (*(dp_link)).link_id);
    }
    qdf_atomic_dec((((&raw mut (*(dp_intf)).num_active_task)) as *mut atomic_t));
}

// source line 2797
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_fisa_route_to_latency_sensitive_reo(mut vdev: *mut wlan_objmgr_vdev, mut value: bool) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_fisa_route_to_latency_sensitive_reo\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    if core::hint::unlikely((!(!(dp_intf).is_null()))) {
        return;
    }
    dp_ctx = (*(dp_intf)).dp_ctx;
    if core::hint::unlikely((!(!(dp_ctx).is_null()))) {
        return;
    }
    if (((((*(dp_intf)).route_to_latency_sensitive_reo) as i32)) != (((value) as i32))) {
        if (!(dp_is_fisa_in_cmem(dp_ctx))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lsr feature not supported\0".as_ptr()) as *const u8), ((b"ucfg_dp_fisa_route_to_latency_sensitive_reo\0".as_ptr()) as *const u8));
            return;
        }
        (*(dp_intf)).route_to_latency_sensitive_reo = value;
        dp_flush_fisa_entries_by_vdev(vdev);
    }
}

// source line 2828
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_runtime_disable_rx_fisa_aggr(mut vdev: *mut wlan_objmgr_vdev, mut value: bool) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_runtime_disable_rx_fisa_aggr\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    if (((((*(dp_intf)).runtime_disable_rx_fisa_aggr) as i32)) != (((value) as i32))) {
        (*(dp_intf)).runtime_disable_rx_fisa_aggr = value;
    }
}

// source line 2856
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_napi_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP context\0".as_ptr()) as *const u8), ((b"ucfg_dp_get_napi_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(dp_ctx)).napi_enable;
}

// source line 2867
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_set_tc_ingress_prio(mut psoc: *mut wlan_objmgr_psoc, mut value: u32) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP ctx is NULL\0".as_ptr()) as *const u8), ((b"ucfg_dp_set_tc_ingress_prio\0".as_ptr()) as *const u8));
        return;
    }
    ((*(dp_ctx)).dp_agg_param).tc_ingress_prio = value;
}

// source line 2878
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_nud_fail_data_stall_evt_enabled() -> bool {
    return dp_is_data_stall_event_enabled((((262144 as u64)) as u32));
}

// source line 2883
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_fw_data_stall_evt_enabled() -> u32 {
    return ((cdp_cfg_get(((__cds_get_context((((71 as i32)) as u32), ((b"ucfg_dp_fw_data_stall_evt_enabled\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), (0 as u32))) & ((2147549183 as u32)));
}

// source line 2889
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_event_eapol_log(mut nbuf: *mut sk_buff, mut dir: u32) {
    dp_event_eapol_log(nbuf, dir);
}

// source line 2895
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_softap_inspect_dhcp_packet(mut vdev: *mut wlan_objmgr_vdev, mut nbuf: *mut sk_buff, mut dir: u32) -> u32 {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_softap_inspect_dhcp_packet\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return ((dp_softap_inspect_dhcp_packet(dp_link, nbuf, dir)) as u32);
}

// source line 2909
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_ucfg_enable_link_monitoring(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut threshold: u32) {
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"dp_ucfg_enable_link_monitoring\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    ((*(dp_intf)).link_monitoring).rx_linkspeed_threshold = threshold;
    ((*(dp_intf)).link_monitoring).enabled = (((1 as i32)) as u8);
}

// source line 2928
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_ucfg_disable_link_monitoring(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"dp_ucfg_disable_link_monitoring\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    ((*(dp_intf)).link_monitoring).enabled = (0 as u8);
    ((*(dp_intf)).link_monitoring).rx_linkspeed_threshold = (0 as u32);
}

// source line 2947
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_traffic_end_indication_get(mut vdev: *mut wlan_objmgr_vdev, mut info: *mut dp_traffic_end_indication) -> u32 {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_traffic_end_indication_get\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dp_intf = (*(dp_link)).dp_intf;
    (*(info)).enabled = ((*(dp_intf)).traffic_end_ind).enabled;
    (*(info)).def_dscp = ((*(dp_intf)).traffic_end_ind).def_dscp;
    (*(info)).spl_dscp = ((*(dp_intf)).traffic_end_ind).spl_dscp;
    return (0 as u32);
}

// source line 2968
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_traffic_end_indication_set(mut vdev: *mut wlan_objmgr_vdev, mut info: dp_traffic_end_indication) -> u32 {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut vdev_param: cdp_config_param_t = core::mem::zeroed::<cdp_config_param_t>();
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_traffic_end_indication_set\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dp_intf = (*(dp_link)).dp_intf;
    (*(dp_intf)).traffic_end_ind = info;
    __qdf_trace_noop((((69 as i32)) as u32), ((b"enabled:%u default dscp:%u special dscp:%u\0".as_ptr()) as *const u8), ((((*(dp_intf)).traffic_end_ind).enabled) as i32), ((((*(dp_intf)).traffic_end_ind).def_dscp) as i32), ((((*(dp_intf)).traffic_end_ind).spl_dscp) as i32));
    (vdev_param).cdp_vdev_param_traffic_end_ind = (info).enabled;
    if (cdp_txrx_set_vdev_param(((__cds_get_context((((71 as i32)) as u32), ((b"ucfg_dp_traffic_end_indication_set\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), (*(dp_link)).link_id, (((28 as i32)) as u32), vdev_param)) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set traffic end indication param on DP vdev\0".as_ptr()) as *const u8), ((b"ucfg_dp_traffic_end_indication_set\0".as_ptr()) as *const u8));
    }
    return (0 as u32);
}

// source line 2998
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_traffic_end_indication_update_dscp(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut dscp: *mut u8) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((97 as i32)) as u32));
                if (!(!(vdev).is_null())) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                dp_link = dp_get_vdev_priv_obj(vdev);
                if (!(!(dp_link).is_null())) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_traffic_end_indication_update_dscp\0".as_ptr()) as *const u8));
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                dp_intf = (*(dp_link)).dp_intf;
                if (!(((*(dp_intf)).traffic_end_ind).enabled)) {
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                if (((((*(dscp))) as i32)) == (((((*(dp_intf)).traffic_end_ind).spl_dscp) as i32))) {
                    (*(dscp)) = ((*(dp_intf)).traffic_end_ind).def_dscp;
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: end
            1 => {
                wlan_objmgr_vdev_release_ref(vdev, (((97 as i32)) as u32));
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            2 => {
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 3027
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_prealloc_init(mut ctrl_psoc: *mut cdp_ctrl_objmgr_psoc) -> u32 {
    wlan_dp_select_profile_cfg(((ctrl_psoc) as *mut wlan_objmgr_psoc));
    return dp_prealloc_init(ctrl_psoc);
}

// source line 3033
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_prealloc_deinit() {
    dp_prealloc_deinit();
}

// source line 3039
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_prealloc_get_consistent_mem_unaligned(mut size: u64, mut base_addr: *mut u64, mut ring_type: u32) -> *mut core::ffi::c_void {
    return dp_prealloc_get_consistent_mem_unaligned(size, base_addr, ring_type);
}

// source line 3047
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_prealloc_put_consistent_mem_unaligned(mut va_unaligned: *mut core::ffi::c_void) {
    dp_prealloc_put_consistent_mem_unaligned(va_unaligned);
}

// source line 3052
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_prealloc_get_multi_pages(mut desc_type: u32, mut elem_size: u64, mut elem_num: u16, mut pages: *mut qdf_mem_multi_page_t, mut cacheable: bool) {
    dp_prealloc_get_multi_pages(desc_type, elem_size, elem_num, pages, cacheable);
}

// source line 3061
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_prealloc_put_multi_pages(mut desc_type: u32, mut pages: *mut qdf_mem_multi_page_t) {
    dp_prealloc_put_multi_pages(desc_type, pages);
}

// source line 3069
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_rx_skip_fisa(mut value: u32) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    if !(dp_ctx).is_null() {
        dp_rx_skip_fisa(dp_ctx, value);
    }
}

// source line 3081
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_direct_link_init(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP context not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_direct_link_init\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return dp_direct_link_init(dp_ctx);
}

// source line 3093
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_direct_link_deinit(mut psoc: *mut wlan_objmgr_psoc, mut is_ssr: bool) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP context not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_direct_link_deinit\0".as_ptr()) as *const u8));
        return;
    }
    dp_direct_link_deinit(dp_ctx, is_ssr);
}

// source line 3106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_wfds_handle_request_mem_ind(mut mem_msg: *mut wlan_qmi_wfds_mem_ind_msg) {
    dp_wfds_handle_request_mem_ind(mem_msg);
}

// source line 3112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_wfds_handle_ipcc_map_n_cfg_ind(mut ipcc_msg: *mut wlan_qmi_wfds_ipcc_map_n_cfg_ind_msg) {
    dp_wfds_handle_ipcc_map_n_cfg_ind(ipcc_msg);
}

// source line 3117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_wfds_new_server() -> u32 {
    return dp_wfds_new_server();
}

// source line 3122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_wfds_del_server() {
    dp_wfds_del_server();
}

// source line 3127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_config_direct_link(mut dev: *mut net_device, mut config_direct_link: bool, mut enable_low_latency: bool) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    dp_ctx = dp_get_context();
    if (!(!(dp_ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    dp_intf = dp_get_intf_by_netdev(dp_ctx, dev);
    if (!(!(dp_intf).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP interface\0".as_ptr()) as *const u8), ((b"ucfg_dp_config_direct_link\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return dp_config_direct_link(dp_intf, config_direct_link, enable_low_latency);
}

// source line 3149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_set_lpass_ssr_notif_hdl(mut psoc: *mut wlan_objmgr_psoc, mut handle: *mut core::ffi::c_void) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (((!(!(dp_ctx).is_null()))) || ((!(!((*(dp_ctx)).dp_direct_link_ctx).is_null())))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid DP or DP direct link context\0".as_ptr()) as *const u8), ((b"ucfg_dp_set_lpass_ssr_notif_hdl\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*((*(dp_ctx)).dp_direct_link_ctx)).lpass_ssr_notif_hdl = handle;
    return (0 as u32);
}

// source line 3163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_lpass_ssr_notif_hdl(mut psoc: *mut wlan_objmgr_psoc) -> *mut core::ffi::c_void {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (((!(!(dp_ctx).is_null()))) || ((!(!((*(dp_ctx)).dp_direct_link_ctx).is_null())))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid DP or DP direct link context\0".as_ptr()) as *const u8), ((b"ucfg_dp_get_lpass_ssr_notif_hdl\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    return (*((*(dp_ctx)).dp_direct_link_ctx)).lpass_ssr_notif_hdl;
}

// source line 3176
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_direct_link_handle_lpass_ssr_notif(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (((!(!(dp_ctx).is_null()))) || ((!(!((*(dp_ctx)).dp_direct_link_ctx).is_null())))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid DP or DP direct link context\0".as_ptr()) as *const u8), ((b"ucfg_dp_direct_link_handle_lpass_ssr_notif\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return dp_direct_link_handle_lpass_ssr_notif(dp_ctx);
}

// source line 3189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_bus_suspend(mut soc: *mut cdp_soc_t, mut pdev_id: u8) -> u32 {
    return __wlan_dp_bus_suspend(soc, pdev_id);
}

// source line 3194
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_bus_resume(mut soc: *mut cdp_soc_t, mut pdev_id: u8) -> u32 {
    return __wlan_dp_bus_resume(soc, pdev_id);
}

// source line 3199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_txrx_soc_attach(mut params: *mut dp_txrx_soc_attach_params, mut is_wifi3_0_target: *mut bool) -> *mut core::ffi::c_void {
    return wlan_dp_txrx_soc_attach(params, is_wifi3_0_target);
}

// source line 3205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_txrx_soc_detach(mut soc: *mut cdp_soc_t) {
    wlan_dp_txrx_soc_detach(soc);
    return;
}

// source line 3210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_txrx_set_default_affinity(mut psoc: *mut wlan_objmgr_psoc) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP context not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_txrx_set_default_affinity\0".as_ptr()) as *const u8));
        return;
    }
    wlan_dp_lb_set_default_affinity(dp_ctx);
}

// source line 3222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_txrx_attach_target(mut soc: *mut cdp_soc_t, mut pdev_id: u8) -> u32 {
    return wlan_dp_txrx_attach_target(soc, pdev_id);
}

// source line 3227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_txrx_pdev_attach(mut soc: *mut cdp_soc_t) -> u32 {
    return wlan_dp_txrx_pdev_attach(soc);
}

// source line 3232
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_txrx_pdev_detach(mut soc: *mut cdp_soc_t, mut pdev_id: u8, mut force: i32) -> u32 {
    return wlan_dp_txrx_pdev_detach(soc, pdev_id, force);
}

// source line 3238
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_txrx_init(mut soc: *mut cdp_soc_t, mut pdev_id: u8, mut config: *mut dp_txrx_config) -> u32 {
    return dp_txrx_init(soc, pdev_id, config);
}

// source line 3244
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_txrx_deinit(mut soc: *mut cdp_soc_t) -> u32 {
    return dp_txrx_deinit(soc);
}

// source line 3249
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_txrx_ext_dump_stats(mut soc: *mut cdp_soc_t, mut stats_id: u8) -> u32 {
    return dp_txrx_ext_dump_stats(soc, stats_id);
}

// source line 3255
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_haps_dump_stats(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return dp_print_haps_stats(psoc);
}

// source line 3260
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_haps_clear_stats(mut psoc: *mut wlan_objmgr_psoc) {
    dp_clear_haps_stats(psoc);
    return;
}

// source line 3265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_haps_set_fail_safe_timeout(mut dev: *mut net_device, mut is_default: bool, mut timeout: u16) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    dp_ctx = dp_get_context();
    if (!(!(dp_ctx).is_null())) {
        return;
    }
    dp_intf = dp_get_intf_by_netdev(dp_ctx, dev);
    if (!(!(dp_intf).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP interface\0".as_ptr()) as *const u8), ((b"ucfg_dp_haps_set_fail_safe_timeout\0".as_ptr()) as *const u8));
        return;
    }
    dp_haps_set_fail_safe_timeout(dp_intf, is_default, timeout);
    return;
}

// source line 3284
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_txrx_set_cpu_mask(mut soc: *mut cdp_soc_t, mut new_mask: *mut cpumask) -> u32 {
    return dp_txrx_set_cpu_mask(soc, new_mask);
}

// source line 3291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_per_link_peer_stats(mut soc: *mut cdp_soc_t, mut vdev_id: u8, mut peer_mac: *mut u8, mut peer_stats: *mut cdp_peer_stats, mut peer_type: u32, mut num_link: u8) -> u32 {
    return cdp_host_get_per_link_peer_stats(soc, vdev_id, peer_mac, peer_stats, peer_type, num_link);
}

// source line 3311
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_get_vdev_stats(mut soc: *mut cdp_soc_t, mut vdev_id: u8, mut buf: *mut cdp_vdev_stats) -> u32 {
    return ((cdp_host_get_vdev_stats(soc, vdev_id, buf, ((1 as i32)) != 0)) as u32);
}

// source line 3318
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_lapb_handle_app_ind(mut nbuf: *mut sk_buff) -> u32 {
    return wlan_dp_lapb_handle_app_ind(nbuf);
}

// source line 3324
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_ml_mon_supported() -> bool {
    return wlan_dp_ml_mon_supported();
}

// source line 3329
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_set_mon_conf_flags(mut psoc: *mut wlan_objmgr_psoc, mut flags: u32) {
    let mut val: cdp_config_param_t = core::mem::zeroed::<cdp_config_param_t>();
    let mut status: u32 = 0 as u32;
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set flag %d, dp_ctx NULL\0".as_ptr()) as *const u8), ((b"ucfg_dp_set_mon_conf_flags\0".as_ptr()) as *const u8), flags);
        return;
    }
    (*(dp_ctx)).monitor_flag = flags;
    if (!(!((*(dp_ctx)).cdp_soc).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Failed to set flag %d, cdp_soc NULL\0".as_ptr()) as *const u8), ((b"ucfg_dp_set_mon_conf_flags\0".as_ptr()) as *const u8), flags);
        return;
    }
    (val).cdp_monitor_flag = ((flags) as u8);
    status = cdp_txrx_set_psoc_param((*(dp_ctx)).cdp_soc, (((27 as i32)) as u32), val);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set flag %d status %d\0".as_ptr()) as *const u8), ((b"ucfg_dp_set_mon_conf_flags\0".as_ptr()) as *const u8), flags, status);
    }
}

// source line 3360
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_recover_mon_conf_flags(mut psoc: *mut wlan_objmgr_psoc) {
    let mut val: cdp_config_param_t = core::mem::zeroed::<cdp_config_param_t>();
    let mut status: u32 = 0 as u32;
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set flag dp_ctx NULL\0".as_ptr()) as *const u8), ((b"ucfg_dp_recover_mon_conf_flags\0".as_ptr()) as *const u8));
        return;
    }
    (val).cdp_monitor_flag = (((*(dp_ctx)).monitor_flag) as u8);
    status = cdp_txrx_set_psoc_param((*(dp_ctx)).cdp_soc, (((27 as i32)) as u32), val);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set flag %d status %d\0".as_ptr()) as *const u8), ((b"ucfg_dp_recover_mon_conf_flags\0".as_ptr()) as *const u8), (*(dp_ctx)).monitor_flag, status);
    }
}

// source line 3380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_rx_aggr_dis_req(mut vdev: *mut wlan_objmgr_vdev, mut id: u32, mut disable: bool) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link Null, vdev_id: %u client id:%u disable:%u\0".as_ptr()) as *const u8), ((b"ucfg_dp_rx_aggr_dis_req\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), id, ((disable) as i32));
        return;
    }
    wlan_dp_rx_aggr_dis_req((*(dp_link)).dp_intf, id, disable);
}

// source line 3395
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_ipa_ctrl_debug_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut is_ipa_ctrl_debug_supported: u8 = (((*(cfg_psoc_get_values(psoc))).__CFG_DP_IPA_DEBUG_ENABLE_internal) as u8);
    if ((((is_ipa_ctrl_debug_supported) as i32)) == ((1 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 3429
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_set_def_tidmap_prty(mut vdev: *mut wlan_objmgr_vdev, mut pri: u32) -> i32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut soc_txrx_handle: *mut cdp_soc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
    let mut value: cdp_config_param_t = { let mut __init: cdp_config_param_t = core::mem::zeroed();
__init.cdp_peer_param_nawds = ((0 as i32)) != 0;
__init };
    let mut status: u32 = 0 as u32;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null vdev\0".as_ptr()) as *const u8), ((b"ucfg_dp_set_def_tidmap_prty\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"ucfg_dp_set_def_tidmap_prty\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc = wlan_pdev_get_psoc(pdev);
    soc_txrx_handle = ((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t);
    if (!(!(soc_txrx_handle).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp handle is null\0".as_ptr()) as *const u8), ((b"ucfg_dp_set_def_tidmap_prty\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (value).cdp_pdev_param_tidmap_prty = ((pri) as u8);
    status = cdp_txrx_set_pdev_param(soc_txrx_handle, wlan_objmgr_pdev_get_pdev_id(pdev), (((18 as i32)) as u32), value);
    return qdf_status_to_os_return(status);
}

// source line 3466
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_set_ipv4_addr(mut vdev: *mut wlan_objmgr_vdev, mut ip_addr: *mut u8) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"ucfg_dp_set_ipv4_addr\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_copy((((((&raw mut (*((*(dp_link)).dp_intf)).ipv4_addr)) as *mut [u8; 4])) as *mut core::ffi::c_void), ((ip_addr) as *const core::ffi::c_void), (((4 as i32)) as u32));
}

