// ===========================================================================
// LAYER 1: Module Core Logic — msm_cvp_core
// Source: qcom/opensource/eva-kernel/msm/eva/msm_cvp_core.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_eva_t4_INIT_DMAMAP_CACHE"]
    fn INIT_DMAMAP_CACHE(cache: *mut cvp_dmamap_cache);
    #[link_name = "__kabi_wrap_msm_eva_t4_INIT_MSM_CVP_LIST"]
    fn INIT_MSM_CVP_LIST(mlist: *mut msm_cvp_list);
    #[link_name = "__kabi_wrap_msm_eva_t4_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut nr_insts: atomic_t = unsafe { core::mem::zeroed() };
}
use __globals::nr_insts;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cvp_poll: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cvp_poll ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cvp_private: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cvp_private ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cvp_open: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cvp_open ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cvp_close: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cvp_close ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_cvp_suspend: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_cvp_suspend ; .previous");

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_kmem_cache_zalloc(mut k: *mut cvp_kmem_cache, mut flags: u32) -> *mut core::ffi::c_void {
    atomic_inc((((&raw mut (*(k)).nr_objs)) as *mut atomic_t));
    return { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof((*(k)).cache, ((flags) | ((((256 as u64)) as u32))));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof((*(k)).cache, ((flags) | ((((256 as u64)) as u32))));
}
_res } };
}

// source line 37
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_kmem_cache_free(mut k: *mut cvp_kmem_cache, mut obj: *mut core::ffi::c_void) {
    atomic_dec((((&raw mut (*(k)).nr_objs)) as *mut atomic_t));
    kmem_cache_free((*(k)).cache, obj);
}

// source line 43
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_poll(mut instance: *mut core::ffi::c_void, mut filp: *mut file, mut wait: *mut poll_table_struct) -> i32 {
    return (0 as i32);
}

// source line 50
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_private(mut cvp_inst: *mut core::ffi::c_void, mut cmd: u32, mut arg: *mut eva_kmd_arg) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_cvp_inst = ((cvp_inst) as *mut msm_cvp_inst);
    if (((!(!(inst).is_null()))) || ((!(!(arg).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid args\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_private\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    rc = msm_cvp_handle_syscall(inst, arg);
    return rc;
}

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_check_for_inst_overload(mut core: *mut msm_cvp_core, mut instance_count: *mut u32) -> bool {
    let mut secure_instance_count: u32 = (0 as u32);
    let mut cam_count: u32 = (0 as u32);
    let mut cv_count: u32 = (0 as u32);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut overload: bool = ((0 as i32)) != 0;
    mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
    {
        inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_cvp_inst = { {
}
(((((((((*(inst)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; inst = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(inst)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { let __lp = (instance_count) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if ((((*(inst)).flags) & ((((1 as i32)) as u32)))) != 0 {
                { let __old = secure_instance_count; let __nv = (__old).wrapping_add(1); secure_instance_count = __nv; __old };
            }
            if ((((*(inst)).prop).r#type) == ((((2 as i32)) as u32))) {
                { let __old = cam_count; let __nv = (__old).wrapping_add(1); cam_count = __nv; __old };
            } else {
                { let __old = cv_count; let __nv = (__old).wrapping_add(1); cv_count = __nv; __old };
            }
        }
    }
    mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
    if (((((*(instance_count))) > (((*(core)).resources).max_inst_count))) || (((secure_instance_count) >= (((*(core)).resources).max_secure_inst_count)))) {
        overload = ((1 as i32)) != 0;
    }
    if ((cam_count) > ((((8 as i32)) as u32))) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Reached 8 DMM session limit\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                    }
                }
            }
        }
        overload = ((1 as i32)) != 0;
    } else {
        if ((cv_count) > ((((12 as i32)) as u32))) {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Reached 8 generic CV session limit\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                        }
                    }
                }
            }
            overload = ((1 as i32)) != 0;
        }
    }
    return overload;
}

// source line 104
unsafe extern "C" fn __init_session_queue(mut inst: *mut msm_cvp_inst) -> i32 {
    {
        spinlock_check((((&raw mut ((*(inst)).session_queue).lock)) as *mut spinlock));
        (*((((&raw mut ((*(inst)).session_queue).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    INIT_LIST_HEAD((((&raw mut ((*(inst)).session_queue).msgs)) as *mut list_head));
    ((*(inst)).session_queue).msg_count = (0 as u32);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut ((*(inst)).session_queue).wq)) as *mut wait_queue_head), ((b"&inst->session_queue.wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    ((*(inst)).session_queue).state = (((1 as i32)) as u32);
    return (0 as i32);
}

// source line 114
unsafe extern "C" fn __init_fence_queue(mut inst: *mut msm_cvp_inst) {
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut ((*(inst)).fence_cmd_queue).lock)) as *mut mutex), ((b"&inst->fence_cmd_queue.lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    INIT_LIST_HEAD((((&raw mut ((*(inst)).fence_cmd_queue).wait_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut ((*(inst)).fence_cmd_queue).sched_list)) as *mut list_head));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut ((*(inst)).fence_cmd_queue).wq)) as *mut wait_queue_head), ((b"&inst->fence_cmd_queue.wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    ((*(inst)).fence_cmd_queue).state = (((1 as i32)) as u32);
    ((*(inst)).fence_cmd_queue).mode = (0 as u32);
    {
        spinlock_check((((&raw mut ((*(inst)).session_queue_fence).lock)) as *mut spinlock));
        (*((((&raw mut ((*(inst)).session_queue_fence).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    INIT_LIST_HEAD((((&raw mut ((*(inst)).session_queue_fence).msgs)) as *mut list_head));
    ((*(inst)).session_queue_fence).msg_count = (0 as u32);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut ((*(inst)).session_queue_fence).wq)) as *mut wait_queue_head), ((b"&inst->session_queue_fence.wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    ((*(inst)).session_queue_fence).state = (((1 as i32)) as u32);
}

// source line 130
unsafe extern "C" fn __deinit_fence_queue(mut inst: *mut msm_cvp_inst) {
    mutex_destroy((((&raw mut ((*(inst)).fence_cmd_queue).lock)) as *mut mutex));
    ((*(inst)).fence_cmd_queue).state = (((4 as i32)) as u32);
    ((*(inst)).fence_cmd_queue).mode = (((3 as i32)) as u32);
}

// source line 137
unsafe extern "C" fn __deinit_session_queue(mut inst: *mut msm_cvp_inst) {
    let mut msg: *mut cvp_session_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_msg);
    let mut tmpmsg: *mut cvp_session_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_msg);
    spin_lock((((&raw mut ((*(inst)).session_queue).lock)) as *mut spinlock));
    {
        { { let __v: *mut cvp_session_msg = { {
}
((((((((*((((&raw mut ((*(inst)).session_queue).msgs)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_session_msg) }; msg = __v; __v }; { let __v: *mut cvp_session_msg = { {
}
(((((((((*(msg)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_session_msg) }; tmpmsg = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cvp_session_msg = tmpmsg; msg = __v; __v }; { let __v: *mut cvp_session_msg = { {
}
(((((((((*(tmpmsg)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_session_msg) }; tmpmsg = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(msg)).node)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(inst)).session_queue).msgs)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del_init((((&raw mut (*(msg)).node)) as *mut list_head));
            cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).msg_cache)) as *mut cvp_kmem_cache), ((msg) as *mut core::ffi::c_void));
        }
    }
    ((*(inst)).session_queue).msg_count = (0 as u32);
    ((*(inst)).session_queue).state = (((4 as i32)) as u32);
    spin_unlock((((&raw mut ((*(inst)).session_queue).lock)) as *mut spinlock));
    __wake_up((((&raw mut ((*(inst)).session_queue).wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_open(mut session_type: i32, mut task: *mut task_struct) -> *mut msm_cvp_inst {
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut instance_count: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err_invalid_core: {
        '__lbl_fail_init: {
            inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
            core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
            rc = (0 as i32);
            i = (0 as i32);
            core = (*(cvp_driver)).cvp_core;
            if (!(!(core).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s CVP core not initialized\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_open\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                break '__lbl_err_invalid_core;
            }
            if (((!(msm_cvp_auto_pil))) && (((session_type) == ((3 as i32))))) {
                {
                    if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: Auto PIL disabled, bypass CVP init at boot\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32))) };
                            }
                        }
                    }
                }
                break '__lbl_err_invalid_core;
            }
            ((*(core)).resources).max_inst_count = (((16 as i32)) as u32);
            if msm_cvp_check_for_inst_overload(core, (((&raw mut (instance_count))) as *mut u32)) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Instance num reached Max, rejecting session\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
                {
                    inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_cvp_inst = { {
}
(((((((((*(inst)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; inst = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(inst)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                        cvp_print_inst((((1 as i32)) as u32), inst);
                    }
                }
                mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
            }
            inst = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((18888u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((18888u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_cvp_inst);
            if (!(!(inst).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to allocate memory\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_err_invalid_core;
            }
            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s:  %s opening cvp instance: %pK type %d cnt %d\n\0".as_ptr()) as *const u8), (*(task)).pid, (*(task)).tgid, ((b"sess\0".as_ptr()) as *mut u8), (((&raw mut (*(task)).comm)) as *mut u8), inst, session_type, instance_count) };
            {
                __mutex_init((((&raw mut (*(inst)).sync_lock)) as *mut mutex), ((b"&inst->sync_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            {
                __mutex_init((((&raw mut (*(inst)).lock)) as *mut mutex), ((b"&inst->lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
            }
            {
                spinlock_check((((&raw mut ((*(inst)).event_handler).lock)) as *mut spinlock));
                (*((((&raw mut ((*(inst)).event_handler).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
            }
            INIT_MSM_CVP_LIST((((&raw mut (*(inst)).persistbufs)) as *mut msm_cvp_list));
            INIT_DMAMAP_CACHE((((&raw mut (*(inst)).dma_cache)) as *mut cvp_dmamap_cache));
            INIT_MSM_CVP_LIST((((&raw mut (*(inst)).cvpdspbufs)) as *mut msm_cvp_list));
            INIT_MSM_CVP_LIST((((&raw mut (*(inst)).cvpwnccbufs)) as *mut msm_cvp_list));
            INIT_MSM_CVP_LIST((((&raw mut (*(inst)).frames)) as *mut msm_cvp_list));
            (*(inst)).cvpwnccbufs_num = (0 as u32);
            (*(inst)).cvpwnccbufs_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_wncc_buffer);
            {
                __init_waitqueue_head((((&raw mut ((*(inst)).event_handler).wq)) as *mut wait_queue_head), ((b"&inst->event_handler.wq\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
            }
            kref_init((((&raw mut (*(inst)).kref)) as *mut kref));
            (*(inst)).session_type = ((session_type) as u32);
            (*(inst)).state = (((1 as i32)) as u32);
            (*(inst)).core = core;
            ((*(inst)).clk_data).min_freq = (0 as u64);
            ((*(inst)).clk_data).curr_freq = (0 as u64);
            ((*(inst)).clk_data).ddr_bw = (0 as u32);
            ((*(inst)).clk_data).sys_cache_bw = (0 as u32);
            ((*(inst)).clk_data).bitrate = (0 as u64);
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) <= ((19 as i32)))) { break '__kf_loop_2; }
                    init_completion((((((((&raw mut (*(inst)).completions)) as *mut completion)).wrapping_offset((i) as isize))) as *mut completion));
                }
            }
            msm_cvp_session_init(inst);
            __init_fence_queue(inst);
            mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
            mutex_lock((((&raw mut (*(core)).clk_lock)) as *mut mutex));
            list_add_tail((((&raw mut (*(inst)).list)) as *mut list_head), (((&raw mut (*(core)).instances)) as *mut list_head));
            atomic_inc((((&raw mut (nr_insts))) as *mut atomic_t));
            mutex_unlock((((&raw mut (*(core)).clk_lock)) as *mut mutex));
            mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
            rc = __init_session_queue(inst);
            if (rc) != 0 {
                break '__lbl_fail_init;
            }
            rc = msm_cvp_comm_try_state(inst, (3 as i32));
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to move cvp instance to init state\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                break '__lbl_fail_init;
            }
            (*(inst)).debugfs_root = msm_cvp_debugfs_init_inst(inst, (*(core)).debugfs_root);
            sized_strscpy((((&raw mut (*(inst)).proc_name)) as *mut u8), (((((&raw mut (*(task)).comm)) as *mut u8)) as *const u8), (((16 as i32)) as u64));
            return inst;
        } // label: fail_init
        __deinit_session_queue(inst);
        __deinit_fence_queue(inst);
        mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
        list_del((((&raw mut (*(inst)).list)) as *mut list_head));
        mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
        mutex_destroy((((&raw mut (*(inst)).sync_lock)) as *mut mutex));
        mutex_destroy((((&raw mut (*(inst)).lock)) as *mut mutex));
        DEINIT_MSM_CVP_LIST((((&raw mut (*(inst)).persistbufs)) as *mut msm_cvp_list));
        DEINIT_DMAMAP_CACHE((((&raw mut (*(inst)).dma_cache)) as *mut cvp_dmamap_cache));
        DEINIT_MSM_CVP_LIST((((&raw mut (*(inst)).cvpdspbufs)) as *mut msm_cvp_list));
        DEINIT_MSM_CVP_LIST((((&raw mut (*(inst)).cvpwnccbufs)) as *mut msm_cvp_list));
        DEINIT_MSM_CVP_LIST((((&raw mut (*(inst)).frames)) as *mut msm_cvp_list));
        kfree(((inst) as *const core::ffi::c_void));
        inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    } // label: err_invalid_core
    return inst;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst)
}

// source line 272
unsafe extern "C" fn msm_cvp_clean_sess_queue(mut inst: *mut msm_cvp_inst, mut sq: *mut cvp_session_queue) {
    let mut mptr: *mut cvp_session_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_msg);
    let mut dummy: *mut cvp_session_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_msg);
    let mut ktid: u64 = 0 as u64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ktid = (0 as u64);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: check_again
            1 => {
                spin_lock((((&raw mut (*(sq)).lock)) as *mut spinlock));
                if ((((*(sq)).msg_count) != 0) && ((((*(sq)).state) != ((((1 as i32)) as u32))))) {
                    {
                        { { let __v: *mut cvp_session_msg = { {
}
((((((((*((((&raw mut (*(sq)).msgs)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_session_msg) }; mptr = __v; __v }; { let __v: *mut cvp_session_msg = { {
}
(((((((((*(mptr)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_session_msg) }; dummy = __v; __v } };
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cvp_session_msg = dummy; mptr = __v; __v }; { let __v: *mut cvp_session_msg = { {
}
(((((((((*(dummy)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_session_msg) }; dummy = __v; __v } }; }
                            if !((!((list_is_head((((((&raw mut (*(mptr)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(sq)).msgs)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                            ktid = core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*(mptr)).pkt).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64);
                            if (ktid) != 0 {
                                list_del_init((((&raw mut (*(mptr)).node)) as *mut list_head));
                                { let __lp = ((&raw mut (*(sq)).msg_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                                break '__kf_loop_1;
                            }
                        }
                    }
                }
                spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
                if (ktid) != 0 {
                    msm_cvp_unmap_frame(inst, ktid);
                    cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).msg_cache)) as *mut cvp_kmem_cache), ((mptr) as *mut core::ffi::c_void));
                    mptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_msg);
                    ktid = (0 as u64);
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 301
unsafe extern "C" fn msm_cvp_cleanup_instance(mut inst: *mut msm_cvp_inst) -> i32 {
    let mut empty: bool = false;
    let mut rc: i32 = 0 as i32;
    let mut max_retries: i32 = 0 as i32;
    let mut frame: *mut msm_cvp_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_frame);
    let mut sq: *mut cvp_session_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_queue);
    let mut sqf: *mut cvp_session_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_queue);
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut tmp: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                if (!(!(inst).is_null())) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_cleanup_instance\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                sqf = (((&raw mut (*(inst)).session_queue_fence)) as *mut cvp_session_queue);
                sq = (((&raw mut (*(inst)).session_queue)) as *mut cvp_session_queue);
                max_retries = ((((*((*(inst)).core)).resources).msm_cvp_hw_rsp_timeout) >> (((5 as i32)) as u32));
                msm_cvp_session_queue_stop(inst);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: wait_dsp
            1 => {
                mutex_lock((((&raw mut ((*(inst)).cvpdspbufs).lock)) as *mut mutex));
                empty = (list_empty((((((&raw mut ((*(inst)).cvpdspbufs).list)) as *mut list_head)) as *const list_head))) != 0;
                if (((!(empty))) && (((max_retries) > ((0 as i32))))) {
                    mutex_unlock((((&raw mut ((*(inst)).cvpdspbufs).lock)) as *mut mutex));
                    usleep_range((((2000 as i32)) as u64), (((3000 as i32)) as u64));
                    { let __old = max_retries; let __nv = (__old).wrapping_sub(1); max_retries = __nv; __old };
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                mutex_unlock((((&raw mut ((*(inst)).cvpdspbufs).lock)) as *mut mutex));
                if (!(empty)) {
                    {
                        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed sess %pK DSP frame pending\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), inst) };
                                }
                            }
                        }
                    }
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                max_retries = ((((*((*(inst)).core)).resources).msm_cvp_hw_rsp_timeout) >> (((1 as i32)) as u32));
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: wait_frame
            2 => {
                mutex_lock((((&raw mut ((*(inst)).frames).lock)) as *mut mutex));
                empty = (list_empty((((((&raw mut ((*(inst)).frames).list)) as *mut list_head)) as *const list_head))) != 0;
                if (((!(empty))) && (((max_retries) > ((0 as i32))))) {
                    mutex_unlock((((&raw mut ((*(inst)).frames).lock)) as *mut mutex));
                    usleep_range((((1000 as i32)) as u64), (((2000 as i32)) as u64));
                    msm_cvp_clean_sess_queue(inst, sqf);
                    msm_cvp_clean_sess_queue(inst, sq);
                    { let __old = max_retries; let __nv = (__old).wrapping_sub(1); max_retries = __nv; __old };
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                mutex_unlock((((&raw mut ((*(inst)).frames).lock)) as *mut mutex));
                if (!(empty)) {
                    {
                        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to process frames before session %pK close\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), inst) };
                                }
                            }
                        }
                    }
                    mutex_lock((((&raw mut ((*(inst)).frames).lock)) as *mut mutex));
                    {
                        frame = { {
}
((((((((*((((&raw mut ((*(inst)).frames).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_frame) };
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_cvp_frame = { {
}
(((((((((*(frame)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_frame) }; frame = __v; __v }; }
                            if !((!((list_is_head((((((&raw mut (*(frame)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(inst)).frames).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Unprocessed frame %08x ktid %llu\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), (*(frame)).pkt_type, (*(frame)).ktid) };
                                    }
                                }
                            }
                        }
                    }
                    mutex_unlock((((&raw mut ((*(inst)).frames).lock)) as *mut mutex));
                    (((*((*((*(inst)).core)).synx_ftbl)).cvp_dump_fence_queue).unwrap_unchecked())(inst);
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: stop_session
            3 => {
                tmp = cvp_get_inst_validate((*(inst)).core, ((inst) as *mut core::ffi::c_void));
                if (!(!(tmp).is_null())) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s has a invalid session %llx\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_cleanup_instance\0".as_ptr()) as *const u8), inst) };
                                }
                            }
                        }
                    }
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if ((((*(inst)).session_queue).state) != ((((3 as i32)) as u32))) {
                    rc = msm_cvp_session_flush_stop(inst);
                    if (rc) != 0 {
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                }
                cvp_put_inst(tmp);
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: exit
            4 => {
                if (cvp_release_arp_buffers(inst)) != 0 {
                    if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cvp_cleanup_instance\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x016msm_cvp: %4s: Failed to release persist buffers\n\0".as_ptr()) as *const u8), get_debug_level_str((2 as i32))) };
}
 };
                        }
                    }
                }
                if ((((((*(inst)).prop).r#type) == ((((4 as i32)) as u32)))) || (((((*(inst)).prop).r#type) == ((((2 as i32)) as u32))))) {
                    spin_lock((((&raw mut (((*((*(inst)).core)).resources).pm_qos).lock)) as *mut spinlock));
                    if (((((*((*(inst)).core)).resources).pm_qos).off_vote_cnt) > ((0 as u32))) {
                        { let __lp = ((&raw mut (((*((*(inst)).core)).resources).pm_qos).off_vote_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    } else {
                        if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s Unexpected pm_qos off vote %d\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32)), ((b"msm_cvp_cleanup_instance\0".as_ptr()) as *const u8), (((*((*(inst)).core)).resources).pm_qos).off_vote_cnt) };
                                }
                            }
                        }
                    }
                    spin_unlock((((&raw mut (((*((*(inst)).core)).resources).pm_qos).lock)) as *mut spinlock));
                    ops_tbl = (*((*(inst)).core)).dev_ops;
                    (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).pm_qos_update).is_some())) { (((*(ops_tbl)).pm_qos_update).unwrap_unchecked())((*(ops_tbl)).hfi_device_data) } else { (0 as i32) });
                }
                return (0 as i32);
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: err_timeout
            5 => {
                cvp_put_inst(tmp);
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 406
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_destroy(mut inst: *mut msm_cvp_inst) -> i32 {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    if (((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_destroy\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    core = (*(inst)).core;
    if (((*(inst)).session_type) == ((((4 as i32)) as u32))) {
        cvp_dsp_del_sess((*(inst)).dsp_handle, inst);
        (*(inst)).task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    }
    mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
    mutex_lock((((&raw mut (*(core)).clk_lock)) as *mut mutex));
    list_del((((&raw mut (*(inst)).list)) as *mut list_head));
    atomic_dec((((&raw mut (nr_insts))) as *mut atomic_t));
    mutex_unlock((((&raw mut (*(core)).clk_lock)) as *mut mutex));
    mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
    DEINIT_MSM_CVP_LIST((((&raw mut (*(inst)).persistbufs)) as *mut msm_cvp_list));
    DEINIT_DMAMAP_CACHE((((&raw mut (*(inst)).dma_cache)) as *mut cvp_dmamap_cache));
    DEINIT_MSM_CVP_LIST((((&raw mut (*(inst)).cvpdspbufs)) as *mut msm_cvp_list));
    DEINIT_MSM_CVP_LIST((((&raw mut (*(inst)).cvpwnccbufs)) as *mut msm_cvp_list));
    DEINIT_MSM_CVP_LIST((((&raw mut (*(inst)).frames)) as *mut msm_cvp_list));
    kfree((((*(inst)).cvpwnccbufs_table) as *const core::ffi::c_void));
    (*(inst)).cvpwnccbufs_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_wncc_buffer);
    mutex_destroy((((&raw mut (*(inst)).sync_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(inst)).lock)) as *mut mutex));
    msm_cvp_debugfs_deinit_inst(inst);
    __deinit_session_queue(inst);
    __deinit_fence_queue(inst);
    (((*((*(core)).synx_ftbl)).cvp_sess_deinit_synx).unwrap_unchecked())(inst);
    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: closed cvp instance: %pK session_id = %d type %d %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, (((&raw mut (*(inst)).proc_name)) as *mut u8), inst, (*(inst)).sess_id, (*(inst)).session_type, (*(core)).smem_leak_count) };
    (*(inst)).session = (((3735928559 as u32)) as *mut core::ffi::c_void);
    if ((atomic_read((((((&raw mut (*(inst)).smem_count)) as *mut atomic_t)) as *const atomic_t))) > ((0 as i32))) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Session closed with %d unmapped smems\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), atomic_read((((((&raw mut (*(inst)).smem_count)) as *mut atomic_t)) as *const atomic_t))) };
                    }
                }
            }
        }
        { let __lp = ((&raw mut (*(core)).smem_leak_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((atomic_read((((((&raw mut (*(inst)).smem_count)) as *mut atomic_t)) as *const atomic_t))) as u32)); *__lp = __nv; __nv };
    }
    kfree(((inst) as *const core::ffi::c_void));
    inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    {
        if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: sys-stat: nr_insts %d msgs %d, frames %d, bufs %d, smems %d\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), atomic_read((((((&raw mut (nr_insts))) as *mut atomic_t)) as *const atomic_t)), atomic_read((((((&raw mut ((*(cvp_driver)).msg_cache).nr_objs)) as *mut atomic_t)) as *const atomic_t)), atomic_read((((((&raw mut ((*(cvp_driver)).frame_cache).nr_objs)) as *mut atomic_t)) as *const atomic_t)), atomic_read((((((&raw mut ((*(cvp_driver)).buf_cache).nr_objs)) as *mut atomic_t)) as *const atomic_t)), atomic_read((((((&raw mut ((*(cvp_driver)).smem_cache).nr_objs)) as *mut atomic_t)) as *const atomic_t))) };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 471
unsafe extern "C" fn close_helper(mut kref: *mut kref) {
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    if (!(!(kref).is_null())) {
        return;
    }
    inst = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((18336 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) };
    msm_cvp_destroy(inst);
}

// source line 482
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_close(mut instance: *mut core::ffi::c_void) -> i32 {
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        inst = ((instance) as *mut msm_cvp_inst);
        rc = (0 as i32);
        if (((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null())))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cvp_close\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"msm_cvp_close\0".as_ptr()) as *const u8)) };
}
 };
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: to close instance: %pK session_id = %#x type %d state %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, (((&raw mut (*(inst)).proc_name)) as *mut u8), inst, (*(inst)).sess_id, (*(inst)).session_type, (*(inst)).state) };
        if (((*(inst)).session) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            if (((((*(inst)).state) >= ((((3 as i32)) as u32)))) && ((((*(inst)).state) < ((((5 as i32)) as u32))))) {
                (*(inst)).state = (((8 as i32)) as u32);
                break '__lbl_exit;
            }
            if (((*(inst)).state) == ((((8 as i32)) as u32))) {
                return ((22 as i32)).wrapping_neg();
            }
        }
        if (((*(inst)).session_type) != ((((3 as i32)) as u32))) {
            rc = msm_cvp_cleanup_instance(inst);
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: cleanup instance failed for session %llx (%#x) rc %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_close\0".as_ptr()) as *const u8), inst, (*(inst)).sess_id, rc) };
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            msm_cvp_session_deinit(inst);
        }
        rc = msm_cvp_comm_try_state(inst, (8 as i32));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to move inst %pK to uninit state\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), inst) };
                        }
                    }
                }
            }
            rc = msm_cvp_deinit_core(inst);
        }
    } // label: exit
    msm_cvp_comm_session_clean(inst);
    kref_put((((&raw mut (*(inst)).kref)) as *mut kref), Some(close_helper));
    return (0 as i32);
    0 as i32
}

// source line 533
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_suspend() -> i32 {
    return msm_cvp_comm_suspend();
}

