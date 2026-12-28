// ===========================================================================
// LAYER 1: Module Core Logic — nan_datapath
// Source: qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/nan/nan_datapath.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 46
unsafe extern "C" fn lim_add_ndi_peer(mut mac_ctx: *mut mac_context, mut vdev_id: u32, mut peer_mac_addr: qdf_mac_addr) -> u32 {
    let mut session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut sta_ds: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut assoc_id: u16 = 0 as u16;
    let mut peer_idx: u16 = 0 as u16;
    let mut status: u32 = 0 as u32;
    let mut zero_mac_addr: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (0 as u8);
__init[2] = (0 as u8);
__init[3] = (0 as u8);
__init[4] = (0 as u8);
__init[5] = (0 as u8);
__init };
    if (!(wlan_is_vdev_id_up((*(mac_ctx)).pdev, ((vdev_id) as u8)))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NDI vdev is not up\0".as_ptr()) as *const u8), ((b"lim_add_ndi_peer\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    if (!((qdf_mem_cmp((((((&raw mut (zero_mac_addr))) as *mut [u8; 6])) as *const core::ffi::c_void), (((((((((&raw mut (peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failing to add peer with all zero mac addr\0".as_ptr()) as *const u8), ((b"lim_add_ndi_peer\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    session = pe_find_session_by_vdev_id(mac_ctx, ((vdev_id) as u8));
    if (!(!(session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Session not found for vdev_id: %d\0".as_ptr()) as *const u8), ((b"lim_add_ndi_peer\0".as_ptr()) as *const u8), vdev_id);
        return (((16 as i32)) as u32);
    }
    sta_ds = dph_lookup_hash_entry(mac_ctx, (((&raw mut (peer_mac_addr).bytes)) as *mut u8), (((&raw mut (assoc_id))) as *mut u16), (((&raw mut ((*(session)).dph).dphHashTable)) as *mut dph_hash_table));
    if !(sta_ds).is_null() {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NDI Peer already exists!!\0".as_ptr()) as *const u8), ((b"lim_add_ndi_peer\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    qdf_trace_msg((((53 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Need to create NDI Peer :%pM\0".as_ptr()) as *const u8), ((b"lim_add_ndi_peer\0".as_ptr()) as *const u8), (((&raw mut (peer_mac_addr).bytes)) as *mut u8));
    peer_idx = lim_assign_peer_idx(mac_ctx, session);
    if (!((peer_idx) != 0)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid peer_idx: %d\0".as_ptr()) as *const u8), ((b"lim_add_ndi_peer\0".as_ptr()) as *const u8), ((peer_idx) as i32));
        return (0 as u32);
    }
    sta_ds = dph_add_hash_entry(mac_ctx, (((&raw mut (peer_mac_addr).bytes)) as *mut u8), peer_idx, (((&raw mut ((*(session)).dph).dphHashTable)) as *mut dph_hash_table));
    if (!(!(sta_ds).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't add dph entry\0".as_ptr()) as *const u8), ((b"lim_add_ndi_peer\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(sta_ds)).staType = (((5 as i32)) as u8);
    status = lim_add_sta(mac_ctx, sta_ds, (0 as u8), session);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: limAddSta failed status: %d\0".as_ptr()) as *const u8), ((b"lim_add_ndi_peer\0".as_ptr()) as *const u8), status);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_add_ndi_peer_converged(mut vdev_id: u32, mut peer_mac_addr: qdf_mac_addr) -> u32 {
    let mut mac_ctx: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"lim_add_ndi_peer_converged\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac_ctx).is_null())) {
        return (((29 as i32)) as u32);
    }
    return lim_add_ndi_peer(mac_ctx, vdev_id, peer_mac_addr);
}

// source line 131
unsafe extern "C" fn lim_ndp_delete_peer_by_addr(mut mac_ctx: *mut mac_context, mut vdev_id: u8, mut peer_ndi_mac_addr: qdf_mac_addr) {
    let mut session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut sta_ds: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut peer_idx: u16 = 0 as u16;
    let mut zero_mac_addr: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (0 as u8);
__init[2] = (0 as u8);
__init[3] = (0 as u8);
__init[4] = (0 as u8);
__init[5] = (0 as u8);
__init };
    if (!((qdf_mem_cmp((((((&raw mut (zero_mac_addr))) as *mut [u8; 6])) as *const core::ffi::c_void), (((((((((&raw mut (peer_ndi_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failing to delete the peer with all zero mac addr\0".as_ptr()) as *const u8), ((b"lim_ndp_delete_peer_by_addr\0".as_ptr()) as *const u8));
        return;
    }
    qdf_trace_msg((((53 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: deleting peer: %pM confirm rejected\0".as_ptr()) as *const u8), ((b"lim_ndp_delete_peer_by_addr\0".as_ptr()) as *const u8), (((&raw mut (peer_ndi_mac_addr).bytes)) as *mut u8));
    session = pe_find_session_by_vdev_id(mac_ctx, vdev_id);
    if (((!(!(session).is_null()))) || ((((*(session)).bssType) != ((((4 as i32)) as u32))))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PE session is NULL or non-NDI for sme session %d\0".as_ptr()) as *const u8), ((b"lim_ndp_delete_peer_by_addr\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    sta_ds = dph_lookup_hash_entry(mac_ctx, (((&raw mut (peer_ndi_mac_addr).bytes)) as *mut u8), (((&raw mut (peer_idx))) as *mut u16), (((&raw mut ((*(session)).dph).dphHashTable)) as *mut dph_hash_table));
    if (!(!(sta_ds).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unknown NDI Peer\0".as_ptr()) as *const u8), ((b"lim_ndp_delete_peer_by_addr\0".as_ptr()) as *const u8));
        return;
    }
    if (((((*(sta_ds)).staType) as i32)) != ((5 as i32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Non-NDI Peer ignored\0".as_ptr()) as *const u8), ((b"lim_ndp_delete_peer_by_addr\0".as_ptr()) as *const u8));
        return;
    }
    lim_del_sta(mac_ctx, sta_ds, ((1 as i32)) != 0, session);
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_ndp_delete_peers_by_addr_converged(mut vdev_id: u8, mut peer_ndi_mac_addr: qdf_mac_addr) {
    let mut mac_ctx: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"lim_ndp_delete_peers_by_addr_converged\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac_ctx).is_null())) {
        return;
    }
    lim_ndp_delete_peer_by_addr(mac_ctx, vdev_id, peer_ndi_mac_addr);
}

// source line 193
unsafe extern "C" fn lim_ndp_delete_peers(mut mac_ctx: *mut mac_context, mut ndp_map: *mut peer_ndp_map, mut num_peers: u8) {
    let mut sta_ds: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut deleted_num: u16 = (0 as u16);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut deleted_peers: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut peer_idx: u16 = 0 as u16;
    let mut found: bool = false;
    deleted_peers = ((__qdf_mem_malloc(((((num_peers) as u64)).wrapping_mul((6u64))), ((b"lim_ndp_delete_peers\0".as_ptr()) as *const u8), (((204 as i32)) as u32))) as *mut qdf_mac_addr);
    if (!(!(deleted_peers).is_null())) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((num_peers) as i32)))) { break '__kf_loop_1; }
            __qdf_trace_noop((((53 as i32)) as u32), ((b"ndp_map[%d]: MAC: %pM num_active %d\0".as_ptr()) as *const u8), i, (((&raw mut (((*(ndp_map).wrapping_offset((i) as isize))).peer_ndi_mac_addr).bytes)) as *mut u8), ((*(ndp_map).wrapping_offset((i) as isize))).num_active_ndp_sessions);
            if ((((*(ndp_map).wrapping_offset((i) as isize))).num_active_ndp_sessions) > ((0 as u32))) {
                continue '__kf_loop_1;
            }
            session = pe_find_session_by_vdev_id(mac_ctx, ((((*(ndp_map).wrapping_offset((i) as isize))).vdev_id) as u8));
            if (((!(!(session).is_null()))) || ((((*(session)).bssType) != ((((4 as i32)) as u32))))) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PE session is NULL or non-NDI for sme session %d\0".as_ptr()) as *const u8), ((b"lim_ndp_delete_peers\0".as_ptr()) as *const u8), ((*(ndp_map).wrapping_offset((i) as isize))).vdev_id);
                continue '__kf_loop_1;
            }
            found = ((0 as i32)) != 0;
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) < (((deleted_num) as i32)))) && ((!(found))))) { break '__kf_loop_2; }
                    if (!((qdf_mem_cmp((((((&raw mut ((*(deleted_peers).wrapping_offset((j) as isize))).bytes)) as *mut [u8; 6])) as *const core::ffi::c_void), (((((&raw mut (((*(ndp_map).wrapping_offset((i) as isize))).peer_ndi_mac_addr).bytes)) as *mut [u8; 6])) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
                        found = ((1 as i32)) != 0;
                        break '__kf_loop_2;
                    }
                }
            }
            if found {
                continue '__kf_loop_1;
            }
            sta_ds = dph_lookup_hash_entry(mac_ctx, (((&raw mut (((*(ndp_map).wrapping_offset((i) as isize))).peer_ndi_mac_addr).bytes)) as *mut u8), (((&raw mut (peer_idx))) as *mut u16), (((&raw mut ((*(session)).dph).dphHashTable)) as *mut dph_hash_table));
            if (!(!(sta_ds).is_null())) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unknown NDI Peer\0".as_ptr()) as *const u8), ((b"lim_ndp_delete_peers\0".as_ptr()) as *const u8));
                continue '__kf_loop_1;
            }
            if (((((*(sta_ds)).staType) as i32)) != ((5 as i32))) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Non-NDI Peer ignored\0".as_ptr()) as *const u8), ((b"lim_ndp_delete_peers\0".as_ptr()) as *const u8));
                continue '__kf_loop_1;
            }
            lim_del_sta(mac_ctx, sta_ds, ((1 as i32)) != 0, session);
            qdf_copy_macaddr(((((deleted_peers).wrapping_offset(({ let __old = deleted_num; let __nv = (__old).wrapping_add(1); deleted_num = __nv; __old }) as isize))) as *mut qdf_mac_addr), (((((&raw mut ((*(ndp_map).wrapping_offset((i) as isize))).peer_ndi_mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        }
    }
    __qdf_mem_free(((deleted_peers) as *mut core::ffi::c_void));
}

// source line 263
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_ndp_delete_peers_converged(mut ndp_map: *mut peer_nan_datapath_map, mut num_peers: u8) {
    let mut mac_ctx: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"lim_ndp_delete_peers_converged\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac_ctx).is_null())) {
        return;
    }
    lim_ndp_delete_peers(mac_ctx, ((ndp_map) as *mut peer_ndp_map), num_peers);
}

// source line 283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_process_ndi_del_sta_rsp(mut mac_ctx: *mut mac_context, mut lim_msg: *mut scheduler_msg, mut pe_session: *mut pe_session) {
    let mut sta_ds: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut del_sta_params: *mut tDeleteStaParams = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tDeleteStaParams);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut peer_ind: nan_datapath_peer_ind = core::mem::zeroed::<nan_datapath_peer_ind>();
    '__lbl_skip_event: {
        del_sta_params = (((*(lim_msg)).bodyptr) as *mut tDeleteStaParams);
        psoc = (*(mac_ctx)).psoc;
        if (!(!(del_sta_params).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: del_sta_params is NULL\0".as_ptr()) as *const u8), ((b"lim_process_ndi_del_sta_rsp\0".as_ptr()) as *const u8));
            return;
        }
        if (!((((*(pe_session)).limSystemRole) == ((((6 as i32)) as u32))))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Session %d is not NDI role\0".as_ptr()) as *const u8), ((b"lim_process_ndi_del_sta_rsp\0".as_ptr()) as *const u8), (((*(del_sta_params)).assocId) as i32));
            break '__lbl_skip_event;
        }
        sta_ds = dph_get_hash_entry(mac_ctx, (*(del_sta_params)).assocId, (((&raw mut ((*(pe_session)).dph).dphHashTable)) as *mut dph_hash_table));
        if (!(!(sta_ds).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DPH Entry for STA %X is missing\0".as_ptr()) as *const u8), ((b"lim_process_ndi_del_sta_rsp\0".as_ptr()) as *const u8), (((*(del_sta_params)).assocId) as i32));
            break '__lbl_skip_event;
        }
        if (((0 as u32)) != ((*(del_sta_params)).status)) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DEL STA failed!\0".as_ptr()) as *const u8), ((b"lim_process_ndi_del_sta_rsp\0".as_ptr()) as *const u8));
            break '__lbl_skip_event;
        }
        qdf_trace_msg((((53 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Deleted STA AssocID %d MAC %pM\0".as_ptr()) as *const u8), ((b"lim_process_ndi_del_sta_rsp\0".as_ptr()) as *const u8), (((*(sta_ds)).assocId) as i32), (((&raw mut (*(sta_ds)).staAddr)) as *mut u8));
        qdf_mem_copy((((((&raw mut ((peer_ind).peer_mac_addr).bytes)) as *mut [u8; 6])) as *mut core::ffi::c_void), (((((&raw mut (*(sta_ds)).staAddr)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
        lim_release_peer_idx(mac_ctx, (*(sta_ds)).assocId, pe_session);
        lim_delete_dph_hash_entry(mac_ctx, (((&raw mut (*(sta_ds)).staAddr)) as *mut u8), (*(sta_ds)).assocId, pe_session);
        (*(pe_session)).limMlmState = (((1 as i32)) as u32);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(pe_session)).smeSessionId, (((20 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get vdev from id\0".as_ptr()) as *const u8), ((b"lim_process_ndi_del_sta_rsp\0".as_ptr()) as *const u8));
            break '__lbl_skip_event;
        }
        ucfg_nan_datapath_event_handler(psoc, vdev, (((14 as i32)) as u32), (((((&raw mut (peer_ind))) as *mut nan_datapath_peer_ind)) as *mut core::ffi::c_void));
        wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
        wlan_ndi_add_pasn_peer_to_nan(psoc, (((&raw mut (peer_ind).peer_mac_addr)) as *mut qdf_mac_addr));
    } // label: skip_event
    __qdf_mem_free(((del_sta_params) as *mut core::ffi::c_void));
    (*(lim_msg)).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 349
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_process_ndi_mlm_add_bss_rsp(mut mac_ctx: *mut mac_context, mut add_bss_rsp: *mut add_bss_rsp, mut session_entry: *mut pe_session) {
    let mut mlm_start_cnf: sLimMlmStartCnf = core::mem::zeroed::<sLimMlmStartCnf>();
    if (!(!(add_bss_rsp).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: add_bss_rsp is NULL\0".as_ptr()) as *const u8), ((b"lim_process_ndi_mlm_add_bss_rsp\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Status %d\0".as_ptr()) as *const u8), (*(add_bss_rsp)).status);
    if (((0 as u32)) == ((*(add_bss_rsp)).status)) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"WDA_ADD_BSS_RSP returned QDF_STATUS_SUCCESS\0".as_ptr()) as *const u8));
        (*(session_entry)).limMlmState = (((4 as i32)) as u32);
        {
        }
        pe_session::__fld_set_vdev_id(((session_entry) as *mut pe_session), (*(add_bss_rsp)).vdev_id);
        (*(session_entry)).limSystemRole = (((6 as i32)) as u32);
        (*(session_entry)).statypeForBss = (0 as u16);
        lim_apply_configuration(mac_ctx, session_entry);
        (mlm_start_cnf).resultCode = (0 as u32);
        lim_init_peer_idxpool(mac_ctx, session_entry);
    } else {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WDA_ADD_BSS_REQ failed with status %d\0".as_ptr()) as *const u8), ((b"lim_process_ndi_mlm_add_bss_rsp\0".as_ptr()) as *const u8), (*(add_bss_rsp)).status);
        (mlm_start_cnf).resultCode = (((532 as i32)) as u32);
    }
    (mlm_start_cnf).sessionId = (((*(session_entry)).peSessionId) as u8);
    lim_send_start_bss_confirm(mac_ctx, (((&raw mut (mlm_start_cnf))) as *mut sLimMlmStartCnf));
}

// source line 384
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_ndi_del_bss_rsp(mut mac_ctx: *mut mac_context, mut del_bss: *mut del_bss_resp, mut session_entry: *mut pe_session) {
    let mut rc: u32 = 0 as u32;
    '__lbl_end: {
        rc = (0 as u32);
        ((*(mac_ctx)).lim).gLimProcessDefdMsgs = (((1 as i32)) as u8);
        ((*(mac_ctx)).lim).defer_caller = ((b"lim_ndi_del_bss_rsp\0".as_ptr()) as *const u8);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Defer LIM msg %d\0".as_ptr()) as *const u8), (1 as i32));
        lim_post_msg_to_process_deferred_queue(mac_ctx);
        if (!(!(del_bss).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NDI: DEL_BSS_RSP with no body!\0".as_ptr()) as *const u8), ((b"lim_ndi_del_bss_rsp\0".as_ptr()) as *const u8));
            rc = (((533 as i32)) as u32);
            break '__lbl_end;
        }
        session_entry = pe_find_session_by_vdev_id(mac_ctx, (*(del_bss)).vdev_id);
        if (!(!(session_entry).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Session Does not exist for given sessionID\0".as_ptr()) as *const u8), ((b"lim_ndi_del_bss_rsp\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        if (((*(del_bss)).status) != ((0 as u32))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NDI: DEL_BSS_RSP error (%x)\0".as_ptr()) as *const u8), ((b"lim_ndi_del_bss_rsp\0".as_ptr()) as *const u8), (*(del_bss)).status);
            rc = (((533 as i32)) as u32);
            break '__lbl_end;
        }
        (*(session_entry)).limMlmState = (((1 as i32)) as u32);
    } // label: end
    if !(session_entry).is_null() {
        lim_send_stop_bss_response(mac_ctx, pe_session::__fld_get_vdev_id(((session_entry) as *const pe_session)), rc);
        pe_delete_session(mac_ctx, session_entry);
        session_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    }
}

// source line 421
unsafe extern "C" fn lim_send_sme_ndp_add_sta_rsp(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut add_sta_rsp: *mut tAddStaParams) -> u32 {
    let mut new_peer_ind: *mut nan_datapath_peer_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_datapath_peer_ind);
    let mut psoc: *mut wlan_objmgr_psoc = (*(mac_ctx)).psoc;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(add_sta_rsp).is_null())) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Invalid add_sta_rsp\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(psoc).is_null())) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Invalid psoc\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(add_sta_rsp)).smesessionId, (((20 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get vdev from id\0".as_ptr()) as *const u8), ((b"lim_send_sme_ndp_add_sta_rsp\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    new_peer_ind = ((__qdf_mem_malloc((8u64), ((b"lim_send_sme_ndp_add_sta_rsp\0".as_ptr()) as *const u8), (((447 as i32)) as u32))) as *mut nan_datapath_peer_ind);
    if (!(!(new_peer_ind).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
        return (((2 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut ((*(new_peer_ind)).peer_mac_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(add_sta_rsp)).staMac)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
    ucfg_nan_datapath_event_handler(psoc, vdev, (((13 as i32)) as u32), ((new_peer_ind) as *mut core::ffi::c_void));
    __qdf_mem_free(((new_peer_ind) as *mut core::ffi::c_void));
    wlan_objmgr_vdev_release_ref(vdev, (((20 as i32)) as u32));
    return (0 as u32);
}

// source line 470
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_ndp_add_sta_rsp(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut add_sta_rsp: *mut tAddStaParams) {
    let mut sta_ds: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut peer_idx: u16 = 0 as u16;
    if (!(!(add_sta_rsp).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid add_sta_rsp\0".as_ptr()) as *const u8), ((b"lim_ndp_add_sta_rsp\0".as_ptr()) as *const u8));
        __qdf_mem_free(((add_sta_rsp) as *mut core::ffi::c_void));
        return;
    }
    ((*(mac_ctx)).lim).gLimProcessDefdMsgs = (((1 as i32)) as u8);
    ((*(mac_ctx)).lim).defer_caller = ((b"lim_ndp_add_sta_rsp\0".as_ptr()) as *const u8);
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Defer LIM msg %d\0".as_ptr()) as *const u8), (1 as i32));
    lim_post_msg_to_process_deferred_queue(mac_ctx);
    sta_ds = dph_lookup_hash_entry(mac_ctx, (((&raw mut (*(add_sta_rsp)).staMac)) as *mut u8), (((&raw mut (peer_idx))) as *mut u16), (((&raw mut ((*(session)).dph).dphHashTable)) as *mut dph_hash_table));
    if (!(!(sta_ds).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN: ADD_STA_RSP for unknown MAC addr %pM\0".as_ptr()) as *const u8), ((b"lim_ndp_add_sta_rsp\0".as_ptr()) as *const u8), (((&raw mut (*(add_sta_rsp)).staMac)) as *mut u8));
        __qdf_mem_free(((add_sta_rsp) as *mut core::ffi::c_void));
        return;
    }
    if (((*(add_sta_rsp)).status) != ((0 as u32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN: ADD_STA_RSP error %x for MAC addr: %pM\0".as_ptr()) as *const u8), ((b"lim_ndp_add_sta_rsp\0".as_ptr()) as *const u8), (*(add_sta_rsp)).status, (((&raw mut (*(add_sta_rsp)).staMac)) as *mut u8));
        lim_delete_dph_hash_entry(mac_ctx, (((&raw mut (*(add_sta_rsp)).staMac)) as *mut u8), peer_idx, session);
        __qdf_mem_free(((add_sta_rsp) as *mut core::ffi::c_void));
        return;
    }
    sDphHashNode::__bf_set_valid(((sta_ds) as *mut sDphHashNode), (((1 as i32)) as u8));
    ((*(sta_ds)).mlmStaContext).mlmState = (((14 as i32)) as u32);
    lim_send_sme_ndp_add_sta_rsp(mac_ctx, session, add_sta_rsp);
    __qdf_mem_free(((add_sta_rsp) as *mut core::ffi::c_void));
}

