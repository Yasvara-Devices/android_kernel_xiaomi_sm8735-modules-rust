// ===========================================================================
// LAYER 1: Module Core Logic — wlan_tdls_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/tdls/dispatcher/src/wlan_tdls_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 36
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_register_lim_callbacks(mut psoc: *mut wlan_objmgr_psoc, mut cbs: *mut tdls_callbacks) {
    let mut soc_obj: *mut tdls_soc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((10 as i32)) as u32))) as *mut tdls_soc_priv_obj);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to get tdls psoc component\0".as_ptr()) as *const u8), ((b"wlan_tdls_register_lim_callbacks\0".as_ptr()) as *const u8));
        return;
    }
    ((*(soc_obj)).tdls_cb).delete_all_tdls_peers = (*(cbs)).delete_all_tdls_peers;
}

// source line 51
unsafe extern "C" fn tdls_teardown_flush_cb(mut msg: *mut scheduler_msg) -> u32 {
    let mut tdls_teardown: *mut tdls_link_teardown = (((*(msg)).bodyptr) as *mut tdls_link_teardown);
    let mut psoc: *mut wlan_objmgr_psoc = (*(tdls_teardown)).psoc;
    wlan_objmgr_psoc_release_ref(psoc, (((16 as i32)) as u32));
    __qdf_mem_free(((tdls_teardown) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_teardown_links(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut link_teardown: *mut tdls_link_teardown = ((__qdf_mem_malloc((8u64), ((b"wlan_tdls_teardown_links\0".as_ptr()) as *const u8), (((68 as i32)) as u32))) as *mut tdls_link_teardown);
    if (!(!(link_teardown).is_null())) {
        return (((2 as i32)) as u32);
    }
    wlan_objmgr_psoc_get_ref(psoc, (((16 as i32)) as u32));
    (*(link_teardown)).psoc = psoc;
    (msg).bodyptr = ((link_teardown) as *mut core::ffi::c_void);
    (msg).callback = Some(tdls_process_cmd);
    (msg).flush_callback = Some(tdls_teardown_flush_cb);
    (msg).r#type = (((17 as i32)) as u16);
    status = scheduler_post_message_debug((((51 as i32)) as u32), (0 as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (81 as i32), ((b"wlan_tdls_teardown_links\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: post msg fail, %d\0".as_ptr()) as *const u8), ((b"wlan_tdls_teardown_links\0".as_ptr()) as *const u8), status);
        wlan_objmgr_psoc_release_ref(psoc, (((16 as i32)) as u32));
        __qdf_mem_free(((link_teardown) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 92
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_is_fw_11be_mlo_capable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut soc_obj: *mut tdls_soc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((10 as i32)) as u32))) as *mut tdls_soc_priv_obj);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to get tdls psoc component\0".as_ptr()) as *const u8), ((b"wlan_tdls_is_fw_11be_mlo_capable\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    __qdf_trace_noop((0 as u32), ((b"FW 11BE capability %d\0".as_ptr()) as *const u8), (((*(soc_obj)).fw_tdls_mlo_capable) as i32));
    return (*(soc_obj)).fw_tdls_mlo_capable;
}

// source line 108
unsafe extern "C" fn wlan_tdls_teardown_links_sync(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) {
    let mut vdev_priv_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut tdls_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_release_ref: {
        tdls_vdev = tdls_get_vdev(psoc, (((17 as i32)) as u32));
        if (!(!(tdls_vdev).is_null())) {
            return;
        }
        vdev_priv_obj = wlan_vdev_get_tdls_vdev_obj(tdls_vdev);
        if (!(!(vdev_priv_obj).is_null())) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev priv is NULL\0".as_ptr()) as *const u8), ((b"wlan_tdls_teardown_links_sync\0".as_ptr()) as *const u8));
            break '__lbl_release_ref;
        }
        qdf_event_reset((((&raw mut (*(vdev_priv_obj)).tdls_teardown_comp)) as *mut qdf_evt));
        status = wlan_tdls_teardown_links(psoc);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: wlan_tdls_teardown_links failed err %d\0".as_ptr()) as *const u8), ((b"wlan_tdls_teardown_links_sync\0".as_ptr()) as *const u8), status);
            break '__lbl_release_ref;
        }
        __qdf_trace_noop((0 as u32), ((b"vdev:%d Wait for tdls teardown completion. Timeout %u ms\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(tdls_vdev)) as i32), (10000 as i32));
        status = qdf_wait_for_event_completion((((&raw mut (*(vdev_priv_obj)).tdls_teardown_comp)) as *mut qdf_evt), (((10000 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s:  Teardown Completion timed out %d\0".as_ptr()) as *const u8), ((b"wlan_tdls_teardown_links_sync\0".as_ptr()) as *const u8), status);
            break '__lbl_release_ref;
        }
        __qdf_trace_noop((0 as u32), ((b"TDLS teardown completion status %d \0".as_ptr()) as *const u8), status);
    } // label: release_ref
    wlan_objmgr_vdev_release_ref(tdls_vdev, (((17 as i32)) as u32));
}

// source line 152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_check_and_teardown_links_sync(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) {
    let mut sta_count: u8 = 0 as u8;
    let mut opmode: u32 = 0 as u32;
    let mut tgt_tdls_concurrency_supported: bool = (wlan_psoc_nif_fw_ext2_cap_get(psoc, (((256 as i32)) as u32))) != 0;
    sta_count = ((policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as u8);
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    if (((((((tgt_tdls_concurrency_supported) as i32)) != 0) && (((opmode) == ((((2 as i32)) as u32)))))) && ((((sta_count) as i32)) != 0)) {
        __qdf_trace_noop((0 as u32), ((b"Don't teardown tdls for existing STA vdev\0".as_ptr()) as *const u8));
        return;
    }
    wlan_tdls_teardown_links_sync(psoc, vdev);
}

// source line 177
unsafe extern "C" fn wlan_tdls_handle_sap_start(mut psoc: *mut wlan_objmgr_psoc) {
    let mut status: u32 = 0 as u32;
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    (msg).callback = Some(tdls_process_cmd);
    (msg).r#type = (((25 as i32)) as u16);
    (msg).bodyptr = ((psoc) as *mut core::ffi::c_void);
    status = scheduler_post_message_debug((0 as u32), (0 as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (187 as i32), ((b"wlan_tdls_handle_sap_start\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: post start bss msg fail\0".as_ptr()) as *const u8), ((b"wlan_tdls_handle_sap_start\0".as_ptr()) as *const u8));
        return;
    }
}

// source line 194
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_notify_channel_switch_complete(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    let mut tdls_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut tdls_vdev_priv: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_soc_priv: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_exit: {
        tdls_vdev = tdls_get_vdev(psoc, (((17 as i32)) as u32));
        if (!(!(tdls_vdev).is_null())) {
            return;
        }
        status = tdls_get_vdev_objects(tdls_vdev, (((&raw mut (tdls_vdev_priv))) as *mut *mut tdls_vdev_priv_obj), (((&raw mut (tdls_soc_priv))) as *mut *mut tdls_soc_priv_obj));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to get TDLS objects\0".as_ptr()) as *const u8), ((b"wlan_tdls_notify_channel_switch_complete\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        __qdf_trace_noop((0 as u32), ((b"vdev %d CSA complete\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(tdls_vdev)) as i32));
        if (!(tdls_check_is_tdls_allowed(tdls_vdev))) {
            tdls_disable_offchan_and_teardown_links(tdls_vdev);
            __qdf_trace_noop((0 as u32), ((b"vdev %d disable the tdls in FW after CSA\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(tdls_vdev)) as i32));
        } else {
            if wlan_vdev_mlme_is_mlo_vdev(tdls_vdev) {
                tdls_process_enable_disable_for_ml_vdev(tdls_vdev, ((1 as i32)) != 0);
            } else {
                tdls_process_enable_for_vdev(tdls_vdev);
            }
            if tdls_check_if_offchannel_allowed(tdls_vdev) {
                tdls_set_tdls_offchannelmode(tdls_vdev, (1 as i32));
            }
        }
    } // label: exit
    wlan_objmgr_vdev_release_ref(tdls_vdev, (((17 as i32)) as u32));
}

// source line 240
unsafe extern "C" fn wlan_tdls_post_set_off_channel_mode(mut psoc: *mut wlan_objmgr_psoc, mut off_chan_mode: u8) -> u32 {
    let mut tdls_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut tdls_vdev_priv: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_soc_priv: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut req: *mut tdls_set_offchanmode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_set_offchanmode);
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut status: u32 = 0 as u32;
    tdls_vdev = tdls_get_vdev(psoc, (((17 as i32)) as u32));
    if (!(!(tdls_vdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    status = tdls_get_vdev_objects(tdls_vdev, (((&raw mut (tdls_vdev_priv))) as *mut *mut tdls_vdev_priv_obj), (((&raw mut (tdls_soc_priv))) as *mut *mut tdls_soc_priv_obj));
    if (((0 as u32)) != (status)) {
        wlan_objmgr_vdev_release_ref(tdls_vdev, (((17 as i32)) as u32));
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to get TDLS objects\0".as_ptr()) as *const u8), ((b"wlan_tdls_post_set_off_channel_mode\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    req = ((__qdf_mem_malloc((24u64), ((b"wlan_tdls_post_set_off_channel_mode\0".as_ptr()) as *const u8), (((262 as i32)) as u32))) as *mut tdls_set_offchanmode);
    if (!(!(req).is_null())) {
        wlan_objmgr_vdev_release_ref(tdls_vdev, (((17 as i32)) as u32));
        return (((2 as i32)) as u32);
    }
    (*(req)).offchan_mode = off_chan_mode;
    (*(req)).vdev = tdls_vdev;
    (*(req)).callback = Some(wlan_tdls_offchan_parms_callback);
    (msg).callback = Some(tdls_process_cmd);
    (msg).r#type = (((22 as i32)) as u16);
    (msg).bodyptr = ((req) as *mut core::ffi::c_void);
    status = scheduler_post_message_debug((0 as u32), (0 as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (277 as i32), ((b"wlan_tdls_post_set_off_channel_mode\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: post set offchanmode msg fail\0".as_ptr()) as *const u8), ((b"wlan_tdls_post_set_off_channel_mode\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(tdls_vdev, (((17 as i32)) as u32));
        __qdf_mem_free(((req) as *mut core::ffi::c_void));
    }
    return (0 as u32);
}

// source line 287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_notify_channel_switch_start(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) {
    __qdf_trace_noop((0 as u32), ((b"Send Channel Switch start to TDLS module\0".as_ptr()) as *const u8));
    wlan_tdls_post_set_off_channel_mode(psoc, (((3 as i32)) as u8));
}

// source line 294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_handle_p2p_client_connect(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) {
    if (!((policy_mgr_get_connection_count(psoc)) != 0)) {
        return;
    }
    wlan_tdls_post_set_off_channel_mode(psoc, (((3 as i32)) as u8));
}

// source line 315
unsafe extern "C" fn wlan_mlo_is_tdls_session_present(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut ml_dev: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    if (!(!(ml_dev).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: MLO dev ctx is null\0".as_ptr()) as *const u8), ((b"wlan_mlo_is_tdls_session_present\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(ml_dev)).wlan_vdev_count) as i32)))) { break '__kf_loop_1; }
            vdev = (*((((&raw mut (*(ml_dev)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
            if ((((tdls_get_connected_peer_count_from_vdev(vdev)) as i32)) > ((0 as i32))) {
                __qdf_trace_noop((0 as u32), ((b"TDLS session is present\0".as_ptr()) as *const u8));
                return (0 as u32);
            }
        }
    }
    return (((4 as i32)) as u32);
}

// source line 344
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_is_tdls_session_present(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    if mlo_is_mld_sta(vdev) {
        return wlan_mlo_is_tdls_session_present(vdev);
    }
    if ((((tdls_get_connected_peer_count_from_vdev(vdev)) as i32)) > ((0 as i32))) {
        __qdf_trace_noop((0 as u32), ((b"TDLS session is present\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return (((4 as i32)) as u32);
}

// source line 357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_notify_start_bss(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) {
    if tdls_is_concurrency_allowed(psoc) {
        wlan_tdls_handle_sap_start(psoc);
        return;
    }
    wlan_tdls_check_and_teardown_links_sync(psoc, vdev);
}

// source line 368
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_notify_start_bss_failure(mut psoc: *mut wlan_objmgr_psoc) {
    tdls_notify_decrement_session(psoc);
}

// source line 373
unsafe extern "C" fn tdls_notify_flush_cb(mut msg: *mut scheduler_msg) -> u32 {
    let mut notify: *mut tdls_sta_notify_params = (((*(msg)).bodyptr) as *mut tdls_sta_notify_params);
    let mut vdev: *mut wlan_objmgr_vdev = (*(notify)).vdev;
    wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
    __qdf_mem_free(((notify) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 385
unsafe extern "C" fn tdls_notify_disconnect(mut notify_info: *mut tdls_sta_notify_params) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut notify: *mut tdls_sta_notify_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_sta_notify_params);
    let mut status: u32 = 0 as u32;
    if (((!(!(notify_info).is_null()))) || ((!(!((*(notify_info)).vdev).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: notify_info %pK\0".as_ptr()) as *const u8), ((b"tdls_notify_disconnect\0".as_ptr()) as *const u8), notify_info);
        return (((29 as i32)) as u32);
    }
    __qdf_trace_noop((0 as u32), ((b"Enter \0".as_ptr()) as *const u8));
    notify = ((__qdf_mem_malloc((16u64), ((b"tdls_notify_disconnect\0".as_ptr()) as *const u8), (((398 as i32)) as u32))) as *mut tdls_sta_notify_params);
    if (!(!(notify).is_null())) {
        wlan_objmgr_vdev_release_ref((*(notify_info)).vdev, (((17 as i32)) as u32));
        return (((29 as i32)) as u32);
    }
    (*(notify)) = (*(notify_info));
    (msg).bodyptr = ((notify) as *mut core::ffi::c_void);
    (msg).callback = Some(tdls_process_cmd);
    (msg).r#type = (((13 as i32)) as u16);
    (msg).flush_callback = Some(tdls_notify_flush_cb);
    status = scheduler_post_message_debug((((51 as i32)) as u32), (0 as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (412 as i32), ((b"tdls_notify_disconnect\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        wlan_objmgr_vdev_release_ref((*(notify)).vdev, (((17 as i32)) as u32));
        __qdf_mem_free(((notify) as *mut core::ffi::c_void));
    }
    __qdf_trace_noop((0 as u32), ((b"Exit \0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 423
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_notify_sta_disconnect(mut vdev_id: u8, mut lfr_roam: bool, mut user_disconnect: bool, mut vdev: *mut wlan_objmgr_vdev) {
    let mut notify_info: tdls_sta_notify_params = { let mut __init: tdls_sta_notify_params = core::mem::zeroed();
__init.vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
    let mut status: u32 = 0 as u32;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_tdls_notify_sta_disconnect\0".as_ptr()) as *const u8));
        return;
    }
    status = wlan_objmgr_vdev_try_get_ref(vdev, (((17 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: can't get vdev\0".as_ptr()) as *const u8), ((b"wlan_tdls_notify_sta_disconnect\0".as_ptr()) as *const u8));
        return;
    }
    (notify_info).session_id = vdev_id;
    (notify_info).lfr_roam = lfr_roam;
    (notify_info).tdls_chan_swit_prohibited = ((0 as i32)) != 0;
    (notify_info).tdls_prohibited = ((0 as i32)) != 0;
    (notify_info).vdev = vdev;
    (notify_info).user_disconnect = user_disconnect;
    tdls_notify_disconnect((((&raw mut (notify_info))) as *mut tdls_sta_notify_params));
}

// source line 451
unsafe extern "C" fn tdls_notify_connect(mut notify_info: *mut tdls_sta_notify_params) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut notify: *mut tdls_sta_notify_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_sta_notify_params);
    let mut status: u32 = 0 as u32;
    if (((!(!(notify_info).is_null()))) || ((!(!((*(notify_info)).vdev).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: notify_info %pK\0".as_ptr()) as *const u8), ((b"tdls_notify_connect\0".as_ptr()) as *const u8), notify_info);
        return (((29 as i32)) as u32);
    }
    __qdf_trace_noop((0 as u32), ((b"Enter \0".as_ptr()) as *const u8));
    notify = ((__qdf_mem_malloc((16u64), ((b"tdls_notify_connect\0".as_ptr()) as *const u8), (((463 as i32)) as u32))) as *mut tdls_sta_notify_params);
    if (!(!(notify).is_null())) {
        wlan_objmgr_vdev_release_ref((*(notify_info)).vdev, (((17 as i32)) as u32));
        return (((29 as i32)) as u32);
    }
    (*(notify)) = (*(notify_info));
    (msg).bodyptr = ((notify) as *mut core::ffi::c_void);
    (msg).callback = Some(tdls_process_cmd);
    (msg).r#type = (((12 as i32)) as u16);
    (msg).flush_callback = Some(tdls_notify_flush_cb);
    status = scheduler_post_message_debug((((51 as i32)) as u32), (0 as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (478 as i32), ((b"tdls_notify_connect\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        wlan_objmgr_vdev_release_ref((*(notify)).vdev, (((17 as i32)) as u32));
        __qdf_mem_free(((notify) as *mut core::ffi::c_void));
    }
    __qdf_trace_noop((0 as u32), ((b"Exit \0".as_ptr()) as *const u8));
    return status;
}

// source line 489
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_notify_sta_connect(mut session_id: u8, mut tdls_chan_swit_prohibited: bool, mut tdls_prohibited: bool, mut vdev: *mut wlan_objmgr_vdev) {
    let mut notify_info: tdls_sta_notify_params = { let mut __init: tdls_sta_notify_params = core::mem::zeroed();
__init.vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
    let mut status: u32 = 0 as u32;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_tdls_notify_sta_connect\0".as_ptr()) as *const u8));
        return;
    }
    status = wlan_objmgr_vdev_try_get_ref(vdev, (((17 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: can't get vdev\0".as_ptr()) as *const u8), ((b"wlan_tdls_notify_sta_connect\0".as_ptr()) as *const u8));
        return;
    }
    (notify_info).session_id = session_id;
    (notify_info).vdev = vdev;
    (notify_info).tdls_chan_swit_prohibited = tdls_chan_swit_prohibited;
    (notify_info).tdls_prohibited = tdls_prohibited;
    tdls_notify_connect((((&raw mut (notify_info))) as *mut tdls_sta_notify_params));
}

// source line 515
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_get_features_info(mut psoc: *mut wlan_objmgr_psoc, mut tdls_feature_set: *mut wlan_tdls_features) {
    cfg_tdls_get_support_enable(psoc, (((&raw mut (*(tdls_feature_set)).enable_tdls)) as *mut bool));
    if (*(tdls_feature_set)).enable_tdls {
        cfg_tdls_get_off_channel_enable(psoc, (((&raw mut (*(tdls_feature_set)).enable_tdls_offchannel)) as *mut bool));
        (*(tdls_feature_set)).max_tdls_peers = ((cfg_tdls_get_max_peer_count(psoc)) as u8);
        (*(tdls_feature_set)).enable_tdls_capability_enhance = ((1 as i32)) != 0;
    }
}

// source line 530
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_update_tx_pkt_cnt(mut vdev: *mut wlan_objmgr_vdev, mut mac_addr: *mut qdf_mac_addr) {
    tdls_update_tx_pkt_cnt(vdev, mac_addr);
}

// source line 536
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_update_rx_pkt_cnt(mut vdev: *mut wlan_objmgr_vdev, mut mac_addr: *mut qdf_mac_addr, mut dest_mac_addr: *mut qdf_mac_addr) {
    tdls_update_rx_pkt_cnt(vdev, mac_addr, dest_mac_addr);
}

// source line 543
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_increment_discovery_attempts(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut peer_addr: *mut u8) {
    let mut tdls_soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut tdls_vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((17 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return;
    }
    status = tdls_get_vdev_objects(vdev, (((&raw mut (tdls_vdev_obj))) as *mut *mut tdls_vdev_priv_obj), (((&raw mut (tdls_soc_obj))) as *mut *mut tdls_soc_priv_obj));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to get TDLS objects\0".as_ptr()) as *const u8), ((b"wlan_tdls_increment_discovery_attempts\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
        return;
    }
    peer = tdls_get_peer(tdls_vdev_obj, ((peer_addr) as *const u8));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls_peer is NULL\0".as_ptr()) as *const u8), ((b"wlan_tdls_increment_discovery_attempts\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
        return;
    }
    { let __lp = ((&raw mut (*(peer)).discovery_attempt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    __qdf_trace_noop((0 as u32), ((b"vdev:%d peer: %pM discovery attempts:%d \0".as_ptr()) as *const u8), ((vdev_id) as i32), peer_addr, (((*(peer)).discovery_attempt) as i32));
    wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
}

// source line 579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_find_peer(mut vdev_obj: *mut tdls_vdev_priv_obj, mut macaddr: *const u8) -> *mut tdls_peer {
    return tdls_find_peer(vdev_obj, macaddr);
}

// source line 587
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_teardown_links_for_non_dbs(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut reason: u32 = (((3 as i32)) as u32);
    if policy_mgr_is_hw_dbs_capable(psoc) {
        return (0 as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((17 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    wlan_tdls_delete_all_peers(vdev, reason);
    wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
    return (0 as u32);
}

// source line 609
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_is_addba_request_allowed(mut vdev: *mut wlan_objmgr_vdev, mut mac_addr: *mut qdf_mac_addr) -> bool {
    let mut vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut curr_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    vdev_obj = wlan_vdev_get_tdls_vdev_obj(vdev);
    if (!(!(vdev_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev_obj: %pK is null\0".as_ptr()) as *const u8), ((b"wlan_tdls_is_addba_request_allowed\0".as_ptr()) as *const u8), vdev_obj);
        return ((0 as i32)) != 0;
    }
    curr_peer = wlan_tdls_find_peer(vdev_obj, (((((&raw mut (*(mac_addr)).bytes)) as *mut u8)) as *const u8));
    if (!(!(curr_peer).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls peer is null\0".as_ptr()) as *const u8), ((b"wlan_tdls_is_addba_request_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((((((*(curr_peer)).valid_entry) as i32)) != 0) && ((((*(curr_peer)).link_status) == ((((4 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 634
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_delete_all_peers(mut vdev: *mut wlan_objmgr_vdev, mut reason: u32) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((10 as i32)) as u32))) as *mut tdls_soc_priv_obj);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to get tdls psoc component\0".as_ptr()) as *const u8), ((b"wlan_tdls_delete_all_peers\0".as_ptr()) as *const u8));
        return;
    }
    if (((*(soc_obj)).tdls_cb).delete_all_tdls_peers).is_some() {
        ((((*(soc_obj)).tdls_cb).delete_all_tdls_peers).unwrap_unchecked())(vdev, reason);
    }
}

// source line 655
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_update_peer_kickout_count(mut vdev: *mut wlan_objmgr_vdev, mut macaddr: *mut u8) -> u32 {
    return tdls_update_peer_kickout_count(vdev, macaddr);
}

// source line 661
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_is_key_install_allowed(mut vdev: *mut wlan_objmgr_vdev, mut mac_addr: *mut qdf_mac_addr) -> bool {
    let mut vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut curr_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    vdev_obj = wlan_vdev_get_tdls_vdev_obj(vdev);
    if (!(!(vdev_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev_obj: %pK is null\0".as_ptr()) as *const u8), ((b"wlan_tdls_is_key_install_allowed\0".as_ptr()) as *const u8), vdev_obj);
        return ((0 as i32)) != 0;
    }
    curr_peer = wlan_tdls_find_peer(vdev_obj, (((((&raw mut (*(mac_addr)).bytes)) as *mut u8)) as *const u8));
    if (!(!(curr_peer).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls peer is null\0".as_ptr()) as *const u8), ((b"wlan_tdls_is_key_install_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((((((*(curr_peer)).valid_entry) as i32)) != 0) && ((((((*(curr_peer)).link_status) == ((((3 as i32)) as u32)))) || ((((*(curr_peer)).link_status) == ((((4 as i32)) as u32))))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

