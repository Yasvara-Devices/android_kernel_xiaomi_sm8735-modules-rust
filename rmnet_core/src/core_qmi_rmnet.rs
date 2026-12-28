// ===========================================================================
// LAYER 1: Module Core Logic — qmi_rmnet
// Source: qcom/opensource/datarmnet/core/qmi_rmnet.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_rmnet_core_t10_trace_dfc_flow_info"]
    fn trace_dfc_flow_info(name: *const u8, bearer_id: u8, flow_id: u32, ip_type: i32, handle: u32, add: i32);
    #[link_name = "__kabi_wrap_rmnet_core_t10_trace_dfc_pm_event"]
    fn trace_dfc_pm_event(event: i32);
    #[link_name = "__kabi_wrap_rmnet_core_t10_trace_dfc_qmi_tc"]
    fn trace_dfc_qmi_tc(name: *const u8, txq: u32, enable: i32);
    #[link_name = "__kabi_wrap_rmnet_core_t10_trace_dfc_watchdog"]
    fn trace_dfc_watchdog(mux_id: u8, bearer_id: u8, event: u8);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut dfc_mode: i32 = 0 as i32;
    #[unsafe(no_mangle)]
    pub static mut dfc_qmap: i32 = 0 as i32;
    #[unsafe(no_mangle)]
    pub static mut dfc_ps_ext: i32 = 0 as i32;
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut rmnet_wq_frequency: u32 = (((1000 as i32)) as u32);
    pub static mut qmi_rmnet_scale_factor: u32 = (((5 as i32)) as u32);
    pub static mut qos_cleanup_list: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (qos_cleanup_list))) as *mut list_head);
__init.prev = (((&raw mut (qos_cleanup_list))) as *mut list_head);
__init } };
    #[unsafe(no_mangle)]
    pub static mut data_ep_id_type_v01_ei: [qmi_elem_info; 3] = unsafe { { let mut __init: [qmi_elem_info; 3] = core::mem::zeroed();
__init[0].data_type = (((8 as i32)) as u32);
__init[0].elem_len = (((1 as i32)) as u32);
__init[0].elem_size = (((4u64)) as u32);
__init[0].array_type = (0 as u32);
__init[0].tlv_type = (0 as u8);
__init[0].offset = (0 as u32);
__init[0].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[1].data_type = (((5 as i32)) as u32);
__init[1].elem_len = (((1 as i32)) as u32);
__init[1].elem_size = (((4u64)) as u32);
__init[1].array_type = (0 as u32);
__init[1].tlv_type = (0 as u8);
__init[1].offset = (((4 as u64)) as u32);
__init[1].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init[2].data_type = (0 as u32);
__init[2].elem_len = (0 as u32);
__init[2].elem_size = (0 as u32);
__init[2].array_type = (0 as u32);
__init[2].tlv_type = (0 as u8);
__init[2].offset = (0 as u32);
__init[2].ei_array = (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info);
__init } };
    pub static mut rmnet_ps_wq: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    pub static mut rmnet_work: *mut rmnet_powersave_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_powersave_work);
    pub static mut rmnet_work_quit: bool = false;
    pub static mut rmnet_work_inited: bool = false;
    pub static mut ps_list: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (ps_list))) as *mut list_head);
__init.prev = (((&raw mut (ps_list))) as *mut list_head);
__init } };
    pub static mut ps_bearer_id: [u8; 32] = [0 as u8; 32];
}
pub use __globals::dfc_mode;
pub use __globals::dfc_qmap;
pub use __globals::dfc_ps_ext;
pub use __globals::rmnet_wq_frequency;
use __globals::qmi_rmnet_scale_factor;
use __globals::qos_cleanup_list;
pub use __globals::data_ep_id_type_v01_ei;
use __globals::rmnet_ps_wq;
use __globals::rmnet_work;
use __globals::rmnet_work_quit;
use __globals::rmnet_work_inited;
use __globals::ps_list;
use __globals::ps_bearer_id;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_data_ep_id_type_v01_ei: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad data_ep_id_type_v01_ei ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qmi_rmnet_change_link: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qmi_rmnet_change_link ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qmi_rmnet_qmi_exit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qmi_rmnet_qmi_exit ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qmi_rmnet_enable_all_flows: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qmi_rmnet_enable_all_flows ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qmi_rmnet_all_flows_enabled: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qmi_rmnet_all_flows_enabled ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qmi_rmnet_prepare_ps_bearers: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qmi_rmnet_prepare_ps_bearers ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qmi_rmnet_get_flow_state: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qmi_rmnet_get_flow_state ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qmi_rmnet_burst_fc_check: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qmi_rmnet_burst_fc_check ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qmi_rmnet_get_queue: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qmi_rmnet_get_queue ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qmi_rmnet_grant_per: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qmi_rmnet_grant_per ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qmi_rmnet_qos_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qmi_rmnet_qos_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qmi_rmnet_qos_exit_pre: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qmi_rmnet_qos_exit_pre ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qmi_rmnet_qos_exit_post: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qmi_rmnet_qos_exit_post ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qmi_rmnet_ps_on_notify: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qmi_rmnet_ps_on_notify ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qmi_rmnet_ps_off_notify: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qmi_rmnet_ps_off_notify ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qmi_rmnet_ps_ind_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qmi_rmnet_ps_ind_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qmi_rmnet_ps_ind_deregister: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qmi_rmnet_ps_ind_deregister ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qmi_rmnet_set_powersave_mode: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qmi_rmnet_set_powersave_mode ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qmi_rmnet_work_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qmi_rmnet_work_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qmi_rmnet_work_maybe_restart: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qmi_rmnet_work_maybe_restart ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qmi_rmnet_work_exit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qmi_rmnet_work_exit ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qmi_rmnet_set_dl_msg_active: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qmi_rmnet_set_dl_msg_active ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qmi_rmnet_ignore_grant: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qmi_rmnet_ignore_grant ; .previous");

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_has_dfc_client(mut qmi: *mut qmi_info) -> *mut core::ffi::c_void {
    let mut i: i32 = 0 as i32;
    if (!(!(qmi).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if !((*((((&raw mut (*(qmi)).dfc_clients)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize))).is_null() {
                return (*((((&raw mut (*(qmi)).dfc_clients)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize));
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 127
#[inline(always)]
unsafe extern "C" fn qmi_rmnet_has_client(mut qmi: *mut qmi_info) -> i32 {
    if !((*(qmi)).wda_client).is_null() {
        return (1 as i32);
    }
    return (if !(qmi_rmnet_has_dfc_client(qmi)).is_null() { (1 as i32) } else { (0 as i32) });
}

// source line 136
unsafe extern "C" fn qmi_rmnet_has_pending(mut qmi: *mut qmi_info) -> i32 {
    let mut i: i32 = 0 as i32;
    if !((*(qmi)).wda_pending).is_null() {
        return (1 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if !((*((((&raw mut (*(qmi)).dfc_pending)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize))).is_null() {
                return (1 as i32);
            }
        }
    }
    return (0 as i32);
}

// source line 153
unsafe extern "C" fn qmi_rmnet_clean_flow_list(mut qos: *mut qos_info) {
    let mut bearer: *mut rmnet_bearer_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
    let mut br_tmp: *mut rmnet_bearer_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
    let mut itm: *mut rmnet_flow_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_flow_map);
    let mut fl_tmp: *mut rmnet_flow_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_flow_map);
    { let mut __ret_do_once: bool = (!((!((!((rtnl_is_locked()) != 0))))));
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"RTNL: assertion failed at %s (%d)\n\0".as_ptr()) as *const u8), ((b"qmi_rmnet.c\0".as_ptr()) as *mut u8), (158 as i32));
    __kabi_asm_rmnet_core_qmi_rmnet_7();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
    {
        { { let __v: *mut rmnet_flow_map = { {
}
((((((((*((((&raw mut (*(qos)).flow_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_flow_map) }; itm = __v; __v }; { let __v: *mut rmnet_flow_map = { {
}
(((((((((*(itm)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_flow_map) }; fl_tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut rmnet_flow_map = fl_tmp; itm = __v; __v }; { let __v: *mut rmnet_flow_map = { {
}
(((((((((*(fl_tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_flow_map) }; fl_tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(itm)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(qos)).flow_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(itm)).list)) as *mut list_head));
            kfree(((itm) as *const core::ffi::c_void));
        }
    }
    {
        { { let __v: *mut rmnet_bearer_map = { {
}
((((((((*((((&raw mut (*(qos)).bearer_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_bearer_map) }; bearer = __v; __v }; { let __v: *mut rmnet_bearer_map = { {
}
(((((((((*(bearer)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_bearer_map) }; br_tmp = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut rmnet_bearer_map = br_tmp; bearer = __v; __v }; { let __v: *mut rmnet_bearer_map = { {
}
(((((((((*(br_tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_bearer_map) }; br_tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(bearer)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(qos)).bearer_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            list_del((((&raw mut (*(bearer)).list)) as *mut list_head));
            kfree(((bearer) as *const core::ffi::c_void));
        }
    }
    memset((((((&raw mut (*(qos)).mq)) as *mut mq_map)) as *mut core::ffi::c_void), (0 as i32), (256u64));
}

// source line 174
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_get_flow_map(mut qos: *mut qos_info, mut flow_id: u32, mut ip_type: i32) -> *mut rmnet_flow_map {
    let mut itm: *mut rmnet_flow_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_flow_map);
    if (!(!(qos).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_flow_map);
    }
    {
        itm = { {
}
((((((((*((((&raw mut (*(qos)).flow_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_flow_map) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut rmnet_flow_map = { {
}
(((((((((*(itm)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_flow_map) }; itm = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(itm)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(qos)).flow_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(itm)).flow_id) == (flow_id))) && ((((*(itm)).ip_type) == (ip_type)))) {
                return itm;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_flow_map);
}

// source line 189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_get_bearer_map(mut qos: *mut qos_info, mut bearer_id: u8) -> *mut rmnet_bearer_map {
    let mut itm: *mut rmnet_bearer_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
    if (!(!(qos).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
    }
    {
        itm = { {
}
((((((((*((((&raw mut (*(qos)).bearer_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_bearer_map) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut rmnet_bearer_map = { {
}
(((((((((*(itm)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_bearer_map) }; itm = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(itm)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(qos)).bearer_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(itm)).bearer_id) as i32)) == (((bearer_id) as i32))) {
                return itm;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
}

// source line 203
unsafe extern "C" fn qmi_rmnet_update_flow_map(mut itm: *mut rmnet_flow_map, mut new_map: *mut rmnet_flow_map) {
    (*(itm)).bearer_id = (*(new_map)).bearer_id;
    (*(itm)).flow_id = (*(new_map)).flow_id;
    (*(itm)).ip_type = (*(new_map)).ip_type;
    (*(itm)).mq_idx = (*(new_map)).mq_idx;
}

// source line 212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_flow_control(mut dev: *mut net_device, mut mq_idx: u32, mut enable: i32) -> i32 {
    let mut q: *mut netdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut netdev_queue);
    if core::hint::unlikely(((mq_idx) >= ((*(dev)).num_tx_queues))) {
        return (0 as i32);
    }
    q = netdev_get_tx_queue(((dev) as *const net_device), mq_idx);
    if core::hint::unlikely((!(!(q).is_null()))) {
        return (0 as i32);
    }
    if (enable) != 0 {
        netif_tx_wake_queue(q);
    } else {
        netif_tx_stop_queue(q);
    }
    trace_dfc_qmi_tc((((((&raw mut (*(dev)).name)) as *mut u8)) as *const u8), mq_idx, enable);
    return (0 as i32);
}

// source line 236
unsafe extern "C" fn qmi_rmnet_watchdog_fn(mut t: *mut timer_list) {
    let mut bearer: *mut rmnet_bearer_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
    '__lbl_done: {
        bearer = { {
}
(((((((t) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_bearer_map) };
        trace_dfc_watchdog((*((*(bearer)).qos)).mux_id, (*(bearer)).bearer_id, (((2 as i32)) as u8));
        spin_lock_bh((((&raw mut (*((*(bearer)).qos)).qos_lock)) as *mut spinlock));
        if (*(bearer)).watchdog_quit {
            break '__lbl_done;
        }
        { let __lp = ((&raw mut (*(bearer)).watchdog_expire_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (*(bearer)).bytes_in_flight = (0 as u32);
        if (!(((*(bearer)).grant_size) != 0)) {
            (*(bearer)).grant_size = (((20480 as i32)) as u32);
            (*(bearer)).grant_thresh = qmi_rmnet_grant_per((*(bearer)).grant_size);
            dfc_bearer_flow_ctl((*((*(bearer)).qos)).vnd_dev, bearer, (*(bearer)).qos);
        } else {
            (*(bearer)).grant_thresh = qmi_rmnet_grant_per((*(bearer)).grant_size);
        }
    } // label: done
    (*(bearer)).watchdog_started = ((0 as i32)) != 0;
    spin_unlock_bh((((&raw mut (*((*(bearer)).qos)).qos_lock)) as *mut spinlock));
}

// source line 272
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_watchdog_add(mut bearer: *mut rmnet_bearer_map) {
    (*(bearer)).watchdog_quit = ((0 as i32)) != 0;
    if (*(bearer)).watchdog_started {
        return;
    }
    (*(bearer)).watchdog_started = ((1 as i32)) != 0;
    mod_timer((((&raw mut (*(bearer)).watchdog)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((50 as i32)) as u32)))));
    trace_dfc_watchdog((*((*(bearer)).qos)).mux_id, (*(bearer)).bearer_id, (((1 as i32)) as u8));
}

// source line 289
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_watchdog_remove(mut bearer: *mut rmnet_bearer_map) {
    (*(bearer)).watchdog_quit = ((1 as i32)) != 0;
    if (!((*(bearer)).watchdog_started)) {
        return;
    }
    timer_delete((((&raw mut (*(bearer)).watchdog)) as *mut timer_list));
    (*(bearer)).watchdog_started = ((0 as i32)) != 0;
    trace_dfc_watchdog((*((*(bearer)).qos)).mux_id, (*(bearer)).bearer_id, (0 as u8));
}

// source line 306
unsafe extern "C" fn qmi_rmnet_bearer_clean(mut qos: *mut qos_info) {
    if !((*(qos)).removed_bearer).is_null() {
        (*((*(qos)).removed_bearer)).watchdog_quit = ((1 as i32)) != 0;
        timer_delete_sync((((&raw mut (*((*(qos)).removed_bearer)).watchdog)) as *mut timer_list));
        ((*((*(qos)).removed_bearer)).ch_switch).timer_quit = ((1 as i32)) != 0;
        timer_delete_sync((((&raw mut ((*((*(qos)).removed_bearer)).ch_switch).guard_timer)) as *mut timer_list));
        kfree((((*(qos)).removed_bearer) as *const core::ffi::c_void));
        (*(qos)).removed_bearer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
    }
}

// source line 318
unsafe extern "C" fn __qmi_rmnet_bearer_get(mut qos_info: *mut qos_info, mut bearer_id: u8) -> *mut rmnet_bearer_map {
    let mut bearer: *mut rmnet_bearer_map = qmi_rmnet_get_bearer_map(qos_info, bearer_id);
    if !(bearer).is_null() {
        { let __lp = ((&raw mut (*(bearer)).flow_ref)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        bearer = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((200u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((200u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut rmnet_bearer_map);
        if (!(!(bearer).is_null())) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
        }
        (*(bearer)).bearer_id = bearer_id;
        (*(bearer)).flow_ref = (1 as i32);
        (*(bearer)).grant_size = (((20480 as i32)) as u32);
        (*(bearer)).grant_thresh = qmi_rmnet_grant_per((*(bearer)).grant_size);
        (*(bearer)).mq_idx = (((255 as i32)) as u32);
        (*(bearer)).ack_mq_idx = (((255 as i32)) as u32);
        (*(bearer)).qos = qos_info;
        timer_init_key((((&raw mut (*(bearer)).watchdog)) as *mut timer_list), Some(qmi_rmnet_watchdog_fn), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
        timer_init_key((((&raw mut ((*(bearer)).ch_switch).guard_timer)) as *mut timer_list), Some(rmnet_ll_guard_fn), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
        list_add((((&raw mut (*(bearer)).list)) as *mut list_head), (((&raw mut (*(qos_info)).bearer_head)) as *mut list_head));
    }
    return bearer;
}

// source line 347
unsafe extern "C" fn __qmi_rmnet_bearer_put(mut dev: *mut net_device, mut qos_info: *mut qos_info, mut bearer: *mut rmnet_bearer_map, mut reset: bool) {
    let mut mq: *mut mq_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mq_map);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    if ((!(bearer).is_null()) && ((({ let __lp = ((&raw mut (*(bearer)).flow_ref)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) == ((0 as i32))))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
                mq = (((((((&raw mut (*(qos_info)).mq)) as *mut mq_map)).wrapping_offset((i) as isize))) as *mut mq_map);
                if (((*(mq)).bearer) != (bearer)) {
                    continue '__kf_loop_1;
                }
                (*(mq)).bearer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
                (*(mq)).is_ll_ch = ((0 as i32)) != 0;
                (*(mq)).drop_on_remove = reset;
                {
                    {
                    }
                    core::arch::asm!("dmb ish", options(nostack));
                }
                qmi_rmnet_flow_control(dev, ((i) as u32), (1 as i32));
                if ((dfc_mode) == ((4 as i32))) {
                    j = ((i).wrapping_add((15 as i32)));
                    qmi_rmnet_flow_control(dev, ((j) as u32), (1 as i32));
                }
            }
        }
        list_del((((&raw mut (*(bearer)).list)) as *mut list_head));
        (*(qos_info)).removed_bearer = bearer;
    }
}

// source line 379
unsafe extern "C" fn __qmi_rmnet_update_mq(mut dev: *mut net_device, mut qos_info: *mut qos_info, mut bearer: *mut rmnet_bearer_map, mut itm: *mut rmnet_flow_map) {
    let mut mq: *mut mq_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mq_map);
    if ((((dfc_mode) == ((4 as i32)))) && ((((*(itm)).mq_idx) == ((0 as u32))))) {
        return;
    }
    mq = (((((((&raw mut (*(qos_info)).mq)) as *mut mq_map)).wrapping_offset(((*(itm)).mq_idx) as isize))) as *mut mq_map);
    if (!(!((*(mq)).bearer).is_null())) {
        (*(mq)).bearer = bearer;
        (*(mq)).is_ll_ch = (((*(bearer)).ch_switch).current_ch) != 0;
        (*(mq)).drop_on_remove = ((0 as i32)) != 0;
        {
            {
            }
            core::arch::asm!("dmb ish", options(nostack));
        }
        if ((dfc_mode) == ((4 as i32))) {
            (*(bearer)).mq_idx = (*(itm)).mq_idx;
            (*(bearer)).ack_mq_idx = (((*(itm)).mq_idx).wrapping_add((((15 as i32)) as u32)));
        } else {
            (*(bearer)).mq_idx = (*(itm)).mq_idx;
        }
        if (!(((*(bearer)).grant_size) != 0)) {
            (*(bearer)).grant_size = (((1 as i32)) as u32);
            (*(bearer)).grant_thresh = qmi_rmnet_grant_per((((1 as i32)) as u32));
        }
        qmi_rmnet_flow_control(dev, (*(itm)).mq_idx, (1 as i32));
        if ((dfc_mode) == ((4 as i32))) {
            qmi_rmnet_flow_control(dev, (*(bearer)).ack_mq_idx, (1 as i32));
        }
    }
}

// source line 416
unsafe extern "C" fn __qmi_rmnet_rebind_flow(mut dev: *mut net_device, mut qos_info: *mut qos_info, mut itm: *mut rmnet_flow_map, mut new_map: *mut rmnet_flow_map) -> i32 {
    let mut bearer: *mut rmnet_bearer_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
    __qmi_rmnet_bearer_put(dev, qos_info, (*(itm)).bearer, ((0 as i32)) != 0);
    bearer = __qmi_rmnet_bearer_get(qos_info, (*(new_map)).bearer_id);
    if (!(!(bearer).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    qmi_rmnet_update_flow_map(itm, new_map);
    (*(itm)).bearer = bearer;
    __qmi_rmnet_update_mq(dev, qos_info, bearer, itm);
    return (0 as i32);
}

// source line 437
unsafe extern "C" fn qmi_rmnet_add_flow(mut dev: *mut net_device, mut tcm: *mut tcmsg, mut qmi: *mut qmi_info) -> i32 {
    let mut qos_info: *mut qos_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qos_info);
    let mut new_map: rmnet_flow_map = core::mem::zeroed::<rmnet_flow_map>();
    let mut itm: *mut rmnet_flow_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_flow_map);
    let mut bearer: *mut rmnet_bearer_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
    let mut tmp_tcm: tcmsg = core::mem::zeroed::<tcmsg>();
    let mut rc: i32 = 0 as i32;
    let mut __ret_do_once: bool = false;
    let mut __ret_once: bool = false;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                qos_info = ((rmnet_get_qos_pt(dev)) as *mut qos_info);
                rc = (0 as i32);
                if (((((!(!(qos_info).is_null()))) || ((!(!(tcm).is_null()))))) || ((((*(tcm)).tcm_handle) >= ((((16 as i32)) as u32))))) {
                    return ((22 as i32)).wrapping_neg();
                }
                { let mut __ret_do_once: bool = (!((!((!((rtnl_is_locked()) != 0))))));
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"RTNL: assertion failed at %s (%d)\n\0".as_ptr()) as *const u8), ((b"qmi_rmnet.c\0".as_ptr()) as *mut u8), (449 as i32));
    __kabi_asm_rmnet_core_qmi_rmnet_8();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
                (new_map).bearer_id = (*(tcm)).tcm__pad1;
                (new_map).flow_id = (*(tcm)).tcm_parent;
                (new_map).ip_type = (*(tcm)).tcm_ifindex;
                (new_map).mq_idx = (*(tcm)).tcm_handle;
                trace_dfc_flow_info((((((&raw mut (*(dev)).name)) as *mut u8)) as *const u8), (new_map).bearer_id, (new_map).flow_id, (new_map).ip_type, (new_map).mq_idx, (1 as i32));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: again
            1 => {
                spin_lock_bh((((&raw mut (*(qos_info)).qos_lock)) as *mut spinlock));
                itm = qmi_rmnet_get_flow_map(qos_info, (new_map).flow_id, (new_map).ip_type);
                if !(itm).is_null() {
                    if (((((*(itm)).bearer_id) as i32)) != ((((new_map).bearer_id) as i32))) {
                        rc = __qmi_rmnet_rebind_flow(dev, qos_info, itm, (((&raw mut (new_map))) as *mut rmnet_flow_map));
                        __kforge_lbl = 2; continue '__kforge_sm;
                    } else {
                        if (((*(itm)).mq_idx) != ((new_map).mq_idx)) {
                            (tmp_tcm).tcm__pad1 = (*(itm)).bearer_id;
                            (tmp_tcm).tcm_parent = (*(itm)).flow_id;
                            (tmp_tcm).tcm_ifindex = (*(itm)).ip_type;
                            (tmp_tcm).tcm_handle = (*(itm)).mq_idx;
                            spin_unlock_bh((((&raw mut (*(qos_info)).qos_lock)) as *mut spinlock));
                            qmi_rmnet_del_flow(dev, (((&raw mut (tmp_tcm))) as *mut tcmsg), qmi);
                            __kforge_lbl = 1; continue '__kforge_sm;
                        } else {
                            __kforge_lbl = 2; continue '__kforge_sm;
                        }
                    }
                }
                itm = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut rmnet_flow_map);
                if (!(!(itm).is_null())) {
                    spin_unlock_bh((((&raw mut (*(qos_info)).qos_lock)) as *mut spinlock));
                    return ((12 as i32)).wrapping_neg();
                }
                qmi_rmnet_update_flow_map(itm, (((&raw mut (new_map))) as *mut rmnet_flow_map));
                list_add((((&raw mut (*(itm)).list)) as *mut list_head), (((&raw mut (*(qos_info)).flow_head)) as *mut list_head));
                bearer = __qmi_rmnet_bearer_get(qos_info, (new_map).bearer_id);
                if (!(!(bearer).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                (*(itm)).bearer = bearer;
                __qmi_rmnet_update_mq(dev, qos_info, bearer, itm);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: done
            2 => {
                spin_unlock_bh((((&raw mut (*(qos_info)).qos_lock)) as *mut spinlock));
                qmi_rmnet_bearer_clean(qos_info);
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 516
unsafe extern "C" fn qmi_rmnet_del_flow(mut dev: *mut net_device, mut tcm: *mut tcmsg, mut qmi: *mut qmi_info) -> i32 {
    let mut qos_info: *mut qos_info = ((rmnet_get_qos_pt(dev)) as *mut qos_info);
    let mut new_map: rmnet_flow_map = core::mem::zeroed::<rmnet_flow_map>();
    let mut itm: *mut rmnet_flow_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_flow_map);
    if (!(!(qos_info).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    { let mut __ret_do_once: bool = (!((!((!((rtnl_is_locked()) != 0))))));
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"RTNL: assertion failed at %s (%d)\n\0".as_ptr()) as *const u8), ((b"qmi_rmnet.c\0".as_ptr()) as *mut u8), (525 as i32));
    __kabi_asm_rmnet_core_qmi_rmnet_9();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
    spin_lock_bh((((&raw mut (*(qos_info)).qos_lock)) as *mut spinlock));
    (new_map).bearer_id = (*(tcm)).tcm__pad1;
    (new_map).flow_id = (*(tcm)).tcm_parent;
    (new_map).ip_type = (*(tcm)).tcm_ifindex;
    itm = qmi_rmnet_get_flow_map(qos_info, (new_map).flow_id, (new_map).ip_type);
    if !(itm).is_null() {
        trace_dfc_flow_info((((((&raw mut (*(dev)).name)) as *mut u8)) as *const u8), (new_map).bearer_id, (new_map).flow_id, (new_map).ip_type, (*(itm)).mq_idx, (0 as i32));
        __qmi_rmnet_bearer_put(dev, qos_info, (*(itm)).bearer, ((1 as i32)) != 0);
        list_del((((&raw mut (*(itm)).list)) as *mut list_head));
        kfree(((itm) as *const core::ffi::c_void));
    }
    if (list_empty((((((&raw mut (*(qos_info)).flow_head)) as *mut list_head)) as *const list_head))) != 0 {
        netif_tx_wake_all_queues(dev);
    }
    spin_unlock_bh((((&raw mut (*(qos_info)).qos_lock)) as *mut spinlock));
    qmi_rmnet_bearer_clean(qos_info);
    return (0 as i32);
}

// source line 561
unsafe extern "C" fn qmi_rmnet_query_flows(mut qmi: *mut qmi_info) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if ((((!((*((((&raw mut (*(qmi)).dfc_clients)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize))).is_null()) && ((!((dfc_qmap) != 0))))) && ((!((*((((&raw mut (*(qmi)).dfc_client_exiting)) as *mut bool)).wrapping_offset((i) as isize)))))) {
                dfc_qmi_query_flow((*((((&raw mut (*(qmi)).dfc_clients)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize)));
            }
        }
    }
}

// source line 572
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_get_bearer_noref(mut qos_info: *mut qos_info, mut bearer_id: u8) -> *mut rmnet_bearer_map {
    let mut bearer: *mut rmnet_bearer_map = __qmi_rmnet_bearer_get(qos_info, bearer_id);
    if !(bearer).is_null() {
        { let __lp = ((&raw mut (*(bearer)).flow_ref)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    return bearer;
}

// source line 614
unsafe extern "C" fn qmi_rmnet_setup_client(mut port: *mut core::ffi::c_void, mut qmi: *mut qmi_info, mut tcm: *mut tcmsg) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut err: i32 = (0 as i32);
    let mut svc: svc_info = core::mem::zeroed::<svc_info>();
    { let mut __ret_do_once: bool = (!((!((!((rtnl_is_locked()) != 0))))));
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"RTNL: assertion failed at %s (%d)\n\0".as_ptr()) as *const u8), ((b"qmi_rmnet.c\0".as_ptr()) as *mut u8), (619 as i32));
    __kabi_asm_rmnet_core_qmi_rmnet_10();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
    idx = (if (((*(tcm)).tcm_handle) == ((0 as u32))) { (0 as i32) } else { (1 as i32) });
    if (!(!(qmi).is_null())) {
        qmi = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((80u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((80u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut qmi_info);
        if (!(!(qmi).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        rmnet_init_qmi_pt(port, ((qmi) as *mut core::ffi::c_void));
        ((*(((port) as *mut rmnet_port))).dfc_pm_notifier).notifier_call = Some(qmi_rmnet_pm_notify_cb);
        register_pm_notifier((((&raw mut (*(((port) as *mut rmnet_port))).dfc_pm_notifier)) as *mut notifier_block));
    }
    (*(qmi)).flag = (*(tcm)).tcm_ifindex;
    (*(qmi)).ps_enabled = ((1 as i32)) != 0;
    (*(qmi)).ps_ext = (((*(qmi)).flag) & ((64 as i32)));
    (svc).instance = (*(tcm)).tcm_handle;
    (svc).ep_type = (*(tcm)).tcm_info;
    (svc).iface_id = (*(tcm)).tcm_parent;
    if ((((((dfc_mode) == ((4 as i32)))) && ((!(!((*((((&raw mut (*(qmi)).dfc_clients)) as *mut *mut core::ffi::c_void)).wrapping_offset((idx) as isize))).is_null()))))) && ((!(!((*((((&raw mut (*(qmi)).dfc_pending)) as *mut *mut core::ffi::c_void)).wrapping_offset((idx) as isize))).is_null())))) {
        if (dfc_qmap) != 0 {
            err = dfc_qmap_client_init(port, idx, (((&raw mut (svc))) as *mut svc_info), qmi);
        } else {
            err = dfc_qmi_client_init(port, idx, (((&raw mut (svc))) as *mut svc_info), qmi);
        }
        (*((((&raw mut (*(qmi)).dfc_client_exiting)) as *mut bool)).wrapping_offset((idx) as isize)) = ((0 as i32)) != 0;
    }
    if ((((((((((*(tcm)).tcm_ifindex) & ((16 as i32)))) != 0) && (((idx) == ((0 as i32)))))) && ((!(!((*(qmi)).wda_client).is_null()))))) && ((!(!((*(qmi)).wda_pending).is_null())))) {
        err = wda_qmi_client_init(port, (((&raw mut (svc))) as *mut svc_info), qmi);
    }
    return err;
}

// source line 666
unsafe extern "C" fn __qmi_rmnet_delete_client(mut port: *mut core::ffi::c_void, mut qmi: *mut qmi_info, mut idx: i32) -> i32 {
    let mut data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    { let mut __ret_do_once: bool = (!((!((!((rtnl_is_locked()) != 0))))));
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"RTNL: assertion failed at %s (%d)\n\0".as_ptr()) as *const u8), ((b"qmi_rmnet.c\0".as_ptr()) as *mut u8), (670 as i32));
    __kabi_asm_rmnet_core_qmi_rmnet_11();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
    if !((*((((&raw mut (*(qmi)).dfc_clients)) as *mut *mut core::ffi::c_void)).wrapping_offset((idx) as isize))).is_null() {
        data = (*((((&raw mut (*(qmi)).dfc_clients)) as *mut *mut core::ffi::c_void)).wrapping_offset((idx) as isize));
    } else {
        if !((*((((&raw mut (*(qmi)).dfc_pending)) as *mut *mut core::ffi::c_void)).wrapping_offset((idx) as isize))).is_null() {
            data = (*((((&raw mut (*(qmi)).dfc_pending)) as *mut *mut core::ffi::c_void)).wrapping_offset((idx) as isize));
        }
    }
    if !(data).is_null() {
        if (dfc_qmap) != 0 {
            dfc_qmap_client_exit(data);
        } else {
            dfc_qmi_client_exit(data);
        }
        (*((((&raw mut (*(qmi)).dfc_clients)) as *mut *mut core::ffi::c_void)).wrapping_offset((idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (*((((&raw mut (*(qmi)).dfc_pending)) as *mut *mut core::ffi::c_void)).wrapping_offset((idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if (((!((qmi_rmnet_has_client(qmi)) != 0))) && ((!((qmi_rmnet_has_pending(qmi)) != 0)))) {
        rmnet_reset_qmi_pt(port);
        kfree(((qmi) as *const core::ffi::c_void));
        return (0 as i32);
    }
    return (1 as i32);
}

// source line 696
unsafe extern "C" fn qmi_rmnet_delete_client(mut port: *mut core::ffi::c_void, mut qmi: *mut qmi_info, mut tcm: *mut tcmsg) {
    let mut idx: i32 = 0 as i32;
    let mut data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    idx = (if (((*(tcm)).tcm_handle) == ((0 as u32))) { (0 as i32) } else { (1 as i32) });
    { let mut __ret_do_once: bool = (!((!((!((rtnl_is_locked()) != 0))))));
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"RTNL: assertion failed at %s (%d)\n\0".as_ptr()) as *const u8), ((b"qmi_rmnet.c\0".as_ptr()) as *mut u8), (704 as i32));
    __kabi_asm_rmnet_core_qmi_rmnet_12();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
    if !((*(qmi)).wda_client).is_null() {
        data = (*(qmi)).wda_client;
    } else {
        if !((*(qmi)).wda_pending).is_null() {
            data = (*(qmi)).wda_pending;
        }
    }
    if ((((idx) == ((0 as i32)))) && (!(data).is_null())) {
        wda_qmi_client_exit(data);
        (*(qmi)).wda_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (*(qmi)).wda_pending = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    } else {
        (*((((&raw mut (*(qmi)).dfc_client_exiting)) as *mut bool)).wrapping_offset((idx) as isize)) = ((1 as i32)) != 0;
        qmi_rmnet_flush_ps_wq();
    }
    __qmi_rmnet_delete_client(port, qmi, idx);
}

// source line 722
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_change_link(mut dev: *mut net_device, mut port: *mut core::ffi::c_void, mut tcm_pt: *mut core::ffi::c_void, mut attr_len: i32) -> i32 {
    let mut qmi: *mut qmi_info = ((rmnet_get_qmi_pt(port)) as *mut qmi_info);
    let mut tcm: *mut tcmsg = ((tcm_pt) as *mut tcmsg);
    let mut nb: *mut notifier_block = (core::ptr::null_mut::<core::ffi::c_void>() as *mut notifier_block);
    let mut wda_data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rc: i32 = (0 as i32);
    match (((((*(tcm)).tcm_family) as i32)) as i128) {
        1 => '__kf_sw_1: {
            if (((((!(!(qmi).is_null()))) || ((!(((dfc_mode) == ((4 as i32)))))))) || ((!(!(qmi_rmnet_has_dfc_client(qmi)).is_null())))) {
                return rc;
            }
            qmi_rmnet_add_flow(dev, tcm, qmi);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if (((!(!(qmi).is_null()))) || ((!(((dfc_mode) == ((4 as i32))))))) {
                return rc;
            }
            qmi_rmnet_del_flow(dev, tcm, qmi);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            dfc_mode = (((*(tcm)).tcm_ifindex) & ((15 as i32)));
            dfc_qmap = (((*(tcm)).tcm_ifindex) & ((32 as i32)));
            dfc_ps_ext = (((*(tcm)).tcm_ifindex) & ((64 as i32)));
            if (((!(((dfc_mode) == ((4 as i32)))))) && ((!(((((*(tcm)).tcm_ifindex) & ((16 as i32)))) != 0)))) {
                return rc;
            }
            if ((qmi_rmnet_setup_client(port, qmi, tcm)) < ((0 as i32))) {
                qmi = ((rmnet_get_qmi_pt(port)) as *mut qmi_info);
                if ((((!(qmi).is_null()) && ((!((qmi_rmnet_has_client(qmi)) != 0))))) && ((!((qmi_rmnet_has_pending(qmi)) != 0)))) {
                    nb = (((&raw mut (*(((port) as *mut rmnet_port))).dfc_pm_notifier)) as *mut notifier_block);
                    unregister_pm_notifier(nb);
                    rmnet_reset_qmi_pt(port);
                    kfree(((qmi) as *const core::ffi::c_void));
                }
                return rc;
            }
            if ((((*(tcm)).tcm_ifindex) & ((16 as i32)))) != 0 {
                qmi_rmnet_work_init(port);
                rmnet_set_powersave_format(port);
            }
            rmnet_ll_wq_init();
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if (!(!(qmi).is_null())) {
                return rc;
            }
            if (((*(tcm)).tcm_handle) == ((0 as u32))) {
                rmnet_clear_powersave_format(port);
                if !((*(qmi)).wda_client).is_null() {
                    wda_data = (*(qmi)).wda_client;
                } else {
                    if !((*(qmi)).wda_pending).is_null() {
                        wda_data = (*(qmi)).wda_pending;
                    }
                }
                wda_qmi_client_release(wda_data);
                qmi_rmnet_work_exit(port);
            }
            qmi_rmnet_delete_client(port, qmi, tcm);
            rmnet_ll_wq_exit();
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            if (!(((*(tcm)).tcm_ifindex) != 0)) {
                return rc;
            }
            qmi_rmnet_scale_factor = (((*(tcm)).tcm_ifindex) as u32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            if (((*(tcm)).tcm_ifindex) >= ((100 as i32))) {
                rmnet_wq_frequency = (((*(tcm)).tcm_ifindex) as u32);
            } else {
                rc = ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if (((((!(!(qmi).is_null()))) || ((!(((dfc_mode) == ((4 as i32)))))))) || ((!(!(qmi_rmnet_has_dfc_client(qmi)).is_null())))) {
                return rc;
            }
            rc = rmnet_ll_switch(dev, tcm, attr_len);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (0 as i32);
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 818
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_qmi_exit(mut qmi_pt: *mut core::ffi::c_void, mut port: *mut core::ffi::c_void) {
    let mut qmi: *mut qmi_info = ((qmi_pt) as *mut qmi_info);
    let mut i: i32 = 0 as i32;
    let mut data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(qmi).is_null())) {
        return;
    }
    { let mut __ret_do_once: bool = (!((!((!((rtnl_is_locked()) != 0))))));
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"RTNL: assertion failed at %s (%d)\n\0".as_ptr()) as *const u8), ((b"qmi_rmnet.c\0".as_ptr()) as *mut u8), (827 as i32));
    __kabi_asm_rmnet_core_qmi_rmnet_13();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
    if !((*(qmi)).wda_client).is_null() {
        data = (*(qmi)).wda_client;
    } else {
        if !((*(qmi)).wda_pending).is_null() {
            data = (*(qmi)).wda_pending;
        }
    }
    wda_qmi_client_release(data);
    qmi_rmnet_work_exit(port);
    rmnet_ll_wq_exit();
    if !(data).is_null() {
        wda_qmi_client_exit(data);
        (*(qmi)).wda_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (*(qmi)).wda_pending = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!((__qmi_rmnet_delete_client(port, qmi, i)) != 0)) {
                return;
            }
        }
    }
}

// source line 851
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_enable_all_flows(mut dev: *mut net_device) {
    let mut qos: *mut qos_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qos_info);
    let mut bearer: *mut rmnet_bearer_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
    let mut do_wake: bool = false;
    qos = ((rmnet_get_qos_pt(dev)) as *mut qos_info);
    if (!(!(qos).is_null())) {
        return;
    }
    spin_lock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
    {
        bearer = { {
}
((((((((*((((&raw mut (*(qos)).bearer_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_bearer_map) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut rmnet_bearer_map = { {
}
(((((((((*(bearer)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_bearer_map) }; bearer = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(bearer)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(qos)).bearer_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            (*(bearer)).seq = (0 as u16);
            (*(bearer)).ack_req = (0 as u8);
            (*(bearer)).bytes_in_flight = (0 as u32);
            (*(bearer)).tcp_bidir = ((0 as i32)) != 0;
            (*(bearer)).rat_switch = ((0 as i32)) != 0;
            qmi_rmnet_watchdog_remove(bearer);
            if (*(bearer)).tx_off {
                continue '__kf_loop_1;
            }
            do_wake = (!(((*(bearer)).grant_size) != 0));
            (*(bearer)).grant_size = (((1 as i32)) as u32);
            (*(bearer)).grant_thresh = qmi_rmnet_grant_per((((1 as i32)) as u32));
            if do_wake {
                dfc_bearer_flow_ctl(dev, bearer, qos);
            }
        }
    }
    spin_unlock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
}

// source line 887
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_all_flows_enabled(mut dev: *mut net_device) -> bool {
    let mut qos: *mut qos_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qos_info);
    let mut bearer: *mut rmnet_bearer_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
    let mut ret: bool = ((1 as i32)) != 0;
    qos = ((rmnet_get_qos_pt(dev)) as *mut qos_info);
    if (!(!(qos).is_null())) {
        return ((1 as i32)) != 0;
    }
    spin_lock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
    {
        bearer = { {
}
((((((((*((((&raw mut (*(qos)).bearer_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_bearer_map) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut rmnet_bearer_map = { {
}
(((((((((*(bearer)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_bearer_map) }; bearer = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(bearer)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(qos)).bearer_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((*(bearer)).grant_size) != 0)) {
                ret = ((0 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
    return ret;
}

// source line 916
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_prepare_ps_bearers(mut dev: *mut net_device, mut num_bearers: *mut u8, mut bearer_id: *mut u8) {
    let mut qos: *mut qos_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qos_info);
    let mut bearer: *mut rmnet_bearer_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
    let mut current_num_bearers: u8 = (0 as u8);
    let mut num_bearers_left: u8 = (0 as u8);
    qos = ((rmnet_get_qos_pt(dev)) as *mut qos_info);
    if (((!(!(qos).is_null()))) || ((!(!(num_bearers).is_null())))) {
        return;
    }
    spin_lock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
    num_bearers_left = (*(num_bearers));
    {
        bearer = { {
}
((((((((*((((&raw mut (*(qos)).bearer_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_bearer_map) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut rmnet_bearer_map = { {
}
(((((((((*(bearer)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_bearer_map) }; bearer = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(bearer)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(qos)).bearer_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((*(bearer)).grant_size) != 0 {
                (*(bearer)).seq = (0 as u16);
                (*(bearer)).ack_req = (0 as u8);
                (*(bearer)).bytes_in_flight = (0 as u32);
                (*(bearer)).tcp_bidir = ((0 as i32)) != 0;
                (*(bearer)).rat_switch = ((0 as i32)) != 0;
                qmi_rmnet_watchdog_remove(bearer);
                (*(bearer)).grant_size = (((1 as i32)) as u32);
                (*(bearer)).grant_thresh = qmi_rmnet_grant_per((((1 as i32)) as u32));
            } else {
                if (num_bearers_left) != 0 {
                    if !(bearer_id).is_null() {
                        (*(bearer_id).wrapping_offset((current_num_bearers) as isize)) = (*(bearer)).bearer_id;
                    }
                    { let __old = current_num_bearers; let __nv = (__old).wrapping_add(1); current_num_bearers = __nv; __old };
                    { let __old = num_bearers_left; let __nv = (__old).wrapping_sub(1); num_bearers_left = __nv; __old };
                } else {
                    { {
}
_printk(((b"\x013DFC: no bearer space\n\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    (*(num_bearers)) = current_num_bearers;
    spin_unlock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
}

// source line 961
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_get_flow_state(mut dev: *mut net_device, mut skb: *mut sk_buff, mut drop: *mut bool, mut is_low_latency: *mut bool) -> bool {
    let mut qos: *mut qos_info = ((rmnet_get_qos_pt(dev)) as *mut qos_info);
    let mut txq: i32 = (((*(skb)).queue_mapping) as i32);
    if ((txq) > ((15 as i32))) {
        { let __old = txq; let __nv = __old.wrapping_sub((15 as i32)); txq = __nv; __nv };
    }
    if core::hint::unlikely((((!(!(qos).is_null()))) || (((txq) >= ((16 as i32)))))) {
        return ((0 as i32)) != 0;
    }
    (*(drop)) = ((((((txq) != ((0 as i32)))) && ((!(!({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut ((*((((&raw mut (*(qos)).mq)) as *mut mq_map)).wrapping_offset((txq) as isize))).bearer)) as *mut *mut rmnet_bearer_map)) as *const *mut rmnet_bearer_map)) as *const *mut rmnet_bearer_map) }).is_null()))))) && (((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut ((*((((&raw mut (*(qos)).mq)) as *mut mq_map)).wrapping_offset((txq) as isize))).drop_on_remove)) as *mut bool)) as *const bool)) as *const bool) }) as i32)) != 0));
    (*(is_low_latency)) = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut ((*((((&raw mut (*(qos)).mq)) as *mut mq_map)).wrapping_offset((txq) as isize))).is_ll_ch)) as *mut bool)) as *const bool)) as *const bool) };
    return ((1 as i32)) != 0;
}

// source line 983
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_burst_fc_check(mut dev: *mut net_device, mut ip_type: i32, mut mark: u32, mut len: u32) {
    let mut qos: *mut qos_info = ((rmnet_get_qos_pt(dev)) as *mut qos_info);
    if (!(!(qos).is_null())) {
        return;
    }
    dfc_qmi_burst_check(dev, qos, ip_type, mark, len);
}

// source line 995
unsafe extern "C" fn _qmi_rmnet_is_tcp_ack(mut skb: *mut sk_buff) -> bool {
    let mut th: *mut tcphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tcphdr);
    let mut ip_hdr_len: i32 = 0 as i32;
    let mut ip_payload_len: i32 = 0 as i32;
    if (((((((*(skb)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32)))) && ((((((*(ip_hdr(((skb) as *const sk_buff)))).protocol) as i32)) == ((6 as i32))))) {
        ip_hdr_len = ((((iphdr::__bf_get_ihl(((ip_hdr(((skb) as *const sk_buff))) as *const iphdr))) as i32)) << (((2 as i32)) as u32));
        ip_payload_len = ((((((((__fswab16((*(ip_hdr(((skb) as *const sk_buff)))).tot_len)) as i32)) as u16)) as i32)).wrapping_sub(ip_hdr_len));
    } else {
        if (((((((*(skb)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32)))) && ((((((*(ipv6_hdr(((skb) as *const sk_buff)))).nexthdr) as i32)) == ((6 as i32))))) {
            ip_hdr_len = (((40u64)) as i32);
            ip_payload_len = ((((((__fswab16((*(ipv6_hdr(((skb) as *const sk_buff)))).payload_len)) as i32)) as u16)) as i32);
        } else {
            return ((0 as i32)) != 0;
        }
    }
    th = ((((*(skb)).data).wrapping_offset((ip_hdr_len) as isize)) as *mut tcphdr);
    if ((ip_payload_len) == (((((tcphdr::__bf_get_doff(((th) as *const tcphdr))) as i32)) << (((2 as i32)) as u32)))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1021
#[inline(always)]
unsafe extern "C" fn qmi_rmnet_is_tcp_ack(mut skb: *mut sk_buff) -> bool {
    if skb_is_tcp_pure_ack(((skb) as *const sk_buff)) {
        return ((1 as i32)) != 0;
    }
    if core::hint::unlikely(_qmi_rmnet_is_tcp_ack(skb)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1034
unsafe extern "C" fn qmi_rmnet_get_queue_sa(mut qos: *mut qos_info, mut skb: *mut sk_buff) -> i32 {
    let mut itm: *mut rmnet_flow_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_flow_map);
    let mut ip_type: i32 = 0 as i32;
    let mut txq: i32 = 0 as i32;
    '__lbl_done: {
        txq = (0 as i32);
        if (((((((((((*(skb)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32)))) && ((((((*(ipv6_hdr(((skb) as *const sk_buff)))).nexthdr) as i32)) == ((58 as i32)))))) && ((((((*(icmp6_hdr(((skb) as *const sk_buff)))).icmp6_type) as i32)) >= ((133 as i32)))))) && ((((((*(icmp6_hdr(((skb) as *const sk_buff)))).icmp6_type) as i32)) <= ((137 as i32))))) {
            return (0 as i32);
        }
        ip_type = (if (((((*(skb)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) { (10 as i32) } else { (2 as i32) });
        spin_lock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
        itm = qmi_rmnet_get_flow_map(qos, (*(skb)).mark, ip_type);
        if core::hint::unlikely((!(!(itm).is_null()))) {
            break '__lbl_done;
        }
        if ((core::hint::likely(!((*(itm)).bearer).is_null())) && ((((qmi_rmnet_is_tcp_ack(skb)) as i32)) != 0)) {
            txq = (((*((*(itm)).bearer)).ack_mq_idx) as i32);
        } else {
            txq = (((*(itm)).mq_idx) as i32);
        }
    } // label: done
    spin_unlock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
    return txq;
    0 as i32
}

// source line 1067
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_get_queue(mut dev: *mut net_device, mut skb: *mut sk_buff) -> i32 {
    let mut qos: *mut qos_info = ((rmnet_get_qos_pt(dev)) as *mut qos_info);
    let mut txq: i32 = (0 as i32);
    let mut ip_type: i32 = (2 as i32);
    let mut itm: *mut rmnet_flow_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_flow_map);
    let mut mark: u32 = (*(skb)).mark;
    if (!(!(qos).is_null())) {
        return (0 as i32);
    }
    if core::hint::likely(((dfc_mode) == ((4 as i32)))) {
        return qmi_rmnet_get_queue_sa(qos, skb);
    }
    ip_type = (if (((((*(skb)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) { (10 as i32) } else { (2 as i32) });
    spin_lock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
    itm = qmi_rmnet_get_flow_map(qos, mark, ip_type);
    if !(itm).is_null() {
        txq = (((*(itm)).mq_idx) as i32);
    }
    spin_unlock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
    return txq;
}

// source line 1094
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_grant_per(mut grant: u32) -> u32 {
    return { let __a: u32 = grant; let __b: u32 = qmi_rmnet_scale_factor; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
}

// source line 1100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_qos_init(mut real_dev: *mut net_device, mut vnd_dev: *mut net_device, mut mux_id: u8) -> *mut core::ffi::c_void {
    let mut qos: *mut qos_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qos_info);
    qos = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((344u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((344u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut qos_info);
    if (!(!(qos).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    (*(qos)).mux_id = mux_id;
    (*(qos)).real_dev = real_dev;
    (*(qos)).vnd_dev = vnd_dev;
    (*(qos)).tran_num = (0 as u32);
    INIT_LIST_HEAD((((&raw mut (*(qos)).flow_head)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(qos)).bearer_head)) as *mut list_head));
    {
        spinlock_check((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
        (*((((&raw mut (*(qos)).qos_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    return ((qos) as *mut core::ffi::c_void);
}

// source line 1121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_qos_exit_pre(mut qos: *mut core::ffi::c_void) {
    let mut qosi: *mut qos_info = ((qos) as *mut qos_info);
    let mut bearer: *mut rmnet_bearer_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
    if (!(!(qos).is_null())) {
        return;
    }
    {
        bearer = { {
}
((((((((*((((&raw mut (*(qosi)).bearer_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_bearer_map) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut rmnet_bearer_map = { {
}
(((((((((*(bearer)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_bearer_map) }; bearer = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(bearer)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(qosi)).bearer_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            (*(bearer)).watchdog_quit = ((1 as i32)) != 0;
            timer_delete_sync((((&raw mut (*(bearer)).watchdog)) as *mut timer_list));
            ((*(bearer)).ch_switch).timer_quit = ((1 as i32)) != 0;
            timer_delete_sync((((&raw mut ((*(bearer)).ch_switch).guard_timer)) as *mut timer_list));
        }
    }
    list_add((((&raw mut (*(qosi)).list)) as *mut list_head), (((&raw mut (qos_cleanup_list))) as *mut list_head));
}

// source line 1140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_qos_exit_post() {
    let mut qos: *mut qos_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qos_info);
    let mut tmp: *mut qos_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qos_info);
    synchronize_rcu();
    {
        { { let __v: *mut qos_info = { {
}
((((((((*((((&raw mut (qos_cleanup_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qos_info) }; qos = __v; __v }; { let __v: *mut qos_info = { {
}
(((((((((*(qos)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qos_info) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut qos_info = tmp; qos = __v; __v }; { let __v: *mut qos_info = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qos_info) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(qos)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (qos_cleanup_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(qos)).list)) as *mut list_head));
            qmi_rmnet_clean_flow_list(qos);
            kfree(((qos) as *const core::ffi::c_void));
        }
    }
}

// source line 1169
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_ps_on_notify(mut port: *mut core::ffi::c_void) {
    let mut tmp: *mut qmi_rmnet_ps_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_rmnet_ps_ind);
    {
        { {  }; { let __v: *mut qmi_rmnet_ps_ind = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*((((&raw mut (ps_list))) as *mut list_head))).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qmi_rmnet_ps_ind) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut qmi_rmnet_ps_ind = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut ((*(tmp)).list).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qmi_rmnet_ps_ind) }; tmp = __v; __v }; }
            if !((((((&raw mut (*(tmp)).list)) as *mut list_head)) != ((((&raw mut (ps_list))) as *mut list_head)))) { break '__kf_loop_1; }
            (((*(tmp)).ps_on_handler).unwrap_unchecked())(port);
        }
    }
}

// source line 1178
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_ps_off_notify(mut port: *mut core::ffi::c_void) {
    let mut tmp: *mut qmi_rmnet_ps_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_rmnet_ps_ind);
    {
        { {  }; { let __v: *mut qmi_rmnet_ps_ind = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*((((&raw mut (ps_list))) as *mut list_head))).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qmi_rmnet_ps_ind) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut qmi_rmnet_ps_ind = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut ((*(tmp)).list).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qmi_rmnet_ps_ind) }; tmp = __v; __v }; }
            if !((((((&raw mut (*(tmp)).list)) as *mut list_head)) != ((((&raw mut (ps_list))) as *mut list_head)))) { break '__kf_loop_1; }
            (((*(tmp)).ps_off_handler).unwrap_unchecked())(port);
        }
    }
}

// source line 1187
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_ps_ind_register(mut port: *mut core::ffi::c_void, mut ps_ind: *mut qmi_rmnet_ps_ind) -> i32 {
    if (((((((!(!(port).is_null()))) || ((!(!(ps_ind).is_null()))))) || ((!(((*(ps_ind)).ps_on_handler).is_some()))))) || ((!(((*(ps_ind)).ps_off_handler).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    list_add_rcu((((&raw mut (*(ps_ind)).list)) as *mut list_head), (((&raw mut (ps_list))) as *mut list_head));
    return (0 as i32);
}

// source line 1201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_ps_ind_deregister(mut port: *mut core::ffi::c_void, mut ps_ind: *mut qmi_rmnet_ps_ind) -> i32 {
    let mut tmp: *mut qmi_rmnet_ps_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_rmnet_ps_ind);
    '__lbl_done: {
        if (((!(!(port).is_null()))) || ((!(!(ps_ind).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        {
            { {  }; { let __v: *mut qmi_rmnet_ps_ind = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*((((&raw mut (ps_list))) as *mut list_head))).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qmi_rmnet_ps_ind) }; tmp = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut qmi_rmnet_ps_ind = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut ((*(tmp)).list).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qmi_rmnet_ps_ind) }; tmp = __v; __v }; }
                if !((((((&raw mut (*(tmp)).list)) as *mut list_head)) != ((((&raw mut (ps_list))) as *mut list_head)))) { break '__kf_loop_1; }
                if ((tmp) == (ps_ind)) {
                    list_del_rcu((((&raw mut (*(ps_ind)).list)) as *mut list_head));
                    break '__lbl_done;
                }
            }
        }
    } // label: done
    return (0 as i32);
    0 as i32
}

// source line 1220
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_set_powersave_mode(mut port: *mut core::ffi::c_void, mut enable: u8, mut num_bearers: u8, mut bearer_id: *mut u8) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut qmi: *mut qmi_info = ((rmnet_get_qmi_pt(port)) as *mut qmi_info);
    if (((!(!(qmi).is_null()))) || ((!(!((*(qmi)).wda_client).is_null())))) {
        return rc;
    }
    rc = wda_set_powersave_mode((*(qmi)).wda_client, enable, num_bearers, bearer_id);
    if ((rc) < ((0 as i32))) {
        { {
}
_printk(((b"\x013%s() failed set powersave mode[%u], err=%d\n\0".as_ptr()) as *const u8), ((b"qmi_rmnet_set_powersave_mode\0".as_ptr()) as *const u8), ((enable) as i32), rc) };
        return rc;
    }
    return (0 as i32);
}

// source line 1241
unsafe extern "C" fn qmi_rmnet_pm_notify_cb(mut notifier: *mut notifier_block, mut pm_event: u64, mut unused: *mut core::ffi::c_void) -> i32 {
    let mut qmi: *mut qmi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_info);
    let mut port: *mut rmnet_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_port);
    let mut num_bearers: u8 = 0 as u8;
    port = { {
}
(((((((notifier) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((2848 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_port) };
    qmi = (((*(port)).qmi_info) as *mut qmi_info);
    trace_dfc_pm_event(((pm_event) as i32));
    match ((pm_event) as i128) {
        3 => '__kf_sw_1: {
            cancel_delayed_work_sync((((&raw mut (*(rmnet_work)).work)) as *mut delayed_work));
            if (!((*(qmi)).ps_enabled)) {
                (*(qmi)).ps_ignore_grant = ((1 as i32)) != 0;
                (*(qmi)).ps_enabled = ((1 as i32)) != 0;
                rmnet_module_hook_aps_data_inactive();
                {
                    {
                    }
                    core::arch::asm!("dmb ish", options(nostack));
                }
                num_bearers = (((32u64)) as u8);
                memset((((((&raw mut (ps_bearer_id))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (32u64));
                rmnet_prepare_ps_bearers(((port) as *mut core::ffi::c_void), (((&raw mut (num_bearers))) as *mut u8), (((&raw mut (ps_bearer_id))) as *mut u8));
                if (dfc_qmap) != 0 {
                    dfc_qmap_set_powersave((((1 as i32)) as u8), num_bearers, (((&raw mut (ps_bearer_id))) as *mut u8));
                } else {
                    qmi_rmnet_set_powersave_mode(((port) as *mut core::ffi::c_void), (((1 as i32)) as u8), num_bearers, (((&raw mut (ps_bearer_id))) as *mut u8));
                }
                if (rmnet_get_powersave_notif(((port) as *mut core::ffi::c_void))) != 0 {
                    qmi_rmnet_ps_on_notify(((port) as *mut core::ffi::c_void));
                }
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            clear_bit((0 as i64), (((((&raw mut (*(qmi)).ps_work_active)) as *mut u64)) as *mut u64));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 1292
unsafe extern "C" fn qmi_rmnet_work_restart(mut port: *mut core::ffi::c_void) {
    rcu_read_lock();
    if (!(rmnet_work_quit)) {
        queue_delayed_work(rmnet_ps_wq, (((&raw mut (*(rmnet_work)).work)) as *mut delayed_work), (0 as u64));
    }
    rcu_read_unlock();
}

// source line 1300
unsafe extern "C" fn qmi_rmnet_check_stats(mut work: *mut work_struct) {
    let mut real_work: *mut rmnet_powersave_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_powersave_work);
    let mut qmi: *mut qmi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_info);
    let mut rxd: u64 = 0 as u64;
    let mut txd: u64 = 0 as u64;
    let mut rx: u64 = 0 as u64;
    let mut tx: u64 = 0 as u64;
    let mut dl_msg_active: bool = false;
    '__lbl_end: {
        real_work = { {
}
(((((((to_delayed_work(work)) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_powersave_work) };
        if core::hint::unlikely((((!(!(real_work).is_null()))) || ((!(!((*(real_work)).port).is_null()))))) {
            return;
        }
        qmi = ((rmnet_get_qmi_pt((*(real_work)).port)) as *mut qmi_info);
        if core::hint::unlikely((!(!(qmi).is_null()))) {
            return;
        }
        rmnet_get_packets((*(real_work)).port, (((&raw mut (rx))) as *mut u64), (((&raw mut (tx))) as *mut u64));
        rxd = ((rx).wrapping_sub((*(real_work)).old_rx_pkts));
        txd = ((tx).wrapping_sub((*(real_work)).old_tx_pkts));
        (*(real_work)).old_rx_pkts = rx;
        (*(real_work)).old_tx_pkts = tx;
        dl_msg_active = (*(qmi)).dl_msg_active;
        (*(qmi)).dl_msg_active = ((0 as i32)) != 0;
        if (*(qmi)).ps_enabled {
            (*(qmi)).ps_ignore_grant = ((0 as i32)) != 0;
            if ((qmi_rmnet_set_powersave_mode((*(real_work)).port, (0 as u8), (0 as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) < ((0 as i32))) {
                break '__lbl_end;
            }
            (*(qmi)).ps_enabled = ((0 as i32)) != 0;
            qmi_rmnet_query_flows(qmi);
            if (rmnet_get_powersave_notif((*(real_work)).port)) != 0 {
                qmi_rmnet_ps_off_notify((*(real_work)).port);
            }
            break '__lbl_end;
        }
        if (((!((rxd) != 0))) && ((!((txd) != 0)))) {
            if (((!(dl_msg_active))) && ((!(rmnet_all_flows_enabled((*(real_work)).port))))) {
                break '__lbl_end;
            }
            if ((qmi_rmnet_set_powersave_mode((*(real_work)).port, (((1 as i32)) as u8), (0 as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) < ((0 as i32))) {
                break '__lbl_end;
            }
            (*(qmi)).ps_enabled = ((1 as i32)) != 0;
            (*(qmi)).ps_ignore_grant = ((1 as i32)) != 0;
            clear_bit((0 as i64), (((((&raw mut (*(qmi)).ps_work_active)) as *mut u64)) as *mut u64));
            rmnet_enable_all_flows((*(real_work)).port);
            if (rmnet_get_powersave_notif((*(real_work)).port)) != 0 {
                qmi_rmnet_ps_on_notify((*(real_work)).port);
            }
            return;
        }
    } // label: end
    rcu_read_lock();
    if (!(rmnet_work_quit)) {
        queue_delayed_work(rmnet_ps_wq, (((&raw mut (*(real_work)).work)) as *mut delayed_work), msecs_to_jiffies(rmnet_wq_frequency));
    }
    rcu_read_unlock();
}

// source line 1385
unsafe extern "C" fn qmi_rmnet_check_stats_2(mut work: *mut work_struct) {
    let mut real_work: *mut rmnet_powersave_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_powersave_work);
    let mut qmi: *mut qmi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_info);
    let mut rxd: u64 = 0 as u64;
    let mut txd: u64 = 0 as u64;
    let mut rx: u64 = 0 as u64;
    let mut tx: u64 = 0 as u64;
    let mut num_bearers: u8 = 0 as u8;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        real_work = { {
}
(((((((to_delayed_work(work)) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_powersave_work) };
        if core::hint::unlikely((!(!((*(real_work)).port).is_null()))) {
            return;
        }
        qmi = ((rmnet_get_qmi_pt((*(real_work)).port)) as *mut qmi_info);
        if core::hint::unlikely((!(!(qmi).is_null()))) {
            return;
        }
        rmnet_get_packets((*(real_work)).port, (((&raw mut (rx))) as *mut u64), (((&raw mut (tx))) as *mut u64));
        rxd = ((rx).wrapping_sub((*(real_work)).old_rx_pkts));
        txd = ((tx).wrapping_sub((*(real_work)).old_tx_pkts));
        (*(real_work)).old_rx_pkts = rx;
        (*(real_work)).old_tx_pkts = tx;
        if (*(qmi)).ps_enabled {
            (*(qmi)).ps_ignore_grant = ((0 as i32)) != 0;
            if (dfc_qmap) != 0 {
                rc = dfc_qmap_set_powersave((0 as u8), (0 as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
            } else {
                rc = qmi_rmnet_set_powersave_mode((*(real_work)).port, (0 as u8), (0 as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
            }
            if (rc) != 0 {
                break '__lbl_end;
            }
            (*(qmi)).ps_enabled = ((0 as i32)) != 0;
            if (rmnet_get_powersave_notif((*(real_work)).port)) != 0 {
                qmi_rmnet_ps_off_notify((*(real_work)).port);
            }
            break '__lbl_end;
        }
        if (((!((rxd) != 0))) && ((!((txd) != 0)))) {
            (*(qmi)).ps_ignore_grant = ((1 as i32)) != 0;
            (*(qmi)).ps_enabled = ((1 as i32)) != 0;
            rmnet_module_hook_aps_data_inactive();
            clear_bit((0 as i64), (((((&raw mut (*(qmi)).ps_work_active)) as *mut u64)) as *mut u64));
            {
                {
                }
                core::arch::asm!("dmb ish", options(nostack));
            }
            num_bearers = (((32u64)) as u8);
            memset((((((&raw mut (ps_bearer_id))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (32u64));
            rmnet_prepare_ps_bearers((*(real_work)).port, (((&raw mut (num_bearers))) as *mut u8), (((&raw mut (ps_bearer_id))) as *mut u8));
            if (dfc_qmap) != 0 {
                dfc_qmap_set_powersave((((1 as i32)) as u8), num_bearers, (((&raw mut (ps_bearer_id))) as *mut u8));
            } else {
                qmi_rmnet_set_powersave_mode((*(real_work)).port, (((1 as i32)) as u8), num_bearers, (((&raw mut (ps_bearer_id))) as *mut u8));
            }
            if (rmnet_get_powersave_notif((*(real_work)).port)) != 0 {
                qmi_rmnet_ps_on_notify((*(real_work)).port);
            }
            return;
        }
    } // label: end
    rcu_read_lock();
    if (!(rmnet_work_quit)) {
        queue_delayed_work(rmnet_ps_wq, (((&raw mut (*(real_work)).work)) as *mut delayed_work), msecs_to_jiffies(rmnet_wq_frequency));
    }
    rcu_read_unlock();
}

// source line 1465
unsafe extern "C" fn qmi_rmnet_work_set_active(mut port: *mut core::ffi::c_void, mut status: i32) {
    let mut qmi: *mut qmi_info = ((rmnet_get_qmi_pt(port)) as *mut qmi_info);
    if core::hint::unlikely((!(!(qmi).is_null()))) {
        return;
    }
    if (status) != 0 {
        set_bit((0 as i64), (((((&raw mut (*(qmi)).ps_work_active)) as *mut u64)) as *mut u64));
    } else {
        clear_bit((0 as i64), (((((&raw mut (*(qmi)).ps_work_active)) as *mut u64)) as *mut u64));
    }
}

// source line 1479
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_work_init(mut port: *mut core::ffi::c_void) {
    if !(rmnet_ps_wq).is_null() {
        return;
    }
    rmnet_ps_wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"rmnet_powersave_work\0".as_ptr()) as *const u8), (((288 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"rmnet_powersave_work\0".as_ptr()) as *const u8), (((288 as i32)) as u32), (1 as i32));
}
_res } };
    if (!(!(rmnet_ps_wq).is_null())) {
        return;
    }
    rmnet_work = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((112u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((112u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut rmnet_powersave_work);
    if (!(!(rmnet_work).is_null())) {
        destroy_workqueue(rmnet_ps_wq);
        rmnet_ps_wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
        return;
    }
    if (dfc_ps_ext) != 0 {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut (*(rmnet_work)).work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut (*(rmnet_work)).work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(rmnet_work)).work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (*(rmnet_work)).work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(qmi_rmnet_check_stats_2);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut (*(rmnet_work)).work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    } else {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut (*(rmnet_work)).work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut (*(rmnet_work)).work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(rmnet_work)).work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (*(rmnet_work)).work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(qmi_rmnet_check_stats);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut (*(rmnet_work)).work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    (*(rmnet_work)).port = port;
    rmnet_get_packets((*(rmnet_work)).port, (((&raw mut (*(rmnet_work)).old_rx_pkts)) as *mut u64), (((&raw mut (*(rmnet_work)).old_tx_pkts)) as *mut u64));
    rmnet_work_quit = ((0 as i32)) != 0;
    qmi_rmnet_work_set_active((*(rmnet_work)).port, (0 as i32));
    rmnet_work_inited = ((1 as i32)) != 0;
}

// source line 1513
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_work_maybe_restart(mut port: *mut core::ffi::c_void, mut desc: *mut core::ffi::c_void, mut skb: *mut sk_buff) {
    let mut qmi: *mut qmi_info = ((rmnet_get_qmi_pt(port)) as *mut qmi_info);
    if core::hint::unlikely((((!(!(qmi).is_null()))) || ((!(rmnet_work_inited))))) {
        return;
    }
    if (!(test_and_set_bit((0 as i64), (((((&raw mut (*(qmi)).ps_work_active)) as *mut u64)) as *mut u64)))) {
        (*(qmi)).ps_ignore_grant = ((0 as i32)) != 0;
        qmi_rmnet_work_restart(port);
        if ((!(desc).is_null()) || (!(skb).is_null())) {
            rmnet_module_hook_aps_data_active(((desc) as *mut rmnet_frag_descriptor), skb);
        }
    }
}

// source line 1531
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_work_exit(mut port: *mut core::ffi::c_void) {
    if (((!(!(rmnet_ps_wq).is_null()))) || ((!(!(rmnet_work).is_null())))) {
        return;
    }
    rmnet_work_quit = ((1 as i32)) != 0;
    synchronize_rcu();
    unregister_pm_notifier((((&raw mut (*(((port) as *mut rmnet_port))).dfc_pm_notifier)) as *mut notifier_block));
    rmnet_work_inited = ((0 as i32)) != 0;
    cancel_delayed_work_sync((((&raw mut (*(rmnet_work)).work)) as *mut delayed_work));
    destroy_workqueue(rmnet_ps_wq);
    qmi_rmnet_work_set_active(port, (0 as i32));
    rmnet_ps_wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    kfree(((rmnet_work) as *const core::ffi::c_void));
    rmnet_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_powersave_work);
}

// source line 1551
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_set_dl_msg_active(mut port: *mut core::ffi::c_void) {
    let mut qmi: *mut qmi_info = ((rmnet_get_qmi_pt(port)) as *mut qmi_info);
    if core::hint::unlikely((!(!(qmi).is_null()))) {
        return;
    }
    (*(qmi)).dl_msg_active = ((1 as i32)) != 0;
}

// source line 1563
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_flush_ps_wq() {
    if !(rmnet_ps_wq).is_null() {
        { let mut _wq: *mut workqueue_struct = rmnet_ps_wq;
__flush_workqueue(_wq);
 };
    }
}

// source line 1569
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qmi_rmnet_ignore_grant(mut port: *mut core::ffi::c_void) -> bool {
    let mut qmi: *mut qmi_info = ((rmnet_get_qmi_pt(port)) as *mut qmi_info);
    if core::hint::unlikely((!(!(qmi).is_null()))) {
        return ((0 as i32)) != 0;
    }
    return (*(qmi)).ps_ignore_grant;
}

