// ===========================================================================
// LAYER 1: Module Core Logic — adreno_gen7_hwsched_hfi
// Source: qcom/opensource/graphics-kernel/adreno_gen7_hwsched_hfi.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t46_init_completion"]
    fn init_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_msm_kgsl_t46_trace_adreno_cmdbatch_retired"]
    fn trace_adreno_cmdbatch_retired(context: *mut kgsl_context, info: *mut retire_info, flags: u32, q_inflight: i32, fault_recovery: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t46_trace_adreno_hw_fence_query"]
    fn trace_adreno_hw_fence_query(context: u64, seqno: u64, flags: u32, name: *const u8, val: *const u8);
    #[link_name = "__kabi_wrap_msm_kgsl_t46_trace_adreno_input_hw_fence"]
    fn trace_adreno_input_hw_fence(id: u32, context: u64, seqno: u64, flags: u64, name: *const u8);
    #[link_name = "__kabi_wrap_msm_kgsl_t46_trace_adreno_syncobj_query"]
    fn trace_adreno_syncobj_query(id: u32, timestamp: u32, ticks: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t46_trace_adreno_syncobj_query_reply"]
    fn trace_adreno_syncobj_query_reply(id: u32, timestamp: u32, ticks: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t46_trace_gmu_event"]
    fn trace_gmu_event(event_info: *mut u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t46_trace_kgsl_hfi_send"]
    fn trace_kgsl_hfi_send(id: u32, size: u32, seqnum: u32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut gen7_hfi_dqs: [dq_info; 4] = unsafe { { let mut __init: [dq_info; 4] = core::mem::zeroed();
__init[0].max_dq = (((4 as i32)) as u32);
__init[0].base_dq_id = (0 as u32);
__init[1].max_dq = (((4 as i32)) as u32);
__init[1].base_dq_id = (((4 as i32)) as u32);
__init[2].max_dq = (((3 as i32)) as u32);
__init[2].base_dq_id = (((8 as i32)) as u32);
__init[3].max_dq = (((3 as i32)) as u32);
__init[3].base_dq_id = (((11 as i32)) as u32);
__init } };
    pub static mut gen7_hfi_dqs_lpac: [dq_info; 5] = unsafe { { let mut __init: [dq_info; 5] = core::mem::zeroed();
__init[0].max_dq = (((4 as i32)) as u32);
__init[0].base_dq_id = (0 as u32);
__init[1].max_dq = (((4 as i32)) as u32);
__init[1].base_dq_id = (((4 as i32)) as u32);
__init[2].max_dq = (((3 as i32)) as u32);
__init[2].base_dq_id = (((8 as i32)) as u32);
__init[3].max_dq = (((2 as i32)) as u32);
__init[3].base_dq_id = (((11 as i32)) as u32);
__init[4].max_dq = (((1 as i32)) as u32);
__init[4].base_dq_id = (((13 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut hw_fence_ack: pending_cmd = unsafe { core::mem::zeroed() };
    pub static mut hfi_memkind_strings: [*const u8; 28] = unsafe { { let mut __init: [*const u8; 28] = core::mem::zeroed();
__init[0] = ((b"GMU GENERIC\0".as_ptr()) as *const u8);
__init[1] = ((b"GMU RB\0".as_ptr()) as *const u8);
__init[2] = ((b"GMU SCRATCH\0".as_ptr()) as *const u8);
__init[3] = ((b"GMU SMMU INFO\0".as_ptr()) as *const u8);
__init[4] = ((b"GMU CSW PRIV NON SECURE\0".as_ptr()) as *const u8);
__init[5] = ((b"GMU CSW PRIV SECURE\0".as_ptr()) as *const u8);
__init[6] = ((b"GMU CSW NON PRIV\0".as_ptr()) as *const u8);
__init[7] = ((b"GMU CSW COUNTER\0".as_ptr()) as *const u8);
__init[8] = ((b"GMU PREEMPT CNTR\0".as_ptr()) as *const u8);
__init[9] = ((b"GMU SYS LOG\0".as_ptr()) as *const u8);
__init[10] = ((b"GMU CRASHDUMP\0".as_ptr()) as *const u8);
__init[11] = ((b"GMU MMIO DPU\0".as_ptr()) as *const u8);
__init[12] = ((b"GMU MMIO TCSR\0".as_ptr()) as *const u8);
__init[13] = ((b"GMU MMIO QDSS STM\0".as_ptr()) as *const u8);
__init[14] = ((b"GMU KERNEL PROFILING\0".as_ptr()) as *const u8);
__init[15] = ((b"GMU USER PROFILING\0".as_ptr()) as *const u8);
__init[16] = ((b"GMU CMD BUFFER\0".as_ptr()) as *const u8);
__init[17] = ((b"GMU BUSY DATA BUFFER\0".as_ptr()) as *const u8);
__init[18] = ((b"GMU BUSY CMD BUFFER\0".as_ptr()) as *const u8);
__init[19] = ((b"GMU MMIO IPC\0".as_ptr()) as *const u8);
__init[20] = ((b"GMU MMIO IPCC AOSS\0".as_ptr()) as *const u8);
__init[21] = ((b"GMU CSW LPAC PRIV NON SECURE\0".as_ptr()) as *const u8);
__init[22] = ((b"GMU MEMSTORE\0".as_ptr()) as *const u8);
__init[23] = ((b"GMU HW FENCE\0".as_ptr()) as *const u8);
__init[24] = ((b"GMU PREEMPTION\0".as_ptr()) as *const u8);
__init[25] = ((b"GMU AQE BUFFER\0".as_ptr()) as *const u8);
__init[26] = ((b"GMU HW FENCE SHADOW\0".as_ptr()) as *const u8);
__init[27] = ((b"GMU UNKNOWN\0".as_ptr()) as *const u8);
__init } };
}
use __globals::gen7_hfi_dqs;
use __globals::gen7_hfi_dqs_lpac;
pub use __globals::hw_fence_ack;
use __globals::hfi_memkind_strings;

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn to_gen7_hwsched_hfi(mut adreno_dev: *mut adreno_device) -> *mut gen7_hwsched_hfi {
    let mut gen7_dev: *mut gen7_device = { {
}
(((((((adreno_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5160 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen7_device) };
    let mut gen7_hwsched: *mut gen7_hwsched_device = { {
}
(((((((gen7_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen7_hwsched_device) };
    return (((&raw mut (*(gen7_hwsched)).hwsched_hfi)) as *mut gen7_hwsched_hfi);
}

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_hfi_send_lpac_feature_ctrl(mut adreno_dev: *mut adreno_device) -> i32 {
    if (!((*(adreno_dev)).lpac_enabled)) {
        return (0 as i32);
    }
    return gen7_hfi_send_feature_ctrl(adreno_dev, (((24 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
}

// source line 81
unsafe extern "C" fn add_waiter(mut hfi: *mut gen7_hwsched_hfi, mut hdr: u32, mut ack: *mut pending_cmd) {
    memset(((ack) as *mut core::ffi::c_void), (0 as i32), (128u64));
    init_completion((((&raw mut (*(ack)).complete)) as *mut completion));
    _raw_write_lock_irq((((&raw mut (*(hfi)).msglock)) as *mut rwlock));
    list_add_tail((((&raw mut (*(ack)).node)) as *mut list_head), (((&raw mut (*(hfi)).msglist)) as *mut list_head));
    _raw_write_unlock_irq((((&raw mut (*(hfi)).msglock)) as *mut rwlock));
    (*(ack)).sent_hdr = hdr;
}

// source line 94
unsafe extern "C" fn del_waiter(mut hfi: *mut gen7_hwsched_hfi, mut ack: *mut pending_cmd) {
    _raw_write_lock_irq((((&raw mut (*(hfi)).msglock)) as *mut rwlock));
    list_del((((&raw mut (*(ack)).node)) as *mut list_head));
    _raw_write_unlock_irq((((&raw mut (*(hfi)).msglock)) as *mut rwlock));
}

// source line 101
unsafe extern "C" fn gen7_receive_ack_async(mut adreno_dev: *mut adreno_device, mut rcvd: *mut core::ffi::c_void) {
    let mut gmu_pdev_dev: *mut device = (((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device);
    let mut hfi: *mut gen7_hwsched_hfi = to_gen7_hwsched_hfi(adreno_dev);
    let mut cmd: *mut pending_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pending_cmd);
    let mut waiters: [u32; 64] = core::mem::zeroed::<[u32; 64]>();
    let mut num_waiters: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut ack: *mut u32 = ((rcvd) as *mut u32);
    let mut hdr: u32 = (*(ack).wrapping_offset(((0 as i32)) as isize));
    let mut req_hdr: u32 = (*(ack).wrapping_offset(((1 as i32)) as isize));
    let mut size_bytes: u32 = ((((((hdr) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) << (((2 as i32)) as u32));
    if ((((size_bytes) as u64)) > ((76u64))) {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_receive_ack_async\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"Ack result too big: %d Truncating to: %ld\n\0".as_ptr()) as *const u8), size_bytes, (76u64));
 };
        }
    }
    _raw_read_lock((((&raw mut (*(hfi)).msglock)) as *mut rwlock));
    {
        cmd = { {
}
((((((((*((((&raw mut (*(hfi)).msglist)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((112 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut pending_cmd) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut pending_cmd = { {
}
(((((((((*(cmd)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((112 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut pending_cmd) }; cmd = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(cmd)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(hfi)).msglist)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (({ let __lp = ((&raw mut (*(cmd)).sent_hdr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((524288 as u64)))) as u32))); *__lp = __nv; __nv }) == ({ let __old = req_hdr; let __nv = (__old & ((((!((524288 as u64)))) as u32))); req_hdr = __nv; __nv })) {
                memcpy((((((&raw mut (*(cmd)).results)) as *mut u32)) as *mut core::ffi::c_void), ((ack) as *const core::ffi::c_void), (({ let mut __UNIQUE_ID_x__964: u32 = size_bytes;
let mut __UNIQUE_ID_y__965: u32 = (((76u64)) as u32);
(if ((__UNIQUE_ID_x__964) < (__UNIQUE_ID_y__965)) { __UNIQUE_ID_x__964 } else { __UNIQUE_ID_y__965 }) }) as u64));
                complete((((&raw mut (*(cmd)).complete)) as *mut completion));
                _raw_read_unlock((((&raw mut (*(hfi)).msglock)) as *mut rwlock));
                return;
            }
            if ((((num_waiters) as u64)) < ((64 as u64))) {
                (*((((&raw mut (waiters))) as *mut u32)).wrapping_offset(({ let __old = num_waiters; let __nv = (__old).wrapping_add(1); num_waiters = __nv; __old }) as isize)) = (*(cmd)).sent_hdr;
            }
        }
    }
    _raw_read_unlock((((&raw mut (*(hfi)).msglock)) as *mut rwlock));
    {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_receive_ack_async\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"Unexpectedly got id %d seqnum %d. Total waiters: %d Top %d Waiters:\n\0".as_ptr()) as *const u8), ((req_hdr) & ((((255 as i32)) as u32))), ((((req_hdr) >> (((20 as i32)) as u32))) & ((((4095 as i32)) as u32))), num_waiters, { let mut __UNIQUE_ID_x__966: u32 = num_waiters;
let mut __UNIQUE_ID_y__967: u32 = (((5 as i32)) as u32);
(if ((__UNIQUE_ID_x__966) < (__UNIQUE_ID_y__967)) { __UNIQUE_ID_x__966 } else { __UNIQUE_ID_y__967 }) });
 };
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) < (num_waiters))) && (((i) < ((((5 as i32)) as u32)))))) { break '__kf_loop_2; }
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_receive_ack_async\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b" id %d seqnum %d\n\0".as_ptr()) as *const u8), (((*((((&raw mut (waiters))) as *mut u32)).wrapping_offset((i) as isize))) & ((((255 as i32)) as u32))), (((((*((((&raw mut (waiters))) as *mut u32)).wrapping_offset((i) as isize))) >> (((20 as i32)) as u32))) & ((((4095 as i32)) as u32))));
 };
            }
        }
    }
}

// source line 148
unsafe extern "C" fn _retire_inflight_hw_fences(mut adreno_dev: *mut adreno_device, mut context: *mut kgsl_context) {
    let mut drawctxt: *mut adreno_context = { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
    let mut entry: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    let mut tmp: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return;
    }
    spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    {
        { { let __v: *mut adreno_hw_fence_entry = { {
}
((((((((*((((&raw mut (*(drawctxt)).hw_fence_inflight_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(entry)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut adreno_hw_fence_entry = tmp; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(drawctxt)).hw_fence_inflight_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut hdr: *mut gmu_context_queue_header = ((((*(drawctxt)).gmu_context_queue).hostptr) as *mut gmu_context_queue_header);
            if ((timestamp_cmp(((core::ptr::read_unaligned(((&raw mut ((*(entry)).cmd).ts)) as *const u64)) as u32), core::ptr::read_volatile(((&raw mut (*(hdr)).out_fence_ts)) as *const u32))) > ((0 as i32))) {
                break '__kf_loop_1;
            }
            adreno_hwsched_remove_hw_fence_entry(adreno_dev, entry);
        }
    }
    spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
}

// source line 174
unsafe extern "C" fn log_profiling_info(mut adreno_dev: *mut adreno_device, mut rcvd: *mut u32) {
    let mut cmd: *mut hfi_ts_retire_cmd = ((rcvd) as *mut hfi_ts_retire_cmd);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut info: retire_info = { let mut __init: retire_info = core::mem::zeroed();
__init.inflight = (0 as i32);
__init };
    let mut gmu: *mut gen7_gmu_device = to_gen7_gmu(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    context = kgsl_context_get(device, core::ptr::read_unaligned(((&raw mut (*(cmd)).ctxt_id)) as *const u32));
    if ((context) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context))) {
        return;
    }
    (info).timestamp = core::ptr::read_unaligned(((&raw mut (*(cmd)).ts)) as *const u32);
    (info).rb_id = ((adreno_get_level(context)) as i32);
    (info).gmu_dispatch_queue = (*(context)).gmu_dispatch_queue;
    (info).submitted_to_rb = core::ptr::read_unaligned(((&raw mut (*(cmd)).submitted_to_rb)) as *const u64);
    (info).sop = core::ptr::read_unaligned(((&raw mut (*(cmd)).sop)) as *const u64);
    (info).eop = core::ptr::read_unaligned(((&raw mut (*(cmd)).eop)) as *const u64);
    if ((((((((*(gmu)).ver).hfi) >> (((16 as i32)) as u32))) & ((((4095 as i32)) as u32)))) < ((((4 as i32)) as u32))) {
        (info).active = ((core::ptr::read_unaligned(((&raw mut (*(cmd)).eop)) as *const u64)).wrapping_sub(core::ptr::read_unaligned(((&raw mut (*(cmd)).sop)) as *const u64)));
    } else {
        (info).active = core::ptr::read_unaligned(((&raw mut (*(cmd)).active)) as *const u64);
    }
    (info).retired_on_gmu = core::ptr::read_unaligned(((&raw mut (*(cmd)).retired_on_gmu)) as *const u64);
    if (!(((((*(context)).flags) & ((((131072 as i32)) as u32)))) != 0)) {
        kgsl_work_period_update(device, (*((*(context)).proc_priv)).period, (info).active);
    }
    trace_adreno_cmdbatch_retired(context, (((&raw mut (info))) as *mut retire_info), (0 as u32), (0 as i32), (0 as u64));
    log_kgsl_cmdbatch_retired_event((*(context)).id, core::ptr::read_unaligned(((&raw mut (*(cmd)).ts)) as *const u32), (*(context)).priority, (0 as u64), core::ptr::read_unaligned(((&raw mut (*(cmd)).sop)) as *const u64), core::ptr::read_unaligned(((&raw mut (*(cmd)).eop)) as *const u64));
    _retire_inflight_hw_fences(adreno_dev, context);
    kgsl_context_put(context);
}

// source line 214
unsafe extern "C" fn gen7_hwsched_lookup_key_value_legacy(mut adreno_dev: *mut adreno_device, mut r#type: u32, mut key: u32) -> u32 {
    let mut cmd: *mut hfi_context_bad_cmd_legacy = ((((*(adreno_dev)).hwsched).ctxt_bad) as *mut hfi_context_bad_cmd_legacy);
    let mut i: u32 = (0 as u32);
    let mut payload_bytes: u32 = 0 as u32;
    let mut start: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!((core::ptr::read_unaligned(((&raw mut (*(cmd)).hdr)) as *const u32)) != 0)) {
        return (0 as u32);
    }
    payload_bytes = ((((((((((((core::ptr::read_unaligned(((&raw mut (*(cmd)).hdr)) as *const u32)) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) << (((2 as i32)) as u32))) as u64)).wrapping_sub((20 as u64)))) as u32);
    start = (((((((((&raw mut (*(cmd)).payload)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void);
    '__kf_loop_1: while ((i) < (payload_bytes)) {
        let mut payload: *mut payload_section = (((((start) as *mut u8).wrapping_offset((i) as isize) as *mut core::ffi::c_void)) as *mut payload_section);
        if ((((core::ptr::read_unaligned(((&raw mut (*(payload)).r#type)) as *const u16)) as u32)) == (r#type)) {
            return adreno_hwsched_parse_payload(payload, key);
        }
        { let __old = i; let __nv = __old.wrapping_add(((size_add((4u64), size_mul(((core::ptr::read_unaligned(((&raw mut (*(payload)).dwords)) as *const u16)) as u64), (4u64)))) as u32)); i = __nv; __nv };
    }
    return (0 as u32);
}

// source line 241
unsafe extern "C" fn get_payload_rb_key_legacy(mut adreno_dev: *mut adreno_device, mut rb_id: u32, mut key: u32) -> u32 {
    let mut cmd: *mut hfi_context_bad_cmd_legacy = ((((*(adreno_dev)).hwsched).ctxt_bad) as *mut hfi_context_bad_cmd_legacy);
    let mut i: u32 = (0 as u32);
    let mut payload_bytes: u32 = 0 as u32;
    let mut start: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!((core::ptr::read_unaligned(((&raw mut (*(cmd)).hdr)) as *const u32)) != 0)) {
        return (0 as u32);
    }
    payload_bytes = ((((((((((((core::ptr::read_unaligned(((&raw mut (*(cmd)).hdr)) as *const u32)) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) << (((2 as i32)) as u32))) as u64)).wrapping_sub((20 as u64)))) as u32);
    start = (((((((((&raw mut (*(cmd)).payload)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void);
    '__kf_loop_1: while ((i) < (payload_bytes)) {
        let mut payload: *mut payload_section = (((((start) as *mut u8).wrapping_offset((i) as isize) as *mut core::ffi::c_void)) as *mut payload_section);
        if ((((core::ptr::read_unaligned(((&raw mut (*(payload)).r#type)) as *const u16)) as i32)) == ((2 as i32))) {
            let mut id: u32 = adreno_hwsched_parse_payload(payload, (((1 as i32)) as u32));
            if ((id) == (rb_id)) {
                return adreno_hwsched_parse_payload(payload, key);
            }
        }
        { let __old = i; let __nv = __old.wrapping_add(((size_add((4u64), size_mul(((core::ptr::read_unaligned(((&raw mut (*(payload)).dwords)) as *const u16)) as u64), (4u64)))) as u32)); i = __nv; __nv };
    }
    return (0 as u32);
}

// source line 277
unsafe extern "C" fn _get_syncobj_string(mut str: *mut u8, mut max_size: u32, mut syncobj: *mut hfi_syncobj_legacy, mut index: u32) {
    let mut count: u32 = ((scnprintf(str, ((max_size) as u64), ((b"syncobj[%d] ctxt_id:%llu seqno:%llu flags:\0".as_ptr()) as *const u8), index, core::ptr::read_unaligned(((&raw mut (*(syncobj)).ctxt_id)) as *const u64), core::ptr::read_unaligned(((&raw mut (*(syncobj)).seq_no)) as *const u64))) as u32);
    let mut i: u32 = 0 as u32;
    let mut first: bool = ((1 as i32)) != 0;
    static _flags: [syncobj_flags; 6] = unsafe { { let mut __init: [syncobj_flags; 6] = core::mem::zeroed();
__init[0].mask = (1 as u64);
__init[0].name = ((b"KGSL\0".as_ptr()) as *const u8);
__init[1].mask = (2 as u64);
__init[1].name = ((b"SIGNALED\0".as_ptr()) as *const u8);
__init[2].mask = (4 as u64);
__init[2].name = ((b"QUERIED\0".as_ptr()) as *const u8);
__init[3].mask = (8 as u64);
__init[3].name = ((b"SW_SIGNALED\0".as_ptr()) as *const u8);
__init[4].mask = (16 as u64);
__init[4].name = ((b"SW_PENDING\0".as_ptr()) as *const u8);
__init[5].mask = ((((1 as i32)).wrapping_neg()) as u64);
__init[5].name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init } };
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(!(((*((((&raw const (_flags))) as *const syncobj_flags)).wrapping_offset((i) as isize))).name).is_null()) { break '__kf_loop_1; }
            if (!((((core::ptr::read_unaligned(((&raw mut (*(syncobj)).flags)) as *const u64)) & (((*((((&raw const (_flags))) as *const syncobj_flags)).wrapping_offset((i) as isize))).mask))) != 0)) {
                continue '__kf_loop_1;
            }
            if first {
                { let __old = count; let __nv = __old.wrapping_add(((scnprintf((str).wrapping_offset((count) as isize), ((((max_size).wrapping_sub(count))) as u64), ((b"%s\0".as_ptr()) as *const u8), ((*((((&raw const (_flags))) as *const syncobj_flags)).wrapping_offset((i) as isize))).name)) as u32)); count = __nv; __nv };
                first = ((0 as i32)) != 0;
            } else {
                { let __old = count; let __nv = __old.wrapping_add(((scnprintf((str).wrapping_offset((count) as isize), ((((max_size).wrapping_sub(count))) as u64), ((b"|%s\0".as_ptr()) as *const u8), ((*((((&raw const (_flags))) as *const syncobj_flags)).wrapping_offset((i) as isize))).name)) as u32)); count = __nv; __nv };
            }
        }
    }
}

// source line 300
unsafe extern "C" fn log_syncobj(mut gmu: *mut gen7_gmu_device, mut drawctxt: *mut adreno_context, mut cmd: *mut hfi_submit_syncobj, mut syncobj_read_idx: u32) {
    let mut device: *mut kgsl_device = (((&raw mut (*(gen7_gmu_to_adreno(gmu))).dev)) as *mut kgsl_device);
    let mut hdr: *mut gmu_context_queue_header = ((((*(drawctxt)).gmu_context_queue).hostptr) as *mut gmu_context_queue_header);
    let mut syncobj: hfi_syncobj_legacy = core::mem::zeroed::<hfi_syncobj_legacy>();
    let mut str: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut i: u32 = (0 as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (core::ptr::read_unaligned(((&raw mut (*(cmd)).num_syncobj)) as *const u32)))) { break '__kf_loop_1; }
            if (adreno_gmu_context_queue_read(drawctxt, (((((&raw mut (syncobj))) as *mut hfi_syncobj_legacy)) as *mut u32), syncobj_read_idx, (((6 as u64)) as u32))) != 0 {
                break '__kf_loop_1;
            }
            _get_syncobj_string((((&raw mut (str))) as *mut u8), (((128u64)) as u32), (((&raw mut (syncobj))) as *mut hfi_syncobj_legacy), i);
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (str))) as *mut u8));
 };
            syncobj_read_idx = (({ let __a: u64 = ((((syncobj_read_idx) as u64)).wrapping_add((6 as u64))); let __b: u64 = ((core::ptr::read_unaligned(((&raw mut (*(hdr)).queue_size)) as *const u32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
        }
    }
}

// source line 320
unsafe extern "C" fn find_timeout_syncobj(mut adreno_dev: *mut adreno_device, mut ctxt_id: u32, mut ts: u32) {
    let mut gmu: *mut gen7_gmu_device = to_gen7_gmu(adreno_dev);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut drawctxt: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut hdr: *mut gmu_context_queue_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gmu_context_queue_header);
    let mut cmd: hfi_submit_syncobj = core::mem::zeroed::<hfi_submit_syncobj>();
    let mut queue: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    _raw_read_lock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    context = ((idr_find((((((&raw mut (*(device)).context_idr)) as *mut idr)) as *const idr), ((ctxt_id) as u64))) as *mut kgsl_context);
    ret = _kgsl_context_get(context);
    _raw_read_unlock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    if (!((ret) != 0)) {
        return;
    }
    drawctxt = { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
    hdr = ((((*(drawctxt)).gmu_context_queue).hostptr) as *mut gmu_context_queue_header);
    queue = (((((((*(drawctxt)).gmu_context_queue).hostptr) as *mut u8).wrapping_offset(((48u64)) as isize) as *mut core::ffi::c_void)) as *mut u32);
    {
        i = core::ptr::read_volatile(((&raw mut (*(hdr)).read_index)) as *const u32);
        '__kf_loop_1: while ((i) != (core::ptr::read_volatile(((&raw mut (*(hdr)).write_index)) as *const u32))) {
            if (((((*(queue).wrapping_offset((i) as isize))) & ((((255 as i32)) as u32)))) != ((((152 as i32)) as u32))) {
                i = { let __a: u32 = ((i).wrapping_add((((((*(queue).wrapping_offset((i) as isize))) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32))))); let __b: u32 = core::ptr::read_unaligned(((&raw mut (*(hdr)).queue_size)) as *const u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
                continue '__kf_loop_1;
            }
            if (adreno_gmu_context_queue_read(drawctxt, (((((&raw mut (cmd))) as *mut hfi_submit_syncobj)) as *mut u32), i, (((5 as u64)) as u32))) != 0 {
                break '__kf_loop_1;
            }
            if ((core::ptr::read_unaligned(((&raw mut (cmd).timestamp)) as *const u32)) == (ts)) {
                log_syncobj(gmu, drawctxt, (((&raw mut (cmd))) as *mut hfi_submit_syncobj), (({ let __a: u64 = ((((i) as u64)).wrapping_add((5 as u64))); let __b: u64 = ((core::ptr::read_unaligned(((&raw mut (*(hdr)).queue_size)) as *const u32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32));
                break '__kf_loop_1;
            }
            i = { let __a: u32 = ((i).wrapping_add((((((*(queue).wrapping_offset((i) as isize))) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32))))); let __b: u32 = core::ptr::read_unaligned(((&raw mut (*(hdr)).queue_size)) as *const u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        }
    }
    if ((i) == (core::ptr::read_volatile(((&raw mut (*(hdr)).write_index)) as *const u32))) {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Couldn't find unsignaled syncobj ctx:%d ts:%d\n\0".as_ptr()) as *const u8), ctxt_id, ts);
 };
    }
    kgsl_context_put(context);
}

// source line 369
unsafe extern "C" fn log_gpu_fault_legacy(mut adreno_dev: *mut adreno_device) {
    let mut gmu_pdev_dev: *mut device = (((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device);
    let mut cmd: *mut hfi_context_bad_cmd_legacy = ((((*(adreno_dev)).hwsched).ctxt_bad) as *mut hfi_context_bad_cmd_legacy);
    match ((core::ptr::read_unaligned(((&raw mut (*(cmd)).error)) as *const u32)) as i128) {
        601 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"MISC: GPU hang detected\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        603 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"gpu timeout ctx %d ts %u\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(cmd)).ctxt_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(cmd)).ts)) as *const u32));
 };
                }
            }
            break '__kf_sw_1;
        },
        604 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP opcode error interrupt | opcode=0x%8.8x\n\0".as_ptr()) as *const u8), gen7_hwsched_lookup_key_value_legacy(adreno_dev, (((1 as i32)) as u32), (((1 as i32)) as u32)));
 };
                }
            }
            break '__kf_sw_1;
        },
        605 => '__kf_sw_1: {
            {
                let mut status: u32 = gen7_hwsched_lookup_key_value_legacy(adreno_dev, (((1 as i32)) as u32), (((2 as i32)) as u32));
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP | Protected mode error | %s | addr=0x%5.5x | status=0x%8.8x\n\0".as_ptr()) as *const u8), (if (((status) & ((((1048576 as i32)) as u32)))) != 0 { ((b"READ\0".as_ptr()) as *mut u8) } else { ((b"WRITE\0".as_ptr()) as *mut u8) }), ((status) & ((((262143 as i32)) as u32))), status);
 };
                    }
                }
            }
            break '__kf_sw_1;
        },
        606 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP Illegal instruction error\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        607 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP ucode error interrupt\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        608 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP | Ringbuffer HW fault | status=0x%8.8x\n\0".as_ptr()) as *const u8), gen7_hwsched_lookup_key_value_legacy(adreno_dev, (((1 as i32)) as u32), (((3 as i32)) as u32)));
 };
                }
            }
            break '__kf_sw_1;
        },
        602 => '__kf_sw_1: {
            {
                let mut cur: u32 = 0 as u32;
                let mut next: u32 = 0 as u32;
                let mut cur_rptr: u32 = 0 as u32;
                let mut cur_wptr: u32 = 0 as u32;
                let mut next_rptr: u32 = 0 as u32;
                let mut next_wptr: u32 = 0 as u32;
                cur = gen7_hwsched_lookup_key_value_legacy(adreno_dev, (((3 as i32)) as u32), (((1 as i32)) as u32));
                next = gen7_hwsched_lookup_key_value_legacy(adreno_dev, (((3 as i32)) as u32), (((2 as i32)) as u32));
                cur_rptr = get_payload_rb_key_legacy(adreno_dev, cur, (((2 as i32)) as u32));
                cur_wptr = get_payload_rb_key_legacy(adreno_dev, cur, (((3 as i32)) as u32));
                next_rptr = get_payload_rb_key_legacy(adreno_dev, next, (((2 as i32)) as u32));
                next_wptr = get_payload_rb_key_legacy(adreno_dev, next, (((3 as i32)) as u32));
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"Preemption Fault: cur=%d R/W=0x%x/0x%x, next=%d R/W=0x%x/0x%x\n\0".as_ptr()) as *const u8), cur, cur_rptr, cur_wptr, next, next_rptr, next_wptr);
 };
                    }
                }
            }
            break '__kf_sw_1;
        },
        609 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"RBBM: GPC error\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        610 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP BV opcode error | opcode=0x%8.8x\n\0".as_ptr()) as *const u8), gen7_hwsched_lookup_key_value_legacy(adreno_dev, (((1 as i32)) as u32), (((4 as i32)) as u32)));
 };
                }
            }
            break '__kf_sw_1;
        },
        611 => '__kf_sw_1: {
            {
                let mut status: u32 = gen7_hwsched_lookup_key_value_legacy(adreno_dev, (((1 as i32)) as u32), (((5 as i32)) as u32));
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP BV | Protected mode error | %s | addr=0x%5.5x | status=0x%8.8x\n\0".as_ptr()) as *const u8), (if (((status) & ((((1048576 as i32)) as u32)))) != 0 { ((b"READ\0".as_ptr()) as *mut u8) } else { ((b"WRITE\0".as_ptr()) as *mut u8) }), ((status) & ((((262143 as i32)) as u32))), status);
 };
                    }
                }
            }
            break '__kf_sw_1;
        },
        612 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP BV | Ringbuffer HW fault | status=0x%8.8x\n\0".as_ptr()) as *const u8), gen7_hwsched_lookup_key_value_legacy(adreno_dev, (((1 as i32)) as u32), (((6 as i32)) as u32)));
 };
                }
            }
            break '__kf_sw_1;
        },
        614 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP BV Illegal instruction error\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        613 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP BV ucode error interrupt\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        621 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"RBBM: SW Feature Fuse violation status=0x%8.8x\n\0".as_ptr()) as *const u8), gen7_hwsched_lookup_key_value_legacy(adreno_dev, (((1 as i32)) as u32), (((10 as i32)) as u32)));
 };
                }
            }
            break '__kf_sw_1;
        },
        622 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"AQE0 opcode error | opcode=0x%8.8x\n\0".as_ptr()) as *const u8), gen7_hwsched_lookup_key_value_legacy(adreno_dev, (((1 as i32)) as u32), (((11 as i32)) as u32)));
 };
                }
            }
            break '__kf_sw_1;
        },
        623 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"AQE0 ucode error interrupt\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        624 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"AQE0 HW fault | status=0x%8.8x\n\0".as_ptr()) as *const u8), gen7_hwsched_lookup_key_value_legacy(adreno_dev, (((1 as i32)) as u32), (((12 as i32)) as u32)));
 };
                }
            }
            break '__kf_sw_1;
        },
        625 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"AQE0 Illegal instruction error\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        626 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"AQE1 opcode error | opcode=0x%8.8x\n\0".as_ptr()) as *const u8), gen7_hwsched_lookup_key_value_legacy(adreno_dev, (((1 as i32)) as u32), (((13 as i32)) as u32)));
 };
                }
            }
            break '__kf_sw_1;
        },
        627 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"AQE1 ucode error interrupt\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        628 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"AQE1 HW fault | status=0x%8.8x\n\0".as_ptr()) as *const u8), gen7_hwsched_lookup_key_value_legacy(adreno_dev, (((1 as i32)) as u32), (((14 as i32)) as u32)));
 };
                }
            }
            break '__kf_sw_1;
        },
        629 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"AQE1 Illegal instruction error\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        630 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"syncobj timeout ctx %d ts %u\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(cmd)).ctxt_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(cmd)).ts)) as *const u32));
 };
                }
            }
            find_timeout_syncobj(adreno_dev, core::ptr::read_unaligned(((&raw mut (*(cmd)).ctxt_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(cmd)).ts)) as *const u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault_legacy\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"Unknown GPU fault: %u\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(cmd)).error)) as *const u32));
 };
                }
            }
            break '__kf_sw_1;
        },
    }
}

// source line 511
unsafe extern "C" fn gen7_hwsched_lookup_key_value(mut adreno_dev: *mut adreno_device, mut r#type: u32, mut key: u32) -> u32 {
    let mut cmd: *mut hfi_context_bad_cmd = ((((*(adreno_dev)).hwsched).ctxt_bad) as *mut hfi_context_bad_cmd);
    let mut i: u32 = (0 as u32);
    let mut payload_bytes: u32 = 0 as u32;
    let mut start: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!((core::ptr::read_unaligned(((&raw mut (*(cmd)).hdr)) as *const u32)) != 0)) {
        return (0 as u32);
    }
    payload_bytes = ((((((((((((core::ptr::read_unaligned(((&raw mut (*(cmd)).hdr)) as *const u32)) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) << (((2 as i32)) as u32))) as u64)).wrapping_sub((36 as u64)))) as u32);
    start = (((((((((&raw mut (*(cmd)).payload)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void);
    '__kf_loop_1: while ((i) < (payload_bytes)) {
        let mut payload: *mut payload_section = (((((start) as *mut u8).wrapping_offset((i) as isize) as *mut core::ffi::c_void)) as *mut payload_section);
        if ((((core::ptr::read_unaligned(((&raw mut (*(payload)).r#type)) as *const u16)) as u32)) == (r#type)) {
            return adreno_hwsched_parse_payload(payload, key);
        }
        { let __old = i; let __nv = __old.wrapping_add(((size_add((4u64), size_mul(((core::ptr::read_unaligned(((&raw mut (*(payload)).dwords)) as *const u16)) as u64), (4u64)))) as u32)); i = __nv; __nv };
    }
    return (0 as u32);
}

// source line 538
unsafe extern "C" fn get_payload_rb_key(mut adreno_dev: *mut adreno_device, mut rb_id: u32, mut key: u32) -> u32 {
    let mut cmd: *mut hfi_context_bad_cmd = ((((*(adreno_dev)).hwsched).ctxt_bad) as *mut hfi_context_bad_cmd);
    let mut i: u32 = (0 as u32);
    let mut payload_bytes: u32 = 0 as u32;
    let mut start: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!((core::ptr::read_unaligned(((&raw mut (*(cmd)).hdr)) as *const u32)) != 0)) {
        return (0 as u32);
    }
    payload_bytes = ((((((((((((core::ptr::read_unaligned(((&raw mut (*(cmd)).hdr)) as *const u32)) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) << (((2 as i32)) as u32))) as u64)).wrapping_sub((36 as u64)))) as u32);
    start = (((((((((&raw mut (*(cmd)).payload)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void);
    '__kf_loop_1: while ((i) < (payload_bytes)) {
        let mut payload: *mut payload_section = (((((start) as *mut u8).wrapping_offset((i) as isize) as *mut core::ffi::c_void)) as *mut payload_section);
        if ((((core::ptr::read_unaligned(((&raw mut (*(payload)).r#type)) as *const u16)) as i32)) == ((2 as i32))) {
            let mut id: u32 = adreno_hwsched_parse_payload(payload, (((1 as i32)) as u32));
            if ((id) == (rb_id)) {
                return adreno_hwsched_parse_payload(payload, key);
            }
        }
        { let __old = i; let __nv = __old.wrapping_add(((size_add((4u64), size_mul(((core::ptr::read_unaligned(((&raw mut (*(payload)).dwords)) as *const u16)) as u64), (4u64)))) as u32)); i = __nv; __nv };
    }
    return (0 as u32);
}

// source line 569
unsafe extern "C" fn log_gpu_fault(mut adreno_dev: *mut adreno_device) -> bool {
    let mut gmu_pdev_dev: *mut device = (((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device);
    let mut cmd: *mut hfi_context_bad_cmd = ((((*(adreno_dev)).hwsched).ctxt_bad) as *mut hfi_context_bad_cmd);
    if adreno_hwsched_log_nonfatal_gpu_fault(adreno_dev, gmu_pdev_dev, core::ptr::read_unaligned(((&raw mut (*(cmd)).error)) as *const u32)) {
        return ((0 as i32)) != 0;
    }
    match ((core::ptr::read_unaligned(((&raw mut (*(cmd)).error)) as *const u32)) as i128) {
        601 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"MISC: GPU hang detected\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        603 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"gpu timeout ctx %d ts %d\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd)).gc)) as *mut fault_info)).ctxt_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd)).gc)) as *mut fault_info)).ts)) as *const u32));
 };
                }
            }
            break '__kf_sw_1;
        },
        604 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP opcode error interrupt | opcode=0x%8.8x\n\0".as_ptr()) as *const u8), gen7_hwsched_lookup_key_value(adreno_dev, (((1 as i32)) as u32), (((1 as i32)) as u32)));
 };
                }
            }
            break '__kf_sw_1;
        },
        605 => '__kf_sw_1: {
            {
                let mut status: u32 = gen7_hwsched_lookup_key_value(adreno_dev, (((1 as i32)) as u32), (((2 as i32)) as u32));
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP | Protected mode error | %s | addr=0x%5.5x | status=0x%8.8x\n\0".as_ptr()) as *const u8), (if (((status) & ((((1048576 as i32)) as u32)))) != 0 { ((b"READ\0".as_ptr()) as *mut u8) } else { ((b"WRITE\0".as_ptr()) as *mut u8) }), ((status) & ((((262143 as i32)) as u32))), status);
 };
                    }
                }
            }
            break '__kf_sw_1;
        },
        606 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP Illegal instruction error\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        607 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP ucode error interrupt\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        608 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP | Ringbuffer HW fault | status=0x%8.8x\n\0".as_ptr()) as *const u8), gen7_hwsched_lookup_key_value(adreno_dev, (((1 as i32)) as u32), (((3 as i32)) as u32)));
 };
                }
            }
            break '__kf_sw_1;
        },
        602 => '__kf_sw_1: {
            {
                let mut cur: u32 = 0 as u32;
                let mut next: u32 = 0 as u32;
                let mut cur_rptr: u32 = 0 as u32;
                let mut cur_wptr: u32 = 0 as u32;
                let mut next_rptr: u32 = 0 as u32;
                let mut next_wptr: u32 = 0 as u32;
                cur = gen7_hwsched_lookup_key_value(adreno_dev, (((3 as i32)) as u32), (((1 as i32)) as u32));
                next = gen7_hwsched_lookup_key_value(adreno_dev, (((3 as i32)) as u32), (((2 as i32)) as u32));
                cur_rptr = get_payload_rb_key(adreno_dev, cur, (((2 as i32)) as u32));
                cur_wptr = get_payload_rb_key(adreno_dev, cur, (((3 as i32)) as u32));
                next_rptr = get_payload_rb_key(adreno_dev, next, (((2 as i32)) as u32));
                next_wptr = get_payload_rb_key(adreno_dev, next, (((3 as i32)) as u32));
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"Preemption Fault: cur=%d R/W=0x%x/0x%x, next=%d R/W=0x%x/0x%x\n\0".as_ptr()) as *const u8), cur, cur_rptr, cur_wptr, next, next_rptr, next_wptr);
 };
                    }
                }
            }
            break '__kf_sw_1;
        },
        609 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"RBBM: GPC error\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        610 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP BV opcode error | opcode=0x%8.8x\n\0".as_ptr()) as *const u8), gen7_hwsched_lookup_key_value(adreno_dev, (((1 as i32)) as u32), (((4 as i32)) as u32)));
 };
                }
            }
            break '__kf_sw_1;
        },
        611 => '__kf_sw_1: {
            {
                let mut status: u32 = gen7_hwsched_lookup_key_value(adreno_dev, (((1 as i32)) as u32), (((5 as i32)) as u32));
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP BV | Protected mode error | %s | addr=0x%5.5x | status=0x%8.8x\n\0".as_ptr()) as *const u8), (if (((status) & ((((1048576 as i32)) as u32)))) != 0 { ((b"READ\0".as_ptr()) as *mut u8) } else { ((b"WRITE\0".as_ptr()) as *mut u8) }), ((status) & ((((262143 as i32)) as u32))), status);
 };
                    }
                }
            }
            break '__kf_sw_1;
        },
        612 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP BV | Ringbuffer HW fault | status=0x%8.8x\n\0".as_ptr()) as *const u8), gen7_hwsched_lookup_key_value(adreno_dev, (((1 as i32)) as u32), (((6 as i32)) as u32)));
 };
                }
            }
            break '__kf_sw_1;
        },
        614 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP BV Illegal instruction error\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        613 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP BV ucode error interrupt\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        615 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP LPAC opcode error | opcode=0x%8.8x\n\0".as_ptr()) as *const u8), gen7_hwsched_lookup_key_value(adreno_dev, (((1 as i32)) as u32), (((7 as i32)) as u32)));
 };
                }
            }
            break '__kf_sw_1;
        },
        618 => '__kf_sw_1: {
            {
                let mut status: u32 = gen7_hwsched_lookup_key_value(adreno_dev, (((1 as i32)) as u32), (((8 as i32)) as u32));
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP LPAC | Protected mode error | %s | addr=0x%5.5x | status=0x%8.8x\n\0".as_ptr()) as *const u8), (if (((status) & ((((1048576 as i32)) as u32)))) != 0 { ((b"READ\0".as_ptr()) as *mut u8) } else { ((b"WRITE\0".as_ptr()) as *mut u8) }), ((status) & ((((262143 as i32)) as u32))), status);
 };
                    }
                }
            }
            break '__kf_sw_1;
        },
        617 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP LPAC | Ringbuffer HW fault | status=0x%8.8x\n\0".as_ptr()) as *const u8), gen7_hwsched_lookup_key_value(adreno_dev, (((1 as i32)) as u32), (((9 as i32)) as u32)));
 };
                }
            }
            break '__kf_sw_1;
        },
        619 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP LPAC Illegal instruction error\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        616 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP LPAC ucode error interrupt\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        620 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"LPAC: gpu timeout ctx %d ts %d\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd)).lpac)) as *mut fault_info)).ctxt_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd)).lpac)) as *mut fault_info)).ts)) as *const u32));
 };
                }
            }
            break '__kf_sw_1;
        },
        621 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"RBBM: SW Feature Fuse violation status=0x%8.8x\n\0".as_ptr()) as *const u8), gen7_hwsched_lookup_key_value(adreno_dev, (((1 as i32)) as u32), (((10 as i32)) as u32)));
 };
                }
            }
            break '__kf_sw_1;
        },
        622 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"AQE0 opcode error | opcode=0x%8.8x\n\0".as_ptr()) as *const u8), gen7_hwsched_lookup_key_value(adreno_dev, (((1 as i32)) as u32), (((11 as i32)) as u32)));
 };
                }
            }
            break '__kf_sw_1;
        },
        623 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"AQE0 ucode error interrupt\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        624 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"AQE0 HW fault | status=0x%8.8x\n\0".as_ptr()) as *const u8), gen7_hwsched_lookup_key_value(adreno_dev, (((1 as i32)) as u32), (((12 as i32)) as u32)));
 };
                }
            }
            break '__kf_sw_1;
        },
        625 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"AQE0 Illegal instruction error\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        626 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"AQE1 opcode error | opcode=0x%8.8x\n\0".as_ptr()) as *const u8), gen7_hwsched_lookup_key_value(adreno_dev, (((1 as i32)) as u32), (((13 as i32)) as u32)));
 };
                }
            }
            break '__kf_sw_1;
        },
        627 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"AQE1 ucode error interrupt\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        628 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"AQE1 HW fault | status=0x%8.8x\n\0".as_ptr()) as *const u8), gen7_hwsched_lookup_key_value(adreno_dev, (((1 as i32)) as u32), (((14 as i32)) as u32)));
 };
                }
            }
            break '__kf_sw_1;
        },
        629 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"AQE1 Illegal instruction error\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        630 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"syncobj timeout ctx %d ts %u\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd)).gc)) as *mut fault_info)).ctxt_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd)).gc)) as *mut fault_info)).ts)) as *const u32));
 };
                }
            }
            find_timeout_syncobj(adreno_dev, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd)).gc)) as *mut fault_info)).ctxt_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd)).gc)) as *mut fault_info)).ts)) as *const u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"log_gpu_fault\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((gmu_pdev_dev) as *const device), ((b"Unknown GPU fault: %u\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(cmd)).error)) as *const u32));
 };
                }
            }
            break '__kf_sw_1;
        },
    }
    return ((1 as i32)) != 0;
}

// source line 749
unsafe extern "C" fn is_queue_empty(mut adreno_dev: *mut adreno_device, mut queue_idx: u32) -> bool {
    let mut gmu: *mut gen7_gmu_device = to_gen7_gmu(adreno_dev);
    let mut mem_addr: *mut kgsl_memdesc = ((*(gmu)).hfi).hfi_mem;
    let mut tbl: *mut hfi_queue_table = (((*(mem_addr)).hostptr) as *mut hfi_queue_table);
    let mut hdr: *mut hfi_queue_header = (((((((&raw mut (*(tbl)).qhdr)) as *mut hfi_queue_header)).wrapping_offset((queue_idx) as isize))) as *mut hfi_queue_header);
    if ((core::ptr::read_unaligned(((&raw mut (*(hdr)).status)) as *const u32)) == ((0 as u32))) {
        return ((1 as i32)) != 0;
    }
    if ((core::ptr::read_volatile(((&raw mut (*(hdr)).read_index)) as *const u32)) == (core::ptr::read_volatile(((&raw mut (*(hdr)).write_index)) as *const u32))) {
        return ((1 as i32)) != 0;
    }
    {
        {
        }
        core::arch::asm!("dsb ld", options(nostack));
    }
    return ((0 as i32)) != 0;
}

// source line 771
unsafe extern "C" fn peek_next_header(mut adreno_dev: *mut adreno_device, mut gmu: *mut gen7_gmu_device, mut queue_idx: u32) -> u32 {
    let mut mem_addr: *mut kgsl_memdesc = ((*(gmu)).hfi).hfi_mem;
    let mut tbl: *mut hfi_queue_table = (((*(mem_addr)).hostptr) as *mut hfi_queue_table);
    let mut hdr: *mut hfi_queue_header = (((((((&raw mut (*(tbl)).qhdr)) as *mut hfi_queue_header)).wrapping_offset((queue_idx) as isize))) as *mut hfi_queue_header);
    let mut queue: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    if is_queue_empty(adreno_dev, queue_idx) {
        return (0 as u32);
    }
    queue = ((((((*(mem_addr)).hostptr) as *mut u8).wrapping_offset(((((848 as u64)).wrapping_add(((((queue_idx).wrapping_mul((((4096 as i32)) as u32)))) as u64)))) as isize) as *mut core::ffi::c_void)) as *mut u32);
    return (*(queue).wrapping_offset((core::ptr::read_volatile(((&raw mut (*(hdr)).read_index)) as *const u32)) as isize));
}

// source line 787
unsafe extern "C" fn process_ctx_bad(mut adreno_dev: *mut adreno_device) {
    let mut gmu: *mut gen7_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_gmu_device);
    '__lbl_done: {
        gmu = to_gen7_gmu(adreno_dev);
        if ((((((((*(gmu)).ver).hfi) >> (((16 as i32)) as u32))) & ((((4095 as i32)) as u32)))) < ((((2 as i32)) as u32))) {
            log_gpu_fault_legacy(adreno_dev);
            break '__lbl_done;
        }
        if (!(log_gpu_fault(adreno_dev))) {
            memset(((*(adreno_dev)).hwsched).ctxt_bad, (0 as i32), (((1024 as i32)) as u64));
            return;
        }
    } // label: done
    gen7_hwsched_fault(adreno_dev, (((2 as u64)) as u32));
}

// source line 809
unsafe extern "C" fn fence_is_queried(mut cmd: *mut hfi_syncobj_query_cmd, mut fence_index: u32) -> bool {
    let mut index: u32 = { let __a: u32 = fence_index; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    let mut bit: u32 = { let __a: u32 = fence_index; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    return (((((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(cmd)).queries)) as *mut hfi_syncobj_query)).wrapping_offset((index) as isize))).query_bitmask)) as *const u32)) as u64)) & ((((1 as u64)) << ((bit) as u32))))) != 0;
}

// source line 817
unsafe extern "C" fn set_fence_signal_bit(mut adreno_dev: *mut adreno_device, mut reply: *mut hfi_syncobj_query_cmd, mut fence: *mut dma_fence, mut fence_index: u32) {
    let mut gmu_pdev_dev: *mut device = (((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device);
    let mut index: u32 = { let __a: u32 = fence_index; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    let mut bit: u32 = { let __a: u32 = fence_index; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    let mut flags: u64 = (1 as u64);
    let mut name: [u8; 74] = core::mem::zeroed::<[u8; 74]>();
    let mut value: [u8; 32] = [117u8, 110u8, 107u8, 110u8, 111u8, 119u8, 110u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8];
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"GMU is waiting for signaled fence(ctx:%llu seqno:%llu value:%s)\n\0".as_ptr()) as *const u8), (*(fence)).context, (*(fence)).seqno, (((&raw mut (value))) as *mut u8));
 };
        { let __up = ((&raw mut ((*((((&raw mut (*(reply)).queries)) as *mut hfi_syncobj_query)).wrapping_offset((index) as isize))).query_bitmask)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((((1 as u64)) << ((bit) as u32))) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
        flags = (2 as u64);
    }
    kgsl_get_fence_name(fence, (((&raw mut (name))) as *mut u8), (((74u64)) as u32));
    trace_adreno_hw_fence_query((*(fence)).context, (*(fence)).seqno, ((flags) as u32), (((((&raw mut (name))) as *mut u8)) as *const u8), (((((&raw mut (value))) as *mut u8)) as *const u8));
}

// source line 840
unsafe extern "C" fn gen7_syncobj_query_reply(mut adreno_dev: *mut adreno_device, mut drawobj: *mut kgsl_drawobj, mut cmd: *mut hfi_syncobj_query_cmd) {
    let mut reply: hfi_syncobj_query_cmd = { let mut __init: hfi_syncobj_query_cmd = core::mem::zeroed();
__init.hdr = (0 as u32);
__init };
    let mut i: i32 = 0 as i32;
    let mut syncobj: *mut kgsl_drawobj_sync = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_sync) };
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(syncobj)).num_hw_fence))) { break '__kf_loop_1; }
            let mut fence: *mut dma_fence = ((*((*(syncobj)).hw_fences).wrapping_offset((i) as isize))).fence;
            if (!(fence_is_queried(cmd, ((i) as u32)))) {
                continue '__kf_loop_1;
            }
            set_fence_signal_bit(adreno_dev, (((&raw mut (reply))) as *mut hfi_syncobj_query_cmd), fence, ((i) as u32));
        }
    }
    core::ptr::write_unaligned(((&raw mut (reply).hdr)) as *mut u32, (((153 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (reply).gmu_ctxt_id)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(cmd)).gmu_ctxt_id)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (reply).sync_obj_ts)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(cmd)).sync_obj_ts)) as *const u32));
    trace_adreno_syncobj_query_reply(core::ptr::read_unaligned(((&raw mut (reply).gmu_ctxt_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (reply).sync_obj_ts)) as *const u32), (((*(gpudev)).read_alwayson).unwrap_unchecked())(adreno_dev));
    gen7_hfi_send_cmd_async(adreno_dev, (((((&raw mut (reply))) as *mut hfi_syncobj_query_cmd)) as *mut core::ffi::c_void), (((32u64)) as u32));
}

// source line 876
unsafe extern "C" fn gen7_process_syncobj_query_work(mut work: *mut kthread_work) {
    let mut query_work: *mut syncobj_query_work = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut syncobj_query_work) };
    let mut cmd: *mut hfi_syncobj_query_cmd = (((&raw mut (*(query_work)).cmd)) as *mut hfi_syncobj_query_cmd);
    let mut context: *mut kgsl_context = (*(query_work)).context;
    let mut device: *mut kgsl_device = (*(context)).device;
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut obj: *mut cmd_list_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cmd_list_obj);
    let mut missing: bool = ((1 as i32)) != 0;
    mutex_lock((((&raw mut (*(hwsched)).mutex)) as *mut mutex));
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    {
        obj = { {
}
((((((((*((((&raw mut (*(hwsched)).cmd_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cmd_list_obj) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cmd_list_obj = { {
}
(((((((((*(obj)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cmd_list_obj) }; obj = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(obj)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(hwsched)).cmd_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut drawobj: *mut kgsl_drawobj = (*(obj)).drawobj;
            if (((((((*(drawobj)).r#type) as u64)) & ((4 as u64)))) == ((0 as u64))) {
                continue '__kf_loop_1;
            }
            if (((((*((*(drawobj)).context)).id) == (core::ptr::read_unaligned(((&raw mut (*(cmd)).gmu_ctxt_id)) as *const u32)))) && ((((*(drawobj)).timestamp) == (core::ptr::read_unaligned(((&raw mut (*(cmd)).sync_obj_ts)) as *const u32))))) {
                gen7_syncobj_query_reply(adreno_dev, drawobj, cmd);
                missing = ((0 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if missing {
        let mut drawctxt: *mut adreno_context = { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
        let mut hdr: *mut gmu_context_queue_header = ((((*(drawctxt)).gmu_context_queue).hostptr) as *mut gmu_context_queue_header);
        if ((timestamp_cmp(core::ptr::read_unaligned(((&raw mut (*(cmd)).sync_obj_ts)) as *const u32), core::ptr::read_volatile(((&raw mut (*(hdr)).sync_obj_ts)) as *const u32))) > ((0 as i32))) {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Missing sync object ctx:%d ts:%d retired:%d\n\0".as_ptr()) as *const u8), (*(context)).id, core::ptr::read_unaligned(((&raw mut (*(cmd)).sync_obj_ts)) as *const u32), core::ptr::read_volatile(((&raw mut (*(hdr)).sync_obj_ts)) as *const u32));
 };
            gmu_core_fault_snapshot(device, (((14 as i32)) as u32));
            gen7_hwsched_fault(adreno_dev, (((32 as u64)) as u32));
        }
    }
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    mutex_unlock((((&raw mut (*(hwsched)).mutex)) as *mut mutex));
    kgsl_context_put(context);
    kfree(((query_work) as *const core::ffi::c_void));
}

// source line 930
unsafe extern "C" fn gen7_trigger_syncobj_query(mut adreno_dev: *mut adreno_device, mut rcvd: *mut u32) {
    let mut query_work: *mut syncobj_query_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut syncobj_query_work);
    let mut cmd: *mut hfi_syncobj_query_cmd = ((rcvd) as *mut hfi_syncobj_query_cmd);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut ret: i32 = 0 as i32;
    trace_adreno_syncobj_query(core::ptr::read_unaligned(((&raw mut (*(cmd)).gmu_ctxt_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(cmd)).sync_obj_ts)) as *const u32), (((*(gpudev)).read_alwayson).unwrap_unchecked())(adreno_dev));
    _raw_read_lock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    context = ((idr_find((((((&raw mut (*(device)).context_idr)) as *mut idr)) as *const idr), ((core::ptr::read_unaligned(((&raw mut (*(cmd)).gmu_ctxt_id)) as *const u32)) as u64))) as *mut kgsl_context);
    ret = _kgsl_context_get(context);
    _raw_read_unlock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    if (!((ret) != 0)) {
        return;
    }
    query_work = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut syncobj_query_work);
    if (!(!(query_work).is_null())) {
        kgsl_context_put(context);
        return;
    }
    {
        memset((((((&raw mut (*(query_work)).work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(query_work)).work)) as *mut kthread_work))).node)) as *mut list_head));
        (*((((&raw mut (*(query_work)).work)) as *mut kthread_work))).func = Some(gen7_process_syncobj_query_work);
    }
    memcpy((((((&raw mut (*(query_work)).cmd)) as *mut hfi_syncobj_query_cmd)) as *mut core::ffi::c_void), ((cmd) as *const core::ffi::c_void), (32u64));
    (*(query_work)).context = context;
    kthread_queue_work((*(adreno_dev)).scheduler_worker, (((&raw mut (*(query_work)).work)) as *mut kthread_work));
}

// source line 990
unsafe extern "C" fn _enable_hw_fence_throttle(mut adreno_dev: *mut adreno_device) {
    let mut hfi: *mut gen7_hwsched_hfi = to_gen7_hwsched_hfi(adreno_dev);
    set_bit((0 as i64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *mut u64));
    set_bit((((1 as i32)) as i64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *mut u64));
    adreno_get_gpu_halt(adreno_dev);
    mod_timer((((&raw mut (*(hfi)).hw_fence_timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((200 as i32)) as u32)))));
}

// source line 1003
unsafe extern "C" fn _increment_hw_fence_unack_count(mut adreno_dev: *mut adreno_device) {
    let mut hfi: *mut gen7_hwsched_hfi = to_gen7_hwsched_hfi(adreno_dev);
    if (({ let __lp = ((&raw mut ((*(hfi)).hw_fence).unack_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }) == ((((20 as i32)) as u32))) {
        _enable_hw_fence_throttle(adreno_dev);
    }
}

// source line 1017
unsafe extern "C" fn _send_hw_fence_no_ack(mut adreno_dev: *mut adreno_device, mut entry: *mut adreno_hw_fence_entry) -> i32 {
    let mut hfi: *mut gen7_hwsched_hfi = to_gen7_hwsched_hfi(adreno_dev);
    let mut seqnum: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    seqnum = ((atomic_inc_return((((&raw mut ((*(hfi)).hw_fence).seqnum)) as *mut atomic_t))) as u32);
    core::ptr::write_unaligned(((&raw mut ((*(entry)).cmd).hdr)) as *mut u32, (((((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((seqnum) as u64)) << (((20 as i32)) as u32))) & ((4293918720 as u64))) } }) | ((3072 as u64)))) | (((core::ptr::read_unaligned(((&raw mut ((*(entry)).cmd).hdr)) as *const u32)) as u64)))) as u32));
    ret = gen7_hfi_cmdq_write(adreno_dev, (((((&raw mut (*(entry)).cmd)) as *mut hfi_hw_fence_info)) as *mut u32), (((48u64)) as u32));
    if (!((ret) != 0)) {
        _increment_hw_fence_unack_count(adreno_dev);
    }
    return ret;
}

// source line 1035
unsafe extern "C" fn _get_deferred_hw_fence(mut drawctxt: *mut adreno_context, mut ts: u32) -> *mut adreno_hw_fence_entry {
    let mut entry: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    let mut next: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    let mut deferred_hw_fence_entry: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    {
        { { let __v: *mut adreno_hw_fence_entry = { {
}
((((((((*((((&raw mut (*(drawctxt)).hw_fence_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(entry)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut adreno_hw_fence_entry = next; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(next)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(drawctxt)).hw_fence_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((timestamp_cmp(((core::ptr::read_unaligned(((&raw mut ((*(entry)).cmd).ts)) as *const u64)) as u32), ts)) > ((0 as i32))) {
                break '__kf_loop_1;
            }
            deferred_hw_fence_entry = entry;
            break '__kf_loop_1;
        }
    }
    spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    return deferred_hw_fence_entry;
}

// source line 1058
unsafe extern "C" fn _send_deferred_hw_fence(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context, mut entry: *mut adreno_hw_fence_entry, mut ts: u32) -> i32 {
    let mut retired: bool = (((((kgsl_check_timestamp((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((&raw mut (*(drawctxt)).base)) as *mut kgsl_context), ts)) as i32)) != 0) || ((((kgsl_context_is_bad((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context))) as i32)) != 0));
    let mut ret: i32 = (0 as i32);
    let mut flags: u32 = (0 as u32);
    if retired {
        { let __old = flags; let __nv = (__old | ((((1 as i32)) as u32))); flags = __nv; __nv };
    }
    ret = gen7_send_hw_fence_hfi_wait_ack(adreno_dev, entry, ((flags) as u64));
    if (ret) != 0 {
        return ret;
    }
    spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    if (!(retired)) {
        list_move_tail((((&raw mut (*(entry)).node)) as *mut list_head), (((&raw mut (*(drawctxt)).hw_fence_inflight_list)) as *mut list_head));
    } else {
        adreno_hwsched_remove_hw_fence_entry(adreno_dev, entry);
    }
    spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    return (0 as i32);
}

// source line 1087
unsafe extern "C" fn process_hw_fence_deferred_ctxt(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context, mut ts: u32) -> i32 {
    let mut deferred_hw_fence_entry: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    let mut ret: i32 = (0 as i32);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            deferred_hw_fence_entry = _get_deferred_hw_fence(drawctxt, ts);
            if (!(!(deferred_hw_fence_entry).is_null())) {
                break '__kf_loop_1;
            }
            ret = _send_deferred_hw_fence(adreno_dev, drawctxt, deferred_hw_fence_entry, ts);
            if (ret) != 0 {
                break '__kf_loop_1;
            }
        }
        if !(((deferred_hw_fence_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry)))) { break '__kf_loop_1; }
    }
    return ret;
}

// source line 1108
unsafe extern "C" fn _disable_hw_fence_throttle(mut adreno_dev: *mut adreno_device, mut clear_abort_bit: bool) {
    let mut hfi: *mut gen7_hwsched_hfi = to_gen7_hwsched_hfi(adreno_dev);
    let mut max: bool = false;
    spin_lock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
    ((*(hfi)).hw_fence).defer_drawctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    ((*(hfi)).hw_fence).defer_ts = (0 as u32);
    max = ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *const u64))) as i32) })) != 0;
    if max {
        clear_bit((0 as i64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *mut u64));
        clear_bit((((1 as i32)) as i64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *mut u64));
    }
    if clear_abort_bit {
        clear_bit((((2 as i32)) as i64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *mut u64));
    }
    spin_unlock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
    if max {
        adreno_put_gpu_halt(adreno_dev);
        adreno_scheduler_queue(adreno_dev);
        __wake_up((((&raw mut ((*(hfi)).hw_fence).unack_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
}

// source line 1135
unsafe extern "C" fn gen7_defer_hw_fence_work(mut work: *mut kthread_work) {
    let mut hfi: *mut gen7_hwsched_hfi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_hwsched_hfi);
    let mut gen7_hwsched: *mut gen7_hwsched_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_hwsched_device);
    let mut drawctxt: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut ts: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    '__lbl_unlock: {
        hfi = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1800 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen7_hwsched_hfi) };
        gen7_hwsched = { {
}
(((((((hfi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((19728 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen7_hwsched_device) };
        adreno_dev = (((&raw mut ((*(gen7_hwsched)).gen7_dev).adreno_dev)) as *mut adreno_device);
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        mutex_lock((((&raw mut ((*(adreno_dev)).hwsched).mutex)) as *mut mutex));
        mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
        spin_lock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
        drawctxt = ((*(hfi)).hw_fence).defer_drawctxt;
        ts = ((*(hfi)).hw_fence).defer_ts;
        spin_unlock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
        if (!(!(drawctxt).is_null())) {
            break '__lbl_unlock;
        }
        ret = process_hw_fence_deferred_ctxt(adreno_dev, drawctxt, ts);
        if (ret) != 0 {
            gen7_hwsched_fault(adreno_dev, (((32 as u64)) as u32));
            break '__lbl_unlock;
        }
        kgsl_context_put((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context));
        adreno_active_count_put(adreno_dev);
        _disable_hw_fence_throttle(adreno_dev, ((0 as i32)) != 0);
    } // label: unlock
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    mutex_unlock((((&raw mut ((*(adreno_dev)).hwsched).mutex)) as *mut mutex));
}

// source line 1183
unsafe extern "C" fn process_hw_fence_ack(mut adreno_dev: *mut adreno_device, mut received_hdr: u32) {
    let mut hfi: *mut gen7_hwsched_hfi = to_gen7_hwsched_hfi(adreno_dev);
    let mut drawctxt: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    spin_lock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
    if ((((hw_fence_ack).sent_hdr) != 0) && ((({ let __lp = ((&raw mut (hw_fence_ack).sent_hdr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((524288 as u64)))) as u32))); *__lp = __nv; __nv }) == ({ let __old = received_hdr; let __nv = (__old & ((((!((524288 as u64)))) as u32))); received_hdr = __nv; __nv })))) {
        spin_unlock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
        complete((((&raw mut (hw_fence_ack).complete)) as *mut completion));
        return;
    }
    { let __lp = ((&raw mut ((*(hfi)).hw_fence).unack_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if ((((*(hfi)).hw_fence).unack_count) > ((((20 as i32)) as u32))) {
        { {
}
_dev_err((((((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"unexpected hardware fence unack count:%d\n\0".as_ptr()) as *const u8), ((*(hfi)).hw_fence).unack_count);
 };
    }
    if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((((*(hfi)).hw_fence).unack_count) != ((((10 as i32)) as u32))))) {
        spin_unlock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
        return;
    }
    drawctxt = ((*(hfi)).hw_fence).defer_drawctxt;
    spin_unlock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
    timer_delete_sync((((&raw mut (*(hfi)).hw_fence_timer)) as *mut timer_list));
    if !(drawctxt).is_null() {
        {
            memset((((((&raw mut (*(hfi)).defer_hw_fence_work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(hfi)).defer_hw_fence_work)) as *mut kthread_work))).node)) as *mut list_head));
            (*((((&raw mut (*(hfi)).defer_hw_fence_work)) as *mut kthread_work))).func = Some(gen7_defer_hw_fence_work);
        }
        kthread_queue_work((*(adreno_dev)).scheduler_worker, (((&raw mut (*(hfi)).defer_hw_fence_work)) as *mut kthread_work));
        return;
    }
    _disable_hw_fence_throttle(adreno_dev, ((0 as i32)) != 0);
}

// source line 1231
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_hwsched_process_msgq(mut adreno_dev: *mut adreno_device) {
    let mut gmu: *mut gen7_gmu_device = to_gen7_gmu(adreno_dev);
    let mut hw_hfi: *mut gen7_hwsched_hfi = to_gen7_hwsched_hfi(adreno_dev);
    let mut rcvd: [u32; 19] = core::mem::zeroed::<[u32; 19]>();
    let mut next_hdr: u32 = 0 as u32;
    let mut r#type: u32 = 0 as u32;
    if (!(((((((*(hw_hfi)).irq_mask) as u64)) & ((1 as u64)))) != 0)) {
        return;
    }
    mutex_lock((((&raw mut (*(hw_hfi)).msgq_mutex)) as *mut mutex));
    {
        '__kf_loop_1: loop {
            next_hdr = peek_next_header(adreno_dev, gmu, (((1 as i32)) as u32));
            if (!((next_hdr) != 0)) {
                break '__kf_loop_1;
            }
            if ((((((next_hdr) >> (((16 as i32)) as u32))) & ((((15 as i32)) as u32)))) == ((((1 as i32)) as u32))) {
                r#type = (((1 as i32)) as u32);
            } else {
                r#type = ((next_hdr) & ((((255 as i32)) as u32)));
            }
            if ((r#type) != ((((150 as i32)) as u32))) {
                gen7_hfi_queue_read(gmu, (((1 as i32)) as u32), (((&raw mut (rcvd))) as *mut u32), (((76u64)) as u32));
            }
            match ((r#type) as i128) {
                1 => '__kf_sw_2: {
                    if (((((*((((&raw mut (rcvd))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((255 as i32)) as u32)))) == ((((151 as i32)) as u32))) {
                        process_hw_fence_ack(adreno_dev, (*((((&raw mut (rcvd))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
                    } else {
                        gen7_receive_ack_async(adreno_dev, (((((&raw mut (rcvd))) as *mut u32)) as *mut core::ffi::c_void));
                    }
                    break '__kf_sw_2;
                },
                150 => '__kf_sw_2: {
                    gen7_hfi_queue_read(gmu, (((1 as i32)) as u32), ((((*(adreno_dev)).hwsched).ctxt_bad) as *mut u32), (((1024 as i32)) as u32));
                    process_ctx_bad(adreno_dev);
                    break '__kf_sw_2;
                },
                133 => '__kf_sw_2: {
                    log_profiling_info(adreno_dev, (((&raw mut (rcvd))) as *mut u32));
                    adreno_scheduler_queue(adreno_dev);
                    break '__kf_sw_2;
                },
                153 => '__kf_sw_2: {
                    gen7_trigger_syncobj_query(adreno_dev, (((&raw mut (rcvd))) as *mut u32));
                    break '__kf_sw_2;
                },
                111 => '__kf_sw_2: {
                    {
                        let mut cmd: *mut hfi_gmu_cntr_release_cmd = (((((&raw mut (rcvd))) as *mut u32)) as *mut hfi_gmu_cntr_release_cmd);
                        adreno_perfcounter_put(adreno_dev, core::ptr::read_unaligned(((&raw mut (*(cmd)).group_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(cmd)).countable)) as *const u32), (((1 as i32)) as u32));
                        adreno_mark_for_coldboot(adreno_dev);
                    }
                    break '__kf_sw_2;
                },
                _ => {}
            }
        }
    }
    mutex_unlock((((&raw mut (*(hw_hfi)).msgq_mutex)) as *mut mutex));
}

// source line 1295
unsafe extern "C" fn process_log_block(mut adreno_dev: *mut adreno_device, mut data: *mut core::ffi::c_void) {
    let mut gmu: *mut gen7_gmu_device = to_gen7_gmu(adreno_dev);
    let mut cmd: *mut hfi_log_block = ((data) as *mut hfi_log_block);
    let mut log_event: *mut u32 = (((*((*(gmu)).gmu_log)).hostptr) as *mut u32);
    let mut start: u32 = 0 as u32;
    let mut end: u32 = 0 as u32;
    start = core::ptr::read_unaligned(((&raw mut (*(cmd)).start_index)) as *const u32);
    end = core::ptr::read_unaligned(((&raw mut (*(cmd)).stop_index)) as *const u32);
    { let __old = log_event; let __nv = __old.wrapping_offset((((start).wrapping_mul((((4 as i32)) as u32)))) as isize); log_event = __nv; __nv };
    '__kf_loop_1: while ((start) != (end)) {
        trace_gmu_event(log_event);
        { let __old = log_event; let __nv = __old.wrapping_offset(((4 as i32)) as isize); log_event = __nv; __nv };
        { let __old = start; let __nv = (__old).wrapping_add(1); start = __nv; __old };
    }
}

// source line 1313
unsafe extern "C" fn gen7_hwsched_process_dbgq(mut adreno_dev: *mut adreno_device, mut limited: bool) {
    let mut gmu: *mut gen7_gmu_device = to_gen7_gmu(adreno_dev);
    let mut rcvd: [u32; 19] = core::mem::zeroed::<[u32; 19]>();
    let mut recovery: bool = ((0 as i32)) != 0;
    '__kf_loop_1: while ((gen7_hfi_queue_read(gmu, (((2 as i32)) as u32), (((&raw mut (rcvd))) as *mut u32), (((76u64)) as u32))) > ((0 as i32))) {
        if (((((*((((&raw mut (rcvd))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((255 as i32)) as u32)))) == ((((100 as i32)) as u32))) {
            adreno_gen7_receive_err_req(gmu, (((((&raw mut (rcvd))) as *mut u32)) as *mut core::ffi::c_void));
            recovery = ((1 as i32)) != 0;
            break '__kf_loop_1;
        }
        if (((((*((((&raw mut (rcvd))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((255 as i32)) as u32)))) == ((((101 as i32)) as u32))) {
            adreno_gen7_receive_debug_req(gmu, (((((&raw mut (rcvd))) as *mut u32)) as *mut core::ffi::c_void));
        }
        if (((((*((((&raw mut (rcvd))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((255 as i32)) as u32)))) == ((((102 as i32)) as u32))) {
            process_log_block(adreno_dev, (((((&raw mut (rcvd))) as *mut u32)) as *mut core::ffi::c_void));
        }
        if limited {
            break '__kf_loop_1;
        }
    }
    if (!(recovery)) {
        return;
    }
    gen7_hwsched_fault(adreno_dev, (((32 as u64)) as u32));
}

// source line 1345
unsafe extern "C" fn gen7_hwsched_hfi_handler(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut adreno_dev: *mut adreno_device = ((data) as *mut adreno_device);
    let mut gmu: *mut gen7_gmu_device = to_gen7_gmu(adreno_dev);
    let mut hfi: *mut gen7_hwsched_hfi = to_gen7_hwsched_hfi(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut status: u32 = (0 as u32);
    gmu_core_regread(device, (((129426 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    gmu_core_regwrite(device, (((129425 as i32)) as u32), ((status) & ((*(hfi)).irq_mask)));
    if (!(((((((*(hfi)).irq_mask) as u64)) & ((1 as u64)))) != 0)) {
        { let __old = status; let __nv = (__old & ((((!((1 as u64)))) as u32))); status = __nv; __nv };
    }
    if (((((status) as u64)) & ((5 as u64)))) != 0 {
        __wake_up((((&raw mut (*(hfi)).f2h_wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        adreno_scheduler_queue(adreno_dev);
    }
    if (((((status) as u64)) & ((32768 as u64)))) != 0 {
        atomic_set((((&raw mut (*(gmu)).cm3_fault)) as *mut atomic_t), (1 as i32));
        {
            {
            }
            core::arch::asm!("dmb ishst", options(nostack));
        }
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_hwsched_hfi_handler\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU CM3 fault interrupt received\n\0".as_ptr()) as *const u8));
 };
            }
        }
        gen7_hwsched_fault(adreno_dev, (((32 as u64)) as u32));
    }
    { let __old = status; let __nv = (__old & ((((33554431 as u64)) as u32))); status = __nv; __nv };
    if (((status) & ((!((*(hfi)).irq_mask))))) != 0 {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_hwsched_hfi_handler\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Unhandled HFI interrupts 0x%x\n\0".as_ptr()) as *const u8), ((status) & ((!((*(hfi)).irq_mask)))));
 };
        }
    }
    return (((1 as i32)) as u32);
}

// source line 1397
unsafe extern "C" fn check_ack_failure(mut adreno_dev: *mut adreno_device, mut ack: *mut pending_cmd) -> i32 {
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ticks: u64 = (((*(gpudev)).read_alwayson).unwrap_unchecked())(adreno_dev);
    if (((*((((&raw mut (*(ack)).results)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) != ((4294967295 as u32))) {
        return (0 as i32);
    }
    { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"ACK error: sender id %d seqnum %d\n\0".as_ptr()) as *const u8), (((*(ack)).sent_hdr) & ((((255 as i32)) as u32))), (((((*(ack)).sent_hdr) >> (((20 as i32)) as u32))) & ((((4095 as i32)) as u32))));
 };
    {
        if (((((((*(device)).gmu_core).gf_panic) as u64)) & ((1024 as u64)))) != 0 {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU always on ticks: %llx\n\0".as_ptr()) as *const u8), ticks);
 };
            {
                __kabi_asm_msm_kgsl_adreno_gen7_hwsched_hfi_125();
                {
                    {
                    }
                    core::hint::unreachable_unchecked();
                }
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 1417
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_hfi_send_cmd_async(mut adreno_dev: *mut adreno_device, mut data: *mut core::ffi::c_void, mut size_bytes: u32) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gmu: *mut gen7_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_gmu_device);
    let mut hfi: *mut gen7_hwsched_hfi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_hwsched_hfi);
    let mut cmd: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut seqnum: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut pending_ack: pending_cmd = core::mem::zeroed::<pending_cmd>();
    '__lbl_done: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        gmu = to_gen7_gmu(adreno_dev);
        hfi = to_gen7_hwsched_hfi(adreno_dev);
        cmd = ((data) as *mut u32);
        seqnum = ((atomic_inc_return((((&raw mut ((*(gmu)).hfi).seqnum)) as *mut atomic_t))) as u32);
        (*(cmd)) = (((((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((seqnum) as u64)) << (((20 as i32)) as u32))) & ((4293918720 as u64))) } }) | ({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((((size_bytes) >> (((2 as i32)) as u32))) as u64)) << (((8 as i32)) as u32))) & ((65280 as u64))) } }))) | ((((*(cmd))) as u64)))) as u32);
        add_waiter(hfi, (*(cmd)), (((&raw mut (pending_ack))) as *mut pending_cmd));
        rc = gen7_hfi_cmdq_write(adreno_dev, cmd, size_bytes);
        if (rc) != 0 {
            break '__lbl_done;
        }
        rc = adreno_hwsched_wait_ack_completion(adreno_dev, (((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device), (((&raw mut (pending_ack))) as *mut pending_cmd), Some(gen7_hwsched_process_msgq));
        if (rc) != 0 {
            break '__lbl_done;
        }
        rc = check_ack_failure(adreno_dev, (((&raw mut (pending_ack))) as *mut pending_cmd));
    } // label: done
    del_waiter(hfi, (((&raw mut (pending_ack))) as *mut pending_cmd));
    return rc;
    0 as i32
}

// source line 1449
unsafe extern "C" fn init_queues(mut hfi: *mut gen7_hfi) {
    let mut gmuaddr: u32 = (*((*(hfi)).hfi_mem)).gmuaddr;
    let mut hfi_table: hfi_queue_table = { let mut __init: hfi_queue_table = core::mem::zeroed();
__init.qtbl_hdr.version = (0 as u32);
__init.qtbl_hdr.size = (((210 as u64)) as u32);
__init.qtbl_hdr.qhdr0_offset = (((6 as u64)) as u32);
__init.qtbl_hdr.qhdr_size = (((12 as u64)) as u32);
__init.qtbl_hdr.num_q = (((17 as i32)) as u32);
__init.qtbl_hdr.num_active_q = (((17 as i32)) as u32);
__init.qhdr[0].status = (((1 as i32)) as u32);
__init.qhdr[0].start_addr = ((((((gmuaddr) as u64)).wrapping_add((848 as u64)))) as u32);
__init.qhdr[0].r#type = (0 as u32);
__init.qhdr[0].queue_size = (((1024 as i32)) as u32);
__init.qhdr[0].msg_size = (0 as u32);
__init.qhdr[0].unused0 = (0 as u32);
__init.qhdr[0].unused1 = (0 as u32);
__init.qhdr[0].unused2 = (0 as u32);
__init.qhdr[0].unused3 = (0 as u32);
__init.qhdr[0].unused4 = (0 as u32);
__init.qhdr[0].read_index = (0 as u32);
__init.qhdr[0].write_index = (0 as u32);
__init.qhdr[1].status = (((1 as i32)) as u32);
__init.qhdr[1].start_addr = ((((((gmuaddr) as u64)).wrapping_add((4944 as u64)))) as u32);
__init.qhdr[1].r#type = (((1 as i32)) as u32);
__init.qhdr[1].queue_size = (((1024 as i32)) as u32);
__init.qhdr[1].msg_size = (0 as u32);
__init.qhdr[1].unused0 = (0 as u32);
__init.qhdr[1].unused1 = (0 as u32);
__init.qhdr[1].unused2 = (0 as u32);
__init.qhdr[1].unused3 = (0 as u32);
__init.qhdr[1].unused4 = (0 as u32);
__init.qhdr[1].read_index = (0 as u32);
__init.qhdr[1].write_index = (0 as u32);
__init.qhdr[2].status = (((1 as i32)) as u32);
__init.qhdr[2].start_addr = ((((((gmuaddr) as u64)).wrapping_add((9040 as u64)))) as u32);
__init.qhdr[2].r#type = (((2 as i32)) as u32);
__init.qhdr[2].queue_size = (((1024 as i32)) as u32);
__init.qhdr[2].msg_size = (0 as u32);
__init.qhdr[2].unused0 = (0 as u32);
__init.qhdr[2].unused1 = (0 as u32);
__init.qhdr[2].unused2 = (0 as u32);
__init.qhdr[2].unused3 = (0 as u32);
__init.qhdr[2].unused4 = (0 as u32);
__init.qhdr[2].read_index = (0 as u32);
__init.qhdr[2].write_index = (0 as u32);
__init.qhdr[3].status = (((1 as i32)) as u32);
__init.qhdr[3].start_addr = ((((((gmuaddr) as u64)).wrapping_add((13136 as u64)))) as u32);
__init.qhdr[3].r#type = (((3 as i32)) as u32);
__init.qhdr[3].queue_size = (((1024 as i32)) as u32);
__init.qhdr[3].msg_size = (0 as u32);
__init.qhdr[3].unused0 = (0 as u32);
__init.qhdr[3].unused1 = (0 as u32);
__init.qhdr[3].unused2 = (0 as u32);
__init.qhdr[3].unused3 = (0 as u32);
__init.qhdr[3].unused4 = (0 as u32);
__init.qhdr[3].read_index = (0 as u32);
__init.qhdr[3].write_index = (0 as u32);
__init.qhdr[4].status = (((1 as i32)) as u32);
__init.qhdr[4].start_addr = ((((((gmuaddr) as u64)).wrapping_add((17232 as u64)))) as u32);
__init.qhdr[4].r#type = (((4 as i32)) as u32);
__init.qhdr[4].queue_size = (((1024 as i32)) as u32);
__init.qhdr[4].msg_size = (0 as u32);
__init.qhdr[4].unused0 = (0 as u32);
__init.qhdr[4].unused1 = (0 as u32);
__init.qhdr[4].unused2 = (0 as u32);
__init.qhdr[4].unused3 = (0 as u32);
__init.qhdr[4].unused4 = (0 as u32);
__init.qhdr[4].read_index = (0 as u32);
__init.qhdr[4].write_index = (0 as u32);
__init.qhdr[5].status = (((1 as i32)) as u32);
__init.qhdr[5].start_addr = ((((((gmuaddr) as u64)).wrapping_add((21328 as u64)))) as u32);
__init.qhdr[5].r#type = (((5 as i32)) as u32);
__init.qhdr[5].queue_size = (((1024 as i32)) as u32);
__init.qhdr[5].msg_size = (0 as u32);
__init.qhdr[5].unused0 = (0 as u32);
__init.qhdr[5].unused1 = (0 as u32);
__init.qhdr[5].unused2 = (0 as u32);
__init.qhdr[5].unused3 = (0 as u32);
__init.qhdr[5].unused4 = (0 as u32);
__init.qhdr[5].read_index = (0 as u32);
__init.qhdr[5].write_index = (0 as u32);
__init.qhdr[6].status = (((1 as i32)) as u32);
__init.qhdr[6].start_addr = ((((((gmuaddr) as u64)).wrapping_add((25424 as u64)))) as u32);
__init.qhdr[6].r#type = (((6 as i32)) as u32);
__init.qhdr[6].queue_size = (((1024 as i32)) as u32);
__init.qhdr[6].msg_size = (0 as u32);
__init.qhdr[6].unused0 = (0 as u32);
__init.qhdr[6].unused1 = (0 as u32);
__init.qhdr[6].unused2 = (0 as u32);
__init.qhdr[6].unused3 = (0 as u32);
__init.qhdr[6].unused4 = (0 as u32);
__init.qhdr[6].read_index = (0 as u32);
__init.qhdr[6].write_index = (0 as u32);
__init.qhdr[7].status = (((1 as i32)) as u32);
__init.qhdr[7].start_addr = ((((((gmuaddr) as u64)).wrapping_add((29520 as u64)))) as u32);
__init.qhdr[7].r#type = (((263 as i32)) as u32);
__init.qhdr[7].queue_size = (((1024 as i32)) as u32);
__init.qhdr[7].msg_size = (0 as u32);
__init.qhdr[7].unused0 = (0 as u32);
__init.qhdr[7].unused1 = (0 as u32);
__init.qhdr[7].unused2 = (0 as u32);
__init.qhdr[7].unused3 = (0 as u32);
__init.qhdr[7].unused4 = (0 as u32);
__init.qhdr[7].read_index = (0 as u32);
__init.qhdr[7].write_index = (0 as u32);
__init.qhdr[8].status = (((1 as i32)) as u32);
__init.qhdr[8].start_addr = ((((((gmuaddr) as u64)).wrapping_add((33616 as u64)))) as u32);
__init.qhdr[8].r#type = (((264 as i32)) as u32);
__init.qhdr[8].queue_size = (((1024 as i32)) as u32);
__init.qhdr[8].msg_size = (0 as u32);
__init.qhdr[8].unused0 = (0 as u32);
__init.qhdr[8].unused1 = (0 as u32);
__init.qhdr[8].unused2 = (0 as u32);
__init.qhdr[8].unused3 = (0 as u32);
__init.qhdr[8].unused4 = (0 as u32);
__init.qhdr[8].read_index = (0 as u32);
__init.qhdr[8].write_index = (0 as u32);
__init.qhdr[9].status = (((1 as i32)) as u32);
__init.qhdr[9].start_addr = ((((((gmuaddr) as u64)).wrapping_add((37712 as u64)))) as u32);
__init.qhdr[9].r#type = (((265 as i32)) as u32);
__init.qhdr[9].queue_size = (((1024 as i32)) as u32);
__init.qhdr[9].msg_size = (0 as u32);
__init.qhdr[9].unused0 = (0 as u32);
__init.qhdr[9].unused1 = (0 as u32);
__init.qhdr[9].unused2 = (0 as u32);
__init.qhdr[9].unused3 = (0 as u32);
__init.qhdr[9].unused4 = (0 as u32);
__init.qhdr[9].read_index = (0 as u32);
__init.qhdr[9].write_index = (0 as u32);
__init.qhdr[10].status = (((1 as i32)) as u32);
__init.qhdr[10].start_addr = ((((((gmuaddr) as u64)).wrapping_add((41808 as u64)))) as u32);
__init.qhdr[10].r#type = (((266 as i32)) as u32);
__init.qhdr[10].queue_size = (((1024 as i32)) as u32);
__init.qhdr[10].msg_size = (0 as u32);
__init.qhdr[10].unused0 = (0 as u32);
__init.qhdr[10].unused1 = (0 as u32);
__init.qhdr[10].unused2 = (0 as u32);
__init.qhdr[10].unused3 = (0 as u32);
__init.qhdr[10].unused4 = (0 as u32);
__init.qhdr[10].read_index = (0 as u32);
__init.qhdr[10].write_index = (0 as u32);
__init.qhdr[11].status = (((1 as i32)) as u32);
__init.qhdr[11].start_addr = ((((((gmuaddr) as u64)).wrapping_add((45904 as u64)))) as u32);
__init.qhdr[11].r#type = (((523 as i32)) as u32);
__init.qhdr[11].queue_size = (((1024 as i32)) as u32);
__init.qhdr[11].msg_size = (0 as u32);
__init.qhdr[11].unused0 = (0 as u32);
__init.qhdr[11].unused1 = (0 as u32);
__init.qhdr[11].unused2 = (0 as u32);
__init.qhdr[11].unused3 = (0 as u32);
__init.qhdr[11].unused4 = (0 as u32);
__init.qhdr[11].read_index = (0 as u32);
__init.qhdr[11].write_index = (0 as u32);
__init.qhdr[12].status = (((1 as i32)) as u32);
__init.qhdr[12].start_addr = ((((((gmuaddr) as u64)).wrapping_add((50000 as u64)))) as u32);
__init.qhdr[12].r#type = (((524 as i32)) as u32);
__init.qhdr[12].queue_size = (((1024 as i32)) as u32);
__init.qhdr[12].msg_size = (0 as u32);
__init.qhdr[12].unused0 = (0 as u32);
__init.qhdr[12].unused1 = (0 as u32);
__init.qhdr[12].unused2 = (0 as u32);
__init.qhdr[12].unused3 = (0 as u32);
__init.qhdr[12].unused4 = (0 as u32);
__init.qhdr[12].read_index = (0 as u32);
__init.qhdr[12].write_index = (0 as u32);
__init.qhdr[13].status = (((1 as i32)) as u32);
__init.qhdr[13].start_addr = ((((((gmuaddr) as u64)).wrapping_add((54096 as u64)))) as u32);
__init.qhdr[13].r#type = (((525 as i32)) as u32);
__init.qhdr[13].queue_size = (((1024 as i32)) as u32);
__init.qhdr[13].msg_size = (0 as u32);
__init.qhdr[13].unused0 = (0 as u32);
__init.qhdr[13].unused1 = (0 as u32);
__init.qhdr[13].unused2 = (0 as u32);
__init.qhdr[13].unused3 = (0 as u32);
__init.qhdr[13].unused4 = (0 as u32);
__init.qhdr[13].read_index = (0 as u32);
__init.qhdr[13].write_index = (0 as u32);
__init.qhdr[14].status = (((1 as i32)) as u32);
__init.qhdr[14].start_addr = ((((((gmuaddr) as u64)).wrapping_add((58192 as u64)))) as u32);
__init.qhdr[14].r#type = (((782 as i32)) as u32);
__init.qhdr[14].queue_size = (((1024 as i32)) as u32);
__init.qhdr[14].msg_size = (0 as u32);
__init.qhdr[14].unused0 = (0 as u32);
__init.qhdr[14].unused1 = (0 as u32);
__init.qhdr[14].unused2 = (0 as u32);
__init.qhdr[14].unused3 = (0 as u32);
__init.qhdr[14].unused4 = (0 as u32);
__init.qhdr[14].read_index = (0 as u32);
__init.qhdr[14].write_index = (0 as u32);
__init.qhdr[15].status = (((1 as i32)) as u32);
__init.qhdr[15].start_addr = ((((((gmuaddr) as u64)).wrapping_add((62288 as u64)))) as u32);
__init.qhdr[15].r#type = (((783 as i32)) as u32);
__init.qhdr[15].queue_size = (((1024 as i32)) as u32);
__init.qhdr[15].msg_size = (0 as u32);
__init.qhdr[15].unused0 = (0 as u32);
__init.qhdr[15].unused1 = (0 as u32);
__init.qhdr[15].unused2 = (0 as u32);
__init.qhdr[15].unused3 = (0 as u32);
__init.qhdr[15].unused4 = (0 as u32);
__init.qhdr[15].read_index = (0 as u32);
__init.qhdr[15].write_index = (0 as u32);
__init.qhdr[16].status = (((1 as i32)) as u32);
__init.qhdr[16].start_addr = ((((((gmuaddr) as u64)).wrapping_add((66384 as u64)))) as u32);
__init.qhdr[16].r#type = (((1040 as i32)) as u32);
__init.qhdr[16].queue_size = (((1024 as i32)) as u32);
__init.qhdr[16].msg_size = (0 as u32);
__init.qhdr[16].unused0 = (0 as u32);
__init.qhdr[16].unused1 = (0 as u32);
__init.qhdr[16].unused2 = (0 as u32);
__init.qhdr[16].unused3 = (0 as u32);
__init.qhdr[16].unused4 = (0 as u32);
__init.qhdr[16].read_index = (0 as u32);
__init.qhdr[16].write_index = (0 as u32);
__init };
    memcpy((*((*(hfi)).hfi_mem)).hostptr, (((((&raw mut (hfi_table))) as *mut hfi_queue_table)) as *const core::ffi::c_void), (840u64));
}

// source line 1497
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_hwsched_hfi_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut hw_hfi: *mut gen7_hwsched_hfi = to_gen7_hwsched_hfi(adreno_dev);
    let mut hfi: *mut gen7_hfi = to_gen7_hfi(adreno_dev);
    if IS_ERR_OR_NULL((((*(hw_hfi)).big_ib) as *const core::ffi::c_void)) {
        (*(hw_hfi)).big_ib = gen7_reserve_gmu_kernel_block(to_gen7_gmu(adreno_dev), (0 as u32), (((24000 as u64)) as u32), (((4 as i32)) as u32), (0 as u32));
        if __kforge_is_err((((*(hw_hfi)).big_ib) as *const core::ffi::c_void)) {
            return ((__kforge_ptr_err((((*(hw_hfi)).big_ib) as *const core::ffi::c_void))) as i32);
        }
    }
    if ((((((*((*(adreno_dev)).gpucore)).features) & ((32768 as u64)))) != 0) && ((((IS_ERR_OR_NULL((((*(hw_hfi)).big_ib_recurring) as *const core::ffi::c_void))) as i32)) != 0)) {
        (*(hw_hfi)).big_ib_recurring = gen7_reserve_gmu_kernel_block(to_gen7_gmu(adreno_dev), (0 as u32), (((24000 as u64)) as u32), (((4 as i32)) as u32), (0 as u32));
        if __kforge_is_err((((*(hw_hfi)).big_ib_recurring) as *const core::ffi::c_void)) {
            return ((__kforge_ptr_err((((*(hw_hfi)).big_ib_recurring) as *const core::ffi::c_void))) as i32);
        }
    }
    if IS_ERR_OR_NULL((((*(hfi)).hfi_mem) as *const core::ffi::c_void)) {
        (*(hfi)).hfi_mem = gen7_reserve_gmu_kernel_block(to_gen7_gmu(adreno_dev), (0 as u32), (((70488 as u64)) as u32), (((4 as i32)) as u32), (0 as u32));
        if __kforge_is_err((((*(hfi)).hfi_mem) as *const core::ffi::c_void)) {
            return ((__kforge_ptr_err((((*(hfi)).hfi_mem) as *const core::ffi::c_void))) as i32);
        }
        init_queues(hfi);
    }
    if IS_ERR_OR_NULL((((*(hw_hfi)).f2h_task) as *const core::ffi::c_void)) {
        (*(hw_hfi)).f2h_task = { let mut __k: *mut task_struct = kthread_create_on_node(Some(hfi_f2h_main), ((adreno_dev) as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), ((b"gmu_f2h\0".as_ptr()) as *mut u8));
if (!(__kforge_is_err(((__k) as *const core::ffi::c_void)))) {
    wake_up_process(__k);
}
__k };
        if (!(__kforge_is_err((((*(hw_hfi)).f2h_task) as *const core::ffi::c_void)))) {
            sched_set_fifo((*(hw_hfi)).f2h_task);
        }
    }
    return PTR_ERR_OR_ZERO((((*(hw_hfi)).f2h_task) as *const core::ffi::c_void));
}

// source line 1539
unsafe extern "C" fn get_attrs(mut flags: u32) -> i32 {
    let mut attrs: i32 = (1 as i32);
    if (((((flags) as u64)) & ((16 as u64)))) != 0 {
        { let __old = attrs; let __nv = (__old | ((32 as i32))); attrs = __nv; __nv };
    }
    if (((((flags) as u64)) & ((32 as u64)))) != 0 {
        { let __old = attrs; let __nv = (__old | ((2 as i32))); attrs = __nv; __nv };
    }
    return attrs;
}

// source line 1552
unsafe extern "C" fn gmu_import_buffer(mut adreno_dev: *mut adreno_device, mut entry: *mut hfi_mem_alloc_entry) -> i32 {
    let mut gmu: *mut gen7_gmu_device = to_gen7_gmu(adreno_dev);
    let mut desc: *mut hfi_mem_alloc_desc = (((&raw mut (*(entry)).desc)) as *mut hfi_mem_alloc_desc);
    let mut vma_id: u32 = (((if (((((core::ptr::read_unaligned(((&raw mut (*(desc)).flags)) as *const u32)) as u64)) & ((128 as u64)))) != 0 { (1 as i32) } else { (4 as i32) })) as u32);
    return gen7_gmu_import_buffer(gmu, vma_id, (*(entry)).md, ((get_attrs(core::ptr::read_unaligned(((&raw mut (*(desc)).flags)) as *const u32))) as u32), core::ptr::read_unaligned(((&raw mut (*(desc)).align)) as *const u32));
}

// source line 1562
unsafe extern "C" fn lookup_mem_alloc_table(mut adreno_dev: *mut adreno_device, mut desc: *mut hfi_mem_alloc_desc) -> *mut hfi_mem_alloc_entry {
    let mut hw_hfi: *mut gen7_hwsched_hfi = to_gen7_hwsched_hfi(adreno_dev);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hw_hfi)).mem_alloc_entries))) { break '__kf_loop_1; }
            let mut entry: *mut hfi_mem_alloc_entry = (((((((&raw mut (*(hw_hfi)).mem_alloc_table)) as *mut hfi_mem_alloc_entry)).wrapping_offset((i) as isize))) as *mut hfi_mem_alloc_entry);
            if ((((core::ptr::read_unaligned(((&raw mut ((*(entry)).desc).mem_kind)) as *const u32)) == (core::ptr::read_unaligned(((&raw mut (*(desc)).mem_kind)) as *const u32)))) && (((core::ptr::read_unaligned(((&raw mut ((*(entry)).desc).gmu_mem_handle)) as *const u32)) == (core::ptr::read_unaligned(((&raw mut (*(desc)).gmu_mem_handle)) as *const u32))))) {
                return entry;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_mem_alloc_entry);
}

// source line 1579
unsafe extern "C" fn get_mem_alloc_entry(mut adreno_dev: *mut adreno_device, mut desc: *mut hfi_mem_alloc_desc) -> *mut hfi_mem_alloc_entry {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gmu_pdev_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut hfi: *mut gen7_hwsched_hfi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_hwsched_hfi);
    let mut entry: *mut hfi_mem_alloc_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_mem_alloc_entry);
    let mut gmu: *mut gen7_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_gmu_device);
    let mut flags: u64 = 0 as u64;
    let mut r#priv: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut memkind_string: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ret__1: i32 = 0 as i32;
    let mut ret__2: i32 = 0 as i32;
    '__lbl_done: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        gmu_pdev_dev = (((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device);
        hfi = to_gen7_hwsched_hfi(adreno_dev);
        entry = lookup_mem_alloc_table(adreno_dev, desc);
        gmu = to_gen7_gmu(adreno_dev);
        flags = (0 as u64);
        r#priv = (0 as u32);
        memkind_string = (if ((core::ptr::read_unaligned(((&raw mut (*(desc)).mem_kind)) as *const u32)) < ((((27 as i32)) as u32))) { (*((((&raw mut (hfi_memkind_strings))) as *const *const u8)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(desc)).mem_kind)) as *const u32)) as isize)) } else { ((b"UNKNOWN\0".as_ptr()) as *const u8) });
        if !(entry).is_null() {
            return entry;
        }
        if ((core::ptr::read_unaligned(((&raw mut (*(desc)).mem_kind)) as *const u32)) >= ((((27 as i32)) as u32))) {
            { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"Invalid mem kind: %d\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(desc)).mem_kind)) as *const u32));
 };
            return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut hfi_mem_alloc_entry);
        }
        if (((((*(hfi)).mem_alloc_entries) as u64)) == ((32 as u64))) {
            { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"Reached max mem alloc entries\n\0".as_ptr()) as *const u8));
 };
            return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut hfi_mem_alloc_entry);
        }
        entry = (((((((&raw mut (*(hfi)).mem_alloc_table)) as *mut hfi_mem_alloc_entry)).wrapping_offset(((*(hfi)).mem_alloc_entries) as isize))) as *mut hfi_mem_alloc_entry);
        memcpy((((((&raw mut (*(entry)).desc)) as *mut hfi_mem_alloc_desc)) as *mut core::ffi::c_void), ((desc) as *const core::ffi::c_void), (36u64));
        core::ptr::write_unaligned(((&raw mut ((*(entry)).desc).host_mem_handle)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(desc)).gmu_mem_handle)) as *const u32));
        if (((((core::ptr::read_unaligned(((&raw mut (*(desc)).flags)) as *const u32)) as u64)) & ((2 as u64)))) != 0 {
            { let __old = r#priv; let __nv = (__old | ((((64 as u64)) as u32))); r#priv = __nv; __nv };
        }
        if (!((((((core::ptr::read_unaligned(((&raw mut (*(desc)).flags)) as *const u32)) as u64)) & ((4 as u64)))) != 0)) {
            { let __old = flags; let __nv = (__old | ((16777216 as u64))); flags = __nv; __nv };
        }
        if (((((core::ptr::read_unaligned(((&raw mut (*(desc)).flags)) as *const u32)) as u64)) & ((4096 as u64)))) != 0 {
            { let __old = flags; let __nv = (__old | ((8 as u64))); flags = __nv; __nv };
        }
        if (((!((((((core::ptr::read_unaligned(((&raw mut (*(desc)).flags)) as *const u32)) as u64)) & ((1 as u64)))) != 0))) && (((core::ptr::read_unaligned(((&raw mut (*(desc)).mem_kind)) as *const u32)) != ((((23 as i32)) as u32))))) {
            if ((core::ptr::read_unaligned(((&raw mut (*(desc)).mem_kind)) as *const u32)) == ((((19 as i32)) as u32))) {
                (*(entry)).md = gen7_reserve_gmu_kernel_block_fixed(gmu, (0 as u32), core::ptr::read_unaligned(((&raw mut (*(desc)).size)) as *const u32), (((if (((((core::ptr::read_unaligned(((&raw mut (*(desc)).flags)) as *const u32)) as u64)) & ((128 as u64)))) != 0 { (1 as i32) } else { (4 as i32) })) as u32), ((b"qcom,ipc-core\0".as_ptr()) as *const u8), get_attrs(core::ptr::read_unaligned(((&raw mut (*(desc)).flags)) as *const u32)), core::ptr::read_unaligned(((&raw mut (*(desc)).align)) as *const u32));
            } else {
                (*(entry)).md = gen7_reserve_gmu_kernel_block(gmu, (0 as u32), core::ptr::read_unaligned(((&raw mut (*(desc)).size)) as *const u32), (((if (((((core::ptr::read_unaligned(((&raw mut (*(desc)).flags)) as *const u32)) as u64)) & ((128 as u64)))) != 0 { (1 as i32) } else { (4 as i32) })) as u32), core::ptr::read_unaligned(((&raw mut (*(desc)).align)) as *const u32));
            }
            if __kforge_is_err((((*(entry)).md) as *const core::ffi::c_void)) {
                ret__1 = ((__kforge_ptr_err((((*(entry)).md) as *const core::ffi::c_void))) as i32);
                memset(((entry) as *mut core::ffi::c_void), (0 as i32), (48u64));
                return ((__kforge_err_ptr((((ret__1) as i64)) as i64)) as *mut hfi_mem_alloc_entry);
            }
            core::ptr::write_unaligned(((&raw mut ((*(entry)).desc).size)) as *mut u32, (((*((*(entry)).md)).size) as u32));
            core::ptr::write_unaligned(((&raw mut ((*(entry)).desc).gmu_addr)) as *mut u32, (*((*(entry)).md)).gmuaddr);
            break '__lbl_done;
        }
        match ((core::ptr::read_unaligned(((&raw mut (*(desc)).mem_kind)) as *const u32)) as i128) {
            23 => '__kf_sw_1: {
                (*(entry)).md = (((&raw mut ((*(adreno_dev)).hwsched).hw_fence_md)) as *mut kgsl_memdesc);
                break '__kf_sw_1;
            },
            22 => '__kf_sw_1: {
                (*(entry)).md = (*(device)).memstore;
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                (*(entry)).md = kgsl_allocate_global(device, ((core::ptr::read_unaligned(((&raw mut (*(desc)).size)) as *const u32)) as u64), (0 as u32), flags, r#priv, memkind_string);
                break '__kf_sw_1;
            },
        }
        if __kforge_is_err((((*(entry)).md) as *const core::ffi::c_void)) {
            ret__2 = ((__kforge_ptr_err((((*(entry)).md) as *const core::ffi::c_void))) as i32);
            memset(((entry) as *mut core::ffi::c_void), (0 as i32), (48u64));
            return ((__kforge_err_ptr((((ret__2) as i64)) as i64)) as *mut hfi_mem_alloc_entry);
        }
        core::ptr::write_unaligned(((&raw mut ((*(entry)).desc).size)) as *mut u32, (((*((*(entry)).md)).size) as u32));
        core::ptr::write_unaligned(((&raw mut ((*(entry)).desc).gpu_addr)) as *mut u64, (*((*(entry)).md)).gpuaddr);
        if (!((((((core::ptr::read_unaligned(((&raw mut (*(desc)).flags)) as *const u32)) as u64)) & ((8 as u64)))) != 0)) {
            break '__lbl_done;
        }
        ret = gmu_import_buffer(adreno_dev, entry);
        if (ret) != 0 {
            { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"gpuaddr: 0x%llx size: %lld bytes lost\n\0".as_ptr()) as *const u8), (*((*(entry)).md)).gpuaddr, (*((*(entry)).md)).size);
 };
            memset(((entry) as *mut core::ffi::c_void), (0 as i32), (48u64));
            return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut hfi_mem_alloc_entry);
        }
        core::ptr::write_unaligned(((&raw mut ((*(entry)).desc).gmu_addr)) as *mut u32, (*((*(entry)).md)).gmuaddr);
    } // label: done
    { let __lp = ((&raw mut (*(hfi)).mem_alloc_entries)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return entry;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_mem_alloc_entry)
}

// source line 1701
unsafe extern "C" fn process_mem_alloc(mut adreno_dev: *mut adreno_device, mut mad: *mut hfi_mem_alloc_desc) -> i32 {
    let mut entry: *mut hfi_mem_alloc_entry = get_mem_alloc_entry(adreno_dev, mad);
    if __kforge_is_err(((entry) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((entry) as *const core::ffi::c_void))) as i32);
    }
    if !((*(entry)).md).is_null() {
        core::ptr::write_unaligned(((&raw mut (*(mad)).gpu_addr)) as *mut u64, (*((*(entry)).md)).gpuaddr);
        core::ptr::write_unaligned(((&raw mut (*(mad)).gmu_addr)) as *mut u32, (*((*(entry)).md)).gmuaddr);
    }
    core::ptr::write_unaligned(((&raw mut (*(mad)).host_mem_handle)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(mad)).gmu_mem_handle)) as *const u32));
    return (0 as i32);
}

// source line 1724
unsafe extern "C" fn mem_alloc_reply(mut adreno_dev: *mut adreno_device, mut rcvd: *mut core::ffi::c_void) -> i32 {
    let mut desc: hfi_mem_alloc_desc = { let mut __init: hfi_mem_alloc_desc = core::mem::zeroed();
__init.gpu_addr = (0 as u64);
__init };
    let mut out: hfi_mem_alloc_reply_cmd = { let mut __init: hfi_mem_alloc_reply_cmd = core::mem::zeroed();
__init.hdr = (0 as u32);
__init };
    let mut gmu: *mut gen7_gmu_device = to_gen7_gmu(adreno_dev);
    let mut seqnum: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    hfi_get_mem_alloc_desc(rcvd, (((&raw mut (desc))) as *mut hfi_mem_alloc_desc));
    ret = process_mem_alloc(adreno_dev, (((&raw mut (desc))) as *mut hfi_mem_alloc_desc));
    if (ret) != 0 {
        return ret;
    }
    memcpy((((((&raw mut (out).desc)) as *mut hfi_mem_alloc_desc)) as *mut core::ffi::c_void), (((((&raw mut (desc))) as *mut hfi_mem_alloc_desc)) as *const core::ffi::c_void), (36u64));
    core::ptr::write_unaligned(((&raw mut (out).hdr)) as *mut u32, (((65556 as i32)) as u32));
    seqnum = ((atomic_inc_return((((&raw mut ((*(gmu)).hfi).seqnum)) as *mut atomic_t))) as u32);
    core::ptr::write_unaligned(((&raw mut (out).hdr)) as *mut u32, (((((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((seqnum) as u64)) << (((20 as i32)) as u32))) & ((4293918720 as u64))) } }) | ((2816 as u64)))) | (((core::ptr::read_unaligned(((&raw mut (out).hdr)) as *const u32)) as u64)))) as u32));
    core::ptr::write_unaligned(((&raw mut (out).req_hdr)) as *mut u32, (*(((rcvd) as *mut u32))));
    return gen7_hfi_cmdq_write(adreno_dev, (((((&raw mut (out))) as *mut hfi_mem_alloc_reply_cmd)) as *mut u32), (((44u64)) as u32));
}

// source line 1750
unsafe extern "C" fn gmu_cntr_register_reply(mut adreno_dev: *mut adreno_device, mut rcvd: *mut core::ffi::c_void) -> i32 {
    let mut r#in: *mut hfi_gmu_cntr_register_cmd = ((rcvd) as *mut hfi_gmu_cntr_register_cmd);
    let mut out: hfi_gmu_cntr_register_reply_cmd = { let mut __init: hfi_gmu_cntr_register_reply_cmd = core::mem::zeroed();
__init.hdr = (0 as u32);
__init };
    let mut gmu: *mut gen7_gmu_device = to_gen7_gmu(adreno_dev);
    let mut lo: u32 = (0 as u32);
    let mut hi: u32 = (0 as u32);
    let mut seqnum: u32 = 0 as u32;
    adreno_perfcounter_get(adreno_dev, core::ptr::read_unaligned(((&raw mut (*(r#in)).group_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(r#in)).countable)) as *const u32), (((&raw mut (lo))) as *mut u32), (((&raw mut (hi))) as *mut u32), (((1 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (out).hdr)) as *mut u32, (((65646 as i32)) as u32));
    seqnum = ((atomic_inc_return((((&raw mut ((*(gmu)).hfi).seqnum)) as *mut atomic_t))) as u32);
    core::ptr::write_unaligned(((&raw mut (out).hdr)) as *mut u32, (((((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((seqnum) as u64)) << (((20 as i32)) as u32))) & ((4293918720 as u64))) } }) | ((1536 as u64)))) | (((core::ptr::read_unaligned(((&raw mut (out).hdr)) as *const u32)) as u64)))) as u32));
    core::ptr::write_unaligned(((&raw mut (out).req_hdr)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(r#in)).hdr)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (out).group_id)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(r#in)).group_id)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (out).countable)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(r#in)).countable)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (out).cntr_lo)) as *mut u32, ((lo) << (((2 as i32)) as u32)));
    core::ptr::write_unaligned(((&raw mut (out).cntr_hi)) as *mut u32, ((hi) << (((2 as i32)) as u32)));
    return gen7_hfi_cmdq_write(adreno_dev, (((((&raw mut (out))) as *mut hfi_gmu_cntr_register_reply_cmd)) as *mut u32), (((24u64)) as u32));
}

// source line 1777
unsafe extern "C" fn send_warmboot_start_msg(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut cmd: hfi_start_cmd = core::mem::zeroed::<hfi_start_cmd>();
    if (!((*(adreno_dev)).warmboot_enabled)) {
        return ret;
    }
    ret = _CMD_MSG_HDR((((&raw mut (cmd).hdr)) as *mut u32), (10 as i32), (4u64));
    if (ret) != 0 {
        return ret;
    }
    core::ptr::write_unaligned(((&raw mut (cmd).hdr)) as *mut u32, ((((((core::ptr::read_unaligned(((&raw mut (cmd).hdr)) as *const u32)) as u64)) | ((786432 as u64)))) as u32));
    return gen7_hfi_send_generic_req(adreno_dev, (((((&raw mut (cmd))) as *mut hfi_start_cmd)) as *mut core::ffi::c_void), (((4u64)) as u32));
}

// source line 1794
unsafe extern "C" fn send_start_msg(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut gen7_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_gmu_device);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gmu_pdev_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut seqnum: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut cmd: hfi_start_cmd = core::mem::zeroed::<hfi_start_cmd>();
    let mut rcvd: [u32; 19] = core::mem::zeroed::<[u32; 19]>();
    let mut pending_ack: pending_cmd = core::mem::zeroed::<pending_cmd>();
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                gmu = to_gen7_gmu(adreno_dev);
                device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
                gmu_pdev_dev = (((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device);
                rc = (0 as i32);
                pending_ack = { let mut __init: pending_cmd = core::mem::zeroed();
__init.sent_hdr = (0 as u32);
__init };
                ret = _CMD_MSG_HDR((((&raw mut (cmd).hdr)) as *mut u32), (10 as i32), (4u64));
                if (ret) != 0 {
                    return ret;
                }
                seqnum = ((atomic_inc_return((((&raw mut ((*(gmu)).hfi).seqnum)) as *mut atomic_t))) as u32);
                core::ptr::write_unaligned(((&raw mut (cmd).hdr)) as *mut u32, (((((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((seqnum) as u64)) << (((20 as i32)) as u32))) & ((4293918720 as u64))) } }) | ((256 as u64)))) | (((core::ptr::read_unaligned(((&raw mut (cmd).hdr)) as *const u32)) as u64)))) as u32));
                (pending_ack).sent_hdr = core::ptr::read_unaligned(((&raw mut (cmd).hdr)) as *const u32);
                rc = gen7_hfi_cmdq_write(adreno_dev, (((((&raw mut (cmd))) as *mut hfi_start_cmd)) as *mut u32), (((4u64)) as u32));
                if (rc) != 0 {
                    return rc;
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: poll
            1 => {
                rc = adreno_hwsched_poll_msg_queue_write_index(((*(gmu)).hfi).hfi_mem);
                if (rc) != 0 {
                    { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"Timed out processing MSG_START seqnum: %d\n\0".as_ptr()) as *const u8), seqnum);
 };
                    gmu_core_fault_snapshot(device, (((8 as i32)) as u32));
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                rc = gen7_hfi_queue_read(gmu, (((1 as i32)) as u32), (((&raw mut (rcvd))) as *mut u32), (((76u64)) as u32));
                if ((rc) <= ((0 as i32))) {
                    { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"MSG_START: payload error: %d\n\0".as_ptr()) as *const u8), rc);
 };
                    gmu_core_fault_snapshot(device, (((8 as i32)) as u32));
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                match (((((*((((&raw mut (rcvd))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((255 as i32)) as u32)))) as i128) {
                    20 => '__kf_sw_1: {
                        rc = mem_alloc_reply(adreno_dev, (((((&raw mut (rcvd))) as *mut u32)) as *mut core::ffi::c_void));
                        break '__kf_sw_1;
                    },
                    110 => '__kf_sw_1: {
                        rc = gmu_cntr_register_reply(adreno_dev, (((((&raw mut (rcvd))) as *mut u32)) as *mut core::ffi::c_void));
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        if (((((((*((((&raw mut (rcvd))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) >> (((16 as i32)) as u32))) & ((((15 as i32)) as u32)))) == ((((1 as i32)) as u32))) {
                            rc = gen7_receive_ack_cmd(gmu, (((((&raw mut (rcvd))) as *mut u32)) as *mut core::ffi::c_void), (((&raw mut (pending_ack))) as *mut pending_cmd));
                            if (!((rc) != 0)) {
                                rc = check_ack_failure(adreno_dev, (((&raw mut (pending_ack))) as *mut pending_cmd));
                            }
                            __kforge_lbl = 2; continue '__kforge_sm;
                        } else {
                            { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"MSG_START: unexpected response id:%d, type:%d\n\0".as_ptr()) as *const u8), (((*((((&raw mut (rcvd))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((255 as i32)) as u32))), (((((*((((&raw mut (rcvd))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) >> (((16 as i32)) as u32))) & ((((15 as i32)) as u32))));
 };
                            gmu_core_fault_snapshot(device, (((8 as i32)) as u32));
                            rc = ((22 as i32)).wrapping_neg();
                            __kforge_lbl = 2; continue '__kforge_sm;
                        }
                    },
                }
                if (!((rc) != 0)) {
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: done
            2 => {
                gmu_core_regwrite(device, (((129425 as i32)) as u32), (((1 as u64)) as u32));
                {
                    {
                    }
                    core::arch::asm!("dsb st", options(nostack));
                }
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1877
unsafe extern "C" fn reset_hfi_mem_records(mut adreno_dev: *mut adreno_device) {
    let mut hw_hfi: *mut gen7_hwsched_hfi = to_gen7_hwsched_hfi(adreno_dev);
    let mut md: *mut kgsl_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(hw_hfi)).mem_alloc_entries))) { break '__kf_loop_1; }
            let mut desc: *mut hfi_mem_alloc_desc = (((&raw mut ((*((((&raw mut (*(hw_hfi)).mem_alloc_table)) as *mut hfi_mem_alloc_entry)).wrapping_offset((i) as isize))).desc)) as *mut hfi_mem_alloc_desc);
            if (((((core::ptr::read_unaligned(((&raw mut (*(desc)).flags)) as *const u32)) as u64)) & ((512 as u64)))) != 0 {
                md = ((*((((&raw mut (*(hw_hfi)).mem_alloc_table)) as *mut hfi_mem_alloc_entry)).wrapping_offset((i) as isize))).md;
                memset((*(md)).hostptr, (0 as i32), (*(md)).size);
            }
        }
    }
}

// source line 1893
unsafe extern "C" fn reset_hfi_queues(mut adreno_dev: *mut adreno_device) {
    let mut gmu: *mut gen7_gmu_device = to_gen7_gmu(adreno_dev);
    let mut tbl: *mut hfi_queue_table = (((*(((*(gmu)).hfi).hfi_mem)).hostptr) as *mut hfi_queue_table);
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((17 as i32)) as u32)))) { break '__kf_loop_1; }
            let mut hdr: *mut hfi_queue_header = (((((((&raw mut (*(tbl)).qhdr)) as *mut hfi_queue_header)).wrapping_offset((i) as isize))) as *mut hfi_queue_header);
            if ((core::ptr::read_unaligned(((&raw mut (*(hdr)).status)) as *const u32)) == ((0 as u32))) {
                continue '__kf_loop_1;
            }
            core::ptr::write_volatile(((&raw mut (*(hdr)).read_index)) as *mut u32, core::ptr::read_volatile(((&raw mut (*(hdr)).write_index)) as *const u32));
        }
    }
}

// source line 1910
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_hwsched_hfi_stop(mut adreno_dev: *mut adreno_device) {
    let mut gmu: *mut gen7_gmu_device = to_gen7_gmu(adreno_dev);
    let mut hfi: *mut gen7_hwsched_hfi = to_gen7_hwsched_hfi(adreno_dev);
    { let __lp = ((&raw mut (*(hfi)).irq_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as u64)))) as u32))); *__lp = __nv; __nv };
    gen7_hwsched_process_msgq(adreno_dev);
    gen7_hwsched_process_dbgq(adreno_dev, ((0 as i32)) != 0);
    kgsl_pwrctrl_axi((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), ((0 as i32)) != 0);
    clear_bit((((2 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
    reset_hfi_mem_records(adreno_dev);
}

// source line 1938
unsafe extern "C" fn gen7_hwsched_enable_async_hfi(mut adreno_dev: *mut adreno_device) {
    let mut hfi: *mut gen7_hwsched_hfi = to_gen7_hwsched_hfi(adreno_dev);
    { let __lp = ((&raw mut (*(hfi)).irq_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
    gmu_core_regwrite((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((129427 as i32)) as u32), (!((*(hfi)).irq_mask)));
}

// source line 1948
unsafe extern "C" fn enable_preemption(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gen7_core: *const adreno_gen7_core = to_gen7_core(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut data: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (!(adreno_is_preemption_enabled(adreno_dev))) {
        return (0 as i32);
    }
    data = (((((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((*(adreno_dev)).preempt).preempt_level) as u64)) & ((3 as u64))) } }) | ({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((((*(adreno_dev)).preempt).usesgmem) as u64)) << (((2 as i32)) as u32))) & ((4 as u64))) } }))) | ({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((((*(adreno_dev)).preempt).skipsaverestore) as u64)) << (((3 as i32)) as u32))) & ((8 as u64))) } }))) as u32);
    ret = gen7_hfi_send_feature_ctrl(adreno_dev, (((2 as i32)) as u32), (((1 as i32)) as u32), data);
    if (ret) != 0 {
        return ret;
    }
    if !((*(gen7_core)).qos_value).is_null() {
        let mut i: i32 = 0 as i32;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                if (!(((*((*(gen7_core)).qos_value).wrapping_offset((i) as isize))) != 0)) {
                    continue '__kf_loop_1;
                }
                gen7_hfi_send_set_value(adreno_dev, (((123 as i32)) as u32), ((i) as u32), (*((*(gen7_core)).qos_value).wrapping_offset((i) as isize)));
            }
        }
    }
    if (((*(device)).pwrctrl).rt_bus_hint) != 0 {
        ret = gen7_hfi_send_set_value(adreno_dev, (((124 as i32)) as u32), (0 as u32), ((*(device)).pwrctrl).rt_bus_hint);
        if (ret) != 0 {
            ((*(device)).pwrctrl).rt_bus_hint = (0 as u32);
        }
    }
    return gen7_hfi_send_set_value(adreno_dev, (((117 as i32)) as u32), (((1 as i32)) as u32), (((160015 as u64)) as u32));
}

// source line 2002
unsafe extern "C" fn enable_gmu_stats(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut gen7_gmu_device = to_gen7_gmu(adreno_dev);
    let mut data: u32 = 0 as u32;
    if (!((*(gmu)).stats_enable)) {
        return (0 as i32);
    }
    data = (((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
(((((*(gmu)).stats_mask) as u64)) & ((16777215 as u64))) } }) | ({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
(((((((*(gmu)).stats_interval) as u64)) << (((24 as i32)) as u32))) & ((4278190080 as u64))) } }))) as u32);
    return gen7_hfi_send_feature_ctrl(adreno_dev, (((18 as i32)) as u32), (((1 as i32)) as u32), data);
}

// source line 2020
unsafe extern "C" fn gen7_hfi_send_perfcounter_feature_ctrl(mut adreno_dev: *mut adreno_device) -> i32 {
    if (*(adreno_dev)).perfcounter {
        return gen7_hfi_send_feature_ctrl(adreno_dev, (((26 as i32)) as u32), (0 as u32), (0 as u32));
    }
    return (0 as i32);
}

// source line 2035
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_hwsched_hfi_get_value(mut adreno_dev: *mut adreno_device, mut prop: u32) -> u32 {
    let mut gmu_pdev_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut cmd: hfi_get_value_cmd = core::mem::zeroed::<hfi_get_value_cmd>();
    let mut gmu: *mut gen7_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_gmu_device);
    let mut hfi: *mut gen7_hwsched_hfi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_hwsched_hfi);
    let mut pending_ack: pending_cmd = core::mem::zeroed::<pending_cmd>();
    let mut rc: i32 = 0 as i32;
    let mut seqnum: u32 = 0 as u32;
    '__lbl_done: {
        gmu_pdev_dev = (((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device);
        gmu = to_gen7_gmu(adreno_dev);
        hfi = to_gen7_hwsched_hfi(adreno_dev);
        rc = _CMD_MSG_HDR((((&raw mut (cmd).hdr)) as *mut u32), (12 as i32), (12u64));
        if (rc) != 0 {
            return (0 as u32);
        }
        seqnum = ((atomic_inc_return((((&raw mut ((*(gmu)).hfi).seqnum)) as *mut atomic_t))) as u32);
        core::ptr::write_unaligned(((&raw mut (cmd).hdr)) as *mut u32, (((((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((seqnum) as u64)) << (((20 as i32)) as u32))) & ((4293918720 as u64))) } }) | ((768 as u64)))) | (((core::ptr::read_unaligned(((&raw mut (cmd).hdr)) as *const u32)) as u64)))) as u32));
        core::ptr::write_unaligned(((&raw mut (cmd).r#type)) as *mut u32, prop);
        core::ptr::write_unaligned(((&raw mut (cmd).subtype)) as *mut u32, (0 as u32));
        add_waiter(hfi, core::ptr::read_unaligned(((&raw mut (cmd).hdr)) as *const u32), (((&raw mut (pending_ack))) as *mut pending_cmd));
        rc = gen7_hfi_cmdq_write(adreno_dev, (((((&raw mut (cmd))) as *mut hfi_get_value_cmd)) as *mut u32), (((12u64)) as u32));
        if (rc) != 0 {
            break '__lbl_done;
        }
        rc = adreno_hwsched_wait_ack_completion(adreno_dev, gmu_pdev_dev, (((&raw mut (pending_ack))) as *mut pending_cmd), Some(gen7_hwsched_process_msgq));
    } // label: done
    del_waiter(hfi, (((&raw mut (pending_ack))) as *mut pending_cmd));
    if (((rc) != 0) || ((((*((((&raw mut (pending_ack).results)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) == ((!((0 as u32))))))) {
        return (0 as u32);
    }
    return (*((((&raw mut (pending_ack).results)) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
    0 as u32
}

// source line 2072
unsafe extern "C" fn _context_queue_hw_fence_enable(mut adreno_dev: *mut adreno_device) {
    let mut gmu: *mut gen7_gmu_device = to_gen7_gmu(adreno_dev);
    if ((((((((*(gmu)).ver).hfi) >> (((16 as i32)) as u32))) & ((((4095 as i32)) as u32)))) >= ((((3 as i32)) as u32))) {
        if ((gen7_hfi_send_get_value(adreno_dev, (((121 as i32)) as u32), (0 as u32))) == ((1 as i32))) {
            set_bit((((3 as i32)) as i64), (((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as *mut u64));
            adreno_hwsched_register_hw_fence(adreno_dev);
        }
    }
}

// source line 2084
unsafe extern "C" fn gen7_hfi_send_hw_fence_feature_ctrl(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut ret: i32 = 0 as i32;
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwsched)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return (0 as i32);
    }
    ret = gen7_hfi_send_feature_ctrl(adreno_dev, (((25 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
    if (((ret) != 0) && (((ret) == (((2 as i32)).wrapping_neg())))) {
        { {
}
_dev_err((((((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU doesn't support HW_FENCE feature\n\0".as_ptr()) as *const u8));
 };
        adreno_hwsched_deregister_hw_fence(adreno_dev);
        return (0 as i32);
    }
    return ret;
}

// source line 2103
unsafe extern "C" fn gen7_hfi_send_dms_feature_ctrl(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((14 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((14 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return (0 as i32);
    }
    ret = gen7_hfi_send_feature_ctrl(adreno_dev, (((27 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
    if ((ret) == (((2 as i32)).wrapping_neg())) {
        { {
}
_dev_err((((((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU doesn't support DMS feature\n\0".as_ptr()) as *const u8));
 };
        clear_bit((((14 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
        (*(adreno_dev)).dms_enabled = ((0 as i32)) != 0;
        return (0 as i32);
    }
    return ret;
}

// source line 2122
unsafe extern "C" fn gen7_spin_idle_debug_lpac(mut adreno_dev: *mut adreno_device, mut str: *const u8) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut rptr: u32 = 0 as u32;
    let mut wptr: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut status3: u32 = 0 as u32;
    let mut intstatus: u32 = 0 as u32;
    let mut hwfault: u32 = 0 as u32;
    let mut val: bool = adreno_is_preemption_enabled(adreno_dev);
    { {
}
_dev_err((((*(device)).dev) as *const device), str);
 };
    kgsl_regread(device, (((2822 as i32)) as u32), (((&raw mut (rptr))) as *mut u32));
    kgsl_regread(device, (((2823 as i32)) as u32), (((&raw mut (wptr))) as *mut u32));
    kgsl_regread(device, (((528 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    kgsl_regread(device, (((531 as i32)) as u32), (((&raw mut (status3))) as *mut u32));
    kgsl_regread(device, (((513 as i32)) as u32), (((&raw mut (intstatus))) as *mut u32));
    kgsl_regread(device, (((2081 as i32)) as u32), (((&raw mut (hwfault))) as *mut u32));
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"LPAC rb=%d pos=%X/%X rbbm_status=%8.8X/%8.8X int_0_status=%8.8X\n\0".as_ptr()) as *const u8), (if (((val) as i32)) != 0 { (4 as i32) } else { (1 as i32) }), rptr, wptr, status, status3, intstatus);
 };
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b" hwfault=%8.8X\n\0".as_ptr()) as *const u8), hwfault);
 };
    kgsl_device_snapshot(device, (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context), (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context), ((0 as i32)) != 0);
}

// source line 2149
unsafe extern "C" fn gen7_hwsched_warmboot_possible(mut adreno_dev: *mut adreno_device) -> bool {
    let mut gmu: *mut gen7_gmu_device = to_gen7_gmu(adreno_dev);
    if ((((((((((*(adreno_dev)).warmboot_enabled) as i32)) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2161
unsafe extern "C" fn gen7_hwsched_hfi_send_warmboot_cmd(mut adreno_dev: *mut adreno_device, mut desc: *mut kgsl_memdesc, mut flag: u32, mut r#async: bool, mut ack: *mut pending_cmd) -> i32 {
    let mut cmd: hfi_warmboot_scratch_cmd = { let mut __init: hfi_warmboot_scratch_cmd = core::mem::zeroed();
__init.hdr = (0 as u32);
__init };
    let mut ret: i32 = 0 as i32;
    if (!((*(adreno_dev)).warmboot_enabled)) {
        return (0 as i32);
    }
    core::ptr::write_unaligned(((&raw mut (cmd).scratch_addr)) as *mut u32, (*(desc)).gmuaddr);
    core::ptr::write_unaligned(((&raw mut (cmd).scratch_size)) as *mut u32, (((*(desc)).size) as u32));
    core::ptr::write_unaligned(((&raw mut (cmd).flags)) as *mut u32, flag);
    ret = _CMD_MSG_HDR((((&raw mut (cmd).hdr)) as *mut u32), (154 as i32), (20u64));
    if (ret) != 0 {
        return ret;
    }
    if r#async {
        return gen7_hfi_send_cmd_async(adreno_dev, (((((&raw mut (cmd))) as *mut hfi_warmboot_scratch_cmd)) as *mut core::ffi::c_void), (((20u64)) as u32));
    }
    return gen7_hfi_send_generic_req_v5(adreno_dev, (((((&raw mut (cmd))) as *mut hfi_warmboot_scratch_cmd)) as *mut core::ffi::c_void), ack, (((20u64)) as u32));
}

// source line 2184
unsafe extern "C" fn gen7_hwsched_hfi_warmboot_gpu_cmd(mut adreno_dev: *mut adreno_device, mut ret_cmd: *mut pending_cmd) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gmu: *mut gen7_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_gmu_device);
    let mut hfi: *mut gen7_hwsched_hfi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_hwsched_hfi);
    let mut cmd: hfi_warmboot_scratch_cmd = core::mem::zeroed::<hfi_warmboot_scratch_cmd>();
    let mut ret: i32 = 0 as i32;
    let mut seqnum: u32 = 0 as u32;
    '__lbl_err: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        gmu = to_gen7_gmu(adreno_dev);
        hfi = to_gen7_hwsched_hfi(adreno_dev);
        cmd = { let mut __init: hfi_warmboot_scratch_cmd = core::mem::zeroed();
__init.scratch_addr = (*((*(gmu)).gpu_boot_scratch)).gmuaddr;
__init.scratch_size = (((*((*(gmu)).gpu_boot_scratch)).size) as u32);
__init.flags = (((1 as i32)) as u32);
__init };
        ret = (0 as i32);
        if (!((*(adreno_dev)).warmboot_enabled)) {
            return (0 as i32);
        }
        ret = _CMD_MSG_HDR((((&raw mut (cmd).hdr)) as *mut u32), (154 as i32), (20u64));
        if (ret) != 0 {
            return ret;
        }
        seqnum = ((atomic_inc_return((((&raw mut ((*(gmu)).hfi).seqnum)) as *mut atomic_t))) as u32);
        core::ptr::write_unaligned(((&raw mut (cmd).hdr)) as *mut u32, (((((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((seqnum) as u64)) << (((20 as i32)) as u32))) & ((4293918720 as u64))) } }) | ((1280 as u64)))) | (((core::ptr::read_unaligned(((&raw mut (cmd).hdr)) as *const u32)) as u64)))) as u32));
        add_waiter(hfi, core::ptr::read_unaligned(((&raw mut (cmd).hdr)) as *const u32), ret_cmd);
        ret = gen7_hfi_cmdq_write(adreno_dev, (((((&raw mut (cmd))) as *mut hfi_warmboot_scratch_cmd)) as *mut u32), (((20u64)) as u32));
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = adreno_hwsched_wait_ack_completion(adreno_dev, (((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device), ret_cmd, Some(gen7_hwsched_process_msgq));
    } // label: err
    del_waiter(hfi, ret_cmd);
    return ret;
    0 as i32
}

// source line 2222
unsafe extern "C" fn gen7_hwsched_warmboot_gpu(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut gen7_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_gmu_device);
    let mut ret_cmd: pending_cmd = core::mem::zeroed::<pending_cmd>();
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        gmu = to_gen7_gmu(adreno_dev);
        ret_cmd = { let mut __init: pending_cmd = core::mem::zeroed();
__init.sent_hdr = (0 as u32);
__init };
        ret = (0 as i32);
        ret = gen7_hwsched_hfi_warmboot_gpu_cmd(adreno_dev, (((&raw mut (ret_cmd))) as *mut pending_cmd));
        if (!((ret) != 0)) {
            return ret;
        }
        if (((((((*((((&raw mut (ret_cmd).results)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) >> (((16 as i32)) as u32))) & ((((15 as i32)) as u32)))) != ((((154 as i32)) as u32))) {
            break '__lbl_err;
        }
        match (((((((*((((&raw mut (ret_cmd).results)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) >> (((16 as i32)) as u32))) & ((((15 as i32)) as u32)))) as i128) {
            131 => '__kf_sw_1: {
                {
                    if (((*((((&raw mut (ret_cmd).results)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) == ((*(gmu)).cp_init_hdr)) {
                        gen7_spin_idle_debug(adreno_dev, ((b"CP initialization failed to idle\n\0".as_ptr()) as *const u8));
                    } else {
                        if (((*((((&raw mut (ret_cmd).results)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) == ((*(gmu)).switch_to_unsec_hdr)) {
                            gen7_spin_idle_debug(adreno_dev, ((b"Switch to unsecure failed to idle\n\0".as_ptr()) as *const u8));
                        }
                    }
                }
                break '__kf_sw_1;
            },
            135 => '__kf_sw_1: {
                gen7_spin_idle_debug_lpac(adreno_dev, ((b"LPAC CP initialization failed to idle\n\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            _ => {}
        }
    } // label: err
    clear_bit((((7 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
    gen7_disable_gpu_irq(adreno_dev);
    return ret;
    0 as i32
}

// source line 2257
unsafe extern "C" fn gen7_hwsched_coldboot_gpu(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut gen7_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_gmu_device);
    let mut hfi: *mut gen7_hfi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_hfi);
    let mut ack: pending_cmd = core::mem::zeroed::<pending_cmd>();
    let mut ret: i32 = 0 as i32;
    '__lbl_done: {
        gmu = to_gen7_gmu(adreno_dev);
        hfi = to_gen7_hfi(adreno_dev);
        ack = { let mut __init: pending_cmd = core::mem::zeroed();
__init.sent_hdr = (0 as u32);
__init };
        ret = (0 as i32);
        ret = gen7_hwsched_hfi_send_warmboot_cmd(adreno_dev, (*(gmu)).gpu_boot_scratch, (0 as u32), ((1 as i32)) != 0, (((&raw mut (ack))) as *mut pending_cmd));
        if (ret) != 0 {
            break '__lbl_done;
        }
        ret = gen7_hwsched_cp_init(adreno_dev);
        if (ret) != 0 {
            break '__lbl_done;
        }
        ret = gen7_hwsched_lpac_cp_init(adreno_dev);
        if (ret) != 0 {
            break '__lbl_done;
        }
        ret = gen7_hwsched_hfi_send_warmboot_cmd(adreno_dev, (*(gmu)).gpu_boot_scratch, (((2 as i32)) as u32), ((1 as i32)) != 0, (((&raw mut (ack))) as *mut pending_cmd));
        if (ret) != 0 {
            break '__lbl_done;
        }
        if (*(adreno_dev)).warmboot_enabled {
            set_bit((((7 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
        }
    } // label: done
    memset((((((&raw mut (*(hfi)).wb_set_record_bitmask)) as *mut u64)) as *mut core::ffi::c_void), (0 as i32), (24u64));
    if (ret) != 0 {
        gen7_disable_gpu_irq(adreno_dev);
    }
    return ret;
    0 as i32
}

// source line 2295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_hwsched_boot_gpu(mut adreno_dev: *mut adreno_device) -> i32 {
    if gen7_hwsched_warmboot_possible(adreno_dev) {
        return gen7_hwsched_warmboot_gpu(adreno_dev);
    } else {
        return gen7_hwsched_coldboot_gpu(adreno_dev);
    }
    0 as i32
}

// source line 2304
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_hwsched_warmboot_init_gmu(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut gen7_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_gmu_device);
    let mut ack: pending_cmd = core::mem::zeroed::<pending_cmd>();
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        gmu = to_gen7_gmu(adreno_dev);
        ack = { let mut __init: pending_cmd = core::mem::zeroed();
__init.sent_hdr = (0 as u32);
__init };
        ret = (0 as i32);
        ret = gen7_hwsched_hfi_send_warmboot_cmd(adreno_dev, (*(gmu)).gmu_init_scratch, (((1 as i32)) as u32), ((0 as i32)) != 0, (((&raw mut (ack))) as *mut pending_cmd));
        if (ret) != 0 {
            break '__lbl_err;
        }
        gen7_hwsched_enable_async_hfi(adreno_dev);
        set_bit((((2 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
        ret = kgsl_pwrctrl_setup_default_votes((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device));
    } // label: err
    if (ret) != 0 {
        clear_bit((((6 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
        clear_bit((((7 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
        gen7_hwsched_hfi_stop(adreno_dev);
    }
    return ret;
    0 as i32
}

// source line 2332
unsafe extern "C" fn warmboot_init_message_record_bitmask(mut adreno_dev: *mut adreno_device) {
    let mut hfi: *mut gen7_hfi = to_gen7_hfi(adreno_dev);
    if (!((*(adreno_dev)).warmboot_enabled)) {
        return;
    }
    memset((((((&raw mut (*(hfi)).wb_set_record_bitmask)) as *mut u64)) as *mut core::ffi::c_void), (255 as i32), (24u64));
    clear_bit((((154 as i32)) as i64), (((((&raw mut (*(hfi)).wb_set_record_bitmask)) as *mut u64)) as *mut u64));
    clear_bit((((10 as i32)) as i64), (((((&raw mut (*(hfi)).wb_set_record_bitmask)) as *mut u64)) as *mut u64));
    clear_bit((((12 as i32)) as i64), (((((&raw mut (*(hfi)).wb_set_record_bitmask)) as *mut u64)) as *mut u64));
    clear_bit((((30 as i32)) as i64), (((((&raw mut (*(hfi)).wb_set_record_bitmask)) as *mut u64)) as *mut u64));
}

// source line 2349
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_hwsched_hfi_start(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut gen7_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_gmu_device);
    let mut ack: pending_cmd = core::mem::zeroed::<pending_cmd>();
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        gmu = to_gen7_gmu(adreno_dev);
        ack = { let mut __init: pending_cmd = core::mem::zeroed();
__init.sent_hdr = (0 as u32);
__init };
        reset_hfi_queues(adreno_dev);
        ret = gen7_gmu_hfi_start(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        if gen7_hwsched_warmboot_possible(adreno_dev) {
            return gen7_hwsched_warmboot_init_gmu(adreno_dev);
        }
        if ((((((*((*(adreno_dev)).gpucore)).features) & ((524288 as u64)))) != 0) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            if ((gen7_hfi_send_get_value(adreno_dev, (((125 as i32)) as u32), (0 as u32))) == ((1 as i32))) {
                (*(adreno_dev)).warmboot_enabled = ((1 as i32)) != 0;
            }
        }
        warmboot_init_message_record_bitmask(adreno_dev);
        clear_bit((((6 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
        clear_bit((((7 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
        ret = gen7_hwsched_hfi_send_warmboot_cmd(adreno_dev, (*(gmu)).gmu_init_scratch, (0 as u32), ((0 as i32)) != 0, (((&raw mut (ack))) as *mut pending_cmd));
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = gen7_hfi_send_gpu_perf_table(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = gen7_hfi_send_generic_req(adreno_dev, (((((&raw mut ((*(gmu)).hfi).bw_table)) as *mut hfi_bwtable_cmd)) as *mut core::ffi::c_void), (((640u64)) as u32));
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = gen7_hfi_send_acd_feature_ctrl(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = gen7_hfi_send_bcl_feature_ctrl(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = gen7_hfi_send_clx_feature_ctrl(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = gen7_hfi_send_ifpc_feature_ctrl(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = gen7_hfi_send_feature_ctrl(adreno_dev, (((1 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = gen7_hfi_send_feature_ctrl(adreno_dev, (((16 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
        if (ret) != 0 {
            break '__lbl_err;
        }
        if ((((*((*(adreno_dev)).gpucore)).features) & ((32768 as u64)))) != 0 {
            ret = gen7_hfi_send_feature_ctrl(adreno_dev, (((23 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
            if (ret) != 0 {
                break '__lbl_err;
            }
        }
        ret = gen7_hfi_send_perfcounter_feature_ctrl(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = gen7_hfi_send_dms_feature_ctrl(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        if adreno_long_ib_detect(adreno_dev) {
            ret = gen7_hfi_send_feature_ctrl(adreno_dev, (((17 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
            if (ret) != 0 {
                break '__lbl_err;
            }
        }
        enable_gmu_stats(adreno_dev);
        if (*(gmu)).log_stream_enable {
            gen7_hfi_send_set_value(adreno_dev, (((119 as i32)) as u32), (0 as u32), (((1 as i32)) as u32));
        }
        if ((*(gmu)).log_group_mask) != 0 {
            gen7_hfi_send_set_value(adreno_dev, (((111 as i32)) as u32), (0 as u32), (*(gmu)).log_group_mask);
        }
        ret = gen7_hfi_send_core_fw_start(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            _context_queue_hw_fence_enable(adreno_dev);
        }
        ret = gen7_hfi_send_hw_fence_feature_ctrl(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = enable_preemption(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = gen7_hfi_send_lpac_feature_ctrl(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        if ((((*((*(adreno_dev)).gpucore)).features) & ((262144 as u64)))) != 0 {
            ret = gen7_hfi_send_feature_ctrl(adreno_dev, (((29 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
            if (ret) != 0 {
                break '__lbl_err;
            }
        }
        ret = send_start_msg(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = send_warmboot_start_msg(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        gen7_hwsched_enable_async_hfi(adreno_dev);
        set_bit((((2 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
        ret = gen7_hwsched_hfi_send_warmboot_cmd(adreno_dev, (*(gmu)).gmu_init_scratch, (((2 as i32)) as u32), ((1 as i32)) != 0, (((&raw mut (ack))) as *mut pending_cmd));
        if (ret) != 0 {
            break '__lbl_err;
        }
        if (*(adreno_dev)).warmboot_enabled {
            set_bit((((6 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
        }
        ret = kgsl_pwrctrl_setup_default_votes((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device));
    } // label: err
    if (ret) != 0 {
        gen7_hwsched_hfi_stop(adreno_dev);
    }
    return ret;
    0 as i32
}

// source line 2510
unsafe extern "C" fn submit_raw_cmds(mut adreno_dev: *mut adreno_device, mut cmds: *mut core::ffi::c_void, mut size_bytes: u32, mut str: *const u8) -> i32 {
    let mut ret: i32 = gen7_hfi_send_cmd_async(adreno_dev, cmds, size_bytes);
    if (ret) != 0 {
        return ret;
    }
    ret = gmu_core_timed_poll_check((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((146188 as i32)) as u32), (0 as u32), (((200 as i32)) as u32), (((8388608 as u64)) as u32));
    if (ret) != 0 {
        gen7_spin_idle_debug(adreno_dev, str);
    }
    return ret;
}

// source line 2527
unsafe extern "C" fn submit_lpac_raw_cmds(mut adreno_dev: *mut adreno_device, mut cmds: *mut core::ffi::c_void, mut size_bytes: u32, mut str: *const u8) -> i32 {
    let mut ret: i32 = gen7_hfi_send_cmd_async(adreno_dev, cmds, size_bytes);
    if (ret) != 0 {
        return ret;
    }
    ret = gmu_core_timed_poll_check((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((146224 as i32)) as u32), (0 as u32), (((200 as i32)) as u32), (((8388608 as u64)) as u32));
    if (ret) != 0 {
        gen7_spin_idle_debug_lpac(adreno_dev, str);
    }
    return ret;
}

// source line 2544
unsafe extern "C" fn cp_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut gen7_gmu_device = to_gen7_gmu(adreno_dev);
    let mut cmds: [u32; 11] = core::mem::zeroed::<[u32; 11]>();
    let mut ret: i32 = (0 as i32);
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((131 as i32)) as u32);
    gen7_cp_init_cmds(adreno_dev, (((((((&raw mut (cmds))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32));
    ret = submit_raw_cmds(adreno_dev, (((((&raw mut (cmds))) as *mut u32)) as *mut core::ffi::c_void), (((44u64)) as u32), ((b"CP initialization failed to idle\n\0".as_ptr()) as *const u8));
    (*(gmu)).cp_init_hdr = (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    return ret;
}

// source line 2563
unsafe extern "C" fn send_switch_to_unsecure(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut gen7_gmu_device = to_gen7_gmu(adreno_dev);
    let mut cmds: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut ret: i32 = (0 as i32);
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((131 as i32)) as u32);
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = cp_type7_packet((((102 as i32)) as u32), (((1 as i32)) as u32));
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (0 as u32);
    ret = submit_raw_cmds(adreno_dev, (((((&raw mut (cmds))) as *mut u32)) as *mut core::ffi::c_void), (((12u64)) as u32), ((b"Switch to unsecure failed to idle\n\0".as_ptr()) as *const u8));
    (*(gmu)).switch_to_unsec_hdr = (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    return ret;
}

// source line 2583
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_hwsched_cp_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gen7_core: *const adreno_gen7_core = to_gen7_core(adreno_dev);
    let mut ret: i32 = cp_init(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = adreno_zap_shader_load(adreno_dev, (*(gen7_core)).zap_name);
    if (ret) != 0 {
        return ret;
    }
    if (!(((*(adreno_dev)).zap_loaded) != 0)) {
        kgsl_regwrite((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((62464 as i32)) as u32), (0 as u32));
    } else {
        ret = send_switch_to_unsecure(adreno_dev);
    }
    return ret;
}

// source line 2605
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_hwsched_lpac_cp_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut cmds: [u32; 11] = core::mem::zeroed::<[u32; 11]>();
    if (!((*(adreno_dev)).lpac_enabled)) {
        return (0 as i32);
    }
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((135 as i32)) as u32);
    gen7_cp_init_cmds(adreno_dev, (((((((&raw mut (cmds))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32));
    return submit_lpac_raw_cmds(adreno_dev, (((((&raw mut (cmds))) as *mut u32)) as *mut core::ffi::c_void), (((44u64)) as u32), ((b"LPAC CP initialization failed to idle\n\0".as_ptr()) as *const u8));
}

// source line 2620
unsafe extern "C" fn hfi_f2h_main(mut arg: *mut core::ffi::c_void) -> i32 {
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut hfi: *mut gen7_hwsched_hfi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_hwsched_hfi);
    let mut gmu: *mut gen7_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_gmu_device);
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                adreno_dev = ((arg) as *mut adreno_device);
                device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
                hfi = to_gen7_hwsched_hfi(adreno_dev);
                gmu = to_gen7_gmu(adreno_dev);
                '__kf_loop_1: while (!(kthread_should_stop())) {
                    { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((((((kthread_should_stop()) as i32)) != 0) || (((((((((((((*(hfi)).irq_mask) as u64)) & ((1 as u64)))) != 0) && ((!(is_queue_empty(adreno_dev, (((1 as i32)) as u32))))))) || ((!(gmu_core_is_trace_empty((((*(((*(gmu)).trace).md)).hostptr) as *mut gmu_trace_header))))))) || ((!(is_queue_empty(adreno_dev, (((2 as i32)) as u32)))))))))) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_202: loop {
        __int = prepare_to_wait_event((((&raw mut (*(hfi)).f2h_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (((((kthread_should_stop()) as i32)) != 0) || (((((((((((((*(hfi)).irq_mask) as u64)) & ((1 as u64)))) != 0) && ((!(is_queue_empty(adreno_dev, (((1 as i32)) as u32))))))) || ((!(gmu_core_is_trace_empty((((*(((*(gmu)).trace).md)).hostptr) as *mut gmu_trace_header))))))) || ((!(is_queue_empty(adreno_dev, (((2 as i32)) as u32)))))))) {
            break '__kf_loop_202;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (((((kthread_should_stop()) as i32)) != 0) || (((((((((((((*(hfi)).irq_mask) as u64)) & ((1 as u64)))) != 0) && ((!(is_queue_empty(adreno_dev, (((1 as i32)) as u32))))))) || ((!(gmu_core_is_trace_empty((((*(((*(gmu)).trace).md)).hostptr) as *mut gmu_trace_header))))))) || ((!(is_queue_empty(adreno_dev, (((2 as i32)) as u32)))))))) {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (*(hfi)).f2h_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret };
                    if kthread_should_stop() {
                        break '__kf_loop_1;
                    }
                    gen7_hwsched_process_msgq(adreno_dev);
                    gmu_core_process_trace_data((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device), (((&raw mut (*(gmu)).trace)) as *mut kgsl_gmu_trace));
                    gen7_hwsched_process_dbgq(adreno_dev, ((1 as i32)) != 0);
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 2649
unsafe extern "C" fn gen7_hwsched_hw_fence_timeout(mut work: *mut work_struct) {
    let mut hfi: *mut gen7_hwsched_hfi = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1752 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen7_hwsched_hfi) };
    let mut gen7_hw_dev: *mut gen7_hwsched_device = { {
}
(((((((hfi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((19728 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen7_hwsched_device) };
    let mut adreno_dev: *mut adreno_device = (((&raw mut ((*(gen7_hw_dev)).gen7_dev).adreno_dev)) as *mut adreno_device);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut unack_count: u32 = 0 as u32;
    let mut ts: u32 = 0 as u32;
    let mut drawctxt: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut fault: bool = false;
    gen7_hwsched_process_msgq(adreno_dev);
    spin_lock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
    unack_count = ((*(hfi)).hw_fence).unack_count;
    fault = ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *const u64))) as i32) })) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *const u64))) as i32) })) != 0))) && (((unack_count) > ((((10 as i32)) as u32)))));
    drawctxt = ((*(hfi)).hw_fence).defer_drawctxt;
    ts = ((*(hfi)).hw_fence).defer_ts;
    spin_unlock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
    if (!(fault)) {
        return;
    }
    { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Hardware fence unack(%d) timeout\n\0".as_ptr()) as *const u8), unack_count);
 };
    if !(drawctxt).is_null() {
        let mut proc_priv: *mut kgsl_process_private = ((*(drawctxt)).base).proc_priv;
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Hardware fence got deferred for ctx:%d ts:%d pid:%d proc:%s\n\0".as_ptr()) as *const u8), ((*(drawctxt)).base).id, ts, pid_nr((*(proc_priv)).pid), (((&raw mut (*(proc_priv)).comm)) as *mut u8));
 };
    }
    gen7_hwsched_fault(adreno_dev, (((32 as u64)) as u32));
}

// source line 2692
unsafe extern "C" fn gen7_hwsched_hw_fence_timer(mut t: *mut timer_list) {
    let mut hfi: *mut gen7_hwsched_hfi = { {
}
(((((((t) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1712 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen7_hwsched_hfi) };
    kgsl_schedule_work((((&raw mut (*(hfi)).hw_fence_ws)) as *mut work_struct));
}

// source line 2699
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_hwsched_hfi_probe(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu: *mut gen7_gmu_device = to_gen7_gmu(adreno_dev);
    let mut hw_hfi: *mut gen7_hwsched_hfi = to_gen7_hwsched_hfi(adreno_dev);
    ((*(gmu)).hfi).irq = kgsl_request_irq(((*(device)).gmu_core).pdev, ((b"hfi\0".as_ptr()) as *const u8), Some(gen7_hwsched_hfi_handler), ((adreno_dev) as *mut core::ffi::c_void));
    if ((((*(gmu)).hfi).irq) < ((0 as i32))) {
        return ((*(gmu)).hfi).irq;
    }
    (*(hw_hfi)).irq_mask = (((32774 as u64)) as u32);
    {
        (*((((&raw mut (*(hw_hfi)).msglock)) as *mut rwlock))) = { let mut __init: rwlock = core::mem::zeroed();
__init.raw_lock.cnts.counter = (0 as i32);
__init.raw_lock.wait_lock.val.counter = (0 as i32);
__init };
    }
    INIT_LIST_HEAD((((&raw mut (*(hw_hfi)).msglist)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(hw_hfi)).detached_hw_fence_list)) as *mut list_head));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (*(hw_hfi)).f2h_wq)) as *mut wait_queue_head), ((b"&hw_hfi->f2h_wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut ((*(hw_hfi)).hw_fence).unack_wq)) as *mut wait_queue_head), ((b"&hw_hfi->hw_fence.unack_wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        spinlock_check((((&raw mut ((*(hw_hfi)).hw_fence).lock)) as *mut spinlock));
        (*((((&raw mut ((*(hw_hfi)).hw_fence).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(hw_hfi)).msgq_mutex)) as *mut mutex), ((b"&hw_hfi->msgq_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(hw_hfi)).hw_fence_ws)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(hw_hfi)).hw_fence_ws)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(hw_hfi)).hw_fence_ws)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(hw_hfi)).hw_fence_ws)) as *mut work_struct))).func = Some(gen7_hwsched_hw_fence_timeout);
        }
    }
    timer_init_key((((&raw mut (*(hw_hfi)).hw_fence_timer)) as *mut timer_list), Some(gen7_hwsched_hw_fence_timer), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    return (0 as i32);
}

// source line 2732
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_hwsched_hfi_remove(mut adreno_dev: *mut adreno_device) {
    let mut hw_hfi: *mut gen7_hwsched_hfi = to_gen7_hwsched_hfi(adreno_dev);
    if !((*(hw_hfi)).f2h_task).is_null() {
        kthread_stop((*(hw_hfi)).f2h_task);
    }
}

// source line 2740
unsafe extern "C" fn init_gmu_context_queue(mut drawctxt: *mut adreno_context) {
    let mut md: *mut kgsl_memdesc = (((&raw mut (*(drawctxt)).gmu_context_queue)) as *mut kgsl_memdesc);
    let mut hdr: *mut gmu_context_queue_header = (((*(md)).hostptr) as *mut gmu_context_queue_header);
    core::ptr::write_unaligned(((&raw mut (*(hdr)).start_addr)) as *mut u32, (((((((*(md)).gmuaddr) as u64)).wrapping_add((48u64)))) as u32));
    core::ptr::write_unaligned(((&raw mut (*(hdr)).queue_size)) as *mut u32, (((((((*(md)).size).wrapping_sub((48u64)))) >> (((2 as i32)) as u32))) as u32));
    core::ptr::write_unaligned(((&raw mut (*(hdr)).hw_fence_buffer_va)) as *mut u32, ((*(drawctxt)).gmu_hw_fence_queue).gmuaddr);
    core::ptr::write_unaligned(((&raw mut (*(hdr)).hw_fence_buffer_size)) as *mut u32, ((((*(drawctxt)).gmu_hw_fence_queue).size) as u32));
}

// source line 2751
unsafe extern "C" fn get_dq_id(mut adreno_dev: *mut adreno_device, mut context: *mut kgsl_context) -> u32 {
    let mut info: *mut dq_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dq_info);
    let mut next: u32 = 0 as u32;
    let mut priority: u32 = adreno_get_level(context);
    if (*(adreno_dev)).lpac_enabled {
        info = (((((((&raw mut (gen7_hfi_dqs_lpac))) as *mut dq_info)).wrapping_offset((priority) as isize))) as *mut dq_info);
    } else {
        info = (((((((&raw mut (gen7_hfi_dqs))) as *mut dq_info)).wrapping_offset((priority) as isize))) as *mut dq_info);
    }
    next = (((*(info)).base_dq_id).wrapping_add((*(info)).offset));
    (*(info)).offset = { let __a: u32 = (((*(info)).offset).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (*(info)).max_dq; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    return next;
}

// source line 2769
unsafe extern "C" fn allocate_context_queues(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(adreno_hwsched_context_queue_enabled(adreno_dev))) {
        return (0 as i32);
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as *const u64))) as i32) })) != 0) && ((!((((*(drawctxt)).gmu_hw_fence_queue).gmuaddr) != 0)))) {
        ret = gen7_alloc_gmu_kernel_block(to_gen7_gmu(adreno_dev), (((&raw mut (*(drawctxt)).gmu_hw_fence_queue)) as *mut kgsl_memdesc), (((4096 as i32)) as u32), (((4 as i32)) as u32), (35 as i32));
        if (ret) != 0 {
            memset((((((&raw mut (*(drawctxt)).gmu_hw_fence_queue)) as *mut kgsl_memdesc)) as *mut core::ffi::c_void), (0 as i32), (208u64));
            return ret;
        }
    }
    if (!((((*(drawctxt)).gmu_context_queue).gmuaddr) != 0)) {
        ret = gen7_alloc_gmu_kernel_block(to_gen7_gmu(adreno_dev), (((&raw mut (*(drawctxt)).gmu_context_queue)) as *mut kgsl_memdesc), (((4096 as i32)) as u32), (((4 as i32)) as u32), (35 as i32));
        if (ret) != 0 {
            memset((((((&raw mut (*(drawctxt)).gmu_context_queue)) as *mut kgsl_memdesc)) as *mut core::ffi::c_void), (0 as i32), (208u64));
            return ret;
        }
        init_gmu_context_queue(drawctxt);
    }
    return (0 as i32);
}

// source line 2806
unsafe extern "C" fn send_context_register(mut adreno_dev: *mut adreno_device, mut context: *mut kgsl_context) -> i32 {
    let mut drawctxt: *mut adreno_context = { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
    let mut cmd: hfi_register_ctxt_cmd = core::mem::zeroed::<hfi_register_ctxt_cmd>();
    let mut pt: *mut kgsl_pagetable = (*((*(context)).proc_priv)).pagetable;
    let mut ret: i32 = 0 as i32;
    let mut asid: i32 = kgsl_mmu_pagetable_get_asid(pt, context);
    if ((asid) < ((0 as i32))) {
        return asid;
    }
    ret = _CMD_MSG_HDR((((&raw mut (cmd).hdr)) as *mut u32), (128 as i32), (28u64));
    if (ret) != 0 {
        return ret;
    }
    ret = allocate_context_queues(adreno_dev, drawctxt);
    if (ret) != 0 {
        return ret;
    }
    core::ptr::write_unaligned(((&raw mut (cmd).ctxt_id)) as *mut u32, (*(context)).id);
    core::ptr::write_unaligned(((&raw mut (cmd).flags)) as *mut u32, (((((32 as u64)) | ((((*(context)).flags) as u64)))) as u32));
    core::ptr::write_unaligned(((&raw mut (cmd).pt_addr)) as *mut u64, ((kgsl_mmu_pagetable_get_ttbr0(pt)) | ({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((asid) as u64)) << (((48 as i32)) as u32))) & ((18446462598732840960 as u64))) } })));
    core::ptr::write_unaligned(((&raw mut (cmd).ctxt_idr)) as *mut u32, (*(context)).id);
    core::ptr::write_unaligned(((&raw mut (cmd).ctxt_bank)) as *mut u32, ((kgsl_mmu_pagetable_get_context_bank(pt, context)) as u32));
    return gen7_hfi_send_cmd_async(adreno_dev, (((((&raw mut (cmd))) as *mut hfi_register_ctxt_cmd)) as *mut core::ffi::c_void), (((28u64)) as u32));
}

// source line 2841
unsafe extern "C" fn send_context_pointers(mut adreno_dev: *mut adreno_device, mut context: *mut kgsl_context) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut cmd: hfi_context_pointers_cmd = { let mut __init: hfi_context_pointers_cmd = core::mem::zeroed();
__init.hdr = (0 as u32);
__init };
    let mut drawctxt: *mut adreno_context = { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
    let mut ret: i32 = _CMD_MSG_HDR((((&raw mut (cmd).hdr)) as *mut u32), (134 as i32), (40u64));
    if (ret) != 0 {
        return ret;
    }
    core::ptr::write_unaligned(((&raw mut (cmd).ctxt_id)) as *mut u32, (*(context)).id);
    core::ptr::write_unaligned(((&raw mut (cmd).sop_addr)) as *mut u64, (((*((*(device)).memstore)).gpuaddr).wrapping_add((((((*(context)).id) as u64)).wrapping_mul((40u64))))));
    core::ptr::write_unaligned(((&raw mut (cmd).eop_addr)) as *mut u64, (((*((*(device)).memstore)).gpuaddr).wrapping_add((((((((*(context)).id) as u64)).wrapping_mul((40u64)))).wrapping_add((8 as u64))))));
    if !((*(context)).user_ctxt_record).is_null() {
        core::ptr::write_unaligned(((&raw mut (cmd).user_ctxt_record_addr)) as *mut u64, ((*((*(context)).user_ctxt_record)).memdesc).gpuaddr);
    }
    if adreno_hwsched_context_queue_enabled(adreno_dev) {
        core::ptr::write_unaligned(((&raw mut (cmd).gmu_context_queue_addr)) as *mut u32, ((*(drawctxt)).gmu_context_queue).gmuaddr);
    }
    return gen7_hfi_send_cmd_async(adreno_dev, (((((&raw mut (cmd))) as *mut hfi_context_pointers_cmd)) as *mut core::ffi::c_void), (((40u64)) as u32));
}

// source line 2866
unsafe extern "C" fn hfi_context_register(mut adreno_dev: *mut adreno_device, mut context: *mut kgsl_context) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    if (*(context)).gmu_registered {
        return (0 as i32);
    }
    ret = send_context_register(adreno_dev, context);
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Unable to register context %u: %d\n\0".as_ptr()) as *const u8), (*(context)).id, ret);
 };
        if (*(device)).gmu_fault {
            gen7_hwsched_fault(adreno_dev, (((32 as u64)) as u32));
        }
        return ret;
    }
    ret = send_context_pointers(adreno_dev, context);
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Unable to register context %u pointers: %d\n\0".as_ptr()) as *const u8), (*(context)).id, ret);
 };
        if (*(device)).gmu_fault {
            gen7_hwsched_fault(adreno_dev, (((32 as u64)) as u32));
        }
        return ret;
    }
    (*(context)).gmu_registered = ((1 as i32)) != 0;
    if adreno_hwsched_context_queue_enabled(adreno_dev) {
        (*(context)).gmu_dispatch_queue = (!((0 as u32)));
    } else {
        (*(context)).gmu_dispatch_queue = get_dq_id(adreno_dev, context);
    }
    return (0 as i32);
}

// source line 2908
unsafe extern "C" fn populate_ibs(mut adreno_dev: *mut adreno_device, mut cmd: *mut hfi_submit_cmd, mut cmdobj: *mut kgsl_drawobj_cmd) {
    let mut issue_ib: *mut hfi_issue_ib = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_issue_ib);
    let mut ib: *mut kgsl_memobj_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memobj_node);
    if (((((*(cmdobj)).numibs) as u64)) > ((82 as u64))) {
        let mut hfi: *mut gen7_hwsched_hfi = to_gen7_hwsched_hfi(adreno_dev);
        let mut big_ib: *mut kgsl_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            big_ib = (*(hfi)).big_ib_recurring;
        } else {
            big_ib = (*(hfi)).big_ib;
        }
        core::ptr::write_unaligned(((&raw mut (*(cmd)).big_ib_gmu_va)) as *mut u32, (*(big_ib)).gmuaddr);
        { let __up = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((512 as u64)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
        issue_ib = (((*(big_ib)).hostptr) as *mut hfi_issue_ib);
    } else {
        issue_ib = ((((((cmd).wrapping_offset(((1 as i32)) as isize))) as *mut hfi_submit_cmd)) as *mut hfi_issue_ib);
    }
    {
        ib = { {
}
((((((((*((((&raw mut (*(cmdobj)).cmdlist)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_memobj_node) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_memobj_node = { {
}
(((((((((*(ib)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_memobj_node) }; ib = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ib)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cmdobj)).cmdlist)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            core::ptr::write_unaligned(((&raw mut (*(issue_ib)).addr)) as *mut u64, (*(ib)).gpuaddr);
            core::ptr::write_unaligned(((&raw mut (*(issue_ib)).size)) as *mut u32, (((*(ib)).size) as u32));
            { let __old = issue_ib; let __nv = (__old).wrapping_offset(1); issue_ib = __nv; __old };
        }
    }
    core::ptr::write_unaligned(((&raw mut (*(cmd)).numibs)) as *mut u32, (*(cmdobj)).numibs);
}

// source line 2946
unsafe extern "C" fn get_irq_bit(mut adreno_dev: *mut adreno_device, mut drawobj: *mut kgsl_drawobj) -> u32 {
    if (!(adreno_hwsched_context_queue_enabled(adreno_dev))) {
        return (*((*(drawobj)).context)).gmu_dispatch_queue;
    }
    if adreno_is_preemption_enabled(adreno_dev) {
        return adreno_get_level((*(drawobj)).context);
    }
    if kgsl_context_is_lpac((*(drawobj)).context) {
        return (((1 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2960
unsafe extern "C" fn populate_kgsl_fence(mut hw_fence: *mut kgsl_drawobj_sync_hw_fence, mut obj: *mut hfi_syncobj_legacy) {
    let mut kfence: *mut kgsl_sync_fence = (((*(hw_fence)).fence) as *mut kgsl_sync_fence);
    let mut ktimeline: *mut kgsl_sync_timeline = (*(kfence)).parent;
    let mut flags: u64 = 0 as u64;
    { let __up = ((&raw mut (*(obj)).flags)) as *mut u64; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((1 as u64))); core::ptr::write_unaligned(__up, __nv); __nv };
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ktimeline)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (((((dma_fence_is_signaled_locked((((&raw mut (*(kfence)).fence)) as *mut dma_fence))) as i32)) != 0) || ((!((_kgsl_context_get((*(ktimeline)).context)) != 0)))) {
        { let __up = ((&raw mut (*(obj)).flags)) as *mut u64; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((1 as u64))); core::ptr::write_unaligned(__up, __nv); __nv };
    } else {
        (*(hw_fence)).context = (*(ktimeline)).context;
    }
    spin_unlock_irqrestore((((&raw mut (*(ktimeline)).lock)) as *mut spinlock), flags);
    core::ptr::write_unaligned(((&raw mut (*(obj)).ctxt_id)) as *mut u64, (((*(kfence)).context_id) as u64));
    core::ptr::write_unaligned(((&raw mut (*(obj)).seq_no)) as *mut u64, (((*(kfence)).timestamp) as u64));
}

// source line 2982
unsafe extern "C" fn _submit_hw_fence(mut adreno_dev: *mut adreno_device, mut drawobj: *mut kgsl_drawobj, mut cmdbuf: *mut core::ffi::c_void) -> i32 {
    let mut drawctxt: *mut adreno_context = { {
}
((((((((*(drawobj)).context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
    let mut i: i32 = 0 as i32;
    let mut cmd_sizebytes: u32 = 0 as u32;
    let mut syncobj: *mut kgsl_drawobj_sync = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_sync) };
    let mut cmd: *mut hfi_submit_syncobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_submit_syncobj);
    let mut obj: *mut hfi_syncobj_legacy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_syncobj_legacy);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut seqnum: u32 = 0 as u32;
    cmd_sizebytes = (((((20u64)).wrapping_add((((32u64)).wrapping_mul((((*(syncobj)).num_hw_fence) as u64)))))) as u32);
    if ({ let mut __ret_warn_on: i32 = (((!((!(((cmd_sizebytes) > ((((1024 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_gen7_hwsched_hfi_126();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((90 as i32)).wrapping_neg();
    }
    memset(cmdbuf, (0 as i32), ((cmd_sizebytes) as u64));
    cmd = ((cmdbuf) as *mut hfi_submit_syncobj);
    core::ptr::write_unaligned(((&raw mut (*(cmd)).num_syncobj)) as *mut u32, (*(syncobj)).num_hw_fence);
    obj = ((((((cmd).wrapping_offset(((1 as i32)) as isize))) as *mut hfi_submit_syncobj)) as *mut hfi_syncobj_legacy);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(syncobj)).num_hw_fence))) { break '__kf_loop_1; }
            let mut fence: *mut dma_fence = ((*((*(syncobj)).hw_fences).wrapping_offset((i) as isize))).fence;
            if is_kgsl_fence(fence) {
                populate_kgsl_fence((((((*(syncobj)).hw_fences).wrapping_offset((i) as isize))) as *mut kgsl_drawobj_sync_hw_fence), obj);
            } else {
                let mut ret: i32 = kgsl_hw_fence_add_waiter(device, fence, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
                if (ret) != 0 {
                    adreno_hwsched_syncobj_kfence_put(syncobj);
                    { let __lp = ((&raw mut (*(syncobj)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as u64)))) as u32))); *__lp = __nv; __nv };
                    return ret;
                }
                if (((((kgsl_hw_fence_signaled(fence)) as i32)) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    { let __up = ((&raw mut (*(obj)).flags)) as *mut u64; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((2 as u64))); core::ptr::write_unaligned(__up, __nv); __nv };
                }
                core::ptr::write_unaligned(((&raw mut (*(obj)).ctxt_id)) as *mut u64, (*(fence)).context);
                core::ptr::write_unaligned(((&raw mut (*(obj)).seq_no)) as *mut u64, (*(fence)).seqno);
            }
            trace_adreno_input_hw_fence((*((*(drawobj)).context)).id, core::ptr::read_unaligned(((&raw mut (*(obj)).ctxt_id)) as *const u64), core::ptr::read_unaligned(((&raw mut (*(obj)).seq_no)) as *const u64), core::ptr::read_unaligned(((&raw mut (*(obj)).flags)) as *const u64), (if ((*((*(fence)).ops)).get_timeline_name).is_some() { (((*((*(fence)).ops)).get_timeline_name).unwrap_unchecked())(fence) } else { ((b"unknown\0".as_ptr()) as *const u8) }));
            { let __old = obj; let __nv = (__old).wrapping_offset(1); obj = __nv; __old };
        }
    }
    (*(drawobj)).timestamp = { let __lp = ((&raw mut (*(drawctxt)).syncobj_timestamp)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    core::ptr::write_unaligned(((&raw mut (*(cmd)).timestamp)) as *mut u32, (*(drawobj)).timestamp);
    seqnum = ((atomic_inc_return((((&raw mut ((*(adreno_dev)).hwsched).submission_seqnum)) as *mut atomic_t))) as u32);
    core::ptr::write_unaligned(((&raw mut (*(cmd)).hdr)) as *mut u32, (((152 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(cmd)).hdr)) as *mut u32, (((((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((seqnum) as u64)) << (((20 as i32)) as u32))) & ((4293918720 as u64))) } }) | ({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((((cmd_sizebytes) >> (((2 as i32)) as u32))) as u64)) << (((8 as i32)) as u32))) & ((65280 as u64))) } }))) | (((core::ptr::read_unaligned(((&raw mut (*(cmd)).hdr)) as *const u32)) as u64)))) as u32));
    return adreno_gmu_context_queue_write(adreno_dev, (((&raw mut (*(drawctxt)).gmu_context_queue)) as *mut kgsl_memdesc), ((cmd) as *mut u32), cmd_sizebytes, drawobj, (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_submit_time));
}

// source line 3050
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_hwsched_check_context_inflight_hw_fences(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context) -> i32 {
    let mut entry: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    let mut tmp: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    let mut ret: i32 = (0 as i32);
    spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    {
        { { let __v: *mut adreno_hw_fence_entry = { {
}
((((((((*((((&raw mut (*(drawctxt)).hw_fence_inflight_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(entry)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut adreno_hw_fence_entry = tmp; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(drawctxt)).hw_fence_inflight_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut hdr: *mut gmu_context_queue_header = ((((*(drawctxt)).gmu_context_queue).hostptr) as *mut gmu_context_queue_header);
            if ((timestamp_cmp(((core::ptr::read_unaligned(((&raw mut ((*(entry)).cmd).ts)) as *const u64)) as u32), core::ptr::read_volatile(((&raw mut (*(hdr)).out_fence_ts)) as *const u32))) > ((0 as i32))) {
                { {
}
_dev_err((((((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"detached ctx:%d has unsignaled fence ts:%d retired:%d\n\0".as_ptr()) as *const u8), ((*(drawctxt)).base).id, ((core::ptr::read_unaligned(((&raw mut ((*(entry)).cmd).ts)) as *const u64)) as u32), core::ptr::read_volatile(((&raw mut (*(hdr)).out_fence_ts)) as *const u32));
 };
                ret = ((22 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            adreno_hwsched_remove_hw_fence_entry(adreno_dev, entry);
        }
    }
    spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    return ret;
}

// source line 3080
unsafe extern "C" fn move_detached_context_hardware_fences(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context) {
    let mut entry: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    let mut tmp: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    let mut hfi: *mut gen7_hwsched_hfi = to_gen7_hwsched_hfi(adreno_dev);
    spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    {
        { { let __v: *mut adreno_hw_fence_entry = { {
}
((((((((*((((&raw mut (*(drawctxt)).hw_fence_inflight_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(entry)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut adreno_hw_fence_entry = tmp; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(drawctxt)).hw_fence_inflight_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut hdr: *mut gmu_context_queue_header = ((((*(drawctxt)).gmu_context_queue).hostptr) as *mut gmu_context_queue_header);
            if ((timestamp_cmp(((core::ptr::read_unaligned(((&raw mut ((*(entry)).cmd).ts)) as *const u64)) as u32), core::ptr::read_volatile(((&raw mut (*(hdr)).out_fence_ts)) as *const u32))) > ((0 as i32))) {
                _kgsl_context_get((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context));
                list_move_tail((((&raw mut (*(entry)).node)) as *mut list_head), (((&raw mut (*(hfi)).detached_hw_fence_list)) as *mut list_head));
                continue '__kf_loop_1;
            }
            adreno_hwsched_remove_hw_fence_entry(adreno_dev, entry);
        }
    }
    spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    {
        { { let __v: *mut adreno_hw_fence_entry = { {
}
((((((((*((((&raw mut (*(drawctxt)).hw_fence_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(entry)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; tmp = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut adreno_hw_fence_entry = tmp; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(drawctxt)).hw_fence_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            _kgsl_context_get((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context));
            list_move_tail((((&raw mut (*(entry)).node)) as *mut list_head), (((&raw mut (*(hfi)).detached_hw_fence_list)) as *mut list_head));
        }
    }
}

// source line 3115
unsafe extern "C" fn check_detached_context_hardware_fences(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut entry: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    let mut tmp: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    let mut ret: i32 = 0 as i32;
    let mut id: u32 = 0 as u32;
    let mut ts: u32 = 0 as u32;
    let mut fence_ts: u32 = 0 as u32;
    let mut hdr: *mut gmu_context_queue_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gmu_context_queue_header);
    '__lbl_fault: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        ret = (0 as i32);
        spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
        {
            { { let __v: *mut adreno_hw_fence_entry = { {
}
((((((((*((((&raw mut (*(drawctxt)).hw_fence_inflight_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(entry)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; tmp = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut adreno_hw_fence_entry = tmp; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; tmp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(entry)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(drawctxt)).hw_fence_inflight_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                hdr = ((((*(drawctxt)).gmu_context_queue).hostptr) as *mut gmu_context_queue_header);
                if ((timestamp_cmp(((core::ptr::read_unaligned(((&raw mut ((*(entry)).cmd).ts)) as *const u64)) as u32), core::ptr::read_volatile(((&raw mut (*(hdr)).out_fence_ts)) as *const u32))) > ((0 as i32))) {
                    id = ((*(drawctxt)).base).id;
                    ts = ((core::ptr::read_unaligned(((&raw mut ((*(entry)).cmd).ts)) as *const u64)) as u32);
                    fence_ts = core::ptr::read_volatile(((&raw mut (*(hdr)).out_fence_ts)) as *const u32);
                    spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
                    { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"detached ctx:%d has unsignaled fence ts:%d retired:%d\n\0".as_ptr()) as *const u8), id, ts, fence_ts);
 };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_fault;
                }
                adreno_hwsched_remove_hw_fence_entry(adreno_dev, entry);
            }
        }
        spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
        {
            { { let __v: *mut adreno_hw_fence_entry = { {
}
((((((((*((((&raw mut (*(drawctxt)).hw_fence_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(entry)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; tmp = __v; __v } };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut adreno_hw_fence_entry = tmp; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; tmp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(entry)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(drawctxt)).hw_fence_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                ret = gen7_send_hw_fence_hfi_wait_ack(adreno_dev, entry, (((1 as i32)) as u64));
                if (ret) != 0 {
                    break '__lbl_fault;
                }
                adreno_hwsched_remove_hw_fence_entry(adreno_dev, entry);
            }
        }
        return (0 as i32);
    } // label: fault
    move_detached_context_hardware_fences(adreno_dev, drawctxt);
    gmu_core_fault_snapshot(device, (((14 as i32)) as u32));
    gen7_hwsched_fault(adreno_dev, (((32 as u64)) as u32));
    return ret;
    0 as i32
}

// source line 3164
#[inline(always)]
unsafe extern "C" fn setup_hw_fence_info_cmd(mut adreno_dev: *mut adreno_device, mut entry: *mut adreno_hw_fence_entry) -> i32 {
    let mut kfence: *mut kgsl_sync_fence = (*(entry)).kfence;
    let mut ret: i32 = _CMD_MSG_HDR((((&raw mut ((*(entry)).cmd).hdr)) as *mut u32), (151 as i32), (48u64));
    if (ret) != 0 {
        return ret;
    }
    ret = kgsl_hw_fence_create((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), kfence);
    if (ret) != 0 {
        return ret;
    }
    core::ptr::write_unaligned(((&raw mut ((*(entry)).cmd).gmu_ctxt_id)) as *mut u32, ((*((*(entry)).drawctxt)).base).id);
    core::ptr::write_unaligned(((&raw mut ((*(entry)).cmd).ctxt_id)) as *mut u64, ((*(kfence)).fence).context);
    core::ptr::write_unaligned(((&raw mut ((*(entry)).cmd).ts)) as *mut u64, ((*(kfence)).fence).seqno);
    core::ptr::write_unaligned(((&raw mut ((*(entry)).cmd).hash_index)) as *mut u64, (*(kfence)).hw_fence_index);
    return (0 as i32);
}

// source line 3192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_send_hw_fence_hfi_wait_ack(mut adreno_dev: *mut adreno_device, mut entry: *mut adreno_hw_fence_entry, mut flags: u64) -> i32 {
    let mut hfi: *mut gen7_hwsched_hfi = to_gen7_hwsched_hfi(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut seqnum: u32 = 0 as u32;
    let mut ret: i32 = (0 as i32);
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*(device)).mutex)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_gen7_hwsched_hfi_127();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    spin_lock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
    init_completion((((&raw mut (hw_fence_ack).complete)) as *mut completion));
    { let __up = ((&raw mut ((*(entry)).cmd).flags)) as *mut u64; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (flags)); core::ptr::write_unaligned(__up, __nv); __nv };
    seqnum = ((atomic_inc_return((((&raw mut ((*(hfi)).hw_fence).seqnum)) as *mut atomic_t))) as u32);
    core::ptr::write_unaligned(((&raw mut ((*(entry)).cmd).hdr)) as *mut u32, (((((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((seqnum) as u64)) << (((20 as i32)) as u32))) & ((4293918720 as u64))) } }) | ((3072 as u64)))) | (((core::ptr::read_unaligned(((&raw mut ((*(entry)).cmd).hdr)) as *const u32)) as u64)))) as u32));
    (hw_fence_ack).sent_hdr = core::ptr::read_unaligned(((&raw mut ((*(entry)).cmd).hdr)) as *const u32);
    ret = gen7_hfi_cmdq_write(adreno_dev, (((((&raw mut (*(entry)).cmd)) as *mut hfi_hw_fence_info)) as *mut u32), (((48u64)) as u32));
    spin_unlock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
    if (!((ret) != 0)) {
        ret = adreno_hwsched_wait_ack_completion(adreno_dev, (((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device), (((&raw mut (hw_fence_ack))) as *mut pending_cmd), Some(gen7_hwsched_process_msgq));
    }
    memset((((((&raw mut (hw_fence_ack))) as *mut pending_cmd)) as *mut core::ffi::c_void), (0 as i32), (128u64));
    return ret;
}

// source line 3238
unsafe extern "C" fn allocate_hw_fence_entry(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context, mut kfence: *mut kgsl_sync_fence) -> *mut adreno_hw_fence_entry {
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut entry: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    if (!((((((((*(drawctxt)).hw_fence_count).wrapping_add((((1 as i32)) as u32)))) as u64)) < ((85 as u64))))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    }
    if (!((_kgsl_context_get((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context))) != 0)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    }
    entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof((*(hwsched)).hw_fence_cache, (2336 as u32));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof((*(hwsched)).hw_fence_cache, (2336 as u32));
}
_res } }) as *mut adreno_hw_fence_entry);
    if (!(!(entry).is_null())) {
        kgsl_context_put_deferred((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    }
    (*(entry)).kfence = kfence;
    (*(entry)).drawctxt = drawctxt;
    if (setup_hw_fence_info_cmd(adreno_dev, entry)) != 0 {
        kmem_cache_free((*(hwsched)).hw_fence_cache, ((entry) as *mut core::ffi::c_void));
        kgsl_context_put_deferred((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    }
    dma_fence_get((((&raw mut (*(kfence)).fence)) as *mut dma_fence));
    { let __lp = ((&raw mut (*(drawctxt)).hw_fence_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    atomic_inc((((&raw mut (*(hwsched)).hw_fence_count)) as *mut atomic_t));
    INIT_LIST_HEAD((((&raw mut (*(entry)).node)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(entry)).reset_node)) as *mut list_head));
    return entry;
}

// source line 3279
unsafe extern "C" fn drawctxt_queue_hw_fence(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context, mut kfence: *mut kgsl_sync_fence) {
    let mut new: *mut adreno_hw_fence_entry = allocate_hw_fence_entry(adreno_dev, drawctxt, kfence);
    let mut entry: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    let mut ts: u32 = (*(kfence)).timestamp;
    if (!(!(new).is_null())) {
        return;
    }
    {
        entry = { {
}
((((((((*((((&raw mut (*(drawctxt)).hw_fence_list)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(entry)).node).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(drawctxt)).hw_fence_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((timestamp_cmp(ts, ((core::ptr::read_unaligned(((&raw mut ((*(entry)).cmd).ts)) as *const u64)) as u32))) > ((0 as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    list_add((((&raw mut (*(new)).node)) as *mut list_head), (((&raw mut (*(entry)).node)) as *mut list_head));
}

// source line 3298
unsafe extern "C" fn _hw_fence_end_sleep(mut adreno_dev: *mut adreno_device) -> bool {
    let mut hfi: *mut gen7_hwsched_hfi = to_gen7_hwsched_hfi(adreno_dev);
    let mut ret: bool = false;
    spin_lock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
    ret = (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *const u64))) as i32) })) != 0));
    spin_unlock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
    return ret;
}

// source line 3319
unsafe extern "C" fn _hw_fence_sleep(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context) -> i32 {
    let mut hfi: *mut gen7_hwsched_hfi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_hwsched_hfi);
    let mut ret: i32 = 0 as i32;
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                hfi = to_gen7_hwsched_hfi(adreno_dev);
                ret = (0 as i32);
                if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    return (0 as i32);
                }
                spin_unlock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
                spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
                ret = { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!(_hw_fence_end_sleep(adreno_dev))) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut ((*(hfi)).hw_fence).unack_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if _hw_fence_end_sleep(adreno_dev) {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if _hw_fence_end_sleep(adreno_dev) {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut ((*(hfi)).hw_fence).unack_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret };
                spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
                spin_lock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
                if ((((((ret) == (((512 as i32)).wrapping_neg()))) || ((((kgsl_context_is_bad((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context))) as i32)) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    return ((22 as i32)).wrapping_neg();
                }
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    return ((16 as i32)).wrapping_neg();
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 3354
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_hwsched_create_hw_fence(mut adreno_dev: *mut adreno_device, mut kfence: *mut kgsl_sync_fence) {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut ktimeline: *mut kgsl_sync_timeline = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_sync_timeline);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut drawctxt: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut entry: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    let mut hw_hfi: *mut gen7_hwsched_hfi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_hwsched_hfi);
    let mut retired: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (300 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_done: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        ktimeline = (*(kfence)).parent;
        context = (*(ktimeline)).context;
        drawctxt = { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
        entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
        hw_hfi = to_gen7_hwsched_hfi(adreno_dev);
        retired = (0 as u32);
        ret = (0 as i32);
        spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
        spin_lock((((&raw mut ((*(hw_hfi)).hw_fence).lock)) as *mut spinlock));
        if kgsl_context_is_bad(context) {
            break '__lbl_done;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(hw_hfi)).hw_fence).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut ((*(hw_hfi)).hw_fence).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut ((*(hw_hfi)).hw_fence).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            break '__lbl_done;
        }
        ret = _hw_fence_sleep(adreno_dev, drawctxt);
        if (ret) != 0 {
            break '__lbl_done;
        }
        if ((timestamp_cmp((*(kfence)).timestamp, (*(drawctxt)).gmu_hw_fence_ready_ts)) > ((0 as i32))) {
            drawctxt_queue_hw_fence(adreno_dev, drawctxt, kfence);
            break '__lbl_done;
        }
        kgsl_readtimestamp(device, ((context) as *mut core::ffi::c_void), (((2 as i32)) as u32), (((&raw mut (retired))) as *mut u32));
        if ((timestamp_cmp(retired, (*(kfence)).timestamp)) >= ((0 as i32))) {
            kgsl_sync_timeline_signal(ktimeline, (*(kfence)).timestamp);
            break '__lbl_done;
        }
        entry = allocate_hw_fence_entry(adreno_dev, drawctxt, kfence);
        if (!(!(entry).is_null())) {
            break '__lbl_done;
        }
        ret = _send_hw_fence_no_ack(adreno_dev, entry);
        if (ret) != 0 {
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_hwsched_create_hw_fence\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"hw fence for ctx:%d ts:%d ret:%d may not be destroyed\n\0".as_ptr()) as *const u8), (*(kfence)).context_id, (*(kfence)).timestamp, ret);
 };
            }
            adreno_hwsched_remove_hw_fence_entry(adreno_dev, entry);
            kgsl_hw_fence_destroy(kfence);
            break '__lbl_done;
        }
        list_add_tail((((&raw mut (*(entry)).node)) as *mut list_head), (((&raw mut (*(drawctxt)).hw_fence_inflight_list)) as *mut list_head));
    } // label: done
    spin_unlock((((&raw mut ((*(hw_hfi)).hw_fence).lock)) as *mut spinlock));
    spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
}

// source line 3438
unsafe extern "C" fn setup_hw_fence_deferred_ctxt(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context, mut ts: u32) {
    let mut hfi: *mut gen7_hwsched_hfi = to_gen7_hwsched_hfi(adreno_dev);
    if (!((_kgsl_context_get((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context))) != 0)) {
        return;
    }
    ((*(hfi)).hw_fence).defer_drawctxt = drawctxt;
    ((*(hfi)).hw_fence).defer_ts = ts;
    gen7_hwsched_active_count_get(adreno_dev);
}

// source line 3460
unsafe extern "C" fn process_hw_fence_queue(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context, mut ts: u32) {
    let mut entry: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    let mut next: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    let mut hfi: *mut gen7_hwsched_hfi = to_gen7_hwsched_hfi(adreno_dev);
    let mut ret: i32 = (0 as i32);
    {
        { { let __v: *mut adreno_hw_fence_entry = { {
}
((((((((*((((&raw mut (*(drawctxt)).hw_fence_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(entry)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut adreno_hw_fence_entry = next; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(next)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(drawctxt)).hw_fence_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((timestamp_cmp(((core::ptr::read_unaligned(((&raw mut ((*(entry)).cmd).ts)) as *const u64)) as u32), ts)) > ((0 as i32))) {
                return;
            }
            spin_lock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                setup_hw_fence_deferred_ctxt(adreno_dev, drawctxt, ts);
                spin_unlock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
                return;
            }
            ret = _send_hw_fence_no_ack(adreno_dev, entry);
            spin_unlock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
            if (ret) != 0 {
                return;
            }
            list_move_tail((((&raw mut (*(entry)).node)) as *mut list_head), (((&raw mut (*(drawctxt)).hw_fence_inflight_list)) as *mut list_head));
        }
    }
}

// source line 3497
unsafe extern "C" fn gen7_hfi_dispatch_queue_write(mut adreno_dev: *mut adreno_device, mut queue_idx: u32, mut msg: *mut u32, mut size_bytes: u32, mut cmdobj: *mut kgsl_drawobj_cmd, mut time: *mut adreno_submit_time) -> i32 {
    let mut gmu: *mut gen7_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_gmu_device);
    let mut tbl: *mut hfi_queue_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_queue_table);
    let mut hdr: *mut hfi_queue_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_queue_header);
    let mut queue: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: u32 = 0 as u32;
    let mut write: u32 = 0 as u32;
    let mut empty_space: u32 = 0 as u32;
    let mut size_dwords: u32 = 0 as u32;
    let mut align_size: u32 = 0 as u32;
    let mut id: u32 = 0 as u32;
    '__lbl_done: {
        gmu = to_gen7_gmu(adreno_dev);
        tbl = (((*(((*(gmu)).hfi).hfi_mem)).hostptr) as *mut hfi_queue_table);
        hdr = (((((((&raw mut (*(tbl)).qhdr)) as *mut hfi_queue_header)).wrapping_offset((queue_idx) as isize))) as *mut hfi_queue_header);
        size_dwords = ((size_bytes) >> (((2 as i32)) as u32));
        align_size = ((((size_dwords).wrapping_add((3 as u32)))) & ((!((3 as u32)))));
        id = (((*(msg))) & ((((255 as i32)) as u32)));
        if ((((core::ptr::read_unaligned(((&raw mut (*(hdr)).status)) as *const u32)) == ((0 as u32)))) || ((!(((((size_bytes) & ((3 as u32)))) == ((0 as u32))))))) {
            return ((22 as i32)).wrapping_neg();
        }
        queue = ((((((*(((*(gmu)).hfi).hfi_mem)).hostptr) as *mut u8).wrapping_offset(((((848 as u64)).wrapping_add(((((queue_idx).wrapping_mul((((4096 as i32)) as u32)))) as u64)))) as isize) as *mut core::ffi::c_void)) as *mut u32);
        empty_space = (if ((core::ptr::read_volatile(((&raw mut (*(hdr)).write_index)) as *const u32)) >= (core::ptr::read_volatile(((&raw mut (*(hdr)).read_index)) as *const u32))) { ((core::ptr::read_unaligned(((&raw mut (*(hdr)).queue_size)) as *const u32)).wrapping_sub(((core::ptr::read_volatile(((&raw mut (*(hdr)).write_index)) as *const u32)).wrapping_sub(core::ptr::read_volatile(((&raw mut (*(hdr)).read_index)) as *const u32))))) } else { ((core::ptr::read_volatile(((&raw mut (*(hdr)).read_index)) as *const u32)).wrapping_sub(core::ptr::read_volatile(((&raw mut (*(hdr)).write_index)) as *const u32))) });
        if ((empty_space) <= (align_size)) {
            return ((28 as i32)).wrapping_neg();
        }
        write = core::ptr::read_volatile(((&raw mut (*(hdr)).write_index)) as *const u32);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (size_dwords))) { break '__kf_loop_1; }
                (*(queue).wrapping_offset((write) as isize)) = (*(msg).wrapping_offset((i) as isize));
                write = { let __a: u32 = ((write).wrapping_add((((1 as i32)) as u32))); let __b: u32 = core::ptr::read_unaligned(((&raw mut (*(hdr)).queue_size)) as *const u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
            }
        }
        {
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (align_size))) { break '__kf_loop_2; }
                (*(queue).wrapping_offset((write) as isize)) = (4210752250 as u32);
                write = { let __a: u32 = ((write).wrapping_add((((1 as i32)) as u32))); let __b: u32 = core::ptr::read_unaligned(((&raw mut (*(hdr)).queue_size)) as *const u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
            }
        }
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        if (!(!(cmdobj).is_null())) {
            break '__lbl_done;
        }
        adreno_hwsched_add_profile_events(adreno_dev, cmdobj, time);
        adreno_profile_submit_time(time);
    } // label: done
    trace_kgsl_hfi_send(id, size_dwords, (((((*(msg))) >> (((20 as i32)) as u32))) & ((((4095 as i32)) as u32))));
    hfi_update_write_idx((((&raw mut (*(hdr)).write_index)) as *mut u32), write);
    return (0 as i32);
    0 as i32
}

// source line 3558
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_hwsched_submit_drawobj(mut adreno_dev: *mut adreno_device, mut drawobj: *mut kgsl_drawobj) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cmd_sizebytes: u32 = 0 as u32;
    let mut seqnum: u32 = 0 as u32;
    let mut cmdobj: *mut kgsl_drawobj_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
    let mut cmd: *mut hfi_submit_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_submit_cmd);
    let mut time: adreno_submit_time = core::mem::zeroed::<adreno_submit_time>();
    let mut drawctxt: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut hdr: *mut gmu_context_queue_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gmu_context_queue_header);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut __ret_warn_on: i32 = 0 as i32;
    static mut cmdbuf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_skipib: {
        ret = (0 as i32);
        cmdobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
        time = { let mut __init: adreno_submit_time = core::mem::zeroed();
__init.ticks = (0 as u64);
__init };
        drawctxt = { {
}
((((((((*(drawobj)).context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
        hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gmu_context_queue_header);
        if ((cmdbuf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
            cmdbuf = devm_kzalloc((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), (((1024 as i32)) as u64), (3264 as u32));
            if (!(!(cmdbuf).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
        }
        ret = hfi_context_register(adreno_dev, (*(drawobj)).context);
        if (ret) != 0 {
            return ret;
        }
        if (((((((*(drawobj)).r#type) as u64)) & ((4 as u64)))) != ((0 as u64))) {
            return _submit_hw_fence(adreno_dev, drawobj, cmdbuf);
        }
        cmdobj = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) };
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
            process_hw_fence_queue(adreno_dev, drawctxt, (*(drawobj)).timestamp);
            spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
            return (0 as i32);
        }
        if (((((((*(cmdobj)).numibs) as u64)) > ((82 as u64)))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            cmd_sizebytes = (((32u64)) as u32);
        } else {
            cmd_sizebytes = (((((32u64)).wrapping_add((((12u64)).wrapping_mul((((*(cmdobj)).numibs) as u64)))))) as u32);
        }
        if ({ let mut __ret_warn_on: i32 = (((!((!(((cmd_sizebytes) > ((((1024 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_gen7_hwsched_hfi_128();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
            return ((90 as i32)).wrapping_neg();
        }
        memset(cmdbuf, (0 as i32), ((cmd_sizebytes) as u64));
        cmd = ((cmdbuf) as *mut hfi_submit_cmd);
        core::ptr::write_unaligned(((&raw mut (*(cmd)).ctxt_id)) as *mut u32, (*((*(drawobj)).context)).id);
        core::ptr::write_unaligned(((&raw mut (*(cmd)).flags)) as *mut u32, (((32 as u64)) as u32));
        if ((((*(drawobj)).flags) & ((((256 as i32)) as u64)))) != 0 {
            { let __up = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((256 as u64)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
        }
        core::ptr::write_unaligned(((&raw mut (*(cmd)).ts)) as *mut u32, (*(drawobj)).timestamp);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            break '__lbl_skipib;
        }
        populate_ibs(adreno_dev, cmd, cmdobj);
        if ((((((*(drawobj)).flags) & ((((16 as i32)) as u64)))) != 0) && (!((*(cmdobj)).profiling_buf_entry).is_null())) {
            (time).drawobj = drawobj;
            core::ptr::write_unaligned(((&raw mut (*(cmd)).profile_gpuaddr_lo)) as *mut u32, (((((*(cmdobj)).profiling_buffer_gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32));
            core::ptr::write_unaligned(((&raw mut (*(cmd)).profile_gpuaddr_hi)) as *mut u32, (((((((*(cmdobj)).profiling_buffer_gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
            { let __up = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((16 as u64)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
        }
    } // label: skipib
    adreno_drawobj_set_constraint((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), drawobj);
    seqnum = ((atomic_inc_return((((&raw mut ((*(adreno_dev)).hwsched).submission_seqnum)) as *mut atomic_t))) as u32);
    core::ptr::write_unaligned(((&raw mut (*(cmd)).hdr)) as *mut u32, (((130 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(cmd)).hdr)) as *mut u32, (((((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((seqnum) as u64)) << (((20 as i32)) as u32))) & ((4293918720 as u64))) } }) | ({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((((cmd_sizebytes) >> (((2 as i32)) as u32))) as u64)) << (((8 as i32)) as u32))) & ((65280 as u64))) } }))) | (((core::ptr::read_unaligned(((&raw mut (*(cmd)).hdr)) as *const u32)) as u64)))) as u32));
    if adreno_hwsched_context_queue_enabled(adreno_dev) {
        ret = adreno_gmu_context_queue_write(adreno_dev, (((&raw mut (*(drawctxt)).gmu_context_queue)) as *mut kgsl_memdesc), ((cmd) as *mut u32), cmd_sizebytes, drawobj, (((&raw mut (time))) as *mut adreno_submit_time));
    } else {
        ret = gen7_hfi_dispatch_queue_write(adreno_dev, (((((3 as i32)) as u32)).wrapping_add((*((*(drawobj)).context)).gmu_dispatch_queue)), ((cmd) as *mut u32), cmd_sizebytes, cmdobj, (((&raw mut (time))) as *mut adreno_submit_time));
    }
    if (ret) != 0 {
        return ret;
    }
    hdr = ((((*(drawctxt)).gmu_context_queue).hostptr) as *mut gmu_context_queue_header);
    if ((timestamp_cmp(core::ptr::read_volatile(((&raw mut (*(hdr)).sync_obj_ts)) as *const u32), (*(drawctxt)).syncobj_timestamp)) >= ((0 as i32))) {
        gmu_core_regwrite((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((129428 as i32)) as u32), (((((1 as u64)) << ((((get_irq_bit(adreno_dev, drawobj)).wrapping_add((((2 as i32)) as u32)))) as u32))) as u32));
    } else {
        gmu_core_regwrite((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((129428 as i32)) as u32), (((((((1 as u64)) << ((((get_irq_bit(adreno_dev, drawobj)).wrapping_add((((2 as i32)) as u32)))) as u32))) << (((5 as i32)) as u32))) as u32));
    }
    (*(drawctxt)).internal_timestamp = (*(drawobj)).timestamp;
    spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    process_hw_fence_queue(adreno_dev, drawctxt, (*(drawobj)).timestamp);
    (*(drawctxt)).gmu_hw_fence_ready_ts = (*(drawobj)).timestamp;
    spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    return (0 as i32);
    0 as i32
}

// source line 3681
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_hwsched_send_recurring_cmdobj(mut adreno_dev: *mut adreno_device, mut cmdobj: *mut kgsl_drawobj_cmd) -> i32 {
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut drawobj: *mut kgsl_drawobj = (((&raw mut (*(cmdobj)).base)) as *mut kgsl_drawobj);
    let mut cmd: *mut hfi_submit_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_submit_cmd);
    let mut ib: *mut kgsl_memobj_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memobj_node);
    let mut cmd_sizebytes: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    static mut active: bool = false;
    if (((adreno_gpu_halt(adreno_dev)) != 0) || ((adreno_gpu_fault(adreno_dev)) != 0)) {
        return ((16 as i32)).wrapping_neg();
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        (*(cmdobj)).numibs = (0 as u32);
    } else {
        {
            ib = { {
}
((((((((*((((&raw mut (*(cmdobj)).cmdlist)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_memobj_node) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_memobj_node = { {
}
(((((((((*(ib)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_memobj_node) }; ib = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(ib)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cmdobj)).cmdlist)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                { let __lp = ((&raw mut (*(cmdobj)).numibs)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
    }
    if (((*(cmdobj)).numibs) > ((((2000 as i32)) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(cmdobj)).numibs) as u64)) > ((82 as u64))) {
        cmd_sizebytes = (((32u64)) as u32);
    } else {
        cmd_sizebytes = (((((32u64)).wrapping_add((((12u64)).wrapping_mul((((*(cmdobj)).numibs) as u64)))))) as u32);
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!(((cmd_sizebytes) > ((((1024 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_gen7_hwsched_hfi_129();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((90 as i32)).wrapping_neg();
    }
    cmd = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((cmd_sizebytes) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((cmd_sizebytes) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut hfi_submit_cmd);
    if ((cmd) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_submit_cmd))) {
        return ((12 as i32)).wrapping_neg();
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        if (!(active)) {
            ret = adreno_active_count_get(adreno_dev);
            if (ret) != 0 {
                kfree(((cmd) as *const core::ffi::c_void));
                return ret;
            }
            active = ((1 as i32)) != 0;
        }
        { let __up = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((262144 as u64)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
        populate_ibs(adreno_dev, cmd, cmdobj);
    } else {
        { let __up = ((&raw mut (*(cmd)).flags)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((524288 as u64)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    core::ptr::write_unaligned(((&raw mut (*(cmd)).ctxt_id)) as *mut u32, (*((*(drawobj)).context)).id);
    ret = hfi_context_register(adreno_dev, (*(drawobj)).context);
    if (ret) != 0 {
        adreno_active_count_put(adreno_dev);
        active = ((0 as i32)) != 0;
        kfree(((cmd) as *const core::ffi::c_void));
        return ret;
    }
    core::ptr::write_unaligned(((&raw mut (*(cmd)).hdr)) as *mut u32, (((141 as i32)) as u32));
    ret = gen7_hfi_send_cmd_async(adreno_dev, ((cmd) as *mut core::ffi::c_void), (((32u64)) as u32));
    kfree(((cmd) as *const core::ffi::c_void));
    if (ret) != 0 {
        adreno_active_count_put(adreno_dev);
        active = ((0 as i32)) != 0;
        return ret;
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        adreno_hwsched_retire_cmdobj(hwsched, (*(hwsched)).recurring_cmdobj);
        timer_delete_sync((((&raw mut (*(hwsched)).lsr_timer)) as *mut timer_list));
        (*(hwsched)).recurring_cmdobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
        if active {
            adreno_active_count_put(adreno_dev);
        }
        active = ((0 as i32)) != 0;
        return ret;
    }
    (*(hwsched)).recurring_cmdobj = cmdobj;
    mod_timer((((&raw mut (*(hwsched)).lsr_timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((10 as i32)) as u32)))));
    return ret;
}

// source line 3771
unsafe extern "C" fn drain_context_hw_fence_cpu(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context) {
    let mut entry: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    let mut tmp: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    {
        { { let __v: *mut adreno_hw_fence_entry = { {
}
((((((((*((((&raw mut (*(drawctxt)).hw_fence_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(entry)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut adreno_hw_fence_entry = tmp; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(drawctxt)).hw_fence_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            kgsl_hw_fence_trigger_cpu((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (*(entry)).kfence);
            adreno_hwsched_remove_hw_fence_entry(adreno_dev, entry);
        }
    }
}

// source line 3784
unsafe extern "C" fn trigger_context_unregister_fault(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context) {
    gmu_core_fault_snapshot((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((11 as i32)) as u32));
    move_detached_context_hardware_fences(adreno_dev, drawctxt);
    gen7_hwsched_fault(adreno_dev, (((32 as u64)) as u32));
}

// source line 3794
unsafe extern "C" fn send_context_unregister_hfi(mut adreno_dev: *mut adreno_device, mut context: *mut kgsl_context, mut ts: u32) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gmu: *mut gen7_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_gmu_device);
    let mut hfi: *mut gen7_hwsched_hfi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_hwsched_hfi);
    let mut drawctxt: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut pending_ack: pending_cmd = core::mem::zeroed::<pending_cmd>();
    let mut cmd: hfi_unregister_ctxt_cmd = core::mem::zeroed::<hfi_unregister_ctxt_cmd>();
    let mut seqnum: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    '__lbl_done: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        gmu = to_gen7_gmu(adreno_dev);
        hfi = to_gen7_hwsched_hfi(adreno_dev);
        drawctxt = { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
        if (((!((*(context)).gmu_registered))) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            drain_context_hw_fence_cpu(adreno_dev, drawctxt);
            return (0 as i32);
        }
        ret = _CMD_MSG_HDR((((&raw mut (cmd).hdr)) as *mut u32), (129 as i32), (12u64));
        if (ret) != 0 {
            return ret;
        }
        { { { let __v: u32 = (*(context)).id; core::ptr::write_unaligned(((&raw mut (cmd).ctxt_id)) as *mut u32, __v); __v }; { let __v: u32 = ts; core::ptr::write_unaligned(((&raw mut (cmd).ts)) as *mut u32, __v); __v } }; { let __v: i32 = gen7_hwsched_active_count_get(adreno_dev); ret = __v; __v } };
        if (ret) != 0 {
            trigger_context_unregister_fault(adreno_dev, drawctxt);
            return ret;
        }
        seqnum = ((atomic_inc_return((((&raw mut ((*(gmu)).hfi).seqnum)) as *mut atomic_t))) as u32);
        core::ptr::write_unaligned(((&raw mut (cmd).hdr)) as *mut u32, (((((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((seqnum) as u64)) << (((20 as i32)) as u32))) & ((4293918720 as u64))) } }) | ((768 as u64)))) | (((core::ptr::read_unaligned(((&raw mut (cmd).hdr)) as *const u32)) as u64)))) as u32));
        add_waiter(hfi, core::ptr::read_unaligned(((&raw mut (cmd).hdr)) as *const u32), (((&raw mut (pending_ack))) as *mut pending_cmd));
        ret = gen7_hfi_cmdq_write(adreno_dev, (((((&raw mut (cmd))) as *mut hfi_unregister_ctxt_cmd)) as *mut u32), (((12u64)) as u32));
        if (ret) != 0 {
            trigger_context_unregister_fault(adreno_dev, drawctxt);
            break '__lbl_done;
        }
        ret = adreno_hwsched_ctxt_unregister_wait_completion(adreno_dev, (((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device), (((&raw mut (pending_ack))) as *mut pending_cmd), Some(gen7_hwsched_process_msgq), (((&raw mut (cmd))) as *mut hfi_unregister_ctxt_cmd));
        if (ret) != 0 {
            trigger_context_unregister_fault(adreno_dev, drawctxt);
            break '__lbl_done;
        }
        ret = check_detached_context_hardware_fences(adreno_dev, drawctxt);
        if (!((ret) != 0)) {
            ret = check_ack_failure(adreno_dev, (((&raw mut (pending_ack))) as *mut pending_cmd));
        }
    } // label: done
    adreno_active_count_put(adreno_dev);
    del_waiter(hfi, (((&raw mut (pending_ack))) as *mut pending_cmd));
    return ret;
    0 as i32
}

// source line 3860
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_hwsched_context_detach(mut drawctxt: *mut adreno_context) {
    let mut context: *mut kgsl_context = (((&raw mut (*(drawctxt)).base)) as *mut kgsl_context);
    let mut device: *mut kgsl_device = (*(context)).device;
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut ret: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    ret = send_context_unregister_hfi(adreno_dev, context, (*(drawctxt)).internal_timestamp);
    if (!((ret) != 0)) {
        kgsl_sharedmem_writel((((*(device)).memstore) as *const kgsl_memdesc), (((((*(context)).id) as u64)).wrapping_mul((40u64))), (*(drawctxt)).timestamp);
        kgsl_sharedmem_writel((((*(device)).memstore) as *const kgsl_memdesc), (((((((*(context)).id) as u64)).wrapping_mul((40u64)))).wrapping_add((8 as u64))), (*(drawctxt)).timestamp);
        adreno_profile_process_results(adreno_dev);
    }
    (*(context)).gmu_registered = ((0 as i32)) != 0;
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
}

// source line 3889
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_hwsched_preempt_count_get(mut adreno_dev: *mut adreno_device) -> u32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    if (((*(device)).state) != ((((2 as i32)) as u32))) {
        return (0 as u32);
    }
    return gen7_hwsched_hfi_get_value(adreno_dev, (((120 as i32)) as u32));
}

// source line 3899
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_hwsched_context_destroy(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context) {
    if (!(adreno_hwsched_context_queue_enabled(adreno_dev))) {
        return;
    }
    if (((*(drawctxt)).gmu_context_queue).gmuaddr) != 0 {
        gen7_free_gmu_block(to_gen7_gmu(adreno_dev), (((&raw mut (*(drawctxt)).gmu_context_queue)) as *mut kgsl_memdesc));
    }
    if (((*(drawctxt)).gmu_hw_fence_queue).gmuaddr) != 0 {
        gen7_free_gmu_block(to_gen7_gmu(adreno_dev), (((&raw mut (*(drawctxt)).gmu_hw_fence_queue)) as *mut kgsl_memdesc));
    }
}

// source line 3912
unsafe extern "C" fn register_global_ctxt(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut rcmd: hfi_register_ctxt_cmd = { let mut __init: hfi_register_ctxt_cmd = core::mem::zeroed();
__init.hdr = (0 as u32);
__init };
    let mut pcmd: hfi_context_pointers_cmd = { let mut __init: hfi_context_pointers_cmd = core::mem::zeroed();
__init.hdr = (0 as u32);
__init };
    let mut ret: i32 = 0 as i32;
    if (*(hwsched)).global_ctxt_gmu_registered {
        return (0 as i32);
    }
    if (((((adreno_hwsched_context_queue_enabled(adreno_dev)) as i32)) != 0) && ((!(!(((*(hwsched)).global_ctxtq).hostptr).is_null())))) {
        let mut hdr: *mut gmu_context_queue_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gmu_context_queue_header);
        ret = gen7_alloc_gmu_kernel_block(to_gen7_gmu(adreno_dev), (((&raw mut (*(hwsched)).global_ctxtq)) as *mut kgsl_memdesc), (((4096 as i32)) as u32), (((4 as i32)) as u32), (35 as i32));
        if (ret) != 0 {
            memset((((((&raw mut (*(hwsched)).global_ctxtq)) as *mut kgsl_memdesc)) as *mut core::ffi::c_void), (0 as i32), (208u64));
            return ret;
        }
        hdr = ((((*(hwsched)).global_ctxtq).hostptr) as *mut gmu_context_queue_header);
        core::ptr::write_unaligned(((&raw mut (*(hdr)).start_addr)) as *mut u32, ((((((((*(hwsched)).global_ctxtq).gmuaddr) as u64)).wrapping_add((48u64)))) as u32));
        core::ptr::write_unaligned(((&raw mut (*(hdr)).queue_size)) as *mut u32, ((((((((*(hwsched)).global_ctxtq).size).wrapping_sub((48u64)))) >> (((2 as i32)) as u32))) as u32));
    }
    ret = _CMD_MSG_HDR((((&raw mut (rcmd).hdr)) as *mut u32), (128 as i32), (28u64));
    if (ret) != 0 {
        return ret;
    }
    core::ptr::write_unaligned(((&raw mut (rcmd).ctxt_id)) as *mut u32, (((812 as u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (rcmd).flags)) as *mut u32, (0 as u32));
    ret = gen7_hfi_send_cmd_async(adreno_dev, (((((&raw mut (rcmd))) as *mut hfi_register_ctxt_cmd)) as *mut core::ffi::c_void), (((28u64)) as u32));
    if (ret) != 0 {
        return ret;
    }
    ret = _CMD_MSG_HDR((((&raw mut (pcmd).hdr)) as *mut u32), (134 as i32), (40u64));
    if (ret) != 0 {
        return ret;
    }
    core::ptr::write_unaligned(((&raw mut (pcmd).ctxt_id)) as *mut u32, (((812 as u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (pcmd).sop_addr)) as *mut u64, (((*((*(device)).memstore)).gpuaddr).wrapping_add((32480 as u64))));
    core::ptr::write_unaligned(((&raw mut (pcmd).eop_addr)) as *mut u64, (((*((*(device)).memstore)).gpuaddr).wrapping_add((32488 as u64))));
    if adreno_hwsched_context_queue_enabled(adreno_dev) {
        core::ptr::write_unaligned(((&raw mut (pcmd).gmu_context_queue_addr)) as *mut u32, ((*(hwsched)).global_ctxtq).gmuaddr);
    }
    ret = gen7_hfi_send_cmd_async(adreno_dev, (((((&raw mut (pcmd))) as *mut hfi_context_pointers_cmd)) as *mut core::ffi::c_void), (((40u64)) as u32));
    if (!((ret) != 0)) {
        (*(hwsched)).global_ctxt_gmu_registered = ((1 as i32)) != 0;
    }
    return ret;
}

// source line 3967
unsafe extern "C" fn submit_global_ctxt_cmd(mut adreno_dev: *mut adreno_device, mut gpuaddr: u64, mut size: u32) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut cmd: __anon_rec_edcb068ab868 = { let mut __init: __anon_rec_edcb068ab868 = core::mem::zeroed();
__init };
    let mut seqnum: u32 = 0 as u32;
    let mut cmd_size: u32 = (((44u64)) as u32);
    static mut ts: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    core::ptr::write_unaligned(((&raw mut ((cmd).submit_cmd).ctxt_id)) as *mut u32, (((812 as u64)) as u32));
    core::ptr::write_unaligned(((&raw mut ((cmd).submit_cmd).ts)) as *mut u32, { let __old = ts; let __nv = (__old).wrapping_add(1); ts = __nv; __nv });
    core::ptr::write_unaligned(((&raw mut ((cmd).submit_cmd).numibs)) as *mut u32, (((1 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut ((cmd).issue_ib).addr)) as *mut u64, gpuaddr);
    core::ptr::write_unaligned(((&raw mut ((cmd).issue_ib).size)) as *mut u32, size);
    seqnum = ((atomic_inc_return((((&raw mut (*(hwsched)).submission_seqnum)) as *mut atomic_t))) as u32);
    core::ptr::write_unaligned(((&raw mut ((cmd).submit_cmd).hdr)) as *mut u32, (((130 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut ((cmd).submit_cmd).hdr)) as *mut u32, (((((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((seqnum) as u64)) << (((20 as i32)) as u32))) & ((4293918720 as u64))) } }) | ({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((((cmd_size) >> (((2 as i32)) as u32))) as u64)) << (((8 as i32)) as u32))) & ((65280 as u64))) } }))) | (((core::ptr::read_unaligned(((&raw mut ((cmd).submit_cmd).hdr)) as *const u32)) as u64)))) as u32));
    if adreno_hwsched_context_queue_enabled(adreno_dev) {
        ret = adreno_gmu_context_queue_write(adreno_dev, (((&raw mut (*(hwsched)).global_ctxtq)) as *mut kgsl_memdesc), (((((&raw mut (cmd))) as *mut __anon_rec_edcb068ab868)) as *mut u32), cmd_size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj), (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_submit_time));
    } else {
        ret = gen7_hfi_dispatch_queue_write(adreno_dev, (((3 as i32)) as u32), (((((&raw mut (cmd))) as *mut __anon_rec_edcb068ab868)) as *mut u32), cmd_size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd), (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_submit_time));
    }
    if (!((ret) != 0)) {
        gmu_core_regwrite(device, (((129428 as i32)) as u32), (((4 as u64)) as u32));
    }
    return ret;
}

// source line 4004
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_hwsched_counter_inline_enable(mut adreno_dev: *mut adreno_device, mut group: *const adreno_perfcount_group, mut counter: u32, mut countable: u32) -> i32 {
    let mut hfi: *mut gen7_hwsched_hfi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_hwsched_hfi);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut reg: *mut adreno_perfcount_register = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_perfcount_register);
    let mut val: u32 = 0 as u32;
    let mut cmds: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut count: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut __ret: i32 = 0 as i32;
    let mut __tmp: i32 = 0 as i32;
    let mut region: *mut kgsl_regmap_region = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_regmap_region);
    let mut __timeout_us: u64 = 0 as u64;
    let mut __sleep_us: u64 = 0 as u64;
    let mut __timeout: i64 = 0 as i64;
    let mut ___ret: i32 = 0 as i32;
    let mut __expired: bool = false;
    '__lbl_err: {
        hfi = to_gen7_hwsched_hfi(adreno_dev);
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        reg = (((((*(group)).regs).wrapping_offset((counter) as isize))) as *mut adreno_perfcount_register);
        val = (0 as u32);
        count = (0 as u32);
        ret = register_global_ctxt(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = adreno_allocate_global(device, (((&raw mut (*(hfi)).perfctr_scratch)) as *mut *mut kgsl_memdesc), (4096 as u64), (0 as u32), (16777216 as u64), (0 as u32), ((b"perfctr_scratch\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            break '__lbl_err;
        }
        if ((((*(group)).flags) & ((2 as u64)))) != 0 {
            gen7_perfcounter_update(adreno_dev, reg, ((0 as i32)) != 0, (0 as u32), (*(group)).flags);
        }
        cmds = (((*((*(hfi)).perfctr_scratch)).hostptr) as *mut u32);
        (*(cmds).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type7_packet((((38 as i32)) as u32), (0 as u32));
        (*(cmds).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = cp_type4_packet((*(reg)).select, (((1 as i32)) as u32));
        (*(cmds).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = countable;
        ret = submit_global_ctxt_cmd(adreno_dev, (*((*(hfi)).perfctr_scratch)).gpuaddr, ((count) << (((2 as i32)) as u32)));
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = { let mut __ret: i32 = 0 as i32;
let mut __tmp: i32 = 0 as i32;
let mut region: *mut kgsl_regmap_region = kgsl_regmap_get_region((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), (*(reg)).select);
if ((((!(region).is_null()) && (!((*(region)).ops).is_null()))) && (((*((*(region)).ops)).preaccess).is_some())) {
    (((*((*(region)).ops)).preaccess).unwrap_unchecked())(region);
}
__tmp = { let mut __timeout_us: u64 = (((20000 as i32)) as u64);
let mut __sleep_us: u64 = (((100 as i32)) as u64);
let mut __timeout: i64 = ktime_add_us(ktime_get(), __timeout_us);
let mut ___ret: i32 = 0 as i32;
{
    if ((__sleep_us) != ((0 as u64))) {
        {
        }
    }
}
{
    '__kf_loop_201: loop {
        let mut __expired: bool = (((__timeout_us) != 0) && (((ktime_compare(ktime_get(), __timeout)) > ((0 as i32)))));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        __ret = kgsl_regmap_poll_read(region, (*(reg)).select, (((&raw mut (val))) as *mut u32));
        if (((__ret) != 0) || (((val) == (countable)))) {
            ___ret = (0 as i32);
            break '__kf_loop_201;
        }
        if __expired {
            ___ret = ((110 as i32)).wrapping_neg();
            break '__kf_loop_201;
        }
        if (__sleep_us) != 0 {
            usleep_range(((((__sleep_us) >> (((2 as i32)) as u32))).wrapping_add((((1 as i32)) as u64))), __sleep_us);
        }
        cpu_relax();
    }
}
___ret };
{ let __kf_elvis = __ret; if (__kf_elvis) != 0 { __kf_elvis } else { __tmp } } };
        if (!((ret) != 0)) {
            (*(reg)).value = (0 as u64);
            return ret;
        }
    } // label: err
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Perfcounter %s/%u/%u start via commands failed\n\0".as_ptr()) as *const u8), (*(group)).name, counter, countable);
 };
    return ret;
    0 as i32
}

// source line 4052
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_hwsched_disable_hw_fence_throttle(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut hfi: *mut gen7_hwsched_hfi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_hwsched_hfi);
    let mut drawctxt: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut ts: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    '__lbl_done: {
        hfi = to_gen7_hwsched_hfi(adreno_dev);
        drawctxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
        ts = (0 as u32);
        ret = (0 as i32);
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            return (0 as i32);
        }
        spin_lock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
        drawctxt = ((*(hfi)).hw_fence).defer_drawctxt;
        ts = ((*(hfi)).hw_fence).defer_ts;
        spin_unlock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
        if (!(!(drawctxt).is_null())) {
            break '__lbl_done;
        }
        ret = process_hw_fence_deferred_ctxt(adreno_dev, drawctxt, ts);
        kgsl_context_put((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context));
        adreno_active_count_put(adreno_dev);
    } // label: done
    _disable_hw_fence_throttle(adreno_dev, ((1 as i32)) != 0);
    return ret;
    0 as i32
}

// source line 4083
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_hwsched_get_rb_hostptr(mut adreno_dev: *mut adreno_device, mut gpuaddr: u64, mut size: u32) -> *mut core::ffi::c_void {
    let mut hw_hfi: *mut gen7_hwsched_hfi = to_gen7_hwsched_hfi(adreno_dev);
    let mut offset: u64 = 0 as u64;
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(hw_hfi)).mem_alloc_entries))) { break '__kf_loop_1; }
            let mut md: *mut kgsl_memdesc = ((*((((&raw mut (*(hw_hfi)).mem_alloc_table)) as *mut hfi_mem_alloc_entry)).wrapping_offset((i) as isize))).md;
            if kgsl_gpuaddr_in_memdesc(((md) as *const kgsl_memdesc), gpuaddr, ((size) as u64)) {
                offset = ((gpuaddr).wrapping_sub((*(md)).gpuaddr));
                return ((((*(md)).hostptr) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void);
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

