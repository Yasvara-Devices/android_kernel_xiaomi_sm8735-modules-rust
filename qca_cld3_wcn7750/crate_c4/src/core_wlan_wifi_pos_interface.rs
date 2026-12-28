// ===========================================================================
// LAYER 1: Module Core Logic — wlan_wifi_pos_interface
// Source: qcom/opensource/wlan/qcacld-3.0/components/wifi_pos/core/src/wlan_wifi_pos_interface.c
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
    pub static mut wifi_pos_ops: wifi_pos_legacy_ops = unsafe { { let mut __init: wifi_pos_legacy_ops = core::mem::zeroed();
__init.pasn_peer_create_cb = Some(wlan_wifi_pos_pasn_peer_create);
__init.pasn_peer_delete_cb = Some(wlan_wifi_pos_pasn_peer_delete);
__init.pasn_vdev_delete_resume_cb = Some(wlan_wifi_pos_vdev_delete_resume);
__init } };
}
use __globals::wifi_pos_ops;

// source line 36
unsafe extern "C" fn wlan_wifi_pos_pasn_peer_create(mut psoc: *mut wlan_objmgr_psoc, mut peer_addr: *mut qdf_mac_addr, mut vdev_id: u8) -> u32 {
    return wma_pasn_peer_create(psoc, peer_addr, vdev_id, (((10 as i32)) as u8));
}

// source line 53
unsafe extern "C" fn wlan_wifi_pos_pasn_peer_delete(mut psoc: *mut wlan_objmgr_psoc, mut peer_addr: *mut qdf_mac_addr, mut vdev_id: u8, mut no_fw_peer_delete: bool) -> u32 {
    return wma_pasn_peer_remove(psoc, peer_addr, vdev_id, no_fw_peer_delete);
}

// source line 70
unsafe extern "C" fn wlan_wifi_pos_vdev_delete_resume(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return wma_pasn_peer_delete_all_complete(vdev);
}

// source line 76
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_wifi_pos_pasn_peer_delete_all(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut req: *mut pasn_peer_delete_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pasn_peer_delete_msg);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((41 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev is not found for id:%d\0".as_ptr()) as *const u8), ((b"wlan_wifi_pos_pasn_peer_delete_all\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return ((0 as i32)) != 0;
    }
    if (!(((((((*(vdev)).vdev_mlme).vdev_opmode) == ((0 as u32)))) || (((((*(vdev)).vdev_mlme).vdev_opmode) == ((((1 as i32)) as u32))))))) {
        wlan_objmgr_vdev_release_ref(vdev, (((41 as i32)) as u32));
        return ((0 as i32)) != 0;
    }
    if (((!((wifi_pos_get_pasn_peer_count(vdev)) != 0))) || ((((wifi_pos_is_delete_all_peer_in_progress(vdev)) as i32)) != 0)) {
        wlan_objmgr_vdev_release_ref(vdev, (((41 as i32)) as u32));
        return ((0 as i32)) != 0;
    }
    wlan_objmgr_vdev_release_ref(vdev, (((41 as i32)) as u32));
    req = ((__qdf_mem_malloc((6u64), ((b"wlan_wifi_pos_pasn_peer_delete_all\0".as_ptr()) as *const u8), (((105 as i32)) as u32))) as *mut pasn_peer_delete_msg);
    if (!(!(req).is_null())) {
        return ((0 as i32)) != 0;
    }
    (*(req)).vdev_id = vdev_id;
    (msg).r#type = (((5297 as i32)) as u16);
    (msg).bodyptr = ((req) as *mut core::ffi::c_void);
    status = scheduler_post_message_debug((((37 as i32)) as u32), (((53 as i32)) as u32), (((53 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (116 as i32), ((b"wlan_wifi_pos_pasn_peer_delete_all\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((req) as *mut core::ffi::c_void));
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Delete all pasn peers failed\0".as_ptr()) as *const u8), ((b"wlan_wifi_pos_pasn_peer_delete_all\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_register_legacy_ops(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wifi_pos_set_legacy_ops(psoc, (((&raw mut (wifi_pos_ops))) as *mut wifi_pos_legacy_ops));
}

// source line 139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_deregister_legacy_ops(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wifi_pos_set_legacy_ops(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_pos_legacy_ops));
}

