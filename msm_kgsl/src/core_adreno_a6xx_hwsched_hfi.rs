// ===========================================================================
// LAYER 1: Module Core Logic — adreno_a6xx_hwsched_hfi
// Source: qcom/opensource/graphics-kernel/adreno_a6xx_hwsched_hfi.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t31_init_completion"]
    fn init_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_msm_kgsl_t31_trace_adreno_cmdbatch_retired"]
    fn trace_adreno_cmdbatch_retired(context: *mut kgsl_context, info: *mut retire_info, flags: u32, q_inflight: i32, fault_recovery: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t31_trace_gmu_event"]
    fn trace_gmu_event(event_info: *mut u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t31_trace_kgsl_hfi_send"]
    fn trace_kgsl_hfi_send(id: u32, size: u32, seqnum: u32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut a6xx_hfi_dqs: [dq_info; 4] = unsafe { { let mut __init: [dq_info; 4] = core::mem::zeroed();
__init[0].max_dq = (((4 as i32)) as u32);
__init[0].base_dq_id = (0 as u32);
__init[1].max_dq = (((4 as i32)) as u32);
__init[1].base_dq_id = (((4 as i32)) as u32);
__init[2].max_dq = (((3 as i32)) as u32);
__init[2].base_dq_id = (((8 as i32)) as u32);
__init[3].max_dq = (((3 as i32)) as u32);
__init[3].base_dq_id = (((11 as i32)) as u32);
__init } };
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
use __globals::a6xx_hfi_dqs;
use __globals::hfi_memkind_strings;

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn to_a6xx_hwsched_hfi(mut adreno_dev: *mut adreno_device) -> *mut a6xx_hwsched_hfi {
    let mut a6xx_dev: *mut a6xx_device = { {
}
(((((((adreno_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5024 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut a6xx_device) };
    let mut a6xx_hwsched: *mut a6xx_hwsched_device = { {
}
(((((((a6xx_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut a6xx_hwsched_device) };
    return (((&raw mut (*(a6xx_hwsched)).hwsched_hfi)) as *mut a6xx_hwsched_hfi);
}

// source line 70
unsafe extern "C" fn add_waiter(mut hfi: *mut a6xx_hwsched_hfi, mut hdr: u32, mut ack: *mut pending_cmd) {
    memset(((ack) as *mut core::ffi::c_void), (0 as i32), (128u64));
    init_completion((((&raw mut (*(ack)).complete)) as *mut completion));
    _raw_write_lock_irq((((&raw mut (*(hfi)).msglock)) as *mut rwlock));
    list_add_tail((((&raw mut (*(ack)).node)) as *mut list_head), (((&raw mut (*(hfi)).msglist)) as *mut list_head));
    _raw_write_unlock_irq((((&raw mut (*(hfi)).msglock)) as *mut rwlock));
    (*(ack)).sent_hdr = hdr;
}

// source line 83
unsafe extern "C" fn del_waiter(mut hfi: *mut a6xx_hwsched_hfi, mut ack: *mut pending_cmd) {
    _raw_write_lock_irq((((&raw mut (*(hfi)).msglock)) as *mut rwlock));
    list_del((((&raw mut (*(ack)).node)) as *mut list_head));
    _raw_write_unlock_irq((((&raw mut (*(hfi)).msglock)) as *mut rwlock));
}

// source line 90
unsafe extern "C" fn a6xx_receive_ack_async(mut adreno_dev: *mut adreno_device, mut rcvd: *mut core::ffi::c_void) {
    let mut hfi: *mut a6xx_hwsched_hfi = to_a6xx_hwsched_hfi(adreno_dev);
    let mut gmu_pdev_dev: *mut device = (((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device);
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
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_receive_ack_async\0".as_ptr()) as *const u8))) != 0 {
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
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_receive_ack_async\0".as_ptr()) as *const u8))) != 0 {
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
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_receive_ack_async\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b" id %d seqnum %d\n\0".as_ptr()) as *const u8), (((*((((&raw mut (waiters))) as *mut u32)).wrapping_offset((i) as isize))) & ((((255 as i32)) as u32))), (((((*((((&raw mut (waiters))) as *mut u32)).wrapping_offset((i) as isize))) >> (((20 as i32)) as u32))) & ((((4095 as i32)) as u32))));
 };
            }
        }
    }
}

// source line 137
unsafe extern "C" fn log_profiling_info(mut adreno_dev: *mut adreno_device, mut rcvd: *mut u32) {
    let mut cmd: *mut hfi_ts_retire_cmd = ((rcvd) as *mut hfi_ts_retire_cmd);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut info: retire_info = { let mut __init: retire_info = core::mem::zeroed();
__init.inflight = (0 as i32);
__init };
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    context = kgsl_context_get(device, core::ptr::read_unaligned(((&raw mut (*(cmd)).ctxt_id)) as *const u32));
    if ((context) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context))) {
        return;
    }
    if (!(((((*(context)).flags) & ((((131072 as i32)) as u32)))) != 0)) {
        kgsl_work_period_update(device, (*((*(context)).proc_priv)).period, core::ptr::read_unaligned(((&raw mut (*(cmd)).active)) as *const u64));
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
    trace_adreno_cmdbatch_retired(context, (((&raw mut (info))) as *mut retire_info), (0 as u32), (0 as i32), (0 as u64));
    log_kgsl_cmdbatch_retired_event((*(context)).id, core::ptr::read_unaligned(((&raw mut (*(cmd)).ts)) as *const u32), (*(context)).priority, (0 as u64), core::ptr::read_unaligned(((&raw mut (*(cmd)).sop)) as *const u64), core::ptr::read_unaligned(((&raw mut (*(cmd)).eop)) as *const u64));
    kgsl_context_put(context);
}

// source line 175
unsafe extern "C" fn a6xx_hwsched_lookup_key_value_legacy(mut adreno_dev: *mut adreno_device, mut r#type: u32, mut key: u32) -> u32 {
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

// source line 202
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

// source line 233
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
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP opcode error interrupt | opcode=0x%8.8x\n\0".as_ptr()) as *const u8), a6xx_hwsched_lookup_key_value_legacy(adreno_dev, (((1 as i32)) as u32), (((1 as i32)) as u32)));
 };
                }
            }
            break '__kf_sw_1;
        },
        605 => '__kf_sw_1: {
            {
                let mut status: u32 = a6xx_hwsched_lookup_key_value_legacy(adreno_dev, (((1 as i32)) as u32), (((2 as i32)) as u32));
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
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP | Ringbuffer HW fault | status=0x%8.8x\n\0".as_ptr()) as *const u8), a6xx_hwsched_lookup_key_value_legacy(adreno_dev, (((1 as i32)) as u32), (((3 as i32)) as u32)));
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
                cur = a6xx_hwsched_lookup_key_value_legacy(adreno_dev, (((3 as i32)) as u32), (((1 as i32)) as u32));
                next = a6xx_hwsched_lookup_key_value_legacy(adreno_dev, (((3 as i32)) as u32), (((2 as i32)) as u32));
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

// source line 303
unsafe extern "C" fn a6xx_hwsched_lookup_key_value(mut adreno_dev: *mut adreno_device, mut r#type: u32, mut key: u32) -> u32 {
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

// source line 330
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

// source line 361
unsafe extern "C" fn log_gpu_fault(mut adreno_dev: *mut adreno_device) {
    let mut gmu_pdev_dev: *mut device = (((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device);
    let mut cmd: *mut hfi_context_bad_cmd = ((((*(adreno_dev)).hwsched).ctxt_bad) as *mut hfi_context_bad_cmd);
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
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP opcode error interrupt | opcode=0x%8.8x\n\0".as_ptr()) as *const u8), a6xx_hwsched_lookup_key_value(adreno_dev, (((1 as i32)) as u32), (((1 as i32)) as u32)));
 };
                }
            }
            break '__kf_sw_1;
        },
        605 => '__kf_sw_1: {
            {
                let mut status: u32 = a6xx_hwsched_lookup_key_value(adreno_dev, (((1 as i32)) as u32), (((2 as i32)) as u32));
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
_dev_crit(((gmu_pdev_dev) as *const device), ((b"CP | Ringbuffer HW fault | status=0x%8.8x\n\0".as_ptr()) as *const u8), a6xx_hwsched_lookup_key_value(adreno_dev, (((1 as i32)) as u32), (((3 as i32)) as u32)));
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
                cur = a6xx_hwsched_lookup_key_value(adreno_dev, (((3 as i32)) as u32), (((1 as i32)) as u32));
                next = a6xx_hwsched_lookup_key_value(adreno_dev, (((3 as i32)) as u32), (((2 as i32)) as u32));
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
}

// source line 430
unsafe extern "C" fn process_ctx_bad(mut adreno_dev: *mut adreno_device) {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    if ((((((((*(gmu)).ver).hfi) >> (((16 as i32)) as u32))) & ((((4095 as i32)) as u32)))) < ((((2 as i32)) as u32))) {
        log_gpu_fault_legacy(adreno_dev);
    } else {
        log_gpu_fault(adreno_dev);
    }
    adreno_scheduler_fault(adreno_dev, (((2 as u64)) as u32));
}

// source line 442
unsafe extern "C" fn peek_next_header(mut gmu: *mut a6xx_gmu_device, mut queue_idx: u32) -> u32 {
    let mut mem_addr: *mut kgsl_memdesc = ((*(gmu)).hfi).hfi_mem;
    let mut tbl: *mut hfi_queue_table = (((*(mem_addr)).hostptr) as *mut hfi_queue_table);
    let mut hdr: *mut hfi_queue_header = (((((((&raw mut (*(tbl)).qhdr)) as *mut hfi_queue_header)).wrapping_offset((queue_idx) as isize))) as *mut hfi_queue_header);
    let mut queue: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    if ((core::ptr::read_unaligned(((&raw mut (*(hdr)).status)) as *const u32)) == ((0 as u32))) {
        return (0 as u32);
    }
    if ((core::ptr::read_volatile(((&raw mut (*(hdr)).read_index)) as *const u32)) == (core::ptr::read_volatile(((&raw mut (*(hdr)).write_index)) as *const u32))) {
        return (0 as u32);
    }
    queue = ((((((*(mem_addr)).hostptr) as *mut u8).wrapping_offset(((((848 as u64)).wrapping_add(((((queue_idx).wrapping_mul((((4096 as i32)) as u32)))) as u64)))) as isize) as *mut core::ffi::c_void)) as *mut u32);
    return (*(queue).wrapping_offset((core::ptr::read_volatile(((&raw mut (*(hdr)).read_index)) as *const u32)) as isize));
}

// source line 460
unsafe extern "C" fn a6xx_hwsched_process_msgq(mut adreno_dev: *mut adreno_device) {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut hw_hfi: *mut a6xx_hwsched_hfi = to_a6xx_hwsched_hfi(adreno_dev);
    let mut rcvd: [u32; 19] = core::mem::zeroed::<[u32; 19]>();
    let mut next_hdr: u32 = 0 as u32;
    if (!(((((((*(hw_hfi)).irq_mask) as u64)) & ((1 as u64)))) != 0)) {
        return;
    }
    mutex_lock((((&raw mut (*(hw_hfi)).msgq_mutex)) as *mut mutex));
    {
        '__kf_loop_1: loop {
            next_hdr = peek_next_header(gmu, (((1 as i32)) as u32));
            if (!((next_hdr) != 0)) {
                break '__kf_loop_1;
            }
            if ((((next_hdr) & ((((255 as i32)) as u32)))) == ((((150 as i32)) as u32))) {
                a6xx_hfi_queue_read(gmu, (((1 as i32)) as u32), ((((*(adreno_dev)).hwsched).ctxt_bad) as *mut u32), (((1024 as i32)) as u32));
                process_ctx_bad(adreno_dev);
                continue '__kf_loop_1;
            }
            a6xx_hfi_queue_read(gmu, (((1 as i32)) as u32), (((&raw mut (rcvd))) as *mut u32), (((76u64)) as u32));
            if (((((((*((((&raw mut (rcvd))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) >> (((16 as i32)) as u32))) & ((((15 as i32)) as u32)))) == ((((1 as i32)) as u32))) {
                a6xx_receive_ack_async(adreno_dev, (((((&raw mut (rcvd))) as *mut u32)) as *mut core::ffi::c_void));
            } else {
                if (((((*((((&raw mut (rcvd))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((255 as i32)) as u32)))) == ((((133 as i32)) as u32))) {
                    adreno_scheduler_queue(adreno_dev);
                    log_profiling_info(adreno_dev, (((&raw mut (rcvd))) as *mut u32));
                } else {
                    if (((((*((((&raw mut (rcvd))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((255 as i32)) as u32)))) == ((((111 as i32)) as u32))) {
                        let mut cmd: *mut hfi_gmu_cntr_release_cmd = (((((&raw mut (rcvd))) as *mut u32)) as *mut hfi_gmu_cntr_release_cmd);
                        adreno_perfcounter_put(adreno_dev, core::ptr::read_unaligned(((&raw mut (*(cmd)).group_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(cmd)).countable)) as *const u32), (((1 as i32)) as u32));
                    }
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(hw_hfi)).msgq_mutex)) as *mut mutex));
}

// source line 508
unsafe extern "C" fn process_log_block(mut adreno_dev: *mut adreno_device, mut data: *mut core::ffi::c_void) {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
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

// source line 526
unsafe extern "C" fn a6xx_hwsched_process_dbgq(mut adreno_dev: *mut adreno_device, mut limited: bool) {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut rcvd: [u32; 19] = core::mem::zeroed::<[u32; 19]>();
    let mut recovery: bool = ((0 as i32)) != 0;
    '__kf_loop_1: while ((a6xx_hfi_queue_read(gmu, (((2 as i32)) as u32), (((&raw mut (rcvd))) as *mut u32), (((76u64)) as u32))) > ((0 as i32))) {
        if (((((*((((&raw mut (rcvd))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((255 as i32)) as u32)))) == ((((100 as i32)) as u32))) {
            adreno_a6xx_receive_err_req(gmu, (((((&raw mut (rcvd))) as *mut u32)) as *mut core::ffi::c_void));
            recovery = ((1 as i32)) != 0;
            break '__kf_loop_1;
        }
        if (((((*((((&raw mut (rcvd))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((255 as i32)) as u32)))) == ((((101 as i32)) as u32))) {
            adreno_a6xx_receive_debug_req(gmu, (((((&raw mut (rcvd))) as *mut u32)) as *mut core::ffi::c_void));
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
    adreno_scheduler_fault(adreno_dev, (((32 as u64)) as u32));
}

// source line 558
unsafe extern "C" fn a6xx_hwsched_hfi_handler(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut adreno_dev: *mut adreno_device = ((data) as *mut adreno_device);
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut hfi: *mut a6xx_hwsched_hfi = to_a6xx_hwsched_hfi(adreno_dev);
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
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_hwsched_hfi_handler\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU CM3 fault interrupt received\n\0".as_ptr()) as *const u8));
 };
            }
        }
        adreno_scheduler_fault(adreno_dev, (((32 as u64)) as u32));
    }
    { let __old = status; let __nv = (__old & ((((33554431 as u64)) as u32))); status = __nv; __nv };
    if (((status) & ((!((*(hfi)).irq_mask))))) != 0 {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_hwsched_hfi_handler\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Unhandled HFI interrupts 0x%x\n\0".as_ptr()) as *const u8), ((status) & ((!((*(hfi)).irq_mask)))));
 };
        }
    }
    return (((1 as i32)) as u32);
}

// source line 610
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
                __kabi_asm_msm_kgsl_adreno_a6xx_hwsched_hfi_99();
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

// source line 630
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hfi_send_cmd_async(mut adreno_dev: *mut adreno_device, mut data: *mut core::ffi::c_void, mut size_bytes: u32) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_gmu_device);
    let mut hfi: *mut a6xx_hwsched_hfi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_hwsched_hfi);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut cmd: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut seqnum: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut pending_ack: pending_cmd = core::mem::zeroed::<pending_cmd>();
    '__lbl_done: {
        gmu = to_a6xx_gmu(adreno_dev);
        hfi = to_a6xx_hwsched_hfi(adreno_dev);
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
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
        rc = a6xx_hfi_cmdq_write(adreno_dev, cmd, size_bytes);
        if (rc) != 0 {
            break '__lbl_done;
        }
        rc = adreno_hwsched_wait_ack_completion(adreno_dev, (((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device), (((&raw mut (pending_ack))) as *mut pending_cmd), Some(a6xx_hwsched_process_msgq));
        if (rc) != 0 {
            break '__lbl_done;
        }
        rc = check_ack_failure(adreno_dev, (((&raw mut (pending_ack))) as *mut pending_cmd));
    } // label: done
    del_waiter(hfi, (((&raw mut (pending_ack))) as *mut pending_cmd));
    return rc;
    0 as i32
}

// source line 662
unsafe extern "C" fn init_queues(mut hfi: *mut a6xx_hfi) {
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
__init.qhdr[16].r#type = (((784 as i32)) as u32);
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

// source line 709
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hwsched_hfi_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut hw_hfi: *mut a6xx_hwsched_hfi = to_a6xx_hwsched_hfi(adreno_dev);
    let mut hfi: *mut a6xx_hfi = to_a6xx_hfi(adreno_dev);
    if IS_ERR_OR_NULL((((*(hw_hfi)).big_ib) as *const core::ffi::c_void)) {
        (*(hw_hfi)).big_ib = reserve_gmu_kernel_block(to_a6xx_gmu(adreno_dev), (0 as u32), (((24000 as u64)) as u32), (((4 as i32)) as u32), (0 as u32));
        if __kforge_is_err((((*(hw_hfi)).big_ib) as *const core::ffi::c_void)) {
            return ((__kforge_ptr_err((((*(hw_hfi)).big_ib) as *const core::ffi::c_void))) as i32);
        }
    }
    if ((((((*((*(adreno_dev)).gpucore)).features) & ((32768 as u64)))) != 0) && ((((IS_ERR_OR_NULL((((*(hw_hfi)).big_ib_recurring) as *const core::ffi::c_void))) as i32)) != 0)) {
        (*(hw_hfi)).big_ib_recurring = reserve_gmu_kernel_block(to_a6xx_gmu(adreno_dev), (0 as u32), (((24000 as u64)) as u32), (((4 as i32)) as u32), (0 as u32));
        if __kforge_is_err((((*(hw_hfi)).big_ib_recurring) as *const core::ffi::c_void)) {
            return ((__kforge_ptr_err((((*(hw_hfi)).big_ib_recurring) as *const core::ffi::c_void))) as i32);
        }
    }
    if IS_ERR_OR_NULL((((*(hfi)).hfi_mem) as *const core::ffi::c_void)) {
        (*(hfi)).hfi_mem = reserve_gmu_kernel_block(to_a6xx_gmu(adreno_dev), (0 as u32), (((70488 as u64)) as u32), (((4 as i32)) as u32), (0 as u32));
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
    }
    return PTR_ERR_OR_ZERO((((*(hw_hfi)).f2h_task) as *const core::ffi::c_void));
}

// source line 747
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

// source line 760
unsafe extern "C" fn gmu_import_buffer(mut adreno_dev: *mut adreno_device, mut entry: *mut hfi_mem_alloc_entry) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut desc: *mut hfi_mem_alloc_desc = (((&raw mut (*(entry)).desc)) as *mut hfi_mem_alloc_desc);
    let mut attrs: i32 = get_attrs(core::ptr::read_unaligned(((&raw mut (*(desc)).flags)) as *const u32));
    let mut vma: *mut gmu_vma_entry = (((((*(gmu)).vma).wrapping_offset(((4 as i32)) as isize))) as *mut gmu_vma_entry);
    let mut ret: i32 = 0 as i32;
    if (((((core::ptr::read_unaligned(((&raw mut (*(desc)).flags)) as *const u32)) as u64)) & ((128 as u64)))) != 0 {
        vma = (((((*(gmu)).vma).wrapping_offset(((1 as i32)) as isize))) as *mut gmu_vma_entry);
    }
    if (((((*(vma)).next_va).wrapping_add(core::ptr::read_unaligned(((&raw mut (*(desc)).size)) as *const u32)))) > ((((*(vma)).start).wrapping_add((*(vma)).size)))) {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU mapping too big. available: %d required: %d\n\0".as_ptr()) as *const u8), (((*(vma)).next_va).wrapping_sub((*(vma)).start)), core::ptr::read_unaligned(((&raw mut (*(desc)).size)) as *const u32));
 };
        return ((12 as i32)).wrapping_neg();
    }
    ret = gmu_core_map_memdesc(((*(device)).gmu_core).domain, (*(entry)).md, (((*(vma)).next_va) as u64), attrs);
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"gmu map err: 0x%08x, %x\n\0".as_ptr()) as *const u8), (*(vma)).next_va, attrs);
 };
        return ret;
    }
    (*((*(entry)).md)).gmuaddr = (*(vma)).next_va;
    { let __lp = ((&raw mut (*(vma)).next_va)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(core::ptr::read_unaligned(((&raw mut (*(desc)).size)) as *const u32)); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 793
unsafe extern "C" fn lookup_mem_alloc_table(mut adreno_dev: *mut adreno_device, mut desc: *mut hfi_mem_alloc_desc) -> *mut hfi_mem_alloc_entry {
    let mut hw_hfi: *mut a6xx_hwsched_hfi = to_a6xx_hwsched_hfi(adreno_dev);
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

// source line 810
unsafe extern "C" fn get_mem_alloc_entry(mut adreno_dev: *mut adreno_device, mut desc: *mut hfi_mem_alloc_desc) -> *mut hfi_mem_alloc_entry {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gmu_pdev_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut hfi: *mut a6xx_hwsched_hfi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_hwsched_hfi);
    let mut entry: *mut hfi_mem_alloc_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_mem_alloc_entry);
    let mut gmu: *mut a6xx_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_gmu_device);
    let mut flags: u64 = 0 as u64;
    let mut r#priv: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut memkind_string: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ret__1: i32 = 0 as i32;
    let mut ret__2: i32 = 0 as i32;
    '__lbl_done: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        gmu_pdev_dev = (((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device);
        hfi = to_a6xx_hwsched_hfi(adreno_dev);
        entry = lookup_mem_alloc_table(adreno_dev, desc);
        gmu = to_a6xx_gmu(adreno_dev);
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
        if (!((((((core::ptr::read_unaligned(((&raw mut (*(desc)).flags)) as *const u32)) as u64)) & ((1 as u64)))) != 0)) {
            if ((core::ptr::read_unaligned(((&raw mut (*(desc)).mem_kind)) as *const u32)) == ((((19 as i32)) as u32))) {
                (*(entry)).md = reserve_gmu_kernel_block_fixed(gmu, (0 as u32), core::ptr::read_unaligned(((&raw mut (*(desc)).size)) as *const u32), (((if (((((core::ptr::read_unaligned(((&raw mut (*(desc)).flags)) as *const u32)) as u64)) & ((128 as u64)))) != 0 { (1 as i32) } else { (4 as i32) })) as u32), ((b"qcom,ipc-core\0".as_ptr()) as *const u8), get_attrs(core::ptr::read_unaligned(((&raw mut (*(desc)).flags)) as *const u32)), core::ptr::read_unaligned(((&raw mut (*(desc)).align)) as *const u32));
            } else {
                (*(entry)).md = reserve_gmu_kernel_block(gmu, (0 as u32), core::ptr::read_unaligned(((&raw mut (*(desc)).size)) as *const u32), (((if (((((core::ptr::read_unaligned(((&raw mut (*(desc)).flags)) as *const u32)) as u64)) & ((128 as u64)))) != 0 { (1 as i32) } else { (4 as i32) })) as u32), core::ptr::read_unaligned(((&raw mut (*(desc)).align)) as *const u32));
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
        (*(entry)).md = kgsl_allocate_global(device, ((core::ptr::read_unaligned(((&raw mut (*(desc)).size)) as *const u32)) as u64), (0 as u32), flags, r#priv, memkind_string);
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

// source line 913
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

// source line 936
unsafe extern "C" fn mem_alloc_reply(mut adreno_dev: *mut adreno_device, mut rcvd: *mut core::ffi::c_void) -> i32 {
    let mut desc: hfi_mem_alloc_desc = { let mut __init: hfi_mem_alloc_desc = core::mem::zeroed();
__init.gpu_addr = (0 as u64);
__init };
    let mut out: hfi_mem_alloc_reply_cmd = { let mut __init: hfi_mem_alloc_reply_cmd = core::mem::zeroed();
__init.hdr = (0 as u32);
__init };
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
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
    return a6xx_hfi_cmdq_write(adreno_dev, (((((&raw mut (out))) as *mut hfi_mem_alloc_reply_cmd)) as *mut u32), (((44u64)) as u32));
}

// source line 960
unsafe extern "C" fn gmu_cntr_register_reply(mut adreno_dev: *mut adreno_device, mut rcvd: *mut core::ffi::c_void) -> i32 {
    let mut r#in: *mut hfi_gmu_cntr_register_cmd = ((rcvd) as *mut hfi_gmu_cntr_register_cmd);
    let mut out: hfi_gmu_cntr_register_reply_cmd = { let mut __init: hfi_gmu_cntr_register_reply_cmd = core::mem::zeroed();
__init.hdr = (0 as u32);
__init };
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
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
    return a6xx_hfi_cmdq_write(adreno_dev, (((((&raw mut (out))) as *mut hfi_gmu_cntr_register_reply_cmd)) as *mut u32), (((24u64)) as u32));
}

// source line 987
unsafe extern "C" fn send_start_msg(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_gmu_device);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gmu_pdev_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut seqnum: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut cmd: hfi_start_cmd = core::mem::zeroed::<hfi_start_cmd>();
    let mut rcvd: [u32; 19] = core::mem::zeroed::<[u32; 19]>();
    let mut pending_ack: pending_cmd = core::mem::zeroed::<pending_cmd>();
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                gmu = to_a6xx_gmu(adreno_dev);
                device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
                gmu_pdev_dev = (((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device);
                pending_ack = { let mut __init: pending_cmd = core::mem::zeroed();
__init.sent_hdr = (0 as u32);
__init };
                rc = _CMD_MSG_HDR((((&raw mut (cmd).hdr)) as *mut u32), (10 as i32), (4u64));
                if (rc) != 0 {
                    return rc;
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
                rc = a6xx_hfi_cmdq_write(adreno_dev, (((((&raw mut (cmd))) as *mut hfi_start_cmd)) as *mut u32), (((4u64)) as u32));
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
                rc = a6xx_hfi_queue_read(gmu, (((1 as i32)) as u32), (((&raw mut (rcvd))) as *mut u32), (((76u64)) as u32));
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
                            rc = a6xx_receive_ack_cmd(gmu, (((((&raw mut (rcvd))) as *mut u32)) as *mut core::ffi::c_void), (((&raw mut (pending_ack))) as *mut pending_cmd));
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

// source line 1070
unsafe extern "C" fn reset_hfi_mem_records(mut adreno_dev: *mut adreno_device) {
    let mut hw_hfi: *mut a6xx_hwsched_hfi = to_a6xx_hwsched_hfi(adreno_dev);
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

// source line 1086
unsafe extern "C" fn reset_hfi_queues(mut adreno_dev: *mut adreno_device) {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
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

// source line 1103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hwsched_hfi_stop(mut adreno_dev: *mut adreno_device) {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut hfi: *mut a6xx_hwsched_hfi = to_a6xx_hwsched_hfi(adreno_dev);
    { let __lp = ((&raw mut (*(hfi)).irq_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as u64)))) as u32))); *__lp = __nv; __nv };
    a6xx_hwsched_process_msgq(adreno_dev);
    a6xx_hwsched_process_dbgq(adreno_dev, ((0 as i32)) != 0);
    kgsl_pwrctrl_axi((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), ((0 as i32)) != 0);
    clear_bit((((2 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
    reset_hfi_mem_records(adreno_dev);
}

// source line 1131
unsafe extern "C" fn enable_async_hfi(mut adreno_dev: *mut adreno_device) {
    let mut hfi: *mut a6xx_hwsched_hfi = to_a6xx_hwsched_hfi(adreno_dev);
    { let __lp = ((&raw mut (*(hfi)).irq_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
    gmu_core_regwrite((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((129427 as i32)) as u32), (!((*(hfi)).irq_mask)));
}

// source line 1141
unsafe extern "C" fn enable_preemption(mut adreno_dev: *mut adreno_device) -> i32 {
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
    ret = a6xx_hfi_send_feature_ctrl(adreno_dev, (((2 as i32)) as u32), (((1 as i32)) as u32), data);
    if (ret) != 0 {
        return ret;
    }
    return a6xx_hfi_send_set_value(adreno_dev, (((117 as i32)) as u32), (((1 as i32)) as u32), (((160015 as u64)) as u32));
}

// source line 1172
unsafe extern "C" fn enable_gmu_stats(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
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
    return a6xx_hfi_send_feature_ctrl(adreno_dev, (((18 as i32)) as u32), (((1 as i32)) as u32), data);
}

// source line 1190
unsafe extern "C" fn a6xx_hfi_send_perfcounter_feature_ctrl(mut adreno_dev: *mut adreno_device) -> i32 {
    if (*(adreno_dev)).perfcounter {
        return a6xx_hfi_send_feature_ctrl(adreno_dev, (((26 as i32)) as u32), (0 as u32), (0 as u32));
    }
    return (0 as i32);
}

// source line 1205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hwsched_hfi_start(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_gmu_device);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        gmu = to_a6xx_gmu(adreno_dev);
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        reset_hfi_queues(adreno_dev);
        ret = a6xx_gmu_hfi_start(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = a6xx_hfi_send_generic_req(adreno_dev, (((((&raw mut ((*(gmu)).hfi).dcvs_table)) as *mut hfi_dcvstable_cmd)) as *mut core::ffi::c_void), (((236u64)) as u32));
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = a6xx_hfi_send_generic_req(adreno_dev, (((((&raw mut ((*(gmu)).hfi).bw_table)) as *mut hfi_bwtable_cmd)) as *mut core::ffi::c_void), (((640u64)) as u32));
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = a6xx_hfi_send_acd_feature_ctrl(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = a6xx_hfi_send_lm_feature_ctrl(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = a6xx_hfi_send_bcl_feature_ctrl(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = a6xx_hfi_send_feature_ctrl(adreno_dev, (((1 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = a6xx_hfi_send_feature_ctrl(adreno_dev, (((16 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
        if (ret) != 0 {
            break '__lbl_err;
        }
        if ((((*((*(adreno_dev)).gpucore)).features) & ((32768 as u64)))) != 0 {
            ret = a6xx_hfi_send_feature_ctrl(adreno_dev, (((23 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
            if (ret) != 0 {
                break '__lbl_err;
            }
        }
        ret = a6xx_hfi_send_perfcounter_feature_ctrl(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        if adreno_long_ib_detect(adreno_dev) {
            ret = a6xx_hfi_send_feature_ctrl(adreno_dev, (((17 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
            if (ret) != 0 {
                break '__lbl_err;
            }
        }
        enable_gmu_stats(adreno_dev);
        if (*(gmu)).log_stream_enable {
            a6xx_hfi_send_set_value(adreno_dev, (((119 as i32)) as u32), (0 as u32), (((1 as i32)) as u32));
        }
        if ((*(gmu)).log_group_mask) != 0 {
            a6xx_hfi_send_set_value(adreno_dev, (((111 as i32)) as u32), (0 as u32), (*(gmu)).log_group_mask);
        }
        ret = a6xx_hfi_send_core_fw_start(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = enable_preemption(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = send_start_msg(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        enable_async_hfi(adreno_dev);
        set_bit((((2 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
        ret = kgsl_pwrctrl_setup_default_votes(device);
    } // label: err
    if (ret) != 0 {
        a6xx_hwsched_hfi_stop(adreno_dev);
    }
    return ret;
    0 as i32
}

// source line 1299
unsafe extern "C" fn submit_raw_cmds(mut adreno_dev: *mut adreno_device, mut cmds: *mut core::ffi::c_void, mut size_bytes: u32, mut str: *const u8) -> i32 {
    let mut ret: i32 = a6xx_hfi_send_cmd_async(adreno_dev, cmds, size_bytes);
    if (ret) != 0 {
        return ret;
    }
    ret = gmu_core_timed_poll_check((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((146188 as i32)) as u32), (0 as u32), (((200 as i32)) as u32), (((8388608 as u64)) as u32));
    if (ret) != 0 {
        a6xx_spin_idle_debug(adreno_dev, str);
    }
    return ret;
}

// source line 1316
unsafe extern "C" fn cp_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut cmds: [u32; 12] = core::mem::zeroed::<[u32; 12]>();
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((131 as i32)) as u32);
    a6xx_cp_init_cmds(adreno_dev, (((((((&raw mut (cmds))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32));
    return submit_raw_cmds(adreno_dev, (((((&raw mut (cmds))) as *mut u32)) as *mut core::ffi::c_void), (((48u64)) as u32), ((b"CP initialization failed to idle\n\0".as_ptr()) as *const u8));
}

// source line 1328
unsafe extern "C" fn send_switch_to_unsecure(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut cmds: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((131 as i32)) as u32);
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = cp_type7_packet((((102 as i32)) as u32), (((1 as i32)) as u32));
    (*((((&raw mut (cmds))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (0 as u32);
    return submit_raw_cmds(adreno_dev, (((((&raw mut (cmds))) as *mut u32)) as *mut core::ffi::c_void), (((12u64)) as u32), ((b"Switch to unsecure failed to idle\n\0".as_ptr()) as *const u8));
}

// source line 1341
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hwsched_cp_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut a6xx_core: *const adreno_a6xx_core = to_a6xx_core(adreno_dev);
    let mut fw: *mut adreno_firmware = (((((((&raw mut (*(adreno_dev)).fw)) as *mut adreno_firmware)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_firmware);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    kgsl_regwrite(device, (((2096 as i32)) as u32), (((((*((*(fw)).memdesc)).gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((2097 as i32)) as u32), (((((((*((*(fw)).memdesc)).gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    ret = cp_init(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = adreno_zap_shader_load(adreno_dev, (*(a6xx_core)).zap_name);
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

// source line 1371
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
    ret = _CMD_MSG_HDR((((&raw mut (rcmd).hdr)) as *mut u32), (128 as i32), (28u64));
    if (ret) != 0 {
        return ret;
    }
    core::ptr::write_unaligned(((&raw mut (rcmd).ctxt_id)) as *mut u32, (((812 as u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (rcmd).flags)) as *mut u32, (0 as u32));
    ret = a6xx_hfi_send_cmd_async(adreno_dev, (((((&raw mut (rcmd))) as *mut hfi_register_ctxt_cmd)) as *mut core::ffi::c_void), (((28u64)) as u32));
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
    ret = a6xx_hfi_send_cmd_async(adreno_dev, (((((&raw mut (pcmd))) as *mut hfi_context_pointers_cmd)) as *mut core::ffi::c_void), (((40u64)) as u32));
    if (!((ret) != 0)) {
        (*(hwsched)).global_ctxt_gmu_registered = ((1 as i32)) != 0;
    }
    return ret;
}

// source line 1412
unsafe extern "C" fn submit_global_ctxt_cmd(mut adreno_dev: *mut adreno_device, mut gpuaddr: u64, mut size: u32) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut cmd: __anon_rec_d5841939a3ae = { let mut __init: __anon_rec_d5841939a3ae = core::mem::zeroed();
__init };
    let mut seqnum: u32 = 0 as u32;
    let mut cmd_size: u32 = (((44u64)) as u32);
    static mut ts: u32 = 0 as u32;
    let mut ret: i32 = (0 as i32);
    core::ptr::write_unaligned(((&raw mut ((cmd).submit_cmd).ctxt_id)) as *mut u32, (((812 as u64)) as u32));
    core::ptr::write_unaligned(((&raw mut ((cmd).submit_cmd).ts)) as *mut u32, { let __old = ts; let __nv = (__old).wrapping_add(1); ts = __nv; __nv });
    core::ptr::write_unaligned(((&raw mut ((cmd).submit_cmd).numibs)) as *mut u32, (((1 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut ((cmd).issue_ib).addr)) as *mut u64, gpuaddr);
    core::ptr::write_unaligned(((&raw mut ((cmd).issue_ib).size)) as *mut u32, size);
    seqnum = ((atomic_inc_return((((&raw mut ((*(adreno_dev)).hwsched).submission_seqnum)) as *mut atomic_t))) as u32);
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
    ret = a6xx_hfi_dispatch_queue_write(adreno_dev, (((3 as i32)) as u32), (((((&raw mut (cmd))) as *mut __anon_rec_d5841939a3ae)) as *mut u32), cmd_size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd), (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_submit_time));
    if (!((ret) != 0)) {
        gmu_core_regwrite(device, (((129428 as i32)) as u32), (((4 as u64)) as u32));
    }
    return ret;
}

// source line 1443
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hwsched_counter_inline_enable(mut adreno_dev: *mut adreno_device, mut group: *const adreno_perfcount_group, mut counter: u32, mut countable: u32) -> i32 {
    let mut hfi: *mut a6xx_hwsched_hfi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_hwsched_hfi);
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
        hfi = to_a6xx_hwsched_hfi(adreno_dev);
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
            a6xx_perfcounter_update(adreno_dev, reg, ((0 as i32)) != 0);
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

// source line 1489
unsafe extern "C" fn is_queue_empty(mut adreno_dev: *mut adreno_device, mut queue_idx: u32) -> bool {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut mem_addr: *mut kgsl_memdesc = ((*(gmu)).hfi).hfi_mem;
    let mut tbl: *mut hfi_queue_table = (((*(mem_addr)).hostptr) as *mut hfi_queue_table);
    let mut hdr: *mut hfi_queue_header = (((((((&raw mut (*(tbl)).qhdr)) as *mut hfi_queue_header)).wrapping_offset((queue_idx) as isize))) as *mut hfi_queue_header);
    if ((core::ptr::read_unaligned(((&raw mut (*(hdr)).status)) as *const u32)) == ((0 as u32))) {
        return ((1 as i32)) != 0;
    }
    if ((core::ptr::read_volatile(((&raw mut (*(hdr)).read_index)) as *const u32)) == (core::ptr::read_volatile(((&raw mut (*(hdr)).write_index)) as *const u32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1505
unsafe extern "C" fn hfi_f2h_main(mut arg: *mut core::ffi::c_void) -> i32 {
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut hfi: *mut a6xx_hwsched_hfi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_hwsched_hfi);
    let mut gmu: *mut a6xx_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_gmu_device);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                adreno_dev = ((arg) as *mut adreno_device);
                hfi = to_a6xx_hwsched_hfi(adreno_dev);
                gmu = to_a6xx_gmu(adreno_dev);
                device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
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
                    a6xx_hwsched_process_msgq(adreno_dev);
                    gmu_core_process_trace_data(device, (((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device), (((&raw mut (*(gmu)).trace)) as *mut kgsl_gmu_trace));
                    a6xx_hwsched_process_dbgq(adreno_dev, ((1 as i32)) != 0);
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1534
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hwsched_hfi_probe(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut hw_hfi: *mut a6xx_hwsched_hfi = to_a6xx_hwsched_hfi(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    ((*(gmu)).hfi).irq = kgsl_request_irq(((*(device)).gmu_core).pdev, ((b"kgsl_hfi_irq\0".as_ptr()) as *const u8), Some(a6xx_hwsched_hfi_handler), ((adreno_dev) as *mut core::ffi::c_void));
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
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (*(hw_hfi)).f2h_wq)) as *mut wait_queue_head), ((b"&hw_hfi->f2h_wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(hw_hfi)).msgq_mutex)) as *mut mutex), ((b"&hw_hfi->msgq_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    return (0 as i32);
}

// source line 1559
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hwsched_hfi_remove(mut adreno_dev: *mut adreno_device) {
    let mut hw_hfi: *mut a6xx_hwsched_hfi = to_a6xx_hwsched_hfi(adreno_dev);
    if !((*(hw_hfi)).f2h_task).is_null() {
        kthread_stop((*(hw_hfi)).f2h_task);
    }
}

// source line 1567
unsafe extern "C" fn get_next_dq(mut priority: u32) -> u32 {
    let mut info: *mut dq_info = (((((((&raw mut (a6xx_hfi_dqs))) as *mut dq_info)).wrapping_offset((priority) as isize))) as *mut dq_info);
    let mut next: u32 = (((*(info)).base_dq_id).wrapping_add((*(info)).offset));
    (*(info)).offset = { let __a: u32 = (((*(info)).offset).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (*(info)).max_dq; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    return next;
}

// source line 1577
unsafe extern "C" fn get_dq_id(mut context: *mut kgsl_context) -> u32 {
    let mut level: u32 = adreno_get_level(context);
    return get_next_dq(level);
}

// source line 1584
unsafe extern "C" fn send_context_register(mut adreno_dev: *mut adreno_device, mut context: *mut kgsl_context) -> i32 {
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
    core::ptr::write_unaligned(((&raw mut (cmd).ctxt_idr)) as *mut u32, ((pid_nr((*((*(context)).proc_priv)).pid)) as u32));
    core::ptr::write_unaligned(((&raw mut (cmd).ctxt_bank)) as *mut u32, ((kgsl_mmu_pagetable_get_context_bank(pt, context)) as u32));
    return a6xx_hfi_send_cmd_async(adreno_dev, (((((&raw mut (cmd))) as *mut hfi_register_ctxt_cmd)) as *mut core::ffi::c_void), (((28u64)) as u32));
}

// source line 1615
unsafe extern "C" fn send_context_pointers(mut adreno_dev: *mut adreno_device, mut context: *mut kgsl_context) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut cmd: hfi_context_pointers_cmd = { let mut __init: hfi_context_pointers_cmd = core::mem::zeroed();
__init.hdr = (0 as u32);
__init };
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
    return a6xx_hfi_send_cmd_async(adreno_dev, (((((&raw mut (cmd))) as *mut hfi_context_pointers_cmd)) as *mut core::ffi::c_void), (((40u64)) as u32));
}

// source line 1636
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
            adreno_scheduler_fault(adreno_dev, (((32 as u64)) as u32));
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
            adreno_scheduler_fault(adreno_dev, (((32 as u64)) as u32));
        }
        return ret;
    }
    (*(context)).gmu_registered = ((1 as i32)) != 0;
    (*(context)).gmu_dispatch_queue = get_dq_id(context);
    return (0 as i32);
}

// source line 1675
unsafe extern "C" fn populate_ibs(mut adreno_dev: *mut adreno_device, mut cmd: *mut hfi_submit_cmd, mut cmdobj: *mut kgsl_drawobj_cmd) {
    let mut issue_ib: *mut hfi_issue_ib = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_issue_ib);
    let mut ib: *mut kgsl_memobj_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memobj_node);
    if (((((*(cmdobj)).numibs) as u64)) > ((82 as u64))) {
        let mut hfi: *mut a6xx_hwsched_hfi = to_a6xx_hwsched_hfi(adreno_dev);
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

// source line 1709
unsafe extern "C" fn a6xx_hfi_dispatch_queue_write(mut adreno_dev: *mut adreno_device, mut queue_idx: u32, mut msg: *mut u32, mut size_bytes: u32, mut cmdobj: *mut kgsl_drawobj_cmd, mut time: *mut adreno_submit_time) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_gmu_device);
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
        gmu = to_a6xx_gmu(adreno_dev);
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
        if ((((((((*(gmu)).ver).hfi) >> (((28 as i32)) as u32))) & ((((15 as i32)) as u32)))) >= ((((2 as i32)) as u32))) {
            {
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (align_size))) { break '__kf_loop_2; }
                    (*(queue).wrapping_offset((write) as isize)) = (4210752250 as u32);
                    write = { let __a: u32 = ((write).wrapping_add((((1 as i32)) as u32))); let __b: u32 = core::ptr::read_unaligned(((&raw mut (*(hdr)).queue_size)) as *const u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
                }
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

// source line 1773
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hwsched_submit_drawobj(mut adreno_dev: *mut adreno_device, mut drawobj: *mut kgsl_drawobj) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cmd_sizebytes: u32 = 0 as u32;
    let mut seqnum: u32 = 0 as u32;
    let mut cmdobj: *mut kgsl_drawobj_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
    let mut cmd: *mut hfi_submit_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_submit_cmd);
    let mut time: adreno_submit_time = core::mem::zeroed::<adreno_submit_time>();
    let mut drawctxt: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut __ret_warn_on: i32 = 0 as i32;
    static mut cmdbuf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_skipib: {
        ret = (0 as i32);
        cmdobj = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) };
        time = { let mut __init: adreno_submit_time = core::mem::zeroed();
__init.ticks = (0 as u64);
__init };
        drawctxt = { {
}
((((((((*(drawobj)).context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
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
        if (((((((*(cmdobj)).numibs) as u64)) > ((82 as u64)))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            cmd_sizebytes = (((32u64)) as u32);
        } else {
            cmd_sizebytes = (((((32u64)).wrapping_add((((12u64)).wrapping_mul((((*(cmdobj)).numibs) as u64)))))) as u32);
        }
        if ({ let mut __ret_warn_on: i32 = (((!((!(((cmd_sizebytes) > ((((1024 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_a6xx_hwsched_hfi_100();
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
    ret = a6xx_hfi_dispatch_queue_write(adreno_dev, (((((3 as i32)) as u32)).wrapping_add((*((*(drawobj)).context)).gmu_dispatch_queue)), ((cmd) as *mut u32), cmd_sizebytes, cmdobj, (((&raw mut (time))) as *mut adreno_submit_time));
    if (ret) != 0 {
        return ret;
    }
    gmu_core_regwrite((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((129428 as i32)) as u32), (((((1 as u64)) << (((((*((*(drawobj)).context)).gmu_dispatch_queue).wrapping_add((((2 as i32)) as u32)))) as u32))) as u32));
    (*(drawctxt)).internal_timestamp = (*(drawobj)).timestamp;
    return ret;
    0 as i32
}

// source line 1860
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hwsched_send_recurring_cmdobj(mut adreno_dev: *mut adreno_device, mut cmdobj: *mut kgsl_drawobj_cmd) -> i32 {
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
    __kabi_asm_msm_kgsl_adreno_a6xx_hwsched_hfi_101();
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
    ret = a6xx_hfi_send_cmd_async(adreno_dev, ((cmd) as *mut core::ffi::c_void), cmd_sizebytes);
    kfree(((cmd) as *const core::ffi::c_void));
    if (ret) != 0 {
        adreno_active_count_put(adreno_dev);
        active = ((0 as i32)) != 0;
        return ret;
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        adreno_hwsched_retire_cmdobj(hwsched, (*(hwsched)).recurring_cmdobj);
        (*(hwsched)).recurring_cmdobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
        timer_delete_sync((((&raw mut (*(hwsched)).lsr_timer)) as *mut timer_list));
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

// source line 1949
unsafe extern "C" fn trigger_context_unregister_fault(mut adreno_dev: *mut adreno_device, mut context: *mut kgsl_context) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    gmu_core_fault_snapshot(device, (((11 as i32)) as u32));
    adreno_drawctxt_set_guilty(device, context);
    adreno_scheduler_fault(adreno_dev, (((32 as u64)) as u32));
}

// source line 1965
unsafe extern "C" fn send_context_unregister_hfi(mut adreno_dev: *mut adreno_device, mut context: *mut kgsl_context, mut ts: u32) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_gmu_device);
    let mut hfi: *mut a6xx_hwsched_hfi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_hwsched_hfi);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut pending_ack: pending_cmd = core::mem::zeroed::<pending_cmd>();
    let mut cmd: hfi_unregister_ctxt_cmd = core::mem::zeroed::<hfi_unregister_ctxt_cmd>();
    let mut seqnum: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    '__lbl_done: {
        gmu = to_a6xx_gmu(adreno_dev);
        hfi = to_a6xx_hwsched_hfi(adreno_dev);
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        if (((!((*(context)).gmu_registered))) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            return (0 as i32);
        }
        ret = _CMD_MSG_HDR((((&raw mut (cmd).hdr)) as *mut u32), (129 as i32), (12u64));
        if (ret) != 0 {
            return ret;
        }
        { { { let __v: u32 = (*(context)).id; core::ptr::write_unaligned(((&raw mut (cmd).ctxt_id)) as *mut u32, __v); __v }; { let __v: u32 = ts; core::ptr::write_unaligned(((&raw mut (cmd).ts)) as *mut u32, __v); __v } }; { let __v: i32 = a6xx_hwsched_active_count_get(adreno_dev); ret = __v; __v } };
        if (ret) != 0 {
            trigger_context_unregister_fault(adreno_dev, context);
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
        ret = a6xx_hfi_cmdq_write(adreno_dev, (((((&raw mut (cmd))) as *mut hfi_unregister_ctxt_cmd)) as *mut u32), (((12u64)) as u32));
        if (ret) != 0 {
            trigger_context_unregister_fault(adreno_dev, context);
            break '__lbl_done;
        }
        ret = adreno_hwsched_ctxt_unregister_wait_completion(adreno_dev, (((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device), (((&raw mut (pending_ack))) as *mut pending_cmd), Some(a6xx_hwsched_process_msgq), (((&raw mut (cmd))) as *mut hfi_unregister_ctxt_cmd));
        if (ret) != 0 {
            trigger_context_unregister_fault(adreno_dev, context);
            break '__lbl_done;
        }
        ret = check_ack_failure(adreno_dev, (((&raw mut (pending_ack))) as *mut pending_cmd));
    } // label: done
    adreno_active_count_put(adreno_dev);
    del_waiter(hfi, (((&raw mut (pending_ack))) as *mut pending_cmd));
    return ret;
    0 as i32
}

// source line 2026
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hwsched_context_detach(mut drawctxt: *mut adreno_context) {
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

// source line 2055
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hwsched_preempt_count_get(mut adreno_dev: *mut adreno_device) -> u32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut cmd: hfi_get_value_cmd = core::mem::zeroed::<hfi_get_value_cmd>();
    let mut gmu: *mut a6xx_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_gmu_device);
    let mut hfi: *mut a6xx_hwsched_hfi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_hwsched_hfi);
    let mut pending_ack: pending_cmd = core::mem::zeroed::<pending_cmd>();
    let mut rc: i32 = 0 as i32;
    let mut seqnum: u32 = 0 as u32;
    '__lbl_done: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        gmu = to_a6xx_gmu(adreno_dev);
        hfi = to_a6xx_hwsched_hfi(adreno_dev);
        if (((*(device)).state) != ((((2 as i32)) as u32))) {
            return (0 as u32);
        }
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
        core::ptr::write_unaligned(((&raw mut (cmd).r#type)) as *mut u32, (((120 as i32)) as u32));
        core::ptr::write_unaligned(((&raw mut (cmd).subtype)) as *mut u32, (0 as u32));
        add_waiter(hfi, core::ptr::read_unaligned(((&raw mut (cmd).hdr)) as *const u32), (((&raw mut (pending_ack))) as *mut pending_cmd));
        rc = a6xx_hfi_cmdq_write(adreno_dev, (((((&raw mut (cmd))) as *mut hfi_get_value_cmd)) as *mut u32), (((12u64)) as u32));
        if (rc) != 0 {
            break '__lbl_done;
        }
        rc = adreno_hwsched_wait_ack_completion(adreno_dev, (((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device), (((&raw mut (pending_ack))) as *mut pending_cmd), Some(a6xx_hwsched_process_msgq));
        if (rc) != 0 {
            break '__lbl_done;
        }
        rc = check_ack_failure(adreno_dev, (((&raw mut (pending_ack))) as *mut pending_cmd));
    } // label: done
    del_waiter(hfi, (((&raw mut (pending_ack))) as *mut pending_cmd));
    return (if (rc) != 0 { (0 as u32) } else { (*((((&raw mut (pending_ack).results)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) });
    0 as u32
}

// source line 2096
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hwsched_get_rb_hostptr(mut adreno_dev: *mut adreno_device, mut gpuaddr: u64, mut size: u32) -> *mut core::ffi::c_void {
    let mut hw_hfi: *mut a6xx_hwsched_hfi = to_a6xx_hwsched_hfi(adreno_dev);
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

