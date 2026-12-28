// ===========================================================================
// LAYER 1: Module Core Logic — ipa_interrupts
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_interrupts.c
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
    pub static mut ipa_interrupt_to_cb: [ipa3_interrupt_info; 32] = [unsafe { core::mem::zeroed() }; 32];
    pub static mut ipa_interrupt_wq: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    pub static mut ipa_ee: u32 = 0 as u32;
    pub static mut dwork_en_suspend_int: delayed_work = unsafe { { let mut __init: delayed_work = core::mem::zeroed();
__init.work.data.counter = (((4503599625273344 as u64)) as i64);
__init.work.entry.next = (((&raw mut ((dwork_en_suspend_int).work).entry)) as *mut list_head);
__init.work.entry.prev = (((&raw mut ((dwork_en_suspend_int).work).entry)) as *mut list_head);
__init.work.func = Some(ipa3_enable_tx_suspend_wa);
__init.timer.entry.next = (((((16045481047390946048 as u64)) as *mut core::ffi::c_void)) as *mut hlist_node);
__init.timer.function = Some(delayed_work_timer_fn);
__init.timer.flags = (((2097152 as i32)) as u32);
__init } };
    pub static mut suspend_wa_lock: spinlock = unsafe { core::mem::zeroed() };
    pub static mut ipa3_irq_mapping: [i32; 29] = unsafe { { let mut __init: [i32; 29] = core::mem::zeroed();
__init[0] = (0 as i32);
__init[1] = (2 as i32);
__init[2] = (3 as i32);
__init[3] = (4 as i32);
__init[4] = (5 as i32);
__init[5] = (6 as i32);
__init[6] = (7 as i32);
__init[7] = (8 as i32);
__init[8] = (9 as i32);
__init[9] = (10 as i32);
__init[10] = (11 as i32);
__init[11] = (12 as i32);
__init[12] = (13 as i32);
__init[13] = (14 as i32);
__init[14] = (15 as i32);
__init[15] = (16 as i32);
__init[16] = (17 as i32);
__init[17] = (18 as i32);
__init[18] = (19 as i32);
__init[19] = (20 as i32);
__init[20] = (21 as i32);
__init[21] = (22 as i32);
__init[22] = (23 as i32);
__init[23] = (24 as i32);
__init[24] = (25 as i32);
__init[25] = (26 as i32);
__init[26] = (27 as i32);
__init[27] = (28 as i32);
__init[28] = (29 as i32);
__init } };
    pub static mut ipa3_interrupt_defer_work: work_struct = unsafe { { let mut __init: work_struct = core::mem::zeroed();
__init.data.counter = (((4503599625273344 as u64)) as i64);
__init.entry.next = (((&raw mut (ipa3_interrupt_defer_work).entry)) as *mut list_head);
__init.entry.prev = (((&raw mut (ipa3_interrupt_defer_work).entry)) as *mut list_head);
__init.func = Some(ipa3_interrupt_defer);
__init } };
}
use __globals::ipa_interrupt_to_cb;
use __globals::ipa_interrupt_wq;
use __globals::ipa_ee;
use __globals::dwork_en_suspend_int;
use __globals::suspend_wa_lock;
use __globals::ipa3_irq_mapping;
use __globals::ipa3_interrupt_defer_work;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_add_interrupt_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_add_interrupt_handler ; .previous");

// source line 75
unsafe extern "C" fn ipa3_deferred_interrupt_work(mut work: *mut work_struct) {
    let mut work_data: *mut ipa3_interrupt_work_wrap = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_interrupt_work_wrap) };
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d call handler from workq for interrupt %d...\n\0".as_ptr()) as *const u8), ((b"ipa3_deferred_interrupt_work\0".as_ptr()) as *const u8), (82 as i32), (*(work_data)).interrupt);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d call handler from workq for interrupt %d...\n\0".as_ptr()) as *const u8), ((b"ipa3_deferred_interrupt_work\0".as_ptr()) as *const u8), (82 as i32), (*(work_data)).interrupt);
                }
            }
        }
    }
    (((*(work_data)).handler).unwrap_unchecked())((*(work_data)).interrupt, (*(work_data)).private_data, (*(work_data)).interrupt_data);
    kfree((((*(work_data)).interrupt_data) as *const core::ffi::c_void));
    kfree(((work_data) as *const core::ffi::c_void));
}

// source line 89
unsafe extern "C" fn ipa3_is_valid_ep(mut ep_suspend_data: u32, mut ep_reg_idx: u8) -> bool {
    let mut bmsk: u32 = (((1 as i32)) as u32);
    let mut i: u32 = (0 as u32);
    let mut reg_add: u32 = ((((((ep_reg_idx) as i32)) << (((5 as i32)) as u32))) as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ipa3_ctx)).ipa_num_pipes))) { break '__kf_loop_1; }
            if (((((ep_suspend_data) & (bmsk))) != 0) && ((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((((i).wrapping_add(reg_add))) as isize))).valid) != 0)) {
                return ((1 as i32)) != 0;
            }
            bmsk = ((bmsk) << (((1 as i32)) as u32));
        }
    }
    return ((0 as i32)) != 0;
}

// source line 104
unsafe extern "C" fn ipa3_handle_interrupt(mut irq_num: i32, mut isr_context: bool) -> i32 {
    let mut interrupt_info: ipa3_interrupt_info = core::mem::zeroed::<ipa3_interrupt_info>();
    let mut work_data: *mut ipa3_interrupt_work_wrap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_interrupt_work_wrap);
    let mut suspend_data: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut interrupt_data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut suspend_interrupt_data: *mut ipa_tx_suspend_irq_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_tx_suspend_irq_data);
    let mut res: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut valid: bool = false;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_fail_alloc_work: {
        interrupt_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        suspend_interrupt_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_tx_suspend_irq_data);
        interrupt_info = (*((((&raw mut (ipa_interrupt_to_cb))) as *mut ipa3_interrupt_info)).wrapping_offset((irq_num) as isize));
        if ((((match ((interrupt_info).handler) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d A callback function wasn't set for interrupt num %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_interrupt\0".as_ptr()) as *const u8), (117 as i32), irq_num) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d A callback function wasn't set for interrupt num %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_interrupt\0".as_ptr()) as *const u8), (117 as i32), irq_num);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d A callback function wasn't set for interrupt num %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_interrupt\0".as_ptr()) as *const u8), (117 as i32), irq_num);
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        match (((interrupt_info).interrupt) as i128) {
            13 => '__kf_sw_1: {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d processing TX_SUSPEND interrupt\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_interrupt\0".as_ptr()) as *const u8), (123 as i32));
                        }
                    }
                }
                ipa3_tx_suspend_interrupt_wa();
                valid = ((0 as i32)) != 0;
                if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((2 as i32)))) { break '__kf_loop_2; }
                            (*((((&raw mut (suspend_data))) as *mut u32)).wrapping_offset((i) as isize)) = ipahal_read_reg_nk((((135 as i32)) as u32), ipa_ee, ((i) as u32));
                            if ipa3_is_valid_ep((*((((&raw mut (suspend_data))) as *mut u32)).wrapping_offset((i) as isize)), ((i) as u8)) {
                                valid = ((1 as i32)) != 0;
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d get interrupt %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_interrupt\0".as_ptr()) as *const u8), (134 as i32), (*((((&raw mut (suspend_data))) as *mut u32)).wrapping_offset((i) as isize)));
                                    }
                                }
                            }
                            ipahal_write_reg_nk((((136 as i32)) as u32), ipa_ee, ((i) as u32), (*((((&raw mut (suspend_data))) as *mut u32)).wrapping_offset((i) as isize)));
                        }
                    }
                } else {
                    (*((((&raw mut (suspend_data))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ipahal_read_reg_n((((4 as i32)) as u32), ipa_ee);
                    if ipa3_is_valid_ep((*((((&raw mut (suspend_data))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (0 as u8)) {
                        valid = ((1 as i32)) != 0;
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d get interrupt %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_interrupt\0".as_ptr()) as *const u8), (147 as i32), (*((((&raw mut (suspend_data))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
                            }
                        }
                    }
                    if (((*(ipa3_ctx)).ipa_hw_type) >= ((((11 as i32)) as u32))) {
                        ipahal_write_reg_n((((6 as i32)) as u32), ipa_ee, (*((((&raw mut (suspend_data))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
                    }
                }
                if (!(valid)) {
                    return (0 as i32);
                }
                suspend_interrupt_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((8u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((8u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_tx_suspend_irq_data);
                if (!(!(suspend_interrupt_data).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed allocating suspend_interrupt_data\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_interrupt\0".as_ptr()) as *const u8), (161 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed allocating suspend_interrupt_data\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_interrupt\0".as_ptr()) as *const u8), (161 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed allocating suspend_interrupt_data\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_interrupt\0".as_ptr()) as *const u8), (161 as i32));
                                }
                            }
                        }
                    }
                    return ((12 as i32)).wrapping_neg();
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((2 as i32)))) { break '__kf_loop_3; }
                        (*((((&raw mut (*(suspend_interrupt_data)).endpoints)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (suspend_data))) as *mut u32)).wrapping_offset((i) as isize));
                    }
                }
                interrupt_data = ((suspend_interrupt_data) as *mut core::ffi::c_void);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                if (*(ipa3_ctx)).apply_rg10_wa {
                    if ((((core::ptr::read_unaligned(((&raw mut (*(((*(ipa3_ctx)).uc_ctx).uc_sram_mmio)).eventOp)) as *const u8)) as i32)) == ((1 as i32))) {
                        ((*(ipa3_ctx)).uc_ctx).uc_failed = ((1 as i32)) != 0;
                    }
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
        if ((((((interrupt_info).deferred_flag) as i32)) != 0) || ((((isr_context) as i32)) != 0)) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Defer handling interrupt %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_interrupt\0".as_ptr()) as *const u8), (190 as i32), (interrupt_info).interrupt);
                    }
                }
            }
            work_data = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((64u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((64u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut ipa3_interrupt_work_wrap);
            if (!(!(work_data).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed allocating ipa3_interrupt_work_wrap\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_interrupt\0".as_ptr()) as *const u8), (194 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed allocating ipa3_interrupt_work_wrap\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_interrupt\0".as_ptr()) as *const u8), (194 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed allocating ipa3_interrupt_work_wrap\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_interrupt\0".as_ptr()) as *const u8), (194 as i32));
                            }
                        }
                    }
                }
                res = ((12 as i32)).wrapping_neg();
                break '__lbl_fail_alloc_work;
            }
            {
                {
                    __init_work((((&raw mut (*(work_data)).interrupt_work)) as *mut work_struct), (0 as i32));
                    (*((((&raw mut (*(work_data)).interrupt_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(work_data)).interrupt_work)) as *mut work_struct))).entry)) as *mut list_head));
                    (*((((&raw mut (*(work_data)).interrupt_work)) as *mut work_struct))).func = Some(ipa3_deferred_interrupt_work);
                }
            }
            (*(work_data)).handler = (interrupt_info).handler;
            (*(work_data)).interrupt = (interrupt_info).interrupt;
            (*(work_data)).private_data = (interrupt_info).private_data;
            (*(work_data)).interrupt_data = interrupt_data;
            queue_work(ipa_interrupt_wq, (((&raw mut (*(work_data)).interrupt_work)) as *mut work_struct));
        } else {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Handle interrupt %d\n\0".as_ptr()) as *const u8), ((b"ipa3_handle_interrupt\0".as_ptr()) as *const u8), (207 as i32), (interrupt_info).interrupt);
                    }
                }
            }
            (((interrupt_info).handler).unwrap_unchecked())((interrupt_info).interrupt, (interrupt_info).private_data, interrupt_data);
            kfree(((interrupt_data) as *const core::ffi::c_void));
        }
        return (0 as i32);
    } // label: fail_alloc_work
    kfree(((interrupt_data) as *const core::ffi::c_void));
    return res;
    0 as i32
}

// source line 221
unsafe extern "C" fn ipa3_enable_tx_suspend_wa(mut work: *mut work_struct) {
    let mut en: u32 = 0 as u32;
    let mut suspend_bmask: u32 = 0 as u32;
    let mut irq_num: i32 = 0 as i32;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Enter\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_tx_suspend_wa\0".as_ptr()) as *const u8), (227 as i32));
            }
        }
    }
    irq_num = (*((((&raw mut (ipa3_irq_mapping))) as *mut i32)).wrapping_offset(((13 as i32)) as isize));
    if ((irq_num) == (((1 as i32)).wrapping_neg())) {
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_interrupts_74();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_interrupts.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_interrupts.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_interrupts.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (237 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_enable_tx_suspend_wa\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    en = ipahal_read_reg_n((((2 as i32)) as u32), ipa_ee);
    suspend_bmask = (((((1 as i32)) << ((irq_num) as u32))) as u32);
    { let __old = en; let __nv = (__old | (suspend_bmask)); en = __nv; __nv };
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d enable TX_SUSPEND_IRQ, IPA_IRQ_EN_EE reg, write val = %u\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_tx_suspend_wa\0".as_ptr()) as *const u8), (244 as i32), en);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d enable TX_SUSPEND_IRQ, IPA_IRQ_EN_EE reg, write val = %u\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_tx_suspend_wa\0".as_ptr()) as *const u8), (244 as i32), en);
                }
            }
        }
    }
    if (*(ipa3_ctx)).apply_rg10_wa {
        ipa3_uc_rg10_write_reg((((2 as i32)) as u32), ipa_ee, en);
    } else {
        ipahal_write_reg_n((((2 as i32)) as u32), ipa_ee, en);
    }
    ipa3_process_interrupts(((0 as i32)) != 0);
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_interrupts.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_interrupts.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_interrupts.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (250 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_enable_tx_suspend_wa\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Exit\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_tx_suspend_wa\0".as_ptr()) as *const u8), (252 as i32));
            }
        }
    }
}

// source line 255
unsafe extern "C" fn ipa3_tx_suspend_interrupt_wa() {
    let mut val: u32 = 0 as u32;
    let mut suspend_bmask: u32 = 0 as u32;
    let mut irq_num: i32 = 0 as i32;
    let mut wa_delay: i32 = 0 as i32;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Enter\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_suspend_interrupt_wa\0".as_ptr()) as *const u8), (262 as i32));
            }
        }
    }
    irq_num = (*((((&raw mut (ipa3_irq_mapping))) as *mut i32)).wrapping_offset(((13 as i32)) as isize));
    if ((irq_num) == (((1 as i32)).wrapping_neg())) {
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_interrupts_75();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    val = ipahal_read_reg_n((((2 as i32)) as u32), ipa_ee);
    suspend_bmask = (((((1 as i32)) << ((irq_num) as u32))) as u32);
    { let __old = val; let __nv = (__old & ((!(suspend_bmask)))); val = __nv; __nv };
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Disabling TX_SUSPEND_IRQ, write val: %u to IPA_IRQ_EN_EE reg\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_suspend_interrupt_wa\0".as_ptr()) as *const u8), (275 as i32), val);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Disabling TX_SUSPEND_IRQ, write val: %u to IPA_IRQ_EN_EE reg\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_suspend_interrupt_wa\0".as_ptr()) as *const u8), (275 as i32), val);
                }
            }
        }
    }
    if (*(ipa3_ctx)).apply_rg10_wa {
        ipa3_uc_rg10_write_reg((((2 as i32)) as u32), ipa_ee, val);
    } else {
        ipahal_write_reg_n((((2 as i32)) as u32), ipa_ee, val);
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d  processing suspend interrupt work-around, delayed work\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_suspend_interrupt_wa\0".as_ptr()) as *const u8), (281 as i32));
            }
        }
    }
    wa_delay = (5 as i32);
    if (((((*(ipa3_ctx)).ipa3_hw_mode) == ((((1 as i32)) as u32)))) || ((((*(ipa3_ctx)).ipa3_hw_mode) == ((((3 as i32)) as u32))))) {
        { let __old = wa_delay; let __nv = __old.wrapping_mul((400 as i32)); wa_delay = __nv; __nv };
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Delay period %d msec\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_suspend_interrupt_wa\0".as_ptr()) as *const u8), (289 as i32), wa_delay);
            }
        }
    }
    queue_delayed_work(ipa_interrupt_wq, (((&raw mut (dwork_en_suspend_int))) as *mut delayed_work), msecs_to_jiffies(((wa_delay) as u32)));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Exit\n\0".as_ptr()) as *const u8), ((b"ipa3_tx_suspend_interrupt_wa\0".as_ptr()) as *const u8), (294 as i32));
            }
        }
    }
}

// source line 297
#[inline(always)]
unsafe extern "C" fn is_uc_irq(mut irq_num: i32) -> bool {
    if ((((((*((((&raw mut (ipa_interrupt_to_cb))) as *mut ipa3_interrupt_info)).wrapping_offset((irq_num) as isize))).interrupt) >= ((((1 as i32)) as u32)))) && (((((*((((&raw mut (ipa_interrupt_to_cb))) as *mut ipa3_interrupt_info)).wrapping_offset((irq_num) as isize))).interrupt) <= ((((4 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 306
unsafe extern "C" fn ipa3_process_interrupts(mut isr_context: bool) {
    let mut reg: u32 = 0 as u32;
    let mut bmsk: u32 = 0 as u32;
    let mut i: u32 = (0 as u32);
    let mut en: u32 = 0 as u32;
    let mut flags: u64 = 0 as u64;
    let mut uc_irq: bool = false;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Enter isr_context=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_process_interrupts\0".as_ptr()) as *const u8), (315 as i32), ((isr_context) as i32));
            }
        }
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (suspend_wa_lock))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    en = ipahal_read_reg_n((((2 as i32)) as u32), ipa_ee);
    reg = ipahal_read_reg_n((((1 as i32)) as u32), ipa_ee);
    '__kf_loop_1: while (((en) & (reg))) != 0 {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d en=0x%x reg=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_process_interrupts\0".as_ptr()) as *const u8), (321 as i32), en, reg);
                }
            }
        }
        bmsk = (((1 as i32)) as u32);
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((32 as i32)) as u32)))) { break '__kf_loop_2; }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Check irq number %d\n\0".as_ptr()) as *const u8), ((b"ipa3_process_interrupts\0".as_ptr()) as *const u8), (324 as i32), i);
                        }
                    }
                }
                if (((((en) & (reg))) & (bmsk))) != 0 {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Irq number %d asserted\n\0".as_ptr()) as *const u8), ((b"ipa3_process_interrupts\0".as_ptr()) as *const u8), (326 as i32), i);
                            }
                        }
                    }
                    uc_irq = is_uc_irq(((i) as i32));
                    if uc_irq {
                        if (*(ipa3_ctx)).apply_rg10_wa {
                            ipa3_uc_rg10_write_reg((((3 as i32)) as u32), ipa_ee, bmsk);
                        } else {
                            ipahal_write_reg_n((((3 as i32)) as u32), ipa_ee, bmsk);
                        }
                    }
                    spin_unlock_irqrestore((((&raw mut (suspend_wa_lock))) as *mut spinlock), flags);
                    ipa3_handle_interrupt(((i) as i32), isr_context);
                    {
                        {
                            (1 as i32);
                            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (suspend_wa_lock))) as *mut spinlock)));
                        }
                        {
                        }
                        {
                        }
                    }
                    if (!(uc_irq)) {
                        if (*(ipa3_ctx)).apply_rg10_wa {
                            ipa3_uc_rg10_write_reg((((3 as i32)) as u32), ipa_ee, bmsk);
                        } else {
                            ipahal_write_reg_n((((3 as i32)) as u32), ipa_ee, bmsk);
                        }
                    }
                }
                bmsk = ((bmsk) << (((1 as i32)) as u32));
            }
        }
        if ((((((*(ipa3_ctx)).apply_rg10_wa) as i32)) != 0) && ((((((*(ipa3_ctx)).uc_ctx).uc_failed) as i32)) != 0)) {
            break '__kf_loop_1;
        }
        reg = ipahal_read_reg_n((((1 as i32)) as u32), ipa_ee);
        en = ipahal_read_reg_n((((2 as i32)) as u32), ipa_ee);
    }
    spin_unlock_irqrestore((((&raw mut (suspend_wa_lock))) as *mut spinlock), flags);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Exit\n\0".as_ptr()) as *const u8), ((b"ipa3_process_interrupts\0".as_ptr()) as *const u8), (383 as i32));
            }
        }
    }
}

// source line 386
unsafe extern "C" fn ipa3_interrupt_defer(mut work: *mut work_struct) {
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d processing interrupts in wq\n\0".as_ptr()) as *const u8), ((b"ipa3_interrupt_defer\0".as_ptr()) as *const u8), (390 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d processing interrupts in wq\n\0".as_ptr()) as *const u8), ((b"ipa3_interrupt_defer\0".as_ptr()) as *const u8), (390 as i32));
                }
            }
        }
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_interrupts.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_interrupts.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_interrupts.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (391 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_interrupt_defer\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    ipa3_process_interrupts(((0 as i32)) != 0);
    (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_interrupts.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_interrupts.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_interrupts.c\0".as_ptr()) as *mut u8) });
    (log_info).line = (393 as i32);
    (log_info).r#type = (((1 as i32)) as u32);
    (log_info).id_string = ((b"ipa3_interrupt_defer\0".as_ptr()) as *const u8);
    ipa3_dec_client_disable_clks_delay_wq((((&raw mut (log_info))) as *mut ipa_active_client_logging_info), msecs_to_jiffies((((5 as i32)) as u32)));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Done\n\0".as_ptr()) as *const u8), ((b"ipa3_interrupt_defer\0".as_ptr()) as *const u8), (396 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Done\n\0".as_ptr()) as *const u8), ((b"ipa3_interrupt_defer\0".as_ptr()) as *const u8), (396 as i32));
                }
            }
        }
    }
}

// source line 399
unsafe extern "C" fn ipa3_isr(mut irq: i32, mut ctxt: *mut core::ffi::c_void) -> u32 {
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_interrupts.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_interrupts.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_interrupts.c\0".as_ptr()) as *mut u8) });
    (log_info).line = (403 as i32);
    (log_info).r#type = (((1 as i32)) as u32);
    (log_info).id_string = ((b"ipa3_isr\0".as_ptr()) as *const u8);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Enter\n\0".as_ptr()) as *const u8), ((b"ipa3_isr\0".as_ptr()) as *const u8), (404 as i32));
            }
        }
    }
    if (ipa3_inc_client_enable_clks_no_block((((&raw mut (log_info))) as *mut ipa_active_client_logging_info))) != 0 {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d defer interrupt processing\n\0".as_ptr()) as *const u8), ((b"ipa3_isr\0".as_ptr()) as *const u8), (407 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d defer interrupt processing\n\0".as_ptr()) as *const u8), ((b"ipa3_isr\0".as_ptr()) as *const u8), (407 as i32));
                    }
                }
            }
        }
        queue_work((*(ipa3_ctx)).power_mgmt_wq, (((&raw mut (ipa3_interrupt_defer_work))) as *mut work_struct));
        return (((1 as i32)) as u32);
    }
    ipa3_process_interrupts(((1 as i32)) != 0);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Exit\n\0".as_ptr()) as *const u8), ((b"ipa3_isr\0".as_ptr()) as *const u8), (413 as i32));
            }
        }
    }
    ipa3_dec_client_disable_clks_no_block((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    return (((1 as i32)) as u32);
}

// source line 419
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_get_isr() -> Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32> {
    return Some(ipa3_isr);
}

// source line 435
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_add_interrupt_handler(mut interrupt: u32, mut handler: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut core::ffi::c_void)>, mut deferred_flag: bool, mut private_data: *mut core::ffi::c_void) -> i32 {
    let mut val: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut pipe_bmsk: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init };
    let mut bmsk: u32 = 0 as u32;
    let mut irq_num: i32 = 0 as i32;
    let mut client_idx: i32 = 0 as i32;
    let mut ep_idx: i32 = 0 as i32;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d interrupt_enum(%d)\n\0".as_ptr()) as *const u8), ((b"ipa_add_interrupt_handler\0".as_ptr()) as *const u8), (446 as i32), interrupt);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d interrupt_enum(%d)\n\0".as_ptr()) as *const u8), ((b"ipa_add_interrupt_handler\0".as_ptr()) as *const u8), (446 as i32), interrupt);
                }
            }
        }
    }
    if ((((interrupt) < ((0 as u32)))) || (((interrupt) >= ((((29 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d invalid interrupt number %d\n\0".as_ptr()) as *const u8), ((b"ipa_add_interrupt_handler\0".as_ptr()) as *const u8), (449 as i32), interrupt) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid interrupt number %d\n\0".as_ptr()) as *const u8), ((b"ipa_add_interrupt_handler\0".as_ptr()) as *const u8), (449 as i32), interrupt);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid interrupt number %d\n\0".as_ptr()) as *const u8), ((b"ipa_add_interrupt_handler\0".as_ptr()) as *const u8), (449 as i32), interrupt);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    irq_num = (*((((&raw mut (ipa3_irq_mapping))) as *mut i32)).wrapping_offset((interrupt) as isize));
    if ((((irq_num) < ((0 as i32)))) || (((irq_num) >= ((32 as i32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d interrupt %d not supported\n\0".as_ptr()) as *const u8), ((b"ipa_add_interrupt_handler\0".as_ptr()) as *const u8), (455 as i32), interrupt) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d interrupt %d not supported\n\0".as_ptr()) as *const u8), ((b"ipa_add_interrupt_handler\0".as_ptr()) as *const u8), (455 as i32), interrupt);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d interrupt %d not supported\n\0".as_ptr()) as *const u8), ((b"ipa_add_interrupt_handler\0".as_ptr()) as *const u8), (455 as i32), interrupt);
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_interrupts_76();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((14 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa_interrupt_to_cb irq_num(%d)\n\0".as_ptr()) as *const u8), ((b"ipa_add_interrupt_handler\0".as_ptr()) as *const u8), (459 as i32), irq_num);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa_interrupt_to_cb irq_num(%d)\n\0".as_ptr()) as *const u8), ((b"ipa_add_interrupt_handler\0".as_ptr()) as *const u8), (459 as i32), irq_num);
                }
            }
        }
    }
    ((*((((&raw mut (ipa_interrupt_to_cb))) as *mut ipa3_interrupt_info)).wrapping_offset((irq_num) as isize))).deferred_flag = deferred_flag;
    ((*((((&raw mut (ipa_interrupt_to_cb))) as *mut ipa3_interrupt_info)).wrapping_offset((irq_num) as isize))).handler = handler;
    ((*((((&raw mut (ipa_interrupt_to_cb))) as *mut ipa3_interrupt_info)).wrapping_offset((irq_num) as isize))).private_data = private_data;
    ((*((((&raw mut (ipa_interrupt_to_cb))) as *mut ipa3_interrupt_info)).wrapping_offset((irq_num) as isize))).interrupt = interrupt;
    val = ipahal_read_reg_n((((2 as i32)) as u32), ipa_ee);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d read IPA_IRQ_EN_EE_n register. reg = %d\n\0".as_ptr()) as *const u8), ((b"ipa_add_interrupt_handler\0".as_ptr()) as *const u8), (467 as i32), val);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d read IPA_IRQ_EN_EE_n register. reg = %d\n\0".as_ptr()) as *const u8), ((b"ipa_add_interrupt_handler\0".as_ptr()) as *const u8), (467 as i32), val);
                }
            }
        }
    }
    bmsk = (((((1 as i32)) << ((irq_num) as u32))) as u32);
    { let __old = val; let __nv = (__old | (bmsk)); val = __nv; __nv };
    if (*(ipa3_ctx)).apply_rg10_wa {
        ipa3_uc_rg10_write_reg((((2 as i32)) as u32), ipa_ee, val);
    } else {
        ipahal_write_reg_n((((2 as i32)) as u32), ipa_ee, val);
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d wrote IPA_IRQ_EN_EE_n register. reg = %d\n\0".as_ptr()) as *const u8), ((b"ipa_add_interrupt_handler\0".as_ptr()) as *const u8), (474 as i32), val);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d wrote IPA_IRQ_EN_EE_n register. reg = %d\n\0".as_ptr()) as *const u8), ((b"ipa_add_interrupt_handler\0".as_ptr()) as *const u8), (474 as i32), val);
                }
            }
        }
    }
    if ((((interrupt) == ((((13 as i32)) as u32)))) && ((((*(ipa3_ctx)).ipa_hw_type) >= ((((11 as i32)) as u32))))) {
        if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
            {
                client_idx = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = client_idx; let __nv = (__old).wrapping_add(1); client_idx = __nv; __old }; }
                    if !(((client_idx) < ((134 as i32)))) { break '__kf_loop_1; }
                    ep_idx = ipa_get_ep_mapping(((client_idx) as u32));
                    if ((((ep_idx) != (((1 as i32)).wrapping_neg()))) && ((!(((((((((((((((((((((((((client_idx) == ((51 as i32)))) || (((client_idx) == ((53 as i32)))))) || (((client_idx) == ((55 as i32)))))) || (((client_idx) == ((57 as i32)))))) || (((client_idx) == ((59 as i32)))))) || (((client_idx) == ((61 as i32)))))) || (((client_idx) == ((75 as i32)))))) || (((client_idx) == ((77 as i32)))))) || (((client_idx) == ((79 as i32)))))) || (((client_idx) == ((115 as i32)))))) || (((client_idx) == ((85 as i32)))))) || (((((((((((((((((((client_idx) == ((50 as i32)))) || (((client_idx) == ((52 as i32)))))) || (((client_idx) == ((54 as i32)))))) || (((client_idx) == ((56 as i32)))))) || (((client_idx) == ((58 as i32)))))) || (((client_idx) == ((122 as i32)))))) || (((client_idx) == ((74 as i32)))))) || (((client_idx) == ((114 as i32)))))) || (((client_idx) == ((84 as i32))))))))))) {
                        { let __lp = ((((((&raw mut (pipe_bmsk))) as *mut u32)).wrapping_offset((ipahal_get_ep_reg_idx(((ep_idx) as u32))) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (ipahal_get_ep_bit(((ep_idx) as u32)))); *__lp = __nv; __nv };
                    }
                }
            }
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_2; }
                    ipahal_write_reg_nk((((137 as i32)) as u32), ipa_ee, i, (*((((&raw mut (pipe_bmsk))) as *mut u32)).wrapping_offset((i) as isize)));
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d wrote IPA_SUSPEND_IRQ_EN_EE_n_REG_k m = %u pipe_bmsk[i] = %d\n\0".as_ptr()) as *const u8), ((b"ipa_add_interrupt_handler\0".as_ptr()) as *const u8), (497 as i32), i, (*((((&raw mut (pipe_bmsk))) as *mut u32)).wrapping_offset((i) as isize)));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d wrote IPA_SUSPEND_IRQ_EN_EE_n_REG_k m = %u pipe_bmsk[i] = %d\n\0".as_ptr()) as *const u8), ((b"ipa_add_interrupt_handler\0".as_ptr()) as *const u8), (497 as i32), i, (*((((&raw mut (pipe_bmsk))) as *mut u32)).wrapping_offset((i) as isize)));
                                }
                            }
                        }
                    }
                }
            }
        } else {
            val = (((!((0 as i32)))) as u32);
            {
                client_idx = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = client_idx; let __nv = (__old).wrapping_add(1); client_idx = __nv; __old }; }
                    if !(((client_idx) < ((134 as i32)))) { break '__kf_loop_3; }
                    if ((((((((((((((((((((((((client_idx) == ((51 as i32)))) || (((client_idx) == ((53 as i32)))))) || (((client_idx) == ((55 as i32)))))) || (((client_idx) == ((57 as i32)))))) || (((client_idx) == ((59 as i32)))))) || (((client_idx) == ((61 as i32)))))) || (((client_idx) == ((75 as i32)))))) || (((client_idx) == ((77 as i32)))))) || (((client_idx) == ((79 as i32)))))) || (((client_idx) == ((115 as i32)))))) || (((client_idx) == ((85 as i32)))))) || (((((((((((((((((((client_idx) == ((50 as i32)))) || (((client_idx) == ((52 as i32)))))) || (((client_idx) == ((54 as i32)))))) || (((client_idx) == ((56 as i32)))))) || (((client_idx) == ((58 as i32)))))) || (((client_idx) == ((122 as i32)))))) || (((client_idx) == ((74 as i32)))))) || (((client_idx) == ((114 as i32)))))) || (((client_idx) == ((84 as i32))))))) {
                        ep_idx = ipa_get_ep_mapping(((client_idx) as u32));
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d modem ep_idx(%d) client_idx = %d\n\0".as_ptr()) as *const u8), ((b"ipa_add_interrupt_handler\0".as_ptr()) as *const u8), (509 as i32), ep_idx, client_idx);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d modem ep_idx(%d) client_idx = %d\n\0".as_ptr()) as *const u8), ((b"ipa_add_interrupt_handler\0".as_ptr()) as *const u8), (509 as i32), ep_idx, client_idx);
                                    }
                                }
                            }
                        }
                        if ((ep_idx) == (((1 as i32)).wrapping_neg())) {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid IPA client\n\0".as_ptr()) as *const u8), ((b"ipa_add_interrupt_handler\0".as_ptr()) as *const u8), (511 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid IPA client\n\0".as_ptr()) as *const u8), ((b"ipa_add_interrupt_handler\0".as_ptr()) as *const u8), (511 as i32));
                                    }
                                }
                            }
                        } else {
                            { let __old = val; let __nv = (__old & ((((!((((1 as i32)) << ((ep_idx) as u32))))) as u32))); val = __nv; __nv };
                        }
                    }
                }
            }
            ipahal_write_reg_n((((5 as i32)) as u32), ipa_ee, val);
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d wrote IPA_SUSPEND_IRQ_EN_EE_n reg = %d\n\0".as_ptr()) as *const u8), ((b"ipa_add_interrupt_handler\0".as_ptr()) as *const u8), (518 as i32), val);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d wrote IPA_SUSPEND_IRQ_EN_EE_n reg = %d\n\0".as_ptr()) as *const u8), ((b"ipa_add_interrupt_handler\0".as_ptr()) as *const u8), (518 as i32), val);
                        }
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 531
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_remove_interrupt_handler(mut interrupt: u32) -> i32 {
    let mut val: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut bmsk: u32 = 0 as u32;
    let mut irq_num: i32 = 0 as i32;
    if ((((interrupt) < ((0 as u32)))) || (((interrupt) >= ((((29 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d invalid interrupt number %d\n\0".as_ptr()) as *const u8), ((b"ipa3_remove_interrupt_handler\0".as_ptr()) as *const u8), (539 as i32), interrupt) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid interrupt number %d\n\0".as_ptr()) as *const u8), ((b"ipa3_remove_interrupt_handler\0".as_ptr()) as *const u8), (539 as i32), interrupt);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid interrupt number %d\n\0".as_ptr()) as *const u8), ((b"ipa3_remove_interrupt_handler\0".as_ptr()) as *const u8), (539 as i32), interrupt);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    irq_num = (*((((&raw mut (ipa3_irq_mapping))) as *mut i32)).wrapping_offset((interrupt) as isize));
    if ((((irq_num) < ((0 as i32)))) || (((irq_num) >= ((32 as i32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d interrupt %d not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_remove_interrupt_handler\0".as_ptr()) as *const u8), (545 as i32), interrupt) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d interrupt %d not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_remove_interrupt_handler\0".as_ptr()) as *const u8), (545 as i32), interrupt);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d interrupt %d not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_remove_interrupt_handler\0".as_ptr()) as *const u8), (545 as i32), interrupt);
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_interrupts_77();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((14 as i32)).wrapping_neg();
    }
    if ((((*((((&raw mut (ipa_interrupt_to_cb))) as *mut ipa3_interrupt_info)).wrapping_offset((irq_num) as isize))).private_data) != (((ipa3_ctx) as *mut core::ffi::c_void))) {
        kfree(((((*((((&raw mut (ipa_interrupt_to_cb))) as *mut ipa3_interrupt_info)).wrapping_offset((irq_num) as isize))).private_data) as *const core::ffi::c_void));
    }
    ((*((((&raw mut (ipa_interrupt_to_cb))) as *mut ipa3_interrupt_info)).wrapping_offset((irq_num) as isize))).deferred_flag = ((0 as i32)) != 0;
    ((*((((&raw mut (ipa_interrupt_to_cb))) as *mut ipa3_interrupt_info)).wrapping_offset((irq_num) as isize))).handler = (Option::<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut core::ffi::c_void)>::None);
    ((*((((&raw mut (ipa_interrupt_to_cb))) as *mut ipa3_interrupt_info)).wrapping_offset((irq_num) as isize))).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ((*((((&raw mut (ipa_interrupt_to_cb))) as *mut ipa3_interrupt_info)).wrapping_offset((irq_num) as isize))).interrupt = ((((1 as i32)).wrapping_neg()) as u32);
    if ((((interrupt) == ((((13 as i32)) as u32)))) && ((((*(ipa3_ctx)).ipa_hw_type) >= ((((11 as i32)) as u32))))) {
        if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
                    ipahal_write_reg_nk((((137 as i32)) as u32), ipa_ee, i, (0 as u32));
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d wrote IPA_SUSPEND_IRQ_EN_EE_n_REG_k k %u val = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_remove_interrupt_handler\0".as_ptr()) as *const u8), (568 as i32), i, (0 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d wrote IPA_SUSPEND_IRQ_EN_EE_n_REG_k k %u val = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_remove_interrupt_handler\0".as_ptr()) as *const u8), (568 as i32), i, (0 as i32));
                                }
                            }
                        }
                    }
                }
            }
        } else {
            ipahal_write_reg_n((((5 as i32)) as u32), ipa_ee, (0 as u32));
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d wrote IPA_SUSPEND_IRQ_EN_EE_n reg = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_remove_interrupt_handler\0".as_ptr()) as *const u8), (572 as i32), (0 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d wrote IPA_SUSPEND_IRQ_EN_EE_n reg = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_remove_interrupt_handler\0".as_ptr()) as *const u8), (572 as i32), (0 as i32));
                        }
                    }
                }
            }
        }
    }
    val = ipahal_read_reg_n((((2 as i32)) as u32), ipa_ee);
    bmsk = (((((1 as i32)) << ((irq_num) as u32))) as u32);
    { let __old = val; let __nv = (__old & ((!(bmsk)))); val = __nv; __nv };
    if (*(ipa3_ctx)).apply_rg10_wa {
        ipa3_uc_rg10_write_reg((((2 as i32)) as u32), ipa_ee, val);
    } else {
        ipahal_write_reg_n((((2 as i32)) as u32), ipa_ee, val);
    }
    return (0 as i32);
}

// source line 598
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_interrupts_init(mut ipa_irq: u32, mut ee: u32, mut ipa_dev: *mut device) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut res: i32 = (0 as i32);
    ipa_ee = ee;
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((32 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (ipa_interrupt_to_cb))) as *mut ipa3_interrupt_info)).wrapping_offset((idx) as isize))).deferred_flag = ((0 as i32)) != 0;
            ((*((((&raw mut (ipa_interrupt_to_cb))) as *mut ipa3_interrupt_info)).wrapping_offset((idx) as isize))).handler = (Option::<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut core::ffi::c_void)>::None);
            ((*((((&raw mut (ipa_interrupt_to_cb))) as *mut ipa3_interrupt_info)).wrapping_offset((idx) as isize))).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            ((*((((&raw mut (ipa_interrupt_to_cb))) as *mut ipa3_interrupt_info)).wrapping_offset((idx) as isize))).interrupt = ((((1 as i32)).wrapping_neg()) as u32);
        }
    }
    ipa_interrupt_wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"ipa_interrupt_wq\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"ipa_interrupt_wq\0".as_ptr()) as *mut u8));
}
_res } };
    if (!(!(ipa_interrupt_wq).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d workqueue creation failed\n\0".as_ptr()) as *const u8), ((b"ipa3_interrupts_init\0".as_ptr()) as *const u8), (614 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d workqueue creation failed\n\0".as_ptr()) as *const u8), ((b"ipa3_interrupts_init\0".as_ptr()) as *const u8), (614 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d workqueue creation failed\n\0".as_ptr()) as *const u8), ((b"ipa3_interrupts_init\0".as_ptr()) as *const u8), (614 as i32));
                    }
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    if (((*(ipa3_ctx)).ipa3_hw_mode) != ((((3 as i32)) as u32))) {
        res = request_irq(ipa_irq, Some(ipa3_isr), (((1 as i32)) as u64), ((b"ipa\0".as_ptr()) as *const u8), ((ipa_dev) as *mut core::ffi::c_void));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to register IPA IRQ handler irq=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_interrupts_init\0".as_ptr()) as *const u8), (635 as i32), ipa_irq) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to register IPA IRQ handler irq=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_interrupts_init\0".as_ptr()) as *const u8), (635 as i32), ipa_irq);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to register IPA IRQ handler irq=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_interrupts_init\0".as_ptr()) as *const u8), (635 as i32), ipa_irq);
                        }
                    }
                }
            }
            destroy_workqueue(ipa_interrupt_wq);
            ipa_interrupt_wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
            return ((19 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA IRQ handler irq=%d registered\n\0".as_ptr()) as *const u8), ((b"ipa3_interrupts_init\0".as_ptr()) as *const u8), (640 as i32), ipa_irq);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA IRQ handler irq=%d registered\n\0".as_ptr()) as *const u8), ((b"ipa3_interrupts_init\0".as_ptr()) as *const u8), (640 as i32), ipa_irq);
                    }
                }
            }
        }
        res = enable_irq_wake(ipa_irq);
        if (res) != 0 {
            { {
}
_printk(((b"\x013ipa %s:%d fail to enable IPA IRQ wakeup irq=%d res=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_interrupts_init\0".as_ptr()) as *const u8), (645 as i32), ipa_irq, res) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to enable IPA IRQ wakeup irq=%d res=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_interrupts_init\0".as_ptr()) as *const u8), (645 as i32), ipa_irq, res);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to enable IPA IRQ wakeup irq=%d res=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_interrupts_init\0".as_ptr()) as *const u8), (645 as i32), ipa_irq, res);
                    }
                }
            }
        } else {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA IRQ wakeup enabled irq=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_interrupts_init\0".as_ptr()) as *const u8), (647 as i32), ipa_irq);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA IRQ wakeup enabled irq=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_interrupts_init\0".as_ptr()) as *const u8), (647 as i32), ipa_irq);
                    }
                }
            }
        }
    }
    {
        spinlock_check((((&raw mut (suspend_wa_lock))) as *mut spinlock));
        (*((((&raw mut (suspend_wa_lock))) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    return (0 as i32);
}

// source line 663
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_interrupts_destroy(mut ipa_irq: u32, mut ipa_dev: *mut device) {
    if (((*(ipa3_ctx)).ipa3_hw_mode) != ((((3 as i32)) as u32))) {
        disable_irq_wake(ipa_irq);
        free_irq(ipa_irq, ((ipa_dev) as *mut core::ffi::c_void));
    }
    destroy_workqueue(ipa_interrupt_wq);
    ipa_interrupt_wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
}

// source line 681
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_suspend_active_aggr_wa(mut clnt_hdl: u32) {
    let mut interrupt_info: ipa3_interrupt_info = core::mem::zeroed::<ipa3_interrupt_info>();
    let mut work_data: *mut ipa3_interrupt_work_wrap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_interrupt_work_wrap);
    let mut suspend_interrupt_data: *mut ipa_tx_suspend_irq_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_tx_suspend_irq_data);
    let mut irq_num: i32 = 0 as i32;
    let mut aggr_active_bitmap: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
                    aggr_active_bitmap = ((ipahal_read_ep_reg((((132 as i32)) as u32), clnt_hdl)) as i32);
                } else {
                    aggr_active_bitmap = ((ipahal_read_reg((((29 as i32)) as u32))) as i32);
                }
                if (!(ipahal_test_ep_bit(((aggr_active_bitmap) as u32), clnt_hdl))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
                    ipahal_write_ep_reg((((133 as i32)) as u32), clnt_hdl, ipahal_get_ep_bit(clnt_hdl));
                } else {
                    ipahal_write_reg((((44 as i32)) as u32), ipahal_get_ep_bit(clnt_hdl));
                }
                irq_num = (*((((&raw mut (ipa3_irq_mapping))) as *mut i32)).wrapping_offset(((13 as i32)) as isize));
                interrupt_info = (*((((&raw mut (ipa_interrupt_to_cb))) as *mut ipa3_interrupt_info)).wrapping_offset((irq_num) as isize));
                if ((((match ((interrupt_info).handler) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d no CB function for IPA_TX_SUSPEND_IRQ\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_active_aggr_wa\0".as_ptr()) as *const u8), (712 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d no CB function for IPA_TX_SUSPEND_IRQ\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_active_aggr_wa\0".as_ptr()) as *const u8), (712 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d no CB function for IPA_TX_SUSPEND_IRQ\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_active_aggr_wa\0".as_ptr()) as *const u8), (712 as i32));
                                }
                            }
                        }
                    }
                    return;
                }
                suspend_interrupt_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((8u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((8u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_tx_suspend_irq_data);
                if (!(!(suspend_interrupt_data).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed allocating suspend_interrupt_data\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_active_aggr_wa\0".as_ptr()) as *const u8), (719 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed allocating suspend_interrupt_data\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_active_aggr_wa\0".as_ptr()) as *const u8), (719 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed allocating suspend_interrupt_data\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_active_aggr_wa\0".as_ptr()) as *const u8), (719 as i32));
                                }
                            }
                        }
                    }
                    return;
                }
                (*((((&raw mut (*(suspend_interrupt_data)).endpoints)) as *mut u32)).wrapping_offset((ipahal_get_ep_reg_idx(clnt_hdl)) as isize)) = ipahal_get_ep_bit(clnt_hdl);
                work_data = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((64u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((64u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut ipa3_interrupt_work_wrap);
                if (!(!(work_data).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed allocating ipa3_interrupt_work_wrap\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_active_aggr_wa\0".as_ptr()) as *const u8), (730 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed allocating ipa3_interrupt_work_wrap\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_active_aggr_wa\0".as_ptr()) as *const u8), (730 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed allocating ipa3_interrupt_work_wrap\n\0".as_ptr()) as *const u8), ((b"ipa3_suspend_active_aggr_wa\0".as_ptr()) as *const u8), (730 as i32));
                                }
                            }
                        }
                    }
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                {
                    {
                        __init_work((((&raw mut (*(work_data)).interrupt_work)) as *mut work_struct), (0 as i32));
                        (*((((&raw mut (*(work_data)).interrupt_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(work_data)).interrupt_work)) as *mut work_struct))).entry)) as *mut list_head));
                        (*((((&raw mut (*(work_data)).interrupt_work)) as *mut work_struct))).func = Some(ipa3_deferred_interrupt_work);
                    }
                }
                (*(work_data)).handler = (interrupt_info).handler;
                (*(work_data)).interrupt = (((13 as i32)) as u32);
                (*(work_data)).private_data = (interrupt_info).private_data;
                (*(work_data)).interrupt_data = ((suspend_interrupt_data) as *mut core::ffi::c_void);
                queue_work(ipa_interrupt_wq, (((&raw mut (*(work_data)).interrupt_work)) as *mut work_struct));
                return;
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: fail_alloc_work
            1 => {
                kfree(((suspend_interrupt_data) as *const core::ffi::c_void));
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            2 => {
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

