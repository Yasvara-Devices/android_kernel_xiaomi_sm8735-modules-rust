// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_module
// Source: qcom/opensource/datarmnet/core/rmnet_module.c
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
    pub static mut rmnet_module_hooks: [rmnet_module_hook_info; 24] = [unsafe { core::mem::zeroed() }; 24];
}
use __globals::rmnet_module_hooks;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_is_set: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_is_set ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_unregister_no_sync: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_unregister_no_sync ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_offload_ingress: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_offload_ingress ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_offload_chain_end: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_offload_chain_end ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_shs_skb_entry: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_shs_skb_entry ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_shs_skb_ll_entry: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_shs_skb_ll_entry ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_shs_switch: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_shs_switch ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_perf_tether_ingress: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_perf_tether_ingress ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_perf_tether_egress: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_perf_tether_egress ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_perf_tether_cmd: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_perf_tether_cmd ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_perf_ingress: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_perf_ingress ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_perf_egress: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_perf_egress ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_perf_set_thresh: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_perf_set_thresh ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_aps_pre_queue: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_aps_pre_queue ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_aps_post_queue: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_aps_post_queue ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_wlan_flow_match: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_wlan_flow_match ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_aps_data_inactive: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_aps_data_inactive ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_aps_data_active: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_aps_data_active ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_aps_data_report: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_aps_data_report ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_perf_ingress_rx_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_perf_ingress_rx_handler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_wlan_ingress_rx_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_wlan_ingress_rx_handler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_perf_cmd_ingress: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_perf_cmd_ingress ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_perf_coal_common_stat: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_perf_coal_common_stat ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_perf_coal_stat: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_perf_coal_stat ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_perf_seg_stat: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_perf_seg_stat ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_module_hook_perf_non_coal_stat: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_module_hook_perf_non_coal_stat ; .previous");

// source line 23
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_register(mut info: *const rmnet_module_hook_register_info, mut hook_count: i32) {
    let mut hook_info: *mut rmnet_module_hook_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_module_hook_info);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (hook_count))) { break '__kf_loop_1; }
            let mut hook: i32 = ((*(info).wrapping_offset((i) as isize))).hooknum;
            if ((hook) < ((24 as i32))) {
                hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset((hook) as isize))) as *mut rmnet_module_hook_info);
                { let mut _r_a_p__v: u64 = ((((*(info).wrapping_offset((i) as isize))).func) as u64);
{
    {
    }
    {
        let mut __p: *mut *mut core::ffi::c_void = (((&raw mut (*(hook_info)).func)) as *mut *mut core::ffi::c_void);
        let mut __u: __anon_rec_966b2cfd87c3 = { let mut __init: __anon_rec_966b2cfd87c3 = core::mem::zeroed();
__init.__val = ((_r_a_p__v) as *mut core::ffi::c_void);
__init };
        {
            {
            }
        }
        kasan_check_write(((__p) as *const core::ffi::c_void), (((8u64)) as u32));
        {
            __kabi_asm_rmnet_core_rmnet_module_4(((__p) as *mut (*mut core::ffi::c_void)), (*((((((&raw mut (__u).__c)) as *mut u8)) as *mut u64))));
        }
    }
}
 };
            }
        }
    }
}

// source line 40
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_is_set(mut hook: i32) -> bool {
    if ((hook) >= ((24 as i32))) {
        return ((0 as i32)) != 0;
    }
    return (({ let mut __UNIQUE_ID_rcu_919: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut ((*((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset((hook) as isize))).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_919 }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)));
}

// source line 50
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_unregister_no_sync(mut info: *const rmnet_module_hook_register_info, mut hook_count: i32) {
    let mut hook_info: *mut rmnet_module_hook_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_module_hook_info);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (hook_count))) { break '__kf_loop_1; }
            let mut hook: i32 = ((*(info).wrapping_offset((i) as isize))).hooknum;
            if ((hook) < ((24 as i32))) {
                hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset((hook) as isize))) as *mut rmnet_module_hook_info);
                { let mut _r_a_p__v: u64 = (0 as u64);
if ((((1 as i32)) != 0) && (((_r_a_p__v) == ((0 as u64))))) {
    {
        {
        }
    }
    {
        core::ptr::write_volatile(((((((&raw mut (*(hook_info)).func)) as *mut *mut core::ffi::c_void)) as *mut *mut core::ffi::c_void)) as *mut *mut core::ffi::c_void, ((_r_a_p__v) as *mut core::ffi::c_void));
    }
} else {
    {
    }
    {
        let mut __p: *mut *mut core::ffi::c_void = (((&raw mut (*(hook_info)).func)) as *mut *mut core::ffi::c_void);
        let mut __u: __anon_rec_636b458e82f1 = { let mut __init: __anon_rec_636b458e82f1 = core::mem::zeroed();
__init.__val = ((_r_a_p__v) as *mut core::ffi::c_void);
__init };
        {
            {
            }
        }
        kasan_check_write(((__p) as *const core::ffi::c_void), (((8u64)) as u32));
        {
            __kabi_asm_rmnet_core_rmnet_module_5(((__p) as *mut (*mut core::ffi::c_void)), (*((((((&raw mut (__u).__c)) as *mut u8)) as *mut u64))));
        }
    }
}
 };
            }
        }
    }
}

// source line 71
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_offload_ingress(mut desc_list: *mut list_head, mut port: *mut rmnet_port) -> i32 {
    let mut __func: Option<unsafe extern "C" fn(*mut list_head, *mut rmnet_port)> = (Option::<unsafe extern "C" fn(*mut list_head, *mut rmnet_port)>::None);
    let mut __info: *mut rmnet_module_hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset(((0 as i32)) as isize))) as *mut rmnet_module_hook_info);
    let mut __ret: i32 = (0 as i32);
    rcu_read_lock();
    __func = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut list_head, *mut rmnet_port)>>(({ let mut __UNIQUE_ID_rcu_925: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(__info)).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_925 }) as *const ());
    if (__func).is_some() {
        ((__func).unwrap_unchecked())(desc_list, port);
        __ret = (1 as i32);
    }
    rcu_read_unlock();
    return __ret;
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_offload_chain_end() -> i32 {
    let mut __func: Option<unsafe extern "C" fn()> = (Option::<unsafe extern "C" fn()>::None);
    let mut __info: *mut rmnet_module_hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset(((1 as i32)) as isize))) as *mut rmnet_module_hook_info);
    let mut __ret: i32 = (0 as i32);
    rcu_read_lock();
    __func = core::mem::transmute::<*const (), Option<unsafe extern "C" fn()>>(({ let mut __UNIQUE_ID_rcu_928: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(__info)).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_928 }) as *const ());
    if (__func).is_some() {
        ((__func).unwrap_unchecked())();
        __ret = (1 as i32);
    }
    rcu_read_unlock();
    return __ret;
}

// source line 123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_shs_skb_entry(mut __ret_code: *mut i32, mut skb: *mut sk_buff, mut cfg: *mut rmnet_shs_clnt_s) -> i32 {
    let mut __func: Option<unsafe extern "C" fn(*mut sk_buff, *mut rmnet_shs_clnt_s) -> i32> = (Option::<unsafe extern "C" fn(*mut sk_buff, *mut rmnet_shs_clnt_s) -> i32>::None);
    let mut __info: *mut rmnet_module_hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset(((2 as i32)) as isize))) as *mut rmnet_module_hook_info);
    let mut __ret: i32 = (0 as i32);
    rcu_read_lock();
    __func = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut sk_buff, *mut rmnet_shs_clnt_s) -> i32>>(({ let mut __UNIQUE_ID_rcu_931: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(__info)).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_931 }) as *const ());
    if (__func).is_some() {
        let mut __rc: i32 = ((__func).unwrap_unchecked())(skb, cfg);
        __ret = (1 as i32);
        if !(__ret_code).is_null() {
            (*(__ret_code)) = __rc;
        }
    }
    rcu_read_unlock();
    return __ret;
}

// source line 10
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_shs_skb_ll_entry(mut __ret_code: *mut i32, mut skb: *mut sk_buff, mut cfg: *mut rmnet_shs_clnt_s) -> i32 {
    let mut __func: Option<unsafe extern "C" fn(*mut sk_buff, *mut rmnet_shs_clnt_s) -> i32> = (Option::<unsafe extern "C" fn(*mut sk_buff, *mut rmnet_shs_clnt_s) -> i32>::None);
    let mut __info: *mut rmnet_module_hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset(((3 as i32)) as isize))) as *mut rmnet_module_hook_info);
    let mut __ret: i32 = (0 as i32);
    rcu_read_lock();
    __func = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut sk_buff, *mut rmnet_shs_clnt_s) -> i32>>(({ let mut __UNIQUE_ID_rcu_934: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(__info)).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_934 }) as *const ());
    if (__func).is_some() {
        let mut __rc: i32 = ((__func).unwrap_unchecked())(skb, cfg);
        __ret = (1 as i32);
        if !(__ret_code).is_null() {
            (*(__ret_code)) = __rc;
        }
    }
    rcu_read_unlock();
    return __ret;
}

// source line 36
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_shs_switch(mut __ret_code: *mut i32, mut skb: *mut sk_buff, mut cfg: *mut rmnet_shs_clnt_s) -> i32 {
    let mut __func: Option<unsafe extern "C" fn(*mut sk_buff, *mut rmnet_shs_clnt_s) -> i32> = (Option::<unsafe extern "C" fn(*mut sk_buff, *mut rmnet_shs_clnt_s) -> i32>::None);
    let mut __info: *mut rmnet_module_hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset(((4 as i32)) as isize))) as *mut rmnet_module_hook_info);
    let mut __ret: i32 = (0 as i32);
    rcu_read_lock();
    __func = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut sk_buff, *mut rmnet_shs_clnt_s) -> i32>>(({ let mut __UNIQUE_ID_rcu_937: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(__info)).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_937 }) as *const ());
    if (__func).is_some() {
        let mut __rc: i32 = ((__func).unwrap_unchecked())(skb, cfg);
        __ret = (1 as i32);
        if !(__ret_code).is_null() {
            (*(__ret_code)) = __rc;
        }
    }
    rcu_read_unlock();
    return __ret;
}

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_perf_tether_ingress(mut tp: *mut tcphdr, mut skb: *mut sk_buff) -> i32 {
    let mut __func: Option<unsafe extern "C" fn(*mut tcphdr, *mut sk_buff)> = (Option::<unsafe extern "C" fn(*mut tcphdr, *mut sk_buff)>::None);
    let mut __info: *mut rmnet_module_hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset(((5 as i32)) as isize))) as *mut rmnet_module_hook_info);
    let mut __ret: i32 = (0 as i32);
    rcu_read_lock();
    __func = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut tcphdr, *mut sk_buff)>>(({ let mut __UNIQUE_ID_rcu_940: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(__info)).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_940 }) as *const ());
    if (__func).is_some() {
        ((__func).unwrap_unchecked())(tp, skb);
        __ret = (1 as i32);
    }
    rcu_read_unlock();
    return __ret;
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_perf_tether_egress(mut skb: *mut sk_buff) -> i32 {
    let mut __func: Option<unsafe extern "C" fn(*mut sk_buff)> = (Option::<unsafe extern "C" fn(*mut sk_buff)>::None);
    let mut __info: *mut rmnet_module_hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset(((6 as i32)) as isize))) as *mut rmnet_module_hook_info);
    let mut __ret: i32 = (0 as i32);
    rcu_read_lock();
    __func = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut sk_buff)>>(({ let mut __UNIQUE_ID_rcu_943: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(__info)).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_943 }) as *const ());
    if (__func).is_some() {
        ((__func).unwrap_unchecked())(skb);
        __ret = (1 as i32);
    }
    rcu_read_unlock();
    return __ret;
}

// source line 114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_perf_tether_cmd(mut message: u8, mut val: u64) -> i32 {
    let mut __func: Option<unsafe extern "C" fn(u8, u64)> = (Option::<unsafe extern "C" fn(u8, u64)>::None);
    let mut __info: *mut rmnet_module_hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset(((7 as i32)) as isize))) as *mut rmnet_module_hook_info);
    let mut __ret: i32 = (0 as i32);
    rcu_read_lock();
    __func = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(u8, u64)>>(({ let mut __UNIQUE_ID_rcu_946: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(__info)).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_946 }) as *const ());
    if (__func).is_some() {
        ((__func).unwrap_unchecked())(message, val);
        __ret = (1 as i32);
    }
    rcu_read_unlock();
    return __ret;
}

// source line 5
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_perf_ingress(mut __ret_code: *mut i32, mut skb: *mut sk_buff) -> i32 {
    let mut __func: Option<unsafe extern "C" fn(*mut sk_buff) -> i32> = (Option::<unsafe extern "C" fn(*mut sk_buff) -> i32>::None);
    let mut __info: *mut rmnet_module_hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset(((8 as i32)) as isize))) as *mut rmnet_module_hook_info);
    let mut __ret: i32 = (0 as i32);
    rcu_read_lock();
    __func = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut sk_buff) -> i32>>(({ let mut __UNIQUE_ID_rcu_949: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(__info)).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_949 }) as *const ());
    if (__func).is_some() {
        let mut __rc: i32 = ((__func).unwrap_unchecked())(skb);
        __ret = (1 as i32);
        if !(__ret_code).is_null() {
            (*(__ret_code)) = __rc;
        }
    }
    rcu_read_unlock();
    return __ret;
}

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_perf_egress(mut skb: *mut sk_buff) -> i32 {
    let mut __func: Option<unsafe extern "C" fn(*mut sk_buff)> = (Option::<unsafe extern "C" fn(*mut sk_buff)>::None);
    let mut __info: *mut rmnet_module_hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset(((9 as i32)) as isize))) as *mut rmnet_module_hook_info);
    let mut __ret: i32 = (0 as i32);
    rcu_read_lock();
    __func = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut sk_buff)>>(({ let mut __UNIQUE_ID_rcu_952: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(__info)).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_952 }) as *const ());
    if (__func).is_some() {
        ((__func).unwrap_unchecked())(skb);
        __ret = (1 as i32);
    }
    rcu_read_unlock();
    return __ret;
}

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_perf_set_thresh(mut hash: u32, mut thresh: u32) -> i32 {
    let mut __func: Option<unsafe extern "C" fn(u32, u32)> = (Option::<unsafe extern "C" fn(u32, u32)>::None);
    let mut __info: *mut rmnet_module_hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset(((10 as i32)) as isize))) as *mut rmnet_module_hook_info);
    let mut __ret: i32 = (0 as i32);
    rcu_read_lock();
    __func = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(u32, u32)>>(({ let mut __UNIQUE_ID_rcu_955: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(__info)).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_955 }) as *const ());
    if (__func).is_some() {
        ((__func).unwrap_unchecked())(hash, thresh);
        __ret = (1 as i32);
    }
    rcu_read_unlock();
    return __ret;
}

// source line 83
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_aps_pre_queue(mut dev: *mut net_device, mut skb: *mut sk_buff) -> i32 {
    let mut __func: Option<unsafe extern "C" fn(*mut net_device, *mut sk_buff)> = (Option::<unsafe extern "C" fn(*mut net_device, *mut sk_buff)>::None);
    let mut __info: *mut rmnet_module_hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset(((11 as i32)) as isize))) as *mut rmnet_module_hook_info);
    let mut __ret: i32 = (0 as i32);
    rcu_read_lock();
    __func = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut net_device, *mut sk_buff)>>(({ let mut __UNIQUE_ID_rcu_958: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(__info)).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_958 }) as *const ());
    if (__func).is_some() {
        ((__func).unwrap_unchecked())(dev, skb);
        __ret = (1 as i32);
    }
    rcu_read_unlock();
    return __ret;
}

// source line 109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_aps_post_queue(mut __ret_code: *mut i32, mut dev: *mut net_device, mut skb: *mut sk_buff) -> i32 {
    let mut __func: Option<unsafe extern "C" fn(*mut net_device, *mut sk_buff) -> i32> = (Option::<unsafe extern "C" fn(*mut net_device, *mut sk_buff) -> i32>::None);
    let mut __info: *mut rmnet_module_hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset(((12 as i32)) as isize))) as *mut rmnet_module_hook_info);
    let mut __ret: i32 = (0 as i32);
    rcu_read_lock();
    __func = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut net_device, *mut sk_buff) -> i32>>(({ let mut __UNIQUE_ID_rcu_961: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(__info)).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_961 }) as *const ());
    if (__func).is_some() {
        let mut __rc: i32 = ((__func).unwrap_unchecked())(dev, skb);
        __ret = (1 as i32);
        if !(__ret_code).is_null() {
            (*(__ret_code)) = __rc;
        }
    }
    rcu_read_unlock();
    return __ret;
}

// source line 135
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_wlan_flow_match(mut skb: *mut sk_buff) -> i32 {
    let mut __func: Option<unsafe extern "C" fn(*mut sk_buff)> = (Option::<unsafe extern "C" fn(*mut sk_buff)>::None);
    let mut __info: *mut rmnet_module_hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset(((13 as i32)) as isize))) as *mut rmnet_module_hook_info);
    let mut __ret: i32 = (0 as i32);
    rcu_read_lock();
    __func = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut sk_buff)>>(({ let mut __UNIQUE_ID_rcu_964: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(__info)).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_964 }) as *const ());
    if (__func).is_some() {
        ((__func).unwrap_unchecked())(skb);
        __ret = (1 as i32);
    }
    rcu_read_unlock();
    return __ret;
}

// source line 27
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_aps_data_inactive() -> i32 {
    let mut __func: Option<unsafe extern "C" fn()> = (Option::<unsafe extern "C" fn()>::None);
    let mut __info: *mut rmnet_module_hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset(((14 as i32)) as isize))) as *mut rmnet_module_hook_info);
    let mut __ret: i32 = (0 as i32);
    rcu_read_lock();
    __func = core::mem::transmute::<*const (), Option<unsafe extern "C" fn()>>(({ let mut __UNIQUE_ID_rcu_967: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(__info)).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_967 }) as *const ());
    if (__func).is_some() {
        ((__func).unwrap_unchecked())();
        __ret = (1 as i32);
    }
    rcu_read_unlock();
    return __ret;
}

// source line 53
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_aps_data_active(mut frag_desc: *mut rmnet_frag_descriptor, mut skb: *mut sk_buff) -> i32 {
    let mut __func: Option<unsafe extern "C" fn(*mut rmnet_frag_descriptor, *mut sk_buff)> = (Option::<unsafe extern "C" fn(*mut rmnet_frag_descriptor, *mut sk_buff)>::None);
    let mut __info: *mut rmnet_module_hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset(((15 as i32)) as isize))) as *mut rmnet_module_hook_info);
    let mut __ret: i32 = (0 as i32);
    rcu_read_lock();
    __func = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut rmnet_frag_descriptor, *mut sk_buff)>>(({ let mut __UNIQUE_ID_rcu_970: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(__info)).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_970 }) as *const ());
    if (__func).is_some() {
        ((__func).unwrap_unchecked())(frag_desc, skb);
        __ret = (1 as i32);
    }
    rcu_read_unlock();
    return __ret;
}

// source line 79
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_aps_data_report(mut skb: *mut sk_buff) -> i32 {
    let mut __func: Option<unsafe extern "C" fn(*mut sk_buff)> = (Option::<unsafe extern "C" fn(*mut sk_buff)>::None);
    let mut __info: *mut rmnet_module_hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset(((16 as i32)) as isize))) as *mut rmnet_module_hook_info);
    let mut __ret: i32 = (0 as i32);
    rcu_read_lock();
    __func = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut sk_buff)>>(({ let mut __UNIQUE_ID_rcu_973: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(__info)).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_973 }) as *const ());
    if (__func).is_some() {
        ((__func).unwrap_unchecked())(skb);
        __ret = (1 as i32);
    }
    rcu_read_unlock();
    return __ret;
}

// source line 105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_perf_ingress_rx_handler(mut skb: *mut sk_buff) -> i32 {
    let mut __func: Option<unsafe extern "C" fn(*mut sk_buff)> = (Option::<unsafe extern "C" fn(*mut sk_buff)>::None);
    let mut __info: *mut rmnet_module_hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset(((17 as i32)) as isize))) as *mut rmnet_module_hook_info);
    let mut __ret: i32 = (0 as i32);
    rcu_read_lock();
    __func = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut sk_buff)>>(({ let mut __UNIQUE_ID_rcu_976: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(__info)).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_976 }) as *const ());
    if (__func).is_some() {
        ((__func).unwrap_unchecked())(skb);
        __ret = (1 as i32);
    }
    rcu_read_unlock();
    return __ret;
}

// source line 131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_wlan_ingress_rx_handler(mut __ret_code: *mut u32, mut pskb: *mut *mut sk_buff) -> i32 {
    let mut __func: Option<unsafe extern "C" fn(*mut *mut sk_buff) -> u32> = (Option::<unsafe extern "C" fn(*mut *mut sk_buff) -> u32>::None);
    let mut __info: *mut rmnet_module_hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset(((18 as i32)) as isize))) as *mut rmnet_module_hook_info);
    let mut __ret: i32 = (0 as i32);
    rcu_read_lock();
    __func = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut *mut sk_buff) -> u32>>(({ let mut __UNIQUE_ID_rcu_979: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(__info)).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_979 }) as *const ());
    if (__func).is_some() {
        let mut __rc: u32 = ((__func).unwrap_unchecked())(pskb);
        __ret = (1 as i32);
        if !(__ret_code).is_null() {
            (*(__ret_code)) = __rc;
        }
    }
    rcu_read_unlock();
    return __ret;
}

// source line 19
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_perf_cmd_ingress(mut skb: *mut sk_buff) -> i32 {
    let mut __func: Option<unsafe extern "C" fn(*mut sk_buff)> = (Option::<unsafe extern "C" fn(*mut sk_buff)>::None);
    let mut __info: *mut rmnet_module_hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset(((19 as i32)) as isize))) as *mut rmnet_module_hook_info);
    let mut __ret: i32 = (0 as i32);
    rcu_read_lock();
    __func = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut sk_buff)>>(({ let mut __UNIQUE_ID_rcu_982: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(__info)).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_982 }) as *const ());
    if (__func).is_some() {
        ((__func).unwrap_unchecked())(skb);
        __ret = (1 as i32);
    }
    rcu_read_unlock();
    return __ret;
}

// source line 45
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_perf_coal_common_stat(mut mux_id: u8, mut r#type: u32) -> i32 {
    let mut __func: Option<unsafe extern "C" fn(u8, u32)> = (Option::<unsafe extern "C" fn(u8, u32)>::None);
    let mut __info: *mut rmnet_module_hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset(((20 as i32)) as isize))) as *mut rmnet_module_hook_info);
    let mut __ret: i32 = (0 as i32);
    rcu_read_lock();
    __func = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(u8, u32)>>(({ let mut __UNIQUE_ID_rcu_985: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(__info)).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_985 }) as *const ());
    if (__func).is_some() {
        ((__func).unwrap_unchecked())(mux_id, r#type);
        __ret = (1 as i32);
    }
    rcu_read_unlock();
    return __ret;
}

// source line 71
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_perf_coal_stat(mut mux_id: u8, mut veid: u8, mut len: u64, mut r#type: u32) -> i32 {
    let mut __func: Option<unsafe extern "C" fn(u8, u8, u64, u32)> = (Option::<unsafe extern "C" fn(u8, u8, u64, u32)>::None);
    let mut __info: *mut rmnet_module_hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset(((21 as i32)) as isize))) as *mut rmnet_module_hook_info);
    let mut __ret: i32 = (0 as i32);
    rcu_read_lock();
    __func = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(u8, u8, u64, u32)>>(({ let mut __UNIQUE_ID_rcu_988: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(__info)).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_988 }) as *const ());
    if (__func).is_some() {
        ((__func).unwrap_unchecked())(mux_id, veid, len, r#type);
        __ret = (1 as i32);
    }
    rcu_read_unlock();
    return __ret;
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_perf_seg_stat(mut mux_id: u8, mut skb: *mut sk_buff) -> i32 {
    let mut __func: Option<unsafe extern "C" fn(u8, *mut sk_buff)> = (Option::<unsafe extern "C" fn(u8, *mut sk_buff)>::None);
    let mut __info: *mut rmnet_module_hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset(((22 as i32)) as isize))) as *mut rmnet_module_hook_info);
    let mut __ret: i32 = (0 as i32);
    rcu_read_lock();
    __func = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(u8, *mut sk_buff)>>(({ let mut __UNIQUE_ID_rcu_991: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(__info)).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_991 }) as *const ());
    if (__func).is_some() {
        ((__func).unwrap_unchecked())(mux_id, skb);
        __ret = (1 as i32);
    }
    rcu_read_unlock();
    return __ret;
}

// source line 123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_module_hook_perf_non_coal_stat(mut mux_id: u8, mut len: u64) -> i32 {
    let mut __func: Option<unsafe extern "C" fn(u8, u64)> = (Option::<unsafe extern "C" fn(u8, u64)>::None);
    let mut __info: *mut rmnet_module_hook_info = (((((((&raw mut (rmnet_module_hooks))) as *mut rmnet_module_hook_info)).wrapping_offset(((23 as i32)) as isize))) as *mut rmnet_module_hook_info);
    let mut __ret: i32 = (0 as i32);
    rcu_read_lock();
    __func = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(u8, u64)>>(({ let mut __UNIQUE_ID_rcu_994: *mut core::ffi::c_void = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(__info)).func)) as *mut *mut core::ffi::c_void)) as *const *mut core::ffi::c_void)) as *const *mut core::ffi::c_void) };
{
}
__UNIQUE_ID_rcu_994 }) as *const ());
    if (__func).is_some() {
        ((__func).unwrap_unchecked())(mux_id, len);
        __ret = (1 as i32);
    }
    rcu_read_unlock();
    return __ret;
}

