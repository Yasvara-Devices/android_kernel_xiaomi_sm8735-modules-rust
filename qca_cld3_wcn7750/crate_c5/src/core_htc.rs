// ===========================================================================
// LAYER 1: Module Core Logic — htc
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/htc/htc.c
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
    pub static mut g_htc_debug_description: [ATH_DEBUG_MASK_DESCRIPTION; 5] = unsafe { { let mut __init: [ATH_DEBUG_MASK_DESCRIPTION; 5] = core::mem::zeroed();
__init[0].Mask = (((256 as i32)) as u32);
__init[0].Description[0] = 83u8;
__init[0].Description[1] = 101u8;
__init[0].Description[2] = 110u8;
__init[0].Description[3] = 100u8;
__init[1].Mask = (((512 as i32)) as u32);
__init[1].Description[0] = 82u8;
__init[1].Description[1] = 101u8;
__init[1].Description[2] = 99u8;
__init[1].Description[3] = 118u8;
__init[2].Mask = (((1024 as i32)) as u32);
__init[2].Description[0] = 83u8;
__init[2].Description[1] = 121u8;
__init[2].Description[2] = 110u8;
__init[2].Description[3] = 99u8;
__init[3].Mask = (((2048 as i32)) as u32);
__init[3].Description[0] = 68u8;
__init[3].Description[1] = 117u8;
__init[3].Description[2] = 109u8;
__init[3].Description[3] = 112u8;
__init[3].Description[4] = 32u8;
__init[3].Description[5] = 68u8;
__init[3].Description[6] = 97u8;
__init[3].Description[7] = 116u8;
__init[3].Description[8] = 97u8;
__init[3].Description[9] = 32u8;
__init[3].Description[10] = 40u8;
__init[3].Description[11] = 82u8;
__init[3].Description[12] = 88u8;
__init[3].Description[13] = 32u8;
__init[3].Description[14] = 111u8;
__init[3].Description[15] = 114u8;
__init[3].Description[16] = 32u8;
__init[3].Description[17] = 84u8;
__init[3].Description[18] = 88u8;
__init[3].Description[19] = 41u8;
__init[4].Mask = (((4096 as i32)) as u32);
__init[4].Description[0] = 83u8;
__init[4].Description[1] = 101u8;
__init[4].Description[2] = 116u8;
__init[4].Description[3] = 117u8;
__init[4].Description[4] = 112u8;
__init } };
    #[unsafe(no_mangle)]
    pub static mut debug_htc: _ATH_DEBUG_MODULE_DBG_INFO = unsafe { { let mut __init: _ATH_DEBUG_MODULE_DBG_INFO = core::mem::zeroed();
__init.pNext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _ATH_DEBUG_MODULE_DBG_INFO);
__init.ModuleName[0] = 104u8;
__init.ModuleName[1] = 116u8;
__init.ModuleName[2] = 99u8;
__init.ModuleDescription[0] = 72u8;
__init.ModuleDescription[1] = 111u8;
__init.ModuleDescription[2] = 115u8;
__init.ModuleDescription[3] = 116u8;
__init.ModuleDescription[4] = 32u8;
__init.ModuleDescription[5] = 84u8;
__init.ModuleDescription[6] = 97u8;
__init.ModuleDescription[7] = 114u8;
__init.ModuleDescription[8] = 103u8;
__init.ModuleDescription[9] = 101u8;
__init.ModuleDescription[10] = 116u8;
__init.ModuleDescription[11] = 32u8;
__init.ModuleDescription[12] = 67u8;
__init.ModuleDescription[13] = 111u8;
__init.ModuleDescription[14] = 109u8;
__init.ModuleDescription[15] = 109u8;
__init.ModuleDescription[16] = 117u8;
__init.ModuleDescription[17] = 110u8;
__init.ModuleDescription[18] = 105u8;
__init.ModuleDescription[19] = 99u8;
__init.ModuleDescription[20] = 97u8;
__init.ModuleDescription[21] = 116u8;
__init.ModuleDescription[22] = 105u8;
__init.ModuleDescription[23] = 111u8;
__init.ModuleDescription[24] = 110u8;
__init.ModuleDescription[25] = 115u8;
__init.Flags = (0 as u32);
__init.CurrentMask = (((4103 as i32)) as u32);
__init.MaxDescriptions = (((5 as u64)) as i32);
__init.pMaskDescriptions = (((&raw mut (g_htc_debug_description))) as *mut ATH_DEBUG_MASK_DESCRIPTION);
__init } };
    pub static svc_id: [u32; 3] = unsafe { { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (((256 as i32)) as u32);
__init[1] = (((261 as i32)) as u32);
__init[2] = (((262 as i32)) as u32);
__init } };
    pub static mut htc_link_vote_ids: [atomic_t; 7] = [unsafe { core::mem::zeroed() }; 7];
}
use __globals::g_htc_debug_description;
pub use __globals::debug_htc;
use __globals::svc_id;
use __globals::htc_link_vote_ids;

// source line 61
unsafe extern "C" fn destroy_htc_tx_ctrl_packet(mut pPacket: *mut _HTC_PACKET) {
    let mut netbuf: *mut sk_buff = (((*(pPacket)).pNetBufContext) as *mut sk_buff);
    if !(netbuf).is_null() {
        qdf_nbuf_free(netbuf);
    }
    __qdf_mem_free(((pPacket) as *mut core::ffi::c_void));
}

// source line 71
unsafe extern "C" fn build_htc_tx_ctrl_packet(mut osdev: *mut __qdf_device) -> *mut _HTC_PACKET {
    let mut pPacket: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    let mut netbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            pPacket = ((__qdf_mem_malloc((112u64), ((b"build_htc_tx_ctrl_packet\0".as_ptr()) as *const u8), (((77 as i32)) as u32))) as *mut _HTC_PACKET);
            if (!(!(pPacket).is_null())) {
                break '__kf_loop_1;
            }
            netbuf = qdf_nbuf_alloc_fl(osdev, (264 as u64), (20 as i32), (4 as i32), (1 as i32), ((b"build_htc_tx_ctrl_packet\0".as_ptr()) as *const u8), (((81 as i32)) as u32));
            if (!(!(netbuf).is_null())) {
                __qdf_mem_free(((pPacket) as *mut core::ffi::c_void));
                pPacket = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
                break '__kf_loop_1;
            }
            {
                (*(pPacket)).pNetBufContext = ((netbuf) as *mut core::ffi::c_void);
            }
        }
        if !(((0 as i32)) != 0) { break '__kf_loop_1; }
    }
    return pPacket;
}

// source line 93
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_free_control_tx_packet(mut target: *mut _HTC_TARGET, mut pPacket: *mut _HTC_PACKET) {
    destroy_htc_tx_ctrl_packet(pPacket);
}

// source line 107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_alloc_control_tx_packet(mut target: *mut _HTC_TARGET) -> *mut _HTC_PACKET {
    return build_htc_tx_ctrl_packet((*(target)).osdev);
}

// source line 123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_set_target_failure_callback(mut HTCHandle: *mut opaque_htc_handle, mut Callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32)>) {
    let mut target: *mut _HTC_TARGET = ((HTCHandle) as *mut _HTC_TARGET);
    ((*(target)).HTCInitInfo).TargetFailure = Callback;
}

// source line 131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_dump(mut HTCHandle: *mut opaque_htc_handle, mut CmdId: u8, mut start: bool) {
    let mut target: *mut _HTC_TARGET = ((HTCHandle) as *mut _HTC_TARGET);
    hif_dump((*(target)).hif_dev, CmdId, start);
}

// source line 138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_ce_tasklet_debug_dump(mut htc_handle: *mut opaque_htc_handle) {
    let mut target: *mut _HTC_TARGET = ((htc_handle) as *mut _HTC_TARGET);
    if (!(!((*(target)).hif_dev).is_null())) {
        return;
    }
    hif_display_stats((*(target)).hif_dev);
}

// source line 156
#[inline(always)]
unsafe extern "C" fn htc_dec_return_wmi_runtime_cnt(mut target: *mut _HTC_TARGET) -> i32 {
    return qdf_atomic_dec_return((((&raw mut (*(target)).htc_wmi_runtime_cnt)) as *mut atomic_t));
}

// source line 168
#[inline(always)]
unsafe extern "C" fn htc_init_wmi_runtime_cnt(mut target: *mut _HTC_TARGET) {
    qdf_atomic_init((((&raw mut (*(target)).htc_wmi_runtime_cnt)) as *mut atomic_t));
}

// source line 185
unsafe extern "C" fn htc_cleanup(mut target: *mut _HTC_TARGET) {
    let mut pPacket: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    let mut i: i32 = 0 as i32;
    let mut endpoint: *mut _HTC_ENDPOINT = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_ENDPOINT);
    let mut pkt_queue: *mut _HTC_PACKET_QUEUE = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET_QUEUE);
    let mut netbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    '__kf_loop_1: while ((htc_dec_return_htt_runtime_cnt(((((target) as *mut core::ffi::c_void)) as *mut opaque_htc_handle))) >= ((0 as i32))) {
        hif_rtpm_put((((4 as i32)) as u8), (((3 as i32)) as u32));
    }
    '__kf_loop_2: while ((htc_dec_return_wmi_runtime_cnt(((((target) as *mut core::ffi::c_void)) as *mut _HTC_TARGET))) >= ((0 as i32))) {
        hif_rtpm_put((((4 as i32)) as u8), (((2 as i32)) as u32));
    }
    if !((*(target)).hif_dev).is_null() {
        hif_detach_htc((*(target)).hif_dev);
        hif_mask_interrupt_call((*(target)).hif_dev);
        (*(target)).hif_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_opaque_softc);
    }
    '__kf_loop_3: while ((1 as i32)) != 0 {
        pPacket = allocate_htc_packet_container(target);
        if (!(!(pPacket).is_null())) {
            break '__kf_loop_3;
        }
        __qdf_mem_free(((pPacket) as *mut core::ffi::c_void));
    }
    qdf_spin_lock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock), ((b"htc_cleanup\0".as_ptr()) as *const u8));
    pPacket = (*(target)).pBundleFreeList;
    (*(target)).pBundleFreeList = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    qdf_spin_unlock_bh((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
    '__kf_loop_4: while !(pPacket).is_null() {
        let mut pPacketTmp: *mut _HTC_PACKET = ((((*(pPacket)).ListLink).pNext) as *mut _HTC_PACKET);
        netbuf = (((*(pPacket)).pNetBufContext) as *mut sk_buff);
        if !(netbuf).is_null() {
            qdf_nbuf_free(netbuf);
        }
        pkt_queue = (((*(pPacket)).pContext) as *mut _HTC_PACKET_QUEUE);
        if !(pkt_queue).is_null() {
            __qdf_mem_free(((pkt_queue) as *mut core::ffi::c_void));
        }
        __qdf_mem_free(((pPacket) as *mut core::ffi::c_void));
        pPacket = pPacketTmp;
    }
    qdf_trace_msg((((62 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Non flow ctrl enabled endpoints nbuf map: %d, unamp: %d\0".as_ptr()) as *const u8), ((b"htc_cleanup\0".as_ptr()) as *const u8), (*(target)).nbuf_nfc_map_count, (*(target)).nbuf_nfc_unmap_count);
    htc_flush_endpoint_txlookupQ(target, (0 as i32), ((1 as i32)) != 0);
    qdf_spinlock_destroy((((&raw mut (*(target)).HTCLock)) as *mut qdf_spinlock));
    qdf_spinlock_destroy((((&raw mut (*(target)).HTCRxLock)) as *mut qdf_spinlock));
    qdf_spinlock_destroy((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock));
    {
        i = (0 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_5; }
            endpoint = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset((i) as isize))) as *mut _HTC_ENDPOINT);
            qdf_spinlock_destroy((((&raw mut (*(endpoint)).lookup_queue_lock)) as *mut qdf_spinlock));
        }
    }
    __qdf_mem_free(((target) as *mut core::ffi::c_void));
}

// source line 264
unsafe extern "C" fn htc_runtime_pm_init(mut target: *mut _HTC_TARGET) {
    qdf_create_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(target)).queue_kicker)) as *mut __qdf_work_t), Some(htc_kick_queues), ((target) as *mut core::ffi::c_void));
}

// source line 278
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_runtime_suspend(mut htc_ctx: *mut opaque_htc_handle) -> i32 {
    return (0 as i32);
}

// source line 293
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_runtime_resume(mut htc_ctx: *mut opaque_htc_handle) -> i32 {
    let mut target: *mut _HTC_TARGET = ((htc_ctx) as *mut _HTC_TARGET);
    if (!(!(target).is_null())) {
        return (0 as i32);
    }
    qdf_sched_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(target)).queue_kicker)) as *mut __qdf_work_t));
    return (0 as i32);
}

// source line 312
unsafe extern "C" fn htc_runtime_pm_deinit(mut target: *mut _HTC_TARGET) {
    if (!(!(target).is_null())) {
        return;
    }
    qdf_destroy_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(target)).queue_kicker)) as *mut __qdf_work_t));
}

// source line 320
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_dec_return_htt_runtime_cnt(mut htc: *mut opaque_htc_handle) -> i32 {
    let mut target: *mut _HTC_TARGET = ((htc) as *mut _HTC_TARGET);
    return qdf_atomic_dec_return((((&raw mut (*(target)).htc_htt_runtime_cnt)) as *mut atomic_t));
}

// source line 334
#[inline(always)]
unsafe extern "C" fn htc_init_htt_runtime_cnt(mut target: *mut _HTC_TARGET) {
    qdf_atomic_init((((&raw mut (*(target)).htc_htt_runtime_cnt)) as *mut atomic_t));
}

// source line 360
unsafe extern "C" fn htc_update_rx_bundle_stats(mut ctx: *mut core::ffi::c_void, mut no_of_pkt_in_bundle: u8) {
}

// source line 368
unsafe extern "C" fn htc_init_link_vote_ids() {
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((7 as i32)) as u32)))) { break '__kf_loop_1; }
            qdf_atomic_init((((((((&raw mut (htc_link_vote_ids))) as *mut atomic_t)).wrapping_offset((i) as isize))) as *mut atomic_t));
        }
    }
}

// source line 377
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_log_link_user_votes() {
    let mut i: u32 = 0 as u32;
    let mut link_vote: u32 = 0 as u32;
    {
        i = (((1 as i32)) as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((7 as i32)) as u32)))) { break '__kf_loop_1; }
            link_vote = ((qdf_atomic_read((((((((&raw mut (htc_link_vote_ids))) as *mut atomic_t)).wrapping_offset((i) as isize))) as *mut atomic_t))) as u32);
            if (link_vote) != 0 {
                qdf_trace_msg((((62 as i32)) as u32), (((4 as i32)) as u32), ((b"Link vote %d user id: %d\0".as_ptr()) as *const u8), link_vote, i);
            }
        }
    }
}

// source line 391
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_vote_link_down(mut htc_handle: *mut opaque_htc_handle, mut id: u32) {
    let mut target: *mut _HTC_TARGET = ((htc_handle) as *mut _HTC_TARGET);
    if (!(!((*(target)).hif_dev).is_null())) {
        return;
    }
    if ((((id) >= ((((7 as i32)) as u32)))) || (((id) <= ((0 as u32))))) {
        qdf_trace_msg((((62 as i32)) as u32), (((2 as i32)) as u32), ((b"invalid id: %d\0".as_ptr()) as *const u8), id);
        return;
    }
    hif_vote_link_down((*(target)).hif_dev);
    qdf_atomic_dec((((((((&raw mut (htc_link_vote_ids))) as *mut atomic_t)).wrapping_offset((id) as isize))) as *mut atomic_t));
}

// source line 407
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_vote_link_up(mut htc_handle: *mut opaque_htc_handle, mut id: u32) {
    let mut target: *mut _HTC_TARGET = ((htc_handle) as *mut _HTC_TARGET);
    if (!(!((*(target)).hif_dev).is_null())) {
        return;
    }
    if ((((id) >= ((((7 as i32)) as u32)))) || (((id) <= ((0 as u32))))) {
        qdf_trace_msg((((62 as i32)) as u32), (((2 as i32)) as u32), ((b"invalid link vote user id: %d\0".as_ptr()) as *const u8), id);
        return;
    }
    hif_vote_link_up((*(target)).hif_dev);
    qdf_atomic_inc((((((((&raw mut (htc_link_vote_ids))) as *mut atomic_t)).wrapping_offset((id) as isize))) as *mut atomic_t));
}

// source line 430
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_create(mut ol_sc: *mut core::ffi::c_void, mut pInfo: *mut htc_init_info, mut osdev: *mut __qdf_device, mut con_mode: u32) -> *mut opaque_htc_handle {
    let mut htcCallbacks: hif_msg_callbacks = core::mem::zeroed::<hif_msg_callbacks>();
    let mut pEndpoint: *mut _HTC_ENDPOINT = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_ENDPOINT);
    let mut target: *mut _HTC_TARGET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_TARGET);
    let mut i: i32 = 0 as i32;
    if (!(!(ol_sc).is_null())) {
        qdf_trace_msg((((62 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ol_sc = NULL\0".as_ptr()) as *const u8), ((b"htc_create\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_htc_handle);
    }
    qdf_trace_msg((((62 as i32)) as u32), (((8 as i32)) as u32), ((b"+htc_create ..  HIF :%pK\0".as_ptr()) as *const u8), ol_sc);
    target = ((__qdf_mem_malloc((3584u64), ((b"htc_create\0".as_ptr()) as *const u8), (((446 as i32)) as u32))) as *mut _HTC_TARGET);
    if (!(!(target).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_htc_handle);
    }
    htc_runtime_pm_init(target);
    htc_credit_history_init();
    qdf_spinlock_create((((&raw mut (*(target)).HTCLock)) as *mut qdf_spinlock), ((b"htc_create\0".as_ptr()) as *const u8), (452 as i32));
    qdf_spinlock_create((((&raw mut (*(target)).HTCRxLock)) as *mut qdf_spinlock), ((b"htc_create\0".as_ptr()) as *const u8), (453 as i32));
    qdf_spinlock_create((((&raw mut (*(target)).HTCTxLock)) as *mut qdf_spinlock), ((b"htc_create\0".as_ptr()) as *const u8), (454 as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
            pEndpoint = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset((i) as isize))) as *mut _HTC_ENDPOINT);
            qdf_spinlock_create((((&raw mut (*(pEndpoint)).lookup_queue_lock)) as *mut qdf_spinlock), ((b"htc_create\0".as_ptr()) as *const u8), (457 as i32));
        }
    }
    (*(target)).is_nodrop_pkt = ((0 as i32)) != 0;
    (*(target)).htc_hdr_length_check = ((0 as i32)) != 0;
    (*(target)).wmi_ep_count = (((1 as i32)) as u8);
    {
        qdf_mem_copy((((((&raw mut (*(target)).HTCInitInfo)) as *mut htc_init_info)) as *mut core::ffi::c_void), ((pInfo) as *const core::ffi::c_void), (((48u64)) as u32));
        (*(target)).host_handle = (*(pInfo)).pContext;
        (*(target)).osdev = osdev;
        (*(target)).con_mode = con_mode;
        if (!((((*(target)).HTCInitInfo).htc_ready_timeout_ms) != 0)) {
            ((*(target)).HTCInitInfo).htc_ready_timeout_ms = (((6000 as i32)) as u32);
        }
        reset_endpoint_states(target);
        {
            {
                (*((((&raw mut (*((((&raw mut (*(target)).ControlBufferTXFreeList)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST))).pPrev = (((&raw mut (*((((&raw mut (*(target)).ControlBufferTXFreeList)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST);
                (*((((&raw mut (*((((&raw mut (*(target)).ControlBufferTXFreeList)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST))).pNext = (((&raw mut (*((((&raw mut (*(target)).ControlBufferTXFreeList)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST);
            }
            (*((((&raw mut (*(target)).ControlBufferTXFreeList)) as *mut _HTC_PACKET_QUEUE))).Depth = (0 as i32);
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((32 as i32)))) { break '__kf_loop_2; }
                let mut pPacket: *mut _HTC_PACKET = ((__qdf_mem_malloc((112u64), ((b"htc_create\0".as_ptr()) as *const u8), (((484 as i32)) as u32))) as *mut _HTC_PACKET);
                if !(pPacket).is_null() {
                    free_htc_packet_container(target, pPacket);
                }
            }
        }
        qdf_mem_zero((((((&raw mut (htcCallbacks))) as *mut hif_msg_callbacks)) as *mut core::ffi::c_void), (((48u64)) as u32));
        (htcCallbacks).Context = ((target) as *mut core::ffi::c_void);
        (htcCallbacks).rxCompletionHandler = Some(htc_rx_completion_handler);
        (htcCallbacks).txCompletionHandler = Some(htc_tx_completion_handler);
        (htcCallbacks).txResourceAvailHandler = Some(htc_tx_resource_avail_handler);
        (htcCallbacks).fwEventHandler = Some(htc_fw_event_handler);
        (htcCallbacks).update_bundle_stats = Some(htc_update_rx_bundle_stats);
        (*(target)).hif_dev = ((ol_sc) as *mut hif_opaque_softc);
        pEndpoint = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset(((0 as i32)) as isize))) as *mut _HTC_ENDPOINT);
        hif_post_init((*(target)).hif_dev, ((target) as *mut core::ffi::c_void), (((&raw mut (htcCallbacks))) as *mut hif_msg_callbacks));
        hif_get_default_pipe((*(target)).hif_dev, (((&raw mut (*(pEndpoint)).UL_PipeID)) as *mut u8), (((&raw mut (*(pEndpoint)).DL_PipeID)) as *mut u8));
        hif_set_initial_wakeup_cb((*(target)).hif_dev, (*(pInfo)).target_initial_wakeup_cb, (*(pInfo)).target_psoc);
    }
    htc_recv_init(target);
    htc_init_htt_runtime_cnt(target);
    htc_init_wmi_runtime_cnt(target);
    qdf_trace_msg((((62 as i32)) as u32), (((8 as i32)) as u32), ((b"-htc_create: (0x%pK)\0".as_ptr()) as *const u8), target);
    htc_hang_event_notifier_register(target);
    htc_init_link_vote_ids();
    hif_rtpm_register((((2 as i32)) as u32), (Option::<unsafe extern "C" fn()>::None));
    hif_rtpm_register((((3 as i32)) as u32), (Option::<unsafe extern "C" fn()>::None));
    return ((target) as *mut opaque_htc_handle);
}

// source line 537
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_destroy(mut HTCHandle: *mut opaque_htc_handle) {
    let mut target: *mut _HTC_TARGET = ((HTCHandle) as *mut _HTC_TARGET);
    {
        if ((((debug_htc).CurrentMask) & ((((8 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: +htc_destroy ..  Destroying :0x%pK\n\0".as_ptr()) as *const u8), ((b"htc_destroy\0".as_ptr()) as *const u8), target);
        }
    }
    htc_hang_event_notifier_unregister();
    if !(target).is_null() {
        hif_stop(((htc_get_hif_device(HTCHandle)) as *mut hif_opaque_softc));
        htc_cleanup(target);
        hif_rtpm_deregister((((3 as i32)) as u32));
        hif_rtpm_deregister((((2 as i32)) as u32));
    }
    {
        if ((((debug_htc).CurrentMask) & ((((8 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: -htc_destroy\n\0".as_ptr()) as *const u8), ((b"htc_destroy\0".as_ptr()) as *const u8));
        }
    }
    htc_credit_history_deinit();
}

// source line 559
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_get_hif_device(mut HTCHandle: *mut opaque_htc_handle) -> *mut core::ffi::c_void {
    let mut target: *mut _HTC_TARGET = ((HTCHandle) as *mut _HTC_TARGET);
    return (((*(target)).hif_dev) as *mut core::ffi::c_void);
}

// source line 566
unsafe extern "C" fn htc_control_tx_complete(mut Context: *mut core::ffi::c_void, mut pPacket: *mut _HTC_PACKET) {
    let mut target: *mut _HTC_TARGET = ((Context) as *mut _HTC_TARGET);
    {
        if ((((debug_htc).CurrentMask) & ((((8 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: +-htc_control_tx_complete 0x%pK (l:%d)\n\0".as_ptr()) as *const u8), ((b"htc_control_tx_complete\0".as_ptr()) as *const u8), pPacket, (*(pPacket)).ActualLength);
        }
    }
    htc_free_control_tx_packet(target, pPacket);
}

// source line 588
unsafe extern "C" fn htc_setup_epping_credit_allocation(mut scn: *mut hif_opaque_softc, mut pEntry: *mut htc_service_tx_credit_allocation, mut credits: i32) {
    match ((hif_get_bus_type(scn)) as i128) {
        0 | 5 => '__kf_sw_1: {
            { let __old = pEntry; let __nv = (__old).wrapping_offset(1); pEntry = __nv; __old };
            (*(pEntry)).service_id = (((257 as i32)) as u16);
            (*(pEntry)).CreditAllocation = ((((credits) >> (((1 as i32)) as u32))) as u8);
            { let __old = pEntry; let __nv = (__old).wrapping_offset(1); pEntry = __nv; __old };
            (*(pEntry)).service_id = (((258 as i32)) as u16);
            (*(pEntry)).CreditAllocation = ((((credits) >> (((1 as i32)) as u32))) as u8);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            { let __old = pEntry; let __nv = (__old).wrapping_offset(1); pEntry = __nv; __old };
            (*(pEntry)).service_id = (((257 as i32)) as u16);
            (*(pEntry)).CreditAllocation = ((credits) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 620
unsafe extern "C" fn htc_setup_target_buffer_assignments(mut target: *mut _HTC_TARGET) -> i32 {
    let mut pEntry: *mut htc_service_tx_credit_allocation = (core::ptr::null_mut::<core::ffi::c_void>() as *mut htc_service_tx_credit_allocation);
    let mut status: i32 = 0 as i32;
    let mut credits: i32 = 0 as i32;
    let mut creditsPerMaxMsg: i32 = { let __a: i32 = (1536 as i32); let __b: i32 = (*(target)).TargetCreditSize; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    if ({ let __a: i32 = (1536 as i32); let __b: i32 = (*(target)).TargetCreditSize; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
        { let __old = creditsPerMaxMsg; let __nv = (__old).wrapping_add(1); creditsPerMaxMsg = __nv; __old };
    }
    credits = (*(target)).TotalTransmitCredits;
    pEntry = (((((((&raw mut (*(target)).ServiceTxAllocTable)) as *mut htc_service_tx_credit_allocation)).wrapping_offset(((0 as i32)) as isize))) as *mut htc_service_tx_credit_allocation);
    status = (0 as i32);
    if (((*(target)).con_mode) == ((((8 as i32)) as u32))) {
        { let __old = pEntry; let __nv = (__old).wrapping_offset(1); pEntry = __nv; __old };
        (*(pEntry)).service_id = (((256 as i32)) as u16);
        (*(pEntry)).CreditAllocation = ((credits) as u8);
        htc_setup_epping_credit_allocation((*(target)).hif_dev, pEntry, credits);
    } else {
        let mut i: i32 = 0 as i32;
        let mut max_wmi_svc: u32 = (((3 as u64)) as u32);
        if (((((((*(target)).wmi_ep_count) as i32)) == ((0 as i32)))) || ((((((*(target)).wmi_ep_count) as u32)) > (max_wmi_svc)))) {
            return ((-1i128) as i32);
        }
        credits = { let __a: i32 = credits; let __b: i32 = (((*(target)).wmi_ep_count) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(target)).wmi_ep_count) as i32)))) { break '__kf_loop_1; }
                status = (0 as i32);
                { let __old = pEntry; let __nv = (__old).wrapping_offset(1); pEntry = __nv; __old };
                (*(pEntry)).service_id = (((*((((&raw const (svc_id))) as *const u32)).wrapping_offset((i) as isize))) as u16);
                (*(pEntry)).CreditAllocation = ((credits) as u8);
            }
        }
    }
    if ((status) == ((0 as i32))) {
        let mut i: i32 = 0 as i32;
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_2; }
                if ((((((*((((&raw mut (*(target)).ServiceTxAllocTable)) as *mut htc_service_tx_credit_allocation)).wrapping_offset((i) as isize))).service_id) as i32)) != ((0 as i32))) {
                    {
                        if ((((debug_htc).CurrentMask) & ((((4 as i32)) as u32)))) != 0 {
                            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SVS Index : %d TX : 0x%2.2X : alloc:%d\0".as_ptr()) as *const u8), ((b"htc_setup_target_buffer_assignments\0".as_ptr()) as *const u8), i, ((((*((((&raw mut (*(target)).ServiceTxAllocTable)) as *mut htc_service_tx_credit_allocation)).wrapping_offset((i) as isize))).service_id) as i32), ((((*((((&raw mut (*(target)).ServiceTxAllocTable)) as *mut htc_service_tx_credit_allocation)).wrapping_offset((i) as isize))).CreditAllocation) as i32));
                        }
                    }
                }
            }
        }
    }
    return status;
}

// source line 711
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_get_credit_allocation(mut target: *mut _HTC_TARGET, mut service_id: u16) -> u8 {
    let mut allocation: u8 = (0 as u8);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (*(target)).ServiceTxAllocTable)) as *mut htc_service_tx_credit_allocation)).wrapping_offset((i) as isize))).service_id) as i32)) == (((service_id) as i32))) {
                allocation = ((*((((&raw mut (*(target)).ServiceTxAllocTable)) as *mut htc_service_tx_credit_allocation)).wrapping_offset((i) as isize))).CreditAllocation;
            }
        }
    }
    if (((0 as i32)) == (((allocation) as i32))) {
        {
            if ((((debug_htc).CurrentMask) & ((((16 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HTC Service TX : 0x%2.2X : allocation is zero!\n\0".as_ptr()) as *const u8), ((b"htc_get_credit_allocation\0".as_ptr()) as *const u8), ((service_id) as i32));
            }
        }
    }
    return allocation;
}

// source line 732
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_wait_target(mut HTCHandle: *mut opaque_htc_handle) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut target: *mut _HTC_TARGET = ((HTCHandle) as *mut _HTC_TARGET);
    let mut pReadyMsg: *mut HTC_READY_EX_MSG = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HTC_READY_EX_MSG);
    let mut connect: htc_service_connect_req = core::mem::zeroed::<htc_service_connect_req>();
    let mut resp: htc_service_connect_resp = core::mem::zeroed::<htc_service_connect_resp>();
    let mut rdy_msg: *mut HTC_READY_MSG = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HTC_READY_MSG);
    let mut htc_rdy_msg_id: u16 = 0 as u16;
    let mut i: u8 = (0 as u8);
    let mut rx_bundle_packet: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    let mut temp_bundle_packet: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    {
        if ((((debug_htc).CurrentMask) & ((((8 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: htc_wait_target - Enter (target:0x%pK)\n\0".as_ptr()) as *const u8), ((b"htc_wait_target\0".as_ptr()) as *const u8), HTCHandle);
        }
    }
    {
        if ((((debug_htc).CurrentMask) & ((((16 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: +HWT\n\0".as_ptr()) as *const u8), ((b"htc_wait_target\0".as_ptr()) as *const u8));
        }
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            status = hif_start((*(target)).hif_dev);
            if (((0 as u32)) != (status)) {
                {
                    if ((((debug_htc).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hif_start failed\n\0".as_ptr()) as *const u8), ((b"htc_wait_target\0".as_ptr()) as *const u8));
                    }
                }
                break '__kf_loop_1;
            }
            status = htc_wait_recv_ctrl_message(target);
            if (((0 as u32)) != (status)) {
                break '__kf_loop_1;
            }
            if (((((*(target)).CtrlResponseLength) as u64)) < ((12u64))) {
                {
                    if ((((debug_htc).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid HTC Ready Msg Len:%d!\n\0".as_ptr()) as *const u8), ((b"htc_wait_target\0".as_ptr()) as *const u8), (*(target)).CtrlResponseLength);
                    }
                }
                status = (((7 as i32)) as u32);
                break '__kf_loop_1;
            }
            pReadyMsg = (((((&raw mut (*(target)).CtrlResponseBuffer)) as *mut u8)) as *mut HTC_READY_EX_MSG);
            rdy_msg = (((&raw mut (*(pReadyMsg)).Version2_0_Info)) as *mut HTC_READY_MSG);
            htc_rdy_msg_id = (((((*((((rdy_msg) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((65535 as i32)) as u32)))) as u16);
            if ((((htc_rdy_msg_id) as i32)) != ((1 as i32))) {
                {
                    if ((((debug_htc).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid HTC Ready Msg : 0x%X!\n\0".as_ptr()) as *const u8), ((b"htc_wait_target\0".as_ptr()) as *const u8), ((htc_rdy_msg_id) as i32));
                    }
                }
                status = (((7 as i32)) as u32);
                break '__kf_loop_1;
            }
            (*(target)).TotalTransmitCredits = (((((((*((((rdy_msg) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32))) as i32);
            if (((((*(target)).HTCInitInfo).cfg_wmi_credit_cnt) != 0) && (((((*(target)).HTCInitInfo).cfg_wmi_credit_cnt) < ((((*(target)).TotalTransmitCredits) as u32))))) {
                (*(target)).TotalTransmitCredits = ((((*(target)).HTCInitInfo).cfg_wmi_credit_cnt) as i32);
            }
            (*(target)).TargetCreditSize = (((((*((((rdy_msg) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))) & ((((65535 as i32)) as u32)))) as i32);
            (*(target)).MaxMsgsPerHTCBundle = ((HTC_READY_EX_MSG::__bf_get_MaxMsgsPerHTCBundle(((pReadyMsg) as *const HTC_READY_EX_MSG))) as u8);
            if (((((*(target)).MaxMsgsPerHTCBundle) as i32)) < ((1 as i32))) {
                (*(target)).MaxMsgsPerHTCBundle = (((1 as i32)) as u8);
            }
            {
                if ((((debug_htc).CurrentMask) & ((((4 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Target Ready! TX resource : %d size:%d, MaxMsgsPerHTCBundle = %d\0".as_ptr()) as *const u8), ((b"htc_wait_target\0".as_ptr()) as *const u8), (*(target)).TotalTransmitCredits, (*(target)).TargetCreditSize, (((*(target)).MaxMsgsPerHTCBundle) as i32));
                }
            }
            if (((((0 as i32)) == ((*(target)).TotalTransmitCredits))) || ((((0 as i32)) == ((*(target)).TargetCreditSize)))) {
                status = (((10 as i32)) as u32);
                break '__kf_loop_1;
            }
            (*(target)).CtrlResponseProcessing = ((0 as i32)) != 0;
            htc_setup_target_buffer_assignments(target);
            qdf_mem_zero((((((&raw mut (connect))) as *mut htc_service_connect_req)) as *mut core::ffi::c_void), (((136u64)) as u32));
            qdf_mem_zero((((((&raw mut (resp))) as *mut htc_service_connect_resp)) as *mut core::ffi::c_void), (((24u64)) as u32));
            ((connect).EpCallbacks).pContext = ((target) as *mut core::ffi::c_void);
            ((connect).EpCallbacks).EpTxComplete = Some(htc_control_tx_complete);
            ((connect).EpCallbacks).EpRecv = Some(htc_control_rx_complete);
            (connect).MaxSendQueueDepth = (2 as i32);
            (connect).service_id = (((1 as i32)) as u16);
            status = htc_connect_service(((target) as *mut opaque_htc_handle), (((&raw mut (connect))) as *mut htc_service_connect_req), (((&raw mut (resp))) as *mut htc_service_connect_resp));
        }
        if !(((0 as i32)) != 0) { break '__kf_loop_1; }
    }
    {
        if ((((debug_htc).CurrentMask) & ((((8 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: htc_wait_target - Exit (%d)\n\0".as_ptr()) as *const u8), ((b"htc_wait_target\0".as_ptr()) as *const u8), status);
        }
    }
    {
        if ((((debug_htc).CurrentMask) & ((((16 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: -HWT\n\0".as_ptr()) as *const u8), ((b"htc_wait_target\0".as_ptr()) as *const u8));
        }
    }
    return status;
}

// source line 865
unsafe extern "C" fn htc_config_target_hif_pipe(mut target: *mut _HTC_TARGET) -> i32 {
    return (0 as i32);
}

// source line 871
unsafe extern "C" fn reset_endpoint_states(mut target: *mut _HTC_TARGET) {
    let mut pEndpoint: *mut _HTC_ENDPOINT = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_ENDPOINT);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
            pEndpoint = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset((i) as isize))) as *mut _HTC_ENDPOINT);
            (*(pEndpoint)).service_id = (0 as u16);
            (*(pEndpoint)).MaxMsgLength = (0 as i32);
            (*(pEndpoint)).MaxTxQueueDepth = (0 as i32);
            (*(pEndpoint)).Id = i;
            {
                {
                    (*((((&raw mut (*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST))).pPrev = (((&raw mut (*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST);
                    (*((((&raw mut (*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST))).pNext = (((&raw mut (*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST);
                }
                (*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).Depth = (0 as i32);
            }
            {
                {
                    (*((((&raw mut (*((((&raw mut (*(pEndpoint)).TxLookupQueue)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST))).pPrev = (((&raw mut (*((((&raw mut (*(pEndpoint)).TxLookupQueue)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST);
                    (*((((&raw mut (*((((&raw mut (*(pEndpoint)).TxLookupQueue)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST))).pNext = (((&raw mut (*((((&raw mut (*(pEndpoint)).TxLookupQueue)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST);
                }
                (*((((&raw mut (*(pEndpoint)).TxLookupQueue)) as *mut _HTC_PACKET_QUEUE))).Depth = (0 as i32);
            }
            {
                {
                    (*((((&raw mut (*((((&raw mut (*(pEndpoint)).RxBufferHoldQueue)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST))).pPrev = (((&raw mut (*((((&raw mut (*(pEndpoint)).RxBufferHoldQueue)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST);
                    (*((((&raw mut (*((((&raw mut (*(pEndpoint)).RxBufferHoldQueue)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST))).pNext = (((&raw mut (*((((&raw mut (*(pEndpoint)).RxBufferHoldQueue)) as *mut _HTC_PACKET_QUEUE))).QueueHead)) as *mut _DL_LIST);
                }
                (*((((&raw mut (*(pEndpoint)).RxBufferHoldQueue)) as *mut _HTC_PACKET_QUEUE))).Depth = (0 as i32);
            }
            (*(pEndpoint)).target = target;
            (*(pEndpoint)).TxCreditFlowEnabled = (htc_credit_flow) != 0;
            (*(pEndpoint)).num_requeues_warn = (0 as u32);
            (*(pEndpoint)).total_num_requeues = (0 as u32);
            qdf_atomic_init((((&raw mut (*(pEndpoint)).TxProcessCount)) as *mut atomic_t));
        }
    }
}

// source line 899
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_start(mut HTCHandle: *mut opaque_htc_handle) -> u32 {
    let mut netbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = (0 as u32);
    let mut target: *mut _HTC_TARGET = ((HTCHandle) as *mut _HTC_TARGET);
    let mut pSetupComp: *mut HTC_SETUP_COMPLETE_EX_MSG = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HTC_SETUP_COMPLETE_EX_MSG);
    let mut pSendPacket: *mut _HTC_PACKET = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_PACKET);
    {
        if ((((debug_htc).CurrentMask) & ((((8 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: htc_start Enter\n\0".as_ptr()) as *const u8), ((b"htc_start\0".as_ptr()) as *const u8));
        }
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            htc_config_target_hif_pipe(target);
            pSendPacket = htc_alloc_control_tx_packet(target);
            if (!(!(pSendPacket).is_null())) {
                {
                    { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/htc/htc.c\0".as_ptr()) as *mut u8), (916 as i32), ((b"false\0".as_ptr()) as *mut u8)) };
                }
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: allocControlTxPacket failed\0".as_ptr()) as *const u8), ((b"htc_start\0".as_ptr()) as *const u8), ((b"htc_start\0".as_ptr()) as *const u8));
                status = (((2 as i32)) as u32);
                break '__kf_loop_1;
            }
            netbuf = (((*(pSendPacket)).pNetBufContext) as *mut sk_buff);
            qdf_nbuf_put_tail(netbuf, (12u64));
            pSetupComp = ((qdf_nbuf_data(netbuf)) as *mut HTC_SETUP_COMPLETE_EX_MSG);
            qdf_mem_zero(((pSetupComp) as *mut core::ffi::c_void), (((12u64)) as u32));
            (*((((pSetupComp) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) = (((((*((((pSetupComp) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((((!((65535 as i32)))) as u32)))) | ((((5 as i32)) as u32)));
            if (!((htc_credit_flow) != 0)) {
                {
                    if ((((debug_htc).CurrentMask) & ((((8 as i32)) as u32)))) != 0 {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HTC will not use TX credit flow control\0".as_ptr()) as *const u8), ((b"htc_start\0".as_ptr()) as *const u8));
                    }
                }
                { let __bp = ((pSetupComp) as *mut HTC_SETUP_COMPLETE_EX_MSG); let __old = HTC_SETUP_COMPLETE_EX_MSG::__bf_get_SetupFlags(__bp as *const HTC_SETUP_COMPLETE_EX_MSG); let __nv = (__old | ((((2 as i32)) as u32))); HTC_SETUP_COMPLETE_EX_MSG::__bf_set_SetupFlags(__bp, __nv); __nv };
            } else {
                {
                    if ((((debug_htc).CurrentMask) & ((((8 as i32)) as u32)))) != 0 {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HTC using TX credit flow control\0".as_ptr()) as *const u8), ((b"htc_start\0".as_ptr()) as *const u8));
                    }
                }
            }
            if ((((hif_get_bus_type((*(target)).hif_dev)) == ((4 as i32)))) || (((hif_get_bus_type((*(target)).hif_dev)) == ((5 as i32))))) {
                hif_set_bundle_mode((*(target)).hif_dev, ((1 as i32)) != 0, (64 as i32));
                HTC_SETUP_COMPLETE_EX_MSG::__bf_set_MaxMsgsPerBundledRecv(((pSetupComp) as *mut HTC_SETUP_COMPLETE_EX_MSG), (((64 as i32)) as u32));
            }
            {
                (*(pSendPacket)).pPktContext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                (*(pSendPacket)).pBuffer = ((pSetupComp) as *mut u8);
                (*(pSendPacket)).ActualLength = (((12u64)) as u32);
                (*(pSendPacket)).Endpoint = (0 as i32);
                (((*(pSendPacket)).PktInfo).AsTx).Tag = (((1 as i32)) as u16);
                (((*(pSendPacket)).PktInfo).AsTx).Flags = (0 as u32);
                (((*(pSendPacket)).PktInfo).AsTx).SendFlags = (0 as u8);
            }
            status = htc_send_pkt(((target) as *mut opaque_htc_handle), pSendPacket);
            if (((0 as u32)) != (status)) {
                break '__kf_loop_1;
            }
        }
        if !(((0 as i32)) != 0) { break '__kf_loop_1; }
    }
    {
        if ((((debug_htc).CurrentMask) & ((((8 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: htc_start Exit\n\0".as_ptr()) as *const u8), ((b"htc_start\0".as_ptr()) as *const u8));
        }
    }
    return status;
}

// source line 971
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_flush_surprise_remove(mut HTCHandle: *mut opaque_htc_handle) {
    let mut target: *mut _HTC_TARGET = ((HTCHandle) as *mut _HTC_TARGET);
    let mut i: i32 = 0 as i32;
    let mut pEndpoint: *mut _HTC_ENDPOINT = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_ENDPOINT);
    {
        if ((((debug_htc).CurrentMask) & ((((8 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: +htc_flush_surprise_remove\n\0".as_ptr()) as *const u8), ((b"htc_flush_surprise_remove\0".as_ptr()) as *const u8));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
            pEndpoint = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset((i) as isize))) as *mut _HTC_ENDPOINT);
            htc_flush_rx_hold_queue(target, pEndpoint);
            htc_flush_endpoint_tx(target, pEndpoint, (0 as u16));
        }
    }
    hif_flush_surprise_remove((*(target)).hif_dev);
    reset_endpoint_states(target);
    {
        if ((((debug_htc).CurrentMask) & ((((8 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: -htc_flush_surprise_remove\n\0".as_ptr()) as *const u8), ((b"htc_flush_surprise_remove\0".as_ptr()) as *const u8));
        }
    }
}

// source line 1008
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_stop(mut HTCHandle: *mut opaque_htc_handle) {
    let mut target: *mut _HTC_TARGET = ((HTCHandle) as *mut _HTC_TARGET);
    let mut i: i32 = 0 as i32;
    let mut endpoint: *mut _HTC_ENDPOINT = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_ENDPOINT);
    {
        if ((((debug_htc).CurrentMask) & ((((8 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: +htc_stop\n\0".as_ptr()) as *const u8), ((b"htc_stop\0".as_ptr()) as *const u8));
        }
    }
    htc_runtime_pm_deinit(target);
    qdf_trace_msg((((62 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: endpoints cleanup\n\0".as_ptr()) as *const u8), ((b"htc_stop\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
            endpoint = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset((i) as isize))) as *mut _HTC_ENDPOINT);
            htc_flush_rx_hold_queue(target, endpoint);
            htc_flush_endpoint_tx(target, endpoint, (0 as u16));
            if ((*(endpoint)).ul_is_polled) != 0 {
                qdf_timer_stop((((&raw mut (*(endpoint)).ul_poll_timer)) as *mut __qdf_timer_t));
                qdf_timer_free((((&raw mut (*(endpoint)).ul_poll_timer)) as *mut __qdf_timer_t));
            }
        }
    }
    qdf_trace_msg((((62 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: stopping hif layer\n\0".as_ptr()) as *const u8), ((b"htc_stop\0".as_ptr()) as *const u8));
    hif_stop((*(target)).hif_dev);
    qdf_trace_msg((((62 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: flush endpoints Tx lookup queue\n\0".as_ptr()) as *const u8), ((b"htc_stop\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_2; }
            endpoint = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset((i) as isize))) as *mut _HTC_ENDPOINT);
            if (((((*(endpoint)).service_id) as i32)) == ((256 as i32))) {
                htc_flush_endpoint_txlookupQ(target, i, ((0 as i32)) != 0);
            } else {
                if (((((((*(endpoint)).service_id) as i32)) == ((1 as i32)))) || ((((((((*(endpoint)).service_id) as i32)) == ((768 as i32)))) && ((!(((*(endpoint)).ul_is_polled) != 0)))))) {
                    htc_flush_endpoint_txlookupQ(target, i, ((1 as i32)) != 0);
                }
            }
        }
    }
    qdf_trace_msg((((62 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: resetting endpoints state\n\0".as_ptr()) as *const u8), ((b"htc_stop\0".as_ptr()) as *const u8));
    reset_endpoint_states(target);
    {
        if ((((debug_htc).CurrentMask) & ((((8 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: -htc_stop\n\0".as_ptr()) as *const u8), ((b"htc_stop\0".as_ptr()) as *const u8));
        }
    }
}

// source line 1078
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_dump_credit_states(mut HTCHandle: *mut opaque_htc_handle) {
    let mut target: *mut _HTC_TARGET = ((HTCHandle) as *mut _HTC_TARGET);
    let mut pEndpoint: *mut _HTC_ENDPOINT = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _HTC_ENDPOINT);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
            pEndpoint = (((((((&raw mut (*(target)).endpoint)) as *mut _HTC_ENDPOINT)).wrapping_offset((i) as isize))) as *mut _HTC_ENDPOINT);
            if (((0 as i32)) == ((((*(pEndpoint)).service_id) as i32))) {
                continue '__kf_loop_1;
            }
            {
                if ((((debug_htc).CurrentMask) & ((((65535 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: --- EP : %d  service_id: 0x%X    --------------\n\0".as_ptr()) as *const u8), ((b"htc_dump_credit_states\0".as_ptr()) as *const u8), (*(pEndpoint)).Id, (((*(pEndpoint)).service_id) as i32));
                }
            }
            {
                if ((((debug_htc).CurrentMask) & ((((65535 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  TxCredits          : %d\n\0".as_ptr()) as *const u8), ((b"htc_dump_credit_states\0".as_ptr()) as *const u8), (*(pEndpoint)).TxCredits);
                }
            }
            {
                if ((((debug_htc).CurrentMask) & ((((65535 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  TxCreditSize       : %d\n\0".as_ptr()) as *const u8), ((b"htc_dump_credit_states\0".as_ptr()) as *const u8), (*(pEndpoint)).TxCreditSize);
                }
            }
            {
                if ((((debug_htc).CurrentMask) & ((((65535 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  TxCreditsPerMaxMsg : %d\n\0".as_ptr()) as *const u8), ((b"htc_dump_credit_states\0".as_ptr()) as *const u8), (*(pEndpoint)).TxCreditsPerMaxMsg);
                }
            }
            {
                if ((((debug_htc).CurrentMask) & ((((65535 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  TxQueueDepth       : %d\n\0".as_ptr()) as *const u8), ((b"htc_dump_credit_states\0".as_ptr()) as *const u8), (*((((&raw mut (*(pEndpoint)).TxQueue)) as *mut _HTC_PACKET_QUEUE))).Depth);
                }
            }
            {
                if ((((debug_htc).CurrentMask) & ((((65535 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ----------------------------------------\n\0".as_ptr()) as *const u8), ((b"htc_dump_credit_states\0".as_ptr()) as *const u8));
                }
            }
        }
    }
}

// source line 1109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_get_endpoint_statistics(mut HTCHandle: *mut opaque_htc_handle, mut Endpoint: i32, mut Action: u32, mut pStats: *mut htc_endpoint_stats) -> bool {
    return ((0 as i32)) != 0;
}

// source line 1162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_get_targetdef(mut htc_handle: *mut opaque_htc_handle) -> *mut core::ffi::c_void {
    let mut target: *mut _HTC_TARGET = ((htc_handle) as *mut _HTC_TARGET);
    return hif_get_targetdef((*(target)).hif_dev);
}

// source line 1254
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_can_suspend_link(mut htc_handle: *mut opaque_htc_handle) -> bool {
    let mut target: *mut _HTC_TARGET = ((htc_handle) as *mut _HTC_TARGET);
    if (!(!((*(target)).hif_dev).is_null())) {
        return ((0 as i32)) != 0;
    }
    return hif_can_suspend_link((*(target)).hif_dev);
}

// source line 1265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_pm_runtime_get(mut htc_handle: *mut opaque_htc_handle) -> i32 {
    return ((hif_rtpm_get((0 as u8), (((3 as i32)) as u32))) as i32);
}

// source line 1270
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_pm_runtime_put(mut htc_handle: *mut opaque_htc_handle) -> i32 {
    return ((hif_rtpm_put((((4 as i32)) as u8), (((3 as i32)) as u32))) as i32);
}

// source line 1283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_set_wmi_endpoint_count(mut htc_handle: *mut opaque_htc_handle, mut wmi_ep_count: u8) {
    let mut target: *mut _HTC_TARGET = ((htc_handle) as *mut _HTC_TARGET);
    (*(target)).wmi_ep_count = wmi_ep_count;
}

// source line 1296
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_get_wmi_endpoint_count(mut htc_handle: *mut opaque_htc_handle) -> u8 {
    let mut target: *mut _HTC_TARGET = ((htc_handle) as *mut _HTC_TARGET);
    return (*(target)).wmi_ep_count;
}

