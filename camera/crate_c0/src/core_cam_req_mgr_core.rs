// ===========================================================================
// LAYER 1: Module Core Logic — cam_req_mgr_core
// Source: qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_core.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t0_init_completion"]
    fn init_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_camera_c0_t0_trace_cam_delay_detect"]
    fn trace_cam_delay_detect(entity: *const u8, text: *const u8, req_id: u64, ctx_id: u32, link_hdl: i32, session_hdl: i32, rc: i32);
    #[link_name = "__kabi_wrap_camera_c0_t0_trace_cam_flush_req"]
    fn trace_cam_flush_req(link: *mut cam_req_mgr_core_link, info: *mut cam_req_mgr_flush_info);
    #[link_name = "__kabi_wrap_camera_c0_t0_trace_cam_req_mgr_add_req"]
    fn trace_cam_req_mgr_add_req(link: *mut cam_req_mgr_core_link, idx: i32, add_req: *mut cam_req_mgr_add_request, tbl: *mut cam_req_mgr_req_tbl, dev: *mut cam_req_mgr_connected_device);
    #[link_name = "__kabi_wrap_camera_c0_t0_trace_cam_req_mgr_apply_request"]
    fn trace_cam_req_mgr_apply_request(link: *mut cam_req_mgr_core_link, req: *mut cam_req_mgr_apply_request, dev: *mut cam_req_mgr_connected_device);
    #[link_name = "__kabi_wrap_camera_c0_t0_trace_cam_req_mgr_connect_device"]
    fn trace_cam_req_mgr_connect_device(link: *mut cam_req_mgr_core_link, info: *mut cam_req_mgr_device_info);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut debug_tool_init_count: i32 = (0 as i32);
    pub static mut debug_tool: u32 = (((1 as i32)) as u32);
    pub static __param_str_debug_tool: [u8; 11] = [100u8, 101u8, 98u8, 117u8, 103u8, 95u8, 116u8, 111u8, 111u8, 108u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_debug_tool: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_debug_tool))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (debug_tool))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    pub static mut g_crm_core_dev: *mut cam_req_mgr_core_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_device);
    pub static mut g_links: [cam_req_mgr_core_link; 8] = [unsafe { core::mem::zeroed() }; 8];
    pub static mut cam_req_mgr_ops: cam_req_mgr_crm_cb = unsafe { { let mut __init: cam_req_mgr_crm_cb = core::mem::zeroed();
__init.notify_trigger = Some(cam_req_mgr_cb_notify_trigger);
__init.notify_err = Some(cam_req_mgr_cb_notify_err);
__init.add_req = Some(cam_req_mgr_cb_add_req);
__init.notify_timer = Some(cam_req_mgr_cb_notify_timer);
__init.notify_stop = Some(cam_req_mgr_cb_notify_stop);
__init.notify_msg = Some(cam_req_mgr_cb_notify_msg);
__init } };
}
pub use __globals::debug_tool_init_count;
use __globals::debug_tool;
use __globals::__param_str_debug_tool;
use __globals::__param_debug_tool;
use __globals::g_crm_core_dev;
use __globals::g_links;
use __globals::cam_req_mgr_ops;

// source line 35
unsafe extern "C" fn __cam_req_mgr_reset_apply_data(mut link: *mut cam_req_mgr_core_link) {
    let mut pd: i32 = 0 as i32;
    {
        pd = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pd; let __nv = (__old).wrapping_add(1); pd = __nv; __old }; }
            if !(((pd) < ((3 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut ((*(link)).req).apply_data)) as *mut cam_req_mgr_apply)).wrapping_offset((pd) as isize))).req_id = ((((1 as i32)).wrapping_neg()) as i64);
            ((*((((&raw mut ((*(link)).req).prev_apply_data)) as *mut cam_req_mgr_apply)).wrapping_offset((pd) as isize))).req_id = ((((1 as i32)).wrapping_neg()) as i64);
        }
    }
}

// source line 45
unsafe extern "C" fn __cam_req_mgr_reset_state_monitor_array(mut link: *mut cam_req_mgr_core_link) {
    let mut i: i32 = (0 as i32);
    let mut state_monitor: *mut cam_req_mgr_state_monitor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_state_monitor);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((108 as i32)))) { break '__kf_loop_1; }
            state_monitor = (((((((&raw mut ((*(link)).req).state_monitor)) as *mut cam_req_mgr_state_monitor)).wrapping_offset((i) as isize))) as *mut cam_req_mgr_state_monitor);
            (*(state_monitor)).req_state = (((6 as i32)) as u32);
            (*(state_monitor)).req_id = ((((1 as i32)).wrapping_neg()) as i64);
            (*(state_monitor)).frame_id = ((((1 as i32)).wrapping_neg()) as i64);
            memset((((((&raw mut (*(state_monitor)).time_stamp)) as *mut timespec64)) as *mut core::ffi::c_void), (0 as i32), (16u64));
            memset((((((&raw mut (*(state_monitor)).name)) as *mut [u8; 256])) as *mut core::ffi::c_void), (0 as i32), (256u64));
        }
    }
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_core_link_reset(mut link: *mut cam_req_mgr_core_link) {
    let mut i: i32 = (0 as i32);
    spin_lock_bh((((&raw mut ((*(link)).req).reset_link_spin_lock)) as *mut spinlock));
    (*(link)).link_hdl = (0 as i32);
    (*(link)).num_devs = (0 as i32);
    (*(link)).max_delay = (0 as u32);
    (*(link)).min_delay = (((2 as i32)) as u32);
    (*(link)).workq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_workq);
    (*(link)).pd_mask = (0 as i32);
    (*(link)).l_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device);
    ((*(link)).req).in_q = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_queue);
    ((*(link)).req).l_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl);
    ((*(link)).req).num_tbl = (0 as i32);
    (*(link)).watchdog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_timer);
    spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
    (*(link)).state = (0 as u32);
    spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
    (*(link)).parent = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(link)).sync_link_sof_skip = ((0 as i32)) != 0;
    (*(link)).open_req_cnt = (0 as u32);
    (*(link)).last_flush_id = ((((1 as i32)).wrapping_neg()) as i64);
    (*(link)).initial_sync_req = ((((1 as i32)).wrapping_neg()) as i64);
    (*(link)).dual_trigger = ((0 as i32)) != 0;
    (*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
    (*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (0 as u32);
    (*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
    (*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (0 as u32);
    (*(link)).in_msync_mode = ((0 as i32)) != 0;
    (*(link)).retry_cnt = (0 as u32);
    (*(link)).is_shutdown = ((0 as i32)) != 0;
    (*(link)).initial_skip = ((1 as i32)) != 0;
    (*(link)).sof_timestamp = (0 as u64);
    (*(link)).prev_sof_timestamp = (0 as u64);
    (*(link)).skip_init_frame = ((0 as i32)) != 0;
    (*(link)).num_sync_links = (0 as i32);
    (*(link)).last_sof_trigger_jiffies = (0 as u64);
    (*(link)).wq_congestion = ((0 as i32)) != 0;
    (*(link)).try_for_internal_recovery = ((0 as i32)) != 0;
    (*(link)).is_sending_req = ((0 as i32)) != 0;
    (*(link)).resume_sync_curr_mask = (0 as u32);
    (*(link)).resume_sync_dev_mask = (0 as u32);
    (*(link)).exp_time_for_resume = (0 as u32);
    atomic_set((((&raw mut (*(link)).eof_event_cnt)) as *mut atomic_t), (0 as i32));
    (*(link)).cont_empty_slots = (0 as u32);
    __cam_req_mgr_reset_apply_data(link);
    __cam_req_mgr_reset_state_monitor_array(link);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
        }
    }
    spin_unlock_bh((((&raw mut ((*(link)).req).reset_link_spin_lock)) as *mut spinlock));
    mutex_lock((((&raw mut (*(link)).lock)) as *mut mutex));
    (*(link)).properties_mask = (0 as u32);
    mutex_unlock((((&raw mut (*(link)).lock)) as *mut mutex));
}

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_handle_core_shutdown() {
    let mut session: *mut cam_req_mgr_core_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
    let mut tsession: *mut cam_req_mgr_core_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
    let mut ses_info: cam_req_mgr_session_info = core::mem::zeroed::<cam_req_mgr_session_info>();
    if (!((list_empty((((((&raw mut (*(g_crm_core_dev)).session_head)) as *mut list_head)) as *const list_head))) != 0)) {
        {
            { { let __v: *mut cam_req_mgr_core_session = { {
}
((((((((*((((&raw mut (*(g_crm_core_dev)).session_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_req_mgr_core_session) }; session = __v; __v }; { let __v: *mut cam_req_mgr_core_session = { {
}
(((((((((*(session)).entry).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_req_mgr_core_session) }; tsession = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_req_mgr_core_session = tsession; session = __v; __v }; { let __v: *mut cam_req_mgr_core_session = { {
}
(((((((((*(tsession)).entry).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_req_mgr_core_session) }; tsession = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(session)).entry)) as *mut list_head)) as *const list_head), (((((&raw mut (*(g_crm_core_dev)).session_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                (ses_info).session_hdl = (*(session)).session_hdl;
                cam_req_mgr_destroy_session((((&raw mut (ses_info))) as *mut cam_req_mgr_session_info), ((1 as i32)) != 0);
            }
        }
    }
}

// source line 135
unsafe extern "C" fn __cam_req_mgr_setup_payload(mut workq: *mut cam_req_mgr_core_workq) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut task_data: *mut crm_task_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_task_payload);
    task_data = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((((*(workq)).task).num_task) as u64)).wrapping_mul((80u64))), (3264 as u32), ((b"__cam_req_mgr_setup_payload\0".as_ptr()) as *const u8), (143 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((((((*(workq)).task).num_task) as u64)).wrapping_mul((80u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((((((*(workq)).task).num_task) as u64)).wrapping_mul((80u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof(((((*(workq)).task).num_task) as u64), (80u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof(((((*(workq)).task).num_task) as u64), (80u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } } })) as *mut crm_task_payload);
    if (!(!(task_data).is_null())) {
        rc = ((12 as i32)).wrapping_neg();
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((*(workq)).task).num_task))) { break '__kf_loop_1; }
                ((*(((*(workq)).task).pool).wrapping_offset((i) as isize))).payload = ((((((task_data).wrapping_offset((i) as isize))) as *mut crm_task_payload)) as *mut core::ffi::c_void);
            }
        }
    }
    return rc;
}

// source line 164
unsafe extern "C" fn __cam_req_mgr_find_pd_tbl(mut tbl: *mut cam_req_mgr_req_tbl, mut delay: i32) -> *mut cam_req_mgr_req_tbl {
    if (!(!(tbl).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl);
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            if ((delay) != ((*(tbl)).pd)) {
                tbl = (*(tbl)).next;
            } else {
                return tbl;
            }
        }
        if !(((tbl) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl)))) { break '__kf_loop_1; }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl);
}

// source line 189
unsafe extern "C" fn __cam_req_mgr_inc_idx(mut val: *mut i32, mut step: i32, mut max_val: i32) {
    (*(val)) = { let __a: i32 = (((*(val))).wrapping_add(step)); let __b: i32 = max_val; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
}

// source line 203
unsafe extern "C" fn __cam_req_mgr_dec_idx(mut val: *mut i32, mut step: i32, mut max_val: i32) {
    (*(val)) = (((*(val))).wrapping_sub(step));
    if (((*(val))) < ((0 as i32))) {
        (*(val)) = ((max_val).wrapping_add((*(val))));
    }
}

// source line 220
unsafe extern "C" fn __cam_req_mgr_inject_delay(mut tbl: *mut cam_req_mgr_req_tbl, mut curr_idx: i32, mut trigger: u32) -> i32 {
    let mut slot: *mut cam_req_mgr_tbl_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_tbl_slot);
    let mut rc: i32 = (0 as i32);
    '__kf_loop_1: while !(tbl).is_null() {
        slot = (((((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((curr_idx) as isize))) as *mut cam_req_mgr_tbl_slot);
        if ((((trigger) == ((((1 as i32)) as u32)))) && ((((*(slot)).inject_delay_at_sof) > ((0 as u32))))) {
            { let __lp = ((&raw mut (*(slot)).inject_delay_at_sof)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_inject_delay\0".as_ptr()) as *const u8), (234 as i32), ((b"Delay injected by pd %d device at SOF, inject_delay_at_sof:%d\0".as_ptr()) as *const u8), (*(tbl)).pd, (*(slot)).inject_delay_at_sof);
 };
}
 };
            rc = ((11 as i32)).wrapping_neg();
        } else {
            if ((((trigger) == ((((2 as i32)) as u32)))) && ((((*(slot)).inject_delay_at_eof) > ((0 as u32))))) {
                { let __lp = ((&raw mut (*(slot)).inject_delay_at_eof)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_inject_delay\0".as_ptr()) as *const u8), (241 as i32), ((b"Delay injected by pd %d device at EOF, inject_delay_at_eof:%d\0".as_ptr()) as *const u8), (*(tbl)).pd, (*(slot)).inject_delay_at_eof);
 };
}
 };
                rc = ((11 as i32)).wrapping_neg();
            }
        }
        __cam_req_mgr_dec_idx((((&raw mut (curr_idx))) as *mut i32), (*(tbl)).pd_delta, (*(tbl)).num_slots);
        tbl = (*(tbl)).next;
    }
    return rc;
}

// source line 260
unsafe extern "C" fn __cam_req_mgr_dev_handle_to_name(mut dev_hdl: i32, mut link: *mut cam_req_mgr_core_link) -> *mut u8 {
    let mut dev: *mut cam_req_mgr_connected_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device);
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_1; }
            dev = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
            if ((dev_hdl) == ((*(dev)).dev_hdl)) {
                return (((&raw mut ((*(dev)).dev_info).name)) as *mut u8);
            }
        }
    }
    return ((b"Invalid dev_hdl\0".as_ptr()) as *mut u8);
}

// source line 285
unsafe extern "C" fn __cam_req_mgr_name_to_dev_handle(mut dev_name: *mut u8, mut link: *mut cam_req_mgr_core_link) -> i32 {
    let mut dev: *mut cam_req_mgr_connected_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device);
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_1; }
            dev = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_name_to_dev_handle\0".as_ptr()) as *const u8), (294 as i32), ((b"dev name %s, iterate dev name %s\0".as_ptr()) as *const u8), dev_name, (((&raw mut ((*(dev)).dev_info).name)) as *mut u8));
 };
}
 };
            if ((strcmp(((dev_name) as *const u8), (((((&raw mut ((*(dev)).dev_info).name)) as *mut u8)) as *const u8))) == ((0 as i32))) {
                return (*(dev)).dev_hdl;
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 315
unsafe extern "C" fn __cam_req_mgr_find_dev_name(mut link: *mut cam_req_mgr_core_link, mut req_id: i64, mut pd: u32, mut masked_val: u32) {
    let mut i: i32 = (0 as i32);
    let mut dev: *mut cam_req_mgr_connected_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_1; }
            dev = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
            if ((((*(dev)).dev_info).p_delay) == (pd)) {
                if (((((masked_val) as u64)) & ((((1 as u64)) << (((*(dev)).dev_bit) as u32))))) != 0 {
                    continue '__kf_loop_1;
                }
                if (*(link)).wq_congestion {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_req_mgr_find_dev_name\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (4 as i32), (3 as i32), ((b"__cam_req_mgr_find_dev_name\0".as_ptr()) as *const u8), (331 as i32), ((b"WQ congestion, Skip Frame: req: %lld not ready on link: 0x%x for pd: %d dev: %s open_req count: %u\0".as_ptr()) as *const u8), req_id, (*(link)).link_hdl, pd, (((&raw mut ((*(dev)).dev_info).name)) as *mut u8), (*(link)).open_req_cnt);
 };
 };
                } else {
                    { cam_print_log((3 as i32), (4 as i32), (3 as i32), ((b"__cam_req_mgr_find_dev_name\0".as_ptr()) as *const u8), (336 as i32), ((b"Skip Frame: req: %lld not ready on link: 0x%x for pd: %d dev: %s open_req count: %u\0".as_ptr()) as *const u8), req_id, (*(link)).link_hdl, pd, (((&raw mut ((*(dev)).dev_info).name)) as *mut u8), (*(link)).open_req_cnt);
 };
                }
            }
        }
    }
}

// source line 341
unsafe extern "C" fn __cam_req_mgr_operation_type_to_str(mut r#type: u32) -> *const u8 {
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"REQ_READY\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"NOTIFY_TRIGGER\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"PROCESS_TRIGGER\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"SEND_REQ\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"NOTIFY_ERR\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"PROCESS_ERR\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"INVALID_TYPE\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 362
unsafe extern "C" fn __cam_req_mgr_update_state_monitor_array(mut link: *mut cam_req_mgr_core_link, mut state: *mut cam_req_mgr_state_monitor) {
    let mut idx: i32 = ((*(link)).req).next_state_idx;
    let mut dev_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut state_monitor: *mut cam_req_mgr_state_monitor = (((((((&raw mut ((*(link)).req).state_monitor)) as *mut cam_req_mgr_state_monitor)).wrapping_offset((idx) as isize))) as *mut cam_req_mgr_state_monitor);
    dev_name = __cam_req_mgr_dev_handle_to_name((*(state)).dev_hdl, link);
    spin_lock_bh((((&raw mut ((*(link)).req).monitor_slock)) as *mut spinlock));
    { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_req_mgr_update_state_monitor_array\0".as_ptr()) as *const u8), (379 as i32), ((b"Update: link_hdl %x dev %x dev_name %s req_id %lld frame_id %lld set to State: %s\0".as_ptr()) as *const u8), (*(link)).link_hdl, (*(state)).dev_hdl, dev_name, (*(state)).req_id, (*(state)).frame_id, __cam_req_mgr_operation_type_to_str((*(state)).req_state));
 };
}
 };
    (*(state_monitor)).req_state = (*(state)).req_state;
    (*(state_monitor)).req_id = (*(state)).req_id;
    (*(state_monitor)).dev_hdl = (*(state)).dev_hdl;
    (*(state_monitor)).frame_id = (*(state)).frame_id;
    scnprintf((((&raw mut (*(state_monitor)).name)) as *mut u8), (256u64), ((b"%s\0".as_ptr()) as *const u8), dev_name);
    ktime_get_clocktai_ts64((((&raw mut (*(state_monitor)).time_stamp)) as *mut timespec64));
    __cam_req_mgr_inc_idx((((&raw mut ((*(link)).req).next_state_idx)) as *mut i32), (1 as i32), (108 as i32));
    spin_unlock_bh((((&raw mut ((*(link)).req).monitor_slock)) as *mut spinlock));
}

// source line 401
unsafe extern "C" fn __cam_req_mgr_dump_state_monitor_array(mut link: *mut cam_req_mgr_core_link) {
    let mut i: i32 = 0 as i32;
    let mut idx: i32 = ((*(link)).req).next_state_idx;
    let mut ts: tm = core::mem::zeroed::<tm>();
    let mut timespec: timespec64 = core::mem::zeroed::<timespec64>();
    ktime_get_clocktai_ts64((((&raw mut (timespec))) as *mut timespec64));
    time64_to_tm((timespec).tv_sec, (0 as i32), (((&raw mut (ts))) as *mut tm));
    { cam_print_log((3 as i32), (4 as i32), (3 as i32), ((b"__cam_req_mgr_dump_state_monitor_array\0".as_ptr()) as *const u8), (419 as i32), ((b"Link %x start dump state monitor array, time: %d-%d %d:%d:%d.%lld\0".as_ptr()) as *const u8), (*(link)).link_hdl, (((ts).tm_mon).wrapping_add((1 as i32))), (ts).tm_mday, (ts).tm_hour, (ts).tm_min, (ts).tm_sec, { let __a: i64 = (timespec).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
    { cam_print_log((3 as i32), (4 as i32), (3 as i32), ((b"__cam_req_mgr_dump_state_monitor_array\0".as_ptr()) as *const u8), (422 as i32), ((b"%16s  %6s  %10s  %8s  %10s\0".as_ptr()) as *const u8), ((b"state\0".as_ptr()) as *mut u8), ((b"req id\0".as_ptr()) as *mut u8), ((b"dev hdl\0".as_ptr()) as *mut u8), ((b"frame id\0".as_ptr()) as *mut u8), ((b"time stamp\0".as_ptr()) as *mut u8));
 };
    spin_lock_bh((((&raw mut ((*(link)).req).monitor_slock)) as *mut spinlock));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((108 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut ((*(link)).req).state_monitor)) as *mut cam_req_mgr_state_monitor)).wrapping_offset((idx) as isize))).req_state) != ((((6 as i32)) as u32))) {
                time64_to_tm((((*((((&raw mut ((*(link)).req).state_monitor)) as *mut cam_req_mgr_state_monitor)).wrapping_offset((idx) as isize))).time_stamp).tv_sec, (0 as i32), (((&raw mut (ts))) as *mut tm));
                { cam_print_log((3 as i32), (4 as i32), (3 as i32), ((b"__cam_req_mgr_dump_state_monitor_array\0".as_ptr()) as *const u8), (435 as i32), ((b"%16s  %6d  %10x  %8d  %d-%d %d:%d:%d.%lld\0".as_ptr()) as *const u8), __cam_req_mgr_operation_type_to_str(((*((((&raw mut ((*(link)).req).state_monitor)) as *mut cam_req_mgr_state_monitor)).wrapping_offset((idx) as isize))).req_state), ((*((((&raw mut ((*(link)).req).state_monitor)) as *mut cam_req_mgr_state_monitor)).wrapping_offset((idx) as isize))).req_id, ((*((((&raw mut ((*(link)).req).state_monitor)) as *mut cam_req_mgr_state_monitor)).wrapping_offset((idx) as isize))).dev_hdl, ((*((((&raw mut ((*(link)).req).state_monitor)) as *mut cam_req_mgr_state_monitor)).wrapping_offset((idx) as isize))).frame_id, (((ts).tm_mon).wrapping_add((1 as i32))), (ts).tm_mday, (ts).tm_hour, (ts).tm_min, (ts).tm_sec, { let __a: i64 = (((*((((&raw mut ((*(link)).req).state_monitor)) as *mut cam_req_mgr_state_monitor)).wrapping_offset((idx) as isize))).time_stamp).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
            }
            __cam_req_mgr_inc_idx((((&raw mut (idx))) as *mut i32), (1 as i32), (108 as i32));
        }
    }
    spin_unlock_bh((((&raw mut ((*(link)).req).monitor_slock)) as *mut spinlock));
}

// source line 449
unsafe extern "C" fn __cam_req_mgr_notify_frame_skip(mut link: *mut cam_req_mgr_core_link, mut trigger: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut pd: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut found: bool = ((0 as i32)) != 0;
    let mut frame_skip: cam_req_mgr_apply_request = core::mem::zeroed::<cam_req_mgr_apply_request>();
    let mut apply_data: *mut cam_req_mgr_apply = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_apply);
    let mut dev: *mut cam_req_mgr_connected_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device);
    let mut slot: *mut cam_req_mgr_tbl_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_tbl_slot);
    let mut frame_duration_changing: bool = ((0 as i32)) != 0;
    let mut evt_data: cam_req_mgr_link_evt_data = core::mem::zeroed::<cam_req_mgr_link_evt_data>();
    apply_data = (((&raw mut ((*(link)).req).prev_apply_data)) as *mut cam_req_mgr_apply);
    if (((((*(link)).max_delay) < ((0 as u32)))) || ((((*(link)).max_delay) >= ((((3 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_notify_frame_skip\0".as_ptr()) as *const u8), (466 as i32), ((b"link->max_delay is out of bounds: %d\0".as_ptr()) as *const u8), (*(link)).max_delay);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_1; }
            dev = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
            if ((((((*(dev)).dev_info).dev_id) == ((((1 as i32)) as u32)))) && (((!((*(dev)).ops).is_null()) && (((*((*(dev)).ops)).process_evt).is_some())))) {
                (evt_data).req_id = ((((*(apply_data).wrapping_offset(((*((*(dev)).pd_tbl)).pd) as isize))).req_id) as u64);
                (evt_data).dev_hdl = (*(dev)).dev_hdl;
                (evt_data).link_hdl = (*(link)).link_hdl;
                (evt_data).evt_type = (((9 as i32)) as u32);
                spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                ((evt_data).u).is_recovery = (((*(link)).state) == ((((3 as i32)) as u32)));
                spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                rc = (((*((*(dev)).ops)).process_evt).unwrap_unchecked())((((&raw mut (evt_data))) as *mut cam_req_mgr_link_evt_data));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_notify_frame_skip\0".as_ptr()) as *const u8), (485 as i32), ((b"Failed to send FRAME_SKIP_AVALIABLE on link 0x%x dev 0x%x\0".as_ptr()) as *const u8), (*(link)).link_hdl, (*(dev)).dev_hdl);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                frame_duration_changing = ((evt_data).u).frame_duration_changing;
                break '__kf_loop_1;
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_2; }
            dev = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
            pd = ((((*(dev)).dev_info).p_delay) as i32);
            if ((pd) >= ((3 as i32))) {
                { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"__cam_req_mgr_notify_frame_skip\0".as_ptr()) as *const u8), (498 as i32), ((b"pd %d greater than max\0".as_ptr()) as *const u8), pd);
 };
                continue '__kf_loop_2;
            }
            found = ((0 as i32)) != 0;
            idx = ((*(apply_data).wrapping_offset((pd) as isize))).idx;
            slot = (((((((&raw mut (*((*(dev)).pd_tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((idx) as isize))) as *mut cam_req_mgr_tbl_slot);
            {
                j = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (((*(slot)).ops).num_dev))) { break '__kf_loop_3; }
                    if (((*(dev)).dev_hdl) == ((*((((&raw mut ((*(slot)).ops).dev_hdl)) as *mut i32)).wrapping_offset((j) as isize)))) {
                        found = ((1 as i32)) != 0;
                        break '__kf_loop_3;
                    }
                }
            }
            if ((((((trigger) == ((((1 as i32)) as u32)))) && ((((found) as i32)) != 0))) && ((((((*(slot)).ops).apply_at_eof) as i32)) != 0)) {
                continue '__kf_loop_2;
            }
            if ((((((trigger) == ((((2 as i32)) as u32)))) && ((((found) as i32)) != 0))) && ((!(((*(slot)).ops).apply_at_eof)))) {
                continue '__kf_loop_2;
            }
            (frame_skip).dev_hdl = (*(dev)).dev_hdl;
            (frame_skip).link_hdl = (*(link)).link_hdl;
            (frame_skip).request_id = ((((*(apply_data).wrapping_offset((pd) as isize))).req_id) as u64);
            (frame_skip).trigger_point = trigger;
            (frame_skip).report_if_bubble = (0 as i32);
            (frame_skip).last_applied_max_pd_req = ((*((((&raw mut ((*(link)).req).prev_apply_data)) as *mut cam_req_mgr_apply)).wrapping_offset(((*(link)).max_delay) as isize))).req_id;
            (frame_skip).frame_duration_changing = frame_duration_changing;
            { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_req_mgr_notify_frame_skip\0".as_ptr()) as *const u8), (542 as i32), ((b"Notify_frame_skip: link: 0x%x pd %d req_id %lld last_applied %lld frame_duration_changing:%d\0".as_ptr()) as *const u8), (*(link)).link_hdl, pd, ((*(apply_data).wrapping_offset((pd) as isize))).req_id, ((*((((&raw mut ((*(link)).req).prev_apply_data)) as *mut cam_req_mgr_apply)).wrapping_offset(((*(link)).max_delay) as isize))).req_id, ((frame_duration_changing) as i32));
 };
}
 };
            if ((!((*(dev)).ops).is_null()) && (((*((*(dev)).ops)).notify_frame_skip).is_some())) {
                (((*((*(dev)).ops)).notify_frame_skip).unwrap_unchecked())((((&raw mut (frame_skip))) as *mut cam_req_mgr_apply_request));
            }
        }
    }
    return rc;
}

// source line 560
unsafe extern "C" fn __cam_req_mgr_send_evt(mut req_id: u64, mut r#type: u32, mut error: u32, mut link: *mut cam_req_mgr_core_link) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut evt_data: cam_req_mgr_link_evt_data = { let mut __init: cam_req_mgr_link_evt_data = core::mem::zeroed();
__init.link_hdl = (0 as i32);
__init };
    let mut device: *mut cam_req_mgr_connected_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device);
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_send_evt\0".as_ptr()) as *const u8), (572 as i32), ((b"Notify event type: %d to all connected devices on link: 0x%x\0".as_ptr()) as *const u8), r#type, (*(link)).link_hdl);
 };
}
 };
    if (*(link)).try_for_internal_recovery {
        (evt_data).try_for_recovery = ((1 as i32)) != 0;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_1; }
            device = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
            (evt_data).dev_hdl = (*(device)).dev_hdl;
            (evt_data).link_hdl = (*(link)).link_hdl;
            (evt_data).req_id = req_id;
            (evt_data).evt_type = r#type;
            if ((r#type) == ((((7 as i32)) as u32))) {
                ((evt_data).u).properties_mask = (*(link)).properties_mask;
            } else {
                ((evt_data).u).error = error;
            }
            if ((!((*(device)).ops).is_null()) && (((*((*(device)).ops)).process_evt).is_some())) {
                rc = (((*((*(device)).ops)).process_evt).unwrap_unchecked())((((&raw mut (evt_data))) as *mut cam_req_mgr_link_evt_data));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_send_evt\0".as_ptr()) as *const u8), (595 as i32), ((b"Failed to send evt %d on link 0x%x dev 0x%x req %lld\0".as_ptr()) as *const u8), r#type, (*(link)).link_hdl, (*(device)).dev_hdl, req_id);
 };
                    break '__kf_loop_1;
                }
            }
        }
    }
    (*(link)).try_for_internal_recovery = (evt_data).try_for_recovery;
    return rc;
}

// source line 615
unsafe extern "C" fn __cam_req_mgr_notify_error_on_link(mut link: *mut cam_req_mgr_core_link, mut dev: *mut cam_req_mgr_connected_device) -> i32 {
    let mut session: *mut cam_req_mgr_core_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
    let mut msg: cam_req_mgr_message = { let mut __init: cam_req_mgr_message = core::mem::zeroed();
__init.session_hdl = (0 as i32);
__init };
    let mut rc: i32 = (0 as i32);
    let mut pd: i32 = 0 as i32;
    session = (((*(link)).parent) as *mut cam_req_mgr_core_session);
    if (!(!(session).is_null())) {
        { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"__cam_req_mgr_notify_error_on_link\0".as_ptr()) as *const u8), (625 as i32), ((b"session ptr NULL %x\0".as_ptr()) as *const u8), (*(link)).link_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    pd = ((((*(dev)).dev_info).p_delay) as i32);
    if ((pd) >= ((3 as i32))) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_notify_error_on_link\0".as_ptr()) as *const u8), (631 as i32), ((b"pd : %d is more than expected\0".as_ptr()) as *const u8), pd);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(link)).min_delay) >= ((((3 as i32)) as u32))) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_notify_error_on_link\0".as_ptr()) as *const u8), (637 as i32), ((b"min pd : %d is more than expected\0".as_ptr()) as *const u8), (*(link)).min_delay);
 };
        return ((22 as i32)).wrapping_neg();
    }
    __cam_req_mgr_send_evt(((((*((((&raw mut ((*(link)).req).apply_data)) as *mut cam_req_mgr_apply)).wrapping_offset(((*(link)).min_delay) as isize))).req_id) as u64), (((5 as i32)) as u32), (((2 as i32)) as u32), link);
    if (*(link)).try_for_internal_recovery {
        { cam_print_log((3 as i32), (4 as i32), (3 as i32), ((b"__cam_req_mgr_notify_error_on_link\0".as_ptr()) as *const u8), (651 as i32), ((b"Internal recovery succeeded on link: 0x%x\0".as_ptr()) as *const u8), (*(link)).link_hdl);
 };
        return (0 as i32);
    }
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_req_mgr_notify_error_on_link\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (4 as i32), (1 as i32), ((b"__cam_req_mgr_notify_error_on_link\0".as_ptr()) as *const u8), (657 as i32), ((b"Notifying userspace to trigger recovery on link 0x%x for session %d\0".as_ptr()) as *const u8), (*(link)).link_hdl, (*(session)).session_hdl);
 };
 };
    __cam_req_mgr_dump_state_monitor_array(link);
    memset((((((&raw mut (msg))) as *mut cam_req_mgr_message)) as *mut core::ffi::c_void), (0 as i32), (64u64));
    (msg).session_hdl = (*(session)).session_hdl;
    (((msg).u).err_msg).error_type = (((3 as i32)) as u32);
    (((msg).u).err_msg).request_id = ((((*((((&raw mut ((*(link)).req).apply_data)) as *mut cam_req_mgr_apply)).wrapping_offset((pd) as isize))).req_id) as u32);
    (((msg).u).err_msg).link_hdl = (*(link)).link_hdl;
    (((msg).u).err_msg).resource_size = (0 as u32);
    (((msg).u).err_msg).error_code = (((1 as u64)) as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_notify_error_on_link\0".as_ptr()) as *const u8), (672 as i32), ((b"Failed for device: %s while applying request: %lld\0".as_ptr()) as *const u8), (((&raw mut ((*(dev)).dev_info).name)) as *mut u8), ((*((((&raw mut ((*(link)).req).apply_data)) as *mut cam_req_mgr_apply)).wrapping_offset((pd) as isize))).req_id);
 };
}
 };
    rc = cam_req_mgr_notify_message((((&raw mut (msg))) as *mut cam_req_mgr_message), (((1 as i32)) as u32), (((134217728 as i32)) as u32));
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_req_mgr_notify_error_on_link\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (4 as i32), (1 as i32), ((b"__cam_req_mgr_notify_error_on_link\0".as_ptr()) as *const u8), (681 as i32), ((b"Error in notifying recovery for session %d link 0x%x rc %d\0".as_ptr()) as *const u8), (*(session)).session_hdl, (*(link)).link_hdl, rc);
 };
 };
    }
    return rc;
}

// source line 700
unsafe extern "C" fn __cam_req_mgr_traverse(mut traverse_data: *mut cam_req_mgr_traverse) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut next_idx: i32 = (*(traverse_data)).idx;
    let mut curr_idx: i32 = (*(traverse_data)).idx;
    let mut tbl: *mut cam_req_mgr_req_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl);
    let mut apply_data: *mut cam_req_mgr_apply = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_apply);
    let mut slot: *mut cam_req_mgr_tbl_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_tbl_slot);
    if (((!(!((*(traverse_data)).tbl).is_null()))) || ((!(!((*(traverse_data)).apply_data).is_null())))) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_traverse\0".as_ptr()) as *const u8), (711 as i32), ((b"NULL pointer %pK %pK\0".as_ptr()) as *const u8), (*(traverse_data)).tbl, (*(traverse_data)).apply_data);
 };
        (*(traverse_data)).result = (0 as u32);
        return ((22 as i32)).wrapping_neg();
    }
    tbl = (*(traverse_data)).tbl;
    apply_data = (*(traverse_data)).apply_data;
    slot = (((((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((curr_idx) as isize))) as *mut cam_req_mgr_tbl_slot);
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_traverse\0".as_ptr()) as *const u8), (723 as i32), ((b"Enter pd %d idx %d state %d skip %d status %d skip_idx %d\0".as_ptr()) as *const u8), (*(tbl)).pd, curr_idx, ((*((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((curr_idx) as isize))).state, (*(tbl)).skip_traverse, ((*((((&raw mut (*((*(traverse_data)).in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((curr_idx) as isize))).status, ((*((((&raw mut (*((*(traverse_data)).in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((curr_idx) as isize))).skip_idx);
 };
}
 };
    if ((((((((*((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((curr_idx) as isize))).state) == ((((2 as i32)) as u32)))) || (((((*((((&raw mut (*((*(traverse_data)).in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((curr_idx) as isize))).skip_idx) == ((1 as i32)))))) || ((((*(tbl)).skip_traverse) > ((0 as i32))))) {
        if !((*(tbl)).next).is_null() {
            __cam_req_mgr_dec_idx((((&raw mut (next_idx))) as *mut i32), (*(tbl)).pd_delta, (*(tbl)).num_slots);
            (*(traverse_data)).idx = next_idx;
            (*(traverse_data)).tbl = (*(tbl)).next;
            rc = __cam_req_mgr_traverse(traverse_data);
        }
        if ((rc) >= ((0 as i32))) {
            { let __lp = ((&raw mut (*(traverse_data)).result)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((*(tbl)).pd) as u32))) as u32))); *__lp = __nv; __nv };
            if (((((*(traverse_data)).validate_only) as i32)) == ((0 as i32))) {
                ((*(apply_data).wrapping_offset(((*(tbl)).pd) as isize))).pd = (*(tbl)).pd;
                ((*(apply_data).wrapping_offset(((*(tbl)).pd) as isize))).req_id = ((*((((&raw mut (*((*(traverse_data)).in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((curr_idx) as isize))).req_id;
                ((*(apply_data).wrapping_offset(((*(tbl)).pd) as isize))).idx = curr_idx;
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_traverse\0".as_ptr()) as *const u8), (748 as i32), ((b"req_id: %lld with pd of %d\0".as_ptr()) as *const u8), ((*(apply_data).wrapping_offset(((*(tbl)).pd) as isize))).req_id, ((*(apply_data).wrapping_offset(((*(tbl)).pd) as isize))).pd);
 };
}
 };
                if (((*(tbl)).skip_traverse) > ((0 as i32))) {
                    ((*(apply_data).wrapping_offset(((*(tbl)).pd) as isize))).req_id = ((((1 as i32)).wrapping_neg()) as i64);
                    { let __lp = ((&raw mut (*(tbl)).skip_traverse)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                }
            }
        } else {
            return rc;
        }
    } else {
        ((*(traverse_data)).result_data).req_id = ((*((((&raw mut (*((*(traverse_data)).in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((curr_idx) as isize))).req_id;
        ((*(traverse_data)).result_data).pd = (((*(tbl)).pd) as u32);
        ((*(traverse_data)).result_data).masked_value = (((((*(tbl)).dev_mask) as u32)) & ((*(slot)).req_ready_map));
        { let __lp = ((&raw mut (*(traverse_data)).result)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << (((*(tbl)).pd) as u32))))) as u32))); *__lp = __nv; __nv };
        return ((11 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 786
unsafe extern "C" fn __cam_req_mgr_in_q_skip_idx(mut in_q: *mut cam_req_mgr_req_queue, mut idx: i32) {
    ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))).req_id = ((((1 as i32)).wrapping_neg()) as i64);
    ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))).skip_idx = (1 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_in_q_skip_idx\0".as_ptr()) as *const u8), (791 as i32), ((b"SET IDX SKIP on slot= %d\0".as_ptr()) as *const u8), idx);
 };
}
 };
}

// source line 802
unsafe extern "C" fn __cam_req_mgr_tbl_set_id(mut tbl: *mut cam_req_mgr_req_tbl, mut req: *mut cam_req_mgr_req_data) {
    if (!(!(tbl).is_null())) {
        return;
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            (*(tbl)).id = { let __lp = ((&raw mut (*(req)).num_tbl)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_tbl_set_id\0".as_ptr()) as *const u8), (811 as i32), ((b"%d: pd %d skip_traverse %d delta %d\0".as_ptr()) as *const u8), (*(tbl)).id, (*(tbl)).pd, (*(tbl)).skip_traverse, (*(tbl)).pd_delta);
 };
}
 };
            tbl = (*(tbl)).next;
        }
        if !(((tbl) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl)))) { break '__kf_loop_1; }
    }
}

// source line 826
unsafe extern "C" fn __cam_req_mgr_tbl_set_all_skip_cnt(mut l_tbl: *mut *mut cam_req_mgr_req_tbl) {
    let mut tbl: *mut cam_req_mgr_req_tbl = (*(l_tbl));
    let mut max_pd: i32 = 0 as i32;
    if (!(!(tbl).is_null())) {
        return;
    }
    max_pd = (*(tbl)).pd;
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            (*(tbl)).skip_traverse = ((max_pd).wrapping_sub((*(tbl)).pd));
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_tbl_set_all_skip_cnt\0".as_ptr()) as *const u8), (840 as i32), ((b"%d: pd %d skip_traverse %d delta %d\0".as_ptr()) as *const u8), (*(tbl)).id, (*(tbl)).pd, (*(tbl)).skip_traverse, (*(tbl)).pd_delta);
 };
}
 };
            tbl = (*(tbl)).next;
        }
        if !(((tbl) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl)))) { break '__kf_loop_1; }
    }
}

// source line 855
unsafe extern "C" fn __cam_req_mgr_find_slot_for_req(mut in_q: *mut cam_req_mgr_req_queue, mut req_id: i64) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut slot: *mut cam_req_mgr_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_slot);
    idx = (*(in_q)).rd_idx;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(in_q)).num_slots))) { break '__kf_loop_1; }
            slot = (((((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))) as *mut cam_req_mgr_slot);
            if (((*(slot)).req_id) == (req_id)) {
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_find_slot_for_req\0".as_ptr()) as *const u8), (867 as i32), ((b"req: %lld found at idx: %d status: %d sync_mode: %d\0".as_ptr()) as *const u8), req_id, idx, (*(slot)).status, (*(slot)).sync_mode);
 };
}
 };
                break '__kf_loop_1;
            }
            __cam_req_mgr_dec_idx((((&raw mut (idx))) as *mut i32), (1 as i32), (*(in_q)).num_slots);
        }
    }
    if ((i) >= ((*(in_q)).num_slots)) {
        idx = ((1 as i32)).wrapping_neg();
    }
    return idx;
}

// source line 886
unsafe extern "C" fn __cam_req_mgr_disconnect_req_on_sync_link(mut link: *mut cam_req_mgr_core_link, mut slot: *mut cam_req_mgr_slot) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut sync_idx: i32 = 0 as i32;
    let mut sync_slot: *mut cam_req_mgr_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_slot);
    let mut sync_in_q: *mut cam_req_mgr_req_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_queue);
    let mut sync_link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(slot)).num_sync_links))) { break '__kf_loop_1; }
            sync_link = cam_get_link_priv((*((((&raw mut (*(slot)).sync_link_hdls)) as *mut i32)).wrapping_offset((i) as isize)));
            if (!(!(sync_link).is_null())) {
                continue '__kf_loop_1;
            }
            sync_in_q = ((*(sync_link)).req).in_q;
            sync_idx = __cam_req_mgr_find_slot_for_req(sync_in_q, (*(slot)).req_id);
            if ((sync_idx) < ((0 as i32))) {
                continue '__kf_loop_1;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_disconnect_req_on_sync_link\0".as_ptr()) as *const u8), (908 as i32), ((b"Req: %llu on link: 0x%x flushed, update sync_link: 0x%x at slot: %d\0".as_ptr()) as *const u8), (*(slot)).req_id, (*(link)).link_hdl, (*(sync_link)).link_hdl, sync_idx);
 };
}
 };
            sync_slot = (((((((&raw mut (*(sync_in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((sync_idx) as isize))) as *mut cam_req_mgr_slot);
            if (((*(sync_slot)).sync_mode) == ((1 as i32))) {
                (*(sync_slot)).sync_mode = (0 as i32);
                (*(sync_slot)).num_sync_links = (0 as i32);
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((3 as i32)))) { break '__kf_loop_2; }
                        if (((*((((&raw mut (*(sync_slot)).sync_link_hdls)) as *mut i32)).wrapping_offset((j) as isize))) == ((*(link)).link_hdl)) {
                            (*((((&raw mut (*(sync_slot)).sync_link_hdls)) as *mut i32)).wrapping_offset((j) as isize)) = (0 as i32);
                        }
                    }
                }
            }
        }
    }
}

// source line 931
unsafe extern "C" fn __cam_req_mgr_flush_req_slot(mut link: *mut cam_req_mgr_core_link) {
    let mut i: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut slot: *mut cam_req_mgr_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_slot);
    let mut tbl: *mut cam_req_mgr_req_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl);
    let mut in_q: *mut cam_req_mgr_req_queue = ((*(link)).req).in_q;
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((*(in_q)).num_slots))) { break '__kf_loop_1; }
            slot = (((((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))) as *mut cam_req_mgr_slot);
            tbl = ((*(link)).req).l_tbl;
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_flush_req_slot\0".as_ptr()) as *const u8), (945 as i32), ((b"RESET idx: %d req_id: %lld slot->status: %d\0".as_ptr()) as *const u8), idx, (*(slot)).req_id, (*(slot)).status);
 };
}
 };
            if (((((*(slot)).req_id) > ((0 as i64)))) && (((*(slot)).num_sync_links) != 0)) {
                __cam_req_mgr_disconnect_req_on_sync_link(link, slot);
            }
            (*(slot)).req_id = ((((1 as i32)).wrapping_neg()) as i64);
            (*(slot)).bubble_times = (0 as u32);
            (*(slot)).internal_recovered = ((0 as i32)) != 0;
            (*(slot)).skip_idx = (1 as i32);
            (*(slot)).recover = (0 as i32);
            (*(slot)).additional_timeout = (0 as i32);
            (*(slot)).sync_mode = (0 as i32);
            (*(slot)).status = (0 as u32);
            (*(slot)).num_sync_links = (0 as i32);
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((3 as i32)))) { break '__kf_loop_2; }
                    (*((((&raw mut (*(slot)).sync_link_hdls)) as *mut i32)).wrapping_offset((i) as isize)) = (0 as i32);
                }
            }
            '__kf_loop_3: while ((tbl) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl))) {
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_flush_req_slot\0".as_ptr()) as *const u8), (966 as i32), ((b"pd: %d: idx %d state %d\0".as_ptr()) as *const u8), (*(tbl)).pd, idx, ((*((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((idx) as isize))).state);
 };
}
 };
                ((*((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((idx) as isize))).req_ready_map = (0 as u32);
                ((*((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((idx) as isize))).req_apply_map = (0 as u32);
                ((*((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((idx) as isize))).state = (0 as u32);
                (((*((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((idx) as isize))).ops).apply_at_eof = ((0 as i32)) != 0;
                {
                    i = (0 as i32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((4 as i32)))) { break '__kf_loop_4; }
                        (*((((&raw mut (((*((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((idx) as isize))).ops).dev_hdl)) as *mut i32)).wrapping_offset((i) as isize)) = ((1 as i32)).wrapping_neg();
                    }
                }
                (((*((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((idx) as isize))).ops).num_dev = (0 as u32);
                tbl = (*(tbl)).next;
            }
        }
    }
    atomic_set((((&raw mut (*(link)).eof_event_cnt)) as *mut atomic_t), (0 as i32));
    (*(in_q)).wr_idx = (0 as i32);
    (*(in_q)).rd_idx = (0 as i32);
    (*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
    (*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (0 as u32);
    (*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
    (*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (0 as u32);
    (*(link)).cont_empty_slots = (0 as u32);
}

// source line 997
unsafe extern "C" fn __cam_req_mgr_reset_req_slot(mut link: *mut cam_req_mgr_core_link, mut idx: i32) {
    let mut i: i32 = 0 as i32;
    let mut slot: *mut cam_req_mgr_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_slot);
    let mut tbl: *mut cam_req_mgr_req_tbl = ((*(link)).req).l_tbl;
    let mut in_q: *mut cam_req_mgr_req_queue = ((*(link)).req).in_q;
    if ((idx) < ((0 as i32))) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_reset_req_slot\0".as_ptr()) as *const u8), (1006 as i32), ((b"Wrong array idx is sent, idx: %d\0".as_ptr()) as *const u8), idx);
 };
        return;
    }
    slot = (((((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))) as *mut cam_req_mgr_slot);
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_reset_req_slot\0".as_ptr()) as *const u8), (1011 as i32), ((b"RESET: idx: %d: slot->status %d\0".as_ptr()) as *const u8), idx, (*(slot)).status);
 };
}
 };
    if (((((*(slot)).status) == ((((1 as i32)) as u32)))) || ((((*(in_q)).last_applied_idx) == (idx)))) {
        return;
    }
    if (((((*(slot)).req_id) > ((0 as i64)))) && (((*(slot)).num_sync_links) != 0)) {
        __cam_req_mgr_disconnect_req_on_sync_link(link, slot);
    }
    (*(slot)).req_id = ((((1 as i32)).wrapping_neg()) as i64);
    (*(slot)).bubble_times = (0 as u32);
    (*(slot)).internal_recovered = ((0 as i32)) != 0;
    (*(slot)).skip_idx = (0 as i32);
    (*(slot)).recover = (0 as i32);
    (*(slot)).additional_timeout = (0 as i32);
    (*(slot)).recovery_counter = (0 as i32);
    (*(slot)).sync_mode = (0 as i32);
    (*(slot)).status = (0 as u32);
    (*(slot)).num_sync_links = (0 as i32);
    (*(slot)).skip_set = ((0 as i32)) != 0;
    (*(slot)).frame_sync_shift = (0 as u64);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(slot)).sync_link_hdls)) as *mut i32)).wrapping_offset((i) as isize)) = (0 as i32);
        }
    }
    '__kf_loop_2: while ((tbl) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl))) {
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_reset_req_slot\0".as_ptr()) as *const u8), (1040 as i32), ((b"pd: %d: idx %d state %d\0".as_ptr()) as *const u8), (*(tbl)).pd, idx, ((*((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((idx) as isize))).state);
 };
}
 };
        ((*((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((idx) as isize))).req_ready_map = (0 as u32);
        ((*((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((idx) as isize))).req_apply_map = (0 as u32);
        ((*((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((idx) as isize))).state = (0 as u32);
        ((*((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((idx) as isize))).inject_delay_at_sof = (0 as u32);
        ((*((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((idx) as isize))).inject_delay_at_eof = (0 as u32);
        (((*((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((idx) as isize))).ops).apply_at_eof = ((0 as i32)) != 0;
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_3; }
                (*((((&raw mut (((*((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((idx) as isize))).ops).dev_hdl)) as *mut i32)).wrapping_offset((i) as isize)) = ((1 as i32)).wrapping_neg();
            }
        }
        (((*((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((idx) as isize))).ops).num_dev = (0 as u32);
        tbl = (*(tbl)).next;
    }
}

// source line 1062
unsafe extern "C" fn __cam_req_mgr_validate_crm_wd_timer(mut link: *mut cam_req_mgr_core_link) {
    let mut idx: i32 = (0 as i32);
    let mut next_frame_timeout: i32 = 0 as i32;
    let mut current_frame_timeout: i32 = 0 as i32;
    let mut max_frame_timeout: i32 = 0 as i32;
    let mut current_req_id: i64 = 0 as i64;
    let mut next_req_id: i64 = 0 as i64;
    let mut in_q: *mut cam_req_mgr_req_queue = ((*(link)).req).in_q;
    if (*(link)).skip_init_frame {
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_validate_crm_wd_timer\0".as_ptr()) as *const u8), (1072 as i32), ((b"skipping modifying wd timer for first frame after streamon\0".as_ptr()) as *const u8));
 };
}
 };
        (*(link)).skip_init_frame = ((0 as i32)) != 0;
        return;
    }
    idx = (*(in_q)).rd_idx;
    __cam_req_mgr_dec_idx((((&raw mut (idx))) as *mut i32), (((((*(link)).max_delay).wrapping_sub((((1 as i32)) as u32)))) as i32), (*(in_q)).num_slots);
    next_frame_timeout = ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))).additional_timeout;
    next_req_id = ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))).req_id;
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_validate_crm_wd_timer\0".as_ptr()) as *const u8), (1085 as i32), ((b"rd_idx: %d idx: %d next_req_id: %lld next_frame_timeout: %d ms\0".as_ptr()) as *const u8), (*(in_q)).rd_idx, idx, next_req_id, next_frame_timeout);
 };
}
 };
    idx = (*(in_q)).rd_idx;
    __cam_req_mgr_dec_idx((((&raw mut (idx))) as *mut i32), (((*(link)).max_delay) as i32), (*(in_q)).num_slots);
    current_frame_timeout = ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))).additional_timeout;
    current_req_id = ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))).req_id;
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_validate_crm_wd_timer\0".as_ptr()) as *const u8), (1095 as i32), ((b"rd_idx: %d idx: %d curr_req_id: %lld current_frame_timeout: %d ms\0".as_ptr()) as *const u8), (*(in_q)).rd_idx, idx, current_req_id, current_frame_timeout);
 };
}
 };
    if ((((current_req_id) == (((((1 as i32)).wrapping_neg()) as i64)))) && (((next_req_id) == (((((1 as i32)).wrapping_neg()) as i64))))) {
        if ((*(link)).exp_time_for_resume) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_validate_crm_wd_timer\0".as_ptr()) as *const u8), (1103 as i32), ((b"Modifying wd timer expiry to %d ms on link: 0x%x\0".as_ptr()) as *const u8), (((*(link)).exp_time_for_resume).wrapping_add((((1000 as i32)) as u32))), (*(link)).link_hdl);
 };
}
 };
            spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
            if !((*(link)).watchdog).is_null() {
                crm_timer_modify((*(link)).watchdog, (((((*(link)).exp_time_for_resume).wrapping_add((((1000 as i32)) as u32)))) as i32));
            }
            (*(link)).exp_time_for_resume = (0 as u32);
            spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
        } else {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_validate_crm_wd_timer\0".as_ptr()) as *const u8), (1114 as i32), ((b"Skip modifying wd timer, continue with same timeout\0".as_ptr()) as *const u8));
 };
}
 };
        }
        return;
    }
    max_frame_timeout = (if ((current_frame_timeout) > (next_frame_timeout)) { current_frame_timeout } else { next_frame_timeout });
    spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
    if !((*(link)).watchdog).is_null() {
        if ((((max_frame_timeout).wrapping_add((1000 as i32)))) > ((*((*(link)).watchdog)).expires)) {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_validate_crm_wd_timer\0".as_ptr()) as *const u8), (1130 as i32), ((b"Modifying wd timer expiry from %d ms to %d ms\0".as_ptr()) as *const u8), (*((*(link)).watchdog)).expires, ((next_frame_timeout).wrapping_add((1000 as i32))));
 };
}
 };
            crm_timer_modify((*(link)).watchdog, ((max_frame_timeout).wrapping_add((1000 as i32))));
        } else {
            if (max_frame_timeout) != 0 {
                max_frame_timeout = (((1000 as i32)).wrapping_add(((max_frame_timeout).wrapping_add({ let __a: i32 = ((max_frame_timeout).wrapping_mul(((max_frame_timeout).wrapping_add((25 as i32))))); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))));
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_validate_crm_wd_timer\0".as_ptr()) as *const u8), (1140 as i32), ((b"Reset wd timer to frame from %d ms to %d ms\0".as_ptr()) as *const u8), (*((*(link)).watchdog)).expires, max_frame_timeout);
 };
}
 };
                crm_timer_modify((*(link)).watchdog, max_frame_timeout);
            } else {
                if (((!((max_frame_timeout) != 0))) && ((((*((*(link)).watchdog)).expires) > ((1000 as i32))))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_validate_crm_wd_timer\0".as_ptr()) as *const u8), (1148 as i32), ((b"Reset wd timer to default from %d ms to %d ms\0".as_ptr()) as *const u8), (*((*(link)).watchdog)).expires, (1000 as i32));
 };
}
 };
                    crm_timer_modify((*(link)).watchdog, (1000 as i32));
                }
            }
        }
    } else {
        { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"__cam_req_mgr_validate_crm_wd_timer\0".as_ptr()) as *const u8), (1153 as i32), ((b"Watchdog timer exited already\0".as_ptr()) as *const u8));
 };
    }
    spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
}

// source line 1167
unsafe extern "C" fn __cam_req_mgr_check_for_lower_pd_devices(mut link: *mut cam_req_mgr_core_link) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut dev: *mut cam_req_mgr_connected_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_1; }
            dev = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
            if ((((*(dev)).dev_info).p_delay) < ((*(link)).max_delay)) {
                return (0 as i32);
            }
        }
    }
    return ((11 as i32)).wrapping_neg();
}

// source line 1194
unsafe extern "C" fn __cam_req_mgr_move_to_next_req_slot(mut link: *mut cam_req_mgr_core_link) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut in_q: *mut cam_req_mgr_req_queue = ((*(link)).req).in_q;
    let mut idx: i32 = (*(in_q)).rd_idx;
    let mut slot: *mut cam_req_mgr_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_slot);
    __cam_req_mgr_inc_idx((((&raw mut (idx))) as *mut i32), (1 as i32), (*(in_q)).num_slots);
    slot = (((((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))) as *mut cam_req_mgr_slot);
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_move_to_next_req_slot\0".as_ptr()) as *const u8), (1205 as i32), ((b"idx: %d: slot->status %d\0".as_ptr()) as *const u8), idx, (*(slot)).status);
 };
}
 };
    if (((*(slot)).status) == ((((4 as i32)) as u32))) {
        { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"__cam_req_mgr_move_to_next_req_slot\0".as_ptr()) as *const u8), (1215 as i32), ((b"slot [idx: %d req: %lld last_applied_idx: %d] was not reset, reset it now\0".as_ptr()) as *const u8), idx, ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))).req_id, (*(in_q)).last_applied_idx);
 };
        if (((*(in_q)).last_applied_idx) == (idx)) {
            { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"__cam_req_mgr_move_to_next_req_slot\0".as_ptr()) as *const u8), (1219 as i32), ((b"last_applied_idx: %d\0".as_ptr()) as *const u8), (*(in_q)).last_applied_idx);
 };
            (*(in_q)).last_applied_idx = ((1 as i32)).wrapping_neg();
        }
        __cam_req_mgr_reset_req_slot(link, idx);
    }
    if (((*(slot)).status) == ((0 as u32))) {
        rc = __cam_req_mgr_check_for_lower_pd_devices(link);
        if (rc) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_move_to_next_req_slot\0".as_ptr()) as *const u8), (1230 as i32), ((b"No lower pd devices on link 0x%x\0".as_ptr()) as *const u8), (*(link)).link_hdl);
 };
}
 };
            return rc;
        }
        if (({ let __lp = ((&raw mut (*(link)).cont_empty_slots)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) >= ((*(link)).max_delay)) {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_move_to_next_req_slot\0".as_ptr()) as *const u8), (1236 as i32), ((b"There are %d continuous empty slots on link 0x%x\0".as_ptr()) as *const u8), (*(link)).cont_empty_slots, (*(link)).link_hdl);
 };
}
 };
            return ((11 as i32)).wrapping_neg();
        }
        __cam_req_mgr_in_q_skip_idx(in_q, idx);
        (*(slot)).status = (((1 as i32)) as u32);
        if (((*(in_q)).wr_idx) != (idx)) {
            { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"__cam_req_mgr_move_to_next_req_slot\0".as_ptr()) as *const u8), (1244 as i32), ((b"CHECK here wr %d, rd %d\0".as_ptr()) as *const u8), (*(in_q)).wr_idx, idx);
 };
        } else {
            __cam_req_mgr_inc_idx((((&raw mut (*(in_q)).wr_idx)) as *mut i32), (1 as i32), (*(in_q)).num_slots);
        }
    } else {
        (*(link)).cont_empty_slots = (0 as u32);
    }
    __cam_req_mgr_inc_idx((((&raw mut (*(in_q)).rd_idx)) as *mut i32), (1 as i32), (*(in_q)).num_slots);
    return rc;
}

// source line 1266
unsafe extern "C" fn __cam_req_mgr_send_req(mut link: *mut cam_req_mgr_core_link, mut in_q: *mut cam_req_mgr_req_queue, mut trigger: u32, mut failed_dev: *mut *mut cam_req_mgr_connected_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut pd: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut found: bool = ((0 as i32)) != 0;
    let mut req_applied_to_min_pd: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    let mut dev: *mut cam_req_mgr_connected_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device);
    let mut apply_req: cam_req_mgr_apply_request = core::mem::zeroed::<cam_req_mgr_apply_request>();
    let mut evt_data: cam_req_mgr_link_evt_data = core::mem::zeroed::<cam_req_mgr_link_evt_data>();
    let mut slot: *mut cam_req_mgr_tbl_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_tbl_slot);
    let mut req_slot: *mut cam_req_mgr_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_slot);
    let mut apply_data: *mut cam_req_mgr_apply = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_apply);
    let mut prev_apply_data: *mut cam_req_mgr_apply = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_apply);
    let mut state: cam_req_mgr_state_monitor = core::mem::zeroed::<cam_req_mgr_state_monitor>();
    let mut frame_duration_changing: bool = ((0 as i32)) != 0;
    (apply_req).link_hdl = (*(link)).link_hdl;
    (apply_req).report_if_bubble = (0 as i32);
    (apply_req).re_apply = ((0 as i32)) != 0;
    if (((*(link)).retry_cnt) > ((0 as u32))) {
        if (*(g_crm_core_dev)).recovery_on_apply_fail {
            (apply_req).re_apply = ((1 as i32)) != 0;
        }
    }
    spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
    if (((*(link)).state) == ((((3 as i32)) as u32))) {
        (apply_req).recovery = ((1 as i32)) != 0;
    } else {
        (apply_req).recovery = ((0 as i32)) != 0;
    }
    spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
    if (((((*(link)).max_delay) < ((0 as u32)))) || ((((*(link)).max_delay) >= ((((3 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_send_req\0".as_ptr()) as *const u8), (1300 as i32), ((b"link->max_delay is out of bounds: %d\0".as_ptr()) as *const u8), (*(link)).max_delay);
 };
        return ((22 as i32)).wrapping_neg();
    }
    req_slot = (((((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset(((*(in_q)).rd_idx) as isize))) as *mut cam_req_mgr_slot);
    apply_data = (((&raw mut ((*(link)).req).apply_data)) as *mut cam_req_mgr_apply);
    prev_apply_data = (((&raw mut ((*(link)).req).prev_apply_data)) as *mut cam_req_mgr_apply);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_1; }
            dev = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
            pd = (*((*(dev)).pd_tbl)).pd;
            if ((((((((*(dev)).dev_info).dev_id) == ((((1 as i32)) as u32)))) && (((!((*(dev)).ops).is_null()) && (((*((*(dev)).ops)).process_evt).is_some()))))) && ((((((*(apply_data).wrapping_offset((pd) as isize))).skip_idx) != 0) || (((((*(apply_data).wrapping_offset((pd) as isize))).req_id) < ((0 as i64))))))) {
                (evt_data).req_id = ((((*(prev_apply_data).wrapping_offset((pd) as isize))).req_id) as u64);
                (evt_data).dev_hdl = (*(dev)).dev_hdl;
                (evt_data).link_hdl = (*(link)).link_hdl;
                (evt_data).evt_type = (((9 as i32)) as u32);
                spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                ((evt_data).u).is_recovery = (((*(link)).state) == ((((3 as i32)) as u32)));
                spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                rc = (((*((*(dev)).ops)).process_evt).unwrap_unchecked())((((&raw mut (evt_data))) as *mut cam_req_mgr_link_evt_data));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_send_req\0".as_ptr()) as *const u8), (1325 as i32), ((b"Failed to send FRAME_SKIP_AVALIABLE on link 0x%x dev 0x%x\0".as_ptr()) as *const u8), (*(link)).link_hdl, (*(dev)).dev_hdl);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                frame_duration_changing = ((evt_data).u).frame_duration_changing;
                break '__kf_loop_1;
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_2; }
            dev = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
            pd = ((((*(dev)).dev_info).p_delay) as i32);
            if ((pd) >= ((3 as i32))) {
                { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"__cam_req_mgr_send_req\0".as_ptr()) as *const u8), (1342 as i32), ((b"pd %d greater than max\0".as_ptr()) as *const u8), pd);
 };
                continue '__kf_loop_2;
            }
            found = ((0 as i32)) != 0;
            idx = ((*(apply_data).wrapping_offset((pd) as isize))).idx;
            slot = (((((((&raw mut (*((*(dev)).pd_tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((idx) as isize))) as *mut cam_req_mgr_tbl_slot);
            if (((!((((*(slot)).ops).num_dev) != 0))) || (((((*(slot)).ops).num_dev) > ((((4 as i32)) as u32))))) {
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_send_req\0".as_ptr()) as *const u8), (1353 as i32), ((b"No special ops detected for slot %d dev %s num_dev %d\0".as_ptr()) as *const u8), idx, (((&raw mut ((*(dev)).dev_info).name)) as *mut u8), ((*(slot)).ops).num_dev);
 };
}
 };
                continue '__kf_loop_2;
            }
            {
                j = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (((*(slot)).ops).num_dev))) { break '__kf_loop_3; }
                    if (((*(dev)).dev_hdl) == ((*((((&raw mut ((*(slot)).ops).dev_hdl)) as *mut i32)).wrapping_offset((j) as isize)))) {
                        found = ((1 as i32)) != 0;
                        break '__kf_loop_3;
                    }
                }
            }
            if (!(found)) {
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_send_req\0".as_ptr()) as *const u8), (1366 as i32), ((b"Dev_hdl : %d Not matched\0".as_ptr()) as *const u8), (*(dev)).dev_hdl);
 };
}
 };
                continue '__kf_loop_2;
            }
            if ((((((*(slot)).req_apply_map) as u64)) & ((((1 as u64)) << (((*(dev)).dev_bit) as u32))))) != 0 {
                continue '__kf_loop_2;
            }
            if (((((*(apply_data).wrapping_offset((pd) as isize))).skip_idx) != 0) || (((((*(apply_data).wrapping_offset((pd) as isize))).req_id) < ((0 as i64))))) {
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_send_req\0".as_ptr()) as *const u8), (1379 as i32), ((b"dev %s skip %d req_id %lld\0".as_ptr()) as *const u8), (((&raw mut ((*(dev)).dev_info).name)) as *mut u8), ((*(apply_data).wrapping_offset((pd) as isize))).skip_idx, ((*(apply_data).wrapping_offset((pd) as isize))).req_id);
 };
}
 };
                (apply_req).dev_hdl = (*(dev)).dev_hdl;
                (apply_req).request_id = ((((*((((&raw mut ((*(link)).req).prev_apply_data)) as *mut cam_req_mgr_apply)).wrapping_offset((pd) as isize))).req_id) as u64);
                (apply_req).trigger_point = trigger;
                (apply_req).report_if_bubble = (0 as i32);
                (apply_req).last_applied_max_pd_req = ((*((((&raw mut ((*(link)).req).prev_apply_data)) as *mut cam_req_mgr_apply)).wrapping_offset(((*(link)).max_delay) as isize))).req_id;
                if ((!((*(dev)).ops).is_null()) && (((*((*(dev)).ops)).notify_frame_skip).is_some())) {
                    (((*((*(dev)).ops)).notify_frame_skip).unwrap_unchecked())((((&raw mut (apply_req))) as *mut cam_req_mgr_apply_request));
                }
                continue '__kf_loop_2;
            }
            if ((((trigger) == ((((1 as i32)) as u32)))) && ((((((*(slot)).ops).apply_at_eof) as i32)) != 0)) {
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_send_req\0".as_ptr()) as *const u8), (1395 as i32), ((b"EOF event cannot be applied at SOF\0".as_ptr()) as *const u8));
 };
}
 };
                break '__kf_loop_2;
            }
            if ((((trigger) == ((((2 as i32)) as u32)))) && ((!(((*(slot)).ops).apply_at_eof)))) {
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_send_req\0".as_ptr()) as *const u8), (1402 as i32), ((b"NO EOF DATA FOR REQ: %llu\0".as_ptr()) as *const u8), ((*(apply_data).wrapping_offset((pd) as isize))).req_id);
 };
}
 };
                break '__kf_loop_2;
            }
            (apply_req).dev_hdl = (*(dev)).dev_hdl;
            (apply_req).request_id = ((((*(apply_data).wrapping_offset((pd) as isize))).req_id) as u64);
            (apply_req).trigger_point = trigger;
            if ((!((*(dev)).ops).is_null()) && (((*((*(dev)).ops)).apply_req).is_some())) {
                rc = (((*((*(dev)).ops)).apply_req).unwrap_unchecked())((((&raw mut (apply_req))) as *mut cam_req_mgr_apply_request));
                if (rc) != 0 {
                    (*(failed_dev)) = dev;
                    __cam_req_mgr_notify_frame_skip(link, trigger);
                    return rc;
                } else {
                    { let __lp = ((&raw mut (*(slot)).req_apply_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((*(dev)).dev_bit) as u32))) as u32))); *__lp = __nv; __nv };
                }
            } else {
                { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_req_mgr_send_req\0".as_ptr()) as *const u8), (1423 as i32), ((b"link_hdl: %x pd: %d req_id %lld ops %p apply_req %p\0".as_ptr()) as *const u8), (*(link)).link_hdl, pd, (apply_req).request_id, (*(dev)).ops, (if !((*(dev)).ops).is_null() { (*((*(dev)).ops)).apply_req } else { (Option::<unsafe extern "C" fn(*mut cam_req_mgr_apply_request) -> i32>::None) }));
 };
}
 };
                break '__kf_loop_2;
            }
            (state).req_state = (((3 as i32)) as u32);
            (state).req_id = (((apply_req).request_id) as i64);
            (state).dev_hdl = (apply_req).dev_hdl;
            (state).frame_id = ((((1 as i32)).wrapping_neg()) as i64);
            __cam_req_mgr_update_state_monitor_array(link, (((&raw mut (state))) as *mut cam_req_mgr_state_monitor));
            { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_req_mgr_send_req\0".as_ptr()) as *const u8), (1436 as i32), ((b"SEND: link_hdl %x dev %s pd %d req_id %lld\0".as_ptr()) as *const u8), (*(link)).link_hdl, (((&raw mut ((*(dev)).dev_info).name)) as *mut u8), pd, (apply_req).request_id);
 };
}
 };
            if ((((trigger) == ((((2 as i32)) as u32)))) && ((((((*(slot)).ops).apply_at_eof) as i32)) != 0)) {
                ((*(slot)).ops).apply_at_eof = ((0 as i32)) != 0;
                if ((atomic_read((((((&raw mut (*(link)).eof_event_cnt)) as *mut atomic_t)) as *const atomic_t))) > ((0 as i32))) {
                    atomic_dec((((&raw mut (*(link)).eof_event_cnt)) as *mut atomic_t));
                }
                return (0 as i32);
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_4; }
            dev = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
            if !(dev).is_null() {
                pd = ((((*(dev)).dev_info).p_delay) as i32);
                if ((pd) >= ((3 as i32))) {
                    { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"__cam_req_mgr_send_req\0".as_ptr()) as *const u8), (1454 as i32), ((b"pd %d greater than max\0".as_ptr()) as *const u8), pd);
 };
                    continue '__kf_loop_4;
                }
                if (!((((((*(dev)).dev_info).trigger) & (trigger))) != 0)) {
                    continue '__kf_loop_4;
                }
                if (((((*(apply_data).wrapping_offset((pd) as isize))).skip_idx) != 0) || (((((*(apply_data).wrapping_offset((pd) as isize))).req_id) < ((0 as i64))))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_send_req\0".as_ptr()) as *const u8), (1469 as i32), ((b"dev %s skip %d req_id %lld prev_apply_req:%lld frame_duration_changing:%d\0".as_ptr()) as *const u8), (((&raw mut ((*(dev)).dev_info).name)) as *mut u8), ((*(apply_data).wrapping_offset((pd) as isize))).skip_idx, ((*(apply_data).wrapping_offset((pd) as isize))).req_id, ((*((((&raw mut ((*(link)).req).prev_apply_data)) as *mut cam_req_mgr_apply)).wrapping_offset((pd) as isize))).req_id, ((frame_duration_changing) as i32));
 };
}
 };
                    (apply_req).dev_hdl = (*(dev)).dev_hdl;
                    (apply_req).request_id = ((((*((((&raw mut ((*(link)).req).prev_apply_data)) as *mut cam_req_mgr_apply)).wrapping_offset((pd) as isize))).req_id) as u64);
                    (apply_req).trigger_point = trigger;
                    (apply_req).report_if_bubble = (0 as i32);
                    (apply_req).last_applied_max_pd_req = ((*((((&raw mut ((*(link)).req).prev_apply_data)) as *mut cam_req_mgr_apply)).wrapping_offset(((*(link)).max_delay) as isize))).req_id;
                    (apply_req).no_further_requests = ((if (((*(req_slot)).req_id) == (((((1 as i32)).wrapping_neg()) as i64))) { (1 as i32) } else { (0 as i32) })) != 0;
                    (apply_req).frame_duration_changing = frame_duration_changing;
                    if ((!((*(dev)).ops).is_null()) && (((*((*(dev)).ops)).notify_frame_skip).is_some())) {
                        (((*((*(dev)).ops)).notify_frame_skip).unwrap_unchecked())((((&raw mut (apply_req))) as *mut cam_req_mgr_apply_request));
                    }
                    continue '__kf_loop_4;
                }
                found = ((0 as i32)) != 0;
                (apply_req).dev_hdl = (*(dev)).dev_hdl;
                (apply_req).request_id = ((((*(apply_data).wrapping_offset((pd) as isize))).req_id) as u64);
                idx = ((*(apply_data).wrapping_offset((pd) as isize))).idx;
                slot = (((((((&raw mut (*((*(dev)).pd_tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((idx) as isize))) as *mut cam_req_mgr_tbl_slot);
                (apply_req).report_if_bubble = ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))).recover;
                if (((*(link)).retry_cnt) > ((0 as u32))) {
                    if (((!(((apply_req).report_if_bubble) != 0))) && (((((*(link)).dual_trigger) as i32)) != 0)) {
                        (apply_req).re_apply = ((1 as i32)) != 0;
                    }
                }
                if ((((((*(slot)).req_apply_map) as u64)) & ((((1 as u64)) << (((*(dev)).dev_bit) as u32))))) != 0 {
                    continue '__kf_loop_4;
                }
                {
                    j = (0 as i32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < (((*(slot)).ops).num_dev))) { break '__kf_loop_5; }
                        if (((*(dev)).dev_hdl) == ((*((((&raw mut ((*(slot)).ops).dev_hdl)) as *mut i32)).wrapping_offset((j) as isize)))) {
                            found = ((1 as i32)) != 0;
                            break '__kf_loop_5;
                        }
                    }
                }
                if ((((((trigger) == ((((1 as i32)) as u32)))) && ((((found) as i32)) != 0))) && ((((((*(slot)).ops).apply_at_eof) as i32)) != 0)) {
                    continue '__kf_loop_4;
                }
                if ((((((trigger) == ((((2 as i32)) as u32)))) && ((((found) as i32)) != 0))) && ((!(((*(slot)).ops).apply_at_eof)))) {
                    continue '__kf_loop_4;
                }
                (apply_req).trigger_point = trigger;
                (apply_req).last_applied_done_timestamp = (0 as u64);
                (apply_req).frame_duration_changing = frame_duration_changing;
                if ((((((*(dev)).dev_info).dev_id) == ((((4 as i32)) as u32)))) && (((((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))).mismatched_frame_mode) == ((0 as i32))))) {
                    (apply_req).last_applied_done_timestamp = (*(link)).last_applied_done_timestamp;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_req_mgr_send_req\0".as_ptr()) as *const u8), (1541 as i32), ((b"SEND: link_hdl %x dev %s pd %d req_id %lld frame_duration_changing %d\0".as_ptr()) as *const u8), (*(link)).link_hdl, (((&raw mut ((*(dev)).dev_info).name)) as *mut u8), pd, (apply_req).request_id, ((frame_duration_changing) as i32));
 };
}
 };
                if ((!((*(dev)).ops).is_null()) && (((*((*(dev)).ops)).apply_req).is_some())) {
                    rc = (((*((*(dev)).ops)).apply_req).unwrap_unchecked())((((&raw mut (apply_req))) as *mut cam_req_mgr_apply_request));
                    if ((rc) < ((0 as i32))) {
                        (*(failed_dev)) = dev;
                        break '__kf_loop_4;
                    } else {
                        { let __lp = ((&raw mut (*(slot)).req_apply_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((*(dev)).dev_bit) as u32))) as u32))); *__lp = __nv; __nv };
                    }
                }
                if ((((*(dev)).dev_info).dev_id) == ((((1 as i32)) as u32))) {
                    (*(link)).last_applied_done_timestamp = (apply_req).last_applied_done_timestamp;
                    { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_req_mgr_send_req\0".as_ptr()) as *const u8), (1555 as i32), ((b"Apply req:%lld done with last_applied_done_timestamp:0x%llx\0".as_ptr()) as *const u8), (apply_req).request_id, (*(link)).last_applied_done_timestamp);
 };
}
 };
                }
                (state).req_state = (((3 as i32)) as u32);
                (state).req_id = (((apply_req).request_id) as i64);
                (state).dev_hdl = (apply_req).dev_hdl;
                (state).frame_id = ((((1 as i32)).wrapping_neg()) as i64);
                __cam_req_mgr_update_state_monitor_array(link, (((&raw mut (state))) as *mut cam_req_mgr_state_monitor));
                if ((((pd) as u32)) == ((*(link)).min_delay)) {
                    req_applied_to_min_pd = (((apply_req).request_id) as i64);
                }
                trace_cam_req_mgr_apply_request(link, (((&raw mut (apply_req))) as *mut cam_req_mgr_apply_request), dev);
            }
        }
    }
    if ((rc) < ((0 as i32))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_req_mgr_send_req\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (4 as i32), (2 as i32), ((b"__cam_req_mgr_send_req\0".as_ptr()) as *const u8), (1573 as i32), ((b"APPLY FAILED pd %d req_id %lld\0".as_ptr()) as *const u8), ((*(dev)).dev_info).p_delay, (apply_req).request_id);
 };
 };
        {
            let mut __kf_first_6: bool = true;
            '__kf_loop_6: loop {
                if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                if !(((i) >= ((0 as i32)))) { break '__kf_loop_6; }
                dev = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
                (evt_data).evt_type = (0 as u32);
                (evt_data).dev_hdl = (*(dev)).dev_hdl;
                (evt_data).link_hdl = (*(link)).link_hdl;
                (evt_data).req_id = (apply_req).request_id;
                ((evt_data).u).error = (((1 as i32)) as u32);
                if ((!((*(dev)).ops).is_null()) && (((*((*(dev)).ops)).process_evt).is_some())) {
                    (((*((*(dev)).ops)).process_evt).unwrap_unchecked())((((&raw mut (evt_data))) as *mut cam_req_mgr_link_evt_data));
                }
            }
        }
        __cam_req_mgr_notify_frame_skip(link, trigger);
    } else {
        memcpy((((((&raw mut ((*(link)).req).prev_apply_data)) as *mut cam_req_mgr_apply)) as *mut core::ffi::c_void), (((((&raw mut ((*(link)).req).apply_data)) as *mut cam_req_mgr_apply)) as *const core::ffi::c_void), (72 as u64));
        if ((req_applied_to_min_pd) > ((0 as i64))) {
            { let __lp = ((&raw mut (*(link)).open_req_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_req_mgr_send_req\0".as_ptr()) as *const u8), (1594 as i32), ((b"Open_reqs: %u after successfully applying req:%d\0".as_ptr()) as *const u8), (*(link)).open_req_cnt, req_applied_to_min_pd);
 };
}
 };
        }
    }
    return rc;
}

// source line 1614
unsafe extern "C" fn __cam_req_mgr_check_link_is_ready(mut link: *mut cam_req_mgr_core_link, mut idx: i32, mut validate_only: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut traverse_data: cam_req_mgr_traverse = core::mem::zeroed::<cam_req_mgr_traverse>();
    let mut in_q: *mut cam_req_mgr_req_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_queue);
    let mut apply_data: *mut cam_req_mgr_apply = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_apply);
    let mut link_slot: *mut cam_req_mgr_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_slot);
    in_q = ((*(link)).req).in_q;
    apply_data = (((&raw mut ((*(link)).req).apply_data)) as *mut cam_req_mgr_apply);
    if ((((validate_only) as i32)) == ((0 as i32))) {
        memset(((apply_data) as *mut core::ffi::c_void), (0 as i32), (72 as u64));
    }
    (traverse_data).apply_data = apply_data;
    (traverse_data).idx = idx;
    (traverse_data).tbl = ((*(link)).req).l_tbl;
    (traverse_data).in_q = in_q;
    (traverse_data).result = (0 as u32);
    ((traverse_data).result_data).masked_value = (0 as u32);
    ((traverse_data).result_data).pd = (0 as u32);
    ((traverse_data).result_data).req_id = (0 as i64);
    (traverse_data).validate_only = validate_only;
    (traverse_data).open_req_cnt = (*(link)).open_req_cnt;
    if (*(link)).initial_skip {
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_link_is_ready\0".as_ptr()) as *const u8), (1652 as i32), ((b"Set initial_skip to false for link %x\0".as_ptr()) as *const u8), (*(link)).link_hdl);
 };
}
 };
        (*(link)).initial_skip = ((0 as i32)) != 0;
    }
    link_slot = (((((((&raw mut (*(((*(link)).req).in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))) as *mut cam_req_mgr_slot);
    rc = __cam_req_mgr_traverse((((&raw mut (traverse_data))) as *mut cam_req_mgr_traverse));
    if (((!((rc) != 0))) && ((((traverse_data).result) == ((((*(link)).pd_mask) as u32))))) {
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_link_is_ready\0".as_ptr()) as *const u8), (1669 as i32), ((b"READY: link_hdl= %x idx= %d, req_id= %lld :%lld :%lld\0".as_ptr()) as *const u8), (*(link)).link_hdl, idx, ((*(apply_data).wrapping_offset(((2 as i32)) as isize))).req_id, ((*(apply_data).wrapping_offset(((1 as i32)) as isize))).req_id, ((*(apply_data).wrapping_offset(((0 as i32)) as isize))).req_id);
 };
}
 };
        if core::hint::unlikely(((((((*(g_crm_core_dev)).simulate_skip_frame) as i32)) != 0) && (((((*(link_slot)).skip_set) as i32)) != 0))) {
            rc = ((11 as i32)).wrapping_neg();
            { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"__cam_req_mgr_check_link_is_ready\0".as_ptr()) as *const u8), (1674 as i32), ((b"Simulate Skip on link: 0x%x req_id= %lld :%lld :%lld\0".as_ptr()) as *const u8), (*(link)).link_hdl, ((*(apply_data).wrapping_offset(((2 as i32)) as isize))).req_id, ((*(apply_data).wrapping_offset(((1 as i32)) as isize))).req_id, ((*(apply_data).wrapping_offset(((0 as i32)) as isize))).req_id);
 };
            (*(link_slot)).skip_set = ((0 as i32)) != 0;
        }
    } else {
        rc = ((11 as i32)).wrapping_neg();
        __cam_req_mgr_find_dev_name(link, ((traverse_data).result_data).req_id, ((traverse_data).result_data).pd, ((traverse_data).result_data).masked_value);
    }
    return rc;
}

// source line 1700
unsafe extern "C" fn __cam_req_mgr_check_sync_for_mslave(mut link: *mut cam_req_mgr_core_link, mut sync_link: *mut cam_req_mgr_core_link, mut slot: *mut cam_req_mgr_slot) -> i32 {
    let mut sync_slot: *mut cam_req_mgr_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_slot);
    let mut sync_slot_idx: i32 = (0 as i32);
    let mut prev_idx: i32 = 0 as i32;
    let mut next_idx: i32 = 0 as i32;
    let mut rd_idx: i32 = 0 as i32;
    let mut sync_rd_idx: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut req_id: i64 = (0 as i64);
    let mut sync_req_id: i64 = (0 as i64);
    let mut sync_num_slots: i32 = (0 as i32);
    if (((!(!(sync_link).is_null()))) || ((!(!(link).is_null())))) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_check_sync_for_mslave\0".as_ptr()) as *const u8), (1711 as i32), ((b"Sync link or link is null\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    req_id = (*(slot)).req_id;
    if (!(!(((*(sync_link)).req).in_q).is_null())) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_check_sync_for_mslave\0".as_ptr()) as *const u8), (1719 as i32), ((b"Link hdl %x in_q is NULL\0".as_ptr()) as *const u8), (*(sync_link)).link_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    sync_num_slots = (*(((*(sync_link)).req).in_q)).num_slots;
    sync_rd_idx = (*(((*(sync_link)).req).in_q)).rd_idx;
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_for_mslave\0".as_ptr()) as *const u8), (1730 as i32), ((b"link_hdl %x req %lld frame_skip_flag %d open_req_cnt:%u initial_sync_req [%lld,%lld] is_master:%d\0".as_ptr()) as *const u8), (*(link)).link_hdl, req_id, (((*(link)).sync_link_sof_skip) as i32), (*(link)).open_req_cnt, (*(link)).initial_sync_req, (*(sync_link)).initial_sync_req, (((*(link)).is_master) as i32));
 };
}
 };
    if (*(sync_link)).sync_link_sof_skip {
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_for_mslave\0".as_ptr()) as *const u8), (1735 as i32), ((b"No req applied on corresponding SOF on sync link: %x\0".as_ptr()) as *const u8), (*(sync_link)).link_hdl);
 };
}
 };
        (*(sync_link)).sync_link_sof_skip = ((0 as i32)) != 0;
        return ((11 as i32)).wrapping_neg();
    }
    if ((((((((*(link)).in_msync_mode) as i32)) != 0) && (((((*(sync_link)).in_msync_mode) as i32)) != 0))) && (((((req_id).wrapping_sub(((*((((&raw mut (*(((*(sync_link)).req).in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((sync_rd_idx) as isize))).req_id))) > ((((((*(link)).max_delay).wrapping_sub((*(sync_link)).max_delay))) as i64))))) {
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_for_mslave\0".as_ptr()) as *const u8), (1749 as i32), ((b"Req: %lld on link:%x need to hold for link: %x req:%d\0".as_ptr()) as *const u8), req_id, (*(link)).link_hdl, (*(sync_link)).link_hdl, ((*((((&raw mut (*(((*(sync_link)).req).in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((sync_rd_idx) as isize))).req_id);
 };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (*(link)).is_master {
        if (*(sync_link)).initial_skip {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_for_mslave\0".as_ptr()) as *const u8), (1756 as i32), ((b"Link 0x%x [slave] not streamed on\0".as_ptr()) as *const u8), (*(sync_link)).link_hdl);
 };
}
 };
            return ((11 as i32)).wrapping_neg();
        }
        rc = __cam_req_mgr_check_link_is_ready(link, (*(slot)).idx, ((1 as i32)) != 0);
        if (rc) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_for_mslave\0".as_ptr()) as *const u8), (1764 as i32), ((b"Req: %lld [master] not ready on link: %x, rc=%d\0".as_ptr()) as *const u8), req_id, (*(link)).link_hdl, rc);
 };
}
 };
            (*(link)).sync_link_sof_skip = ((1 as i32)) != 0;
            return rc;
        }
        prev_idx = (*(slot)).idx;
        __cam_req_mgr_dec_idx((((&raw mut (prev_idx))) as *mut i32), (((((*(link)).max_delay).wrapping_sub((*(sync_link)).max_delay))) as i32), (*(((*(link)).req).in_q)).num_slots);
        rd_idx = (*(((*(sync_link)).req).in_q)).rd_idx;
        sync_req_id = ((*((((&raw mut (*(((*(link)).req).in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((prev_idx) as isize))).req_id;
        if (((((*(sync_link)).initial_sync_req) != (((((1 as i32)).wrapping_neg()) as i64)))) && ((((*(sync_link)).initial_sync_req) <= (sync_req_id)))) {
            sync_slot_idx = __cam_req_mgr_find_slot_for_req(((*(sync_link)).req).in_q, sync_req_id);
            if ((sync_slot_idx) == (((1 as i32)).wrapping_neg())) {
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_for_mslave\0".as_ptr()) as *const u8), (1783 as i32), ((b"Prev Req: %lld [master] not found on link: %x [slave]\0".as_ptr()) as *const u8), sync_req_id, (*(sync_link)).link_hdl);
 };
}
 };
                (*(link)).sync_link_sof_skip = ((1 as i32)) != 0;
                return ((22 as i32)).wrapping_neg();
            }
            if ((((((((*((((&raw mut (*(((*(sync_link)).req).in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((sync_slot_idx) as isize))).status) != ((((4 as i32)) as u32)))) && ((({ let __a: i32 = ((((sync_slot_idx).wrapping_sub(rd_idx))).wrapping_add(sync_num_slots)); let __b: i32 = sync_num_slots; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) >= ((1 as i32)))))) && (((((*((((&raw mut (*(((*(sync_link)).req).in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((rd_idx) as isize))).status) != ((((4 as i32)) as u32))))) {
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_for_mslave\0".as_ptr()) as *const u8), (1797 as i32), ((b"Prev Req: %lld [master] not next on link: %x [slave]\0".as_ptr()) as *const u8), sync_req_id, (*(sync_link)).link_hdl);
 };
}
 };
                return ((22 as i32)).wrapping_neg();
            }
            rc = __cam_req_mgr_check_link_is_ready(sync_link, sync_slot_idx, ((1 as i32)) != 0);
            if (((rc) != 0) && (((((*((((&raw mut (*(((*(sync_link)).req).in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((sync_slot_idx) as isize))).status) != ((((4 as i32)) as u32))))) {
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_for_mslave\0".as_ptr()) as *const u8), (1808 as i32), ((b"Req: %lld not ready on [slave] link: %x, rc=%d\0".as_ptr()) as *const u8), sync_req_id, (*(sync_link)).link_hdl, rc);
 };
}
 };
                (*(link)).sync_link_sof_skip = ((1 as i32)) != 0;
                return rc;
            }
        }
    } else {
        if (*(link)).initial_skip {
            (*(link)).initial_skip = ((0 as i32)) != 0;
        }
        rc = __cam_req_mgr_check_link_is_ready(link, (*(slot)).idx, ((1 as i32)) != 0);
        if (rc) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_for_mslave\0".as_ptr()) as *const u8), (1821 as i32), ((b"Req: %lld [slave] not ready on link: %x, rc=%d\0".as_ptr()) as *const u8), req_id, (*(link)).link_hdl, rc);
 };
}
 };
            (*(link)).sync_link_sof_skip = ((1 as i32)) != 0;
            return rc;
        }
        next_idx = (*(((*(link)).req).in_q)).rd_idx;
        rd_idx = (*(((*(sync_link)).req).in_q)).rd_idx;
        __cam_req_mgr_inc_idx((((&raw mut (next_idx))) as *mut i32), (((((*(sync_link)).max_delay).wrapping_sub((*(link)).max_delay))) as i32), (*(((*(link)).req).in_q)).num_slots);
        sync_req_id = ((*((((&raw mut (*(((*(link)).req).in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((next_idx) as isize))).req_id;
        if (((((*(sync_link)).initial_sync_req) != (((((1 as i32)).wrapping_neg()) as i64)))) && ((((*(sync_link)).initial_sync_req) <= (sync_req_id)))) {
            sync_slot_idx = __cam_req_mgr_find_slot_for_req(((*(sync_link)).req).in_q, sync_req_id);
            if ((sync_slot_idx) == (((1 as i32)).wrapping_neg())) {
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_for_mslave\0".as_ptr()) as *const u8), (1841 as i32), ((b"Next Req: %lld [slave] not found on link: %x [master]\0".as_ptr()) as *const u8), sync_req_id, (*(sync_link)).link_hdl);
 };
}
 };
                (*(link)).sync_link_sof_skip = ((1 as i32)) != 0;
                return ((22 as i32)).wrapping_neg();
            }
            if ((((((((*((((&raw mut (*(((*(sync_link)).req).in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((sync_slot_idx) as isize))).status) != ((((4 as i32)) as u32)))) && ((({ let __a: i32 = ((((sync_slot_idx).wrapping_sub(rd_idx))).wrapping_add(sync_num_slots)); let __b: i32 = sync_num_slots; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) >= ((1 as i32)))))) && (((((*((((&raw mut (*(((*(sync_link)).req).in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((rd_idx) as isize))).status) != ((((4 as i32)) as u32))))) {
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_for_mslave\0".as_ptr()) as *const u8), (1854 as i32), ((b"Next Req: %lld [slave] not next on link: %x [master]\0".as_ptr()) as *const u8), sync_req_id, (*(sync_link)).link_hdl);
 };
}
 };
                return ((22 as i32)).wrapping_neg();
            }
            sync_slot = (((((((&raw mut (*(((*(sync_link)).req).in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((sync_slot_idx) as isize))) as *mut cam_req_mgr_slot);
            rc = __cam_req_mgr_check_link_is_ready(sync_link, sync_slot_idx, ((1 as i32)) != 0);
            if (((rc) != 0) && ((((*(sync_slot)).status) != ((((4 as i32)) as u32))))) {
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_for_mslave\0".as_ptr()) as *const u8), (1865 as i32), ((b"Next Req: %lld [slave] not ready on [master] link: %x, rc=%d\0".as_ptr()) as *const u8), sync_req_id, (*(sync_link)).link_hdl, rc);
 };
}
 };
                (*(link)).sync_link_sof_skip = ((1 as i32)) != 0;
                return rc;
            }
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_for_mslave\0".as_ptr()) as *const u8), (1874 as i32), ((b"Req: %lld ready to apply on link: %x [validation successful]\0".as_ptr()) as *const u8), req_id, (*(link)).link_hdl);
 };
}
 };
    return (0 as i32);
}

// source line 1890
unsafe extern "C" fn __cam_req_mgr_check_sync_req_is_ready(mut link: *mut cam_req_mgr_core_link, mut sync_link: *mut cam_req_mgr_core_link, mut slot: *mut cam_req_mgr_slot, mut trigger: u32) -> i32 {
    let mut sync_rd_slot: *mut cam_req_mgr_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_slot);
    let mut req_id: i64 = (0 as i64);
    let mut sync_req_id: i64 = (0 as i64);
    let mut sync_slot_idx: i32 = (0 as i32);
    let mut sync_rd_idx: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut sync_num_slots: i32 = (0 as i32);
    let mut sync_frame_duration: u64 = (0 as u64);
    let mut sof_timestamp_delta: u64 = (0 as u64);
    let mut master_slave_diff: u64 = (0 as u64);
    let mut ref_timestamp: u64 = 0 as u64;
    let mut sync_ref_timestamp: u64 = 0 as u64;
    let mut ready: bool = ((1 as i32)) != 0;
    let mut sync_ready: bool = ((1 as i32)) != 0;
    let mut slot_idx_diff: i32 = (0 as i32);
    if (((!(!(sync_link).is_null()))) || ((!(!(link).is_null())))) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_check_sync_req_is_ready\0".as_ptr()) as *const u8), (1908 as i32), ((b"Sync link null\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    req_id = (*(slot)).req_id;
    if (!(!(((*(sync_link)).req).in_q).is_null())) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_check_sync_req_is_ready\0".as_ptr()) as *const u8), (1916 as i32), ((b"Link hdl %x in_q is NULL\0".as_ptr()) as *const u8), (*(sync_link)).link_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    sync_num_slots = (*(((*(sync_link)).req).in_q)).num_slots;
    sync_rd_idx = (*(((*(sync_link)).req).in_q)).rd_idx;
    sync_rd_slot = (((((((&raw mut (*(((*(sync_link)).req).in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((sync_rd_idx) as isize))) as *mut cam_req_mgr_slot);
    sync_req_id = (*(sync_rd_slot)).req_id;
    { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_req_is_ready\0".as_ptr()) as *const u8), (1927 as i32), ((b"link_hdl %x sync link_hdl %x req %lld\0".as_ptr()) as *const u8), (*(link)).link_hdl, (*(sync_link)).link_hdl, req_id);
 };
}
 };
    if ((((((*(sync_link)).initial_skip) as i32)) != 0) && (((req_id) > (sync_req_id)))) {
        (*(link)).initial_skip = ((0 as i32)) != 0;
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_req_is_ready\0".as_ptr()) as *const u8), (1934 as i32), ((b"sync link %x not streamed on\0".as_ptr()) as *const u8), (*(sync_link)).link_hdl);
 };
}
 };
        return ((11 as i32)).wrapping_neg();
    }
    if ((*(sync_link)).prev_sof_timestamp) != 0 {
        sync_frame_duration = (((*(sync_link)).sof_timestamp).wrapping_sub((*(sync_link)).prev_sof_timestamp));
    } else {
        sync_frame_duration = (((33333333 as i32)) as u64);
    }
    ref_timestamp = (((*(link)).sof_timestamp).wrapping_add((*(slot)).frame_sync_shift));
    sync_ref_timestamp = (((*(sync_link)).sof_timestamp).wrapping_add((*(sync_rd_slot)).frame_sync_shift));
    sof_timestamp_delta = (if ((ref_timestamp) >= (sync_ref_timestamp)) { ((ref_timestamp).wrapping_sub(sync_ref_timestamp)) } else { ((sync_ref_timestamp).wrapping_sub(ref_timestamp)) });
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_req_is_ready\0".as_ptr()) as *const u8), (1954 as i32), ((b"sync link %x last frame_duration is %d ns sof_timestamp_delta:%llu ns\0".as_ptr()) as *const u8), (*(sync_link)).link_hdl, sync_frame_duration, sof_timestamp_delta);
 };
}
 };
    if (*(link)).initial_skip {
        (*(link)).initial_skip = ((0 as i32)) != 0;
        if ((((((ref_timestamp) > (sync_ref_timestamp))) && (((sync_ref_timestamp) > ((0 as u64)))))) && (((((ref_timestamp).wrapping_sub(sync_ref_timestamp))) < ({ let __a: u64 = sync_frame_duration; let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })))) {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_req_is_ready\0".as_ptr()) as *const u8), (1970 as i32), ((b"This frame sync with previous sync_link %x frame\0".as_ptr()) as *const u8), (*(sync_link)).link_hdl);
 };
}
 };
            return ((11 as i32)).wrapping_neg();
        } else {
            if ((ref_timestamp) <= (sync_ref_timestamp)) {
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_req_is_ready\0".as_ptr()) as *const u8), (1981 as i32), ((b"The previous frame of sync link is skipped\0".as_ptr()) as *const u8));
 };
}
 };
                return ((11 as i32)).wrapping_neg();
            }
        }
    }
    if (*(sync_link)).sync_link_sof_skip {
        { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_req_is_ready\0".as_ptr()) as *const u8), (1989 as i32), ((b"No req applied on corresponding SOF on sync link: %x\0".as_ptr()) as *const u8), (*(sync_link)).link_hdl);
 };
}
 };
        (*(sync_link)).sync_link_sof_skip = ((0 as i32)) != 0;
        return ((11 as i32)).wrapping_neg();
    }
    sync_slot_idx = __cam_req_mgr_find_slot_for_req(((*(sync_link)).req).in_q, req_id);
    if ((sync_slot_idx) == (((1 as i32)).wrapping_neg())) {
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_req_is_ready\0".as_ptr()) as *const u8), (1998 as i32), ((b"Req: %lld not found on link: %x [other link]\0".as_ptr()) as *const u8), req_id, (*(sync_link)).link_hdl);
 };
}
 };
        return ((11 as i32)).wrapping_neg();
    }
    slot_idx_diff = { let __a: i32 = ((((sync_slot_idx).wrapping_sub(sync_rd_idx))).wrapping_add(sync_num_slots)); let __b: i32 = sync_num_slots; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
    if ((((((*((((&raw mut (*(((*(sync_link)).req).in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((sync_slot_idx) as isize))).status) != ((((4 as i32)) as u32)))) && (((((slot_idx_diff) > ((1 as i32)))) || (((((slot_idx_diff) == ((1 as i32)))) && ((((*(sync_rd_slot)).status) != ((((4 as i32)) as u32))))))))) {
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_req_is_ready\0".as_ptr()) as *const u8), (2012 as i32), ((b"Req: %lld [other link] not next req to be applied on link: %x\0".as_ptr()) as *const u8), req_id, (*(sync_link)).link_hdl);
 };
}
 };
        return ((11 as i32)).wrapping_neg();
    }
    rc = __cam_req_mgr_check_link_is_ready(link, (*(slot)).idx, ((1 as i32)) != 0);
    if (rc) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_req_is_ready\0".as_ptr()) as *const u8), (2020 as i32), ((b"Req: %lld [My link] not ready on link: %x, rc=%d\0".as_ptr()) as *const u8), req_id, (*(link)).link_hdl, rc);
 };
}
 };
        ready = ((0 as i32)) != 0;
    }
    if !(((*(sync_link)).req).in_q).is_null() {
        rc = __cam_req_mgr_check_link_is_ready(sync_link, sync_slot_idx, ((1 as i32)) != 0);
        if (((((rc) != 0) && (((((*((((&raw mut (*(((*(sync_link)).req).in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((sync_slot_idx) as isize))).status) != ((((4 as i32)) as u32)))))) && (((((*((((&raw mut (*(((*(sync_link)).req).in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((sync_slot_idx) as isize))).status) != ((((3 as i32)) as u32))))) {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_req_is_ready\0".as_ptr()) as *const u8), (2034 as i32), ((b"Req: %lld not ready on link: %x, rc=%d\0".as_ptr()) as *const u8), req_id, (*(sync_link)).link_hdl, rc);
 };
}
 };
            sync_ready = ((0 as i32)) != 0;
        }
    } else {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_check_sync_req_is_ready\0".as_ptr()) as *const u8), (2039 as i32), ((b"Link hdl %x in_q is NULL\0".as_ptr()) as *const u8), (*(sync_link)).link_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((sync_ready) as i32)) != (((ready) as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_req_is_ready\0".as_ptr()) as *const u8), (2050 as i32), ((b"Req: %lld ready %d sync_ready %d, ignore sync link next SOF\0".as_ptr()) as *const u8), req_id, ((ready) as i32), ((sync_ready) as i32));
 };
}
 };
        if ((sof_timestamp_delta) > ({ let __a: u64 = sync_frame_duration; let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) {
            (*(link)).sync_link_sof_skip = ((1 as i32)) != 0;
        }
        return ((22 as i32)).wrapping_neg();
    } else {
        if (!(ready)) {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_req_is_ready\0".as_ptr()) as *const u8), (2062 as i32), ((b"Req: %lld not ready on link: %x\0".as_ptr()) as *const u8), req_id, (*(link)).link_hdl);
 };
}
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    master_slave_diff = sync_frame_duration;
    { let mut __base: u32 = (((5 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = master_slave_diff; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
master_slave_diff = { let __a: u64 = master_slave_diff; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    if ((((((((((((trigger) == ((((1 as i32)) as u32)))) && (((sync_ref_timestamp) > ((0 as u64)))))) && (((sof_timestamp_delta) < (master_slave_diff))))) && ((((*(sync_rd_slot)).sync_mode) == ((1 as i32)))))) && (((req_id) >= ((*(link)).initial_sync_req))))) && (((((req_id).wrapping_sub((*(link)).initial_sync_req))) >= ((((((((5 as i32)) as u32)).wrapping_add((*(link)).max_delay))) as i64))))) {
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_req_is_ready\0".as_ptr()) as *const u8), (2090 as i32), ((b"link %x req_id %lld, sync_link %x req_id %lld\0".as_ptr()) as *const u8), (*(link)).link_hdl, req_id, (*(sync_link)).link_hdl, sync_req_id);
 };
}
 };
        if ((req_id) > (sync_req_id)) {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_req_is_ready\0".as_ptr()) as *const u8), (2095 as i32), ((b"link %x too quickly, skip this frame\0".as_ptr()) as *const u8), (*(link)).link_hdl);
 };
}
 };
            return ((11 as i32)).wrapping_neg();
        } else {
            if ((req_id) < (sync_req_id)) {
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_req_is_ready\0".as_ptr()) as *const u8), (2100 as i32), ((b"sync link %x too quickly, skip next frame of sync link\0".as_ptr()) as *const u8), (*(sync_link)).link_hdl);
 };
}
 };
                (*(link)).sync_link_sof_skip = ((1 as i32)) != 0;
            } else {
                if ((((((*((((&raw mut (*(((*(sync_link)).req).in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((sync_slot_idx) as isize))).status) != ((((4 as i32)) as u32)))) && ((!((*(sync_link)).is_sending_req)))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_req_is_ready\0".as_ptr()) as *const u8), (2105 as i32), ((b"link %x other not applied\0".as_ptr()) as *const u8), (*(link)).link_hdl);
 };
}
 };
                    return ((11 as i32)).wrapping_neg();
                }
            }
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_req_mgr_check_sync_req_is_ready\0".as_ptr()) as *const u8), (2111 as i32), ((b"Req: %lld ready to apply on link: %x [validation successful]\0".as_ptr()) as *const u8), req_id, (*(link)).link_hdl);
 };
}
 };
    return (0 as i32);
}

// source line 2116
unsafe extern "C" fn __cam_req_mgr_check_multi_sync_link_ready(mut link: *mut cam_req_mgr_core_link, mut sync_link: *mut *mut cam_req_mgr_core_link, mut slot: *mut cam_req_mgr_slot, mut num_sync_links: i32, mut trigger: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
    if (((*(link)).state) == ((((1 as i32)) as u32))) {
        spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_check_multi_sync_link_ready\0".as_ptr()) as *const u8), (2129 as i32), ((b"link hdl %x is in idle state\0".as_ptr()) as *const u8), (*(link)).link_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_sync_links))) { break '__kf_loop_1; }
            if !((*(sync_link).wrapping_offset((i) as isize))).is_null() {
                if (((*(slot)).req_id) <= ((*((*(sync_link).wrapping_offset((i) as isize)))).last_flush_id)) {
                    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_multi_sync_link_ready\0".as_ptr()) as *const u8), (2141 as i32), ((b"link:0x%x req:%lld has been flushed in sync link:0x%x, last_flush_id:%lld\0".as_ptr()) as *const u8), (*(link)).link_hdl, (*(slot)).req_id, (*((*(sync_link).wrapping_offset((i) as isize)))).link_hdl, (*((*(sync_link).wrapping_offset((i) as isize)))).last_flush_id);
 };
}
 };
                    rc = __cam_req_mgr_check_link_is_ready(link, (*(slot)).idx, ((1 as i32)) != 0);
                    if (!((rc) != 0)) {
                        continue '__kf_loop_1;
                    } else {
                        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_multi_sync_link_ready\0".as_ptr()) as *const u8), (2147 as i32), ((b"link %x not ready\0".as_ptr()) as *const u8), (*(link)).link_hdl);
 };
}
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                }
                spin_lock_bh((((&raw mut (*((*(sync_link).wrapping_offset((i) as isize)))).link_state_spin_lock)) as *mut spinlock));
                if (((*((*(sync_link).wrapping_offset((i) as isize)))).state) == ((((1 as i32)) as u32))) {
                    spin_unlock_bh((((&raw mut (*((*(sync_link).wrapping_offset((i) as isize)))).link_state_spin_lock)) as *mut spinlock));
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_check_multi_sync_link_ready\0".as_ptr()) as *const u8), (2156 as i32), ((b"sync link hdl %x is idle\0".as_ptr()) as *const u8), (*((*(sync_link).wrapping_offset((i) as isize)))).link_hdl);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                spin_unlock_bh((((&raw mut (*((*(sync_link).wrapping_offset((i) as isize)))).link_state_spin_lock)) as *mut spinlock));
                if (((*(link)).max_delay) == ((*((*(sync_link).wrapping_offset((i) as isize)))).max_delay)) {
                    rc = __cam_req_mgr_check_sync_req_is_ready(link, (*(sync_link).wrapping_offset((i) as isize)), slot, trigger);
                    if ((rc) < ((0 as i32))) {
                        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_multi_sync_link_ready\0".as_ptr()) as *const u8), (2167 as i32), ((b"link %x not ready\0".as_ptr()) as *const u8), (*(link)).link_hdl);
 };
}
 };
                        return rc;
                    }
                } else {
                    if (((*(link)).max_delay) > ((*((*(sync_link).wrapping_offset((i) as isize)))).max_delay)) {
                        (*(link)).is_master = ((1 as i32)) != 0;
                        (*((*(sync_link).wrapping_offset((i) as isize)))).is_master = ((0 as i32)) != 0;
                        rc = __cam_req_mgr_check_sync_for_mslave(link, (*(sync_link).wrapping_offset((i) as isize)), slot);
                        if ((rc) < ((0 as i32))) {
                            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_multi_sync_link_ready\0".as_ptr()) as *const u8), (2178 as i32), ((b"link%x not ready\0".as_ptr()) as *const u8), (*(link)).link_hdl);
 };
}
 };
                            return rc;
                        }
                    } else {
                        (*(link)).is_master = ((0 as i32)) != 0;
                        (*((*(sync_link).wrapping_offset((i) as isize)))).is_master = ((1 as i32)) != 0;
                        rc = __cam_req_mgr_check_sync_for_mslave(link, (*(sync_link).wrapping_offset((i) as isize)), slot);
                        if ((rc) < ((0 as i32))) {
                            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_multi_sync_link_ready\0".as_ptr()) as *const u8), (2188 as i32), ((b"link %x not ready\0".as_ptr()) as *const u8), (*(link)).link_hdl);
 };
}
 };
                            return rc;
                        }
                    }
                }
            } else {
                { cam_print_log((3 as i32), (24 as i32), (1 as i32), ((b"__cam_req_mgr_check_multi_sync_link_ready\0".as_ptr()) as *const u8), (2193 as i32), ((b"Sync link is null\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    rc = __cam_req_mgr_inject_delay(((*(link)).req).l_tbl, (*(slot)).idx, trigger);
    if ((rc) < ((0 as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_multi_sync_link_ready\0".as_ptr()) as *const u8), (2204 as i32), ((b"Req: %lld needs to inject delay at %s\0".as_ptr()) as *const u8), (*(slot)).req_id, (if ((trigger) == ((((1 as i32)) as u32))) { ((b"SOF\0".as_ptr()) as *mut u8) } else { ((b"EOF\0".as_ptr()) as *mut u8) }));
 };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = __cam_req_mgr_check_link_is_ready(link, (*(slot)).idx, ((0 as i32)) != 0);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"__cam_req_mgr_check_multi_sync_link_ready\0".as_ptr()) as *const u8), (2215 as i32), ((b"Unexpected return value rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return (0 as i32);
}

// source line 2230
unsafe extern "C" fn __cam_req_mgr_process_req(mut link: *mut cam_req_mgr_core_link, mut trigger_data: *mut cam_req_mgr_trigger_notify) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut pd: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut reset_step: i32 = 0 as i32;
    let mut is_applied: bool = false;
    let mut num_sync_links: i32 = 0 as i32;
    let mut trigger: u32 = 0 as u32;
    let mut wq_sched_timeout: u64 = 0 as u64;
    let mut slot: *mut cam_req_mgr_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_slot);
    let mut tbl_slot: *mut cam_req_mgr_tbl_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_tbl_slot);
    let mut in_q: *mut cam_req_mgr_req_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_queue);
    let mut session: *mut cam_req_mgr_core_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
    let mut dev: *mut cam_req_mgr_connected_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device);
    let mut tmp_link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    let mut apply_data: *mut cam_req_mgr_apply = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_apply);
    let mut sync_link: [*mut cam_req_mgr_core_link; 3] = core::mem::zeroed::<[*mut cam_req_mgr_core_link; 3]>();
    '__lbl_end: {
        rc = (0 as i32);
        reset_step = (0 as i32);
        is_applied = ((1 as i32)) != 0;
        trigger = (*(trigger_data)).trigger;
        wq_sched_timeout = (0 as u64);
        slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_slot);
        tbl_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_tbl_slot);
        dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device);
        tmp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
        apply_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_apply);
        session = (((*(link)).parent) as *mut cam_req_mgr_core_session);
        if (!(!(session).is_null())) {
            { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"__cam_req_mgr_process_req\0".as_ptr()) as *const u8), (2251 as i32), ((b"session ptr NULL %x\0".as_ptr()) as *const u8), (*(link)).link_hdl);
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(session)).lock)) as *mut mutex));
        spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
        if (((*(link)).state) == ((((1 as i32)) as u32))) {
            spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
            mutex_unlock((((&raw mut (*(session)).lock)) as *mut mutex));
            return ((1 as i32)).wrapping_neg();
        }
        spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
        in_q = ((*(link)).req).in_q;
        { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_req_mgr_process_req\0".as_ptr()) as *const u8), (2282 as i32), ((b"%s Req[%lld] idx %d req_status %d link_hdl %x wd_timeout %d ms trigger:%d\0".as_ptr()) as *const u8), (if ((trigger) == ((((1 as i32)) as u32))) { ((b"SOF\0".as_ptr()) as *mut u8) } else { ((b"EOF\0".as_ptr()) as *mut u8) }), ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset(((*(in_q)).rd_idx) as isize))).req_id, (*(in_q)).rd_idx, ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset(((*(in_q)).rd_idx) as isize))).status, (*(link)).link_hdl, ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset(((*(in_q)).rd_idx) as isize))).additional_timeout, trigger);
 };
}
 };
        slot = (((((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset(((*(in_q)).rd_idx) as isize))) as *mut cam_req_mgr_slot);
        if ((((trigger) != ((((1 as i32)) as u32)))) && (((trigger) != ((((2 as i32)) as u32))))) {
            break '__lbl_end;
        }
        if ((((trigger) == ((((2 as i32)) as u32)))) && ((!((atomic_read((((((&raw mut (*(link)).eof_event_cnt)) as *mut atomic_t)) as *const atomic_t))) != 0)))) {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_process_req\0".as_ptr()) as *const u8), (2292 as i32), ((b"Not any request to schedule at EOF\0".as_ptr()) as *const u8));
 };
}
 };
            break '__lbl_end;
        }
        if (((*(slot)).status) == ((((4 as i32)) as u32))) {
            break '__lbl_end;
        }
        if ((trigger) == ((((1 as i32)) as u32))) {
            if (((*(slot)).status) == ((0 as u32))) {
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_process_req\0".as_ptr()) as *const u8), (2302 as i32), ((b"No Pending req\0".as_ptr()) as *const u8));
 };
}
 };
                rc = (0 as i32);
                __cam_req_mgr_notify_frame_skip(link, trigger);
                break '__lbl_end;
            }
            (*(link)).prev_sof_timestamp = (*(link)).sof_timestamp;
            (*(link)).sof_timestamp = (*(trigger_data)).sof_timestamp_val;
            wq_sched_timeout = { let __a: u64 = { let __a: u64 = (((*(link)).sof_timestamp).wrapping_sub((*(link)).prev_sof_timestamp)); let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }; let __b: u64 = (1000000 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            if ((((jiffies_to_msecs(((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_sub((*(link)).last_sof_trigger_jiffies)))) as u64)) < (wq_sched_timeout)) {
                (*(link)).wq_congestion = ((1 as i32)) != 0;
            } else {
                (*(link)).wq_congestion = ((0 as i32)) != 0;
            }
            if ((trigger) == ((((1 as i32)) as u32))) {
                (*(link)).last_sof_trigger_jiffies = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
            }
        }
        if (((*(slot)).status) != ((((3 as i32)) as u32))) {
            if (((*(slot)).sync_mode) == ((1 as i32))) {
                if (((*(slot)).num_sync_links) == ((0 as i32))) {
                    num_sync_links = (*(link)).num_sync_links;
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (num_sync_links))) { break '__kf_loop_1; }
                            (*((((&raw mut (sync_link))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize));
                        }
                    }
                } else {
                    num_sync_links = (*(slot)).num_sync_links;
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (num_sync_links))) { break '__kf_loop_2; }
                            (*((((&raw mut (sync_link))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)) = cam_get_link_priv((*((((&raw mut (*(slot)).sync_link_hdls)) as *mut i32)).wrapping_offset((i) as isize)));
                        }
                    }
                }
                rc = __cam_req_mgr_check_multi_sync_link_ready(link, (((&raw mut (sync_link))) as *mut *mut cam_req_mgr_core_link), slot, num_sync_links, trigger);
            } else {
                if (*(link)).in_msync_mode {
                    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_process_req\0".as_ptr()) as *const u8), (2359 as i32), ((b"Settings master-slave non sync mode for link 0x%x\0".as_ptr()) as *const u8), (*(link)).link_hdl);
 };
}
 };
                    (*(link)).in_msync_mode = ((0 as i32)) != 0;
                    (*(link)).initial_sync_req = ((((1 as i32)).wrapping_neg()) as i64);
                    {
                        i = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((*(link)).num_sync_links))) { break '__kf_loop_3; }
                            if !((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))).is_null() {
                                tmp_link = (*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize));
                                (*(tmp_link)).initial_sync_req = ((((1 as i32)).wrapping_neg()) as i64);
                                (*(tmp_link)).in_msync_mode = ((0 as i32)) != 0;
                            }
                        }
                    }
                }
                rc = __cam_req_mgr_check_link_is_ready(link, (*(slot)).idx, ((1 as i32)) != 0);
                if (!((rc) != 0)) {
                    rc = __cam_req_mgr_inject_delay(((*(link)).req).l_tbl, (*(slot)).idx, trigger);
                    if ((rc) < ((0 as i32))) {
                        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_process_req\0".as_ptr()) as *const u8), (2385 as i32), ((b"Req: %lld needs to inject delay at %s\0".as_ptr()) as *const u8), (*(slot)).req_id, (if ((trigger) == ((((1 as i32)) as u32))) { ((b"SOF\0".as_ptr()) as *mut u8) } else { ((b"EOF\0".as_ptr()) as *mut u8) }));
 };
}
 };
                    }
                    if (!((rc) != 0)) {
                        rc = __cam_req_mgr_check_link_is_ready(link, (*(slot)).idx, ((0 as i32)) != 0);
                    }
                }
            }
            if ((rc) < ((0 as i32))) {
                (*(slot)).status = (((2 as i32)) as u32);
                spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                if (((*(link)).state) == ((((3 as i32)) as u32))) {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_req_mgr_process_req\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (4 as i32), (1 as i32), ((b"__cam_req_mgr_process_req\0".as_ptr()) as *const u8), (2410 as i32), ((b"FATAL recovery cant finish idx %d status %d\0".as_ptr()) as *const u8), (*(in_q)).rd_idx, ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset(((*(in_q)).rd_idx) as isize))).status);
 };
 };
                    rc = ((1 as i32)).wrapping_neg();
                }
                spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                __cam_req_mgr_notify_frame_skip(link, trigger);
                __cam_req_mgr_validate_crm_wd_timer(link);
                break '__lbl_end;
            } else {
                (*(slot)).status = (((3 as i32)) as u32);
                (*(link)).is_sending_req = ((1 as i32)) != 0;
                { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_req_mgr_process_req\0".as_ptr()) as *const u8), (2423 as i32), ((b"linx_hdl %x Req[%lld] idx %d ready to apply\0".as_ptr()) as *const u8), (*(link)).link_hdl, ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset(((*(in_q)).rd_idx) as isize))).req_id, (*(in_q)).rd_idx);
 };
}
 };
            }
        } else {
            rc = __cam_req_mgr_inject_delay(((*(link)).req).l_tbl, (*(slot)).idx, trigger);
            if ((rc) < ((0 as i32))) {
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_process_req\0".as_ptr()) as *const u8), (2432 as i32), ((b"linx_hdl %x Req: %lld needs to inject delay at %s\0".as_ptr()) as *const u8), (*(link)).link_hdl, (*(slot)).req_id, (if ((trigger) == ((((1 as i32)) as u32))) { ((b"SOF\0".as_ptr()) as *mut u8) } else { ((b"EOF\0".as_ptr()) as *mut u8) }));
 };
}
 };
                __cam_req_mgr_notify_frame_skip(link, trigger);
                __cam_req_mgr_validate_crm_wd_timer(link);
                break '__lbl_end;
            }
        }
        mutex_unlock((((&raw mut (*(session)).lock)) as *mut mutex));
        rc = __cam_req_mgr_send_req(link, ((*(link)).req).in_q, trigger, (((&raw mut (dev))) as *mut *mut cam_req_mgr_connected_device));
        if ((rc) < ((0 as i32))) {
            (*(slot)).status = (((2 as i32)) as u32);
            (*(link)).is_sending_req = ((0 as i32)) != 0;
            if (((!((*(link)).wq_congestion))) && (!(dev).is_null())) {
                if ((rc) != (((11 as i32)).wrapping_neg())) {
                    { let __lp = ((&raw mut (*(link)).retry_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
                if (((*(link)).retry_cnt) >= ((((3 as i32)) as u32))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_process_req\0".as_ptr()) as *const u8), (2454 as i32), ((b"Max retry attempts (count %d) reached on link[0x%x] for req [%lld]\0".as_ptr()) as *const u8), (3 as i32), (*(link)).link_hdl, ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset(((*(in_q)).rd_idx) as isize))).req_id);
 };
}
 };
                    cam_req_mgr_debug_delay_detect();
                    trace_cam_delay_detect(((b"CRM\0".as_ptr()) as *const u8), ((b"Max retry attempts reached\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset(((*(in_q)).rd_idx) as isize))).req_id) as u64), (((255 as i32)) as u32), (*(link)).link_hdl, (255 as i32), rc);
                    if (!(((*(slot)).recovery_counter) != 0)) {
                        (*(link)).try_for_internal_recovery = ((1 as i32)) != 0;
                    }
                    __cam_req_mgr_notify_error_on_link(link, dev);
                    if (*(link)).try_for_internal_recovery {
                        { let __lp = ((&raw mut (*(slot)).recovery_counter)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        (*(link)).try_for_internal_recovery = ((0 as i32)) != 0;
                    }
                    (*(link)).retry_cnt = (0 as u32);
                }
            } else {
                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"__cam_req_mgr_process_req\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (4 as i32), (2 as i32), ((b"__cam_req_mgr_process_req\0".as_ptr()) as *const u8), (2485 as i32), ((b"workqueue congestion, last applied idx:%d rd idx:%d\0".as_ptr()) as *const u8), (*(in_q)).last_applied_idx, (*(in_q)).rd_idx);
 };
 };
            }
        } else {
            if ((*(link)).retry_cnt) != 0 {
                (*(link)).retry_cnt = (0 as u32);
            }
            __cam_req_mgr_validate_crm_wd_timer(link);
            spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
            if (((*(link)).state) == ((((3 as i32)) as u32))) {
                { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"__cam_req_mgr_process_req\0".as_ptr()) as *const u8), (2496 as i32), ((b"Err recovery done idx %d\0".as_ptr()) as *const u8), (*(in_q)).rd_idx);
 };
                (*(link)).state = (((2 as i32)) as u32);
            }
            spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
            if (*(link)).sync_link_sof_skip {
                (*(link)).sync_link_sof_skip = ((0 as i32)) != 0;
            }
            apply_data = (((&raw mut ((*(link)).req).apply_data)) as *mut cam_req_mgr_apply);
            {
                i = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_4; }
                    dev = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
                    pd = ((((*(dev)).dev_info).p_delay) as i32);
                    if ((pd) >= ((3 as i32))) {
                        rc = ((22 as i32)).wrapping_neg();
                        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_process_req\0".as_ptr()) as *const u8), (2513 as i32), ((b"link_hdl %x dev %s pd %d greater than max\0".as_ptr()) as *const u8), (*(link)).link_hdl, (((&raw mut ((*(dev)).dev_info).name)) as *mut u8), pd);
 };
                        break '__lbl_end;
                    }
                    idx = ((*(apply_data).wrapping_offset((pd) as isize))).idx;
                    tbl_slot = (((((((&raw mut (*((*(dev)).pd_tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((idx) as isize))) as *mut cam_req_mgr_tbl_slot);
                    if ((((((*(apply_data).wrapping_offset((pd) as isize))).req_id) != (((((1 as i32)).wrapping_neg()) as i64)))) && ((((*(tbl_slot)).req_apply_map) != ((((*((*(dev)).pd_tbl)).dev_mask) as u32))))) {
                        is_applied = ((0 as i32)) != 0;
                        break '__kf_loop_4;
                    }
                }
            }
            if is_applied {
                (*(slot)).status = (((4 as i32)) as u32);
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_process_req\0".as_ptr()) as *const u8), (2532 as i32), ((b"req %d is applied on link %x success\0".as_ptr()) as *const u8), (*(slot)).req_id, (*(link)).link_hdl);
 };
}
 };
                idx = (*(in_q)).rd_idx;
                reset_step = (((*(link)).max_delay) as i32);
                {
                    i = (0 as i32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((*(link)).num_sync_links))) { break '__kf_loop_5; }
                        if !((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))).is_null() {
                            if ((((((*(link)).in_msync_mode) as i32)) != 0) && ((((*((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).max_delay) > (((reset_step) as u32))))) {
                                reset_step = (((*((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).max_delay) as i32);
                            }
                        }
                    }
                }
                (*(in_q)).last_applied_idx = idx;
                __cam_req_mgr_dec_idx((((&raw mut (idx))) as *mut i32), ((reset_step).wrapping_add((1 as i32))), (*(in_q)).num_slots);
                __cam_req_mgr_reset_req_slot(link, idx);
            }
            (*(link)).is_sending_req = ((0 as i32)) != 0;
        }
        return rc;
    } // label: end
    mutex_unlock((((&raw mut (*(session)).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 2571
unsafe extern "C" fn __cam_req_mgr_add_tbl_to_link(mut l_tbl: *mut *mut cam_req_mgr_req_tbl, mut new_tbl: *mut cam_req_mgr_req_tbl) {
    let mut tbl: *mut cam_req_mgr_req_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl);
    if (((!(!((*(l_tbl))).is_null()))) || ((((*((*(l_tbl)))).pd) < ((*(new_tbl)).pd)))) {
        (*(new_tbl)).next = (*(l_tbl));
        if !((*(l_tbl))).is_null() {
            (*(new_tbl)).pd_delta = (((*(new_tbl)).pd).wrapping_sub((*((*(l_tbl)))).pd));
        }
        (*(l_tbl)) = new_tbl;
    } else {
        tbl = (*(l_tbl));
        '__kf_loop_1: while (((((*(tbl)).next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl)))) && ((((*(new_tbl)).pd) < ((*((*(tbl)).next)).pd)))) {
            tbl = (*(tbl)).next;
        }
        if (((*(tbl)).next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl))) {
            (*(new_tbl)).pd_delta = (((*(new_tbl)).pd).wrapping_sub((*((*(tbl)).next)).pd));
        } else {
            (*(new_tbl)).pd_delta = (0 as i32);
        }
        (*(new_tbl)).next = (*(tbl)).next;
        (*(tbl)).next = new_tbl;
        (*(tbl)).pd_delta = (((*(tbl)).pd).wrapping_sub((*(new_tbl)).pd));
    }
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_add_tbl_to_link\0".as_ptr()) as *const u8), (2603 as i32), ((b"added pd %d tbl to link delta %d\0".as_ptr()) as *const u8), (*(new_tbl)).pd, (*(new_tbl)).pd_delta);
 };
}
 };
}

// source line 2615
unsafe extern "C" fn __cam_req_mgr_create_pd_tbl(mut delay: i32) -> *mut cam_req_mgr_req_tbl {
    let mut i: i32 = (0 as i32);
    let mut tbl: *mut cam_req_mgr_req_tbl = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((2344u64), (3264 as u32), ((b"__cam_req_mgr_create_pd_tbl\0".as_ptr()) as *const u8), (2620 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((2344u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((2344u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_req_mgr_req_tbl);
    if ((tbl) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl))) {
        (*(tbl)).num_slots = (48 as i32);
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_create_pd_tbl\0".as_ptr()) as *const u8), (2623 as i32), ((b"pd= %d slots= %d\0".as_ptr()) as *const u8), delay, (*(tbl)).num_slots);
 };
}
 };
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((48 as i32)))) { break '__kf_loop_1; }
                (((*((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((i) as isize))).ops).apply_at_eof = ((0 as i32)) != 0;
            }
        }
    }
    return tbl;
}

// source line 2639
unsafe extern "C" fn __cam_req_mgr_destroy_all_tbl(mut l_tbl: *mut *mut cam_req_mgr_req_tbl) {
    let mut tbl: *mut cam_req_mgr_req_tbl = (*(l_tbl));
    let mut temp: *mut cam_req_mgr_req_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl);
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_destroy_all_tbl\0".as_ptr()) as *const u8), (2643 as i32), ((b"*l_tbl %pK\0".as_ptr()) as *const u8), tbl);
 };
}
 };
    '__kf_loop_1: while ((tbl) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl))) {
        temp = (*(tbl)).next;
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((tbl) as *const core::ffi::c_void)); } } else { { kvfree(((tbl) as *const core::ffi::c_void)); } });
        tbl = temp;
    }
    (*(l_tbl)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl);
}

// source line 2661
unsafe extern "C" fn __cam_req_mgr_setup_in_q(mut req: *mut cam_req_mgr_req_data) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut in_q: *mut cam_req_mgr_req_queue = (*(req)).in_q;
    if (!(!(in_q).is_null())) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_setup_in_q\0".as_ptr()) as *const u8), (2667 as i32), ((b"NULL in_q\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(req)).lock)) as *mut mutex));
    (*(in_q)).num_slots = (48 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(in_q)).num_slots))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((i) as isize))).idx = i;
            ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((i) as isize))).req_id = ((((1 as i32)).wrapping_neg()) as i64);
            ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((i) as isize))).skip_idx = (0 as i32);
            ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((i) as isize))).status = (0 as u32);
        }
    }
    (*(in_q)).wr_idx = (0 as i32);
    (*(in_q)).rd_idx = (0 as i32);
    mutex_unlock((((&raw mut (*(req)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 2697
unsafe extern "C" fn __cam_req_mgr_reset_in_q(mut req: *mut cam_req_mgr_req_data) -> i32 {
    let mut in_q: *mut cam_req_mgr_req_queue = (*(req)).in_q;
    if (!(!(in_q).is_null())) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_reset_in_q\0".as_ptr()) as *const u8), (2702 as i32), ((b"NULL in_q\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(req)).lock)) as *mut mutex));
    memset((((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)) as *mut core::ffi::c_void), (0 as i32), (((72u64)).wrapping_mul((((*(in_q)).num_slots) as u64))));
    (*(in_q)).num_slots = (0 as i32);
    (*(in_q)).wr_idx = (0 as i32);
    (*(in_q)).rd_idx = (0 as i32);
    mutex_unlock((((&raw mut (*(req)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 2726
unsafe extern "C" fn __cam_req_mgr_process_sof_freeze(mut r#priv: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> i32 {
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    let mut in_q: *mut cam_req_mgr_req_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_queue);
    let mut session: *mut cam_req_mgr_core_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
    let mut msg: cam_req_mgr_message = { let mut __init: cam_req_mgr_message = core::mem::zeroed();
__init.session_hdl = (0 as i32);
__init };
    let mut rc: i32 = (0 as i32);
    let mut last_applied_req_id: i64 = ((((22 as i32)).wrapping_neg()) as i64);
    if (((!(!(data).is_null()))) || ((!(!(r#priv).is_null())))) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_process_sof_freeze\0".as_ptr()) as *const u8), (2736 as i32), ((b"input args NULL %pK %pK\0".as_ptr()) as *const u8), data, r#priv);
 };
        return ((22 as i32)).wrapping_neg();
    }
    link = ((r#priv) as *mut cam_req_mgr_core_link);
    session = (((*(link)).parent) as *mut cam_req_mgr_core_session);
    if (!(!(session).is_null())) {
        { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"__cam_req_mgr_process_sof_freeze\0".as_ptr()) as *const u8), (2743 as i32), ((b"session ptr NULL %x\0".as_ptr()) as *const u8), (*(link)).link_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    in_q = ((*(link)).req).in_q;
    if !(in_q).is_null() {
        mutex_lock((((&raw mut ((*(link)).req).lock)) as *mut mutex));
        if (((*(in_q)).last_applied_idx) >= ((0 as i32))) {
            last_applied_req_id = ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset(((*(in_q)).last_applied_idx) as isize))).req_id;
        }
        mutex_unlock((((&raw mut ((*(link)).req).lock)) as *mut mutex));
    }
    spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
    if ((!((*(link)).watchdog).is_null()) && (((((*((*(link)).watchdog)).pause_timer) as i32)) != 0)) {
        { cam_print_log((3 as i32), (4 as i32), (3 as i32), ((b"__cam_req_mgr_process_sof_freeze\0".as_ptr()) as *const u8), (2760 as i32), ((b"link:%x watchdog paused, maybe stream on/off is delayed\0".as_ptr()) as *const u8), (*(link)).link_hdl);
 };
        spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
        return rc;
    }
    spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_process_sof_freeze\0".as_ptr()) as *const u8), (2769 as i32), ((b"SOF freeze for session: %d link: 0x%x max_pd: %d last_req_id:%d\0".as_ptr()) as *const u8), (*(session)).session_hdl, (*(link)).link_hdl, (*(link)).max_delay, last_applied_req_id);
 };
    __cam_req_mgr_send_evt((0 as u64), (((4 as i32)) as u32), (((2 as i32)) as u32), link);
    memset((((((&raw mut (msg))) as *mut cam_req_mgr_message)) as *mut core::ffi::c_void), (0 as i32), (64u64));
    (msg).session_hdl = (*(session)).session_hdl;
    (((msg).u).err_msg).error_type = (((4 as i32)) as u32);
    (((msg).u).err_msg).request_id = (0 as u32);
    (((msg).u).err_msg).link_hdl = (*(link)).link_hdl;
    (((msg).u).err_msg).error_code = (0 as u32);
    (((msg).u).err_msg).resource_size = (0 as u32);
    rc = cam_req_mgr_notify_message((((&raw mut (msg))) as *mut cam_req_mgr_message), (((1 as i32)) as u32), (((134217728 as i32)) as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_process_sof_freeze\0".as_ptr()) as *const u8), (2788 as i32), ((b"Error notifying SOF freeze for session %d link 0x%x rc %d\0".as_ptr()) as *const u8), (*(session)).session_hdl, (*(link)).link_hdl, rc);
 };
    }
    return rc;
}

// source line 2800
unsafe extern "C" fn __cam_req_mgr_sof_freeze(mut timer_data: *mut timer_list) {
    let mut timer: *mut cam_req_mgr_timer = { {
}
(((((((timer_data) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_req_mgr_timer) };
    let mut task: *mut crm_workq_task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    let mut task_data: *mut crm_task_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_task_payload);
    if (!(!(timer).is_null())) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_sof_freeze\0".as_ptr()) as *const u8), (2809 as i32), ((b"NULL timer\0".as_ptr()) as *const u8));
 };
        return;
    }
    link = (((*(timer)).parent) as *mut cam_req_mgr_core_link);
    task = cam_req_mgr_workq_get_task((*(link)).workq);
    if (!(!(task).is_null())) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_sof_freeze\0".as_ptr()) as *const u8), (2817 as i32), ((b"No empty task\0".as_ptr()) as *const u8));
 };
        return;
    }
    task_data = (((*(task)).payload) as *mut crm_task_payload);
    (*(task_data)).r#type = (((7 as i32)) as u32);
    (*(task)).process_cb = Some(__cam_req_mgr_process_sof_freeze);
    cam_req_mgr_workq_enqueue_task(task, ((link) as *mut core::ffi::c_void), (0 as i32));
}

// source line 2836
unsafe extern "C" fn __cam_req_mgr_create_subdevs(mut l_dev: *mut *mut cam_req_mgr_connected_device, mut num_dev: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    (*(l_dev)) = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((320u64)).wrapping_mul(((num_dev) as u64))), (3264 as u32), ((b"__cam_req_mgr_create_subdevs\0".as_ptr()) as *const u8), (2841 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((((320u64)).wrapping_mul(((num_dev) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((((320u64)).wrapping_mul(((num_dev) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_req_mgr_connected_device);
    if (!(!((*(l_dev))).is_null())) {
        rc = ((12 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 2855
unsafe extern "C" fn __cam_req_mgr_destroy_subdev(mut l_device: *mut *mut cam_req_mgr_connected_device) {
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_destroy_subdev\0".as_ptr()) as *const u8), (2858 as i32), ((b"*l_device %pK\0".as_ptr()) as *const u8), (*(l_device)));
 };
}
 };
    if (((*(l_device))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device))) {
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(l_device))) as *const core::ffi::c_void)); } } else { { kvfree((((*(l_device))) as *const core::ffi::c_void)); } });
        (*(l_device)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device);
    }
}

// source line 2873
unsafe extern "C" fn __cam_req_mgr_disconnect_link(mut link: *mut cam_req_mgr_core_link) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut dev: *mut cam_req_mgr_connected_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device);
    let mut link_data: cam_req_mgr_core_dev_link_setup = core::mem::zeroed::<cam_req_mgr_core_dev_link_setup>();
    let mut rc: i32 = (0 as i32);
    (link_data).link_enable = (0 as i32);
    (link_data).link_hdl = (*(link)).link_hdl;
    (link_data).crm_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_crm_cb);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_1; }
            dev = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
            (link_data).dev_hdl = (*(dev)).dev_hdl;
            if ((!((*(dev)).ops).is_null()) && (((*((*(dev)).ops)).link_setup).is_some())) {
                rc = (((*((*(dev)).ops)).link_setup).unwrap_unchecked())((((&raw mut (link_data))) as *mut cam_req_mgr_core_dev_link_setup));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_disconnect_link\0".as_ptr()) as *const u8), (2894 as i32), ((b"Unlink failed dev name %s hdl %x\0".as_ptr()) as *const u8), (((&raw mut ((*(dev)).dev_info).name)) as *mut u8), (*(dev)).dev_hdl);
 };
                }
            }
            (*(dev)).dev_hdl = (0 as i32);
            (*(dev)).parent = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            (*(dev)).ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_kmd_ops);
        }
    }
    return rc;
}

// source line 2910
unsafe extern "C" fn __cam_req_mgr_destroy_link_info(mut link: *mut cam_req_mgr_core_link) {
    __cam_req_mgr_destroy_all_tbl((((&raw mut ((*(link)).req).l_tbl)) as *mut *mut cam_req_mgr_req_tbl));
    __cam_req_mgr_reset_in_q((((&raw mut (*(link)).req)) as *mut cam_req_mgr_req_data));
    ((*(link)).req).num_tbl = (0 as i32);
    mutex_destroy((((&raw mut ((*(link)).req).lock)) as *mut mutex));
    (*(link)).pd_mask = (0 as i32);
    (*(link)).num_devs = (0 as i32);
    (*(link)).max_delay = (0 as u32);
    (*(link)).min_delay = (((2 as i32)) as u32);
}

// source line 2932
unsafe extern "C" fn __cam_req_mgr_reserve_link(mut session: *mut cam_req_mgr_core_session) -> *mut cam_req_mgr_core_link {
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    let mut in_q: *mut cam_req_mgr_req_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_queue);
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        if (((!(!(session).is_null()))) || ((!(!(g_crm_core_dev).is_null())))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_reserve_link\0".as_ptr()) as *const u8), (2940 as i32), ((b"NULL session/core_dev ptr\0".as_ptr()) as *const u8));
 };
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
        }
        if (((*(session)).num_links) >= ((((4 as i32)) as u32))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_reserve_link\0".as_ptr()) as *const u8), (2946 as i32), ((b"Reached max links %d per session limit %d\0".as_ptr()) as *const u8), (*(session)).num_links, (4 as i32));
 };
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
                if (!((atomic_cmpxchg((((&raw mut ((*((((&raw mut (g_links))) as *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))).is_used)) as *mut atomic_t), (0 as i32), (1 as i32))) != 0)) {
                    link = (((((((&raw mut (g_links))) as *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))) as *mut cam_req_mgr_core_link);
                    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_reserve_link\0".as_ptr()) as *const u8), (2952 as i32), ((b"alloc link index %d\0".as_ptr()) as *const u8), i);
 };
}
 };
                    cam_req_mgr_core_link_reset(link);
                    break '__kf_loop_1;
                }
            }
        }
        if ((i) == ((8 as i32))) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
        }
        in_q = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((3480u64), (3264 as u32), ((b"__cam_req_mgr_reserve_link\0".as_ptr()) as *const u8), (2961 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((3480u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((3480u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_req_mgr_req_queue);
        if (!(!(in_q).is_null())) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_reserve_link\0".as_ptr()) as *const u8), (2963 as i32), ((b"failed to create input queue, no mem\0".as_ptr()) as *const u8));
 };
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
        }
        mutex_lock((((&raw mut (*(link)).lock)) as *mut mutex));
        (*(link)).num_devs = (0 as i32);
        (*(link)).max_delay = (0 as u32);
        (*(link)).min_delay = (((2 as i32)) as u32);
        memset((((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)) as *mut core::ffi::c_void), (0 as i32), (3456 as u64));
        ((*(link)).req).in_q = in_q;
        (*(in_q)).num_slots = (0 as i32);
        spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
        (*(link)).state = (((1 as i32)) as u32);
        spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
        (*(link)).parent = ((session) as *mut core::ffi::c_void);
        (*(link)).is_sending_req = ((0 as i32)) != 0;
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((3 as i32)))) { break '__kf_loop_2; }
                (*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
            }
        }
        mutex_unlock((((&raw mut (*(link)).lock)) as *mut mutex));
        mutex_lock((((&raw mut (*(session)).lock)) as *mut mutex));
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_3; }
                if (!(!((*((((&raw mut (*(session)).links)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))).is_null())) {
                    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_reserve_link\0".as_ptr()) as *const u8), (2994 as i32), ((b"Free link index %d found, num_links=%d\0".as_ptr()) as *const u8), i, (*(session)).num_links);
 };
}
 };
                    (*((((&raw mut (*(session)).links)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)) = link;
                    break '__kf_loop_3;
                }
            }
        }
        if ((i) == ((4 as i32))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_reserve_link\0".as_ptr()) as *const u8), (3001 as i32), ((b"Free link index not found\0".as_ptr()) as *const u8));
 };
            break '__lbl_error;
        }
        { let __lp = ((&raw mut (*(session)).num_links)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_reserve_link\0".as_ptr()) as *const u8), (3007 as i32), ((b"Active session links (%d)\0".as_ptr()) as *const u8), (*(session)).num_links);
 };
}
 };
        mutex_unlock((((&raw mut (*(session)).lock)) as *mut mutex));
        return link;
    } // label: error
    mutex_unlock((((&raw mut (*(session)).lock)) as *mut mutex));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((in_q) as *const core::ffi::c_void)); } } else { { kvfree(((in_q) as *const core::ffi::c_void)); } });
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link)
}

// source line 3025
unsafe extern "C" fn __cam_req_mgr_free_link(mut link: *mut cam_req_mgr_core_link) {
    let mut i: i64 = 0 as i64;
    mutex_lock((((&raw mut (*(link)).lock)) as *mut mutex));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(link)).req).in_q) as *const core::ffi::c_void)); } } else { { kvfree(((((*(link)).req).in_q) as *const core::ffi::c_void)); } });
    (*(link)).parent = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ((*(link)).req).in_q = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_queue);
    mutex_unlock((((&raw mut (*(link)).lock)) as *mut mutex));
    i = ((((((link) as usize as isize).wrapping_sub(((((&raw mut (g_links))) as *mut cam_req_mgr_core_link)) as usize as isize)) / (core::mem::size_of::<cam_req_mgr_core_link>().max(1) as isize))) as i64);
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_free_link\0".as_ptr()) as *const u8), (3041 as i32), ((b"free link index %d\0".as_ptr()) as *const u8), i);
 };
}
 };
    cam_req_mgr_core_link_reset(link);
    atomic_set((((&raw mut ((*((((&raw mut (g_links))) as *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))).is_used)) as *mut atomic_t), (0 as i32));
}

// source line 3054
unsafe extern "C" fn __cam_req_mgr_unreserve_link(mut session: *mut cam_req_mgr_core_session, mut link: *mut cam_req_mgr_core_link) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    if (((!(!(session).is_null()))) || ((!(!(link).is_null())))) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_unreserve_link\0".as_ptr()) as *const u8), (3062 as i32), ((b"NULL session/link ptr %pK %pK\0".as_ptr()) as *const u8), session, link);
 };
        return;
    }
    mutex_lock((((&raw mut (*(session)).lock)) as *mut mutex));
    if (!(((*(session)).num_links) != 0)) {
        { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"__cam_req_mgr_unreserve_link\0".as_ptr()) as *const u8), (3069 as i32), ((b"No active link or invalid state: hdl %x\0".as_ptr()) as *const u8), (*(link)).link_hdl);
 };
        mutex_unlock((((&raw mut (*(session)).lock)) as *mut mutex));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(session)).links)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))) == (link)) {
                (*((((&raw mut (*(session)).links)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
            }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((3 as i32)))) { break '__kf_loop_2; }
                    if !((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((j) as isize))).is_null() {
                        if (((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((j) as isize))) == ((*((((&raw mut (*(session)).links)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))) {
                            (*((((&raw mut (*((*((((&raw mut (*(session)).links)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((j) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
                        }
                    }
                }
            }
        }
    }
    {
        j = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < ((3 as i32)))) { break '__kf_loop_3; }
            (*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((j) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
        }
    }
    { let __lp = ((&raw mut (*(session)).num_links)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_unreserve_link\0".as_ptr()) as *const u8), (3088 as i32), ((b"Active session links (%d)\0".as_ptr()) as *const u8), (*(session)).num_links);
 };
}
 };
    mutex_unlock((((&raw mut (*(session)).lock)) as *mut mutex));
    __cam_req_mgr_free_link(link);
}

// source line 3095
#[inline(always)]
unsafe extern "C" fn cam_req_mgr_check_for_functional_flush_caps(mut bit_location: u32, mut flush_info: *mut cam_req_mgr_flush_info) -> bool {
    if (!(((*(flush_info)).reserved) != 0)) {
        return ((0 as i32)) != 0;
    }
    if ((((*(flush_info)).reserved) & (bit_location))) != 0 {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 3108
unsafe extern "C" fn __cam_req_mgr_flush_dev_with_max_pd(mut link: *mut cam_req_mgr_core_link, mut flush_info: *mut cam_req_mgr_flush_info, mut max_pd: i32) -> i32 {
    let mut device: *mut cam_req_mgr_connected_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device);
    let mut flush_req: cam_req_mgr_flush_request = { let mut __init: cam_req_mgr_flush_request = core::mem::zeroed();
__init.link_hdl = (0 as i32);
__init };
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut enable_standby: bool = cam_req_mgr_check_for_functional_flush_caps((((1 as u64)) as u32), flush_info);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_1; }
            device = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
            if ((((*(device)).dev_info).p_delay) > (((max_pd) as u32))) {
                continue '__kf_loop_1;
            }
            (flush_req).link_hdl = (*(flush_info)).link_hdl;
            (flush_req).dev_hdl = (*(device)).dev_hdl;
            (flush_req).req_id = (((*(flush_info)).req_id) as u64);
            (flush_req).r#type = (*(flush_info)).flush_type;
            (flush_req).enable_sensor_standby = (((!((*(g_crm_core_dev)).disable_sensor_standby))) && ((((enable_standby) as i32)) != 0));
            if ((!((*(device)).ops).is_null()) && (((*((*(device)).ops)).flush_req).is_some())) {
                rc = (((*((*(device)).ops)).flush_req).unwrap_unchecked())((((&raw mut (flush_req))) as *mut cam_req_mgr_flush_request));
            }
        }
    }
    return rc;
}

// source line 3136
unsafe extern "C" fn __cam_req_mgr_get_dev_pd(mut link: *mut cam_req_mgr_core_link, mut dev_id: u32) -> i32 {
    let mut dev: *mut cam_req_mgr_connected_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_1; }
            dev = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
            if ((((*(dev)).dev_info).dev_id) == (dev_id)) {
                return ((((*(dev)).dev_info).p_delay) as i32);
            }
        }
    }
    return ((19 as i32)).wrapping_neg();
}

// source line 3161
unsafe extern "C" fn __cam_req_mgr_try_cancel_req(mut link: *mut cam_req_mgr_core_link, mut flush_info: *mut cam_req_mgr_flush_info) -> i32 {
    let mut slot: *mut cam_req_mgr_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_slot);
    let mut in_q: *mut cam_req_mgr_req_queue = ((*(link)).req).in_q;
    let mut idx: i32 = 0 as i32;
    let mut pd: i32 = (3 as i32);
    idx = __cam_req_mgr_find_slot_for_req(in_q, (*(flush_info)).req_id);
    if ((idx) < ((0 as i32))) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_try_cancel_req\0".as_ptr()) as *const u8), (3170 as i32), ((b"req_id %lld not found in input queue\0".as_ptr()) as *const u8), (*(flush_info)).req_id);
 };
        return ((2 as i32)).wrapping_neg();
    }
    slot = (((((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))) as *mut cam_req_mgr_slot);
    if (((((*(slot)).req_id) > ((0 as i64)))) && (((*(slot)).num_sync_links) != 0)) {
        __cam_req_mgr_disconnect_req_on_sync_link(link, slot);
    }
    let __kf_sw_s_1: usize = match (((*(slot)).status) as i128) {
        2 => 0,
        4 => 1,
        3 => 2,
        1 => 3,
        _ => 4,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 1 {
            pd = __cam_req_mgr_get_dev_pd(link, (((4 as i32)) as u32));
            if ((((pd) < ((0 as i32)))) || (((pd) >= ((3 as i32))))) {
                { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_try_cancel_req\0".as_ptr()) as *const u8), (3184 as i32), ((b"pd: %d link_hdl: 0x%x red_id: %d\0".as_ptr()) as *const u8), pd, (*(link)).link_hdl, (*(flush_info)).req_id);
 };
                return pd;
            }
            if (((*(flush_info)).req_id) <= (((*((((&raw mut ((*(link)).req).prev_apply_data)) as *mut cam_req_mgr_apply)).wrapping_offset((pd) as isize))).req_id)) {
                { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"__cam_req_mgr_try_cancel_req\0".as_ptr()) as *const u8), (3190 as i32), ((b"req %lld already applied to IFE on link 0x%x\0".as_ptr()) as *const u8), (*(flush_info)).req_id, (*(flush_info)).link_hdl);
 };
                return ((1 as i32)).wrapping_neg();
            }
            '__kf_loop_2: while ((((((pd).wrapping_add((1 as i32)))) as u32)) <= ((*(link)).max_delay)) {
                if (((*(flush_info)).req_id) <= (((*((((&raw mut ((*(link)).req).prev_apply_data)) as *mut cam_req_mgr_apply)).wrapping_offset((((pd).wrapping_add((1 as i32)))) as isize))).req_id)) {
                    break '__kf_loop_2;
                }
                { let __old = pd; let __nv = (__old).wrapping_add(1); pd = __nv; __old };
            }
        }
        if __kf_sw_s_1 <= 3 {
            (*(slot)).additional_timeout = (0 as i32);
            __cam_req_mgr_in_q_skip_idx(in_q, idx);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 4 {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_try_cancel_req\0".as_ptr()) as *const u8), (3208 as i32), ((b"invalid state for slot link:0x%x req:%lld\0".as_ptr()) as *const u8), (*(flush_info)).link_hdl, (*(flush_info)).req_id);
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_try_cancel_req\0".as_ptr()) as *const u8), (3213 as i32), ((b"cancelling request %lld on link 0x%x for devices with pd less than %d\0".as_ptr()) as *const u8), (*(flush_info)).req_id, (*(flush_info)).link_hdl, pd);
 };
}
 };
    __cam_req_mgr_flush_dev_with_max_pd(link, flush_info, pd);
    { let __lp = ((&raw mut (*(link)).open_req_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    return (0 as i32);
}

// source line 3229
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_process_flush_req(mut r#priv: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut flush_info: *mut cam_req_mgr_flush_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_flush_info);
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    let mut task_data: *mut crm_task_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_task_payload);
    if (((!(!(data).is_null()))) || ((!(!(r#priv).is_null())))) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_process_flush_req\0".as_ptr()) as *const u8), (3237 as i32), ((b"input args NULL %pK %pK\0".as_ptr()) as *const u8), data, r#priv);
 };
        return ((22 as i32)).wrapping_neg();
    }
    link = ((r#priv) as *mut cam_req_mgr_core_link);
    task_data = ((data) as *mut crm_task_payload);
    flush_info = (((((&raw mut (*(task_data)).u)) as *mut __anon_rec_752e24d93172)) as *mut cam_req_mgr_flush_info);
    { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_req_mgr_process_flush_req\0".as_ptr()) as *const u8), (3247 as i32), ((b"link_hdl %x req_id %lld type %d\0".as_ptr()) as *const u8), (*(flush_info)).link_hdl, (*(flush_info)).req_id, (*(flush_info)).flush_type);
 };
}
 };
    trace_cam_flush_req(link, flush_info);
    mutex_lock((((&raw mut ((*(link)).req).lock)) as *mut mutex));
    match (((*(flush_info)).flush_type) as i128) {
        0 => '__kf_sw_1: {
            (*(link)).last_flush_id = (*(flush_info)).req_id;
            { cam_print_log((3 as i32), (4 as i32), (3 as i32), ((b"cam_req_mgr_process_flush_req\0".as_ptr()) as *const u8), (3256 as i32), ((b"Last request id to flush is %lld on link 0x%x\0".as_ptr()) as *const u8), (*(flush_info)).req_id, (*(link)).link_hdl);
 };
            __cam_req_mgr_flush_req_slot(link);
            __cam_req_mgr_reset_apply_data(link);
            __cam_req_mgr_flush_dev_with_max_pd(link, flush_info, (((*(link)).max_delay) as i32));
            (*(link)).open_req_cnt = (0 as u32);
            (*(link)).resume_sync_curr_mask = (0 as u32);
            (*(link)).exp_time_for_resume = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(link)).last_flush_id = (*(flush_info)).req_id;
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_process_flush_req\0".as_ptr()) as *const u8), (3267 as i32), ((b"Canceling req %lld on link 0x%x\0".as_ptr()) as *const u8), (*(flush_info)).req_id, (*(link)).link_hdl);
 };
}
 };
            rc = __cam_req_mgr_try_cancel_req(link, flush_info);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_process_flush_req\0".as_ptr()) as *const u8), (3271 as i32), ((b"cannot cancel req_id %lld on link 0x%x\0".as_ptr()) as *const u8), (*(flush_info)).req_id, (*(flush_info)).link_hdl);
 };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_process_flush_req\0".as_ptr()) as *const u8), (3274 as i32), ((b"Invalid flush type %u\0".as_ptr()) as *const u8), (*(flush_info)).flush_type);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    complete((((&raw mut (*(link)).workq_comp)) as *mut completion));
    mutex_unlock((((&raw mut ((*(link)).req).lock)) as *mut mutex));
    return rc;
}

// source line 3295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_process_sched_req(mut r#priv: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut sync_idx: i32 = 0 as i32;
    let mut sched_req: *mut cam_req_mgr_core_sched_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_sched_req);
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    let mut in_q: *mut cam_req_mgr_req_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_queue);
    let mut slot: *mut cam_req_mgr_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_slot);
    '__lbl_end: {
        rc = (0 as i32);
        sync_idx = (0 as i32);
        sched_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_sched_req);
        link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
        in_q = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_queue);
        slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_slot);
        if (((!(!(data).is_null()))) || ((!(!(r#priv).is_null())))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_process_sched_req\0".as_ptr()) as *const u8), (3304 as i32), ((b"input args NULL %pK %pK\0".as_ptr()) as *const u8), data, r#priv);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        link = ((r#priv) as *mut cam_req_mgr_core_link);
        sched_req = ((data) as *mut cam_req_mgr_core_sched_req);
        in_q = ((*(link)).req).in_q;
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_process_sched_req\0".as_ptr()) as *const u8), (3317 as i32), ((b"link_hdl %x req_id %lld at slot %d sync_mode %d is_master %d exp_timeout_val %d ms\0".as_ptr()) as *const u8), (*(sched_req)).link_hdl, (*(sched_req)).req_id, (*(in_q)).wr_idx, (*(sched_req)).sync_mode, (((*(link)).is_master) as i32), (*(sched_req)).additional_timeout);
 };
}
 };
        mutex_lock((((&raw mut ((*(link)).req).lock)) as *mut mutex));
        slot = (((((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset(((*(in_q)).wr_idx) as isize))) as *mut cam_req_mgr_slot);
        if (((((*(slot)).status) != ((0 as u32)))) && ((((*(slot)).status) != ((((4 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_process_sched_req\0".as_ptr()) as *const u8), (3324 as i32), ((b"in_q overwrite %d\0".as_ptr()) as *const u8), (*(slot)).status);
 };
        }
        (*(slot)).status = (((1 as i32)) as u32);
        (*(slot)).req_id = (*(sched_req)).req_id;
        (*(slot)).sync_mode = (*(sched_req)).sync_mode;
        (*(slot)).skip_idx = (0 as i32);
        (*(slot)).recover = (*(sched_req)).bubble_enable;
        if (((((*(sched_req)).num_valid_params) > ((0 as i32)))) && (((((((*(sched_req)).param_mask) as u64)) & ((1 as u64)))) != 0)) {
            (*(slot)).mismatched_frame_mode = (*((*(sched_req)).params).wrapping_offset(((0 as i32)) as isize));
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(sched_req)).num_links))) { break '__kf_loop_1; }
                if (((*(link)).link_hdl) != ((*((*(sched_req)).link_hdls).wrapping_offset((i) as isize)))) {
                    (*((((&raw mut (*(slot)).sync_link_hdls)) as *mut i32)).wrapping_offset((sync_idx) as isize)) = (*((*(sched_req)).link_hdls).wrapping_offset((i) as isize));
                    { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_req_mgr_process_sched_req\0".as_ptr()) as *const u8), (3341 as i32), ((b"link:0x%x req:%lld sync_link[%d]:0x%x\0".as_ptr()) as *const u8), (*(link)).link_hdl, (*(slot)).req_id, sync_idx, (*((((&raw mut (*(slot)).sync_link_hdls)) as *mut i32)).wrapping_offset((sync_idx) as isize)));
 };
}
 };
                    { let __old = sync_idx; let __nv = (__old).wrapping_add(1); sync_idx = __nv; __old };
                }
            }
        }
        (*(slot)).num_sync_links = sync_idx;
        { let __lp = ((&raw mut (*(link)).open_req_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_req_mgr_process_sched_req\0".as_ptr()) as *const u8), (3349 as i32), ((b"Open_req_cnt:%u after scheduling req:%d mismatched_frame_mode:%d\0".as_ptr()) as *const u8), (*(link)).open_req_cnt, (*(sched_req)).req_id, (*(slot)).mismatched_frame_mode);
 };
}
 };
        __cam_req_mgr_inc_idx((((&raw mut (*(in_q)).wr_idx)) as *mut i32), (1 as i32), (*(in_q)).num_slots);
        if (((*(slot)).sync_mode) == ((1 as i32))) {
            if (((*(link)).initial_sync_req) == (((((1 as i32)).wrapping_neg()) as i64))) {
                (*(link)).initial_sync_req = (*(slot)).req_id;
            }
        } else {
            (*(link)).initial_sync_req = ((((1 as i32)).wrapping_neg()) as i64);
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(link)).num_sync_links))) { break '__kf_loop_2; }
                    if !((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))).is_null() {
                        (*((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).initial_sync_req = ((((1 as i32)).wrapping_neg()) as i64);
                    }
                }
            }
        }
        mutex_unlock((((&raw mut ((*(link)).req).lock)) as *mut mutex));
    } // label: end
    return rc;
    0 as i32
}

// source line 3381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_sync_info_for_sync_mode(mut link: *mut cam_req_mgr_core_link, mut add_req: *mut cam_req_mgr_add_request, mut slot: *mut cam_req_mgr_tbl_slot, mut r#type: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut sync_dev_hdl: i32 = 0 as i32;
    let mut dev_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut device: *mut cam_req_mgr_connected_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device);
    let mut tbl: *mut cam_req_mgr_req_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl);
    let mut sync_slot: *mut cam_req_mgr_tbl_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_tbl_slot);
    '__lbl_end: {
        rc = (0 as i32);
        i = (0 as i32);
        j = (0 as i32);
        sync_dev_hdl = ((1 as i32)).wrapping_neg();
        dev_name = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device);
        tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl);
        sync_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_tbl_slot);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(link)).num_sync_links))) { break '__kf_loop_1; }
                mutex_lock((((&raw mut ((*((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).req).lock)) as *mut mutex));
                idx = __cam_req_mgr_find_slot_for_req(((*((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).req).in_q, (((*(add_req)).req_id) as i64));
                if ((idx) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_sync_info_for_sync_mode\0".as_ptr()) as *const u8), (3403 as i32), ((b"Req_id %lld not found in in_q for dev %s on link 0x%x\0".as_ptr()) as *const u8), (*(add_req)).req_id, (((&raw mut (((*((*(link)).l_dev).wrapping_offset((i) as isize))).dev_info).name)) as *mut u8), (*((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).link_hdl);
 };
                    rc = ((57 as i32)).wrapping_neg();
                    mutex_unlock((((&raw mut ((*((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).req).lock)) as *mut mutex));
                    break '__lbl_end;
                }
                dev_name = __cam_req_mgr_dev_handle_to_name((*(add_req)).dev_hdl, link);
                sync_dev_hdl = __cam_req_mgr_name_to_dev_handle(dev_name, (*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)));
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((*((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).num_devs))) { break '__kf_loop_2; }
                        device = (((((*((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).l_dev).wrapping_offset((j) as isize))) as *mut cam_req_mgr_connected_device);
                        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_sync_info_for_sync_mode\0".as_ptr()) as *const u8), (3418 as i32), ((b"Req %lld device hdl %x : sync link dev hdl %x\0".as_ptr()) as *const u8), (*(add_req)).req_id, (*(device)).dev_hdl, sync_dev_hdl);
 };
}
 };
                        if (((*(device)).dev_hdl) == (sync_dev_hdl)) {
                            tbl = (*(device)).pd_tbl;
                            break '__kf_loop_2;
                        }
                    }
                }
                if (!(!(tbl).is_null())) {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_req_mgr_sync_info_for_sync_mode\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (4 as i32), (1 as i32), ((b"cam_req_mgr_sync_info_for_sync_mode\0".as_ptr()) as *const u8), (3427 as i32), ((b"Sync link dev hdl %x not found\0".as_ptr()) as *const u8), sync_dev_hdl);
 };
 };
                    rc = ((22 as i32)).wrapping_neg();
                    mutex_unlock((((&raw mut ((*((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).req).lock)) as *mut mutex));
                    break '__lbl_end;
                }
                sync_slot = (((((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((idx) as isize))) as *mut cam_req_mgr_tbl_slot);
                match ((r#type) as i128) {
                    0 => '__kf_sw_3: {
                        (*(sync_slot)).inject_delay_at_sof = (*(slot)).inject_delay_at_sof;
                        break '__kf_sw_3;
                    },
                    1 => '__kf_sw_3: {
                        (*(sync_slot)).inject_delay_at_eof = (*(slot)).inject_delay_at_eof;
                        break '__kf_sw_3;
                    },
                    2 => '__kf_sw_3: {
                        ((*(sync_slot)).ops).apply_at_eof = ((*(slot)).ops).apply_at_eof;
                        if ((((*(sync_slot)).ops).num_dev) == ((((4 as i32)) as u32))) {
                            { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_sync_info_for_sync_mode\0".as_ptr()) as *const u8), (3447 as i32), ((b"Sync link 0x%x slot:%d already has %d devices, can't add more\0".as_ptr()) as *const u8), (*((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).link_hdl, idx, ((*(sync_slot)).ops).num_dev);
 };
                        } else {
                            (*((((&raw mut ((*(sync_slot)).ops).dev_hdl)) as *mut i32)).wrapping_offset(({ let __lp = ((&raw mut ((*(sync_slot)).ops).num_dev)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = sync_dev_hdl;
                        }
                        break '__kf_sw_3;
                    },
                    _ => '__kf_sw_3: {
                        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_sync_info_for_sync_mode\0".as_ptr()) as *const u8), (3452 as i32), ((b"Invalid Sync type:%u\0".as_ptr()) as *const u8), r#type);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__kf_sw_3;
                    },
                }
                mutex_unlock((((&raw mut ((*((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).req).lock)) as *mut mutex));
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 3472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_process_add_req(mut r#priv: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut next_idx: i32 = 0 as i32;
    let mut add_req: *mut cam_req_mgr_add_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_add_request);
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    let mut device: *mut cam_req_mgr_connected_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device);
    let mut tbl: *mut cam_req_mgr_req_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl);
    let mut slot: *mut cam_req_mgr_tbl_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_tbl_slot);
    let mut task_data: *mut crm_task_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_task_payload);
    let mut link_slot: *mut cam_req_mgr_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_slot);
    let mut next_slot: *mut cam_req_mgr_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_slot);
    let mut state: cam_req_mgr_state_monitor = core::mem::zeroed::<cam_req_mgr_state_monitor>();
    '__lbl_end: {
        rc = (0 as i32);
        i = (0 as i32);
        next_idx = (0 as i32);
        add_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_add_request);
        link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
        device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device);
        tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl);
        slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_tbl_slot);
        task_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_task_payload);
        link_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_slot);
        next_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_slot);
        if (((!(!(data).is_null()))) || ((!(!(r#priv).is_null())))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_process_add_req\0".as_ptr()) as *const u8), (3486 as i32), ((b"input args NULL %pK %pK\0".as_ptr()) as *const u8), data, r#priv);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        link = ((r#priv) as *mut cam_req_mgr_core_link);
        task_data = ((data) as *mut crm_task_payload);
        add_req = (((((&raw mut (*(task_data)).u)) as *mut __anon_rec_752e24d93172)) as *mut cam_req_mgr_add_request);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_1; }
                device = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
                if (((*(device)).dev_hdl) == ((*(add_req)).dev_hdl)) {
                    tbl = (*(device)).pd_tbl;
                    break '__kf_loop_1;
                }
            }
        }
        if (!(!(tbl).is_null())) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_req_mgr_process_add_req\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (4 as i32), (1 as i32), ((b"cam_req_mgr_process_add_req\0".as_ptr()) as *const u8), (3506 as i32), ((b"dev_hdl not found %x, %x %x\0".as_ptr()) as *const u8), (*(add_req)).dev_hdl, ((*((*(link)).l_dev).wrapping_offset(((0 as i32)) as isize))).dev_hdl, ((*((*(link)).l_dev).wrapping_offset(((1 as i32)) as isize))).dev_hdl);
 };
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        mutex_lock((((&raw mut ((*(link)).req).lock)) as *mut mutex));
        idx = __cam_req_mgr_find_slot_for_req(((*(link)).req).in_q, (((*(add_req)).req_id) as i64));
        if ((idx) < ((0 as i32))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_process_add_req\0".as_ptr()) as *const u8), (3523 as i32), ((b"Req_id %lld not found in in_q for dev %s on link 0x%x\0".as_ptr()) as *const u8), (*(add_req)).req_id, (((&raw mut ((*(device)).dev_info).name)) as *mut u8), (*(link)).link_hdl);
 };
            rc = ((57 as i32)).wrapping_neg();
            mutex_unlock((((&raw mut ((*(link)).req).lock)) as *mut mutex));
            break '__lbl_end;
        }
        link_slot = (((((((&raw mut (*(((*(link)).req).in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))) as *mut cam_req_mgr_slot);
        slot = (((((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((idx) as isize))) as *mut cam_req_mgr_tbl_slot);
        if (*(add_req)).trigger_skip {
            next_idx = __cam_req_mgr_find_slot_for_req(((*(link)).req).in_q, (((((*(add_req)).req_id).wrapping_add((((1 as i32)) as u64)))) as i64));
            if ((next_idx) >= ((0 as i32))) {
                next_slot = (((((((&raw mut (*(((*(link)).req).in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((next_idx) as isize))) as *mut cam_req_mgr_slot);
                { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_process_add_req\0".as_ptr()) as *const u8), (3536 as i32), ((b"Skip requested on req: %u skipping for req: %u idx: %u\0".as_ptr()) as *const u8), (*(add_req)).req_id, (((*(add_req)).req_id).wrapping_add((((1 as i32)) as u64))), next_idx);
 };
                (*(next_slot)).skip_set = ((1 as i32)) != 0;
            }
        }
        if (((((*(add_req)).skip_at_sof) & ((((255 as i32)) as u32)))) > ((*(slot)).inject_delay_at_sof)) {
            (*(slot)).inject_delay_at_sof = (((*(add_req)).skip_at_sof) & ((((255 as i32)) as u32)));
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_process_add_req\0".as_ptr()) as *const u8), (3548 as i32), ((b"Req_id %llu injecting delay %llu frame at SOF by %s on link 0x%x\0".as_ptr()) as *const u8), (*(add_req)).req_id, (*(slot)).inject_delay_at_sof, (((&raw mut ((*(device)).dev_info).name)) as *mut u8), (*(link)).link_hdl);
 };
}
 };
            if (((*(link_slot)).sync_mode) == ((1 as i32))) {
                rc = cam_req_mgr_sync_info_for_sync_mode(link, add_req, slot, (0 as u32));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_process_add_req\0".as_ptr()) as *const u8), (3559 as i32), ((b"Req_id %llu injecting delay %llu failed frame at SOF by %s for sync link 0x%x\0".as_ptr()) as *const u8), (*(add_req)).req_id, (*(slot)).inject_delay_at_sof, (((&raw mut ((*(device)).dev_info).name)) as *mut u8), (*(link)).link_hdl);
 };
                    mutex_unlock((((&raw mut ((*(link)).req).lock)) as *mut mutex));
                    break '__lbl_end;
                } else {
                    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_process_add_req\0".as_ptr()) as *const u8), (3568 as i32), ((b"Req_id %llu injecting delay %llu frame at SOF by %s for sync link 0x%x\0".as_ptr()) as *const u8), (*(add_req)).req_id, (*(slot)).inject_delay_at_sof, (((&raw mut ((*(device)).dev_info).name)) as *mut u8), (*(link)).link_hdl);
 };
}
 };
                }
            }
        }
        if (((((*(add_req)).skip_at_eof) & ((((255 as i32)) as u32)))) > ((*(slot)).inject_delay_at_eof)) {
            (*(slot)).inject_delay_at_eof = (((*(add_req)).skip_at_eof) & ((((255 as i32)) as u32)));
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_process_add_req\0".as_ptr()) as *const u8), (3580 as i32), ((b"Req_id %llu injecting delay %llu frame at EOF by %s on link 0x%x\0".as_ptr()) as *const u8), (*(add_req)).req_id, (*(slot)).inject_delay_at_eof, (((&raw mut ((*(device)).dev_info).name)) as *mut u8), (*(link)).link_hdl);
 };
}
 };
            if (((*(link_slot)).sync_mode) == ((1 as i32))) {
                rc = cam_req_mgr_sync_info_for_sync_mode(link, add_req, slot, (((1 as i32)) as u32));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_process_add_req\0".as_ptr()) as *const u8), (3591 as i32), ((b"Req_id %llu injecting delay %llu failed frame at EOF by %s for sync link 0x%x\0".as_ptr()) as *const u8), (*(add_req)).req_id, (*(slot)).inject_delay_at_eof, (((&raw mut ((*(device)).dev_info).name)) as *mut u8), (*(link)).link_hdl);
 };
                    mutex_unlock((((&raw mut ((*(link)).req).lock)) as *mut mutex));
                    break '__lbl_end;
                } else {
                    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_process_add_req\0".as_ptr()) as *const u8), (3600 as i32), ((b"Req_id %llu injecting delay %llu frame at EOF by %s for sync link 0x%x\0".as_ptr()) as *const u8), (*(add_req)).req_id, (*(slot)).inject_delay_at_eof, (((&raw mut ((*(device)).dev_info).name)) as *mut u8), (*(link)).link_hdl);
 };
}
 };
                }
            }
        }
        if (*(add_req)).trigger_eof {
            ((*(slot)).ops).apply_at_eof = ((1 as i32)) != 0;
            if ((((*(slot)).ops).num_dev) == ((((4 as i32)) as u32))) {
                { cam_print_log((3 as i32), (24 as i32), (1 as i32), ((b"cam_req_mgr_process_add_req\0".as_ptr()) as *const u8), (3610 as i32), ((b"Req_id %llu slot:%d already has %d devices, can't add more\0".as_ptr()) as *const u8), (*(add_req)).req_id, idx, ((*(slot)).ops).num_dev);
 };
                mutex_unlock((((&raw mut ((*(link)).req).lock)) as *mut mutex));
                return ((22 as i32)).wrapping_neg();
            }
            (*((((&raw mut ((*(slot)).ops).dev_hdl)) as *mut i32)).wrapping_offset(({ let __lp = ((&raw mut ((*(slot)).ops).num_dev)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(add_req)).dev_hdl;
            { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_req_mgr_process_add_req\0".as_ptr()) as *const u8), (3618 as i32), ((b"Req_id %llu slot:%d added for EOF tigger for Device: %s on link 0x%x\0".as_ptr()) as *const u8), (*(add_req)).req_id, idx, (((&raw mut ((*(device)).dev_info).name)) as *mut u8), (*(link)).link_hdl);
 };
}
 };
            if (((*(link_slot)).sync_mode) == ((1 as i32))) {
                rc = cam_req_mgr_sync_info_for_sync_mode(link, add_req, slot, (((2 as i32)) as u32));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (24 as i32), (1 as i32), ((b"cam_req_mgr_process_add_req\0".as_ptr()) as *const u8), (3629 as i32), ((b"Req_id %llu slot:%d added failed for EOF tigger for Device: %s for sync link 0x%x\0".as_ptr()) as *const u8), (*(add_req)).req_id, idx, (((&raw mut ((*(device)).dev_info).name)) as *mut u8), (*(link)).link_hdl);
 };
                    mutex_unlock((((&raw mut ((*(link)).req).lock)) as *mut mutex));
                    break '__lbl_end;
                } else {
                    { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_req_mgr_process_add_req\0".as_ptr()) as *const u8), (3638 as i32), ((b"Req_id %llu slot:%d added for EOF tigger for Device: %s for sync link 0x%x\0".as_ptr()) as *const u8), (*(add_req)).req_id, idx, (((&raw mut ((*(device)).dev_info).name)) as *mut u8), (*(link)).link_hdl);
 };
}
 };
                }
            }
        }
        if (((((*(slot)).state) != ((((1 as i32)) as u32)))) && ((((*(slot)).state) != ((0 as u32))))) {
            { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_process_add_req\0".as_ptr()) as *const u8), (3648 as i32), ((b"Unexpected state %d for slot %d map %x for dev %s on link 0x%x\0".as_ptr()) as *const u8), (*(slot)).state, idx, (*(slot)).req_ready_map, (((&raw mut ((*(device)).dev_info).name)) as *mut u8), (*(link)).link_hdl);
 };
        }
        (*(slot)).state = (((1 as i32)) as u32);
        { let __lp = ((&raw mut (*(slot)).req_ready_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((*(device)).dev_bit) as u32))) as u32))); *__lp = __nv; __nv };
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_process_add_req\0".as_ptr()) as *const u8), (3656 as i32), ((b"idx %d dev_hdl %x req_id %lld pd %d ready_map %x on link 0x%x\0".as_ptr()) as *const u8), idx, (*(add_req)).dev_hdl, (*(add_req)).req_id, (*(tbl)).pd, (*(slot)).req_ready_map, (*(link)).link_hdl);
 };
}
 };
        trace_cam_req_mgr_add_req(link, idx, add_req, tbl, device);
        if (((*(slot)).req_ready_map) == ((((*(tbl)).dev_mask) as u32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_req_mgr_process_add_req\0".as_ptr()) as *const u8), (3663 as i32), ((b"link 0x%x idx %d req_id %lld pd %d SLOT READY\0".as_ptr()) as *const u8), (*(link)).link_hdl, idx, (*(add_req)).req_id, (*(tbl)).pd);
 };
}
 };
            (*(slot)).state = (((2 as i32)) as u32);
            (state).req_state = (0 as u32);
            (state).req_id = (((*(add_req)).req_id) as i64);
            (state).dev_hdl = ((1 as i32)).wrapping_neg();
            (state).frame_id = ((((1 as i32)).wrapping_neg()) as i64);
            __cam_req_mgr_update_state_monitor_array(link, (((&raw mut (state))) as *mut cam_req_mgr_state_monitor));
        }
        mutex_unlock((((&raw mut ((*(link)).req).lock)) as *mut mutex));
    } // label: end
    return rc;
    0 as i32
}

// source line 3687
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __cam_req_mgr_apply_on_bubble(mut link: *mut cam_req_mgr_core_link, mut err_info: *mut cam_req_mgr_error_notify) {
    let mut rc: i32 = (0 as i32);
    let mut trigger_data: cam_req_mgr_trigger_notify = core::mem::zeroed::<cam_req_mgr_trigger_notify>();
    (trigger_data).dev_hdl = (*(err_info)).dev_hdl;
    (trigger_data).frame_id = (*(err_info)).frame_id;
    (trigger_data).link_hdl = (*(err_info)).link_hdl;
    (trigger_data).sof_timestamp_val = (*(err_info)).sof_timestamp_val;
    (trigger_data).trigger = (*(err_info)).trigger;
    rc = __cam_req_mgr_process_req(link, (((&raw mut (trigger_data))) as *mut cam_req_mgr_trigger_notify));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_apply_on_bubble\0".as_ptr()) as *const u8), (3704 as i32), ((b"Failed to apply request on bubbled frame\0".as_ptr()) as *const u8));
 };
    }
}

// source line 3718
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_issue_resume(mut r#priv: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    '__lbl_end: {
        rc = (0 as i32);
        link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
        if (((!(!(data).is_null()))) || ((!(!(r#priv).is_null())))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_issue_resume\0".as_ptr()) as *const u8), (3724 as i32), ((b"input args NULL %pK %pK\0".as_ptr()) as *const u8), data, r#priv);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        link = ((r#priv) as *mut cam_req_mgr_core_link);
        rc = __cam_req_mgr_send_evt((0 as u64), (((3 as i32)) as u32), (((8 as i32)) as u32), link);
    } // label: end
    return rc;
    0 as i32
}

// source line 3746
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_process_error(mut r#priv: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut slot_diff: i32 = 0 as i32;
    let mut err_info: *mut cam_req_mgr_error_notify = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_error_notify);
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    let mut in_q: *mut cam_req_mgr_req_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_queue);
    let mut slot: *mut cam_req_mgr_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_slot);
    let mut task_data: *mut crm_task_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_task_payload);
    let mut state: cam_req_mgr_state_monitor = core::mem::zeroed::<cam_req_mgr_state_monitor>();
    let mut tbl: *mut cam_req_mgr_req_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl);
    '__lbl_end: {
        rc = (0 as i32);
        idx = ((1 as i32)).wrapping_neg();
        err_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_error_notify);
        link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
        in_q = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_queue);
        slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_slot);
        task_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_task_payload);
        if (((!(!(data).is_null()))) || ((!(!(r#priv).is_null())))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_process_error\0".as_ptr()) as *const u8), (3759 as i32), ((b"input args NULL %pK %pK\0".as_ptr()) as *const u8), data, r#priv);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        link = ((r#priv) as *mut cam_req_mgr_core_link);
        task_data = ((data) as *mut crm_task_payload);
        err_info = (((((&raw mut (*(task_data)).u)) as *mut __anon_rec_752e24d93172)) as *mut cam_req_mgr_error_notify);
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_process_error\0".as_ptr()) as *const u8), (3770 as i32), ((b"link_hdl %x req_id %lld error %d\0".as_ptr()) as *const u8), (*(err_info)).link_hdl, (*(err_info)).req_id, (*(err_info)).error);
 };
}
 };
        in_q = ((*(link)).req).in_q;
        tbl = ((*(link)).req).l_tbl;
        (state).req_state = (((5 as i32)) as u32);
        (state).req_id = (((*(err_info)).req_id) as i64);
        (state).dev_hdl = ((1 as i32)).wrapping_neg();
        (state).frame_id = ((((1 as i32)).wrapping_neg()) as i64);
        __cam_req_mgr_update_state_monitor_array(link, (((&raw mut (state))) as *mut cam_req_mgr_state_monitor));
        mutex_lock((((&raw mut ((*(link)).req).lock)) as *mut mutex));
        match (((*(err_info)).error) as i128) {
            1 | 7 => '__kf_sw_1: {
                idx = __cam_req_mgr_find_slot_for_req(in_q, (((*(err_info)).req_id) as i64));
                if ((idx) < ((0 as i32))) {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_req_mgr_process_error\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (4 as i32), (1 as i32), ((b"cam_req_mgr_process_error\0".as_ptr()) as *const u8), (3789 as i32), ((b"req_id %lld not found in input queue\0".as_ptr()) as *const u8), (*(err_info)).req_id);
 };
 };
                } else {
                    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_process_error\0".as_ptr()) as *const u8), (3792 as i32), ((b"req_id %lld found at idx %d last_applied %d\0".as_ptr()) as *const u8), (*(err_info)).req_id, idx, (*(in_q)).last_applied_idx);
 };
}
 };
                    slot = (((((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))) as *mut cam_req_mgr_slot);
                    if (!(((*(slot)).recover) != 0)) {
                        { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_process_error\0".as_ptr()) as *const u8), (3797 as i32), ((b"err recovery disabled req_id %lld\0".as_ptr()) as *const u8), (*(err_info)).req_id);
 };
                        mutex_unlock((((&raw mut ((*(link)).req).lock)) as *mut mutex));
                        return (0 as i32);
                    } else {
                        if (((((*(slot)).status) != ((((2 as i32)) as u32)))) && ((((*(slot)).status) != ((((4 as i32)) as u32))))) {
                            { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_process_error\0".as_ptr()) as *const u8), (3804 as i32), ((b"req_id %lld can not be recovered %d\0".as_ptr()) as *const u8), (*(err_info)).req_id, (*(slot)).status);
 };
                            mutex_unlock((((&raw mut ((*(link)).req).lock)) as *mut mutex));
                            return ((22 as i32)).wrapping_neg();
                        }
                    }
                    __cam_req_mgr_tbl_set_all_skip_cnt((((&raw mut ((*(link)).req).l_tbl)) as *mut *mut cam_req_mgr_req_tbl));
                    (*(in_q)).rd_idx = idx;
                    if (((*(err_info)).error) == ((((1 as i32)) as u32))) {
                        { let __lp = ((&raw mut ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))).bubble_times)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                    ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))).status = (((1 as i32)) as u32);
                    '__kf_loop_2: while !(tbl).is_null() {
                        ((*((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((idx) as isize))).req_apply_map = (0 as u32);
                        tbl = (*(tbl)).next;
                    }
                    if !((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset(((0 as i32)) as isize))).is_null() {
                        ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))).sync_mode = (0 as i32);
                        __cam_req_mgr_inc_idx((((&raw mut (idx))) as *mut i32), (1 as i32), (*(((*(link)).req).l_tbl)).num_slots);
                        ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))).sync_mode = (0 as i32);
                    }
                    if ((((((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))).bubble_times) >= ((((2 as i32)) as u32)))) && ((!(((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))).internal_recovered)))) {
                        (*(link)).try_for_internal_recovery = ((1 as i32)) != 0;
                        spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                        crm_timer_reset((*(link)).watchdog);
                        (*((*(link)).watchdog)).pause_timer = ((1 as i32)) != 0;
                        spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                        __cam_req_mgr_send_evt((*(err_info)).req_id, (((5 as i32)) as u32), (((2 as i32)) as u32), link);
                        spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                        crm_timer_reset((*(link)).watchdog);
                        (*((*(link)).watchdog)).pause_timer = ((0 as i32)) != 0;
                        spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                        ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))).internal_recovered = ((1 as i32)) != 0;
                        (*(link)).try_for_internal_recovery = ((0 as i32)) != 0;
                    }
                    idx = (*(in_q)).rd_idx;
                    if (((*(in_q)).last_applied_idx) >= ((0 as i32))) {
                        slot_diff = (((*(in_q)).last_applied_idx).wrapping_sub(idx));
                        if ((slot_diff) < ((0 as i32))) {
                            { let __old = slot_diff; let __nv = __old.wrapping_add((*(((*(link)).req).l_tbl)).num_slots); slot_diff = __nv; __nv };
                        }
                    } else {
                        slot_diff = (1 as i32);
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (slot_diff))) { break '__kf_loop_3; }
                            __cam_req_mgr_inc_idx((((&raw mut (idx))) as *mut i32), (1 as i32), (*(((*(link)).req).l_tbl)).num_slots);
                            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_process_error\0".as_ptr()) as *const u8), (3881 as i32), ((b"Recovery on idx: %d reset slot [idx: %d status: %d]\0".as_ptr()) as *const u8), (*(in_q)).rd_idx, idx, ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))).status);
 };
}
 };
                            if ((((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))).status) == ((((4 as i32)) as u32))) {
                                ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((idx) as isize))).status = (((1 as i32)) as u32);
                                tbl = ((*(link)).req).l_tbl;
                                '__kf_loop_4: while !(tbl).is_null() {
                                    ((*((((&raw mut (*(tbl)).slot)) as *mut cam_req_mgr_tbl_slot)).wrapping_offset((idx) as isize))).req_apply_map = (0 as u32);
                                    tbl = (*(tbl)).next;
                                }
                            }
                        }
                    }
                    spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                    (*(link)).state = (((3 as i32)) as u32);
                    spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                    { let __lp = ((&raw mut (*(link)).open_req_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    __cam_req_mgr_apply_on_bubble(link, err_info);
                }
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                rc = __cam_req_mgr_send_evt((*(err_info)).req_id, (0 as u32), (*(err_info)).error, link);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
        mutex_unlock((((&raw mut ((*(link)).req).lock)) as *mut mutex));
    } // label: end
    return rc;
    0 as i32
}

// source line 3925
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_process_stop(mut r#priv: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    '__lbl_end: {
        rc = (0 as i32);
        link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
        if (((!(!(data).is_null()))) || ((!(!(r#priv).is_null())))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_process_stop\0".as_ptr()) as *const u8), (3931 as i32), ((b"input args NULL %pK %pK\0".as_ptr()) as *const u8), data, r#priv);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        link = ((r#priv) as *mut cam_req_mgr_core_link);
        __cam_req_mgr_flush_req_slot(link);
    } // label: end
    return rc;
    0 as i32
}

// source line 3952
unsafe extern "C" fn cam_req_mgr_process_trigger(mut r#priv: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut trigger_data: *mut cam_req_mgr_trigger_notify = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_trigger_notify);
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    let mut in_q: *mut cam_req_mgr_req_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_queue);
    let mut task_data: *mut crm_task_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_task_payload);
    let mut reset_step: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut state: cam_req_mgr_state_monitor = core::mem::zeroed::<cam_req_mgr_state_monitor>();
    '__lbl_end: {
        '__lbl_release_lock: {
            rc = (0 as i32);
            idx = ((1 as i32)).wrapping_neg();
            trigger_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_trigger_notify);
            link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
            in_q = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_queue);
            task_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_task_payload);
            reset_step = (0 as i32);
            i = (0 as i32);
            if (((!(!(data).is_null()))) || ((!(!(r#priv).is_null())))) {
                { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_process_trigger\0".as_ptr()) as *const u8), (3965 as i32), ((b"input args NULL %pK %pK\0".as_ptr()) as *const u8), data, r#priv);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            link = ((r#priv) as *mut cam_req_mgr_core_link);
            task_data = ((data) as *mut crm_task_payload);
            trigger_data = (((((&raw mut (*(task_data)).u)) as *mut __anon_rec_752e24d93172)) as *mut cam_req_mgr_trigger_notify);
            { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_req_mgr_process_trigger\0".as_ptr()) as *const u8), (3977 as i32), ((b"link_hdl %x frame_id %lld, trigger %x\n\0".as_ptr()) as *const u8), (*(trigger_data)).link_hdl, (*(trigger_data)).frame_id, (*(trigger_data)).trigger);
 };
}
 };
            in_q = ((*(link)).req).in_q;
            (state).req_state = (((2 as i32)) as u32);
            (state).req_id = ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset(((*(in_q)).rd_idx) as isize))).req_id;
            (state).dev_hdl = ((1 as i32)).wrapping_neg();
            (state).frame_id = (*(trigger_data)).frame_id;
            __cam_req_mgr_update_state_monitor_array(link, (((&raw mut (state))) as *mut cam_req_mgr_state_monitor));
            mutex_lock((((&raw mut ((*(link)).req).lock)) as *mut mutex));
            if (((*(trigger_data)).trigger) == ((((1 as i32)) as u32))) {
                idx = __cam_req_mgr_find_slot_for_req(in_q, (((*(trigger_data)).req_id) as i64));
                if ((idx) >= ((0 as i32))) {
                    if ((idx) == ((*(in_q)).last_applied_idx)) {
                        (*(in_q)).last_applied_idx = ((1 as i32)).wrapping_neg();
                    }
                    if ((idx) == ((*(in_q)).rd_idx)) {
                        __cam_req_mgr_dec_idx((((&raw mut (idx))) as *mut i32), (1 as i32), (*(in_q)).num_slots);
                    }
                    reset_step = (((*(link)).max_delay) as i32);
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((*(link)).num_sync_links))) { break '__kf_loop_1; }
                            if !((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))).is_null() {
                                if ((((((*(link)).in_msync_mode) as i32)) != 0) && ((((*((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).max_delay) > (((reset_step) as u32))))) {
                                    reset_step = (((*((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).max_delay) as i32);
                                }
                            }
                        }
                    }
                    __cam_req_mgr_dec_idx((((&raw mut (idx))) as *mut i32), ((reset_step).wrapping_add((1 as i32))), (*(in_q)).num_slots);
                    __cam_req_mgr_reset_req_slot(link, idx);
                }
            } else {
                if (((*(trigger_data)).trigger) == ((((2 as i32)) as u32))) {
                    if ((((((*(link)).properties_mask) as u64)) & ((1 as u64)))) != 0 {
                        rc = __cam_req_mgr_send_evt((0 as u64), (((6 as i32)) as u32), (((8 as i32)) as u32), link);
                        if (!((rc) != 0)) {
                            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_process_trigger\0".as_ptr()) as *const u8), (4021 as i32), ((b"Notify EOF event done on link:0x%x\0".as_ptr()) as *const u8), (*(link)).link_hdl);
 };
}
 };
                        }
                    }
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_process_trigger\0".as_ptr()) as *const u8), (4030 as i32), ((b"link_hdl %x curent idx %d req_status %d\0".as_ptr()) as *const u8), (*(link)).link_hdl, (*(in_q)).rd_idx, ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset(((*(in_q)).rd_idx) as isize))).status);
 };
}
 };
            spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
            if (((*(link)).state) < ((((2 as i32)) as u32))) {
                { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_process_trigger\0".as_ptr()) as *const u8), (4036 as i32), ((b"invalid link state:%d for link 0x%x\0".as_ptr()) as *const u8), (*(link)).state, (*(link)).link_hdl);
 };
                spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                rc = ((1 as i32)).wrapping_neg();
                break '__lbl_release_lock;
            }
            if (((*(link)).state) == ((((3 as i32)) as u32))) {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_req_mgr_process_trigger\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (4 as i32), (2 as i32), ((b"cam_req_mgr_process_trigger\0".as_ptr()) as *const u8), (4045 as i32), ((b"Error recovery idx %d status %d\0".as_ptr()) as *const u8), (*(in_q)).rd_idx, ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset(((*(in_q)).rd_idx) as isize))).status);
 };
 };
            }
            spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
            if (((((*(trigger_data)).trigger) == ((((1 as i32)) as u32)))) && (((((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset(((*(in_q)).rd_idx) as isize))).status) == ((((4 as i32)) as u32))))) {
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_process_trigger\0".as_ptr()) as *const u8), (4063 as i32), ((b"link[%x] Req[%lld] invalidating slot\0".as_ptr()) as *const u8), (*(link)).link_hdl, ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset(((*(in_q)).rd_idx) as isize))).req_id);
 };
}
 };
                rc = __cam_req_mgr_move_to_next_req_slot(link);
                if (rc) != 0 {
                    { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_req_mgr_process_trigger\0".as_ptr()) as *const u8), (4067 as i32), ((b"No pending req to apply to lower pd devices\0".as_ptr()) as *const u8));
 };
}
 };
                    rc = (0 as i32);
                    __cam_req_mgr_notify_frame_skip(link, (*(trigger_data)).trigger);
                    break '__lbl_release_lock;
                }
            }
            rc = __cam_req_mgr_process_req(link, trigger_data);
        } // label: release_lock
        mutex_unlock((((&raw mut ((*(link)).req).lock)) as *mut mutex));
    } // label: end
    return rc;
    0 as i32
}

// source line 4093
unsafe extern "C" fn cam_req_mgr_cb_add_req(mut add_req: *mut cam_req_mgr_add_request) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut task: *mut crm_workq_task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    let mut dev_req: *mut cam_req_mgr_add_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_add_request);
    let mut task_data: *mut crm_task_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_task_payload);
    '__lbl_end: {
        rc = (0 as i32);
        i = (0 as i32);
        task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
        link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
        if (!(!(add_req).is_null())) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_cb_add_req\0".as_ptr()) as *const u8), (4102 as i32), ((b"sof_data is NULL\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        link = cam_get_link_priv((*(add_req)).link_hdl);
        if (!(!(link).is_null())) {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_cb_add_req\0".as_ptr()) as *const u8), (4108 as i32), ((b"link ptr NULL %x\0".as_ptr()) as *const u8), (*(add_req)).link_hdl);
 };
}
 };
            return ((22 as i32)).wrapping_neg();
        }
        { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_req_mgr_cb_add_req\0".as_ptr()) as *const u8), (4116 as i32), ((b"dev name %s dev_hdl %d dev req %lld, trigger_eof %d link_state %d on link 0x%x\0".as_ptr()) as *const u8), __cam_req_mgr_dev_handle_to_name((*(add_req)).dev_hdl, link), (*(add_req)).dev_hdl, (*(add_req)).req_id, (((*(add_req)).trigger_eof) as i32), (*(link)).state, (*(link)).link_hdl);
 };
}
 };
        mutex_lock((((&raw mut (*(link)).lock)) as *mut mutex));
        if (!(!(((*(link)).req).in_q).is_null())) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_cb_add_req\0".as_ptr()) as *const u8), (4124 as i32), ((b"in_q freed for link %x\0".as_ptr()) as *const u8), (*(add_req)).link_hdl);
 };
            mutex_unlock((((&raw mut (*(link)).lock)) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        }
        idx = __cam_req_mgr_find_slot_for_req(((*(link)).req).in_q, (((*(add_req)).req_id) as i64));
        if ((idx) < ((0 as i32))) {
            if (((((((*(add_req)).req_id) as u32)) as i64)) <= ((*(link)).last_flush_id)) {
                { cam_print_log((3 as i32), (4 as i32), (3 as i32), ((b"cam_req_mgr_cb_add_req\0".as_ptr()) as *const u8), (4135 as i32), ((b"req %lld not found in in_q; it has been flushed [last_flush_req %lld] link 0x%x\0".as_ptr()) as *const u8), (*(add_req)).req_id, (*(link)).last_flush_id, (*(link)).link_hdl);
 };
                rc = ((53 as i32)).wrapping_neg();
            } else {
                { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_cb_add_req\0".as_ptr()) as *const u8), (4140 as i32), ((b"req %lld not found in in_q on link 0x%x [last_flush_req %lld]\0".as_ptr()) as *const u8), (*(add_req)).req_id, (*(link)).link_hdl, (*(link)).last_flush_id);
 };
                rc = ((2 as i32)).wrapping_neg();
            }
            break '__lbl_end;
        }
        task = cam_req_mgr_workq_get_task((*(link)).workq);
        if (!(!(task).is_null())) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_req_mgr_cb_add_req\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (4 as i32), (1 as i32), ((b"cam_req_mgr_cb_add_req\0".as_ptr()) as *const u8), (4149 as i32), ((b"no empty task dev %x req %lld\0".as_ptr()) as *const u8), (*(add_req)).dev_hdl, (*(add_req)).req_id);
 };
 };
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        task_data = (((*(task)).payload) as *mut crm_task_payload);
        (*(task_data)).r#type = (((2 as i32)) as u32);
        dev_req = (((((&raw mut (*(task_data)).u)) as *mut __anon_rec_752e24d93172)) as *mut cam_req_mgr_add_request);
        (*(dev_req)).req_id = (*(add_req)).req_id;
        (*(dev_req)).link_hdl = (*(add_req)).link_hdl;
        (*(dev_req)).dev_hdl = (*(add_req)).dev_hdl;
        (*(dev_req)).trigger_eof = (*(add_req)).trigger_eof;
        (*(dev_req)).skip_at_sof = (*(add_req)).skip_at_sof;
        (*(dev_req)).skip_at_eof = (*(add_req)).skip_at_eof;
        (*(dev_req)).trigger_skip = (*(add_req)).trigger_skip;
        if (*(dev_req)).trigger_eof {
            atomic_inc((((&raw mut (*(link)).eof_event_cnt)) as *mut atomic_t));
            { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_req_mgr_cb_add_req\0".as_ptr()) as *const u8), (4167 as i32), ((b"Req_id: %llu, eof_event_cnt: %d, link 0x%x\0".as_ptr()) as *const u8), (*(dev_req)).req_id, (*(link)).eof_event_cnt, (*(link)).link_hdl);
 };
}
 };
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(link)).num_sync_links))) { break '__kf_loop_1; }
                    mutex_lock((((&raw mut ((*((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).req).lock)) as *mut mutex));
                    atomic_set((((&raw mut (*((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).eof_event_cnt)) as *mut atomic_t), ((*(link)).eof_event_cnt).counter);
                    { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_req_mgr_cb_add_req\0".as_ptr()) as *const u8), (4174 as i32), ((b"Sync link idx: %d, sync link_hdl: 0x%x, eof_event_cnt: %d\0".as_ptr()) as *const u8), i, (*((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).link_hdl, (*((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).eof_event_cnt);
 };
}
 };
                    mutex_unlock((((&raw mut ((*((*((((&raw mut (*(link)).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).req).lock)) as *mut mutex));
                }
            }
        }
        (*(task)).process_cb = Some(cam_req_mgr_process_add_req);
        rc = cam_req_mgr_workq_enqueue_task(task, ((link) as *mut core::ffi::c_void), (0 as i32));
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_cb_add_req\0".as_ptr()) as *const u8), (4182 as i32), ((b"X: dev %x dev req %lld on link 0x%x\0".as_ptr()) as *const u8), (*(add_req)).dev_hdl, (*(add_req)).req_id, (*(link)).link_hdl);
 };
}
 };
    } // label: end
    mutex_unlock((((&raw mut (*(link)).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 4198
unsafe extern "C" fn cam_req_mgr_cb_notify_err(mut err_info: *mut cam_req_mgr_error_notify) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut task: *mut crm_workq_task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    let mut notify_err: *mut cam_req_mgr_error_notify = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_error_notify);
    let mut task_data: *mut crm_task_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_task_payload);
    let mut state: cam_req_mgr_state_monitor = core::mem::zeroed::<cam_req_mgr_state_monitor>();
    '__lbl_end: {
        rc = (0 as i32);
        task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
        link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
        if (!(!(err_info).is_null())) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_cb_notify_err\0".as_ptr()) as *const u8), (4209 as i32), ((b"err_info is NULL\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        link = cam_get_link_priv((*(err_info)).link_hdl);
        if (!(!(link).is_null())) {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_cb_notify_err\0".as_ptr()) as *const u8), (4216 as i32), ((b"link ptr NULL %x\0".as_ptr()) as *const u8), (*(err_info)).link_hdl);
 };
}
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (state).req_state = (((4 as i32)) as u32);
        (state).req_id = (((*(err_info)).req_id) as i64);
        (state).dev_hdl = ((1 as i32)).wrapping_neg();
        (state).frame_id = (*(err_info)).frame_id;
        __cam_req_mgr_update_state_monitor_array(link, (((&raw mut (state))) as *mut cam_req_mgr_state_monitor));
        spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
        if (((*(link)).state) != ((((2 as i32)) as u32))) {
            { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_cb_notify_err\0".as_ptr()) as *const u8), (4229 as i32), ((b"invalid link state:%d\0".as_ptr()) as *const u8), (*(link)).state);
 };
            spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        crm_timer_reset((*(link)).watchdog);
        spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
        task = cam_req_mgr_workq_get_task((*(link)).workq);
        if (!(!(task).is_null())) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_cb_notify_err\0".as_ptr()) as *const u8), (4239 as i32), ((b"no empty task req_id %lld\0".as_ptr()) as *const u8), (*(err_info)).req_id);
 };
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        task_data = (((*(task)).payload) as *mut crm_task_payload);
        (*(task_data)).r#type = (((6 as i32)) as u32);
        notify_err = (((((&raw mut (*(task_data)).u)) as *mut __anon_rec_752e24d93172)) as *mut cam_req_mgr_error_notify);
        (*(notify_err)).req_id = (*(err_info)).req_id;
        (*(notify_err)).link_hdl = (*(err_info)).link_hdl;
        (*(notify_err)).dev_hdl = (*(err_info)).dev_hdl;
        (*(notify_err)).error = (*(err_info)).error;
        (*(notify_err)).trigger = (*(err_info)).trigger;
        (*(task)).process_cb = Some(cam_req_mgr_process_error);
        rc = cam_req_mgr_workq_enqueue_task(task, ((link) as *mut core::ffi::c_void), (0 as i32));
    } // label: end
    return rc;
    0 as i32
}

// source line 4259
unsafe extern "C" fn __cam_req_mgr_check_for_dual_trigger(mut link: *mut cam_req_mgr_core_link, mut trigger: u32) -> i32 {
    let mut rc: i32 = ((11 as i32)).wrapping_neg();
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_for_dual_trigger\0".as_ptr()) as *const u8), (4267 as i32), ((b"%s trigger_cnt [%u: %u]\0".as_ptr()) as *const u8), (if ((trigger) == ((((1 as i32)) as u32))) { ((b"SOF\0".as_ptr()) as *mut u8) } else { ((b"EOF\0".as_ptr()) as *mut u8) }), (*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset((trigger) as isize)), (*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset((trigger) as isize)));
 };
}
 };
    if (((*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset((trigger) as isize))) == ((*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset((trigger) as isize)))) {
        (*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset((trigger) as isize)) = (0 as u32);
        (*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset((trigger) as isize)) = (0 as u32);
        rc = (0 as i32);
        return rc;
    }
    if ((((((*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset((trigger) as isize))) != 0) && ((((((*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset((trigger) as isize))).wrapping_sub((*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset((trigger) as isize))))) > ((((1 as i32)) as u32)))))) || (((((*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset((trigger) as isize))) != 0) && ((((((*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset((trigger) as isize))).wrapping_sub((*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset((trigger) as isize))))) > ((((1 as i32)) as u32))))))) {
        { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"__cam_req_mgr_check_for_dual_trigger\0".as_ptr()) as *const u8), (4282 as i32), ((b"One of the devices could not generate trigger\0".as_ptr()) as *const u8));
 };
        (*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset((trigger) as isize)) = (0 as u32);
        (*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset((trigger) as isize)) = (0 as u32);
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_for_dual_trigger\0".as_ptr()) as *const u8), (4286 as i32), ((b"Reset the trigger cnt\0".as_ptr()) as *const u8));
 };
}
 };
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_check_for_dual_trigger\0".as_ptr()) as *const u8), (4291 as i32), ((b"Only one device has generated trigger for %s\0".as_ptr()) as *const u8), (if ((trigger) == ((((1 as i32)) as u32))) { ((b"SOF\0".as_ptr()) as *mut u8) } else { ((b"EOF\0".as_ptr()) as *mut u8) }));
 };
}
 };
    return rc;
}

// source line 4305
unsafe extern "C" fn cam_req_mgr_cb_notify_timer(mut timer_data: *mut cam_req_mgr_timer_notify) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    '__lbl_end: {
        rc = (0 as i32);
        link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
        if (!(!(timer_data).is_null())) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_cb_notify_timer\0".as_ptr()) as *const u8), (4312 as i32), ((b"timer data  is NULL\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        link = cam_get_link_priv((*(timer_data)).link_hdl);
        if (!(!(link).is_null())) {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_cb_notify_timer\0".as_ptr()) as *const u8), (4319 as i32), ((b"link ptr NULL %x\0".as_ptr()) as *const u8), (*(timer_data)).link_hdl);
 };
}
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
        if (((*(link)).state) < ((((2 as i32)) as u32))) {
            { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_cb_notify_timer\0".as_ptr()) as *const u8), (4326 as i32), ((b"invalid link state:%d\0".as_ptr()) as *const u8), (*(link)).state);
 };
            spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if !((*(link)).watchdog).is_null() {
            if (!((*(timer_data)).state)) {
                (*((*(link)).watchdog)).pause_timer = ((1 as i32)) != 0;
            } else {
                (*((*(link)).watchdog)).pause_timer = ((0 as i32)) != 0;
            }
            crm_timer_reset((*(link)).watchdog);
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_cb_notify_timer\0".as_ptr()) as *const u8), (4338 as i32), ((b"link %x pause_timer %d\0".as_ptr()) as *const u8), (*(link)).link_hdl, (((*((*(link)).watchdog)).pause_timer) as i32));
 };
}
 };
        }
        spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
    } // label: end
    return rc;
    0 as i32
}

// source line 4356
unsafe extern "C" fn cam_req_mgr_cb_notify_stop(mut stop_info: *mut cam_req_mgr_notify_stop) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut task: *mut crm_workq_task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    let mut notify_stop: *mut cam_req_mgr_notify_stop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_notify_stop);
    let mut task_data: *mut crm_task_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_task_payload);
    '__lbl_end: {
        rc = (0 as i32);
        task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
        link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
        if (!(!(stop_info).is_null())) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_cb_notify_stop\0".as_ptr()) as *const u8), (4366 as i32), ((b"stop_info is NULL\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        link = cam_get_link_priv((*(stop_info)).link_hdl);
        if (!(!(link).is_null())) {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_cb_notify_stop\0".as_ptr()) as *const u8), (4373 as i32), ((b"link ptr NULL %x\0".as_ptr()) as *const u8), (*(stop_info)).link_hdl);
 };
}
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
        if (((*(link)).state) != ((((2 as i32)) as u32))) {
            { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_cb_notify_stop\0".as_ptr()) as *const u8), (4380 as i32), ((b"invalid link state:%d\0".as_ptr()) as *const u8), (*(link)).state);
 };
            spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        crm_timer_reset((*(link)).watchdog);
        (*((*(link)).watchdog)).pause_timer = ((1 as i32)) != 0;
        spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
        task = cam_req_mgr_workq_get_task((*(link)).workq);
        if (!(!(task).is_null())) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_cb_notify_stop\0".as_ptr()) as *const u8), (4391 as i32), ((b"no empty task\0".as_ptr()) as *const u8));
 };
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        task_data = (((*(task)).payload) as *mut crm_task_payload);
        (*(task_data)).r#type = (((6 as i32)) as u32);
        notify_stop = (((((&raw mut (*(task_data)).u)) as *mut __anon_rec_752e24d93172)) as *mut cam_req_mgr_notify_stop);
        (*(notify_stop)).link_hdl = (*(stop_info)).link_hdl;
        (*(task)).process_cb = Some(cam_req_mgr_process_stop);
        rc = cam_req_mgr_workq_enqueue_task(task, ((link) as *mut core::ffi::c_void), (0 as i32));
    } // label: end
    return rc;
    0 as i32
}

// source line 4418
unsafe extern "C" fn cam_req_mgr_cb_notify_trigger(mut trigger_data: *mut cam_req_mgr_trigger_notify) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut trigger_id: i32 = 0 as i32;
    let mut trigger: u32 = 0 as u32;
    let mut task: *mut crm_workq_task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    let mut notify_trigger: *mut cam_req_mgr_trigger_notify = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_trigger_notify);
    let mut task_data: *mut crm_task_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_task_payload);
    let mut state: cam_req_mgr_state_monitor = core::mem::zeroed::<cam_req_mgr_state_monitor>();
    let mut in_q: *mut cam_req_mgr_req_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_queue);
    '__lbl_end: {
        rc = (0 as i32);
        trigger_id = (0 as i32);
        task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
        link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
        in_q = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_queue);
        if (!(!(trigger_data).is_null())) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_cb_notify_trigger\0".as_ptr()) as *const u8), (4431 as i32), ((b"trigger_data is NULL\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        link = cam_get_link_priv((*(trigger_data)).link_hdl);
        if (!(!(link).is_null())) {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_cb_notify_trigger\0".as_ptr()) as *const u8), (4438 as i32), ((b"link ptr NULL %x\0".as_ptr()) as *const u8), (*(trigger_data)).link_hdl);
 };
}
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_req_mgr_cb_notify_trigger\0".as_ptr()) as *const u8), (4446 as i32), ((b"link_hdl %x frame_id %lld, trigger %x\n\0".as_ptr()) as *const u8), (*(trigger_data)).link_hdl, (*(trigger_data)).frame_id, (*(trigger_data)).trigger);
 };
}
 };
        trigger_id = (*(trigger_data)).trigger_id;
        trigger = (*(trigger_data)).trigger;
        spin_lock_bh((((&raw mut ((*(link)).req).reset_link_spin_lock)) as *mut spinlock));
        in_q = ((*(link)).req).in_q;
        if (!(!(in_q).is_null())) {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_cb_notify_trigger\0".as_ptr()) as *const u8), (4454 as i32), ((b"in_q ptr NULL, link_hdl %x\0".as_ptr()) as *const u8), (*(trigger_data)).link_hdl);
 };
}
 };
            spin_unlock_bh((((&raw mut ((*(link)).req).reset_link_spin_lock)) as *mut spinlock));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (state).req_state = (((1 as i32)) as u32);
        (state).req_id = ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset(((*(in_q)).rd_idx) as isize))).req_id;
        (state).dev_hdl = ((1 as i32)).wrapping_neg();
        (state).frame_id = (*(trigger_data)).frame_id;
        __cam_req_mgr_update_state_monitor_array(link, (((&raw mut (state))) as *mut cam_req_mgr_state_monitor));
        spin_unlock_bh((((&raw mut ((*(link)).req).reset_link_spin_lock)) as *mut spinlock));
        if ((trigger) == ((((2 as i32)) as u32))) {
            if (((!((atomic_read((((((&raw mut (*(link)).eof_event_cnt)) as *mut atomic_t)) as *const atomic_t))) != 0))) && ((!(((((((*(link)).properties_mask) as u64)) & ((1 as u64)))) != 0)))) {
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_cb_notify_trigger\0".as_ptr()) as *const u8), (4474 as i32), ((b"No any request to schedule at EOF\0".as_ptr()) as *const u8));
 };
}
 };
                break '__lbl_end;
            }
        }
        spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
        if (((*(link)).state) < ((((2 as i32)) as u32))) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_req_mgr_cb_notify_trigger\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (4 as i32), (2 as i32), ((b"cam_req_mgr_cb_notify_trigger\0".as_ptr()) as *const u8), (4481 as i32), ((b"invalid link state:%d\0".as_ptr()) as *const u8), (*(link)).state);
 };
 };
            spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((((!((*(link)).watchdog).is_null()) && (((((*((*(link)).watchdog)).pause_timer) as i32)) != 0))) && (((trigger) == ((((1 as i32)) as u32))))) {
            (*((*(link)).watchdog)).pause_timer = ((0 as i32)) != 0;
        }
        if (*(link)).dual_trigger {
            if ((((trigger_id) >= ((0 as i32)))) && (((trigger_id) < ((2 as i32))))) {
                { let __lp = ((((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset((trigger_id) as isize))) as *mut u32)).wrapping_offset((trigger) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                rc = __cam_req_mgr_check_for_dual_trigger(link, trigger);
                if (rc) != 0 {
                    spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                    break '__lbl_end;
                }
            } else {
                { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_cb_notify_trigger\0".as_ptr()) as *const u8), (4501 as i32), ((b"trigger_id invalid %d\0".as_ptr()) as *const u8), trigger_id);
 };
                rc = ((22 as i32)).wrapping_neg();
                spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                break '__lbl_end;
            }
        }
        if (((*(trigger_data)).trigger) == ((((1 as i32)) as u32))) {
            crm_timer_reset((*(link)).watchdog);
        }
        if ((((((((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset(((*(in_q)).rd_idx) as isize))).mismatched_frame_mode) == ((1 as i32)))) && (((*(link)).last_applied_done_timestamp) != 0))) && ((((((*(trigger_data)).boot_timestamp).wrapping_sub((((100000 as i32)) as u64)))) < ((*(link)).last_applied_done_timestamp)))) {
            { cam_print_log((3 as i32), (24 as i32), (2 as i32), ((b"cam_req_mgr_cb_notify_trigger\0".as_ptr()) as *const u8), (4518 as i32), ((b"Apply delayed req:%lld, link:0x%x, timestamp boot:0x%llx applied:0x%llx\0".as_ptr()) as *const u8), ((*((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset(((*(in_q)).rd_idx) as isize))).req_id, (*(trigger_data)).link_hdl, (*(trigger_data)).boot_timestamp, (*(link)).last_applied_done_timestamp);
 };
            spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
            break '__lbl_end;
        }
        spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
        task = cam_req_mgr_workq_get_task((*(link)).workq);
        if (!(!(task).is_null())) {
            { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"cam_req_mgr_cb_notify_trigger\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (4 as i32), (1 as i32), ((b"cam_req_mgr_cb_notify_trigger\0".as_ptr()) as *const u8), (4527 as i32), ((b"no empty task frame %lld\0".as_ptr()) as *const u8), (*(trigger_data)).frame_id);
 };
 };
            rc = ((16 as i32)).wrapping_neg();
            spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
            if ((!((*(link)).watchdog).is_null()) && ((!((*((*(link)).watchdog)).pause_timer)))) {
                (*((*(link)).watchdog)).pause_timer = ((1 as i32)) != 0;
            }
            spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
            break '__lbl_end;
        }
        task_data = (((*(task)).payload) as *mut crm_task_payload);
        (*(task_data)).r#type = (((if (((*(trigger_data)).trigger) == ((((1 as i32)) as u32))) { (4 as i32) } else { (5 as i32) })) as u32);
        notify_trigger = (((((&raw mut (*(task_data)).u)) as *mut __anon_rec_752e24d93172)) as *mut cam_req_mgr_trigger_notify);
        (*(notify_trigger)).frame_id = (*(trigger_data)).frame_id;
        (*(notify_trigger)).link_hdl = (*(trigger_data)).link_hdl;
        (*(notify_trigger)).dev_hdl = (*(trigger_data)).dev_hdl;
        (*(notify_trigger)).trigger = (*(trigger_data)).trigger;
        (*(notify_trigger)).req_id = (*(trigger_data)).req_id;
        (*(notify_trigger)).sof_timestamp_val = (*(trigger_data)).sof_timestamp_val;
        (*(task)).process_cb = Some(cam_req_mgr_process_trigger);
        rc = cam_req_mgr_workq_enqueue_task(task, ((link) as *mut core::ffi::c_void), (0 as i32));
    } // label: end
    return rc;
    0 as i32
}

// source line 4552
unsafe extern "C" fn cam_req_mgr_cb_notify_msg(mut msg: *mut cam_req_mgr_notify_msg) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut slot_idx: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut slot: *mut cam_req_mgr_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_slot);
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    let mut in_q: *mut cam_req_mgr_req_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_queue);
    let mut dev: *mut cam_req_mgr_connected_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device);
    let mut evt_data: cam_req_mgr_link_evt_data = core::mem::zeroed::<cam_req_mgr_link_evt_data>();
    let mut frame_duration_ms: u64 = 0 as u64;
    if (!(!(msg).is_null())) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_cb_notify_msg\0".as_ptr()) as *const u8), (4564 as i32), ((b"msg is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    link = cam_get_link_priv((*(msg)).link_hdl);
    if (!(!(link).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_cb_notify_msg\0".as_ptr()) as *const u8), (4570 as i32), ((b"link ptr NULL %x\0".as_ptr()) as *const u8), (*(msg)).link_hdl);
 };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_req_mgr_cb_notify_msg\0".as_ptr()) as *const u8), (4575 as i32), ((b"link_hdl 0x%x request id:%llu msg type:%d\0".as_ptr()) as *const u8), (*(link)).link_hdl, (*(msg)).req_id, (*(msg)).msg_type);
 };
}
 };
    match (((*(msg)).msg_type) as i128) {
        0 => '__kf_sw_1: {
            frame_duration_ms = { let __a: u64 = (((*(msg)).u).frame_info).frame_duration; let __b: u64 = (1000000 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            spin_lock_bh((((&raw mut ((*(link)).req).reset_link_spin_lock)) as *mut spinlock));
            if (((*(msg)).u).frame_info).use_for_wd {
                (*(link)).exp_time_for_resume = ((frame_duration_ms) as u32);
                spin_unlock_bh((((&raw mut ((*(link)).req).reset_link_spin_lock)) as *mut spinlock));
                return (0 as i32);
            }
            in_q = ((*(link)).req).in_q;
            if (!(!(in_q).is_null())) {
                { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_cb_notify_msg\0".as_ptr()) as *const u8), (4592 as i32), ((b"in_q ptr NULL, link_hdl %x\0".as_ptr()) as *const u8), (*(msg)).link_hdl);
 };
                spin_unlock_bh((((&raw mut ((*(link)).req).reset_link_spin_lock)) as *mut spinlock));
                return ((22 as i32)).wrapping_neg();
            }
            slot_idx = __cam_req_mgr_find_slot_for_req(in_q, (((*(msg)).req_id) as i64));
            if ((slot_idx) == (((1 as i32)).wrapping_neg())) {
                { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_cb_notify_msg\0".as_ptr()) as *const u8), (4601 as i32), ((b"Req: %lld not found on link: 0x%x\0".as_ptr()) as *const u8), (*(msg)).req_id, (*(link)).link_hdl);
 };
                spin_unlock_bh((((&raw mut ((*(link)).req).reset_link_spin_lock)) as *mut spinlock));
                return ((22 as i32)).wrapping_neg();
            }
            slot = (((((((&raw mut (*(in_q)).slot)) as *mut cam_req_mgr_slot)).wrapping_offset((slot_idx) as isize))) as *mut cam_req_mgr_slot);
            spin_unlock_bh((((&raw mut ((*(link)).req).reset_link_spin_lock)) as *mut spinlock));
            (*(slot)).frame_sync_shift = (((*(msg)).u).frame_info).frame_sync_shift;
            if ((frame_duration_ms) > ((((60000 as i32)) as u64))) {
                { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_cb_notify_msg\0".as_ptr()) as *const u8), (4612 as i32), ((b"Requested timeout [%dms] max supported timeout [%dms] resetting to max\0".as_ptr()) as *const u8), frame_duration_ms, (60000 as i32));
 };
                (*(slot)).additional_timeout = (60000 as i32);
            } else {
                (*(slot)).additional_timeout = ((frame_duration_ms) as i32);
            }
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_cb_notify_msg\0".as_ptr()) as *const u8), (4619 as i32), ((b"Requested timeout [%dms] req: %lld\0".as_ptr()) as *const u8), frame_duration_ms, (*(msg)).req_id);
 };
}
 };
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_2; }
                    dev = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
                    if (((*(msg)).dev_hdl) == ((*(dev)).dev_hdl)) {
                        continue '__kf_loop_2;
                    }
                    (evt_data).req_id = (*(msg)).req_id;
                    (evt_data).dev_hdl = (*(dev)).dev_hdl;
                    (evt_data).link_hdl = (*(link)).link_hdl;
                    (evt_data).evt_type = (((8 as i32)) as u32);
                    ((evt_data).u).frame_info = ((*(msg)).u).frame_info;
                    if ((!((*(dev)).ops).is_null()) && (((*((*(dev)).ops)).process_evt).is_some())) {
                        rc = (((*((*(dev)).ops)).process_evt).unwrap_unchecked())((((&raw mut (evt_data))) as *mut cam_req_mgr_link_evt_data));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_cb_notify_msg\0".as_ptr()) as *const u8), (4637 as i32), ((b"Failed to set properties on link 0x%x dev 0x%x\0".as_ptr()) as *const u8), (*(link)).link_hdl, (*(dev)).dev_hdl);
 };
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            {
                let mut task_data: *mut crm_task_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_task_payload);
                let mut task: *mut crm_workq_task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
                let mut notify_msg: *mut cam_req_mgr_notify_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_notify_msg);
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_3; }
                        dev = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
                        if (((*(msg)).dev_hdl) != ((*(dev)).dev_hdl)) {
                            continue '__kf_loop_3;
                        }
                        { let __lp = ((&raw mut (*(link)).resume_sync_curr_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((((*(dev)).dev_info).dev_id) as u32))) as u32))); *__lp = __nv; __nv };
                    }
                }
                if (((*(link)).resume_sync_curr_mask) == ((*(link)).resume_sync_dev_mask)) {
                    task = cam_req_mgr_workq_get_task((*(link)).workq);
                    if (!(!(task).is_null())) {
                        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_cb_notify_msg\0".as_ptr()) as *const u8), (4657 as i32), ((b"no empty task\0".as_ptr()) as *const u8));
 };
                        rc = ((16 as i32)).wrapping_neg();
                        break '__kf_sw_1;
                    }
                    (*(link)).resume_sync_curr_mask = (0 as u32);
                    task_data = (((*(task)).payload) as *mut crm_task_payload);
                    (*(task_data)).r#type = (((10 as i32)) as u32);
                    notify_msg = (((((&raw mut (*(task_data)).u)) as *mut __anon_rec_752e24d93172)) as *mut cam_req_mgr_notify_msg);
                    (*(notify_msg)).req_id = (*(msg)).req_id;
                    (*(notify_msg)).link_hdl = (*(msg)).link_hdl;
                    (*(notify_msg)).dev_hdl = (*(msg)).dev_hdl;
                    (*(notify_msg)).msg_type = (*(msg)).msg_type;
                    (*(task)).process_cb = Some(cam_req_mgr_issue_resume);
                    rc = cam_req_mgr_workq_enqueue_task(task, ((link) as *mut core::ffi::c_void), (0 as i32));
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            {
                {
                    i = (0 as i32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_4; }
                        dev = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
                        if (((*(dev)).dev_hdl) != ((*(msg)).dev_hdl)) {
                            continue '__kf_loop_4;
                        }
                        snprintf((((&raw mut ((*(dev)).dev_info).name)) as *mut u8), (256u64), ((b"%s(%s)\0".as_ptr()) as *const u8), ((b"cam-isp\0".as_ptr()) as *mut u8), (((&raw mut ((*(msg)).u).ife_hw_name)) as *mut u8));
                        break '__kf_loop_4;
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((22 as i32)).wrapping_neg();
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_cb_notify_msg\0".as_ptr()) as *const u8), (4692 as i32), ((b"link:0x%x gets an invalid msg:%d from dev:0x%x at req:%llu\0".as_ptr()) as *const u8), (*(link)).link_hdl, (*(msg)).msg_type, (*(msg)).dev_hdl, (*(msg)).req_id);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 4719
unsafe extern "C" fn __cam_req_mgr_setup_link_info(mut link: *mut cam_req_mgr_core_link, mut link_info: *mut cam_req_mgr_ver_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut num_devices: i32 = 0 as i32;
    let mut link_data: cam_req_mgr_core_dev_link_setup = core::mem::zeroed::<cam_req_mgr_core_dev_link_setup>();
    let mut dev: *mut cam_req_mgr_connected_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device);
    let mut pd_tbl: *mut cam_req_mgr_req_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl);
    let mut max_delay: u32 = 0 as u32;
    let mut max_modeswitch: u32 = 0 as u32;
    let mut num_trigger_devices: u32 = 0 as u32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_error: {
        rc = (0 as i32);
        i = (0 as i32);
        num_devices = (0 as i32);
        num_trigger_devices = (0 as u32);
        if (((*(link_info)).version) == ((((1 as i32)) as u32))) {
            if (((((*(link_info)).u).link_info_v1).num_devices) > ((((64 as i32)) as u32))) {
                return ((1 as i32)).wrapping_neg();
            }
        } else {
            if (((*(link_info)).version) == ((((2 as i32)) as u32))) {
                if (((((*(link_info)).u).link_info_v2).num_devices) > ((((256 as i32)) as u32))) {
                    return ((1 as i32)).wrapping_neg();
                }
            }
        }
        {
            __mutex_init((((&raw mut ((*(link)).req).lock)) as *mut mutex), ((b"&link->req.lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_setup_link_info\0".as_ptr()) as *const u8), (4740 as i32), ((b"LOCK_DBG in_q lock %pK\0".as_ptr()) as *const u8), (((&raw mut ((*(link)).req).lock)) as *mut mutex));
 };
}
 };
        ((*(link)).req).num_tbl = (0 as i32);
        rc = __cam_req_mgr_setup_in_q((((&raw mut (*(link)).req)) as *mut cam_req_mgr_req_data));
        if ((rc) < ((0 as i32))) {
            return rc;
        }
        max_delay = (0 as u32);
        max_modeswitch = (0 as u32);
        if (((*(link_info)).version) == ((((1 as i32)) as u32))) {
            num_devices = (((((*(link_info)).u).link_info_v1).num_devices) as i32);
        } else {
            if (((*(link_info)).version) == ((((2 as i32)) as u32))) {
                num_devices = (((((*(link_info)).u).link_info_v2).num_devices) as i32);
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_devices))) { break '__kf_loop_1; }
                dev = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
                if (((*(link_info)).version) == ((((1 as i32)) as u32))) {
                    (*(dev)).ops = ((cam_get_device_ops((*((((&raw mut (((*(link_info)).u).link_info_v1).dev_hdls)) as *mut i32)).wrapping_offset((i) as isize)))) as *mut cam_req_mgr_kmd_ops);
                } else {
                    if (((*(link_info)).version) == ((((2 as i32)) as u32))) {
                        (*(dev)).ops = ((cam_get_device_ops((*((((&raw mut (((*(link_info)).u).link_info_v2).dev_hdls)) as *mut i32)).wrapping_offset((i) as isize)))) as *mut cam_req_mgr_kmd_ops);
                    }
                }
                if (((((!(!((*(dev)).ops).is_null()))) || ((!(((*((*(dev)).ops)).get_dev_info).is_some()))))) || ((!(((*((*(dev)).ops)).link_setup).is_some())))) {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_setup_link_info\0".as_ptr()) as *const u8), (4767 as i32), ((b"FATAL: device ops NULL\0".as_ptr()) as *const u8));
 };
                    rc = ((6 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                if (((*(link_info)).version) == ((((1 as i32)) as u32))) {
                    (*(dev)).dev_hdl = (*((((&raw mut (((*(link_info)).u).link_info_v1).dev_hdls)) as *mut i32)).wrapping_offset((i) as isize));
                } else {
                    if (((*(link_info)).version) == ((((2 as i32)) as u32))) {
                        (*(dev)).dev_hdl = (*((((&raw mut (((*(link_info)).u).link_info_v2).dev_hdls)) as *mut i32)).wrapping_offset((i) as isize));
                    }
                }
                (*(dev)).parent = ((link) as *mut core::ffi::c_void);
                ((*(dev)).dev_info).dev_hdl = (*(dev)).dev_hdl;
                rc = (((*((*(dev)).ops)).get_dev_info).unwrap_unchecked())((((&raw mut (*(dev)).dev_info)) as *mut cam_req_mgr_device_info));
                trace_cam_req_mgr_connect_device(link, (((&raw mut (*(dev)).dev_info)) as *mut cam_req_mgr_device_info));
                if (((*(link_info)).version) == ((((1 as i32)) as u32))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_setup_link_info\0".as_ptr()) as *const u8), (4786 as i32), ((b"%x: connected: %s, id %d, delay %d, trigger %x\0".as_ptr()) as *const u8), (((*(link_info)).u).link_info_v1).session_hdl, (((&raw mut ((*(dev)).dev_info).name)) as *mut u8), ((*(dev)).dev_info).dev_id, ((*(dev)).dev_info).p_delay, ((*(dev)).dev_info).trigger);
 };
}
 };
                } else {
                    if (((*(link_info)).version) == ((((2 as i32)) as u32))) {
                        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_setup_link_info\0".as_ptr()) as *const u8), (4793 as i32), ((b"%x: connected: %s, id %d, delay %d, trigger %x\0".as_ptr()) as *const u8), (((*(link_info)).u).link_info_v2).session_hdl, (((&raw mut ((*(dev)).dev_info).name)) as *mut u8), ((*(dev)).dev_info).dev_id, ((*(dev)).dev_info).p_delay, ((*(dev)).dev_info).trigger);
 };
}
 };
                    }
                }
                if ((((((rc) < ((0 as i32)))) || (((((*(dev)).dev_info).p_delay) >= ((((3 as i32)) as u32)))))) || (((((*(dev)).dev_info).p_delay) < ((0 as u32))))) {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_setup_link_info\0".as_ptr()) as *const u8), (4799 as i32), ((b"get device info failed\0".as_ptr()) as *const u8));
 };
                    break '__lbl_error;
                } else {
                    if ((((((*(dev)).dev_info).m_delay) >= ((((3 as i32)) as u32)))) || (((((*(dev)).dev_info).m_delay) < ((0 as u32))))) {
                        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_setup_link_info\0".as_ptr()) as *const u8), (4805 as i32), ((b"get mode switch info failed\0".as_ptr()) as *const u8));
 };
                        break '__lbl_error;
                    } else {
                        if (((*(link_info)).version) == ((((1 as i32)) as u32))) {
                            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_setup_link_info\0".as_ptr()) as *const u8), (4812 as i32), ((b"%x: connected: %s, delay %d\0".as_ptr()) as *const u8), (((*(link_info)).u).link_info_v1).session_hdl, (((&raw mut ((*(dev)).dev_info).name)) as *mut u8), ((*(dev)).dev_info).p_delay);
 };
}
 };
                        } else {
                            if (((*(link_info)).version) == ((((2 as i32)) as u32))) {
                                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_setup_link_info\0".as_ptr()) as *const u8), (4818 as i32), ((b"%x: connected: %s, delay %d\0".as_ptr()) as *const u8), (((*(link_info)).u).link_info_v2).session_hdl, (((&raw mut ((*(dev)).dev_info).name)) as *mut u8), ((*(dev)).dev_info).p_delay);
 };
}
 };
                            }
                        }
                        if ((((*(dev)).dev_info).p_delay) > (max_delay)) {
                            max_delay = ((*(dev)).dev_info).p_delay;
                        }
                        if ((((*(dev)).dev_info).m_delay) > (max_modeswitch)) {
                            max_modeswitch = ((*(dev)).dev_info).m_delay;
                        }
                    }
                }
                if ((*(dev)).dev_info).trigger_on {
                    { let __old = num_trigger_devices; let __nv = (__old).wrapping_add(1); num_trigger_devices = __nv; __old };
                }
                if ((*(dev)).dev_info).resume_sync_on {
                    { let __lp = ((&raw mut (*(link)).resume_sync_dev_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((((*(dev)).dev_info).dev_id) as u32))) as u32))); *__lp = __nv; __nv };
                }
            }
        }
        if ((num_trigger_devices) > ((((2 as i32)) as u32))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_setup_link_info\0".as_ptr()) as *const u8), (4837 as i32), ((b"Unsupported number of trigger devices %u\0".as_ptr()) as *const u8), num_trigger_devices);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (link_data).link_enable = (1 as i32);
        (link_data).link_hdl = (*(link)).link_hdl;
        (link_data).crm_cb = (((&raw mut (cam_req_mgr_ops))) as *mut cam_req_mgr_crm_cb);
        (link_data).max_delay = max_delay;
        (link_data).mode_switch_max_delay = max_modeswitch;
        if ((num_trigger_devices) == ((((2 as i32)) as u32))) {
            (*(link)).dual_trigger = ((1 as i32)) != 0;
        }
        num_trigger_devices = (0 as u32);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_devices))) { break '__kf_loop_2; }
                dev = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
                (link_data).dev_hdl = (*(dev)).dev_hdl;
                if ((((((*(link)).pd_mask) as u64)) & ((((1 as u64)) << ((((*(dev)).dev_info).p_delay) as u32))))) != 0 {
                    pd_tbl = __cam_req_mgr_find_pd_tbl(((*(link)).req).l_tbl, ((((*(dev)).dev_info).p_delay) as i32));
                    if (!(!(pd_tbl).is_null())) {
                        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_setup_link_info\0".as_ptr()) as *const u8), (4864 as i32), ((b"pd %d tbl not found\0".as_ptr()) as *const u8), ((*(dev)).dev_info).p_delay);
 };
                        rc = ((6 as i32)).wrapping_neg();
                        break '__lbl_error;
                    }
                } else {
                    pd_tbl = __cam_req_mgr_create_pd_tbl(((((*(dev)).dev_info).p_delay) as i32));
                    if ((pd_tbl) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl))) {
                        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_setup_link_info\0".as_ptr()) as *const u8), (4872 as i32), ((b"create new pd tbl failed\0".as_ptr()) as *const u8));
 };
                        rc = ((6 as i32)).wrapping_neg();
                        break '__lbl_error;
                    }
                    (*(pd_tbl)).pd = ((((*(dev)).dev_info).p_delay) as i32);
                    { let __lp = ((&raw mut (*(link)).pd_mask)) as *mut i32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((*(pd_tbl)).pd) as u32))) as i32))); *__lp = __nv; __nv };
                    __cam_req_mgr_add_tbl_to_link((((&raw mut ((*(link)).req).l_tbl)) as *mut *mut cam_req_mgr_req_tbl), pd_tbl);
                }
                (*(dev)).dev_bit = (({ let __lp = ((&raw mut (*(pd_tbl)).dev_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as i64);
                (*(dev)).pd_tbl = pd_tbl;
                { let __lp = ((&raw mut (*(pd_tbl)).dev_mask)) as *mut i32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((*(dev)).dev_bit) as u32))) as i32))); *__lp = __nv; __nv };
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"__cam_req_mgr_setup_link_info\0".as_ptr()) as *const u8), (4889 as i32), ((b"dev_bit %u name %s pd %u mask %d\0".as_ptr()) as *const u8), (*(dev)).dev_bit, (((&raw mut ((*(dev)).dev_info).name)) as *mut u8), (*(pd_tbl)).pd, (*(pd_tbl)).dev_mask);
 };
}
 };
                (link_data).trigger_id = ((1 as i32)).wrapping_neg();
                if (((((((*(dev)).dev_info).trigger_on) as i32)) != 0) && (((((*(link)).dual_trigger) as i32)) != 0)) {
                    (link_data).trigger_id = ((num_trigger_devices) as i32);
                    { let __old = num_trigger_devices; let __nv = (__old).wrapping_add(1); num_trigger_devices = __nv; __old };
                }
                (((*((*(dev)).ops)).link_setup).unwrap_unchecked())((((&raw mut (link_data))) as *mut cam_req_mgr_core_dev_link_setup));
                if ((((*(dev)).dev_info).p_delay) > ((*(link)).max_delay)) {
                    (*(link)).max_delay = ((*(dev)).dev_info).p_delay;
                }
                if ((((*(dev)).dev_info).p_delay) < ((*(link)).min_delay)) {
                    (*(link)).min_delay = ((*(dev)).dev_info).p_delay;
                }
                if ((((*(dev)).dev_info).m_delay) > ((*(link)).max_mswitch_delay)) {
                    (*(link)).max_mswitch_delay = ((*(dev)).dev_info).m_delay;
                }
                if ((((*(dev)).dev_info).m_delay) < ((*(link)).min_mswitch_delay)) {
                    (*(link)).min_mswitch_delay = ((*(dev)).dev_info).m_delay;
                }
            }
        }
        (*(link)).num_devs = num_devices;
        __cam_req_mgr_tbl_set_id(((*(link)).req).l_tbl, (((&raw mut (*(link)).req)) as *mut cam_req_mgr_req_data));
        __cam_req_mgr_tbl_set_all_skip_cnt((((&raw mut ((*(link)).req).l_tbl)) as *mut *mut cam_req_mgr_req_tbl));
        return (0 as i32);
    } // label: error
    __cam_req_mgr_destroy_link_info(link);
    return rc;
    0 as i32
}

// source line 4928
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_create_session(mut ses_info: *mut cam_req_mgr_session_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut session_hdl: i32 = 0 as i32;
    let mut cam_session: *mut cam_req_mgr_core_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_end: {
        rc = (0 as i32);
        cam_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
        if (!(!(ses_info).is_null())) {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_create_session\0".as_ptr()) as *const u8), (4936 as i32), ((b"NULL session info pointer\0".as_ptr()) as *const u8));
 };
}
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
        cam_session = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((88u64), (3264 as u32), ((b"cam_req_mgr_create_session\0".as_ptr()) as *const u8), (4941 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((88u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((88u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_req_mgr_core_session);
        if (!(!(cam_session).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        session_hdl = cam_create_session_hdl(((cam_session) as *mut core::ffi::c_void));
        if ((session_hdl) < ((0 as i32))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_create_session\0".as_ptr()) as *const u8), (4950 as i32), ((b"unable to create session_hdl = %x\0".as_ptr()) as *const u8), session_hdl);
 };
            rc = session_hdl;
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cam_session) as *const core::ffi::c_void)); } } else { { kvfree(((cam_session) as *const core::ffi::c_void)); } });
            break '__lbl_end;
        }
        (*(ses_info)).session_hdl = session_hdl;
        {
            __mutex_init((((&raw mut (*(cam_session)).lock)) as *mut mutex), ((b"&cam_session->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_create_session\0".as_ptr()) as *const u8), (4959 as i32), ((b"LOCK_DBG session lock %pK hdl 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(cam_session)).lock)) as *mut mutex), session_hdl);
 };
}
 };
        mutex_lock((((&raw mut (*(cam_session)).lock)) as *mut mutex));
        (*(cam_session)).session_hdl = session_hdl;
        (*(cam_session)).num_links = (0 as u32);
        (*(cam_session)).sync_mode = (0 as i32);
        list_add((((&raw mut (*(cam_session)).entry)) as *mut list_head), (((&raw mut (*(g_crm_core_dev)).session_head)) as *mut list_head));
        mutex_unlock((((&raw mut (*(cam_session)).lock)) as *mut mutex));
    } // label: end
    mutex_unlock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
    if ((((debug_tool) != ((0 as u32)))) && (((debug_tool_init_count) == ((0 as i32))))) {
        cam_init_message_buffer();
        debug_tool_init_count = (1 as i32);
    } else {
        if ((((debug_tool) == ((0 as u32)))) && (((debug_tool_init_count) != ((0 as i32))))) {
            cam_deinit_message_buffer();
            debug_tool_init_count = (0 as i32);
        }
    }
    return rc;
    0 as i32
}

// source line 4995
unsafe extern "C" fn __cam_req_mgr_unlink(mut session: *mut cam_req_mgr_core_session, mut link: *mut cam_req_mgr_core_link) -> i32 {
    let mut rc: i32 = 0 as i32;
    spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
    (*(link)).state = (((1 as i32)) as u32);
    spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
    if (!((*(link)).is_shutdown)) {
        mutex_lock((((&raw mut ((*(link)).req).lock)) as *mut mutex));
        rc = __cam_req_mgr_disconnect_link(link);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"__cam_req_mgr_unlink\0".as_ptr()) as *const u8), (5011 as i32), ((b"Unlink for all devices was not successful\0".as_ptr()) as *const u8));
 };
        }
        mutex_unlock((((&raw mut ((*(link)).req).lock)) as *mut mutex));
    }
    mutex_lock((((&raw mut (*(link)).lock)) as *mut mutex));
    spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
    crm_timer_exit((((&raw mut (*(link)).watchdog)) as *mut *mut cam_req_mgr_timer));
    spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
    mutex_unlock((((&raw mut (*(session)).lock)) as *mut mutex));
    cam_req_mgr_workq_destroy((((&raw mut (*(link)).workq)) as *mut *mut cam_req_mgr_core_workq));
    mutex_lock((((&raw mut (*(session)).lock)) as *mut mutex));
    __cam_req_mgr_destroy_link_info(link);
    __cam_req_mgr_destroy_subdev((((&raw mut (*(link)).l_dev)) as *mut *mut cam_req_mgr_connected_device));
    rc = cam_destroy_link_hdl((*(link)).link_hdl);
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"__cam_req_mgr_unlink\0".as_ptr()) as *const u8), (5036 as i32), ((b"error destroying link hdl %x rc %d\0".as_ptr()) as *const u8), (*(link)).link_hdl, rc);
 };
    } else {
        (*(link)).link_hdl = ((1 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(link)).lock)) as *mut mutex));
    return rc;
}

// source line 5044
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_destroy_session(mut ses_info: *mut cam_req_mgr_session_info, mut is_shutdown: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut cam_session: *mut cam_req_mgr_core_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    '__lbl_end: {
        cam_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
        if (!(!(ses_info).is_null())) {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_destroy_session\0".as_ptr()) as *const u8), (5054 as i32), ((b"NULL session info pointer\0".as_ptr()) as *const u8));
 };
}
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
        cam_session = cam_get_session_priv((*(ses_info)).session_hdl);
        if (((!(!(cam_session).is_null()))) || ((((*(cam_session)).session_hdl) != ((*(ses_info)).session_hdl)))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_destroy_session\0".as_ptr()) as *const u8), (5063 as i32), ((b"session: %s, ses_info->ses_hdl:%x, session->ses_hdl:%x\0".as_ptr()) as *const u8), (if !(cam_session).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (*(ses_info)).session_hdl, (if (!(!(cam_session).is_null())) { (0 as i32) } else { (*(cam_session)).session_hdl }));
 };
            rc = ((2 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        mutex_lock((((&raw mut (*(cam_session)).lock)) as *mut mutex));
        if ((*(cam_session)).num_links) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_destroy_session\0".as_ptr()) as *const u8), (5073 as i32), ((b"destroy session %x num_active_links %d\0".as_ptr()) as *const u8), (*(ses_info)).session_hdl, (*(cam_session)).num_links);
 };
}
 };
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                    link = (*((((&raw mut (*(cam_session)).links)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize));
                    if (!(!(link).is_null())) {
                        continue '__kf_loop_1;
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_destroy_session\0".as_ptr()) as *const u8), (5081 as i32), ((b"Unlink link hdl 0x%x\0".as_ptr()) as *const u8), (*(link)).link_hdl);
 };
}
 };
                    (*(link)).is_shutdown = is_shutdown;
                    __cam_req_mgr_unlink(cam_session, link);
                    __cam_req_mgr_free_link(link);
                }
            }
        }
        list_del((((&raw mut (*(cam_session)).entry)) as *mut list_head));
        mutex_unlock((((&raw mut (*(cam_session)).lock)) as *mut mutex));
        mutex_destroy((((&raw mut (*(cam_session)).lock)) as *mut mutex));
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cam_session) as *const core::ffi::c_void)); } } else { { kvfree(((cam_session) as *const core::ffi::c_void)); } });
        rc = cam_destroy_session_hdl((*(ses_info)).session_hdl);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_destroy_session\0".as_ptr()) as *const u8), (5097 as i32), ((b"unable to destroy session_hdl = %x rc %d\0".as_ptr()) as *const u8), (*(ses_info)).session_hdl, rc);
 };
        }
    } // label: end
    mutex_unlock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 5104
unsafe extern "C" fn cam_req_mgr_process_workq_link_worker(mut w: *mut work_struct) {
    cam_req_mgr_process_workq(w);
}

// source line 5109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_link(mut link_info: *mut cam_req_mgr_ver_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut wq_flag: i32 = 0 as i32;
    let mut buf: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut root_dev: cam_create_dev_hdl = core::mem::zeroed::<cam_create_dev_hdl>();
    let mut cam_session: *mut cam_req_mgr_core_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    '__lbl_link_hdl_fail: {
        '__lbl_create_subdev_failed: {
            '__lbl_setup_failed: {
                rc = (0 as i32);
                wq_flag = (0 as i32);
                root_dev = { let mut __init: cam_create_dev_hdl = core::mem::zeroed();
__init.session_hdl = (0 as i32);
__init };
                if (!(!(link_info).is_null())) {
                    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_link\0".as_ptr()) as *const u8), (5119 as i32), ((b"NULL pointer\0".as_ptr()) as *const u8));
 };
}
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if (((((*(link_info)).u).link_info_v1).num_devices) > ((((64 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_link\0".as_ptr()) as *const u8), (5124 as i32), ((b"Invalid num devices %d\0".as_ptr()) as *const u8), (((*(link_info)).u).link_info_v1).num_devices);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                mutex_lock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
                cam_session = cam_get_session_priv((((*(link_info)).u).link_info_v1).session_hdl);
                if (((!(!(cam_session).is_null()))) || ((((*(cam_session)).session_hdl) != ((((*(link_info)).u).link_info_v1).session_hdl)))) {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_link\0".as_ptr()) as *const u8), (5135 as i32), ((b"session: %s, link_info->ses_hdl:%x, session->ses_hdl:%x\0".as_ptr()) as *const u8), (if !(cam_session).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (((*(link_info)).u).link_info_v1).session_hdl, (if (!(!(cam_session).is_null())) { (0 as i32) } else { (*(cam_session)).session_hdl }));
 };
                    mutex_unlock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
                    return ((22 as i32)).wrapping_neg();
                }
                link = __cam_req_mgr_reserve_link(cam_session);
                if (!(!(link).is_null())) {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_link\0".as_ptr()) as *const u8), (5143 as i32), ((b"failed to reserve new link\0".as_ptr()) as *const u8));
 };
                    mutex_unlock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
                    return ((22 as i32)).wrapping_neg();
                }
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_link\0".as_ptr()) as *const u8), (5147 as i32), ((b"link reserved %pK %x\0".as_ptr()) as *const u8), link, (*(link)).link_hdl);
 };
}
 };
                (root_dev).session_hdl = (((*(link_info)).u).link_info_v1).session_hdl;
                (root_dev).r#priv = ((link) as *mut core::ffi::c_void);
                (root_dev).dev_id = (((4 as i32)) as u64);
                mutex_lock((((&raw mut (*(link)).lock)) as *mut mutex));
                (*(link)).link_hdl = cam_create_link_hdl((((&raw mut (root_dev))) as *mut cam_create_dev_hdl));
                if (((*(link)).link_hdl) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_link\0".as_ptr()) as *const u8), (5158 as i32), ((b"Insufficient memory to create new device handle\0".as_ptr()) as *const u8));
 };
                    rc = (*(link)).link_hdl;
                    break '__lbl_link_hdl_fail;
                }
                (((*(link_info)).u).link_info_v1).link_hdl = (*(link)).link_hdl;
                (*(link)).last_flush_id = (0 as i64);
                rc = __cam_req_mgr_create_subdevs((((&raw mut (*(link)).l_dev)) as *mut *mut cam_req_mgr_connected_device), (((((*(link_info)).u).link_info_v1).num_devices) as i32));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_link\0".as_ptr()) as *const u8), (5170 as i32), ((b"Insufficient memory to create new crm subdevs\0".as_ptr()) as *const u8));
 };
                    break '__lbl_create_subdev_failed;
                }
                rc = __cam_req_mgr_setup_link_info(link, link_info);
                if ((rc) < ((0 as i32))) {
                    break '__lbl_setup_failed;
                }
                spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                (*(link)).state = (((2 as i32)) as u32);
                spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                snprintf((((&raw mut (buf))) as *mut u8), (128u64), ((b"%x-%x\0".as_ptr()) as *const u8), (((*(link_info)).u).link_info_v1).session_hdl, (*(link)).link_hdl);
                wq_flag = (3 as i32);
                rc = cam_req_mgr_workq_create((((&raw mut (buf))) as *mut u8), (60 as i32), (((&raw mut (*(link)).workq)) as *mut *mut cam_req_mgr_core_workq), (0 as u32), wq_flag, Some(cam_req_mgr_process_workq_link_worker));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_link\0".as_ptr()) as *const u8), (5191 as i32), ((b"FATAL: unable to create worker\0".as_ptr()) as *const u8));
 };
                    __cam_req_mgr_destroy_link_info(link);
                    break '__lbl_setup_failed;
                }
                rc = __cam_req_mgr_setup_payload((*(link)).workq);
                if ((rc) < ((0 as i32))) {
                    __cam_req_mgr_destroy_link_info(link);
                    cam_req_mgr_workq_destroy((((&raw mut (*(link)).workq)) as *mut *mut cam_req_mgr_core_workq));
                    break '__lbl_setup_failed;
                }
                mutex_unlock((((&raw mut (*(link)).lock)) as *mut mutex));
                mutex_unlock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
                return rc;
            } // label: setup_failed
            __cam_req_mgr_destroy_subdev((((&raw mut (*(link)).l_dev)) as *mut *mut cam_req_mgr_connected_device));
        } // label: create_subdev_failed
        cam_destroy_link_hdl((*(link)).link_hdl);
        (((*(link_info)).u).link_info_v1).link_hdl = ((1 as i32)).wrapping_neg();
    } // label: link_hdl_fail
    mutex_unlock((((&raw mut (*(link)).lock)) as *mut mutex));
    __cam_req_mgr_unreserve_link(cam_session, link);
    mutex_unlock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 5219
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_link_v2(mut link_info: *mut cam_req_mgr_ver_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut wq_flag: i32 = 0 as i32;
    let mut buf: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut root_dev: cam_create_dev_hdl = core::mem::zeroed::<cam_create_dev_hdl>();
    let mut cam_session: *mut cam_req_mgr_core_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    '__lbl_link_hdl_fail: {
        '__lbl_create_subdev_failed: {
            '__lbl_setup_failed: {
                rc = (0 as i32);
                wq_flag = (0 as i32);
                root_dev = { let mut __init: cam_create_dev_hdl = core::mem::zeroed();
__init.session_hdl = (0 as i32);
__init };
                if (!(!(link_info).is_null())) {
                    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_link_v2\0".as_ptr()) as *const u8), (5229 as i32), ((b"NULL pointer\0".as_ptr()) as *const u8));
 };
}
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if (((((*(link_info)).u).link_info_v2).num_devices) > ((((256 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_link_v2\0".as_ptr()) as *const u8), (5235 as i32), ((b"Invalid num devices %d\0".as_ptr()) as *const u8), (((*(link_info)).u).link_info_v2).num_devices);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                mutex_lock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
                cam_session = cam_get_session_priv((((*(link_info)).u).link_info_v2).session_hdl);
                if (((!(!(cam_session).is_null()))) || ((((*(cam_session)).session_hdl) != ((((*(link_info)).u).link_info_v2).session_hdl)))) {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_link_v2\0".as_ptr()) as *const u8), (5246 as i32), ((b"session: %s, link_info->ses_hdl:%x, session->ses_hdl:%x\0".as_ptr()) as *const u8), (if !(cam_session).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (((*(link_info)).u).link_info_v2).session_hdl, (if (!(!(cam_session).is_null())) { (0 as i32) } else { (*(cam_session)).session_hdl }));
 };
                    mutex_unlock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
                    return ((22 as i32)).wrapping_neg();
                }
                link = __cam_req_mgr_reserve_link(cam_session);
                if (!(!(link).is_null())) {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_link_v2\0".as_ptr()) as *const u8), (5254 as i32), ((b"failed to reserve new link\0".as_ptr()) as *const u8));
 };
                    mutex_unlock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
                    return ((22 as i32)).wrapping_neg();
                }
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_link_v2\0".as_ptr()) as *const u8), (5258 as i32), ((b"link reserved %pK %x\0".as_ptr()) as *const u8), link, (*(link)).link_hdl);
 };
}
 };
                (root_dev).session_hdl = (((*(link_info)).u).link_info_v2).session_hdl;
                (root_dev).r#priv = ((link) as *mut core::ffi::c_void);
                (root_dev).dev_id = (((4 as i32)) as u64);
                mutex_lock((((&raw mut (*(link)).lock)) as *mut mutex));
                (*(link)).link_hdl = cam_create_link_hdl((((&raw mut (root_dev))) as *mut cam_create_dev_hdl));
                if (((*(link)).link_hdl) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_link_v2\0".as_ptr()) as *const u8), (5269 as i32), ((b"Insufficient memory to create new device handle\0".as_ptr()) as *const u8));
 };
                    rc = (*(link)).link_hdl;
                    break '__lbl_link_hdl_fail;
                }
                (((*(link_info)).u).link_info_v2).link_hdl = (*(link)).link_hdl;
                (*(link)).last_flush_id = (0 as i64);
                rc = __cam_req_mgr_create_subdevs((((&raw mut (*(link)).l_dev)) as *mut *mut cam_req_mgr_connected_device), (((((*(link_info)).u).link_info_v2).num_devices) as i32));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_link_v2\0".as_ptr()) as *const u8), (5281 as i32), ((b"Insufficient memory to create new crm subdevs\0".as_ptr()) as *const u8));
 };
                    break '__lbl_create_subdev_failed;
                }
                rc = __cam_req_mgr_setup_link_info(link, link_info);
                if ((rc) < ((0 as i32))) {
                    break '__lbl_setup_failed;
                }
                spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                (*(link)).state = (((2 as i32)) as u32);
                spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                snprintf((((&raw mut (buf))) as *mut u8), (128u64), ((b"%x-%x\0".as_ptr()) as *const u8), (((*(link_info)).u).link_info_v2).session_hdl, (*(link)).link_hdl);
                wq_flag = (3 as i32);
                rc = cam_req_mgr_workq_create((((&raw mut (buf))) as *mut u8), (60 as i32), (((&raw mut (*(link)).workq)) as *mut *mut cam_req_mgr_core_workq), (0 as u32), wq_flag, Some(cam_req_mgr_process_workq_link_worker));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_link_v2\0".as_ptr()) as *const u8), (5302 as i32), ((b"FATAL: unable to create worker\0".as_ptr()) as *const u8));
 };
                    __cam_req_mgr_destroy_link_info(link);
                    break '__lbl_setup_failed;
                }
                rc = __cam_req_mgr_setup_payload((*(link)).workq);
                if ((rc) < ((0 as i32))) {
                    __cam_req_mgr_destroy_link_info(link);
                    cam_req_mgr_workq_destroy((((&raw mut (*(link)).workq)) as *mut *mut cam_req_mgr_core_workq));
                    break '__lbl_setup_failed;
                }
                (*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
                (*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (0 as u32);
                (*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
                (*((((((((&raw mut (*(link)).trigger_cnt)) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (0 as u32);
                mutex_unlock((((&raw mut (*(link)).lock)) as *mut mutex));
                mutex_unlock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
                return rc;
            } // label: setup_failed
            __cam_req_mgr_destroy_subdev((((&raw mut (*(link)).l_dev)) as *mut *mut cam_req_mgr_connected_device));
        } // label: create_subdev_failed
        cam_destroy_link_hdl((*(link)).link_hdl);
        (((*(link_info)).u).link_info_v2).link_hdl = ((1 as i32)).wrapping_neg();
    } // label: link_hdl_fail
    mutex_unlock((((&raw mut (*(link)).lock)) as *mut mutex));
    __cam_req_mgr_unreserve_link(cam_session, link);
    mutex_unlock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 5336
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_unlink(mut unlink_info: *mut cam_req_mgr_unlink_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut cam_session: *mut cam_req_mgr_core_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    '__lbl_done: {
        rc = (0 as i32);
        if (!(!(unlink_info).is_null())) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_unlink\0".as_ptr()) as *const u8), (5343 as i32), ((b"NULL pointer\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_unlink\0".as_ptr()) as *const u8), (5348 as i32), ((b"link_hdl %x\0".as_ptr()) as *const u8), (*(unlink_info)).link_hdl);
 };
}
 };
        cam_session = cam_get_session_priv((*(unlink_info)).session_hdl);
        if (((!(!(cam_session).is_null()))) || ((((*(cam_session)).session_hdl) != ((*(unlink_info)).session_hdl)))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_unlink\0".as_ptr()) as *const u8), (5355 as i32), ((b"session: %s, unlink_info->ses_hdl:%x, cam_session->ses_hdl:%x\0".as_ptr()) as *const u8), (if !(cam_session).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (*(unlink_info)).session_hdl, (if (!(!(cam_session).is_null())) { (0 as i32) } else { (*(cam_session)).session_hdl }));
 };
            mutex_unlock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        }
        link = cam_get_link_priv((*(unlink_info)).link_hdl);
        if (((!(!(link).is_null()))) || ((((*(link)).link_hdl) != ((*(unlink_info)).link_hdl)))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_unlink\0".as_ptr()) as *const u8), (5365 as i32), ((b"link: %s, unlink_info->link_hdl:%x, link->link_hdl:%x\0".as_ptr()) as *const u8), (if !(link).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (*(unlink_info)).link_hdl, (if (!(!(link).is_null())) { (0 as i32) } else { (*(link)).link_hdl }));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        mutex_lock((((&raw mut (*(cam_session)).lock)) as *mut mutex));
        rc = __cam_req_mgr_unlink(cam_session, link);
        mutex_unlock((((&raw mut (*(cam_session)).lock)) as *mut mutex));
        __cam_req_mgr_unreserve_link(cam_session, link);
    } // label: done
    mutex_unlock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 5381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_schedule_request(mut sched_req: *mut cam_req_mgr_sched_request) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    let mut session: *mut cam_req_mgr_core_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
    let mut sched: cam_req_mgr_core_sched_req = core::mem::zeroed::<cam_req_mgr_core_sched_req>();
    '__lbl_end: {
        rc = (0 as i32);
        link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
        session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
        if (!(!(sched_req).is_null())) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_schedule_request\0".as_ptr()) as *const u8), (5390 as i32), ((b"csl_req is NULL\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
        link = cam_get_link_priv((*(sched_req)).link_hdl);
        if (((!(!(link).is_null()))) || ((((*(link)).link_hdl) != ((*(sched_req)).link_hdl)))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_schedule_request\0".as_ptr()) as *const u8), (5399 as i32), ((b"link: %s, sched_req->link_hdl:%x, link->link_hdl:%x\0".as_ptr()) as *const u8), (if !(link).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (*(sched_req)).link_hdl, (if (!(!(link).is_null())) { (0 as i32) } else { (*(link)).link_hdl }));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        mutex_lock((((&raw mut (*(link)).lock)) as *mut mutex));
        session = (((*(link)).parent) as *mut cam_req_mgr_core_session);
        if (!(!(session).is_null())) {
            { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_schedule_request\0".as_ptr()) as *const u8), (5407 as i32), ((b"session ptr NULL %x\0".as_ptr()) as *const u8), (*(sched_req)).link_hdl);
 };
            mutex_unlock((((&raw mut (*(link)).lock)) as *mut mutex));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        mutex_unlock((((&raw mut (*(link)).lock)) as *mut mutex));
        if (((*(sched_req)).req_id) <= ((*(link)).last_flush_id)) {
            { cam_print_log((3 as i32), (4 as i32), (3 as i32), ((b"cam_req_mgr_schedule_request\0".as_ptr()) as *const u8), (5417 as i32), ((b"request %lld is flushed, last_flush_id to flush %d\0".as_ptr()) as *const u8), (*(sched_req)).req_id, (*(link)).last_flush_id);
 };
            rc = ((53 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((*(sched_req)).req_id) > ((*(link)).last_flush_id)) {
            (*(link)).last_flush_id = (0 as i64);
        }
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_schedule_request\0".as_ptr()) as *const u8), (5426 as i32), ((b"link 0x%x req %lld, sync_mode %d\0".as_ptr()) as *const u8), (*(sched_req)).link_hdl, (*(sched_req)).req_id, (*(sched_req)).sync_mode);
 };
}
 };
        memset((((((&raw mut (sched))) as *mut cam_req_mgr_core_sched_req)) as *mut core::ffi::c_void), (0 as i32), (72u64));
        (sched).req_id = (*(sched_req)).req_id;
        (sched).sync_mode = (*(sched_req)).sync_mode;
        (sched).link_hdl = (*(sched_req)).link_hdl;
        (sched).additional_timeout = (*(sched_req)).additional_timeout;
        if (((*(session)).force_err_recovery) == ((0 as i32))) {
            (sched).bubble_enable = (*(sched_req)).bubble_enable;
        } else {
            (sched).bubble_enable = (if (((*(session)).force_err_recovery) == ((1 as i32))) { (1 as i32) } else { (0 as i32) });
        }
        rc = cam_req_mgr_process_sched_req(((link) as *mut core::ffi::c_void), (((((&raw mut (sched))) as *mut cam_req_mgr_core_sched_req)) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_req_mgr_schedule_request\0".as_ptr()) as *const u8), (5444 as i32), ((b"Open req %lld on link 0x%x with sync_mode %d\0".as_ptr()) as *const u8), (*(sched_req)).req_id, (*(sched_req)).link_hdl, (*(sched_req)).sync_mode);
 };
}
 };
    } // label: end
    mutex_unlock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 5450
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_schedule_request_v2(mut sched_req: *mut cam_req_mgr_sched_request_v2) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    let mut session: *mut cam_req_mgr_core_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
    let mut sched: cam_req_mgr_core_sched_req = core::mem::zeroed::<cam_req_mgr_core_sched_req>();
    let mut sync_links: [*mut cam_req_mgr_core_link; 4] = core::mem::zeroed::<[*mut cam_req_mgr_core_link; 4]>();
    let mut __UNIQUE_ID_x__741: i32 = 0 as i32;
    let mut __UNIQUE_ID_y__742: i32 = 0 as i32;
    '__lbl_end: {
        i = (0 as i32);
        rc = (0 as i32);
        link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
        session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
        mutex_lock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
        link = cam_get_link_priv((*(sched_req)).link_hdl);
        if (((!(!(link).is_null()))) || ((((*(link)).link_hdl) != ((*(sched_req)).link_hdl)))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_schedule_request_v2\0".as_ptr()) as *const u8), (5465 as i32), ((b"link: %s, sched_req->link_hdl:%x, link->link_hdl:%x\0".as_ptr()) as *const u8), (if !(link).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (*(sched_req)).link_hdl, (if (!(!(link).is_null())) { (0 as i32) } else { (*(link)).link_hdl }));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        mutex_lock((((&raw mut (*(link)).lock)) as *mut mutex));
        session = (((*(link)).parent) as *mut cam_req_mgr_core_session);
        if (!(!(session).is_null())) {
            { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_schedule_request_v2\0".as_ptr()) as *const u8), (5473 as i32), ((b"session ptr NULL %x\0".as_ptr()) as *const u8), (*(sched_req)).link_hdl);
 };
            mutex_unlock((((&raw mut (*(link)).lock)) as *mut mutex));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        mutex_unlock((((&raw mut (*(link)).lock)) as *mut mutex));
        if (((*(sched_req)).req_id) <= ((*(link)).last_flush_id)) {
            { cam_print_log((3 as i32), (4 as i32), (3 as i32), ((b"cam_req_mgr_schedule_request_v2\0".as_ptr()) as *const u8), (5483 as i32), ((b"request %lld is flushed, last_flush_id to flush %d\0".as_ptr()) as *const u8), (*(sched_req)).req_id, (*(link)).last_flush_id);
 };
            rc = ((53 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((*(sched_req)).req_id) > ((*(link)).last_flush_id)) {
            (*(link)).last_flush_id = (0 as i64);
        }
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_schedule_request_v2\0".as_ptr()) as *const u8), (5493 as i32), ((b"link 0x%x req %lld, sync_mode %d num_links %d\0".as_ptr()) as *const u8), (*(sched_req)).link_hdl, (*(sched_req)).req_id, (*(sched_req)).sync_mode, (*(sched_req)).num_links);
 };
}
 };
        memset((((((&raw mut (sched))) as *mut cam_req_mgr_core_sched_req)) as *mut core::ffi::c_void), (0 as i32), (72u64));
        (sched).req_id = (*(sched_req)).req_id;
        (sched).sync_mode = (*(sched_req)).sync_mode;
        (sched).link_hdl = (*(sched_req)).link_hdl;
        (sched).additional_timeout = (*(sched_req)).additional_timeout;
        (sched).num_valid_params = (*(sched_req)).num_valid_params;
        (sched).param_mask = (*(sched_req)).param_mask;
        (sched).params = (((&raw mut (*(sched_req)).params)) as *mut i32);
        if (((*(session)).force_err_recovery) == ((0 as i32))) {
            (sched).bubble_enable = (*(sched_req)).bubble_enable;
        } else {
            (sched).bubble_enable = (if (((*(session)).force_err_recovery) == ((1 as i32))) { (1 as i32) } else { (0 as i32) });
        }
        if (((*(sched_req)).sync_mode) == ((1 as i32))) {
            if (((((*(sched_req)).num_links) <= ((0 as i32)))) || ((((*(sched_req)).num_links) > ({ let mut __UNIQUE_ID_x__741: i32 = (4 as i32);
let mut __UNIQUE_ID_y__742: i32 = (2 as i32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__741) < (__UNIQUE_ID_y__742)) { __UNIQUE_ID_x__741 } else { __UNIQUE_ID_y__742 }) })))) {
                { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_schedule_request_v2\0".as_ptr()) as *const u8), (5517 as i32), ((b"link:0x%x req:%lld invalid num_links:%d\0".as_ptr()) as *const u8), (*(link)).link_hdl, (*(sched_req)).req_id, (*(sched_req)).num_links);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(sched_req)).num_links))) { break '__kf_loop_1; }
                    if (!(((*((((&raw mut (*(sched_req)).link_hdls)) as *mut i32)).wrapping_offset((i) as isize))) != 0)) {
                        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_schedule_request_v2\0".as_ptr()) as *const u8), (5524 as i32), ((b"link handle %d in sched_req is null\0".as_ptr()) as *const u8), i);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    (*((((&raw mut (sync_links))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)) = cam_get_link_priv((*((((&raw mut (*(sched_req)).link_hdls)) as *mut i32)).wrapping_offset((i) as isize)));
                    if (((!(!((*((((&raw mut (sync_links))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))).is_null()))) || ((((*((*((((&raw mut (sync_links))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).link_hdl) != ((*((((&raw mut (*(sched_req)).link_hdls)) as *mut i32)).wrapping_offset((i) as isize)))))) {
                        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_schedule_request_v2\0".as_ptr()) as *const u8), (5537 as i32), ((b"Invalid sync link, sync link[%d]: %s sched_req->link_hdl: %x sync_links->link_hdl: 0x%x\0".as_ptr()) as *const u8), i, (if !((*((((&raw mut (sync_links))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (*((((&raw mut (*(sched_req)).link_hdls)) as *mut i32)).wrapping_offset((i) as isize)), (if (!(!((*((((&raw mut (sync_links))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))).is_null())) { (0 as i32) } else { (*((*((((&raw mut (sync_links))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).link_hdl }));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                }
            }
            (sched).num_links = (*(sched_req)).num_links;
            (sched).link_hdls = (((&raw mut (*(sched_req)).link_hdls)) as *mut i32);
        } else {
            (sched).num_links = (0 as i32);
        }
        rc = cam_req_mgr_process_sched_req(((link) as *mut core::ffi::c_void), (((((&raw mut (sched))) as *mut cam_req_mgr_core_sched_req)) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_req_mgr_schedule_request_v2\0".as_ptr()) as *const u8), (5550 as i32), ((b"Open req %lld on link 0x%x with sync_mode %d\0".as_ptr()) as *const u8), (*(sched_req)).req_id, (*(sched_req)).link_hdl, (*(sched_req)).sync_mode);
 };
}
 };
    } // label: end
    mutex_unlock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 5556
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_schedule_request_v3(mut sched_req: *mut cam_req_mgr_sched_request_v3) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    let mut session: *mut cam_req_mgr_core_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
    let mut sched: cam_req_mgr_core_sched_req = core::mem::zeroed::<cam_req_mgr_core_sched_req>();
    let mut sync_links: [*mut cam_req_mgr_core_link; 4] = core::mem::zeroed::<[*mut cam_req_mgr_core_link; 4]>();
    '__lbl_end: {
        i = (0 as i32);
        rc = (0 as i32);
        link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
        session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
        mutex_lock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
        link = cam_get_link_priv((*(sched_req)).link_hdl);
        if (((!(!(link).is_null()))) || ((((*(link)).link_hdl) != ((*(sched_req)).link_hdl)))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_schedule_request_v3\0".as_ptr()) as *const u8), (5572 as i32), ((b"link: %s, sched_req->link_hdl:%x, link->link_hdl:%x\0".as_ptr()) as *const u8), (if !(link).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (*(sched_req)).link_hdl, (if (!(!(link).is_null())) { (0 as i32) } else { (*(link)).link_hdl }));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        mutex_lock((((&raw mut (*(link)).lock)) as *mut mutex));
        session = (((*(link)).parent) as *mut cam_req_mgr_core_session);
        if (!(!(session).is_null())) {
            { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_schedule_request_v3\0".as_ptr()) as *const u8), (5580 as i32), ((b"session ptr NULL %x\0".as_ptr()) as *const u8), (*(sched_req)).link_hdl);
 };
            mutex_unlock((((&raw mut (*(link)).lock)) as *mut mutex));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        mutex_unlock((((&raw mut (*(link)).lock)) as *mut mutex));
        if (((*(sched_req)).req_id) <= ((*(link)).last_flush_id)) {
            { cam_print_log((3 as i32), (4 as i32), (3 as i32), ((b"cam_req_mgr_schedule_request_v3\0".as_ptr()) as *const u8), (5590 as i32), ((b"request %lld is flushed, last_flush_id to flush %d\0".as_ptr()) as *const u8), (*(sched_req)).req_id, (*(link)).last_flush_id);
 };
            rc = ((53 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((*(sched_req)).req_id) > ((*(link)).last_flush_id)) {
            (*(link)).last_flush_id = (0 as i64);
        }
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_schedule_request_v3\0".as_ptr()) as *const u8), (5600 as i32), ((b"link 0x%x req %lld, sync_mode %d num_links %d\0".as_ptr()) as *const u8), (*(sched_req)).link_hdl, (*(sched_req)).req_id, (*(sched_req)).sync_mode, (*(sched_req)).num_links);
 };
}
 };
        memset((((((&raw mut (sched))) as *mut cam_req_mgr_core_sched_req)) as *mut core::ffi::c_void), (0 as i32), (72u64));
        (sched).req_id = (*(sched_req)).req_id;
        (sched).sync_mode = (*(sched_req)).sync_mode;
        (sched).link_hdl = (*(sched_req)).link_hdl;
        (sched).additional_timeout = (*(sched_req)).additional_timeout;
        (sched).num_valid_params = (*(sched_req)).num_valid_params;
        (sched).param_mask = (*(sched_req)).param_mask;
        (sched).params = (((&raw mut (*(sched_req)).params)) as *mut i32);
        if (((*(session)).force_err_recovery) == ((0 as i32))) {
            (sched).bubble_enable = (*(sched_req)).bubble_enable;
        } else {
            (sched).bubble_enable = (if (((*(session)).force_err_recovery) == ((1 as i32))) { (1 as i32) } else { (0 as i32) });
        }
        if (((*(sched_req)).sync_mode) == ((1 as i32))) {
            if (((((*(sched_req)).num_links) <= ((0 as i32)))) || ((((*(sched_req)).num_links) > ((4 as i32))))) {
                { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_schedule_request_v3\0".as_ptr()) as *const u8), (5623 as i32), ((b"link:0x%x req:%lld invalid num_links:%d\0".as_ptr()) as *const u8), (*(link)).link_hdl, (*(sched_req)).req_id, (*(sched_req)).num_links);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(sched_req)).num_links))) { break '__kf_loop_1; }
                    if (!(((*((((&raw mut (*(sched_req)).link_hdls)) as *mut i32)).wrapping_offset((i) as isize))) != 0)) {
                        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_schedule_request_v3\0".as_ptr()) as *const u8), (5630 as i32), ((b"link handle %d in sched_req is null\0".as_ptr()) as *const u8), i);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    (*((((&raw mut (sync_links))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)) = cam_get_link_priv((*((((&raw mut (*(sched_req)).link_hdls)) as *mut i32)).wrapping_offset((i) as isize)));
                    if (((!(!((*((((&raw mut (sync_links))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))).is_null()))) || ((((*((*((((&raw mut (sync_links))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).link_hdl) != ((*((((&raw mut (*(sched_req)).link_hdls)) as *mut i32)).wrapping_offset((i) as isize)))))) {
                        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_schedule_request_v3\0".as_ptr()) as *const u8), (5643 as i32), ((b"Invalid sync link, sync link[%d]: %s sched_req->link_hdl: %x sync_links->link_hdl: 0x%x\0".as_ptr()) as *const u8), i, (if !((*((((&raw mut (sync_links))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (*((((&raw mut (*(sched_req)).link_hdls)) as *mut i32)).wrapping_offset((i) as isize)), (if (!(!((*((((&raw mut (sync_links))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))).is_null())) { (0 as i32) } else { (*((*((((&raw mut (sync_links))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).link_hdl }));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                }
            }
            (sched).num_links = (*(sched_req)).num_links;
            (sched).link_hdls = (((&raw mut (*(sched_req)).link_hdls)) as *mut i32);
        } else {
            (sched).num_links = (0 as i32);
        }
        rc = cam_req_mgr_process_sched_req(((link) as *mut core::ffi::c_void), (((((&raw mut (sched))) as *mut cam_req_mgr_core_sched_req)) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_req_mgr_schedule_request_v3\0".as_ptr()) as *const u8), (5656 as i32), ((b"Open req %lld on link 0x%x with sync_mode %d\0".as_ptr()) as *const u8), (*(sched_req)).req_id, (*(sched_req)).link_hdl, (*(sched_req)).sync_mode);
 };
}
 };
    } // label: end
    mutex_unlock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 5662
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_sync_config(mut sync_info: *mut cam_req_mgr_sync_mode) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut sync_idx: i32 = 0 as i32;
    let mut cam_session: *mut cam_req_mgr_core_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
    let mut link: [*mut cam_req_mgr_core_link; 2] = core::mem::zeroed::<[*mut cam_req_mgr_core_link; 2]>();
    '__lbl_done: {
        rc = (0 as i32);
        sync_idx = (0 as i32);
        if (!(!(sync_info).is_null())) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_sync_config\0".as_ptr()) as *const u8), (5671 as i32), ((b"NULL pointer\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*(sync_info)).num_links) < ((0 as i32)))) || ((((*(sync_info)).num_links) > ((2 as i32))))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_sync_config\0".as_ptr()) as *const u8), (5678 as i32), ((b"Invalid num links %d\0".as_ptr()) as *const u8), (*(sync_info)).num_links);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*(sync_info)).sync_mode) != ((1 as i32)))) && ((((*(sync_info)).sync_mode) != ((0 as i32))))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_sync_config\0".as_ptr()) as *const u8), (5684 as i32), ((b"Invalid sync mode %d\0".as_ptr()) as *const u8), (*(sync_info)).sync_mode);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((!(((*((((&raw mut (*(sync_info)).link_hdls)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) != 0))) || ((!(((*((((&raw mut (*(sync_info)).link_hdls)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) != 0)))) {
            { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_sync_config\0".as_ptr()) as *const u8), (5690 as i32), ((b"Invalid link handles 0x%x 0x%x\0".as_ptr()) as *const u8), (*((((&raw mut (*(sync_info)).link_hdls)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(sync_info)).link_hdls)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)));
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
        cam_session = cam_get_session_priv((*(sync_info)).session_hdl);
        if (((!(!(cam_session).is_null()))) || ((((*(cam_session)).session_hdl) != ((*(sync_info)).session_hdl)))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_sync_config\0".as_ptr()) as *const u8), (5700 as i32), ((b"session: %s, sync_info->session_hdl:%x, session->ses_hdl:%x\0".as_ptr()) as *const u8), (if !(cam_session).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (*(sync_info)).session_hdl, (if (!(!(cam_session).is_null())) { (0 as i32) } else { (*(cam_session)).session_hdl }));
 };
            mutex_unlock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(cam_session)).lock)) as *mut mutex));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(sync_info)).num_links))) { break '__kf_loop_1; }
                if (!(((*((((&raw mut (*(sync_info)).link_hdls)) as *mut i32)).wrapping_offset((i) as isize))) != 0)) {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_sync_config\0".as_ptr()) as *const u8), (5710 as i32), ((b"link handle %d is null\0".as_ptr()) as *const u8), i);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_done;
                }
                (*((((&raw mut (link))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)) = cam_get_link_priv((*((((&raw mut (*(sync_info)).link_hdls)) as *mut i32)).wrapping_offset((i) as isize)));
                if (((!(!((*((((&raw mut (link))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))).is_null()))) || ((((*((*((((&raw mut (link))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).link_hdl) != ((*((((&raw mut (*(sync_info)).link_hdls)) as *mut i32)).wrapping_offset((i) as isize)))))) {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_sync_config\0".as_ptr()) as *const u8), (5719 as i32), ((b"link: %s, sync_info->link_hdl:%x, link->link_hdl:%x\0".as_ptr()) as *const u8), (if !((((&raw mut (link))) as *mut *mut cam_req_mgr_core_link)).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (*((((&raw mut (*(sync_info)).link_hdls)) as *mut i32)).wrapping_offset((i) as isize)), (if (!(!((*((((&raw mut (link))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))).is_null())) { (0 as i32) } else { (*((*((((&raw mut (link))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).link_hdl }));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_done;
                }
                (*((*((((&raw mut (link))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).sync_link_sof_skip = ((0 as i32)) != 0;
                (*((*((((&raw mut (link))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).is_master = ((0 as i32)) != 0;
                (*((*((((&raw mut (link))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).in_msync_mode = ((0 as i32)) != 0;
                (*((*((((&raw mut (link))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).initial_sync_req = ((((1 as i32)).wrapping_neg()) as i64);
                (*((*((((&raw mut (link))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).num_sync_links = (0 as i32);
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((((*(sync_info)).num_links).wrapping_sub((1 as i32)))))) { break '__kf_loop_2; }
                        (*((((&raw mut (*((*((((&raw mut (link))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((j) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
                    }
                }
            }
        }
        if (((*(sync_info)).sync_mode) == ((1 as i32))) {
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(sync_info)).num_links))) { break '__kf_loop_3; }
                    j = (0 as i32);
                    sync_idx = (0 as i32);
                    { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_req_mgr_sync_config\0".as_ptr()) as *const u8), (5739 as i32), ((b"link %x adds sync link:\0".as_ptr()) as *const u8), (*((*((((&raw mut (link))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).link_hdl);
 };
}
 };
                    '__kf_loop_4: while ((j) < ((*(sync_info)).num_links)) {
                        if ((i) != (j)) {
                            (*((((&raw mut (*((*((((&raw mut (link))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).sync_link)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset(({ let __old = sync_idx; let __nv = (__old).wrapping_add(1); sync_idx = __nv; __old }) as isize)) = (*((((&raw mut (link))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((j) as isize));
                            { let __lp = ((&raw mut (*((*((((&raw mut (link))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).num_sync_links)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_req_mgr_sync_config\0".as_ptr()) as *const u8), (5746 as i32), ((b"sync_link[%d] : %x\0".as_ptr()) as *const u8), ((sync_idx).wrapping_sub((1 as i32))), (*((*((((&raw mut (link))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((j) as isize)))).link_hdl);
 };
}
 };
                        }
                        { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                    }
                    (*((*((((&raw mut (link))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).initial_skip = ((1 as i32)) != 0;
                    (*((*((((&raw mut (link))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).sof_timestamp = (0 as u64);
                }
            }
        } else {
            {
                j = (0 as i32);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((*(sync_info)).num_links))) { break '__kf_loop_5; }
                    (*((*((((&raw mut (link))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((j) as isize)))).initial_skip = ((1 as i32)) != 0;
                    (*((*((((&raw mut (link))) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((j) as isize)))).sof_timestamp = (0 as u64);
                }
            }
        }
        (*(cam_session)).sync_mode = (*(sync_info)).sync_mode;
        { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_req_mgr_sync_config\0".as_ptr()) as *const u8), (5763 as i32), ((b"Sync config completed on %d links with sync_mode %d\0".as_ptr()) as *const u8), (*(sync_info)).num_links, (*(sync_info)).sync_mode);
 };
}
 };
    } // label: done
    mutex_unlock((((&raw mut (*(cam_session)).lock)) as *mut mutex));
    mutex_unlock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 5771
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_flush_requests(mut flush_info: *mut cam_req_mgr_flush_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut task: *mut crm_workq_task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    let mut flush: *mut cam_req_mgr_flush_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_flush_info);
    let mut task_data: *mut crm_task_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_task_payload);
    let mut session: *mut cam_req_mgr_core_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
    let mut rem_jiffies: u64 = 0 as u64;
    '__lbl_end: {
        rc = (0 as i32);
        if (!(!(flush_info).is_null())) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_flush_requests\0".as_ptr()) as *const u8), (5783 as i32), ((b"flush req is NULL\0".as_ptr()) as *const u8));
 };
            return ((14 as i32)).wrapping_neg();
        }
        if (((*(flush_info)).flush_type) >= ((((2 as i32)) as u32))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_flush_requests\0".as_ptr()) as *const u8), (5788 as i32), ((b"incorrect flush type %x\0".as_ptr()) as *const u8), (*(flush_info)).flush_type);
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
        session = cam_get_session_priv((*(flush_info)).session_hdl);
        if (((!(!(session).is_null()))) || ((((*(session)).session_hdl) != ((*(flush_info)).session_hdl)))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_flush_requests\0".as_ptr()) as *const u8), (5799 as i32), ((b"session: %s, flush_info->ses_hdl:%x, session->ses_hdl:%x\0".as_ptr()) as *const u8), (if !(session).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (*(flush_info)).session_hdl, (if (!(!(session).is_null())) { (0 as i32) } else { (*(session)).session_hdl }));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((*(session)).num_links) <= ((0 as u32))) {
            { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_flush_requests\0".as_ptr()) as *const u8), (5805 as i32), ((b"No active links in session %x\0".as_ptr()) as *const u8), (*(flush_info)).session_hdl);
 };
            break '__lbl_end;
        }
        link = cam_get_link_priv((*(flush_info)).link_hdl);
        if (((!(!(link).is_null()))) || ((((*(link)).link_hdl) != ((*(flush_info)).link_hdl)))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_flush_requests\0".as_ptr()) as *const u8), (5813 as i32), ((b"link: %s, flush_info->link_hdl:%x, link->link_hdl:%x\0".as_ptr()) as *const u8), (if !(link).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (*(flush_info)).link_hdl, (if (!(!(link).is_null())) { (0 as i32) } else { (*(link)).link_hdl }));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        task = cam_req_mgr_workq_get_task((*(link)).workq);
        if (!(!(task).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        task_data = (((*(task)).payload) as *mut crm_task_payload);
        (*(task_data)).r#type = (((9 as i32)) as u32);
        flush = (((((&raw mut (*(task_data)).u)) as *mut __anon_rec_752e24d93172)) as *mut cam_req_mgr_flush_info);
        (*(flush)).req_id = (*(flush_info)).req_id;
        (*(flush)).link_hdl = (*(flush_info)).link_hdl;
        (*(flush)).flush_type = (*(flush_info)).flush_type;
        (*(flush)).reserved = (*(flush_info)).reserved;
        (*(task)).process_cb = Some(cam_req_mgr_process_flush_req);
        init_completion((((&raw mut (*(link)).workq_comp)) as *mut completion));
        rc = cam_req_mgr_workq_enqueue_task(task, ((link) as *mut core::ffi::c_void), (0 as i32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_flush_requests\0".as_ptr()) as *const u8), (5835 as i32), ((b"Failed to queue flush task rc: %d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_end;
        }
        rem_jiffies = cam_common_wait_for_completion_timeout((((&raw mut (*(link)).workq_comp)) as *mut completion), msecs_to_jiffies((((1000 as i32)) as u32)));
        if (!((rem_jiffies) != 0)) {
            { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_flush_requests\0".as_ptr()) as *const u8), (5846 as i32), ((b"Flush call timeout for session_hdl %u link_hdl %u type: %d\0".as_ptr()) as *const u8), (*(flush_info)).link_hdl, (*(flush_info)).session_hdl, (*(flush_info)).flush_type);
 };
            rc = ((110 as i32)).wrapping_neg();
        }
    } // label: end
    mutex_unlock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 5854
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_link_control(mut control: *mut cam_req_mgr_link_control) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    let mut init_timeout: i32 = 0 as i32;
    '__lbl_end: {
        rc = (0 as i32);
        link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
        init_timeout = (0 as i32);
        if (!(!(control).is_null())) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_link_control\0".as_ptr()) as *const u8), (5861 as i32), ((b"Control command is NULL\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((((*(control)).num_links) <= ((0 as i32)))) || ((((*(control)).num_links) > ((2 as i32))))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_link_control\0".as_ptr()) as *const u8), (5869 as i32), ((b"Invalid number of links %d\0".as_ptr()) as *const u8), (*(control)).num_links);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        mutex_lock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(control)).num_links))) { break '__kf_loop_1; }
                link = cam_get_link_priv((*((((&raw mut (*(control)).link_hdls)) as *mut i32)).wrapping_offset((i) as isize)));
                if (((!(!(link).is_null()))) || ((((*(link)).link_hdl) != ((*((((&raw mut (*(control)).link_hdls)) as *mut i32)).wrapping_offset((i) as isize)))))) {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_link_control\0".as_ptr()) as *const u8), (5880 as i32), ((b"link: %s, control->link_hdl:%x, link->link_hdl:%x\0".as_ptr()) as *const u8), (if !(link).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (*((((&raw mut (*(control)).link_hdls)) as *mut i32)).wrapping_offset((i) as isize)), (if (!(!(link).is_null())) { (0 as i32) } else { (*(link)).link_hdl }));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__kf_loop_1;
                }
                mutex_lock((((&raw mut (*(link)).lock)) as *mut mutex));
                if (((*(control)).ops) == ((0 as i32))) {
                    spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                    (*(link)).state = (((2 as i32)) as u32);
                    spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                    if ((*((((&raw mut (*(control)).init_timeout)) as *mut i32)).wrapping_offset((i) as isize))) != 0 {
                        (*(link)).skip_init_frame = ((1 as i32)) != 0;
                    }
                    init_timeout = (((2 as i32)).wrapping_mul((*((((&raw mut (*(control)).init_timeout)) as *mut i32)).wrapping_offset((i) as isize))));
                    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_link_control\0".as_ptr()) as *const u8), (5895 as i32), ((b"Activate link: 0x%x init_timeout: %d ms\0".as_ptr()) as *const u8), (*(link)).link_hdl, (*((((&raw mut (*(control)).init_timeout)) as *mut i32)).wrapping_offset((i) as isize)));
 };
}
 };
                    rc = crm_timer_init((((&raw mut (*(link)).watchdog)) as *mut *mut cam_req_mgr_timer), ((init_timeout).wrapping_add((1000 as i32))), ((link) as *mut core::ffi::c_void), Some(__cam_req_mgr_sof_freeze));
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_link_control\0".as_ptr()) as *const u8), (5903 as i32), ((b"SOF timer start fails: link=0x%x\0".as_ptr()) as *const u8), (*(link)).link_hdl);
 };
                        rc = ((14 as i32)).wrapping_neg();
                    }
                    (*(link)).initial_skip = ((1 as i32)) != 0;
                    spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                    (*((*(link)).watchdog)).pause_timer = ((1 as i32)) != 0;
                    spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                    __cam_req_mgr_send_evt((0 as u64), (((2 as i32)) as u32), (((8 as i32)) as u32), link);
                } else {
                    if (((*(control)).ops) == ((1 as i32))) {
                        __cam_req_mgr_send_evt((0 as u64), (((1 as i32)) as u32), (((8 as i32)) as u32), link);
                        spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                        (*(link)).state = (((1 as i32)) as u32);
                        (*(link)).skip_init_frame = ((0 as i32)) != 0;
                        crm_timer_exit((((&raw mut (*(link)).watchdog)) as *mut *mut cam_req_mgr_timer));
                        spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
                        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_link_control\0".as_ptr()) as *const u8), (5927 as i32), ((b"De-activate link: 0x%x\0".as_ptr()) as *const u8), (*(link)).link_hdl);
 };
}
 };
                    } else {
                        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_link_control\0".as_ptr()) as *const u8), (5929 as i32), ((b"Invalid link control command\0".as_ptr()) as *const u8));
 };
                        rc = ((22 as i32)).wrapping_neg();
                    }
                }
                mutex_unlock((((&raw mut (*(link)).lock)) as *mut mutex));
            }
        }
        mutex_unlock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
    } // label: end
    return rc;
    0 as i32
}

// source line 5939
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_link_properties(mut properties: *mut cam_req_mgr_link_properties) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    '__lbl_end: {
        rc = (0 as i32);
        link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
        mutex_lock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
        link = cam_get_link_priv((*(properties)).link_hdl);
        if (((!(!(link).is_null()))) || ((((*(link)).link_hdl) != ((*(properties)).link_hdl)))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_link_properties\0".as_ptr()) as *const u8), (5949 as i32), ((b"link: %s, properties->link_hdl:0x%x, link->link_hdl:0x%x\0".as_ptr()) as *const u8), (if !(link).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (*(properties)).link_hdl, (if (!(!(link).is_null())) { (0 as i32) } else { (*(link)).link_hdl }));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        spin_lock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
        if (((*(link)).state) != ((((2 as i32)) as u32))) {
            spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_link_properties\0".as_ptr()) as *const u8), (5959 as i32), ((b"Only can config link 0x%x properties in ready state\0".as_ptr()) as *const u8), (*(link)).link_hdl);
 };
            rc = ((11 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        spin_unlock_bh((((&raw mut (*(link)).link_state_spin_lock)) as *mut spinlock));
        mutex_lock((((&raw mut (*(link)).lock)) as *mut mutex));
        (*(link)).properties_mask = (*(properties)).properties_mask;
        rc = __cam_req_mgr_send_evt((0 as u64), (((7 as i32)) as u32), (((8 as i32)) as u32), link);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_link_properties\0".as_ptr()) as *const u8), (5972 as i32), ((b"Failed to set properties on link 0x%x\0".as_ptr()) as *const u8), (*(link)).link_hdl);
 };
        } else {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_link_properties\0".as_ptr()) as *const u8), (5975 as i32), ((b"link 0x%x set properties mask:0x%x successfully\0".as_ptr()) as *const u8), (*(link)).link_hdl, (*(link)).properties_mask);
 };
}
 };
        }
        mutex_unlock((((&raw mut (*(link)).lock)) as *mut mutex));
    } // label: end
    mutex_unlock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 5983
unsafe extern "C" fn cam_req_mgr_user_dump_state_monitor_array_info(mut dump_struct: *mut core::ffi::c_void, mut addr_ptr: *mut u8) -> *mut core::ffi::c_void {
    let mut evt: *mut cam_req_mgr_state_monitor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_state_monitor);
    let mut addr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut hdr: *mut cam_common_hw_dump_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_common_hw_dump_header);
    let mut dst: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    evt = ((dump_struct) as *mut cam_req_mgr_state_monitor);
    addr = ((addr_ptr) as *mut u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((*(evt)).req_id) as u64);
    dst = ((addr) as *mut u8);
    hdr = ((dst) as *mut cam_common_hw_dump_header);
    scnprintf((((&raw mut (*(hdr)).tag)) as *mut u8), (((128 as i32)) as u64), ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (*(evt)).name)) as *mut u8));
    (*(hdr)).word_size = (((8u64)) as u32);
    addr = (((dst).wrapping_offset(((144u64)) as isize)) as *mut u64);
    dst = ((addr) as *mut u8);
    hdr = ((dst) as *mut cam_common_hw_dump_header);
    scnprintf((((&raw mut (*(hdr)).tag)) as *mut u8), (((128 as i32)) as u64), ((b"%s\0".as_ptr()) as *const u8), __cam_req_mgr_operation_type_to_str((*(evt)).req_state));
    (*(hdr)).word_size = (((8u64)) as u32);
    addr = (((dst).wrapping_offset(((144u64)) as isize)) as *mut u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((*(evt)).dev_hdl) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((*(evt)).frame_id) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = ((((*(evt)).time_stamp).tv_sec) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (({ let __a: i64 = ((*(evt)).time_stamp).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    return ((addr) as *mut core::ffi::c_void);
}

// source line 6026
unsafe extern "C" fn cam_req_mgr_dump_state_monitor_info(mut link: *mut cam_req_mgr_core_link, mut dump_info: *mut cam_req_mgr_dump_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut idx: i32 = ((*(link)).req).next_state_idx;
    let mut dump_args: cam_common_hw_dump_args = core::mem::zeroed::<cam_common_hw_dump_args>();
    let mut buf_len: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    let mut min_len: u32 = 0 as u32;
    let mut cpu_addr: u64 = 0 as u64;
    rc = cam_mem_get_cpu_buf((((*(dump_info)).buf_handle) as i32), (((&raw mut (cpu_addr))) as *mut u64), (((&raw mut (buf_len))) as *mut u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_dump_state_monitor_info\0".as_ptr()) as *const u8), (6043 as i32), ((b"Invalid handle %u rc %d\0".as_ptr()) as *const u8), (*(dump_info)).buf_handle, rc);
 };
        cam_mem_put_cpu_buf((((*(dump_info)).buf_handle) as i32));
        return rc;
    }
    if ((buf_len) <= ((*(dump_info)).offset)) {
        { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_dump_state_monitor_info\0".as_ptr()) as *const u8), (6049 as i32), ((b"Dump buffer overshoot len %zu offset %zu\0".as_ptr()) as *const u8), buf_len, (*(dump_info)).offset);
 };
        cam_mem_put_cpu_buf((((*(dump_info)).buf_handle) as i32));
        return ((28 as i32)).wrapping_neg();
    }
    remain_len = ((buf_len).wrapping_sub((*(dump_info)).offset));
    min_len = (((36432 as u64)) as u32);
    if ((remain_len) < (((min_len) as u64))) {
        { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_dump_state_monitor_info\0".as_ptr()) as *const u8), (6061 as i32), ((b"Dump buffer exhaust remain %zu min %u\0".as_ptr()) as *const u8), remain_len, min_len);
 };
        cam_mem_put_cpu_buf((((*(dump_info)).buf_handle) as i32));
        return ((28 as i32)).wrapping_neg();
    }
    (dump_args).req_id = (*(dump_info)).req_id;
    (dump_args).cpu_addr = cpu_addr;
    (dump_args).buf_len = buf_len;
    (dump_args).offset = (*(dump_info)).offset;
    (dump_args).ctxt_to_hw_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((108 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut ((*(link)).req).state_monitor)) as *mut cam_req_mgr_state_monitor)).wrapping_offset((idx) as isize))).req_state) != ((((6 as i32)) as u32))) {
                rc = cam_common_user_dump_helper((((((&raw mut (dump_args))) as *mut cam_common_hw_dump_args)) as *mut core::ffi::c_void), Some(cam_req_mgr_user_dump_state_monitor_array_info), (((((((((&raw mut ((*(link)).req).state_monitor)) as *mut cam_req_mgr_state_monitor)).wrapping_offset((idx) as isize))) as *mut cam_req_mgr_state_monitor)) as *mut core::ffi::c_void), (8u64), ((b"CRM_STATE_MONITOR.%x:\0".as_ptr()) as *const u8), (*(link)).link_hdl);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_dump_state_monitor_info\0".as_ptr()) as *const u8), (6081 as i32), ((b"Dump state info failed, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                    cam_mem_put_cpu_buf((((*(dump_info)).buf_handle) as i32));
                    return rc;
                }
            }
            __cam_req_mgr_inc_idx((((&raw mut (idx))) as *mut i32), (1 as i32), (108 as i32));
        }
    }
    (*(dump_info)).offset = (dump_args).offset;
    cam_mem_put_cpu_buf((((*(dump_info)).buf_handle) as i32));
    return rc;
}

// source line 6094
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_dump_request(mut dump_req: *mut cam_dump_req_cmd) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut info: cam_req_mgr_dump_info = core::mem::zeroed::<cam_req_mgr_dump_info>();
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    let mut session: *mut cam_req_mgr_core_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
    let mut device: *mut cam_req_mgr_connected_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device);
    '__lbl_end: {
        rc = (0 as i32);
        link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
        session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
        device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device);
        if (!(!(dump_req).is_null())) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_dump_request\0".as_ptr()) as *const u8), (6104 as i32), ((b"dump req is NULL\0".as_ptr()) as *const u8));
 };
            return ((14 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
        session = cam_get_session_priv((*(dump_req)).session_handle);
        if (((!(!(session).is_null()))) || ((((*(session)).session_hdl) != ((*(dump_req)).session_handle)))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_dump_request\0".as_ptr()) as *const u8), (6114 as i32), ((b"session: %s, dump_req->ses_hdl:%x, session->ses_hdl:%x\0".as_ptr()) as *const u8), (if !(session).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (*(dump_req)).session_handle, (if (!(!(session).is_null())) { (0 as i32) } else { (*(session)).session_hdl }));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((*(session)).num_links) <= ((0 as u32))) {
            { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_dump_request\0".as_ptr()) as *const u8), (6120 as i32), ((b"No active links in session %x\0".as_ptr()) as *const u8), (*(dump_req)).session_handle);
 };
            break '__lbl_end;
        }
        link = cam_get_link_priv((*(dump_req)).link_hdl);
        if (((!(!(link).is_null()))) || ((((*(link)).link_hdl) != ((*(dump_req)).link_hdl)))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_dump_request\0".as_ptr()) as *const u8), (6128 as i32), ((b"link: %s, dump_req->link_hdl:%x, link->link_hdl:%x\0".as_ptr()) as *const u8), (if !(link).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (*(dump_req)).link_hdl, (if (!(!(link).is_null())) { (0 as i32) } else { (*(link)).link_hdl }));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = cam_mem_mgr_dump_user(dump_req);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (24 as i32), (1 as i32), ((b"cam_req_mgr_dump_request\0".as_ptr()) as *const u8), (6139 as i32), ((b"Fail to dump mem mgr rc %d\0".as_ptr()) as *const u8), rc);
 };
        }
        (info).offset = (*(dump_req)).offset;
        (info).link_hdl = (*(dump_req)).link_hdl;
        (info).dev_hdl = (0 as i32);
        (info).req_id = (*(dump_req)).issue_req_id;
        (info).buf_handle = (*(dump_req)).buf_handle;
        (info).error_type = (*(dump_req)).error_type;
        rc = cam_req_mgr_dump_state_monitor_info(link, (((&raw mut (info))) as *mut cam_req_mgr_dump_info));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (24 as i32), (1 as i32), ((b"cam_req_mgr_dump_request\0".as_ptr()) as *const u8), (6154 as i32), ((b"Fail to dump state monitor req %llu rc %d\0".as_ptr()) as *const u8), (info).req_id, rc);
 };
        }
        (info).buf_handle = (*(dump_req)).buf_handle;
        rc = cam_cpas_dump_state_monitor_info((((&raw mut (info))) as *mut cam_req_mgr_dump_info));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_dump_request\0".as_ptr()) as *const u8), (6159 as i32), ((b"Fail to dump cpas vote info, rc %d\0".as_ptr()) as *const u8), rc);
 };
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_1; }
                device = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
                (info).link_hdl = (*(dump_req)).link_hdl;
                (info).dev_hdl = (*(device)).dev_hdl;
                (info).req_id = (*(dump_req)).issue_req_id;
                (info).buf_handle = (*(dump_req)).buf_handle;
                (info).error_type = (*(dump_req)).error_type;
                if ((!((*(device)).ops).is_null()) && (((*((*(device)).ops)).dump_req).is_some())) {
                    rc = (((*((*(device)).ops)).dump_req).unwrap_unchecked())((((&raw mut (info))) as *mut cam_req_mgr_dump_info));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (24 as i32), (1 as i32), ((b"cam_req_mgr_dump_request\0".as_ptr()) as *const u8), (6173 as i32), ((b"Fail dump req %llu dev %d rc %d\0".as_ptr()) as *const u8), (info).req_id, (*(device)).dev_hdl, rc);
 };
                    }
                }
            }
        }
        (*(dump_req)).offset = (info).offset;
        { cam_print_log((3 as i32), (24 as i32), (3 as i32), ((b"cam_req_mgr_dump_request\0".as_ptr()) as *const u8), (6178 as i32), ((b"req %llu, offset %zu\0".as_ptr()) as *const u8), (*(dump_req)).issue_req_id, (*(dump_req)).offset);
 };
    } // label: end
    mutex_unlock((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 6184
unsafe extern "C" fn cam_req_mgr_core_mini_dump_cb(mut dst: *mut core::ffi::c_void, mut len: u64, mut priv_data: *mut core::ffi::c_void) -> u64 {
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    let mut md: *mut cam_req_mgr_core_mini_dump = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_mini_dump);
    let mut md_link: *mut cam_req_mgr_core_link_mini_dump = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link_mini_dump);
    let mut l_tbl: *mut cam_req_mgr_req_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl);
    let mut waddr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dumped_len: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut k: u32 = 0 as u32;
    '__lbl_end: {
        l_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_req_tbl);
        dumped_len = (0 as u64);
        remain_len = len;
        i = (0 as u32);
        j = (0 as u32);
        k = (0 as u32);
        if (((!(!(dst).is_null()))) || (((len) < ((40u64))))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_core_mini_dump_cb\0".as_ptr()) as *const u8), (6198 as i32), ((b"Insufficient received length %lu dumped len: %u\0".as_ptr()) as *const u8), len, dumped_len);
 };
            return (0 as u64);
        }
        md = ((dst) as *mut cam_req_mgr_core_mini_dump);
        (*(md)).num_link = (0 as u32);
        waddr = (((dst) as *mut u8)).wrapping_offset(((40u64)) as isize);
        { let __old = dumped_len; let __nv = __old.wrapping_add((40u64)); dumped_len = __nv; __nv };
        { let __old = remain_len; let __nv = __old.wrapping_sub(dumped_len); remain_len = __nv; __nv };
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((8 as i32)) as u32)))) { break '__kf_loop_1; }
                if ((remain_len) < ((13048u64))) {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_core_mini_dump_cb\0".as_ptr()) as *const u8), (6212 as i32), ((b"Insufficent received length: %lu, dumped_len %lu\0".as_ptr()) as *const u8), len, dumped_len);
 };
                    break '__lbl_end;
                }
                if ((atomic_read((((((&raw mut ((*((((&raw mut (g_links))) as *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))).is_used)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
                    continue '__kf_loop_1;
                }
                { let __old = waddr; let __nv = __old.wrapping_offset((((((k) as u64)).wrapping_mul((13048u64)))) as isize); waddr = __nv; __nv };
                md_link = ((waddr) as *mut cam_req_mgr_core_link_mini_dump);
                (*((((&raw mut (*(md)).link)) as *mut *mut cam_req_mgr_core_link_mini_dump)).wrapping_offset((k) as isize)) = md_link;
                link = (((((((&raw mut (g_links))) as *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))) as *mut cam_req_mgr_core_link);
                (*(md_link)).sync_link_sof_skip = (*(link)).sync_link_sof_skip;
                (*(md_link)).num_sync_links = (*(link)).num_sync_links;
                (*(md_link)).initial_sync_req = (*(link)).initial_sync_req;
                (*(md_link)).last_flush_id = (((*(link)).last_flush_id) as u32);
                (*(md_link)).is_used = ((atomic_read((((((&raw mut (*(link)).is_used)) as *mut atomic_t)) as *const atomic_t))) as u32);
                (*(md_link)).retry_cnt = (*(link)).retry_cnt;
                (*(md_link)).eof_event_cnt = ((atomic_read((((((&raw mut (*(link)).eof_event_cnt)) as *mut atomic_t)) as *const atomic_t))) as u32);
                (*(md_link)).pd_mask = (*(link)).pd_mask;
                (*(md_link)).link_hdl = (*(link)).link_hdl;
                (*(md_link)).num_devs = (*(link)).num_devs;
                (*(md_link)).max_delay = (*(link)).max_delay;
                (*(md_link)).dual_trigger = (*(link)).dual_trigger;
                (*(md_link)).state = (*(link)).state;
                (*(md_link)).is_shutdown = (*(link)).is_shutdown;
                (*(md_link)).skip_init_frame = (*(link)).skip_init_frame;
                (*(md_link)).is_master = (*(link)).is_master;
                (*(md_link)).initial_skip = (*(link)).initial_skip;
                (*(md_link)).in_msync_mode = (*(link)).in_msync_mode;
                (*(md_link)).wq_congestion = (*(link)).wq_congestion;
                memcpy((((((&raw mut ((*(md_link)).req).apply_data)) as *mut cam_req_mgr_apply)) as *mut core::ffi::c_void), (((((&raw mut ((*(link)).req).apply_data)) as *mut cam_req_mgr_apply)) as *const core::ffi::c_void), (72u64));
                memcpy((((((&raw mut ((*(md_link)).req).prev_apply_data)) as *mut cam_req_mgr_apply)) as *mut core::ffi::c_void), (((((&raw mut ((*(link)).req).prev_apply_data)) as *mut cam_req_mgr_apply)) as *const core::ffi::c_void), (72u64));
                memcpy((((((&raw mut ((*(md_link)).req).in_q)) as *mut cam_req_mgr_req_queue)) as *mut core::ffi::c_void), ((((*(link)).req).in_q) as *const core::ffi::c_void), (3480u64));
                ((*(md_link)).req).num_tbl = ((*(link)).req).num_tbl;
                ((*(md_link)).workq).workq_scheduled_ts = (*((*(link)).workq)).workq_scheduled_ts;
                (((*(md_link)).workq).task).pending_cnt = ((atomic_read((((((&raw mut ((*((*(link)).workq)).task).pending_cnt)) as *mut atomic_t)) as *const atomic_t))) as u32);
                (((*(md_link)).workq).task).free_cnt = ((atomic_read((((((&raw mut ((*((*(link)).workq)).task).free_cnt)) as *mut atomic_t)) as *const atomic_t))) as u32);
                (((*(md_link)).workq).task).num_task = ((*((*(link)).workq)).task).num_task;
                l_tbl = ((*(link)).req).l_tbl;
                j = (0 as u32);
                '__kf_loop_2: while !(l_tbl).is_null() {
                    ((*((((&raw mut ((*(md_link)).req).l_tbl)) as *mut cam_req_mgr_req_tbl_mini_dump)).wrapping_offset((j) as isize))).id = (*(l_tbl)).id;
                    ((*((((&raw mut ((*(md_link)).req).l_tbl)) as *mut cam_req_mgr_req_tbl_mini_dump)).wrapping_offset((j) as isize))).pd = (*(l_tbl)).id;
                    ((*((((&raw mut ((*(md_link)).req).l_tbl)) as *mut cam_req_mgr_req_tbl_mini_dump)).wrapping_offset((j) as isize))).dev_count = (*(l_tbl)).dev_count;
                    ((*((((&raw mut ((*(md_link)).req).l_tbl)) as *mut cam_req_mgr_req_tbl_mini_dump)).wrapping_offset((j) as isize))).dev_mask = (*(l_tbl)).dev_mask;
                    ((*((((&raw mut ((*(md_link)).req).l_tbl)) as *mut cam_req_mgr_req_tbl_mini_dump)).wrapping_offset((j) as isize))).skip_traverse = (*(l_tbl)).skip_traverse;
                    ((*((((&raw mut ((*(md_link)).req).l_tbl)) as *mut cam_req_mgr_req_tbl_mini_dump)).wrapping_offset((j) as isize))).pd_delta = (*(l_tbl)).pd_delta;
                    ((*((((&raw mut ((*(md_link)).req).l_tbl)) as *mut cam_req_mgr_req_tbl_mini_dump)).wrapping_offset((j) as isize))).num_slots = (*(l_tbl)).num_slots;
                    memcpy((((((&raw mut ((*((((&raw mut ((*(md_link)).req).l_tbl)) as *mut cam_req_mgr_req_tbl_mini_dump)).wrapping_offset((j) as isize))).slot)) as *mut cam_req_mgr_tbl_slot)) as *mut core::ffi::c_void), (((((&raw mut (*(l_tbl)).slot)) as *mut cam_req_mgr_tbl_slot)) as *const core::ffi::c_void), (2304u64));
                    l_tbl = (*(l_tbl)).next;
                    { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                }
                { let __lp = ((&raw mut (*(md)).num_link)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __old = dumped_len; let __nv = __old.wrapping_add((13048u64)); dumped_len = __nv; __nv };
                remain_len = ((len).wrapping_sub(dumped_len));
            }
        }
    } // label: end
    return dumped_len;
    0 as u64
}

// source line 6282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_dump_linked_devices_on_err(mut link_hdl: i32) {
    let mut i: i32 = 0 as i32;
    let mut log_buf_size: i32 = 0 as i32;
    let mut buf_used: i32 = (0 as i32);
    let mut dev: *mut cam_req_mgr_connected_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_connected_device);
    let mut link: *mut cam_req_mgr_core_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_link);
    let mut session: *mut cam_req_mgr_core_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
    let mut log_buf: [u8; 200] = core::mem::zeroed::<[u8; 200]>();
    link = cam_get_link_priv(link_hdl);
    if (((!(!(link).is_null()))) || ((((*(link)).link_hdl) != (link_hdl)))) {
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_dump_linked_devices_on_err\0".as_ptr()) as *const u8), (6292 as i32), ((b"Invalid link hdl 0x%x\0".as_ptr()) as *const u8), link_hdl);
 };
}
 };
        return;
    }
    session = (((*(link)).parent) as *mut cam_req_mgr_core_session);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(link)).num_devs))) { break '__kf_loop_1; }
            dev = (((((*(link)).l_dev).wrapping_offset((i) as isize))) as *mut cam_req_mgr_connected_device);
            log_buf_size = (((200 as i32)).wrapping_sub(buf_used));
            { let __old = buf_used; let __nv = __old.wrapping_add(snprintf(((((&raw mut (log_buf))) as *mut u8)).wrapping_offset((buf_used) as isize), ((log_buf_size) as u64), ((b" %s\0".as_ptr()) as *const u8), (((&raw mut ((*(dev)).dev_info).name)) as *mut u8))); buf_used = __nv; __nv };
        }
    }
    { cam_print_log((3 as i32), (4 as i32), (3 as i32), ((b"cam_req_mgr_dump_linked_devices_on_err\0".as_ptr()) as *const u8), (6306 as i32), ((b"Connected devices on the link 0x%x in session 0x%x:%s\0".as_ptr()) as *const u8), (*(link)).link_hdl, (*(session)).session_hdl, (((&raw mut (log_buf))) as *mut u8));
 };
}

// source line 6309
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_core_device_init() -> i32 {
    let mut i: i32 = 0 as i32;
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_core_device_init\0".as_ptr()) as *const u8), (6312 as i32), ((b"Enter g_crm_core_dev %pK\0".as_ptr()) as *const u8), g_crm_core_dev);
 };
}
 };
    if !(g_crm_core_dev).is_null() {
        { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_core_device_init\0".as_ptr()) as *const u8), (6315 as i32), ((b"core device is already initialized\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    g_crm_core_dev = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((48u64), (3264 as u32), ((b"cam_req_mgr_core_device_init\0".as_ptr()) as *const u8), (6319 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((48u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((48u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_req_mgr_core_device);
    if (!(!(g_crm_core_dev).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_core_device_init\0".as_ptr()) as *const u8), (6323 as i32), ((b"g_crm_core_dev %pK\0".as_ptr()) as *const u8), g_crm_core_dev);
 };
}
 };
    INIT_LIST_HEAD((((&raw mut (*(g_crm_core_dev)).session_head)) as *mut list_head));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex), ((b"&g_crm_core_dev->crm_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    cam_req_mgr_debug_register(g_crm_core_dev);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            {
                static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                __mutex_init((((&raw mut ((*((((&raw mut (g_links))) as *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))).lock)) as *mut mutex), ((b"&g_links[i].lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            {
                spinlock_check((((&raw mut ((*((((&raw mut (g_links))) as *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))).link_state_spin_lock)) as *mut spinlock));
                (*((((&raw mut ((*((((&raw mut (g_links))) as *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))).link_state_spin_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
            }
            {
                spinlock_check((((&raw mut (((*((((&raw mut (g_links))) as *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))).req).monitor_slock)) as *mut spinlock));
                (*((((&raw mut (((*((((&raw mut (g_links))) as *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))).req).monitor_slock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
            }
            {
                spinlock_check((((&raw mut (((*((((&raw mut (g_links))) as *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))).req).reset_link_spin_lock)) as *mut spinlock));
                (*((((&raw mut (((*((((&raw mut (g_links))) as *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))).req).reset_link_spin_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
            }
            atomic_set((((&raw mut ((*((((&raw mut (g_links))) as *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))).is_used)) as *mut atomic_t), (0 as i32));
            cam_req_mgr_core_link_reset((((((((&raw mut (g_links))) as *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize))) as *mut cam_req_mgr_core_link));
        }
    }
    cam_common_register_mini_dump_cb(Some(cam_req_mgr_core_mini_dump_cb), ((b"CAM_CRM\0".as_ptr()) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 6342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_core_device_deinit() -> i32 {
    if (!(!(g_crm_core_dev).is_null())) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_core_device_deinit\0".as_ptr()) as *const u8), (6345 as i32), ((b"NULL pointer\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_core_device_deinit\0".as_ptr()) as *const u8), (6349 as i32), ((b"g_crm_core_dev %pK\0".as_ptr()) as *const u8), g_crm_core_dev);
 };
}
 };
    cam_req_mgr_debug_unregister();
    cam_deinit_message_buffer();
    mutex_destroy((((&raw mut (*(g_crm_core_dev)).crm_lock)) as *mut mutex));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((g_crm_core_dev) as *const core::ffi::c_void)); } } else { { kvfree(((g_crm_core_dev) as *const core::ffi::c_void)); } });
    g_crm_core_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_device);
    return (0 as i32);
}

