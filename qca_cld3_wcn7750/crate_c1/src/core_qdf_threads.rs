// ===========================================================================
// LAYER 1: Module Core Logic — qdf_threads
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/qdf_threads.c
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
    pub static mut qdf_thread_id: u16 = 0 as u16;
}
use __globals::qdf_thread_id;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_sleep: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_sleep ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_sleep_uninterruptible: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_sleep_uninterruptible ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_sleep_us: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_sleep_us ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_busy_wait: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_busy_wait ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_set_wake_up_idle: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_set_wake_up_idle ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_set_user_nice: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_set_user_nice ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_create_thread: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_create_thread ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_thread_run: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_thread_run ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_thread_join: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_thread_join ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_thread_should_stop: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_thread_should_stop ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_wake_up_process: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_wake_up_process ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_print_thread_trace: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_print_thread_trace ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_get_current_task: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_get_current_task ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_get_current_pid: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_get_current_pid ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_get_current_comm: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_get_current_comm ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_thread_set_cpus_allowed_mask: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_thread_set_cpus_allowed_mask ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_cpumask_clear: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_cpumask_clear ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_cpumask_set_cpu: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_cpumask_set_cpu ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_cpumask_clear_cpu: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_cpumask_clear_cpu ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_cpumask_test_cpu: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_cpumask_test_cpu ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_cpumask_first: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_cpumask_first ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_cpumask_weight: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_cpumask_weight ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_cpumask_setall: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_cpumask_setall ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_cpumask_empty: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_cpumask_empty ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_cpumask_copy: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_cpumask_copy ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_cpumask_or: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_cpumask_or ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_thread_cpumap_print_to_pagebuf: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_thread_cpumap_print_to_pagebuf ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_cpumask_and: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_cpumask_and ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_cpumask_andnot: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_cpumask_andnot ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_cpumask_equal: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_cpumask_equal ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_cpumask_complement: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_cpumask_complement ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_walt_get_cpus_taken: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_walt_get_cpus_taken ; .previous");

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_sleep(mut ms_interval: u32) {
    if (((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0 {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s cannot be called from interrupt context!!!\0".as_ptr()) as *const u8), ((b"qdf_sleep\0".as_ptr()) as *const u8));
        return;
    }
    msleep_interruptible(ms_interval);
}

// source line 81
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_sleep_uninterruptible(mut ms_interval: u32) {
    if (((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0 {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s cannot be called from interrupt context!!!\0".as_ptr()) as *const u8), ((b"qdf_sleep_uninterruptible\0".as_ptr()) as *const u8));
        return;
    }
    msleep(ms_interval);
}

// source line 104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_sleep_us(mut us_interval: u32) {
    let mut timeout: u64 = ((usecs_to_jiffies(us_interval)).wrapping_add((((1 as i32)) as u64)));
    if (((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0 {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s cannot be called from interrupt context!!!\0".as_ptr()) as *const u8), ((b"qdf_sleep_us\0".as_ptr()) as *const u8));
        return;
    }
    '__kf_loop_1: while (((timeout) != 0) && ((!((signal_pending(get_current())) != 0)))) {
        timeout = ((schedule_timeout_interruptible(((timeout) as i64))) as u64);
    }
}

// source line 130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_busy_wait(mut us_interval: u32) {
    udelay(((us_interval) as u64));
}

// source line 137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_set_wake_up_idle(mut idle: bool) {
    set_wake_up_idle(idle);
}

// source line 149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_set_user_nice(mut thread: *mut task_struct, mut nice: i64) {
    set_user_nice(thread, nice);
}

// source line 155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_create_thread(mut thread_handler: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, mut data: *mut core::ffi::c_void, mut thread_name: *mut u8) -> *mut task_struct {
    let mut task: *mut task_struct = kthread_create_on_node(thread_handler, data, ((1 as i32)).wrapping_neg(), thread_name);
    if __kforge_is_err(((task) as *const core::ffi::c_void)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    }
    return task;
}

// source line 171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_thread_run(mut callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, mut context: *mut core::ffi::c_void) -> *mut task_struct {
    let mut thread: *mut task_struct = kthread_create_on_node(callback, context, ((1 as i32)).wrapping_neg(), ((b"qdf %u\0".as_ptr()) as *mut u8), (({ let __old = qdf_thread_id; let __nv = (__old).wrapping_add(1); qdf_thread_id = __nv; __old }) as i32));
    if __kforge_is_err(((thread) as *const core::ffi::c_void)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    }
    get_task_struct(thread);
    wake_up_process(thread);
    return thread;
}

// source line 187
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_thread_join(mut thread: *mut task_struct) -> u32 {
    let mut status: u32 = 0 as u32;
    {
        if (!(!(thread).is_null())) {
        }
    }
    status = ((kthread_stop(thread)) as u32);
    return status;
}

// source line 200
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_thread_should_stop() -> bool {
    return kthread_should_stop();
}

// source line 206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_wake_up_process(mut thread: *mut task_struct) -> i32 {
    return wake_up_process(thread);
}

// source line 224
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_print_thread_trace(mut thread: *mut task_struct) {
    let mut spaces: i32 = (4 as i32);
    let mut task: *mut task_struct = thread;
    let mut entries: [u64; 32] = { let mut __init: [u64; 32] = core::mem::zeroed();
__init[0] = (0 as u64);
__init };
    let mut nr_entries: u32 = (0 as u32);
    let mut max_entries: u32 = (((32 as i32)) as u32);
    let mut skip: i32 = (0 as i32);
    nr_entries = stack_trace_save_tsk(task, (((&raw mut (entries))) as *mut u64), max_entries, ((skip) as u32));
    stack_trace_print((((((&raw mut (entries))) as *mut u64)) as *const u64), nr_entries, spaces);
}

// source line 275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_get_current_task() -> *mut task_struct {
    return get_current();
}

// source line 281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_get_current_pid() -> i32 {
    return (*(get_current())).pid;
}

// source line 287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_get_current_comm() -> *const u8 {
    return (((((&raw mut (*(get_current())).comm)) as *mut u8)) as *const u8);
}

// source line 294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_thread_set_cpus_allowed_mask(mut thread: *mut task_struct, mut new_mask: *mut cpumask) {
    set_cpus_allowed_ptr(thread, ((new_mask) as *const cpumask));
}

// source line 301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_cpumask_clear(mut dstp: *mut cpumask) {
    cpumask_clear(dstp);
}

// source line 308
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_cpumask_set_cpu(mut cpu: u32, mut dstp: *mut cpumask) {
    cpumask_set_cpu(cpu, dstp);
}

// source line 314
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_cpumask_clear_cpu(mut cpu: u32, mut dstp: *mut cpumask) {
    cpumask_clear_cpu(((cpu) as i32), dstp);
}

// source line 321
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_cpumask_test_cpu(mut cpu: u32, mut cpu_mask: *mut cpumask) -> i32 {
    return ((cpumask_test_cpu(((cpu) as i32), ((cpu_mask) as *const cpumask))) as i32);
}

// source line 328
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_cpumask_first(mut cpu_mask: *mut cpumask) -> u32 {
    return cpumask_first(((cpu_mask) as *const cpumask));
}

// source line 335
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_cpumask_weight(mut cpu_mask: *mut cpumask) -> u32 {
    return cpumask_weight(((cpu_mask) as *const cpumask));
}

// source line 342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_cpumask_setall(mut dstp: *mut cpumask) {
    cpumask_setall(dstp);
}

// source line 349
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_cpumask_empty(mut srcp: *const cpumask) -> bool {
    return cpumask_empty(srcp);
}

// source line 356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_cpumask_copy(mut dstp: *mut cpumask, mut srcp: *const cpumask) {
    cpumask_copy(dstp, srcp);
    return;
}

// source line 364
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_cpumask_or(mut dstp: *mut cpumask, mut src1p: *mut cpumask, mut src2p: *mut cpumask) {
    cpumask_or(dstp, ((src1p) as *const cpumask), ((src2p) as *const cpumask));
}

// source line 373
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_thread_cpumap_print_to_pagebuf(mut list: bool, mut new_mask_str: *mut u8, mut new_mask: *mut cpumask) {
    cpumap_print_to_pagebuf(list, new_mask_str, ((new_mask) as *const cpumask));
}

// source line 382
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_cpumask_and(mut dstp: *mut cpumask, mut src1p: *const cpumask, mut src2p: *const cpumask) -> bool {
    return cpumask_and(dstp, src1p, src2p);
}

// source line 391
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_cpumask_andnot(mut dstp: *mut cpumask, mut src1p: *const cpumask, mut src2p: *const cpumask) -> bool {
    return cpumask_andnot(dstp, src1p, src2p);
}

// source line 400
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_cpumask_equal(mut src1p: *const cpumask, mut src2p: *const cpumask) -> bool {
    return cpumask_equal(src1p, src2p);
}

// source line 409
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_cpumask_complement(mut dstp: *mut cpumask, mut srcp: *const cpumask) {
    cpumask_andnot(dstp, (((((&raw mut (__cpu_possible_mask))) as *mut cpumask)) as *const cpumask), srcp);
}

// source line 424
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_walt_get_cpus_taken() -> cpumask {
    return walt_get_cpus_taken();
}

// source line 432
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_sort(mut base: *mut core::ffi::c_void, mut num: u64, mut size: u64, mut cmp_func: Option<unsafe extern "C" fn(*const core::ffi::c_void, *const core::ffi::c_void) -> i32>, mut swap_func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>) {
    sort(base, num, size, cmp_func, swap_func);
}

