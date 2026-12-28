// ===========================================================================
// LAYER 1: Module Core Logic — ipa_pm
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_pm.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_ipam_t24_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut ipa_pm_ctx: *mut ipa_pm_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_ctx);
    pub static mut client_state_to_str: [*const u8; 7] = unsafe { { let mut __init: [*const u8; 7] = core::mem::zeroed();
__init[0] = ((b"IPA_PM_DEACTIVATED\0".as_ptr()) as *const u8);
__init[1] = ((b"IPA_PM_DEACTIVATE_IN_PROGRESS\0".as_ptr()) as *const u8);
__init[2] = ((b"IPA_PM_ACTIVATE_IN_PROGRESS\0".as_ptr()) as *const u8);
__init[3] = ((b"IPA_PM_ACTIVATED\0".as_ptr()) as *const u8);
__init[4] = ((b"IPA_PM_ACTIVATED_PENDING_DEACTIVATION\0".as_ptr()) as *const u8);
__init[5] = ((b"IPA_PM_ACTIVATED_TIMER_SET\0".as_ptr()) as *const u8);
__init[6] = ((b"IPA_PM_ACTIVATED_PENDING_RESCHEDULE\0".as_ptr()) as *const u8);
__init } };
    pub static mut ipa_pm_group_to_str: [*const u8; 3] = unsafe { { let mut __init: [*const u8; 3] = core::mem::zeroed();
__init[0] = ((b"IPA_PM_GROUP_DEFAULT\0".as_ptr()) as *const u8);
__init[1] = ((b"IPA_PM_GROUP_APPS\0".as_ptr()) as *const u8);
__init[2] = ((b"IPA_PM_GROUP_MODEM\0".as_ptr()) as *const u8);
__init } };
    pub static mut dummy_hdl_1: i32 = 0 as i32;
    pub static mut dummy_hdl_2: i32 = 0 as i32;
    pub static mut tput_modem: i32 = 0 as i32;
    pub static mut tput_apps: i32 = 0 as i32;
    pub static mut client_lookup_table: [pm_client_name_lookup; 9] = unsafe { { let mut __init: [pm_client_name_lookup; 9] = core::mem::zeroed();
__init[0].name = ((b"ODL\0".as_ptr()) as *mut u8);
__init[0].idx_hdl = (1 as i32);
__init[1].name = ((b"IPA_CLIENT_APPS_LAN_CONS\0".as_ptr()) as *mut u8);
__init[1].idx_hdl = (2 as i32);
__init[2].name = ((b"EMB MODEM\0".as_ptr()) as *mut u8);
__init[2].idx_hdl = (3 as i32);
__init[3].name = ((b"TETH MODEM\0".as_ptr()) as *mut u8);
__init[3].idx_hdl = (4 as i32);
__init[4].name = ((b"rmnet_ipa%d\0".as_ptr()) as *mut u8);
__init[4].idx_hdl = (5 as i32);
__init[5].name = ((b"USB\0".as_ptr()) as *mut u8);
__init[5].idx_hdl = (6 as i32);
__init[6].name = ((b"USB DPL\0".as_ptr()) as *mut u8);
__init[6].idx_hdl = (7 as i32);
__init[7].name = ((b"MODEM (USB RMNET)\0".as_ptr()) as *mut u8);
__init[7].idx_hdl = (8 as i32);
__init[8].name = ((b"IPA_CLIENT_APPS_WAN_CONS\0".as_ptr()) as *mut u8);
__init[8].idx_hdl = (9 as i32);
__init } };
}
use __globals::ipa_pm_ctx;
use __globals::client_state_to_str;
use __globals::ipa_pm_group_to_str;
use __globals::dummy_hdl_1;
use __globals::dummy_hdl_2;
use __globals::tput_modem;
use __globals::tput_apps;
use __globals::client_lookup_table;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_pm_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_pm_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_pm_deregister: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_pm_deregister ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_pm_associate_ipa_cons_to_client: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_pm_associate_ipa_cons_to_client ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_pm_activate: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_pm_activate ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_pm_activate_sync: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_pm_activate_sync ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_pm_deferred_deactivate: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_pm_deferred_deactivate ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_pm_deactivate_sync: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_pm_deactivate_sync ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_pm_set_throughput: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_pm_set_throughput ; .previous");

// source line 209
unsafe extern "C" fn pop_max_from_array(mut arr: *mut i32, mut n: *mut i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut max: i32 = 0 as i32;
    let mut max_idx: i32 = 0 as i32;
    max_idx = (((*(n))).wrapping_sub((1 as i32)));
    max = (0 as i32);
    if (((*(n))) == ((0 as i32))) {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(n))))) { break '__kf_loop_1; }
            if (((*(arr).wrapping_offset((i) as isize))) > (max)) {
                max = (*(arr).wrapping_offset((i) as isize));
                max_idx = i;
            }
        }
    }
    { let __lp = (n) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    (*(arr).wrapping_offset((max_idx) as isize)) = (*(arr).wrapping_offset(((*(n))) as isize));
    return max;
}

// source line 238
unsafe extern "C" fn calculate_throughput() -> i32 {
    let mut client_tput: [i32; 36] = { let mut __init: [i32; 36] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    let mut group_voted: [bool; 3] = { let mut __init: [bool; 3] = core::mem::zeroed();
__init[0] = ((0 as i32)) != 0;
__init };
    let mut i: i32 = 0 as i32;
    let mut n: i32 = 0 as i32;
    let mut max: i32 = 0 as i32;
    let mut second_max: i32 = 0 as i32;
    let mut aggregated_tput: i32 = 0 as i32;
    let mut client: *mut ipa_pm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client);
    {
        { { let __v: i32 = (1 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); n = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((36 as i32)))) { break '__kf_loop_1; }
            client = (*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((i) as isize));
            if ((((client) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client)))) && ((((((((((*(client)).state) == ((((3 as i32)) as u32)))) || ((((*(client)).state) == ((((4 as i32)) as u32)))))) || ((((*(client)).state) == ((((5 as i32)) as u32)))))) || ((((*(client)).state) == ((((6 as i32)) as u32))))))) {
                if (((*(client)).group) == ((0 as i32))) {
                    (*((((&raw mut (client_tput))) as *mut i32)).wrapping_offset(({ let __old = n; let __nv = (__old).wrapping_add(1); n = __nv; __old }) as isize)) = (*(client)).throughput;
                } else {
                    if (!((*((((&raw mut (group_voted))) as *mut bool)).wrapping_offset(((*(client)).group) as isize)))) {
                        (*((((&raw mut (client_tput))) as *mut i32)).wrapping_offset(({ let __old = n; let __nv = (__old).wrapping_add(1); n = __nv; __old }) as isize)) = (*((((&raw mut (*(ipa_pm_ctx)).group_tput)) as *mut i32)).wrapping_offset(((*(client)).group) as isize));
                        (*((((&raw mut (group_voted))) as *mut bool)).wrapping_offset(((*(client)).group) as isize)) = ((1 as i32)) != 0;
                    }
                }
            }
        }
    }
    aggregated_tput = (0 as i32);
    '__kf_loop_2: while ((n) > ((1 as i32))) {
        max = pop_max_from_array((((&raw mut (client_tput))) as *mut i32), (((&raw mut (n))) as *mut i32));
        second_max = pop_max_from_array((((&raw mut (client_tput))) as *mut i32), (((&raw mut (n))) as *mut i32));
        (*((((&raw mut (client_tput))) as *mut i32)).wrapping_offset(({ let __old = n; let __nv = (__old).wrapping_add(1); n = __nv; __old }) as isize)) = ((max).wrapping_sub(second_max));
        { let __old = aggregated_tput; let __nv = __old.wrapping_add(second_max); aggregated_tput = __nv; __nv };
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Aggregated throughput: %d\n\0".as_ptr()) as *const u8), ((b"calculate_throughput\0".as_ptr()) as *const u8), (278 as i32), aggregated_tput);
            }
        }
    }
    return aggregated_tput;
}

// source line 288
unsafe extern "C" fn deactivate_client(mut hdl: u32) {
    let mut flags: u64 = 0 as u64;
    let mut idx: i32 = ((ipahal_get_ep_reg_idx(hdl)) as i32);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(ipa_pm_ctx)).clk_scaling).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    { let __lp = ((((((&raw mut ((*(ipa_pm_ctx)).clk_scaling).active_client_bitmask)) as *mut u32)).wrapping_offset((idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(ipahal_get_ep_bit(hdl))))); *__lp = __nv; __nv };
    spin_unlock_irqrestore((((&raw mut ((*(ipa_pm_ctx)).clk_scaling).lock)) as *mut spinlock), flags);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d active bitmask (%d): %x\n\0".as_ptr()) as *const u8), ((b"deactivate_client\0".as_ptr()) as *const u8), (298 as i32), idx, (*((((&raw mut ((*(ipa_pm_ctx)).clk_scaling).active_client_bitmask)) as *mut u32)).wrapping_offset((idx) as isize)));
            }
        }
    }
}

// source line 306
unsafe extern "C" fn activate_client(mut hdl: u32) {
    let mut flags: u64 = 0 as u64;
    let mut idx: i32 = ((ipahal_get_ep_reg_idx(hdl)) as i32);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(ipa_pm_ctx)).clk_scaling).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    { let __lp = ((((((&raw mut ((*(ipa_pm_ctx)).clk_scaling).active_client_bitmask)) as *mut u32)).wrapping_offset((idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (ipahal_get_ep_bit(hdl))); *__lp = __nv; __nv };
    spin_unlock_irqrestore((((&raw mut ((*(ipa_pm_ctx)).clk_scaling).lock)) as *mut spinlock), flags);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d active bitmask (%d): %x\n\0".as_ptr()) as *const u8), ((b"activate_client\0".as_ptr()) as *const u8), (316 as i32), idx, (*((((&raw mut ((*(ipa_pm_ctx)).clk_scaling).active_client_bitmask)) as *mut u32)).wrapping_offset((idx) as isize)));
            }
        }
    }
}

// source line 324
unsafe extern "C" fn set_current_threshold() {
    let mut i: i32 = 0 as i32;
    let mut clk: *mut clk_scaling_db = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk_scaling_db);
    let mut exception: *mut ipa_pm_exception_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_exception_list);
    let mut flags: u64 = 0 as u64;
    clk = (((&raw mut (*(ipa_pm_ctx)).clk_scaling)) as *mut clk_scaling_db);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(ipa_pm_ctx)).clk_scaling).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(clk)).exception_size))) { break '__kf_loop_1; }
            exception = (((((((&raw mut (*(clk)).exception_list)) as *mut ipa_pm_exception_list)).wrapping_offset((i) as isize))) as *mut ipa_pm_exception_list);
            if (((((((*(exception)).pending) == ((0 as i32)))) && ((((((*((((&raw mut (*(exception)).bitmask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((!((*((((&raw mut (*(clk)).active_client_bitmask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))))))) == ((0 as u32)))))) && ((((((*((((&raw mut (*(exception)).bitmask)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((!((*((((&raw mut (*(clk)).active_client_bitmask)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))))))) == ((0 as u32))))) {
                spin_unlock_irqrestore((((&raw mut ((*(ipa_pm_ctx)).clk_scaling).lock)) as *mut spinlock), flags);
                (*(clk)).current_threshold = (((&raw mut (*(exception)).threshold)) as *mut i32);
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Exception %d set\n\0".as_ptr()) as *const u8), ((b"set_current_threshold\0".as_ptr()) as *const u8), (343 as i32), i);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Exception %d set\n\0".as_ptr()) as *const u8), ((b"set_current_threshold\0".as_ptr()) as *const u8), (343 as i32), i);
                        }
                    }
                }
                return;
            }
        }
    }
    (*(clk)).current_threshold = (((&raw mut (*(clk)).default_threshold)) as *mut i32);
    spin_unlock_irqrestore((((&raw mut ((*(ipa_pm_ctx)).clk_scaling).lock)) as *mut spinlock), flags);
}

// source line 356
unsafe extern "C" fn do_clk_scaling() -> i32 {
    let mut i: i32 = 0 as i32;
    let mut tput: i32 = 0 as i32;
    let mut new_th_idx: i32 = (1 as i32);
    let mut clk_scaling: *mut clk_scaling_db = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk_scaling_db);
    if ((atomic_read((((((&raw mut (*(ipa3_ctx)).ipa_clk_vote)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d IPA clock is gated\n\0".as_ptr()) as *const u8), ((b"do_clk_scaling\0".as_ptr()) as *const u8), (363 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d IPA clock is gated\n\0".as_ptr()) as *const u8), ((b"do_clk_scaling\0".as_ptr()) as *const u8), (363 as i32));
                }
            }
        }
        return (0 as i32);
    }
    clk_scaling = (((&raw mut (*(ipa_pm_ctx)).clk_scaling)) as *mut clk_scaling_db);
    mutex_lock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d clock scaling started\n\0".as_ptr()) as *const u8), ((b"do_clk_scaling\0".as_ptr()) as *const u8), (370 as i32));
            }
        }
    }
    tput = calculate_throughput();
    (*(ipa_pm_ctx)).aggregated_tput = tput;
    set_current_threshold();
    mutex_unlock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(clk_scaling)).threshold_size))) { break '__kf_loop_1; }
            if ((tput) >= ((*((*(clk_scaling)).current_threshold).wrapping_offset((i) as isize)))) {
                { let __old = new_th_idx; let __nv = (__old).wrapping_add(1); new_th_idx = __nv; __old };
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d old idx was at %d\n\0".as_ptr()) as *const u8), ((b"do_clk_scaling\0".as_ptr()) as *const u8), (382 as i32), ((*(ipa_pm_ctx)).clk_scaling).cur_vote);
            }
        }
    }
    if ((((*(ipa_pm_ctx)).clk_scaling).cur_vote) != (new_th_idx)) {
        ((*(ipa_pm_ctx)).clk_scaling).cur_vote = new_th_idx;
        ipa3_set_clock_plan_from_pm(((*(ipa_pm_ctx)).clk_scaling).cur_vote);
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d new idx is at %d\n\0".as_ptr()) as *const u8), ((b"do_clk_scaling\0".as_ptr()) as *const u8), (390 as i32), ((*(ipa_pm_ctx)).clk_scaling).cur_vote);
            }
        }
    }
    return (0 as i32);
}

// source line 398
unsafe extern "C" fn clock_scaling_func(mut work: *mut work_struct) {
    do_clk_scaling();
}

// source line 406
unsafe extern "C" fn activate_work_func(mut work: *mut work_struct) {
    let mut client: *mut ipa_pm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client);
    let mut dec_clk: bool = ((0 as i32)) != 0;
    let mut flags: u64 = 0 as u64;
    client = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_pm_client) };
    if (!((*(client)).skip_clk_vote)) {
        {
            let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_pm.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_pm.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_pm.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (414 as i32);
            (log_info).r#type = (((3 as i32)) as u32);
            (log_info).id_string = (((((&raw mut (*(client)).name)) as *mut u8)) as *const u8);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        if (((*(client)).group) == ((1 as i32))) {
            __pm_stay_awake((*(client)).wlock);
        }
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(client)).state_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Client[%d] %s: %s\n\0".as_ptr()) as *const u8), ((b"activate_work_func\0".as_ptr()) as *const u8), (420 as i32), (*(client)).hdl, (((&raw mut (*(client)).name)) as *mut u8), (*((((&raw mut (client_state_to_str))) as *mut *const u8)).wrapping_offset(((*(client)).state) as isize)));
            }
        }
    }
    if (((*(client)).state) == ((((2 as i32)) as u32))) {
        (*(client)).state = (((3 as i32)) as u32);
    } else {
        if (((*(client)).state) == ((((1 as i32)) as u32))) {
            (*(client)).state = (0 as u32);
            dec_clk = ((1 as i32)) != 0;
        } else {
            {
                { {
}
_printk(((b"\x013ipa_pm %s:%d unexpected state %d\n\0".as_ptr()) as *const u8), ((b"activate_work_func\0".as_ptr()) as *const u8), (427 as i32), (*(client)).state) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d unexpected state %d\n\0".as_ptr()) as *const u8), ((b"activate_work_func\0".as_ptr()) as *const u8), (427 as i32), (*(client)).state);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d unexpected state %d\n\0".as_ptr()) as *const u8), ((b"activate_work_func\0".as_ptr()) as *const u8), (427 as i32), (*(client)).state);
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_pm_88();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
    complete_all((((&raw mut (*(client)).complete)) as *mut completion));
    if dec_clk {
        if (!((*(client)).skip_clk_vote)) {
            {
                let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_pm.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_pm.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_pm.c\0".as_ptr()) as *mut u8) });
                (log_info).line = (436 as i32);
                (log_info).r#type = (((3 as i32)) as u32);
                (log_info).id_string = (((((&raw mut (*(client)).name)) as *mut u8)) as *const u8);
                ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
            }
            if (((*(client)).group) == ((1 as i32))) {
                __pm_relax((*(client)).wlock);
            }
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Client[%d] %s: %s\n\0".as_ptr()) as *const u8), ((b"activate_work_func\0".as_ptr()) as *const u8), (441 as i32), (*(client)).hdl, (((&raw mut (*(client)).name)) as *mut u8), (*((((&raw mut (client_state_to_str))) as *mut *const u8)).wrapping_offset(((*(client)).state) as isize)));
                }
            }
        }
        return;
    }
    activate_client((((*(client)).hdl) as u32));
    mutex_lock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
    if ((*(client)).callback).is_some() {
        (((*(client)).callback).unwrap_unchecked())((*(client)).callback_params, (0 as u32));
    }
    mutex_unlock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Client[%d] %s: %s\n\0".as_ptr()) as *const u8), ((b"activate_work_func\0".as_ptr()) as *const u8), (454 as i32), (*(client)).hdl, (((&raw mut (*(client)).name)) as *mut u8), (*((((&raw mut (client_state_to_str))) as *mut *const u8)).wrapping_offset(((*(client)).state) as isize)));
            }
        }
    }
    do_clk_scaling();
}

// source line 461
unsafe extern "C" fn delayed_deferred_deactivate_work_func(mut work: *mut work_struct) {
    let mut dwork: *mut delayed_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut delayed_work);
    let mut client: *mut ipa_pm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client);
    let mut flags: u64 = 0 as u64;
    let mut delay: u64 = 0 as u64;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_bail: {
        dwork = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut delayed_work) };
        client = { {
}
(((((((dwork) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((136 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_pm_client) };
        if core::hint::unlikely(((client) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client)))) {
            {
                { {
}
_printk(((b"\x013ipa_pm %s:%d Client already deregistered\n\0".as_ptr()) as *const u8), ((b"delayed_deferred_deactivate_work_func\0".as_ptr()) as *const u8), (472 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Client already deregistered\n\0".as_ptr()) as *const u8), ((b"delayed_deferred_deactivate_work_func\0".as_ptr()) as *const u8), (472 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Client already deregistered\n\0".as_ptr()) as *const u8), ((b"delayed_deferred_deactivate_work_func\0".as_ptr()) as *const u8), (472 as i32));
                    }
                }
            }
            return;
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(client)).state_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Client[%d] %s: %s\n\0".as_ptr()) as *const u8), ((b"delayed_deferred_deactivate_work_func\0".as_ptr()) as *const u8), (477 as i32), (*(client)).hdl, (((&raw mut (*(client)).name)) as *mut u8), (*((((&raw mut (client_state_to_str))) as *mut *const u8)).wrapping_offset(((*(client)).state) as isize)));
                }
            }
        }
        match (((*(client)).state) as i128) {
            5 => '__kf_sw_1: {
                (*(client)).state = (((3 as i32)) as u32);
                break '__lbl_bail;
            },
            6 => '__kf_sw_1: {
                delay = (((100 as i32)) as u64);
                if (((((*(ipa3_ctx)).ipa3_hw_mode) == ((((1 as i32)) as u32)))) || ((((*(ipa3_ctx)).ipa3_hw_mode) == ((((3 as i32)) as u32))))) {
                    { let __old = delay; let __nv = __old.wrapping_mul((((5 as i32)) as u64)); delay = __nv; __nv };
                }
                queue_delayed_work((*(ipa_pm_ctx)).wq, (((&raw mut (*(client)).deactivate_work)) as *mut delayed_work), msecs_to_jiffies(((delay) as u32)));
                (*(client)).state = (((4 as i32)) as u32);
                break '__lbl_bail;
            },
            4 => '__kf_sw_1: {
                (*(client)).state = (0 as u32);
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Client[%d] %s: %s\n\0".as_ptr()) as *const u8), ((b"delayed_deferred_deactivate_work_func\0".as_ptr()) as *const u8), (494 as i32), (*(client)).hdl, (((&raw mut (*(client)).name)) as *mut u8), (*((((&raw mut (client_state_to_str))) as *mut *const u8)).wrapping_offset(((*(client)).state) as isize)));
                        }
                    }
                }
                spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
                if (!((*(client)).skip_clk_vote)) {
                    {
                        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_pm.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_pm.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_pm.c\0".as_ptr()) as *mut u8) });
                        (log_info).line = (497 as i32);
                        (log_info).r#type = (((3 as i32)) as u32);
                        (log_info).id_string = (((((&raw mut (*(client)).name)) as *mut u8)) as *const u8);
                        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                    }
                    if (((*(client)).group) == ((1 as i32))) {
                        __pm_relax((*(client)).wlock);
                    }
                }
                deactivate_client((((*(client)).hdl) as u32));
                do_clk_scaling();
                return;
            },
            _ => '__kf_sw_1: {
                {
                    { {
}
_printk(((b"\x013ipa_pm %s:%d unexpected state %d\n\0".as_ptr()) as *const u8), ((b"delayed_deferred_deactivate_work_func\0".as_ptr()) as *const u8), (506 as i32), (*(client)).state) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d unexpected state %d\n\0".as_ptr()) as *const u8), ((b"delayed_deferred_deactivate_work_func\0".as_ptr()) as *const u8), (506 as i32), (*(client)).state);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d unexpected state %d\n\0".as_ptr()) as *const u8), ((b"delayed_deferred_deactivate_work_func\0".as_ptr()) as *const u8), (506 as i32), (*(client)).state);
                        }
                    }
                }
                { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_pm_89();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                break '__lbl_bail;
            },
        }
    } // label: bail
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Client[%d] %s: %s\n\0".as_ptr()) as *const u8), ((b"delayed_deferred_deactivate_work_func\0".as_ptr()) as *const u8), (512 as i32), (*(client)).hdl, (((&raw mut (*(client)).name)) as *mut u8), (*((((&raw mut (client_state_to_str))) as *mut *const u8)).wrapping_offset(((*(client)).state) as isize)));
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
}

// source line 516
unsafe extern "C" fn find_next_open_array_element(mut name: *const u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut n: i32 = 0 as i32;
    n = ((105 as i32)).wrapping_neg();
    {
        i = (35 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((1 as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((i) as isize))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client))) {
                n = i;
                continue '__kf_loop_1;
            }
            if ((strlen(name)) == (strlen((((((&raw mut (*((*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((i) as isize)))).name)) as *mut u8)) as *const u8)))) {
                if (!((strcmp(name, (((((&raw mut (*((*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((i) as isize)))).name)) as *mut u8)) as *const u8))) != 0)) {
                    return ((17 as i32)).wrapping_neg();
                }
            }
        }
    }
    return n;
}

// source line 543
unsafe extern "C" fn add_client_to_exception_list(mut hdl: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut len: i32 = (0 as i32);
    let mut exception: *mut ipa_pm_exception_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_exception_list);
    mutex_lock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
    len = ((strlen((((((&raw mut (*((*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((hdl) as isize)))).name)) as *mut u8)) as *const u8))) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*(ipa_pm_ctx)).clk_scaling).exception_size))) { break '__kf_loop_1; }
            exception = (((((((&raw mut ((*(ipa_pm_ctx)).clk_scaling).exception_list)) as *mut ipa_pm_exception_list)).wrapping_offset((i) as isize))) as *mut ipa_pm_exception_list);
            if ((!(strnstr((((((&raw mut (*(exception)).clients)) as *mut u8)) as *const u8), (((((&raw mut (*((*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((hdl) as isize)))).name)) as *mut u8)) as *const u8), ((len) as u64))).is_null()) && (((strlen((((((&raw mut (*(exception)).clients)) as *mut u8)) as *const u8))) == (((len) as u64))))) {
                { let __lp = ((&raw mut (*(exception)).pending)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Pending: %d\n\0".as_ptr()) as *const u8), ((b"add_client_to_exception_list\0".as_ptr()) as *const u8), (557 as i32), (*(exception)).pending);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Pending: %d\n\0".as_ptr()) as *const u8), ((b"add_client_to_exception_list\0".as_ptr()) as *const u8), (557 as i32), (*(exception)).pending);
                        }
                    }
                }
                if (((*(exception)).pending) < ((0 as i32))) {
                    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_pm_90();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                    (*(exception)).pending = (0 as i32);
                    mutex_unlock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
                    return ((1 as i32)).wrapping_neg();
                }
                { let __lp = ((((((&raw mut (*(exception)).bitmask)) as *mut u32)).wrapping_offset((ipahal_get_ep_reg_idx(hdl)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (ipahal_get_ep_bit(hdl))); *__lp = __nv; __nv };
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d %s added to exception list\n\0".as_ptr()) as *const u8), ((b"add_client_to_exception_list\0".as_ptr()) as *const u8), (570 as i32), (((&raw mut (*((*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((hdl) as isize)))).name)) as *mut u8));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d %s added to exception list\n\0".as_ptr()) as *const u8), ((b"add_client_to_exception_list\0".as_ptr()) as *const u8), (570 as i32), (((&raw mut (*((*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((hdl) as isize)))).name)) as *mut u8));
            }
        }
    }
    mutex_unlock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 583
unsafe extern "C" fn remove_client_from_exception_list(mut hdl: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut exception: *mut ipa_pm_exception_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_exception_list);
    let mut idx: i32 = 0 as i32;
    let mut ep_bit: u32 = 0 as u32;
    idx = ((ipahal_get_ep_reg_idx(hdl)) as i32);
    ep_bit = ipahal_get_ep_bit(hdl);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*(ipa_pm_ctx)).clk_scaling).exception_size))) { break '__kf_loop_1; }
            exception = (((((((&raw mut ((*(ipa_pm_ctx)).clk_scaling).exception_list)) as *mut ipa_pm_exception_list)).wrapping_offset((i) as isize))) as *mut ipa_pm_exception_list);
            if ((((*((((&raw mut (*(exception)).bitmask)) as *mut u32)).wrapping_offset((idx) as isize))) & (ep_bit))) != 0 {
                { let __lp = ((&raw mut (*(exception)).pending)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Pending: %d\n\0".as_ptr()) as *const u8), ((b"remove_client_from_exception_list\0".as_ptr()) as *const u8), (597 as i32), (*(exception)).pending);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Pending: %d\n\0".as_ptr()) as *const u8), ((b"remove_client_from_exception_list\0".as_ptr()) as *const u8), (597 as i32), (*(exception)).pending);
                        }
                    }
                }
                { let __lp = ((((((&raw mut (*(exception)).bitmask)) as *mut u32)).wrapping_offset((idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(ep_bit)))); *__lp = __nv; __nv };
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Client %d removed from exception list\n\0".as_ptr()) as *const u8), ((b"remove_client_from_exception_list\0".as_ptr()) as *const u8), (601 as i32), hdl);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Client %d removed from exception list\n\0".as_ptr()) as *const u8), ((b"remove_client_from_exception_list\0".as_ptr()) as *const u8), (601 as i32), hdl);
            }
        }
    }
    return (0 as i32);
}

// source line 612
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_init(mut params: *mut ipa_pm_init_params) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut clk_scaling: *mut clk_scaling_db = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk_scaling_db);
    let mut mini_dump: *mut ipa_minidump_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_minidump_data);
    if ((params) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_init_params))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d Invalid Params\n\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (621 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Invalid Params\n\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (621 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Invalid Params\n\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (621 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(params)).threshold_size) <= ((0 as i32)))) || ((((*(params)).threshold_size) > ((5 as i32))))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d Invalid threshold size\n\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (627 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Invalid threshold size\n\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (627 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Invalid threshold size\n\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (627 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(params)).exception_size) < ((0 as i32)))) || ((((*(params)).exception_size) > ((5 as i32))))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d Invalid exception size\n\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (633 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Invalid exception size\n\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (633 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Invalid exception size\n\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (633 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d IPA PM initialization started\n\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (637 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d IPA PM initialization started\n\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (637 as i32));
            }
        }
    }
    if ((ipa_pm_ctx) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_ctx))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d Already initialized\n\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (640 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Already initialized\n\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (640 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Already initialized\n\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (640 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    ipa_pm_ctx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1192u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1192u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_pm_ctx);
    if (!(!(ipa_pm_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d :kzalloc err.\n\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (647 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d :kzalloc err.\n\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (647 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d :kzalloc err.\n\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (647 as i32));
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    (*(ipa_pm_ctx)).wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"ipa_pm_activate\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"ipa_pm_activate\0".as_ptr()) as *mut u8));
}
_res } };
    if (!(!((*(ipa_pm_ctx)).wq).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d create workqueue failed\n\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (653 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d create workqueue failed\n\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (653 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d create workqueue failed\n\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (653 as i32));
                }
            }
        }
        kfree(((ipa_pm_ctx) as *const core::ffi::c_void));
        ipa_pm_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_ctx);
        return ((12 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex), ((b"&ipa_pm_ctx->client_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    clk_scaling = (((&raw mut (*(ipa_pm_ctx)).clk_scaling)) as *mut clk_scaling_db);
    {
        spinlock_check((((&raw mut (*(clk_scaling)).lock)) as *mut spinlock));
        (*((((&raw mut (*(clk_scaling)).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    (*(clk_scaling)).threshold_size = (*(params)).threshold_size;
    (*(clk_scaling)).exception_size = (*(params)).exception_size;
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(clk_scaling)).work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(clk_scaling)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(clk_scaling)).work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(clk_scaling)).work)) as *mut work_struct))).func = Some(clock_scaling_func);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(params)).threshold_size))) { break '__kf_loop_1; }
            (*((((&raw mut (*(clk_scaling)).default_threshold)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(params)).default_threshold)) as *mut i32)).wrapping_offset((i) as isize));
        }
    }
    (*(clk_scaling)).current_threshold = (((&raw mut (*(clk_scaling)).default_threshold)) as *mut i32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(params)).exception_size))) { break '__kf_loop_2; }
            sized_strscpy((((&raw mut ((*((((&raw mut (*(clk_scaling)).exception_list)) as *mut ipa_pm_exception_list)).wrapping_offset((i) as isize))).clients)) as *mut u8), ((*((((&raw mut (*(params)).exceptions)) as *mut ipa_pm_exception)).wrapping_offset((i) as isize))).usecase, (((64 as i32)) as u64));
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Usecase: %s\n\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (678 as i32), ((*((((&raw mut (*(params)).exceptions)) as *mut ipa_pm_exception)).wrapping_offset((i) as isize))).usecase);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Usecase: %s\n\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (678 as i32), ((*((((&raw mut (*(params)).exceptions)) as *mut ipa_pm_exception)).wrapping_offset((i) as isize))).usecase);
                    }
                }
            }
            {
                j = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) < ((64 as i32)))) && (((((*((((&raw mut ((*((((&raw mut (*(clk_scaling)).exception_list)) as *mut ipa_pm_exception_list)).wrapping_offset((i) as isize))).clients)) as *mut u8)).wrapping_offset((j) as isize))) as i32)) != 0))) { break '__kf_loop_3; }
                    if (((((*((((&raw mut ((*((((&raw mut (*(clk_scaling)).exception_list)) as *mut ipa_pm_exception_list)).wrapping_offset((i) as isize))).clients)) as *mut u8)).wrapping_offset((j) as isize))) as i32)) == ((44 as i32))) {
                        { let __lp = ((&raw mut ((*((((&raw mut (*(clk_scaling)).exception_list)) as *mut ipa_pm_exception_list)).wrapping_offset((i) as isize))).pending)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                }
            }
            { let __lp = ((&raw mut ((*((((&raw mut (*(clk_scaling)).exception_list)) as *mut ipa_pm_exception_list)).wrapping_offset((i) as isize))).pending)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Pending: %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (690 as i32), ((*((((&raw mut (*(clk_scaling)).exception_list)) as *mut ipa_pm_exception_list)).wrapping_offset((i) as isize))).pending);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Pending: %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (690 as i32), ((*((((&raw mut (*(clk_scaling)).exception_list)) as *mut ipa_pm_exception_list)).wrapping_offset((i) as isize))).pending);
                    }
                }
            }
            {
                j = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((*(params)).threshold_size))) { break '__kf_loop_4; }
                    (*((((&raw mut ((*((((&raw mut (*(clk_scaling)).exception_list)) as *mut ipa_pm_exception_list)).wrapping_offset((i) as isize))).threshold)) as *mut i32)).wrapping_offset((j) as isize)) = (*((((&raw mut ((*((((&raw mut (*(params)).exceptions)) as *mut ipa_pm_exception)).wrapping_offset((i) as isize))).threshold)) as *mut i32)).wrapping_offset((j) as isize));
                }
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d initialization success\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (699 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d initialization success\0".as_ptr()) as *const u8), ((b"ipa_pm_init\0".as_ptr()) as *const u8), (699 as i32));
            }
        }
    }
    mini_dump = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_minidump_data);
    if ((mini_dump) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_minidump_data))) {
        sized_strscpy((((&raw mut ((*(mini_dump)).data).owner)) as *mut u8), ((b"ipa_pm_ctx\0".as_ptr()) as *const u8), (32 as u64));
        ((*(mini_dump)).data).vaddr = ((ipa_pm_ctx) as u64);
        ((*(mini_dump)).data).size = (((1192u64)) as u32);
        list_add((((&raw mut (*(mini_dump)).entry)) as *mut list_head), (((&raw mut (*(ipa3_ctx)).minidump_list_head)) as *mut list_head));
    }
    return (0 as i32);
}

// source line 715
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_destroy() -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d IPA PM destroy started\n\0".as_ptr()) as *const u8), ((b"ipa_pm_destroy\0".as_ptr()) as *const u8), (717 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d IPA PM destroy started\n\0".as_ptr()) as *const u8), ((b"ipa_pm_destroy\0".as_ptr()) as *const u8), (717 as i32));
            }
        }
    }
    if ((ipa_pm_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_ctx))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d Already destroyed\n\0".as_ptr()) as *const u8), ((b"ipa_pm_destroy\0".as_ptr()) as *const u8), (720 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Already destroyed\n\0".as_ptr()) as *const u8), ((b"ipa_pm_destroy\0".as_ptr()) as *const u8), (720 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Already destroyed\n\0".as_ptr()) as *const u8), ((b"ipa_pm_destroy\0".as_ptr()) as *const u8), (720 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    destroy_workqueue((*(ipa_pm_ctx)).wq);
    kfree(((ipa_pm_ctx) as *const core::ffi::c_void));
    ipa_pm_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_ctx);
    return (0 as i32);
}

// source line 742
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_register(mut params: *mut ipa_pm_register_params, mut hdl: *mut u32) -> i32 {
    let mut client: *mut ipa_pm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client);
    let mut elem: i32 = 0 as i32;
    if ((ipa_pm_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_ctx))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (748 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (748 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (748 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((params) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_register_params)))) || (((hdl) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)))))) || ((((*(params)).name) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8))))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d Invalid Params\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (753 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Invalid Params\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (753 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Invalid Params\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (753 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(params)).group) >= ((((3 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d Invalid group %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (758 as i32), (*(params)).group) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Invalid group %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (758 as i32), (*(params)).group);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Invalid group %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (758 as i32), (*(params)).group);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d IPA PM registering client\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (762 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d IPA PM registering client\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (762 as i32));
            }
        }
    }
    mutex_lock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
    elem = find_next_open_array_element((*(params)).name);
    (*(hdl)) = ((elem) as u32);
    if ((((elem) < ((0 as i32)))) || (((elem) > ((36 as i32))))) {
        mutex_unlock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d client already registered or full array elem=%d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (771 as i32), elem) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d client already registered or full array elem=%d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (771 as i32), elem);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d client already registered or full array elem=%d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (771 as i32), elem);
                }
            }
        }
        return elem;
    }
    (*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset(((*(hdl))) as isize)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((264u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((264u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_pm_client);
    if (!(!((*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset(((*(hdl))) as isize))).is_null())) {
        mutex_unlock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d :kzalloc err.\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (779 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d :kzalloc err.\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (779 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d :kzalloc err.\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (779 as i32));
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
    client = (*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset(((*(hdl))) as isize));
    {
        spinlock_check((((&raw mut (*(client)).state_lock)) as *mut spinlock));
        (*((((&raw mut (*(client)).state_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut (*(client)).deactivate_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut (*(client)).deactivate_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(client)).deactivate_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (*(client)).deactivate_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(delayed_deferred_deactivate_work_func);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut (*(client)).deactivate_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(client)).activate_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(client)).activate_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(client)).activate_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(client)).activate_work)) as *mut work_struct))).func = Some(activate_work_func);
        }
    }
    sized_strscpy((((&raw mut (*(client)).name)) as *mut u8), (*(params)).name, (((64 as i32)) as u64));
    (*(client)).callback = (*(params)).callback;
    (*(client)).callback_params = (*(params)).user_data;
    (*(client)).group = (((*(params)).group) as i32);
    (*(client)).hdl = (((*(hdl))) as i32);
    (*(client)).skip_clk_vote = (*(params)).skip_clk_vote;
    (*(client)).wlock = wakeup_source_register((core::ptr::null_mut::<core::ffi::c_void>() as *mut device), (((((&raw mut (*(client)).name)) as *mut u8)) as *const u8));
    if (!(!((*(client)).wlock).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d IPA wakeup source register failed %s\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (803 as i32), (((&raw mut (*(client)).name)) as *mut u8)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d IPA wakeup source register failed %s\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (803 as i32), (((&raw mut (*(client)).name)) as *mut u8));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d IPA wakeup source register failed %s\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (803 as i32), (((&raw mut (*(client)).name)) as *mut u8));
                }
            }
        }
        ipa_pm_deregister((*(hdl)));
        return ((12 as i32)).wrapping_neg();
    }
    init_completion((((&raw mut (*(client)).complete)) as *mut completion));
    if (add_client_to_exception_list((*(hdl)))) != 0 {
        ipa_pm_deregister((*(hdl)));
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d Fail to add client to exception_list\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (813 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Fail to add client to exception_list\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (813 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Fail to add client to exception_list\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (813 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d IPA PM client registered with handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (817 as i32), (*(hdl)));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d IPA PM client registered with handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_register\0".as_ptr()) as *const u8), (817 as i32), (*(hdl)));
            }
        }
    }
    return (0 as i32);
}

// source line 828
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_deregister(mut hdl: u32) -> i32 {
    let mut client: *mut ipa_pm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client);
    let mut i: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    if ((ipa_pm_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_ctx))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deregister\0".as_ptr()) as *const u8), (835 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deregister\0".as_ptr()) as *const u8), (835 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deregister\0".as_ptr()) as *const u8), (835 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((hdl) >= ((((36 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d Invalid Param\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deregister\0".as_ptr()) as *const u8), (840 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Invalid Param\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deregister\0".as_ptr()) as *const u8), (840 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Invalid Param\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deregister\0".as_ptr()) as *const u8), (840 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((hdl) as isize))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d Client is Null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deregister\0".as_ptr()) as *const u8), (845 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Client is Null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deregister\0".as_ptr()) as *const u8), (845 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Client is Null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deregister\0".as_ptr()) as *const u8), (845 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d IPA PM deregistering client\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deregister\0".as_ptr()) as *const u8), (849 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d IPA PM deregistering client\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deregister\0".as_ptr()) as *const u8), (849 as i32));
            }
        }
    }
    client = (*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((hdl) as isize));
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(client)).state_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (((((*(client)).state) == ((((2 as i32)) as u32)))) || ((((*(client)).state) == ((((1 as i32)) as u32))))) {
        spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
        wait_for_completion((((&raw mut (*(client)).complete)) as *mut completion));
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(client)).state_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
    }
    if (((((((((*(client)).state) == ((((3 as i32)) as u32)))) || ((((*(client)).state) == ((((4 as i32)) as u32)))))) || ((((*(client)).state) == ((((5 as i32)) as u32)))))) || ((((*(client)).state) == ((((6 as i32)) as u32))))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Activated clients cannot be deregistered\0".as_ptr()) as *const u8), ((b"ipa_pm_deregister\0".as_ptr()) as *const u8), (860 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Activated clients cannot be deregistered\0".as_ptr()) as *const u8), ((b"ipa_pm_deregister\0".as_ptr()) as *const u8), (860 as i32));
                }
            }
        }
        spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
        return ((1 as i32)).wrapping_neg();
    }
    spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
    mutex_lock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (ipa3_get_max_num_pipes()))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(ipa_pm_ctx)).clients_by_pipe)) as *mut *mut ipa_pm_client)).wrapping_offset((i) as isize))) == ((*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((hdl) as isize)))) {
                (*((((&raw mut (*(ipa_pm_ctx)).clients_by_pipe)) as *mut *mut ipa_pm_client)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client);
            }
        }
    }
    wakeup_source_unregister((*(client)).wlock);
    kfree(((client) as *const core::ffi::c_void));
    (*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((hdl) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client);
    remove_client_from_exception_list(hdl);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d IPA PM client %d deregistered\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deregister\0".as_ptr()) as *const u8), (878 as i32), hdl);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d IPA PM client %d deregistered\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deregister\0".as_ptr()) as *const u8), (878 as i32), hdl);
            }
        }
    }
    mutex_unlock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 894
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_associate_ipa_cons_to_client(mut hdl: u32, mut consumer: u32) -> i32 {
    let mut idx: i32 = 0 as i32;
    if ((ipa_pm_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_ctx))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_associate_ipa_cons_to_client\0".as_ptr()) as *const u8), (899 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_associate_ipa_cons_to_client\0".as_ptr()) as *const u8), (899 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_associate_ipa_cons_to_client\0".as_ptr()) as *const u8), (899 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((hdl) >= ((((36 as i32)) as u32)))) || (((consumer) < ((0 as u32)))))) || (((consumer) >= ((((134 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_pm_associate_ipa_cons_to_client\0".as_ptr()) as *const u8), (905 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_pm_associate_ipa_cons_to_client\0".as_ptr()) as *const u8), (905 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_pm_associate_ipa_cons_to_client\0".as_ptr()) as *const u8), (905 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
    if (((*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((hdl) as isize))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client))) {
        mutex_unlock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d Client is NULL\n\0".as_ptr()) as *const u8), ((b"ipa_pm_associate_ipa_cons_to_client\0".as_ptr()) as *const u8), (912 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Client is NULL\n\0".as_ptr()) as *const u8), ((b"ipa_pm_associate_ipa_cons_to_client\0".as_ptr()) as *const u8), (912 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Client is NULL\n\0".as_ptr()) as *const u8), ((b"ipa_pm_associate_ipa_cons_to_client\0".as_ptr()) as *const u8), (912 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    idx = ipa_get_ep_mapping(consumer);
    if ((idx) < ((0 as i32))) {
        mutex_unlock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Pipe is not used\n\0".as_ptr()) as *const u8), ((b"ipa_pm_associate_ipa_cons_to_client\0".as_ptr()) as *const u8), (920 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Pipe is not used\n\0".as_ptr()) as *const u8), ((b"ipa_pm_associate_ipa_cons_to_client\0".as_ptr()) as *const u8), (920 as i32));
                }
            }
        }
        return (0 as i32);
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Mapping pipe %d to client %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_associate_ipa_cons_to_client\0".as_ptr()) as *const u8), (924 as i32), idx, hdl);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Mapping pipe %d to client %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_associate_ipa_cons_to_client\0".as_ptr()) as *const u8), (924 as i32), idx, hdl);
            }
        }
    }
    if (((*((((&raw mut (*(ipa_pm_ctx)).clients_by_pipe)) as *mut *mut ipa_pm_client)).wrapping_offset((idx) as isize))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client))) {
        mutex_unlock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d Pipe is already mapped\n\0".as_ptr()) as *const u8), ((b"ipa_pm_associate_ipa_cons_to_client\0".as_ptr()) as *const u8), (928 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Pipe is already mapped\n\0".as_ptr()) as *const u8), ((b"ipa_pm_associate_ipa_cons_to_client\0".as_ptr()) as *const u8), (928 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Pipe is already mapped\n\0".as_ptr()) as *const u8), ((b"ipa_pm_associate_ipa_cons_to_client\0".as_ptr()) as *const u8), (928 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    (*((((&raw mut (*(ipa_pm_ctx)).clients_by_pipe)) as *mut *mut ipa_pm_client)).wrapping_offset((idx) as isize)) = (*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((hdl) as isize));
    mutex_unlock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Pipe %d is mapped to client %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_associate_ipa_cons_to_client\0".as_ptr()) as *const u8), (934 as i32), idx, hdl);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Pipe %d is mapped to client %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_associate_ipa_cons_to_client\0".as_ptr()) as *const u8), (934 as i32), idx, hdl);
            }
        }
    }
    return (0 as i32);
}

// source line 940
unsafe extern "C" fn ipa_pm_activate_helper(mut client: *mut ipa_pm_client, mut sync: bool) -> i32 {
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut result: i32 = (0 as i32);
    let mut flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(client)).state_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Client[%d] %s: %s\n\0".as_ptr()) as *const u8), ((b"ipa_pm_activate_helper\0".as_ptr()) as *const u8), (947 as i32), (*(client)).hdl, (((&raw mut (*(client)).name)) as *mut u8), (*((((&raw mut (client_state_to_str))) as *mut *const u8)).wrapping_offset(((*(client)).state) as isize)));
            }
        }
    }
    if (((((*(client)).state) == ((((2 as i32)) as u32)))) || ((((*(client)).state) == ((((1 as i32)) as u32))))) {
        if sync {
            spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
            wait_for_completion((((&raw mut (*(client)).complete)) as *mut completion));
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(client)).state_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
        } else {
            (*(client)).state = (((2 as i32)) as u32);
            spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
            return ((115 as i32)).wrapping_neg();
        }
    }
    let __kf_sw_s_1: usize = match (((*(client)).state) as i128) {
        6 => 0,
        4 => 1,
        3 => 2,
        5 => 3,
        0 => 4,
        _ => 5,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 1 {
            (*(client)).state = (((5 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 3 {
            spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
            return (0 as i32);
        }
        if __kf_sw_s_1 <= 4 {
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 5 {
            {
                { {
}
_printk(((b"\x013ipa_pm %s:%d Invalid State\n\0".as_ptr()) as *const u8), ((b"ipa_pm_activate_helper\0".as_ptr()) as *const u8), (975 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Invalid State\n\0".as_ptr()) as *const u8), ((b"ipa_pm_activate_helper\0".as_ptr()) as *const u8), (975 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Invalid State\n\0".as_ptr()) as *const u8), ((b"ipa_pm_activate_helper\0".as_ptr()) as *const u8), (975 as i32));
                    }
                }
            }
            spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
            return ((1 as i32)).wrapping_neg();
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Client[%d] %s: %s\n\0".as_ptr()) as *const u8), ((b"ipa_pm_activate_helper\0".as_ptr()) as *const u8), (979 as i32), (*(client)).hdl, (((&raw mut (*(client)).name)) as *mut u8), (*((((&raw mut (client_state_to_str))) as *mut *const u8)).wrapping_offset(((*(client)).state) as isize)));
            }
        }
    }
    (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_pm.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_pm.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_pm.c\0".as_ptr()) as *mut u8) });
    (log_info).line = (981 as i32);
    (log_info).r#type = (((3 as i32)) as u32);
    (log_info).id_string = (((((&raw mut (*(client)).name)) as *mut u8)) as *const u8);
    if (!((*(client)).skip_clk_vote)) {
        if sync {
            (*(client)).state = (((2 as i32)) as u32);
            spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
            {
                let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_pm.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_pm.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_pm.c\0".as_ptr()) as *mut u8) });
                (log_info).line = (986 as i32);
                (log_info).r#type = (((3 as i32)) as u32);
                (log_info).id_string = (((((&raw mut (*(client)).name)) as *mut u8)) as *const u8);
                ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
            }
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(client)).state_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
        } else {
            result = ipa3_inc_client_enable_clks_no_block((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
    }
    if ((result) == ((0 as i32))) {
        (*(client)).state = (((3 as i32)) as u32);
        if (((*(client)).group) == ((1 as i32))) {
            __pm_stay_awake((*(client)).wlock);
        }
        spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
        activate_client((((*(client)).hdl) as u32));
        if sync {
            do_clk_scaling();
        } else {
            queue_work((*(ipa_pm_ctx)).wq, (((&raw mut ((*(ipa_pm_ctx)).clk_scaling).work)) as *mut work_struct));
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Client[%d] %s: %s\n\0".as_ptr()) as *const u8), ((b"ipa_pm_activate_helper\0".as_ptr()) as *const u8), (1005 as i32), (*(client)).hdl, (((&raw mut (*(client)).name)) as *mut u8), (*((((&raw mut (client_state_to_str))) as *mut *const u8)).wrapping_offset(((*(client)).state) as isize)));
                }
            }
        }
        return (0 as i32);
    }
    (*(client)).state = (((2 as i32)) as u32);
    reinit_completion((((&raw mut (*(client)).complete)) as *mut completion));
    queue_work((*(ipa_pm_ctx)).wq, (((&raw mut (*(client)).activate_work)) as *mut work_struct));
    spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Client[%d] %s: %s\n\0".as_ptr()) as *const u8), ((b"ipa_pm_activate_helper\0".as_ptr()) as *const u8), (1013 as i32), (*(client)).hdl, (((&raw mut (*(client)).name)) as *mut u8), (*((((&raw mut (client_state_to_str))) as *mut *const u8)).wrapping_offset(((*(client)).state) as isize)));
            }
        }
    }
    return ((115 as i32)).wrapping_neg();
}

// source line 1025
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_activate(mut hdl: u32) -> i32 {
    if ((ipa_pm_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_ctx))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_activate\0".as_ptr()) as *const u8), (1028 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_activate\0".as_ptr()) as *const u8), (1028 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_activate\0".as_ptr()) as *const u8), (1028 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((hdl) >= ((((36 as i32)) as u32)))) || ((((*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((hdl) as isize))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client))))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d Invalid Param\n\0".as_ptr()) as *const u8), ((b"ipa_pm_activate\0".as_ptr()) as *const u8), (1033 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Invalid Param\n\0".as_ptr()) as *const u8), ((b"ipa_pm_activate\0".as_ptr()) as *const u8), (1033 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Invalid Param\n\0".as_ptr()) as *const u8), ((b"ipa_pm_activate\0".as_ptr()) as *const u8), (1033 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return ipa_pm_activate_helper((*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((hdl) as isize)), ((0 as i32)) != 0);
}

// source line 1048
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_activate_sync(mut hdl: u32) -> i32 {
    if ((ipa_pm_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_ctx))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_activate_sync\0".as_ptr()) as *const u8), (1051 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_activate_sync\0".as_ptr()) as *const u8), (1051 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_activate_sync\0".as_ptr()) as *const u8), (1051 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((hdl) >= ((((36 as i32)) as u32)))) || ((((*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((hdl) as isize))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client))))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d Invalid Param\n\0".as_ptr()) as *const u8), ((b"ipa_pm_activate_sync\0".as_ptr()) as *const u8), (1056 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Invalid Param\n\0".as_ptr()) as *const u8), ((b"ipa_pm_activate_sync\0".as_ptr()) as *const u8), (1056 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Invalid Param\n\0".as_ptr()) as *const u8), ((b"ipa_pm_activate_sync\0".as_ptr()) as *const u8), (1056 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return ipa_pm_activate_helper((*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((hdl) as isize)), ((1 as i32)) != 0);
}

// source line 1071
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_deferred_deactivate(mut hdl: u32) -> i32 {
    let mut client: *mut ipa_pm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client);
    let mut flags: u64 = 0 as u64;
    let mut delay: u64 = 0 as u64;
    if ((ipa_pm_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_ctx))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deferred_deactivate\0".as_ptr()) as *const u8), (1078 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deferred_deactivate\0".as_ptr()) as *const u8), (1078 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deferred_deactivate\0".as_ptr()) as *const u8), (1078 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((hdl) >= ((((36 as i32)) as u32)))) || ((((*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((hdl) as isize))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client))))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d Invalid Param\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deferred_deactivate\0".as_ptr()) as *const u8), (1083 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Invalid Param\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deferred_deactivate\0".as_ptr()) as *const u8), (1083 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Invalid Param\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deferred_deactivate\0".as_ptr()) as *const u8), (1083 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    client = (*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((hdl) as isize));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Client[%d] %s: %s\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deferred_deactivate\0".as_ptr()) as *const u8), (1088 as i32), hdl, (((&raw mut (*(client)).name)) as *mut u8), (*((((&raw mut (client_state_to_str))) as *mut *const u8)).wrapping_offset(((*(client)).state) as isize)));
            }
        }
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(client)).state_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    let __kf_sw_s_1: usize = match (((*(client)).state) as i128) {
        2 => 0,
        0 => 1,
        3 => 2,
        5 => 3,
        4 => 4,
        1 => 5,
        6 => 6,
        7 => 7,
        _ => 8,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            (*(client)).state = (((1 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 1 {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Client[%d] %s: %s\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deferred_deactivate\0".as_ptr()) as *const u8), (1096 as i32), hdl, (((&raw mut (*(client)).name)) as *mut u8), (*((((&raw mut (client_state_to_str))) as *mut *const u8)).wrapping_offset(((*(client)).state) as isize)));
                    }
                }
            }
            spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
            return (0 as i32);
        }
        if __kf_sw_s_1 <= 2 {
            delay = (((100 as i32)) as u64);
            if (((((*(ipa3_ctx)).ipa3_hw_mode) == ((((1 as i32)) as u32)))) || ((((*(ipa3_ctx)).ipa3_hw_mode) == ((((3 as i32)) as u32))))) {
                { let __old = delay; let __nv = __old.wrapping_mul((((5 as i32)) as u64)); delay = __nv; __nv };
            }
            (*(client)).state = (((4 as i32)) as u32);
            queue_delayed_work((*(ipa_pm_ctx)).wq, (((&raw mut (*(client)).deactivate_work)) as *mut delayed_work), msecs_to_jiffies(((delay) as u32)));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 4 {
            (*(client)).state = (((6 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 6 {
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 8 {
            {
                { {
}
_printk(((b"\x013ipa_pm %s:%d Bad State\0".as_ptr()) as *const u8), ((b"ipa_pm_deferred_deactivate\0".as_ptr()) as *const u8), (1121 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Bad State\0".as_ptr()) as *const u8), ((b"ipa_pm_deferred_deactivate\0".as_ptr()) as *const u8), (1121 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Bad State\0".as_ptr()) as *const u8), ((b"ipa_pm_deferred_deactivate\0".as_ptr()) as *const u8), (1121 as i32));
                    }
                }
            }
            spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
            return ((22 as i32)).wrapping_neg();
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Client[%d] %s: %s\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deferred_deactivate\0".as_ptr()) as *const u8), (1125 as i32), hdl, (((&raw mut (*(client)).name)) as *mut u8), (*((((&raw mut (client_state_to_str))) as *mut *const u8)).wrapping_offset(((*(client)).state) as isize)));
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
    return (0 as i32);
}

// source line 1138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_deactivate_all_deferred() -> i32 {
    let mut i: i32 = 0 as i32;
    let mut run_algorithm: bool = ((0 as i32)) != 0;
    let mut client: *mut ipa_pm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client);
    let mut flags: u64 = 0 as u64;
    if ((ipa_pm_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_ctx))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deactivate_all_deferred\0".as_ptr()) as *const u8), (1146 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deactivate_all_deferred\0".as_ptr()) as *const u8), (1146 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deactivate_all_deferred\0".as_ptr()) as *const u8), (1146 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((36 as i32)))) { break '__kf_loop_1; }
            client = (*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((i) as isize));
            if ((client) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client))) {
                continue '__kf_loop_1;
            }
            cancel_delayed_work_sync((((&raw mut (*(client)).deactivate_work)) as *mut delayed_work));
            if (((((*(client)).state) == ((((2 as i32)) as u32)))) || ((((*(client)).state) == ((((1 as i32)) as u32))))) {
                wait_for_completion((((&raw mut (*(client)).complete)) as *mut completion));
                continue '__kf_loop_1;
            }
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(client)).state_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Client[%d] %s: %s\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deactivate_all_deferred\0".as_ptr()) as *const u8), (1164 as i32), (*(client)).hdl, (((&raw mut (*(client)).name)) as *mut u8), (*((((&raw mut (client_state_to_str))) as *mut *const u8)).wrapping_offset(((*(client)).state) as isize)));
                    }
                }
            }
            if (((*(client)).state) == ((((5 as i32)) as u32))) {
                (*(client)).state = (((3 as i32)) as u32);
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Client[%d] %s: %s\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deactivate_all_deferred\0".as_ptr()) as *const u8), (1169 as i32), (*(client)).hdl, (((&raw mut (*(client)).name)) as *mut u8), (*((((&raw mut (client_state_to_str))) as *mut *const u8)).wrapping_offset(((*(client)).state) as isize)));
                        }
                    }
                }
                spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
            } else {
                if (((((*(client)).state) == ((((4 as i32)) as u32)))) || ((((*(client)).state) == ((((6 as i32)) as u32))))) {
                    run_algorithm = ((1 as i32)) != 0;
                    (*(client)).state = (0 as u32);
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Client[%d] %s: %s\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deactivate_all_deferred\0".as_ptr()) as *const u8), (1178 as i32), (*(client)).hdl, (((&raw mut (*(client)).name)) as *mut u8), (*((((&raw mut (client_state_to_str))) as *mut *const u8)).wrapping_offset(((*(client)).state) as isize)));
                            }
                        }
                    }
                    spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
                    if (!((*(client)).skip_clk_vote)) {
                        {
                            let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_pm.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_pm.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_pm.c\0".as_ptr()) as *mut u8) });
                            (log_info).line = (1181 as i32);
                            (log_info).r#type = (((3 as i32)) as u32);
                            (log_info).id_string = (((((&raw mut (*(client)).name)) as *mut u8)) as *const u8);
                            ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                        }
                        if (((*(client)).group) == ((1 as i32))) {
                            __pm_relax((*(client)).wlock);
                        }
                    }
                    deactivate_client((((*(client)).hdl) as u32));
                } else {
                    spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
                }
            }
        }
    }
    if run_algorithm {
        do_clk_scaling();
    }
    return (0 as i32);
}

// source line 1203
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_deactivate_sync(mut hdl: u32) -> i32 {
    let mut client: *mut ipa_pm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client);
    let mut flags: u64 = 0 as u64;
    if ((ipa_pm_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_ctx))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deactivate_sync\0".as_ptr()) as *const u8), (1209 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deactivate_sync\0".as_ptr()) as *const u8), (1209 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deactivate_sync\0".as_ptr()) as *const u8), (1209 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((hdl) >= ((((36 as i32)) as u32)))) || ((((*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((hdl) as isize))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client))))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d Invalid Param\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deactivate_sync\0".as_ptr()) as *const u8), (1214 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Invalid Param\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deactivate_sync\0".as_ptr()) as *const u8), (1214 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Invalid Param\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deactivate_sync\0".as_ptr()) as *const u8), (1214 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    client = (*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((hdl) as isize));
    cancel_delayed_work_sync((((&raw mut (*(client)).deactivate_work)) as *mut delayed_work));
    if (((((*(client)).state) == ((((2 as i32)) as u32)))) || ((((*(client)).state) == ((((1 as i32)) as u32))))) {
        wait_for_completion((((&raw mut (*(client)).complete)) as *mut completion));
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(client)).state_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Client[%d] %s: %s\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deactivate_sync\0".as_ptr()) as *const u8), (1225 as i32), hdl, (((&raw mut (*(client)).name)) as *mut u8), (*((((&raw mut (client_state_to_str))) as *mut *const u8)).wrapping_offset(((*(client)).state) as isize)));
            }
        }
    }
    if (((*(client)).state) == ((0 as u32))) {
        spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
        return (0 as i32);
    }
    spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
    if (!((*(client)).skip_clk_vote)) {
        {
            let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_pm.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_pm.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_pm.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (1236 as i32);
            (log_info).r#type = (((3 as i32)) as u32);
            (log_info).id_string = (((((&raw mut (*(client)).name)) as *mut u8)) as *const u8);
            ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        if (((*(client)).group) == ((1 as i32))) {
            __pm_relax((*(client)).wlock);
        }
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(client)).state_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    (*(client)).state = (0 as u32);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Client[%d] %s: %s\n\0".as_ptr()) as *const u8), ((b"ipa_pm_deactivate_sync\0".as_ptr()) as *const u8), (1243 as i32), hdl, (((&raw mut (*(client)).name)) as *mut u8), (*((((&raw mut (client_state_to_str))) as *mut *const u8)).wrapping_offset(((*(client)).state) as isize)));
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
    cancel_delayed_work_sync((((&raw mut (*(client)).deactivate_work)) as *mut delayed_work));
    deactivate_client(hdl);
    do_clk_scaling();
    return (0 as i32);
}

// source line 1261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_handle_suspend(mut pipe_bitmask: u32, mut pipe_arr_idx: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut client: *mut ipa_pm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client);
    let mut client_notified: [bool; 36] = { let mut __init: [bool; 36] = core::mem::zeroed();
__init[0] = ((0 as i32)) != 0;
__init };
    let mut pipe_add: u32 = 0 as u32;
    let mut max_pipes: u32 = 0 as u32;
    let mut r#type: u32 = 0 as u32;
    if ((ipa_pm_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_ctx))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_handle_suspend\0".as_ptr()) as *const u8), (1271 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_handle_suspend\0".as_ptr()) as *const u8), (1271 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_handle_suspend\0".as_ptr()) as *const u8), (1271 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d bitmask: %d\0".as_ptr()) as *const u8), ((b"ipa_pm_handle_suspend\0".as_ptr()) as *const u8), (1275 as i32), pipe_bitmask);
            }
        }
    }
    if ((pipe_bitmask) == ((0 as u32))) {
        return (0 as i32);
    }
    pipe_add = ((pipe_arr_idx).wrapping_mul((((32 as i32)) as u32)));
    max_pipes = ipa3_get_max_num_pipes();
    mutex_lock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) < ((32 as i32)))) && (((((((i) as u32)).wrapping_add(pipe_add))) < (max_pipes))))) { break '__kf_loop_1; }
            if (((pipe_bitmask) & ((((((1 as i32)) << ((i) as u32))) as u32)))) != 0 {
                r#type = ipa3_get_client_by_pipe(((((((i) as u32)).wrapping_add(pipe_add))) as i32));
                {
                    { {
}
_printk(((b"\x013ipa_pm %s:%d Client %s woke up the system\n\0".as_ptr()) as *const u8), ((b"ipa_pm_handle_suspend\0".as_ptr()) as *const u8), (1287 as i32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((r#type) as isize))) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Client %s woke up the system\n\0".as_ptr()) as *const u8), ((b"ipa_pm_handle_suspend\0".as_ptr()) as *const u8), (1287 as i32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((r#type) as isize)));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Client %s woke up the system\n\0".as_ptr()) as *const u8), ((b"ipa_pm_handle_suspend\0".as_ptr()) as *const u8), (1287 as i32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((r#type) as isize)));
                        }
                    }
                }
                client = (*((((&raw mut (*(ipa_pm_ctx)).clients_by_pipe)) as *mut *mut ipa_pm_client)).wrapping_offset((((((i) as u32)).wrapping_add(pipe_add))) as isize));
                if ((!(client).is_null()) && ((!((*((((&raw mut (client_notified))) as *mut bool)).wrapping_offset(((*(client)).hdl) as isize)))))) {
                    if ((*(client)).callback).is_some() {
                        (((*(client)).callback).unwrap_unchecked())((*(client)).callback_params, (((1 as i32)) as u32));
                        (*((((&raw mut (client_notified))) as *mut bool)).wrapping_offset(((*(client)).hdl) as isize)) = ((1 as i32)) != 0;
                    }
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 1310
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_set_throughput(mut hdl: u32, mut throughput: i32) -> i32 {
    let mut client: *mut ipa_pm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client);
    let mut flags: u64 = 0 as u64;
    let mut run_scaling: bool = false;
    if ((ipa_pm_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_ctx))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_set_throughput\0".as_ptr()) as *const u8), (1317 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_set_throughput\0".as_ptr()) as *const u8), (1317 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d PM_ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa_pm_set_throughput\0".as_ptr()) as *const u8), (1317 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
    if ((((((((hdl) == ((0 as u32)))) || (((hdl) >= ((((36 as i32)) as u32)))))) || ((((*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((hdl) as isize))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client)))))) || (((throughput) < ((0 as i32))))) {
        {
            { {
}
_printk(((b"\x013ipa_pm %s:%d Invalid Params\n\0".as_ptr()) as *const u8), ((b"ipa_pm_set_throughput\0".as_ptr()) as *const u8), (1324 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Invalid Params\n\0".as_ptr()) as *const u8), ((b"ipa_pm_set_throughput\0".as_ptr()) as *const u8), (1324 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Invalid Params\n\0".as_ptr()) as *const u8), ((b"ipa_pm_set_throughput\0".as_ptr()) as *const u8), (1324 as i32));
                }
            }
        }
        mutex_unlock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    client = (*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((hdl) as isize));
    if (((*(client)).group) == ((0 as i32))) {
        (*(client)).throughput = throughput;
    } else {
        (*((((&raw mut (*(ipa_pm_ctx)).group_tput)) as *mut i32)).wrapping_offset(((*(client)).group) as isize)) = throughput;
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(client)).state_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    run_scaling = (((((((((((*(client)).state) == ((((3 as i32)) as u32)))) || ((((*(client)).state) == ((((4 as i32)) as u32)))))) || ((((*(client)).state) == ((((5 as i32)) as u32)))))) || ((((*(client)).state) == ((((6 as i32)) as u32)))))) || ((((*(client)).group) != ((0 as i32)))));
    spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
    mutex_unlock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
    if run_scaling {
        do_clk_scaling();
    }
    return (0 as i32);
}

// source line 1355
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_set_clock_index(mut index: i32) {
    if ((!(ipa_pm_ctx).is_null()) && (((index) >= ((0 as i32))))) {
        ((*(ipa_pm_ctx)).clk_scaling).cur_vote = index;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_pm %s:%d Setting pm clock vote to %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_set_clock_index\0".as_ptr()) as *const u8), (1360 as i32), index);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_pm %s:%d Setting pm clock vote to %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_set_clock_index\0".as_ptr()) as *const u8), (1360 as i32), index);
            }
        }
    }
}

// source line 1372
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_stat(mut buf: *mut u8, mut size: i32) -> i32 {
    let mut client: *mut ipa_pm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client);
    let mut clk: *mut clk_scaling_db = (((&raw mut (*(ipa_pm_ctx)).clk_scaling)) as *mut clk_scaling_db);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut tput: i32 = 0 as i32;
    let mut cnt: i32 = (0 as i32);
    let mut result: i32 = (0 as i32);
    let mut flags: u64 = 0 as u64;
    if (((!(!(buf).is_null()))) || (((size) < ((0 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
    result = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"\n\nCurrent threshold: [\0".as_ptr()) as *const u8));
    { let __old = cnt; let __nv = __old.wrapping_add(result); cnt = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(clk)).threshold_size))) { break '__kf_loop_1; }
            result = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"%d, \0".as_ptr()) as *const u8), (*((*(clk)).current_threshold).wrapping_offset((i) as isize)));
            { let __old = cnt; let __nv = __old.wrapping_add(result); cnt = __nv; __nv };
        }
    }
    result = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"\x08\x08]\n\0".as_ptr()) as *const u8));
    { let __old = cnt; let __nv = __old.wrapping_add(result); cnt = __nv; __nv };
    result = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"Aggregated tput: %d, Cur vote: %d\0".as_ptr()) as *const u8), (*(ipa_pm_ctx)).aggregated_tput, (*(clk)).cur_vote);
    { let __old = cnt; let __nv = __old.wrapping_add(result); cnt = __nv; __nv };
    result = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"\n\nRegistered Clients:\n\0".as_ptr()) as *const u8));
    { let __old = cnt; let __nv = __old.wrapping_add(result); cnt = __nv; __nv };
    {
        i = (1 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((36 as i32)))) { break '__kf_loop_2; }
            client = (*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((i) as isize));
            if ((client) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client))) {
                continue '__kf_loop_2;
            }
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(client)).state_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            if (((*(client)).group) == ((0 as i32))) {
                tput = (*(client)).throughput;
            } else {
                tput = (*((((&raw mut (*(ipa_pm_ctx)).group_tput)) as *mut i32)).wrapping_offset(((*(client)).group) as isize));
            }
            result = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"Client[%d]: %s State:%s\nGroup: %s Throughput: %d Pipes: \0".as_ptr()) as *const u8), i, (((&raw mut (*(client)).name)) as *mut u8), (*((((&raw mut (client_state_to_str))) as *mut *const u8)).wrapping_offset(((*(client)).state) as isize)), (*((((&raw mut (ipa_pm_group_to_str))) as *mut *const u8)).wrapping_offset(((*(client)).group) as isize)), tput);
            { let __old = cnt; let __nv = __old.wrapping_add(result); cnt = __nv; __nv };
            {
                j = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (ipa3_get_max_num_pipes()))) { break '__kf_loop_3; }
                    if (((*((((&raw mut (*(ipa_pm_ctx)).clients_by_pipe)) as *mut *mut ipa_pm_client)).wrapping_offset((j) as isize))) == (client)) {
                        result = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"%d, \0".as_ptr()) as *const u8), j);
                        { let __old = cnt; let __nv = __old.wrapping_add(result); cnt = __nv; __nv };
                    }
                }
            }
            result = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"\x08\x08\n\n\0".as_ptr()) as *const u8));
            { let __old = cnt; let __nv = __old.wrapping_add(result); cnt = __nv; __nv };
            spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
        }
    }
    mutex_unlock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
    return cnt;
}

// source line 1449
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_exceptions_stat(mut buf: *mut u8, mut size: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut cnt: i32 = (0 as i32);
    let mut result: i32 = (0 as i32);
    let mut exception: *mut ipa_pm_exception_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_exception_list);
    if (((!(!(buf).is_null()))) || (((size) < ((0 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    result = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"\n\0".as_ptr()) as *const u8));
    { let __old = cnt; let __nv = __old.wrapping_add(result); cnt = __nv; __nv };
    mutex_lock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*(ipa_pm_ctx)).clk_scaling).exception_size))) { break '__kf_loop_1; }
            exception = (((((((&raw mut ((*(ipa_pm_ctx)).clk_scaling).exception_list)) as *mut ipa_pm_exception_list)).wrapping_offset((i) as isize))) as *mut ipa_pm_exception_list);
            if ((exception) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_exception_list))) {
                result = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"Exception %d is NULL\n\n\0".as_ptr()) as *const u8), i);
                { let __old = cnt; let __nv = __old.wrapping_add(result); cnt = __nv; __nv };
                continue '__kf_loop_1;
            }
            result = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"Exception %d: %s\nPending: %d Bitmask: %X %X Threshold: [\0".as_ptr()) as *const u8), i, (((&raw mut (*(exception)).clients)) as *mut u8), (*(exception)).pending, (*((((&raw mut (*(exception)).bitmask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(exception)).bitmask)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
            { let __old = cnt; let __nv = __old.wrapping_add(result); cnt = __nv; __nv };
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (((*(ipa_pm_ctx)).clk_scaling).threshold_size))) { break '__kf_loop_2; }
                    result = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"%d, \0".as_ptr()) as *const u8), (*((((&raw mut (*(exception)).threshold)) as *mut i32)).wrapping_offset((j) as isize)));
                    { let __old = cnt; let __nv = __old.wrapping_add(result); cnt = __nv; __nv };
                }
            }
            result = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"\x08\x08]\n\n\0".as_ptr()) as *const u8));
            { let __old = cnt; let __nv = __old.wrapping_add(result); cnt = __nv; __nv };
        }
    }
    mutex_unlock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
    return cnt;
}

// source line 1488
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_get_scaling_bw_levels(mut clock_stats: *mut ipa_lnx_clock_stats) -> i32 {
    let mut clk: *mut clk_scaling_db = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk_scaling_db);
    if !(ipa_pm_ctx).is_null() {
        clk = (((&raw mut (*(ipa_pm_ctx)).clk_scaling)) as *mut clk_scaling_db);
        if (((*(clk)).threshold_size) >= ((3 as i32))) {
            (*(clock_stats)).scale_thresh_svs = (((*((*(clk)).current_threshold).wrapping_offset(((0 as i32)) as isize))) as u32);
            (*(clock_stats)).scale_thresh_nom = (((*((*(clk)).current_threshold).wrapping_offset(((1 as i32)) as isize))) as u32);
            (*(clock_stats)).scale_thresh_tur = (((*((*(clk)).current_threshold).wrapping_offset(((2 as i32)) as isize))) as u32);
            return (0 as i32);
        } else {
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        return ((22 as i32)).wrapping_neg();
    }
    0 as i32
}

// source line 1503
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_get_aggregated_throughput() -> i32 {
    if !(ipa_pm_ctx).is_null() {
        return (*(ipa_pm_ctx)).aggregated_tput;
    } else {
        return (0 as i32);
    }
    0 as i32
}

// source line 1510
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_get_current_clk_vote() -> i32 {
    if !(ipa_pm_ctx).is_null() {
        return ((*(ipa_pm_ctx)).clk_scaling).cur_vote;
    } else {
        return ((((*(ipa3_ctx)).app_clock_vote).cnt) as i32);
    }
    0 as i32
}

// source line 1519
unsafe extern "C" fn ipa_get_pm_hdl_from_name(mut client_name: *mut u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut lookup: *mut pm_client_name_lookup = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pm_client_name_lookup);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((9 as u64)))) { break '__kf_loop_1; }
            lookup = (((((((&raw mut (client_lookup_table))) as *mut pm_client_name_lookup)).wrapping_offset((i) as isize))) as *mut pm_client_name_lookup);
            if (!((strcmp((((*(lookup)).name) as *const u8), ((client_name) as *const u8))) != 0)) {
                return (*(lookup)).idx_hdl;
            }
        }
    }
    return (((11 as u64)) as i32);
}

// source line 1532
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_get_pm_client_stats_filled(mut pm_stats_ptr: *mut pm_client_stats, mut pm_client_index: i32) -> bool {
    let mut client: *mut ipa_pm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client);
    let mut flags: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    if (((((((!(!(ipa_pm_ctx).is_null()))) || ((!(!(pm_stats_ptr).is_null()))))) || (((pm_client_index) <= ((0 as i32)))))) || (((pm_client_index) >= ((36 as i32))))) {
        return ((0 as i32)) != 0;
    }
    mutex_lock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
    client = (*((((&raw mut (*(ipa_pm_ctx)).clients)) as *mut *mut ipa_pm_client)).wrapping_offset((pm_client_index) as isize));
    if (!(!(client).is_null())) {
        mutex_unlock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
        return ((0 as i32)) != 0;
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(client)).state_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    (*(pm_stats_ptr)).pm_client_group = (((*(client)).group) as u32);
    (*(pm_stats_ptr)).pm_client_state = (*(client)).state;
    (*(pm_stats_ptr)).pm_client_hdl = ((ipa_get_pm_hdl_from_name((((&raw mut (*(client)).name)) as *mut u8))) as u32);
    if (((*(client)).group) == ((0 as i32))) {
        (*(pm_stats_ptr)).pm_client_bw = (((*(client)).throughput) as u32);
    } else {
        (*(pm_stats_ptr)).pm_client_bw = (((*((((&raw mut (*(ipa_pm_ctx)).group_tput)) as *mut i32)).wrapping_offset(((*(client)).group) as isize))) as u32);
    }
    (*(pm_stats_ptr)).pm_client_type = (((134 as i32)) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (ipa3_get_max_num_pipes()))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(ipa_pm_ctx)).clients_by_pipe)) as *mut *mut ipa_pm_client)).wrapping_offset((i) as isize))) == (client)) {
                (*(pm_stats_ptr)).pm_client_type = ipa3_get_client_by_pipe(i);
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(client)).state_lock)) as *mut spinlock), flags);
    mutex_unlock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
    return ((1 as i32)) != 0;
}

// source line 1575
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_get_pm_clnt_throughput(mut client_type: u32) -> i32 {
    let mut client: *mut ipa_pm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_pm_client);
    let mut idx: i32 = ipa_get_ep_mapping(client_type);
    let mut throughput: i32 = (0 as i32);
    if (!(!(ipa_pm_ctx).is_null())) {
        return (0 as i32);
    }
    if ((client_type) >= ((((134 as i32)) as u32))) {
        return (0 as i32);
    }
    if ((((idx) < ((0 as i32)))) || (((((((idx) as u32)) as u64)) >= ((36 as u64))))) {
        return (0 as i32);
    }
    mutex_lock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
    client = (*((((&raw mut (*(ipa_pm_ctx)).clients_by_pipe)) as *mut *mut ipa_pm_client)).wrapping_offset((idx) as isize));
    if !(client).is_null() {
        throughput = (*(client)).throughput;
    }
    mutex_unlock((((&raw mut (*(ipa_pm_ctx)).client_mutex)) as *mut mutex));
    return throughput;
}

// source line 1609
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_add_dummy_clients(mut power_plan: i8) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut tput: i32 = 0 as i32;
    let mut hdl_1: i32 = 0 as i32;
    let mut hdl_2: i32 = 0 as i32;
    let mut dummy1_params: ipa_pm_register_params = { let mut __init: ipa_pm_register_params = core::mem::zeroed();
__init.name = ((b"DummyModem\0".as_ptr()) as *const u8);
__init.group = (((2 as i32)) as u32);
__init.skip_clk_vote = ((0 as i32)) != 0;
__init.callback = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32)>::None);
__init.user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    let mut dummy2_params: ipa_pm_register_params = { let mut __init: ipa_pm_register_params = core::mem::zeroed();
__init.name = ((b"DummyApps\0".as_ptr()) as *const u8);
__init.group = (((1 as i32)) as u32);
__init.skip_clk_vote = ((0 as i32)) != 0;
__init.callback = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32)>::None);
__init.user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    if ((((((power_plan) as i32)) < ((0 as i32)))) || (((((((power_plan) as i32)).wrapping_sub((1 as i32)))) >= (((*(ipa_pm_ctx)).clk_scaling).threshold_size)))) {
        { {
}
_printk(((b"\x013Invalid power plan(%d)\n\0".as_ptr()) as *const u8), ((power_plan) as i32)) };
        return ((14 as i32)).wrapping_neg();
    }
    if ((((power_plan) as i32)) == ((0 as i32))) {
        tput = (0 as i32);
    } else {
        tput = (*(((*(ipa_pm_ctx)).clk_scaling).current_threshold).wrapping_offset((((((power_plan) as i32)).wrapping_sub((1 as i32)))) as isize));
    }
    rc = ipa_pm_register((((&raw mut (dummy1_params))) as *mut ipa_pm_register_params), (((((&raw mut (hdl_1))) as *mut i32)) as *mut u32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013fail to register client 1 rc = %d\n\0".as_ptr()) as *const u8), rc) };
        return ((14 as i32)).wrapping_neg();
    }
    rc = ipa_pm_register((((&raw mut (dummy2_params))) as *mut ipa_pm_register_params), (((((&raw mut (hdl_2))) as *mut i32)) as *mut u32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013fail to register client 2 rc = %d\n\0".as_ptr()) as *const u8), rc) };
        return ((14 as i32)).wrapping_neg();
    }
    dummy_hdl_1 = hdl_1;
    dummy_hdl_2 = hdl_2;
    tput_modem = (*((((&raw mut (*(ipa_pm_ctx)).group_tput)) as *mut i32)).wrapping_offset(((2 as i32)) as isize));
    tput_apps = (*((((&raw mut (*(ipa_pm_ctx)).group_tput)) as *mut i32)).wrapping_offset(((1 as i32)) as isize));
    rc = ipa_pm_set_throughput(((dummy_hdl_1) as u32), tput);
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to set tput for client 1 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_add_dummy_clients\0".as_ptr()) as *const u8), (1669 as i32), rc) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to set tput for client 1 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_add_dummy_clients\0".as_ptr()) as *const u8), (1669 as i32), rc);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to set tput for client 1 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_add_dummy_clients\0".as_ptr()) as *const u8), (1669 as i32), rc);
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    rc = ipa_pm_set_throughput(((dummy_hdl_2) as u32), tput);
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to set tput for client 2 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_add_dummy_clients\0".as_ptr()) as *const u8), (1675 as i32), rc) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to set tput for client 2 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_add_dummy_clients\0".as_ptr()) as *const u8), (1675 as i32), rc);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to set tput for client 2 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_add_dummy_clients\0".as_ptr()) as *const u8), (1675 as i32), rc);
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    rc = ipa_pm_activate_sync(((dummy_hdl_1) as u32));
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to activate sync for client 1 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_add_dummy_clients\0".as_ptr()) as *const u8), (1681 as i32), rc) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to activate sync for client 1 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_add_dummy_clients\0".as_ptr()) as *const u8), (1681 as i32), rc);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to activate sync for client 1 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_add_dummy_clients\0".as_ptr()) as *const u8), (1681 as i32), rc);
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    rc = ipa_pm_activate_sync(((dummy_hdl_2) as u32));
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to activate sync for client 2 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_add_dummy_clients\0".as_ptr()) as *const u8), (1687 as i32), rc) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to activate sync for client 2 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_add_dummy_clients\0".as_ptr()) as *const u8), (1687 as i32), rc);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to activate sync for client 2 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_add_dummy_clients\0".as_ptr()) as *const u8), (1687 as i32), rc);
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 1699
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_pm_remove_dummy_clients() -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = ipa_pm_deactivate_sync(((dummy_hdl_1) as u32));
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to deactivate client 1 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_remove_dummy_clients\0".as_ptr()) as *const u8), (1705 as i32), rc) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to deactivate client 1 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_remove_dummy_clients\0".as_ptr()) as *const u8), (1705 as i32), rc);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to deactivate client 1 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_remove_dummy_clients\0".as_ptr()) as *const u8), (1705 as i32), rc);
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    rc = ipa_pm_deactivate_sync(((dummy_hdl_2) as u32));
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to deactivate client 2 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_remove_dummy_clients\0".as_ptr()) as *const u8), (1711 as i32), rc) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to deactivate client 2 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_remove_dummy_clients\0".as_ptr()) as *const u8), (1711 as i32), rc);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to deactivate client 2 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_remove_dummy_clients\0".as_ptr()) as *const u8), (1711 as i32), rc);
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    rc = ipa_pm_set_throughput(((dummy_hdl_1) as u32), tput_modem);
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to reset tput for client 1 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_remove_dummy_clients\0".as_ptr()) as *const u8), (1718 as i32), rc) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to reset tput for client 1 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_remove_dummy_clients\0".as_ptr()) as *const u8), (1718 as i32), rc);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to reset tput for client 1 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_remove_dummy_clients\0".as_ptr()) as *const u8), (1718 as i32), rc);
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    rc = ipa_pm_set_throughput(((dummy_hdl_2) as u32), tput_apps);
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to reset tput for client 2 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_remove_dummy_clients\0".as_ptr()) as *const u8), (1724 as i32), rc) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to reset tput for client 2 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_remove_dummy_clients\0".as_ptr()) as *const u8), (1724 as i32), rc);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to reset tput for client 2 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_remove_dummy_clients\0".as_ptr()) as *const u8), (1724 as i32), rc);
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    rc = ipa_pm_deregister(((dummy_hdl_1) as u32));
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to deregister client 1 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_remove_dummy_clients\0".as_ptr()) as *const u8), (1730 as i32), rc) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to deregister client 1 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_remove_dummy_clients\0".as_ptr()) as *const u8), (1730 as i32), rc);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to deregister client 1 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_remove_dummy_clients\0".as_ptr()) as *const u8), (1730 as i32), rc);
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    rc = ipa_pm_deregister(((dummy_hdl_2) as u32));
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to deregister client 2 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_remove_dummy_clients\0".as_ptr()) as *const u8), (1736 as i32), rc) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to deregister client 2 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_remove_dummy_clients\0".as_ptr()) as *const u8), (1736 as i32), rc);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to deregister client 2 rc = %d\n\0".as_ptr()) as *const u8), ((b"ipa_pm_remove_dummy_clients\0".as_ptr()) as *const u8), (1736 as i32), rc);
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    return rc;
}

