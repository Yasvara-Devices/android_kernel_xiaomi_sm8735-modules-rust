// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_mlo
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_mlo.c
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
    pub static mut mlo_osif_ops: mlo_osif_ext_ops = unsafe { { let mut __init: mlo_osif_ext_ops = core::mem::zeroed();
__init.mlo_mgr_osif_update_bss_info = Some(hdd_cm_save_connected_links_info);
__init.mlo_mgr_osif_update_mac_addr = Some(hdd_link_switch_vdev_mac_addr_update);
__init.mlo_roam_osif_update_mac_addr = Some(hdd_roam_vdev_mac_addr_update);
__init.mlo_mgr_osif_link_rej_update_mac_addr = Some(hdd_link_rej_mac_addr_update);
__init.mlo_mgr_osif_link_switch_notification = Some(hdd_adapter_link_switch_notification);
__init } };
    pub static mut link_switch_vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    #[unsafe(no_mangle)]
    pub static ml_link_state_config_policy: [nla_policy; 3] = unsafe { { let mut __init: [nla_policy; 3] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init[2].r#type = (((3 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static ml_link_state_request_policy: [nla_policy; 6] = unsafe { { let mut __init: [nla_policy; 6] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[2].r#type = (((3 as i32)) as u8);
__init[3].r#type = (((8 as i32)) as u8);
__init[4].r#type = (((1 as i32)) as u8);
__init } };
}
use __globals::mlo_osif_ops;
use __globals::link_switch_vdev_sync;
pub use __globals::ml_link_state_config_policy;
pub use __globals::ml_link_state_request_policy;

// source line 252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_adapter_set_ml_adapter(mut adapter: *mut hdd_adapter) {
    hdd_mlo_adapter_info::__bf_set_is_ml_adapter((((&raw mut (*(adapter)).mlo_adapter_info)) as *mut hdd_mlo_adapter_info), (((1 as i32)) as u32));
}

// source line 266
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_mlo_mgr_register_osif_ops() -> u32 {
    let mut mlo_mgr_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    return wlan_mlo_mgr_register_osif_ext_ops(mlo_mgr_ctx, (((&raw mut (mlo_osif_ops))) as *mut mlo_osif_ext_ops));
}

// source line 273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_mlo_mgr_unregister_osif_ops() -> u32 {
    let mut mlo_mgr_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    return wlan_mlo_mgr_unregister_osif_ext_ops(mlo_mgr_ctx);
}

// source line 282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_adapter_link_switch_notification(mut vdev: *mut wlan_objmgr_vdev, mut non_trans_vdev_id: u8, mut is_start_notify: bool) -> u32 {
    let mut errno: i32 = 0 as i32;
    let mut found: bool = ((0 as i32)) != 0;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut iter_link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    osif_priv = wlan_vdev_get_ospriv(vdev);
    if (!(!(osif_priv).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid osif priv\0".as_ptr()) as *const u8), ((b"hdd_adapter_link_switch_notification\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((((is_start_notify) as i32)) != 0) && (!(link_switch_vdev_sync).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Previous trans ops not stopped\0".as_ptr()) as *const u8), ((b"hdd_adapter_link_switch_notification\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        osif_vdev_sync_trans_stop(link_switch_vdev_sync);
        link_switch_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
        return (((4 as i32)) as u32);
    }
    link_info = (((*(osif_priv)).legacy_osif_priv) as *mut wlan_hdd_link_info);
    adapter = (*(link_info)).adapter;
    if (((((*(link_info)).vdev_id) as i32)) != ((((*((*(adapter)).deflink)).vdev_id) as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Deflink VDEV %d not equals current VDEV %d\0".as_ptr()) as *const u8), ((b"hdd_adapter_link_switch_notification\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32), (((*(link_info)).vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    if is_start_notify {
        errno = __osif_vdev_sync_op_start((*(adapter)).dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_adapter_link_switch_notification\0".as_ptr()) as *const u8));
        if (errno) != 0 {
            return (((16 as i32)) as u32);
        }
    }
    if ((((non_trans_vdev_id) as i32)) != ((255 as i32))) {
        {
            iter_link_info = (if !(adapter).is_null() { (((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info) });
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = iter_link_info; let __nv = (__old).wrapping_offset(1); iter_link_info = __nv; __old }; }
                if !((((!((!(!(iter_link_info).is_null()))))) && (((((((((((iter_link_info) as usize as isize).wrapping_sub(((((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info)) as usize as isize)) / (core::mem::size_of::<wlan_hdd_link_info>().max(1) as isize))) as i64)) as u64)) < ((3 as u64)))))) { break '__kf_loop_1; }
                if ((((non_trans_vdev_id) as i32)) == ((((*(iter_link_info)).vdev_id) as i32))) {
                    (*(adapter)).deflink = iter_link_info;
                    found = ((1 as i32)) != 0;
                    break '__kf_loop_1;
                }
            }
        }
    } else {
        found = ((1 as i32)) != 0;
    }
    if is_start_notify {
        link_switch_vdev_sync = vdev_sync;
    } else {
        if !(link_switch_vdev_sync).is_null() {
            __osif_vdev_sync_op_stop(link_switch_vdev_sync, ((b"hdd_adapter_link_switch_notification\0".as_ptr()) as *const u8));
            link_switch_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
        }
    }
    return (((if (((found) as i32)) != 0 { (0 as i32) } else { (16 as i32) })) as u32);
}

// source line 345
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_mlo_t2lm_register_callback(mut vdev: *mut wlan_objmgr_vdev) {
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        return;
    }
    wlan_register_t2lm_link_update_notify_handler(Some(hdd_mlo_dev_t2lm_notify_link_update), (*(vdev)).mlo_dev_ctx);
}

// source line 355
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_mlo_t2lm_unregister_callback(mut vdev: *mut wlan_objmgr_vdev) {
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        return;
    }
    wlan_unregister_t2lm_link_update_notify_handler((*(vdev)).mlo_dev_ctx, (0 as u8));
}

// source line 363
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_derive_link_address_from_mld(mut psoc: *mut wlan_objmgr_psoc, mut mld_addr: *mut qdf_mac_addr, mut link_addr_list: *mut qdf_mac_addr, mut max_idx: u8) -> u32 {
    let mut last_byte: u8 = 0 as u8;
    let mut temp_byte: u8 = 0 as u8;
    let mut idx: u8 = 0 as u8;
    let mut start_idx: u8 = (0 as u8);
    let mut new_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut link_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    if (((((((((((!(!(psoc).is_null()))) || ((!(!(mld_addr).is_null()))))) || ((!(!(link_addr_list).is_null()))))) || ((!((max_idx) != 0))))) || (((((max_idx) as i32)) > ((3 as i32)))))) || ((((qdf_is_macaddr_zero(((mld_addr) as *const qdf_mac_addr))) as i32)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid values\0".as_ptr()) as *const u8), ((b"hdd_derive_link_address_from_mld\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_copy_macaddr((((&raw mut (new_addr))) as *mut qdf_mac_addr), ((mld_addr) as *const qdf_mac_addr));
    { let __lp = ((((((&raw mut (new_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u8))); *__lp = __nv; __nv };
    link_addr = link_addr_list;
    last_byte = (*((((&raw mut (*(mld_addr)).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"MLD addr: %pM\0".as_ptr()) as *const u8), (((&raw mut (*(mld_addr)).bytes)) as *mut u8));
    if wlan_mlme_get_sta_same_link_mld_addr(psoc) {
        qdf_copy_macaddr(link_addr, ((mld_addr) as *const qdf_mac_addr));
        { let __old = link_addr; let __nv = (__old).wrapping_offset(1); link_addr = __nv; __old };
        { let __old = start_idx; let __nv = (__old).wrapping_add(1); start_idx = __nv; __old };
    }
    {
        idx = start_idx;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as i32)) < (((max_idx) as i32)))) { break '__kf_loop_1; }
            temp_byte = ((((((((((((last_byte) as i32)) >> (((4 as i32)) as u32))) & ((7 as i32)))).wrapping_add(((idx) as i32)))) & ((7 as i32)))) as u8);
            (*((((&raw mut (new_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = ((((((last_byte) as i32)).wrapping_add(((temp_byte) as i32)))) as u8);
            { let __lp = ((((((&raw mut (new_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old ^ ((((128 as i32)) as u8))); *__lp = __nv; __nv };
            qdf_copy_macaddr(link_addr, (((((&raw mut (new_addr))) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            { let __old = link_addr; let __nv = (__old).wrapping_offset(1); link_addr = __nv; __old };
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Derived link addr: %pM, idx: %d\0".as_ptr()) as *const u8), (((&raw mut (new_addr).bytes)) as *mut u8), ((idx) as i32));
        }
    }
    return (0 as u32);
}

// source line 410
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_adapter_restore_link_vdev_map(mut adapter: *mut hdd_adapter, mut same_vdev_mac_map: bool) -> bool {
    let mut i: i32 = 0 as i32;
    let mut mapping_changed: bool = ((0 as i32)) != 0;
    let mut link_flags: u64 = 0 as u64;
    let mut vdev_id: u8 = 0 as u8;
    let mut cur_link_idx: u8 = 0 as u8;
    let mut temp_link_idx: u8 = (0 as u8);
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut temp_link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut temp_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    {
        link_info = (if !(adapter).is_null() { (((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info) });
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old }; }
            if !((((!((!(!(link_info).is_null()))))) && (((((((((((link_info) as usize as isize).wrapping_sub(((((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info)) as usize as isize)) / (core::mem::size_of::<wlan_hdd_link_info>().max(1) as isize))) as i64)) as u64)) < ((3 as u64)))))) { break '__kf_loop_1; }
            cur_link_idx = hdd_adapter_get_index_of_link_info(link_info);
            if (((((*((((&raw mut (*(adapter)).curr_link_info_map)) as *mut u8)).wrapping_offset((cur_link_idx) as isize))) as i32)) == (((cur_link_idx) as i32))) {
                continue '__kf_loop_1;
            }
            {
                i = ((((cur_link_idx) as i32)).wrapping_add((1 as i32)));
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((3 as i32)))) { break '__kf_loop_2; }
                    if (((((*((((&raw mut (*(adapter)).curr_link_info_map)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == (((cur_link_idx) as i32))) {
                        temp_link_idx = ((i) as u8);
                        break '__kf_loop_2;
                    }
                }
            }
            if ((i) == ((3 as i32))) {
                continue '__kf_loop_1;
            }
            temp_link_info = (((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset((temp_link_idx) as isize))) as *mut wlan_hdd_link_info);
            qdf_spin_lock_bh((((&raw mut (*(temp_link_info)).vdev_lock)) as *mut qdf_spinlock), ((b"hdd_adapter_restore_link_vdev_map\0".as_ptr()) as *const u8));
            vdev = (*(temp_link_info)).vdev;
            vdev_id = (*(temp_link_info)).vdev_id;
            (*(temp_link_info)).vdev = (*(link_info)).vdev;
            (*(temp_link_info)).vdev_id = (*(link_info)).vdev_id;
            qdf_spin_unlock_bh((((&raw mut (*(temp_link_info)).vdev_lock)) as *mut qdf_spinlock));
            if !((*(temp_link_info)).vdev).is_null() {
                osif_priv = wlan_vdev_get_ospriv((*(temp_link_info)).vdev);
                if !(osif_priv).is_null() {
                    (*(osif_priv)).legacy_osif_priv = ((temp_link_info) as *mut core::ffi::c_void);
                }
            }
            qdf_spin_lock_bh((((&raw mut (*(link_info)).vdev_lock)) as *mut qdf_spinlock), ((b"hdd_adapter_restore_link_vdev_map\0".as_ptr()) as *const u8));
            (*(link_info)).vdev = vdev;
            (*(link_info)).vdev_id = vdev_id;
            qdf_spin_unlock_bh((((&raw mut (*(link_info)).vdev_lock)) as *mut qdf_spinlock));
            if !((*(link_info)).vdev).is_null() {
                osif_priv = wlan_vdev_get_ospriv((*(link_info)).vdev);
                if !(osif_priv).is_null() {
                    (*(osif_priv)).legacy_osif_priv = ((link_info) as *mut core::ffi::c_void);
                }
            }
            if same_vdev_mac_map {
                qdf_copy_macaddr((((&raw mut (temp_mac))) as *mut qdf_mac_addr), (((((&raw mut (*(temp_link_info)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                qdf_copy_macaddr((((&raw mut (*(temp_link_info)).link_addr)) as *mut qdf_mac_addr), (((((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                qdf_copy_macaddr((((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr), (((((&raw mut (temp_mac))) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            }
            link_flags = (*(temp_link_info)).link_flags;
            (*(temp_link_info)).link_flags = (*(link_info)).link_flags;
            (*(link_info)).link_flags = link_flags;
            (*((((&raw mut (*(adapter)).curr_link_info_map)) as *mut u8)).wrapping_offset((temp_link_idx) as isize)) = (*((((&raw mut (*(adapter)).curr_link_info_map)) as *mut u8)).wrapping_offset((cur_link_idx) as isize));
            (*((((&raw mut (*(adapter)).curr_link_info_map)) as *mut u8)).wrapping_offset((cur_link_idx) as isize)) = cur_link_idx;
            if (!(mapping_changed)) {
                mapping_changed = ((1 as i32)) != 0;
            }
        }
    }
    hdd_adapter_disable_all_links(adapter, (!(same_vdev_mac_map)));
    return mapping_changed;
}

// source line 515
unsafe extern "C" fn hdd_mlo_dev_ctxt_update(mut adapter: *mut hdd_adapter, mut old_mld: *mut qdf_mac_addr, mut new_addr: *mut qdf_mac_addr) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (((((qdf_is_macaddr_zero(((old_mld) as *const qdf_mac_addr))) as i32)) != 0) || ((((qdf_is_macaddr_zero(((new_addr) as *const qdf_mac_addr))) as i32)) != 0)) {
        return;
    }
    psoc = wlan_vdev_get_psoc((*((*(adapter)).deflink)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get psoc\0".as_ptr()) as *const u8), ((b"hdd_mlo_dev_ctxt_update\0".as_ptr()) as *const u8));
        return;
    }
    if ((cdp_mlo_dev_ctxt_destroy(((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t), (((((((&raw mut (*(old_mld)).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8))) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to destroy DP MLO Dev ctxt\0".as_ptr()) as *const u8), ((b"hdd_mlo_dev_ctxt_update\0".as_ptr()) as *const u8));
    }
    if ((cdp_mlo_dev_ctxt_create(((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t), (((((((&raw mut (*(new_addr)).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8))) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create DP MLO Dev ctxt\0".as_ptr()) as *const u8), ((b"hdd_mlo_dev_ctxt_update\0".as_ptr()) as *const u8));
    }
}

// source line 544
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_update_vdev_mac_address(mut adapter: *mut hdd_adapter, mut mac_addr: qdf_mac_addr) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut update_self_peer: bool = false;
    let mut status: u32 = 0 as u32;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut addr_list: [*mut u8; 4] = { let mut __init: [*mut u8; 4] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
    let mut link_addrs: [qdf_mac_addr; 3] = { let mut __init: [qdf_mac_addr; 3] = core::mem::zeroed();
__init };
    let mut old_mld: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc((*((*(adapter)).deflink)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get psoc\0".as_ptr()) as *const u8), ((b"hdd_update_vdev_mac_address\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((hdd_mlo_adapter_info::__bf_get_is_ml_adapter((((&raw mut (*(adapter)).mlo_adapter_info)) as *const hdd_mlo_adapter_info))) != 0)) {
        let mut mld_addr: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (0 as u8);
__init.bytes[1] = (0 as u8);
__init.bytes[2] = (0 as u8);
__init.bytes[3] = (0 as u8);
__init.bytes[4] = (0 as u8);
__init.bytes[5] = (0 as u8);
__init };
        ret = hdd_dynamic_mac_address_set((*(adapter)).deflink, mac_addr, mld_addr, ((1 as i32)) != 0, ((0 as i32)) != 0);
        return ret;
    }
    status = hdd_derive_link_address_from_mld((*(hdd_ctx)).psoc, (((&raw mut (mac_addr))) as *mut qdf_mac_addr), (((((((&raw mut (link_addrs))) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))) as *mut qdf_mac_addr), (((3 as i32)) as u8));
    if (((0 as u32)) != (status)) {
        return qdf_status_to_os_return(status);
    }
    hdd_adapter_restore_link_vdev_map(adapter, ((0 as i32)) != 0);
    i = (0 as i32);
    {
        { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
            if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_1; }
            idx = ((hdd_adapter_get_index_of_link_info(link_info)) as i32);
            (*((((&raw mut (addr_list))) as *mut *mut u8)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((((((&raw mut ((*((((&raw mut (link_addrs))) as *mut qdf_mac_addr)).wrapping_offset((idx) as isize))).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
        }
    }
    status = sme_check_for_duplicate_session((*(hdd_ctx)).mac_handle, (((((((&raw mut (addr_list))) as *mut *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut *mut u8));
    if (((0 as u32)) != (status)) {
        return qdf_status_to_os_return(status);
    }
    old_mld = ((wlan_vdev_mlme_get_mldaddr((*((*(adapter)).deflink)).vdev)) as *mut qdf_mac_addr);
    i = (0 as i32);
    {
        link_info = (if !(adapter).is_null() { (((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info) });
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old }; }
            if !((((!((!(!(link_info).is_null()))))) && (((((((((((link_info) as usize as isize).wrapping_sub(((((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info)) as usize as isize)) / (core::mem::size_of::<wlan_hdd_link_info>().max(1) as isize))) as i64)) as u64)) < ((3 as u64)))))) { break '__kf_loop_2; }
            if ((cdp_mlo_dev_ctxt_detach(((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t), (*(link_info)).vdev_id, (((((((&raw mut (*(old_mld)).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8))) != ((0 as u32))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach DP vdev %d from DP MLO Dev ctxt\0".as_ptr()) as *const u8), ((b"hdd_update_vdev_mac_address\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"detach vdev_id %d%pM\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (((&raw mut (*(old_mld)).bytes)) as *mut u8));
            qdf_copy_macaddr((((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr), (((((((((&raw mut (link_addrs))) as *mut qdf_mac_addr)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize))) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        }
    }
    hdd_mlo_dev_ctxt_update(adapter, old_mld, (((&raw mut (mac_addr))) as *mut qdf_mac_addr));
    {
        { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
            if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_3; }
            idx = ((hdd_adapter_get_index_of_link_info(link_info)) as i32);
            update_self_peer = ((if ((link_info) == ((*(adapter)).deflink)) { (1 as i32) } else { (0 as i32) })) != 0;
            ret = hdd_dynamic_mac_address_set(link_info, (*((((&raw mut (link_addrs))) as *mut qdf_mac_addr)).wrapping_offset((idx) as isize)), mac_addr, update_self_peer, ((0 as i32)) != 0);
            if (ret) != 0 {
                return ret;
            }
            if ((cdp_mlo_dev_ctxt_attach(((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t), (*(link_info)).vdev_id, (((((((&raw mut (mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8))) != ((0 as u32))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach DP vdev %d from DP MLO Dev ctxt\0".as_ptr()) as *const u8), ((b"hdd_update_vdev_mac_address\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"attach vdev_id %d%pM\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (((&raw mut (mac_addr).bytes)) as *mut u8));
            qdf_copy_macaddr((((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr), (((((((((&raw mut (link_addrs))) as *mut qdf_mac_addr)).wrapping_offset((idx) as isize))) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        }
    }
    hdd_adapter_update_mlo_mgr_mac_addr(adapter);
    return ret;
}

// source line 734
unsafe extern "C" fn __wlan_hdd_cfg80211_process_ml_link_state(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    '__lbl_release_ref: {
        ret = (0 as i32);
        dev = (*(wdev)).netdev;
        adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
        hdd_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*((*(wdev)).netdev)).name)) as *mut u8));
        if (__hdd_validate_adapter(adapter, ((b"__wlan_hdd_cfg80211_process_ml_link_state\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        hdd_ctx = (*(adapter)).hdd_ctx;
        if (!(!(hdd_ctx).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(adapter)).device_mode) != ((0 as u32))) {
            return ((22 as i32)).wrapping_neg();
        }
        vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((6 as i32)) as u32), ((b"__wlan_hdd_cfg80211_process_ml_link_state\0".as_ptr()) as *const u8));
        if (!(!(vdev).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
            break '__lbl_release_ref;
        }
        ret = wlan_handle_mlo_link_state_operation(adapter, wiphy, vdev, hdd_ctx, data, data_len);
    } // label: release_ref
    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"__wlan_hdd_cfg80211_process_ml_link_state\0".as_ptr()) as *const u8));
    return ret;
    0 as i32
}

// source line 773
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_process_ml_link_state(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_process_ml_link_state\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_process_ml_link_state(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_process_ml_link_state\0".as_ptr()) as *const u8));
    return errno;
}

// source line 792
#[inline(always)]
unsafe extern "C" fn ml_link_state_resp_cb(mut ev: *mut ml_link_state_info_event, mut cookie: *mut core::ffi::c_void) {
    let mut r#priv: *mut ml_link_state_info_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_link_state_info_event);
    let mut request: *mut osif_request = osif_request_get(cookie);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"ml_link_state_resp_cb\0".as_ptr()) as *const u8));
        return;
    }
    r#priv = ((osif_request_priv(request)) as *mut ml_link_state_info_event);
    qdf_mem_copy(((r#priv) as *mut core::ffi::c_void), ((ev) as *const core::ffi::c_void), (((44u64)) as u32));
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 813
unsafe extern "C" fn hdd_get_ml_link_state_response_len(mut event: *const ml_link_state_info_event) -> u32 {
    let mut len: u32 = (0 as u32);
    let mut info_len: u32 = (0 as u32);
    len = (((((16 as u64)) as i32)) as u32);
    { let __old = len; let __nv = __old.wrapping_add((((8 as u64)) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((8 as u64)) as u32)); len = __nv; __nv };
    info_len = (((((4 as u64)) as i32)) as u32);
    { let __old = info_len; let __nv = __old.wrapping_add((((5 as u64)) as u32)); info_len = __nv; __nv };
    { let __old = info_len; let __nv = __old.wrapping_add((((8 as u64)) as u32)); info_len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((((((4 as u64)) as i32)) as u32)).wrapping_add(((info_len).wrapping_mul((((*(event)).num_mlo_vdev_link_info) as u32)))))); len = __nv; __nv };
    return len;
}

// source line 839
unsafe extern "C" fn hdd_ml_generate_link_state_resp_nlmsg(mut skb: *mut sk_buff, mut psoc: *mut wlan_objmgr_psoc, mut params: *mut ml_link_state_info_event, mut num_link_info: u32) -> i32 {
    let mut nla_config_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut nla_config_params: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut i: u32 = (0 as u32);
    let mut attr: u32 = 0 as u32;
    let mut errno: i32 = 0 as i32;
    let mut value: u32 = 0 as u32;
    attr = (((2 as i32)) as u32);
    value = ((ucfg_mlme_get_ml_link_control_mode(psoc, (*(params)).vdev_id)) as u32);
    errno = nla_put_u32(skb, ((attr) as i32), value);
    if (errno) != 0 {
        return errno;
    }
    attr = (((5 as i32)) as u32);
    value = (0 as u32);
    errno = nla_put_u32(skb, ((attr) as i32), value);
    if (errno) != 0 {
        return errno;
    }
    attr = (((3 as i32)) as u32);
    nla_config_attr = nla_nest_start(skb, ((attr) as i32));
    if (!(!(nla_config_attr).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_link_info))) { break '__kf_loop_1; }
            nla_config_params = nla_nest_start(skb, ((attr) as i32));
            if (!(!(nla_config_params).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            attr = (((1 as i32)) as u32);
            value = ml_link_info::__bf_get_link_id((((((((&raw mut (*(params)).link_info)) as *mut ml_link_info)).wrapping_offset((i) as isize))) as *const ml_link_info));
            errno = nla_put_u8(skb, ((attr) as i32), ((value) as u8));
            if (errno) != 0 {
                return errno;
            }
            attr = (((2 as i32)) as u32);
            value = ml_link_info::__bf_get_link_status((((((((&raw mut (*(params)).link_info)) as *mut ml_link_info)).wrapping_offset((i) as isize))) as *const ml_link_info));
            errno = nla_put_u32(skb, ((attr) as i32), value);
            if (errno) != 0 {
                return errno;
            }
            nla_nest_end(skb, nla_config_params);
        }
    }
    nla_nest_end(skb, nla_config_attr);
    return (0 as i32);
}

// source line 895
unsafe extern "C" fn link_state_status_id_to_str(mut status: u32) -> *mut u8 {
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            return ((b"LINK_INFO_EVENT_SUCCESS\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"LINK_INFO_EVENT_REJECT_FAILURE\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"LINK_INFO_EVENT_REJECT_VDEV_NOT_UP\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"LINK_INFO_EVENT_REJECT_ROAMING_IN_PROGRESS\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"LINK_INFO_EVENT_REJECT_NON_MLO_CONNECTION\0".as_ptr()) as *mut u8);
        },
        _ => {}
    }
    return ((b"Undefined link state status ID\0".as_ptr()) as *mut u8);
}

// source line 913
unsafe extern "C" fn wlan_hdd_link_state_request_needed(mut adapter: *mut hdd_adapter) -> bool {
    let mut link_state_cached_duration: u64 = (0 as u64);
    link_state_cached_duration = ((((qdf_system_ticks_to_msecs(qdf_system_ticks())) as u64)).wrapping_sub((*(adapter)).link_state_cached_timestamp));
    if ((link_state_cached_duration) <= ((*((*((*(adapter)).hdd_ctx)).config)).link_state_cache_expiry_time)) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 929
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_update_link_state_cached_timestamp(mut adapter: *mut hdd_adapter) {
    (*(adapter)).link_state_cached_timestamp = ((qdf_system_ticks_to_msecs(qdf_system_ticks())) as u64);
}

// source line 937
unsafe extern "C" fn wlan_hdd_cached_link_state_request(mut adapter: *mut hdd_adapter, mut wiphy: *mut wiphy, mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut link_state_event: ml_link_state_info_event = core::mem::zeroed::<ml_link_state_info_event>();
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut skb_len: i32 = 0 as i32;
    let mut reply_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut errno: i32 = 0 as i32;
    let mut mld_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut link_iter: u8 = 0 as u8;
    let mut ml_link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut mlo_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    '__lbl_free_skb: {
        status = (((4 as i32)) as u32);
        link_state_event = { let mut __init: ml_link_state_info_event = core::mem::zeroed();
__init.status = (0 as u32);
__init };
        reply_skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        link_iter = (0 as u8);
        mlo_ctx = (*(vdev)).mlo_dev_ctx;
        if (!(!(mlo_ctx).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null mlo_dev_ctx\0".as_ptr()) as *const u8), ((b"wlan_hdd_cached_link_state_request\0".as_ptr()) as *const u8));
            return ((((22 as i32)).wrapping_neg()) as u32);
        }
        {
            link_info = (if !(adapter).is_null() { (((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info) });
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old }; }
                if !((((!((!(!(link_info).is_null()))))) && (((((((((((link_info) as usize as isize).wrapping_sub(((((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info)) as usize as isize)) / (core::mem::size_of::<wlan_hdd_link_info>().max(1) as isize))) as i64)) as u64)) < ((3 as u64)))))) { break '__kf_loop_1; }
                if ((((link_iter) as i32)) >= ((3 as i32))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid number of link info\0".as_ptr()) as *const u8), ((b"wlan_hdd_cached_link_state_request\0".as_ptr()) as *const u8));
                    return ((((22 as i32)).wrapping_neg()) as u32);
                }
                sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
                ml_link_info::__bf_set_link_id((((((((&raw mut (link_state_event).link_info)) as *mut ml_link_info)).wrapping_offset((link_iter) as isize))) as *mut ml_link_info), ((((*(sta_ctx)).conn_info).ieee_link_id) as u32));
                ml_link_info::__bf_set_vdev_id((((((((&raw mut (link_state_event).link_info)) as *mut ml_link_info)).wrapping_offset((link_iter) as isize))) as *mut ml_link_info), (((*(link_info)).vdev_id) as u32));
                ((*((((&raw mut (link_state_event).link_info)) as *mut ml_link_info)).wrapping_offset((link_iter) as isize))).chan_freq = ((*(sta_ctx)).conn_info).chan_freq;
                if ((((*(sta_ctx)).conn_info).ieee_link_id) == ((255 as i32))) {
                    continue '__kf_loop_1;
                }
                ml_link_info = mlo_mgr_get_ap_link_by_link_id(mlo_ctx, ((*(sta_ctx)).conn_info).ieee_link_id);
                if (!(!(ml_link_info).is_null())) {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"link: %d info does not exist\0".as_ptr()) as *const u8), ((*(sta_ctx)).conn_info).ieee_link_id);
                    return ((((22 as i32)).wrapping_neg()) as u32);
                }
                ml_link_info::__bf_set_link_status((((((((&raw mut (link_state_event).link_info)) as *mut ml_link_info)).wrapping_offset((link_iter) as isize))) as *mut ml_link_info), (((*(ml_link_info)).is_link_active) as u32));
                { let __old = link_iter; let __nv = (__old).wrapping_add(1); link_iter = __nv; __old };
                __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"vdev id %d sta_ctx->conn_info.ieee_link_id %d is_mlo_vdev_active %d \0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), ((*(sta_ctx)).conn_info).ieee_link_id, (((*(ml_link_info)).is_link_active) as i32));
            }
        }
        (link_state_event).num_mlo_vdev_link_info = ((link_iter) as u16);
        (link_state_event).vdev_id = wlan_vdev_get_id(vdev);
        (link_state_event).status = (0 as u32);
        mld_addr = ((wlan_vdev_mlme_get_mldaddr(vdev)) as *mut qdf_mac_addr);
        (link_state_event).mldaddr = (*(mld_addr));
        __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"cached link_state_resp: vdev id %d status %d num %d MAC addr %pM\0".as_ptr()) as *const u8), (((link_state_event).vdev_id) as i32), (link_state_event).status, (((link_state_event).num_mlo_vdev_link_info) as i32), (((&raw mut ((link_state_event).mldaddr).bytes)) as *mut u8));
        skb_len = ((hdd_get_ml_link_state_response_len((((((&raw mut (link_state_event))) as *mut ml_link_state_info_event)) as *const ml_link_state_info_event))) as i32);
        reply_skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, skb_len);
        if (!(!(reply_skb).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get stats - alloc reply_skb failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_cached_link_state_request\0".as_ptr()) as *const u8));
            status = (((2 as i32)) as u32);
            return status;
        }
        status = ((hdd_ml_generate_link_state_resp_nlmsg(reply_skb, psoc, (((&raw mut (link_state_event))) as *mut ml_link_state_info_event), (((link_state_event).num_mlo_vdev_link_info) as u32))) as u32);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to pack nl response\0".as_ptr()) as *const u8), ((b"wlan_hdd_cached_link_state_request\0".as_ptr()) as *const u8));
            break '__lbl_free_skb;
        }
        errno = cfg80211_vendor_cmd_reply(reply_skb);
        return qdf_status_from_os_return(errno);
    } // label: free_skb
    kfree_skb(reply_skb);
    return (0 as u32);
    0 as u32
}

// source line 1034
unsafe extern "C" fn wlan_hdd_link_state_request(mut adapter: *mut hdd_adapter, mut wiphy: *mut wiphy, mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut errno: i32 = 0 as i32;
    let mut skb_len: i32 = 0 as i32;
    let mut reply_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut link_state_event: *mut ml_link_state_info_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_link_state_info_event);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut info: ml_link_state_cmd_info = core::mem::zeroed::<ml_link_state_cmd_info>();
    let mut num_info: i32 = 0 as i32;
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((44u64)) as u32);
__init.timeout_ms = (((3000 as i32)) as u32);
__init.dealloc = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
__init } };
    '__lbl_free_event: {
        '__lbl_free_skb: {
            reply_skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            status = (((4 as i32)) as u32);
            link_state_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_link_state_info_event);
            info = { let mut __init: ml_link_state_cmd_info = core::mem::zeroed();
__init.request_cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
            num_info = (0 as i32);
            if (((((!(!(wiphy).is_null()))) || ((!(!(vdev).is_null()))))) || ((!(wlan_vdev_mlme_is_mlo_vdev(vdev))))) {
                return status;
            }
            if (((*(adapter)).device_mode) != ((0 as u32))) {
                return (0 as u32);
            }
            if (!(wlan_hdd_link_state_request_needed(adapter))) {
                __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"sending cached link state request\0".as_ptr()) as *const u8));
                status = wlan_hdd_cached_link_state_request(adapter, wiphy, psoc, vdev);
                return status;
            }
            request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
            if (!(!(request).is_null())) {
                return (((2 as i32)) as u32);
            }
            cookie = osif_request_cookie(request);
            link_state_event = ((osif_request_priv(request)) as *mut ml_link_state_info_event);
            (info).request_cookie = cookie;
            (info).ml_link_state_resp_cb = Some(ml_link_state_resp_cb);
            status = mlo_get_link_state_register_resp_cb(vdev, (((&raw mut (info))) as *mut ml_link_state_cmd_info));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register resp callback: %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_link_state_request\0".as_ptr()) as *const u8), status);
                status = ((qdf_status_to_os_return(status)) as u32);
                break '__lbl_free_event;
            }
            status = ml_post_get_link_state_msg(vdev);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to post scheduler msg\0".as_ptr()) as *const u8), ((b"wlan_hdd_link_state_request\0".as_ptr()) as *const u8));
                break '__lbl_free_event;
            }
            status = ((osif_request_wait_for_response(request)) as u32);
            if (status) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wait failed or timed out ret: %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_link_state_request\0".as_ptr()) as *const u8), status);
                break '__lbl_free_event;
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"ml_link_state_resp: vdev id %d status %d num %d MAC addr %pM\0".as_ptr()) as *const u8), (((*(link_state_event)).vdev_id) as i32), (*(link_state_event)).status, (((*(link_state_event)).num_mlo_vdev_link_info) as i32), (((&raw mut ((*(link_state_event)).mldaddr).bytes)) as *mut u8));
            if (((0 as u32)) != ((*(link_state_event)).status)) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"ml_link_state_status failed %s\0".as_ptr()) as *const u8), link_state_status_id_to_str((*(link_state_event)).status));
                break '__lbl_free_event;
            }
            {
                num_info = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = num_info; let __nv = (__old).wrapping_add(1); num_info = __nv; __old }; }
                    if !(((num_info) < ((((*(link_state_event)).num_mlo_vdev_link_info) as i32)))) { break '__kf_loop_1; }
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"ml_link_state_resp: chan_freq %d vdev_id %d link_id %d link_status %d\0".as_ptr()) as *const u8), ((*((((&raw mut (*(link_state_event)).link_info)) as *mut ml_link_info)).wrapping_offset((num_info) as isize))).chan_freq, ((ml_link_info::__bf_get_vdev_id((((((((&raw mut (*(link_state_event)).link_info)) as *mut ml_link_info)).wrapping_offset((num_info) as isize))) as *const ml_link_info))) as i32), ((ml_link_info::__bf_get_link_id((((((((&raw mut (*(link_state_event)).link_info)) as *mut ml_link_info)).wrapping_offset((num_info) as isize))) as *const ml_link_info))) as i32), ((ml_link_info::__bf_get_link_status((((((((&raw mut (*(link_state_event)).link_info)) as *mut ml_link_info)).wrapping_offset((num_info) as isize))) as *const ml_link_info))) as i32));
                }
            }
            hdd_update_link_state_cached_timestamp(adapter);
            skb_len = ((hdd_get_ml_link_state_response_len(((link_state_event) as *const ml_link_state_info_event))) as i32);
            reply_skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, skb_len);
            if (!(!(reply_skb).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get stats - alloc reply_skb failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_link_state_request\0".as_ptr()) as *const u8));
                status = (((2 as i32)) as u32);
                break '__lbl_free_event;
            }
            status = ((hdd_ml_generate_link_state_resp_nlmsg(reply_skb, psoc, link_state_event, (((*(link_state_event)).num_mlo_vdev_link_info) as u32))) as u32);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to pack nl response\0".as_ptr()) as *const u8), ((b"wlan_hdd_link_state_request\0".as_ptr()) as *const u8));
                break '__lbl_free_skb;
            }
            osif_request_put(request);
            errno = cfg80211_vendor_cmd_reply(reply_skb);
            return qdf_status_from_os_return(errno);
        } // label: free_skb
        kfree_skb(reply_skb);
    } // label: free_event
    osif_request_put(request);
    return status;
    0 as u32
}

// source line 1154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_handle_mlo_link_state_operation(mut adapter: *mut hdd_adapter, mut wiphy: *mut wiphy, mut vdev: *mut wlan_objmgr_vdev, mut hdd_ctx: *mut hdd_context, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut tb: [*mut nlattr; 6] = core::mem::zeroed::<[*mut nlattr; 6]>();
    let mut tb2: [*mut nlattr; 3] = core::mem::zeroed::<[*mut nlattr; 3]>();
    let mut ml_link_op: u32 = 0 as u32;
    let mut link_oper_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut mode_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut curr_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut num_link_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut rem_len: i32 = (0 as i32);
    let mut rc: i32 = 0 as i32;
    let mut attr_id: u32 = 0 as u32;
    let mut ml_config_state: u32 = 0 as u32;
    let mut ml_active_num_links: u8 = 0 as u8;
    let mut ml_link_control_mode: u8 = 0 as u8;
    let mut ml_config_link_id: u8 = 0 as u8;
    let mut num_links: u8 = (0 as u8);
    let mut vdev_id: u8 = ((*(vdev)).vdev_objmgr).vdev_id;
    let mut link_id_list: [u8; 3] = { let mut __init: [u8; 3] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut config_state_list: [u32; 3] = { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut status: u32 = 0 as u32;
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (5 as i32), ((data) as *const nlattr), data_len, (((&raw const (ml_link_state_request_policy))) as *const nla_policy))) != 0 {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d: invalid mlo link state attr\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return ((22 as i32)).wrapping_neg();
    }
    attr_id = (((1 as i32)) as u32);
    link_oper_attr = (*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize));
    if (!(!(link_oper_attr).is_null())) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d: link state op not specified\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return ((22 as i32)).wrapping_neg();
    }
    ml_link_op = ((nla_get_u8(((link_oper_attr) as *const nlattr))) as u32);
    match ((ml_link_op) as i128) {
        0 => '__kf_sw_1: {
            status = wlan_hdd_link_state_request(adapter, wiphy, (*(hdd_ctx)).psoc, vdev);
            return qdf_status_to_os_return(status);
        },
        1 => '__kf_sw_1: {
            if policy_mgr_is_set_link_in_progress((*(hdd_ctx)).psoc) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d: change link already in progress\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                return ((16 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d: Invalid op type:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ml_link_op);
            return ((22 as i32)).wrapping_neg();
        },
    }
    attr_id = (((2 as i32)) as u32);
    mode_attr = (*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize));
    if (!(!(mode_attr).is_null())) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d: ml links control mode attr not present\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return ((22 as i32)).wrapping_neg();
    }
    ml_link_control_mode = nla_get_u8(((mode_attr) as *const nlattr));
    match ((((ml_link_control_mode) as i32)) as i128) {
        0 => '__kf_sw_2: {
            status = ucfg_policy_mgr_clear_ml_links_settings_in_fw((*(hdd_ctx)).psoc, vdev_id);
            if (((0 as u32)) != (status)) {
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_2;
        },
        1 => '__kf_sw_2: {
            attr_id = (((3 as i32)) as u32);
            if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))).is_null())) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d: state config attr not present\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                return ((22 as i32)).wrapping_neg();
            }
            {
                { { let __v: *mut nlattr = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))) as *const nlattr))) as *mut nlattr); curr_attr = __v; __v }; { let __v: i32 = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))) as *const nlattr))) as i32); rem_len = __v; __v } };
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut nlattr = nla_next(((curr_attr) as *const nlattr), (((&raw mut (rem_len))) as *mut i32)); curr_attr = __v; __v }; }
                    if !((nla_ok(((curr_attr) as *const nlattr), rem_len)) != 0) { break '__kf_loop_3; }
                    rc = wlan_cfg80211_nla_parse_nested((((&raw mut (tb2))) as *mut *mut nlattr), (2 as i32), ((curr_attr) as *const nlattr), (((&raw const (ml_link_state_config_policy))) as *const nla_policy));
                    if (rc) != 0 {
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d: nested attr not present\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                        return ((22 as i32)).wrapping_neg();
                    }
                    attr_id = (((1 as i32)) as u32);
                    if (!(!((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))).is_null())) {
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d: link id attr not present\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                        return ((22 as i32)).wrapping_neg();
                    }
                    ml_config_link_id = nla_get_u8((((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))) as *const nlattr));
                    attr_id = (((2 as i32)) as u32);
                    if (!(!((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))).is_null())) {
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d: config attr not present\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                        return ((22 as i32)).wrapping_neg();
                    }
                    ml_config_state = nla_get_u32((((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize))) as *const nlattr));
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d: ml_link_id %d, ml_link_state:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((ml_config_link_id) as i32), ml_config_state);
                    (*((((&raw mut (link_id_list))) as *mut u8)).wrapping_offset((num_links) as isize)) = ml_config_link_id;
                    (*((((&raw mut (config_state_list))) as *mut u32)).wrapping_offset((num_links) as isize)) = ml_config_state;
                    { let __old = num_links; let __nv = (__old).wrapping_add(1); num_links = __nv; __old };
                    if ((((num_links) as i32)) >= ((3 as i32))) {
                        break '__kf_loop_3;
                    }
                }
            }
            status = ucfg_policy_mgr_update_mlo_links_based_on_linkid((*(hdd_ctx)).psoc, vdev_id, num_links, (((&raw mut (link_id_list))) as *mut u8), (((&raw mut (config_state_list))) as *mut u32));
            if (((0 as u32)) != (status)) {
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_2;
        },
        2 => '__kf_sw_2: {
            attr_id = (((4 as i32)) as u32);
            num_link_attr = (*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((attr_id) as isize));
            if (!(!(num_link_attr).is_null())) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"number of active state links not specified\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            ml_active_num_links = nla_get_u8(((num_link_attr) as *const nlattr));
            __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d: ml_active_num_links: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((ml_active_num_links) as i32));
            if ((((ml_active_num_links) as i32)) > ((3 as i32))) {
                return ((22 as i32)).wrapping_neg();
            }
            status = ucfg_policy_mgr_update_active_mlo_num_links((*(hdd_ctx)).psoc, vdev_id, ml_active_num_links);
            if (((0 as u32)) != (status)) {
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d: invalid ml_link_control_mode: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((ml_link_control_mode) as i32));
            return ((22 as i32)).wrapping_neg();
        },
    }
    ucfg_mlme_set_ml_link_control_mode((*(hdd_ctx)).psoc, vdev_id, ml_link_control_mode);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev: %d, processed link state command successfully\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    return (0 as i32);
}

// source line 1315
unsafe extern "C" fn hdd_get_t2lm_setup_event_len() -> u32 {
    let mut len: u32 = (0 as u32);
    let mut info_len: u32 = (0 as u32);
    len = (((((16 as u64)) as i32)) as u32);
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((6 as i32))) as u32)); len = __nv; __nv };
    info_len = (((((4 as u64)) as i32)) as u32);
    { let __old = info_len; let __nv = __old.wrapping_add((((6 as u64)) as u32)); info_len = __nv; __nv };
    { let __old = info_len; let __nv = __old.wrapping_add((((6 as u64)) as u32)); info_len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((((((4 as u64)) as i32)) as u32)).wrapping_add(((info_len).wrapping_mul((((8 as i32)) as u32)))))); len = __nv; __nv };
    return len;
}

// source line 1339
unsafe extern "C" fn hdd_t2lm_pack_nl_response(mut skb: *mut sk_buff, mut vdev: *mut wlan_objmgr_vdev, mut t2lm: *mut wlan_t2lm_info, mut mld_addr: qdf_mac_addr) -> u32 {
    let mut config_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut config_params: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut i: u32 = (0 as u32);
    let mut attr: u32 = 0 as u32;
    let mut attr1: u32 = 0 as u32;
    let mut errno: i32 = 0 as i32;
    let mut value: u32 = 0 as u32;
    let mut tid_num: u8 = 0 as u8;
    attr = (((1 as i32)) as u32);
    if (nla_put(skb, ((attr) as i32), (6 as i32), (((((&raw mut (mld_addr).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put mac_addr\0".as_ptr()) as *const u8), ((b"hdd_t2lm_pack_nl_response\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (*(t2lm)).default_link_mapping {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"update mld addr for default mapping\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    attr = (((2 as i32)) as u32);
    config_attr = nla_nest_start(skb, ((attr) as i32));
    if (!(!(config_attr).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start error\0".as_ptr()) as *const u8), ((b"hdd_t2lm_pack_nl_response\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    match (((*(t2lm)).direction) as i128) {
        1 => '__kf_sw_1: {
            {
                tid_num = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = tid_num; let __nv = (__old).wrapping_add(1); tid_num = __nv; __old }; }
                    if !(((((tid_num) as i32)) < ((8 as i32)))) { break '__kf_loop_2; }
                    config_params = nla_nest_start(skb, ((((tid_num) as i32)).wrapping_add((1 as i32))));
                    if (!(!(config_params).is_null())) {
                        return ((((22 as i32)).wrapping_neg()) as u32);
                    }
                    attr1 = (((1 as i32)) as u32);
                    value = (((*((((&raw mut (*(t2lm)).ieee_link_map_tid)) as *mut u16)).wrapping_offset((i) as isize))) as u32);
                    errno = nla_put_u16(skb, ((attr1) as i32), ((value) as u16));
                    if (errno) != 0 {
                        return ((errno) as u32);
                    }
                    attr1 = (((2 as i32)) as u32);
                    value = (0 as u32);
                    errno = nla_put_u16(skb, ((attr1) as i32), ((value) as u16));
                    if (errno) != 0 {
                        return ((errno) as u32);
                    }
                    nla_nest_end(skb, config_params);
                }
            }
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            {
                tid_num = (0 as u8);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = tid_num; let __nv = (__old).wrapping_add(1); tid_num = __nv; __old }; }
                    if !(((((tid_num) as i32)) < ((8 as i32)))) { break '__kf_loop_3; }
                    config_params = nla_nest_start(skb, ((((tid_num) as i32)).wrapping_add((1 as i32))));
                    if (!(!(config_params).is_null())) {
                        return ((((22 as i32)).wrapping_neg()) as u32);
                    }
                    attr1 = (((2 as i32)) as u32);
                    value = (((*((((&raw mut (*(t2lm)).ieee_link_map_tid)) as *mut u16)).wrapping_offset((i) as isize))) as u32);
                    errno = nla_put_u16(skb, ((attr1) as i32), ((value) as u16));
                    if (errno) != 0 {
                        return ((errno) as u32);
                    }
                    attr1 = (((1 as i32)) as u32);
                    value = (0 as u32);
                    errno = nla_put_u16(skb, ((attr1) as i32), ((value) as u16));
                    if (errno) != 0 {
                        return ((errno) as u32);
                    }
                    nla_nest_end(skb, config_params);
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            {
                tid_num = (0 as u8);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = tid_num; let __nv = (__old).wrapping_add(1); tid_num = __nv; __old }; }
                    if !(((((tid_num) as i32)) < ((8 as i32)))) { break '__kf_loop_4; }
                    config_params = nla_nest_start(skb, ((((tid_num) as i32)).wrapping_add((1 as i32))));
                    if (!(!(config_params).is_null())) {
                        return ((((22 as i32)).wrapping_neg()) as u32);
                    }
                    attr1 = (((1 as i32)) as u32);
                    value = (((*((((&raw mut (*(t2lm)).ieee_link_map_tid)) as *mut u16)).wrapping_offset((i) as isize))) as u32);
                    errno = nla_put_u16(skb, ((attr1) as i32), ((value) as u16));
                    if (errno) != 0 {
                        return ((errno) as u32);
                    }
                    attr1 = (((2 as i32)) as u32);
                    value = (((*((((&raw mut (*(t2lm)).ieee_link_map_tid)) as *mut u16)).wrapping_offset((i) as isize))) as u32);
                    errno = nla_put_u16(skb, ((attr1) as i32), ((value) as u16));
                    if (errno) != 0 {
                        return ((errno) as u32);
                    }
                    nla_nest_end(skb, config_params);
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((((22 as i32)).wrapping_neg()) as u32);
        },
    }
    nla_nest_end(skb, config_attr);
    return (0 as u32);
}

// source line 1435
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_send_t2lm_event(mut vdev: *mut wlan_objmgr_vdev, mut t2lm: *mut wlan_t2lm_info) -> u32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut data_len: u64 = 0 as u64;
    let mut status: u32 = 0 as u32;
    let mut mld_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut index: u32 = 0 as u32;
    '__lbl_free_skb: {
        index = (((62 as i32)) as u32);
        link_info = wlan_hdd_get_link_info_from_objmgr(vdev);
        if (!(!(link_info).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid VDEV\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_t2lm_event\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        adapter = (*(link_info)).adapter;
        data_len = ((hdd_get_t2lm_setup_event_len()) as u64);
        skb = cfg80211_vendor_event_alloc((*((*(adapter)).hdd_ctx)).wiphy, (((&raw mut (*(adapter)).wdev)) as *mut wireless_dev), ((data_len) as i32), ((index) as i32), (3264 as u32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_t2lm_event\0".as_ptr()) as *const u8));
            return ((((22 as i32)).wrapping_neg()) as u32);
        }
        status = wlan_vdev_get_bss_peer_mld_mac(vdev, (((&raw mut (mld_addr))) as *mut qdf_mac_addr));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get mld address\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_t2lm_event\0".as_ptr()) as *const u8));
            break '__lbl_free_skb;
        }
        status = hdd_t2lm_pack_nl_response(skb, vdev, t2lm, mld_addr);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to pack nl response\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_t2lm_event\0".as_ptr()) as *const u8));
            break '__lbl_free_skb;
        }
        cfg80211_vendor_event(skb, (3264 as u32));
        return status;
    } // label: free_skb
    kfree_skb(skb);
    return status;
    0 as u32
}

