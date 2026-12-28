// ===========================================================================
// LAYER 1: Module Core Logic — cvp_vm_msgq
// Source: qcom/opensource/eva-kernel/msm/eva/vm/cvp_vm_msgq.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_eva_t22_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut msgq_ops: cvp_msgq_ops = unsafe { { let mut __init: cvp_msgq_ops = core::mem::zeroed();
__init.msgq_init = Some(cvp_msgq_init);
__init.msgq_deinit = Some(cvp_msgq_deinit);
__init.msgq_send = Some(cvp_msgq_send_cmd);
__init.msgq_receive = (Option::<unsafe extern "C" fn(*mut cvp_msgq_drv) -> i32>::None);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cvp_ipc_msgq: cvp_msgq_drv = unsafe { { let mut __init: cvp_msgq_drv = core::mem::zeroed();
__init.ops = (((&raw mut (msgq_ops))) as *mut cvp_msgq_ops);
__init } };
}
use __globals::msgq_ops;
pub use __globals::cvp_ipc_msgq;

// source line 18
unsafe extern "C" fn cvp_msgq_receiver(mut data: *mut core::ffi::c_void) -> i32 {
    let mut msgq_drv: *mut cvp_msgq_drv = ((data) as *mut cvp_msgq_drv);
    let mut msg_ptr: *mut cvp_ipc_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_ipc_msg);
    let mut size: u64 = 0 as u64;
    let mut is_resp: bool = false;
    let mut rc: i32 = ((1 as i32)).wrapping_neg();
    if IS_ERR_OR_NULL(((msgq_drv) as *const core::ffi::c_void)) {
        return ((22 as i32)).wrapping_neg();
    }
    msg_ptr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cvp_ipc_msg);
    if (!(!(msg_ptr).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: fail to allocate mem\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_msgq_receiver\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    '__kf_loop_1: while ((1 as i32)) != 0 {
        rc = gh_msgq_recv(((*(msgq_drv)).config).handle, ((msg_ptr) as *mut core::ffi::c_void), (80u64), (((&raw mut (size))) as *mut u64), (0 as u64));
        if ((rc) != ((0 as i32))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: gh_msgq_recv fail rc=%d handle=%#x msg_ptr=%#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_msgq_receiver\0".as_ptr()) as *const u8), rc, ((*(msgq_drv)).config).handle, msg_ptr) };
                        }
                    }
                }
            }
            if ((rc) != (((11 as i32)).wrapping_neg())) {
                kfree(((msg_ptr) as *const core::ffi::c_void));
                return rc;
            }
            continue '__kf_loop_1;
        }
        is_resp = ((if ((((*(msg_ptr)).r#type) & ((((268435456 as i32)) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
        if ((((is_resp) as i32)) == ((0 as i32))) {
            {
                if (((msm_cvp_debug) & ((32768 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: %s: gh_msgq_recv cmd from remote VM\n\0".as_ptr()) as *const u8), get_debug_level_str((32768 as i32)), ((b"cvp_msgq_receiver\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            if ((((*(msgq_drv)).pending_local_cmd).r#type) == ((0 as u32))) {
                memcpy((((((&raw mut (*(msgq_drv)).pending_local_cmd)) as *mut cvp_ipc_msg)) as *mut core::ffi::c_void), ((msg_ptr) as *const core::ffi::c_void), (80u64));
                { let __lp = ((&raw mut ((*(msgq_drv)).pending_local_cmd).r#type)) as *mut u32; let __old = *__lp; let __nv = (__old ^ ((((268435456 as i32)) as u32))); *__lp = __nv; __nv };
                memcpy(((msg_ptr) as *mut core::ffi::c_void), (((((&raw mut (*(msgq_drv)).pending_local_cmd)) as *mut cvp_ipc_msg)) as *const core::ffi::c_void), (80u64));
                size = (((((((((4 as i32)) as u32)).wrapping_add(((*(msgq_drv)).pending_local_cmd).len))) << (((2 as i32)) as u32))) as u64);
                if ((size) > ((80u64))) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: msg size %d exceed max size supported %d \n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_msgq_receiver\0".as_ptr()) as *const u8), size, (80u64)) };
                                }
                            }
                        }
                    }
                    rc = ((7 as i32)).wrapping_neg();
                    ((*(msgq_drv)).pending_local_cmd).r#type = (0 as u32);
                    continue '__kf_loop_1;
                }
                rc = gh_msgq_send(((*(msgq_drv)).config).handle, ((msg_ptr) as *mut core::ffi::c_void), size, (1 as u64));
                if ((rc) < ((0 as i32))) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: failed gh_msgq_send rc %d \n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_msgq_receiver\0".as_ptr()) as *const u8), rc) };
                                }
                            }
                        }
                    }
                }
                ((*(msgq_drv)).pending_local_cmd).r#type = (0 as u32);
            } else {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Msg rejected, local cmd in use type %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_msgq_receiver\0".as_ptr()) as *const u8), ((*(msgq_drv)).pending_local_cmd).r#type) };
                            }
                        }
                    }
                }
            }
        } else {
            {
                if (((msm_cvp_debug) & ((32768 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: %s: gh_msgq_recv respond type from remote VM\n\0".as_ptr()) as *const u8), get_debug_level_str((32768 as i32)), ((b"cvp_msgq_receiver\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            if (((((((*(msg_ptr)).r#type) & ((((17 as i32)) as u32)))) != (((*(msgq_drv)).pending_remote_rsp).r#type))) || (((((*(msgq_drv)).pending_remote_rsp).r#type) > ((((6 as i32)) as u32))))) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Msg disgard,recv type %d, pend local %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_msgq_receiver\0".as_ptr()) as *const u8), (*(msg_ptr)).r#type, ((*(msgq_drv)).pending_remote_rsp).r#type) };
                            }
                        }
                    }
                }
            } else {
                memcpy((((((&raw mut (*(msgq_drv)).pending_remote_rsp)) as *mut cvp_ipc_msg)) as *mut core::ffi::c_void), ((msg_ptr) as *const core::ffi::c_void), (80u64));
                { let __lp = ((&raw mut ((*(msgq_drv)).pending_remote_rsp).r#type)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((268435456 as i32)))) as u32))); *__lp = __nv; __nv };
                complete((((((((&raw mut (*(msgq_drv)).completions)) as *mut completion)).wrapping_offset((((((*(msgq_drv)).pending_remote_rsp).r#type).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut completion));
            }
        }
    }
    return (0 as i32);
}

// source line 141
unsafe extern "C" fn cvp_complete_msgq_init(mut msgq_drv: *mut cvp_msgq_drv) -> i32 {
    let mut i: i32 = 0 as i32;
    (*(msgq_drv)).receiver_thread = { let mut __k: *mut task_struct = kthread_create_on_node(Some(cvp_msgq_receiver), ((msgq_drv) as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), ((b"CVP msgq receiver\0".as_ptr()) as *mut u8));
if (!(__kforge_is_err(((__k) as *const core::ffi::c_void)))) {
    wake_up_process(__k);
}
__k };
    if IS_ERR_OR_NULL((((*(msgq_drv)).receiver_thread) as *const core::ffi::c_void)) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to start msgq receiver thread\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(msgq_drv)).ipc_lock)) as *mut mutex), ((b"&msgq_drv->ipc_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= ((4 as i32)))) { break '__kf_loop_1; }
            init_completion((((((((&raw mut (*(msgq_drv)).completions)) as *mut completion)).wrapping_offset((i) as isize))) as *mut completion));
        }
    }
    return (0 as i32);
}

// source line 163
unsafe extern "C" fn cvp_msgq_cb(mut nb: *mut notifier_block, mut cmd: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut vm_status_payload: *mut gh_rm_notif_vm_status_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_rm_notif_vm_status_payload);
    let mut msgq_config: *mut cvp_gh_msgq_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_gh_msgq_config);
    let mut msgq_drv: *mut cvp_msgq_drv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_msgq_drv);
    let mut peer_vmid: u16 = 0 as u16;
    let mut self_vmid: u16 = 0 as u16;
    let mut rc: i32 = 0 as i32;
    if IS_ERR_OR_NULL(((nb) as *const core::ffi::c_void)) {
        return ((22 as i32)).wrapping_neg();
    }
    msgq_config = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_gh_msgq_config) };
    msgq_drv = { {
}
(((((((msgq_config) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_msgq_drv) };
    if ((cmd) != ((((1443889160 as i32)) as u64))) {
        return (0 as i32);
    }
    vm_status_payload = ((data) as *mut gh_rm_notif_vm_status_payload);
    if ((((core::ptr::read_unaligned(((&raw mut (*(vm_status_payload)).vm_status)) as *const u8)) as i32)) != ((2 as i32))) {
        return ((12 as i32)).wrapping_neg();
    }
    if (ghd_rm_get_vmid((((*(msgq_config)).peer_id) as u32), (((&raw mut (peer_vmid))) as *mut u16))) != 0 {
        return ((13 as i32)).wrapping_neg();
    }
    if (ghd_rm_get_vmid((((1 as i32)) as u32), (((&raw mut (self_vmid))) as *mut u16))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    if ((((peer_vmid) as i32)) != (((core::ptr::read_unaligned(((&raw mut (*(vm_status_payload)).vmid)) as *const u16)) as i32))) {
        return (0 as i32);
    }
    {
        if (((msm_cvp_debug) & ((32768 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: vmid=%d, peer_vmid=%d\n\0".as_ptr()) as *const u8), get_debug_level_str((32768 as i32)), ((b"cvp_msgq_cb\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(vm_status_payload)).vmid)) as *const u16)) as i32), ((peer_vmid) as i32)) };
                }
            }
        }
    }
    if !((*(msgq_config)).handle).is_null() {
        return ((15 as i32)).wrapping_neg();
    }
    (*(msgq_config)).handle = gh_msgq_register((7 as i32));
    if __kforge_is_err((((*(msgq_config)).handle) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((((*(msgq_drv)).config).handle) as *const core::ffi::c_void))) as i32);
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: PVM failed to register msgq %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                    }
                }
            }
        }
        return rc;
    }
    {
        if (((msm_cvp_debug) & ((32768 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: gh_msgq_register handle: %x\n\0".as_ptr()) as *const u8), get_debug_level_str((32768 as i32)), ((b"cvp_msgq_cb\0".as_ptr()) as *const u8), (*(msgq_config)).handle) };
                }
            }
        }
    }
    rc = cvp_complete_msgq_init(msgq_drv);
    return rc;
}

// source line 221
unsafe extern "C" fn cvp_msgq_init(mut msgq_drv: *mut cvp_msgq_drv) -> i32 {
    let mut rc: i32 = (0 as i32);
    ((*(msgq_drv)).config).label = (7 as i32);
    ((*(msgq_drv)).config).handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ((*(msgq_drv)).config).peer_id = (2 as i32);
    (((*(msgq_drv)).config).rm_nb).notifier_call = Some(cvp_msgq_cb);
    rc = gh_rm_register_notifier((((&raw mut ((*(msgq_drv)).config).rm_nb)) as *mut notifier_block));
    if (rc) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: PVM Fail register msgq notifier %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                    }
                }
            }
        }
        return rc;
    }
    {
        if (((msm_cvp_debug) & ((32768 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s:  gh_rm_register_notifier\n\0".as_ptr()) as *const u8), get_debug_level_str((32768 as i32)), ((b"cvp_msgq_init\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    return rc;
}

// source line 251
unsafe extern "C" fn cvp_msgq_deinit(mut msgq_drv: *mut cvp_msgq_drv) -> i32 {
    if !((*(msgq_drv)).receiver_thread).is_null() {
        kthread_stop((*(msgq_drv)).receiver_thread);
    }
    return (0 as i32);
}

// source line 259
unsafe extern "C" fn cvp_msgq_send_cmd(mut msgq_drv: *mut cvp_msgq_drv, mut msg: *mut core::ffi::c_void, mut msg_size: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut msg_ptr: *mut cvp_ipc_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_ipc_msg);
    '__lbl_err_param_check: {
        '__lbl_err_valid_check: {
            '__lbl_err_gh_send: {
                rc = ((1 as i32)).wrapping_neg();
                msg_ptr = ((msg) as *mut cvp_ipc_msg);
                if (!(!(((*(msgq_drv)).config).handle).is_null())) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Invalid msgq handle\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_msgq_send_cmd\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_err_param_check;
                }
                if ((msg_size) > ((((240 as i32)) as u64))) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: msg size %d exceed max size supported %d \n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_msgq_send_cmd\0".as_ptr()) as *const u8), msg_size, (240 as i32)) };
                                }
                            }
                        }
                    }
                    rc = ((7 as i32)).wrapping_neg();
                    break '__lbl_err_param_check;
                }
                mutex_lock((((&raw mut (*(msgq_drv)).ipc_lock)) as *mut mutex));
                if (((((*(msgq_drv)).pending_remote_rsp).r#type) & ((((17 as i32)) as u32)))) != 0 {
                    rc = ((1 as i32)).wrapping_neg();
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Msg rejected, local rsp occupied.\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_msgq_send_cmd\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    break '__lbl_err_valid_check;
                }
                ((*(msgq_drv)).pending_remote_rsp).r#type = (*(msg_ptr)).r#type;
                rc = gh_msgq_send(((*(msgq_drv)).config).handle, ((msg_ptr) as *mut core::ffi::c_void), msg_size, (1 as u64));
                if ((rc) < ((0 as i32))) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: failed with gh_msgq_send with rc %d \n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_msgq_send_cmd\0".as_ptr()) as *const u8), rc) };
                                }
                            }
                        }
                    }
                    break '__lbl_err_gh_send;
                }
                if (!((wait_for_completion_timeout((((((((&raw mut (*(msgq_drv)).completions)) as *mut completion)).wrapping_offset((((((*(msgq_drv)).pending_remote_rsp).r#type).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut completion), msecs_to_jiffies((((300 as i32)) as u32)))) != 0)) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s cvp ipc msg type %d timeout\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_msgq_send_cmd\0".as_ptr()) as *const u8), ((((*(msgq_drv)).pending_remote_rsp).r#type).wrapping_sub((((1 as i32)) as u32)))) };
                                }
                            }
                        }
                    }
                    rc = ((110 as i32)).wrapping_neg();
                }
                memcpy(msg, (((((&raw mut (*(msgq_drv)).pending_remote_rsp)) as *mut cvp_ipc_msg)) as *const core::ffi::c_void), (80u64));
                ((*(msgq_drv)).pending_remote_rsp).r#type = (0 as u32);
                mutex_unlock((((&raw mut (*(msgq_drv)).ipc_lock)) as *mut mutex));
                return rc;
            } // label: err_gh_send
        } // label: err_valid_check
        mutex_unlock((((&raw mut (*(msgq_drv)).ipc_lock)) as *mut mutex));
    } // label: err_param_check
    return rc;
    0 as i32
}

