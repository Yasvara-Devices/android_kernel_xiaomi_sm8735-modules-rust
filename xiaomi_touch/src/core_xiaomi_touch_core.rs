// ===========================================================================
// LAYER 1: Module Core Logic — xiaomi_touch_core
// Source: qcom/opensource/touch-drivers/xiaomi/xiaomi_touch_core.c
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
    pub static mut xiaomi_touch: xiaomi_touch = unsafe { core::mem::zeroed() };
    pub static mut xiaomi_touch_temp_thread: *mut task_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    pub static mut pid: i32 = ((1 as i32)).wrapping_neg();
    #[unsafe(no_mangle)]
    pub static mut nl_sk: *mut sock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sock);
    pub static xiaomi_touch_of_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 120u8;
__init[0].compatible[1] = 105u8;
__init[0].compatible[2] = 97u8;
__init[0].compatible[3] = 111u8;
__init[0].compatible[4] = 109u8;
__init[0].compatible[5] = 105u8;
__init[0].compatible[6] = 45u8;
__init[0].compatible[7] = 116u8;
__init[0].compatible[8] = 111u8;
__init[0].compatible[9] = 117u8;
__init[0].compatible[10] = 99u8;
__init[0].compatible[11] = 104u8;
__init } };
    pub static mut xiaomi_touch_device_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(xiaomi_touch_probe);
__init.remove = Some(xiaomi_touch_remove);
__init.driver.name = ((b"xiaomi-touch\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (xiaomi_touch_of_match))) as *const of_device_id);
__init } };
}
use __globals::xiaomi_touch;
use __globals::xiaomi_touch_temp_thread;
use __globals::pid;
pub use __globals::nl_sk;
use __globals::xiaomi_touch_of_match;
use __globals::xiaomi_touch_device_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, xiaomi_touch_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, xiaomi_touch_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_add_common_data_to_buf: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad add_common_data_to_buf ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_get_raw_data_base: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad get_raw_data_base ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_notify_raw_data_update: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad notify_raw_data_update ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_get_bms_temp_common: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad get_bms_temp_common ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_enable_temperature_detection_func: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad enable_temperature_detection_func ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_register_touch_panel: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad register_touch_panel ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_unregister_touch_panel: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad unregister_touch_panel ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_schedule_resume_suspend_work: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad schedule_resume_suspend_work ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_xiaomi_register_panel_notifier: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad xiaomi_register_panel_notifier ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_xiaomi_unregister_panel_notifier: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad xiaomi_unregister_panel_notifier ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_xiaomi_touch_mievent_report_int: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad xiaomi_touch_mievent_report_int ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_xiaomi_touch_mievent_report_str: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad xiaomi_touch_mievent_report_str ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_nfc_to_touch_event: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad nfc_to_touch_event ; .previous");

// source line 25
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sendnlmsg(mut message: u8) {
    let mut skb_1: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nlh: *mut nlmsghdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlmsghdr);
    let mut len: i32 = (((32 as u32)) as i32);
    let mut slen: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    if (((!(!(nl_sk).is_null()))) || ((!((pid) != 0)))) {
        return;
    }
    skb_1 = alloc_skb(((len) as u32), (3264 as u32));
    if (!(!(skb_1).is_null())) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: alloc_skb error\n\0".as_ptr()) as *const u8), ((b"sendnlmsg\0".as_ptr()) as *const u8), (40 as i32)) };
            }
        }
        return;
    }
    slen = (((1u64)) as i32);
    nlh = nlmsg_put(skb_1, (0 as u32), (0 as u32), (0 as i32), (16 as i32), (0 as i32));
    ((*((((((&raw mut (*(skb_1)).cb)) as *mut [u8; 48])) as *mut netlink_skb_parms)))).portid = (0 as u32);
    ((*((((((&raw mut (*(skb_1)).cb)) as *mut [u8; 48])) as *mut netlink_skb_parms)))).dst_group = (0 as u32);
    memcpy((((((nlh) as *mut u8)).wrapping_offset(((((16 as u64)) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (message))) as *mut u8)) as *const core::ffi::c_void), ((slen) as u64));
    ret = netlink_unicast(nl_sk, skb_1, ((pid) as u32), (64 as i32));
    if (!((ret) != 0)) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: send msg from kernel to usespace failed ret 0x%x\n\0".as_ptr()) as *const u8), ((b"sendnlmsg\0".as_ptr()) as *const u8), (55 as i32), ret) };
            }
        }
    }
}

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nl_data_ready(mut __skb: *mut sk_buff) {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nlh: *mut nlmsghdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlmsghdr);
    let mut str: [u8; 100] = { let mut __init: [u8; 100] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    skb = skb_get(__skb);
    if (((*(skb)).len) >= ((16 as u32))) {
        nlh = nlmsg_hdr(((skb) as *const sk_buff));
        memcpy((((((&raw mut (str))) as *mut u8)) as *mut core::ffi::c_void), (((((((nlh) as *mut u8)).wrapping_offset(((((16 as u64)) as i32)) as isize)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (100u64));
        pid = (((*(nlh)).nlmsg_pid) as i32);
        kfree_skb(skb);
    }
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: netlink socket, pid =%d, msg = %d\n\0".as_ptr()) as *const u8), ((b"nl_data_ready\0".as_ptr()) as *const u8), (72 as i32), pid, (((*((((&raw mut (str))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) };
        }
    }
}

// source line 75
#[unsafe(no_mangle)]
pub unsafe extern "C" fn netlink_init() -> i32 {
    let mut netlink_cfg: netlink_kernel_cfg = core::mem::zeroed::<netlink_kernel_cfg>();
    memset((((((&raw mut (netlink_cfg))) as *mut netlink_kernel_cfg)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    (netlink_cfg).groups = (0 as u32);
    (netlink_cfg).flags = (0 as u32);
    (netlink_cfg).input = Some(nl_data_ready);
    nl_sk = netlink_kernel_create((((&raw mut (init_net))) as *mut net), (24 as i32), (((&raw mut (netlink_cfg))) as *mut netlink_kernel_cfg));
    if (!(!(nl_sk).is_null())) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: create netlink socket error\n\0".as_ptr()) as *const u8), ((b"netlink_init\0".as_ptr()) as *const u8), (85 as i32)) };
            }
        }
        return (1 as i32);
    }
    return (0 as i32);
}

// source line 92
#[unsafe(no_mangle)]
pub unsafe extern "C" fn netlink_exit() {
    if ((nl_sk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sock))) {
        netlink_kernel_release(nl_sk);
        nl_sk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sock);
    }
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: self module exited\n\0".as_ptr()) as *const u8), ((b"netlink_exit\0".as_ptr()) as *const u8), (99 as i32)) };
        }
    }
}

// source line 102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kzalloc_retry(mut size: u64, mut retry: i32) -> *mut core::ffi::c_void {
    let mut p: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__kf_loop_1: while ((retry) > ((0 as i32))) {
        { let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old };
        p = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } };
        if !(p).is_null() {
            return p;
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kzalloc_free(mut p: *mut core::ffi::c_void) {
    kfree(((p) as *const core::ffi::c_void));
}

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kvzalloc_retry(mut size: u64, mut retry: i32) -> *mut core::ffi::c_void {
    let mut p: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__kf_loop_1: while ((retry) > ((0 as i32))) {
        { let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old };
        p = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } };
        if !(p).is_null() {
            return p;
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kvzalloc_free(mut p: *mut core::ffi::c_void) {
    kvfree(((p) as *const core::ffi::c_void));
}

// source line 137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_xiaomi_touch_data(mut touch_id: i8) -> *mut xiaomi_touch_data {
    if ((((((touch_id) as i32)) < ((0 as i32)))) || (((((touch_id) as i32)) >= ((2 as i32))))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: touch id %d hasn't select, return!\0".as_ptr()) as *const u8), ((b"get_xiaomi_touch_data\0".as_ptr()) as *const u8), (140 as i32), ((touch_id) as i32)) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_data);
    } else {
        if (!(((((((xiaomi_touch).panel_register_mask) as i32)) & ((((1 as i32)) << ((((touch_id) as i32)) as u32))))) != 0)) {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: panel in touch id %d hasn't register, return!\0".as_ptr()) as *const u8), ((b"get_xiaomi_touch_data\0".as_ptr()) as *const u8), (144 as i32), ((touch_id) as i32)) };
                }
            }
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_data);
        }
    }
    return (((((((&raw mut (xiaomi_touch).xiaomi_touch_data)) as *mut xiaomi_touch_data)).wrapping_offset((touch_id) as isize))) as *mut xiaomi_touch_data);
}

// source line 150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_xiaomi_touch_driver_param(mut touch_id: i8) -> *mut xiaomi_touch_driver_param {
    if ((((((touch_id) as i32)) < ((0 as i32)))) || (((((touch_id) as i32)) >= ((2 as i32))))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: touch id %d hasn't select, return!\0".as_ptr()) as *const u8), ((b"get_xiaomi_touch_driver_param\0".as_ptr()) as *const u8), (153 as i32), ((touch_id) as i32)) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_driver_param);
    } else {
        if (!(((((((xiaomi_touch).panel_register_mask) as i32)) & ((((1 as i32)) << ((((touch_id) as i32)) as u32))))) != 0)) {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: panel in touch id %d hasn't register, return!\0".as_ptr()) as *const u8), ((b"get_xiaomi_touch_driver_param\0".as_ptr()) as *const u8), (157 as i32), ((touch_id) as i32)) };
                }
            }
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_driver_param);
        }
    }
    return (((((((&raw mut (xiaomi_touch).xiaomi_touch_driver_param)) as *mut xiaomi_touch_driver_param)).wrapping_offset((touch_id) as isize))) as *mut xiaomi_touch_driver_param);
}

// source line 163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn notify_xiaomi_touch(mut xiaomi_touch_data: *mut xiaomi_touch_data, mut r#type: u32) {
    let mut client_private_data: *mut private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut private_data);
    if (!(!(xiaomi_touch_data).is_null())) {
        return;
    }
    spin_lock((((&raw mut (*(xiaomi_touch_data)).private_data_lock)) as *mut spinlock));
    {
        { {  }; { let __v: *mut private_data = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*((((&raw mut (*(xiaomi_touch_data)).private_data_list)) as *mut list_head))).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut private_data) }; client_private_data = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut private_data = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut ((*(client_private_data)).node).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut private_data) }; client_private_data = __v; __v }; }
            if !((((((&raw mut (*(client_private_data)).node)) as *mut list_head)) != ((((&raw mut (*(xiaomi_touch_data)).private_data_list)) as *mut list_head)))) { break '__kf_loop_1; }
            {
                if ((current_log_level) >= ((((5 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_V][%s:%d]: notify xiaomi-touch data update, client private data is %p\0".as_ptr()) as *const u8), ((b"notify_xiaomi_touch\0".as_ptr()) as *const u8), (174 as i32), client_private_data) };
                }
            }
            __wake_up((((&raw mut (*(client_private_data)).poll_wait_queue_head)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            if ((r#type) == ((0 as u32))) {
                __wake_up((((&raw mut (*(client_private_data)).poll_wait_queue_head_for_cmd)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            } else {
                if ((r#type) == ((((1 as i32)) as u32))) {
                    __wake_up((((&raw mut (*(client_private_data)).poll_wait_queue_head_for_frame)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                } else {
                    if ((r#type) == ((((2 as i32)) as u32))) {
                        __wake_up((((&raw mut (*(client_private_data)).poll_wait_queue_head_for_raw)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    }
                }
            }
        }
    }
    spin_unlock((((&raw mut (*(xiaomi_touch_data)).private_data_lock)) as *mut spinlock));
}

// source line 190
#[unsafe(no_mangle)]
pub unsafe extern "C" fn add_common_data_to_buf(mut touch_id: i8, mut cmd: u32, mut mode: u32, mut length: i32, mut data: *mut i32) {
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = get_xiaomi_touch_data(touch_id);
    let mut common_data: *mut common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut common_data);
    if (!(!(xiaomi_touch_data).is_null())) {
        return;
    }
    {
        if ((current_log_level) >= ((((4 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: add touch id %d common mode: %d to buffer:%d\0".as_ptr()) as *const u8), ((b"add_common_data_to_buf\0".as_ptr()) as *const u8), (202 as i32), ((touch_id) as i32), mode, atomic_read((((((&raw mut (*(xiaomi_touch_data)).common_data_buf_index)) as *mut atomic_t)) as *const atomic_t))) };
        }
    }
    mutex_lock((((&raw mut (*(xiaomi_touch_data)).common_data_buf_lock)) as *mut mutex));
    common_data = (((((((&raw mut (*(xiaomi_touch_data)).common_data_buf)) as *mut common_data)).wrapping_offset((atomic_read((((((&raw mut (*(xiaomi_touch_data)).common_data_buf_index)) as *mut atomic_t)) as *const atomic_t))) as isize))) as *mut common_data);
    (*(common_data)).touch_id = touch_id;
    (*(common_data)).cmd = ((cmd) as u8);
    (*(common_data)).mode = ((mode) as u16);
    (*(common_data)).data_len = ((length) as u16);
    memcpy((((((&raw mut (*(common_data)).data_buf)) as *mut i32)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), ((((length) as u64)).wrapping_mul((4u64))));
    atomic_inc((((&raw mut (*(xiaomi_touch_data)).common_data_buf_index)) as *mut atomic_t));
    if ((atomic_read((((((&raw mut (*(xiaomi_touch_data)).common_data_buf_index)) as *mut atomic_t)) as *const atomic_t))) >= ((10 as i32))) {
        atomic_set((((&raw mut (*(xiaomi_touch_data)).common_data_buf_index)) as *mut atomic_t), (0 as i32));
    }
    mutex_unlock((((&raw mut (*(xiaomi_touch_data)).common_data_buf_lock)) as *mut mutex));
    notify_xiaomi_touch(xiaomi_touch_data, (0 as u32));
}

// source line 222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_raw_data_base(mut touch_id: i8) -> *mut core::ffi::c_void {
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = get_xiaomi_touch_data(touch_id);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(xiaomi_touch_data).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if (!(!((*(xiaomi_touch_data)).frame_data_mmap_base).is_null())) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: touch id %d copy data failed, xiaomi_touch_data %p, base %p\0".as_ptr()) as *const u8), ((b"get_raw_data_base\0".as_ptr()) as *const u8), (235 as i32), ((touch_id) as i32), xiaomi_touch_data, (*(xiaomi_touch_data)).frame_data_mmap_base) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    base = ((((*(xiaomi_touch_data)).frame_data_mmap_base) as *mut u8).wrapping_offset((((((atomic_read((((((&raw mut (*(xiaomi_touch_data)).frame_data_buf_index)) as *mut atomic_t)) as *const atomic_t))) as u32)).wrapping_mul((*(xiaomi_touch_data)).frame_data_size))) as isize) as *mut core::ffi::c_void);
    return base;
}

// source line 246
#[unsafe(no_mangle)]
pub unsafe extern "C" fn notify_raw_data_update(mut touch_id: i8) {
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = get_xiaomi_touch_data(touch_id);
    if (!(!(xiaomi_touch_data).is_null())) {
        return;
    }
    atomic_inc((((&raw mut (*(xiaomi_touch_data)).frame_data_buf_index)) as *mut atomic_t));
    if ((atomic_read((((((&raw mut (*(xiaomi_touch_data)).frame_data_buf_index)) as *mut atomic_t)) as *const atomic_t))) >= ((((*(xiaomi_touch_data)).frame_data_buf_size) as i32))) {
        atomic_set((((&raw mut (*(xiaomi_touch_data)).frame_data_buf_index)) as *mut atomic_t), (0 as i32));
    }
    notify_xiaomi_touch(xiaomi_touch_data, (((1 as i32)) as u32));
}

// source line 262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_bms_temp_common() -> i32 {
    let mut battery: *mut power_supply = (core::ptr::null_mut::<core::ffi::c_void>() as *mut power_supply);
    let mut prop: power_supply_propval = core::mem::zeroed::<power_supply_propval>();
    let mut ret: i32 = 0 as i32;
    battery = power_supply_get_by_name(((b"battery\0".as_ptr()) as *const u8));
    if (!(!(battery).is_null())) {
        battery = power_supply_get_by_name(((b"bms\0".as_ptr()) as *const u8));
        if (!(!(battery).is_null())) {
            {
                if ((current_log_level) >= ((((3 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: can't find bms and battery\0".as_ptr()) as *const u8), ((b"get_bms_temp_common\0".as_ptr()) as *const u8), (272 as i32)) };
                }
            }
            return ((1000 as i32)).wrapping_neg();
        }
    }
    ret = power_supply_get_property(battery, (((53 as i32)) as u32), (((&raw mut (prop))) as *mut power_supply_propval));
    if (ret) != 0 {
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: can't read battery temp\0".as_ptr()) as *const u8), ((b"get_bms_temp_common\0".as_ptr()) as *const u8), (279 as i32)) };
            }
        }
        return ((1000 as i32)).wrapping_neg();
    }
    return (prop).intval;
}

// source line 302
unsafe extern "C" fn xiaomi_touch_temp_thread_func(mut data: *mut core::ffi::c_void) -> i32 {
    let mut temp_n: i32 = 0 as i32;
    let mut cur_temp0: i32 = 0 as i32;
    let mut cur_temp: i32 = 0 as i32;
    let mut temp_id: *mut common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut common_data);
    let mut touch_id: i8 = 0 as i8;
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_data);
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_driver_param);
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __x: i32 = 0 as i32;
    let mut __x__2: i32 = 0 as i32;
    static mut last_temp: i32 = (1000 as i32);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                temp_n = (0 as i32);
                cur_temp = (0 as i32);
                temp_id = ((data) as *mut common_data);
                touch_id = (*(temp_id)).touch_id;
                xiaomi_touch_data = get_xiaomi_touch_data(touch_id);
                xiaomi_touch_driver_param = get_xiaomi_touch_driver_param(touch_id);
                {
                    if ((current_log_level) >= ((((3 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: enter, touch id %d\n\0".as_ptr()) as *const u8), ((b"xiaomi_touch_temp_thread_func\0".as_ptr()) as *const u8), (314 as i32), ((touch_id) as i32)) };
                    }
                }
                if (((((!(!(xiaomi_touch_data).is_null()))) || ((!(!(xiaomi_touch_driver_param).is_null()))))) || ((!((((*(xiaomi_touch_driver_param)).hardware_operation).set_thermal_temp).is_some())))) {
                    return ((1 as i32)).wrapping_neg();
                }
                '__kf_loop_1: while (!(kthread_should_stop())) {
                    { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((atomic_read((((((&raw mut (*(xiaomi_touch_data)).temp_detect_ready)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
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
        __int = prepare_to_wait_event((((&raw mut (*(xiaomi_touch_data)).temp_detect_wait_queue)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (atomic_read((((((&raw mut (*(xiaomi_touch_data)).temp_detect_ready)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            break '__kf_loop_202;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (atomic_read((((((&raw mut (*(xiaomi_touch_data)).temp_detect_ready)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (*(xiaomi_touch_data)).temp_detect_wait_queue)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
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
                    if (atomic_read((((((&raw mut (*(xiaomi_touch_data)).temp_detect_ready)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                        cur_temp0 = get_bms_temp_common();
                        cur_temp = { let __a: i32 = ((cur_temp0).wrapping_add((5 as i32))); let __b: i32 = (10 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
                        if (((((({ let mut __x: i32 = cur_temp0;
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) < ((1000 as i32)))) && ((((*(xiaomi_touch_driver_param)).hardware_operation).set_thermal_temp).is_some()))) && ((({ let mut __x__2: i32 = ((cur_temp).wrapping_sub(last_temp));
(if ((__x__2) < ((0 as i32))) { (__x__2).wrapping_neg() } else { __x__2 }) }) >= (((((*(xiaomi_touch_driver_param)).hardware_param).temp_change_value) as i32))))) {
                            ((((*(xiaomi_touch_driver_param)).hardware_operation).set_thermal_temp).unwrap_unchecked())(cur_temp, ((0 as i32)) != 0);
                            add_common_data_to_buf((0 as i8), (0 as u32), (((1094 as i32)) as u32), (1 as i32), (((&raw mut (cur_temp))) as *mut i32));
                            last_temp = cur_temp;
                        }
                        if ((xiaomi_touch).charging_status) != 0 {
                            temp_n = (5 as i32);
                        } else {
                            temp_n = (10 as i32);
                        }
                        {
                            if ((current_log_level) >= ((((4 as i32)) as u32))) {
                                { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: cur_temp0:%d, last_temp:%d, sleep %dms\0".as_ptr()) as *const u8), ((b"xiaomi_touch_temp_thread_func\0".as_ptr()) as *const u8), (352 as i32), cur_temp0, last_temp, ((temp_n).wrapping_mul((1000 as i32)))) };
                            }
                        }
                        msleep(((((temp_n).wrapping_mul((1000 as i32)))) as u32));
                    }
                }
                {
                    if ((current_log_level) >= ((((3 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: exit\0".as_ptr()) as *const u8), ((b"xiaomi_touch_temp_thread_func\0".as_ptr()) as *const u8), (356 as i32)) };
                    }
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn enable_temperature_detection_func(mut is_resume: bool) {
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = get_xiaomi_touch_data((0 as i8));
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = get_xiaomi_touch_driver_param((0 as i8));
    {
        if ((current_log_level) >= ((((5 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_V][%s:%d]: enter\0".as_ptr()) as *const u8), ((b"enable_temperature_detection_func\0".as_ptr()) as *const u8), (392 as i32)) };
        }
    }
    if (((((!(!(xiaomi_touch_data).is_null()))) || ((!(!(xiaomi_touch_driver_param).is_null()))))) || ((!((((*(xiaomi_touch_driver_param)).hardware_operation).set_thermal_temp).is_some())))) {
        return;
    }
    if is_resume {
        atomic_set((((&raw mut (*(xiaomi_touch_data)).temp_detect_ready)) as *mut atomic_t), (1 as i32));
        {
            if ((current_log_level) >= ((((4 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: start detect temperature\0".as_ptr()) as *const u8), ((b"enable_temperature_detection_func\0".as_ptr()) as *const u8), (399 as i32)) };
            }
        }
    } else {
        atomic_set((((&raw mut (*(xiaomi_touch_data)).temp_detect_ready)) as *mut atomic_t), (0 as i32));
        {
            if ((current_log_level) >= ((((4 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: stop detect temperature\0".as_ptr()) as *const u8), ((b"enable_temperature_detection_func\0".as_ptr()) as *const u8), (402 as i32)) };
            }
        }
    }
    __wake_up((((&raw mut (*(xiaomi_touch_data)).temp_detect_wait_queue)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 449
#[unsafe(no_mangle)]
pub unsafe extern "C" fn register_touch_panel(mut dev: *mut device, mut touch_id: i8, mut hardware_param: *mut hardware_param, mut hardware_operation: *mut hardware_operation) -> i32 {
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_driver_param);
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_data);
    let mut alloc_size: u32 = 0 as u32;
    let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err_out: {
        xiaomi_touch_driver_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_driver_param);
        xiaomi_touch_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_data);
        alloc_size = (0 as u32);
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: enter\0".as_ptr()) as *const u8), ((b"register_touch_panel\0".as_ptr()) as *const u8), (457 as i32)) };
            }
        }
        if ((((((touch_id) as i32)) < ((0 as i32)))) || (((((touch_id) as i32)) >= ((2 as i32))))) {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: touch id error, please check it!\0".as_ptr()) as *const u8), ((b"register_touch_panel\0".as_ptr()) as *const u8), (459 as i32)) };
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        if ((((((xiaomi_touch).panel_register_mask) as i32)) & ((((1 as i32)) << ((((touch_id) as i32)) as u32))))) != 0 {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: touch id %d has register, stop register again!\0".as_ptr()) as *const u8), ((b"register_touch_panel\0".as_ptr()) as *const u8), (465 as i32), ((touch_id) as i32)) };
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        if !(hardware_param).is_null() {
            xiaomi_touch_driver_param = (((((((&raw mut (xiaomi_touch).xiaomi_touch_driver_param)) as *mut xiaomi_touch_driver_param)).wrapping_offset((touch_id) as isize))) as *mut xiaomi_touch_driver_param);
            (*(xiaomi_touch_driver_param)).touch_id = touch_id;
            memcpy((((((&raw mut (*(xiaomi_touch_driver_param)).hardware_param)) as *mut hardware_param)) as *mut core::ffi::c_void), ((hardware_param) as *const core::ffi::c_void), (214u64));
        } else {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: param is null\0".as_ptr()) as *const u8), ((b"register_touch_panel\0".as_ptr()) as *const u8), (477 as i32)) };
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        if !(hardware_operation).is_null() {
            memcpy((((((&raw mut (*(xiaomi_touch_driver_param)).hardware_operation)) as *mut hardware_operation)) as *mut core::ffi::c_void), ((hardware_operation) as *const core::ffi::c_void), (264u64));
        }
        xiaomi_touch_create_proc(xiaomi_touch_driver_param);
        xiaomi_touch_data = (((((((&raw mut (xiaomi_touch).xiaomi_touch_data)) as *mut xiaomi_touch_data)).wrapping_offset((touch_id) as isize))) as *mut xiaomi_touch_data);
        memset(((xiaomi_touch_data) as *mut core::ffi::c_void), (0 as i32), (10664u64));
        (*(xiaomi_touch_data)).touch_id = touch_id;
        {
            spinlock_check((((&raw mut (*(xiaomi_touch_data)).private_data_lock)) as *mut spinlock));
            (*((((&raw mut (*(xiaomi_touch_data)).private_data_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
        }
        {
            __mutex_init((((&raw mut (*(xiaomi_touch_data)).common_data_buf_lock)) as *mut mutex), ((b"&xiaomi_touch_data->common_data_buf_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        (*(xiaomi_touch_data)).frame_data_size = (((((((*(hardware_param)).frame_data_page_size) as u64)).wrapping_mul((4096 as u64)))) as u32);
        (*(xiaomi_touch_data)).frame_data_buf_size = (*(hardware_param)).frame_data_buf_size;
        (*(xiaomi_touch_data)).raw_data_size = (((((((*(hardware_param)).raw_data_page_size) as u64)).wrapping_mul((4096 as u64)))) as u32);
        (*(xiaomi_touch_data)).raw_data_buf_size = (*(hardware_param)).raw_data_buf_size;
        atomic_set((((&raw mut (*(xiaomi_touch_data)).temp_detect_ready)) as *mut atomic_t), (1 as i32));
        (*(xiaomi_touch_data)).frame_data_mmap_phy_base = (0 as u64);
        alloc_size = (((*(xiaomi_touch_data)).frame_data_size).wrapping_mul((((*(xiaomi_touch_data)).frame_data_buf_size) as u32)));
        {
            if ((current_log_level) >= ((((4 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: alloc size = %d, frame data size %d, frame data page size %d, frame data buf size %d\0".as_ptr()) as *const u8), ((b"register_touch_panel\0".as_ptr()) as *const u8), (513 as i32), alloc_size, (*(xiaomi_touch_data)).frame_data_size, (((*(hardware_param)).frame_data_page_size) as i32), (((*(hardware_param)).frame_data_buf_size) as i32)) };
            }
        }
        if (alloc_size) != 0 {
            (*(xiaomi_touch_data)).frame_data_mmap_base = kzalloc_retry(((alloc_size) as u64), (3 as i32));
            if (!(!((*(xiaomi_touch_data)).frame_data_mmap_base).is_null())) {
                {
                    if ((current_log_level) >= ((((1 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: touch id %d alloc frame data memory failed!\0".as_ptr()) as *const u8), ((b"register_touch_panel\0".as_ptr()) as *const u8), (519 as i32), ((touch_id) as i32)) };
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            {
                if ((current_log_level) >= ((((4 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: frame data base %p, size %u\0".as_ptr()) as *const u8), ((b"register_touch_panel\0".as_ptr()) as *const u8), (523 as i32), (*(xiaomi_touch_data)).frame_data_mmap_base, alloc_size) };
                }
            }
            (*(xiaomi_touch_data)).frame_data_mmap_phy_base = virt_to_phys((((*(xiaomi_touch_data)).frame_data_mmap_base) as *const core::ffi::c_void));
        }
        (*(xiaomi_touch_data)).raw_data_mmap_phy_base = (0 as u64);
        alloc_size = (((*(xiaomi_touch_data)).raw_data_size).wrapping_mul((((*(xiaomi_touch_data)).raw_data_buf_size) as u32)));
        {
            if ((current_log_level) >= ((((4 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: alloc size = %d, raw data size %d, raw data page size %d, raw data buf size %d\0".as_ptr()) as *const u8), ((b"register_touch_panel\0".as_ptr()) as *const u8), (536 as i32), alloc_size, (*(xiaomi_touch_data)).raw_data_size, (((*(hardware_param)).raw_data_page_size) as i32), (((*(hardware_param)).raw_data_buf_size) as i32)) };
            }
        }
        if (alloc_size) != 0 {
            (*(xiaomi_touch_data)).raw_data_mmap_base = kzalloc_retry(((alloc_size) as u64), (3 as i32));
            if (!(!((*(xiaomi_touch_data)).raw_data_mmap_base).is_null())) {
                {
                    if ((current_log_level) >= ((((1 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: touch id %d alloc raw data memory failed!\0".as_ptr()) as *const u8), ((b"register_touch_panel\0".as_ptr()) as *const u8), (542 as i32), ((touch_id) as i32)) };
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            {
                if ((current_log_level) >= ((((4 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: raw data base %p, size %u\0".as_ptr()) as *const u8), ((b"register_touch_panel\0".as_ptr()) as *const u8), (546 as i32), (*(xiaomi_touch_data)).raw_data_mmap_base, alloc_size) };
                }
            }
            (*(xiaomi_touch_data)).raw_data_mmap_phy_base = virt_to_phys((((*(xiaomi_touch_data)).raw_data_mmap_base) as *const core::ffi::c_void));
        }
        (*(xiaomi_touch_data)).event_wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"xiaomi-touch-event-queue\0".as_ptr()) as *const u8), (((50 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"xiaomi-touch-event-queue\0".as_ptr()) as *const u8), (((50 as i32)) as u32), (1 as i32));
}
_res } };
        if (!(!((*(xiaomi_touch_data)).event_wq).is_null())) {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: ERROR: Cannot create work thread\0".as_ptr()) as *const u8), ((b"register_touch_panel\0".as_ptr()) as *const u8), (555 as i32)) };
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        (*(xiaomi_touch_data)).poll_data = ((kzalloc_retry((39u64), (3 as i32))) as *mut htc_ic_polldata);
        if (!(!((*(xiaomi_touch_data)).poll_data).is_null())) {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: alloc poll data memory is failed!\0".as_ptr()) as *const u8), ((b"register_touch_panel\0".as_ptr()) as *const u8), (563 as i32)) };
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        INIT_LIST_HEAD((((&raw mut (*(xiaomi_touch_data)).private_data_list)) as *mut list_head));
        if ((!(hardware_operation).is_null()) && (!(hardware_param).is_null())) {
            if ((*(hardware_operation)).ic_get_lockdown_info).is_some() {
                (((*(hardware_operation)).ic_get_lockdown_info).unwrap_unchecked())((((&raw mut (*(hardware_param)).lockdown_info)) as *mut u8));
            }
            {
                if ((current_log_level) >= ((((3 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: x_resolution=%d, y_resolution=%d, rx_num=%d, tx_num=%d, super_resolution_factor=%d, frame_data_page_size=%d, frame_data_buf_size=%d, raw_data_page_size=%d, raw_data_buf_size=%d, config_file_name=%s, driver_version=%s, fw_version=%s, lockdown={0x%02X, 0x%02X, 0x%02X, 0x%02X, 0x%02X, 0x%02X, 0x%02X, 0x%02X}\0".as_ptr()) as *const u8), ((b"register_touch_panel\0".as_ptr()) as *const u8), (601 as i32), (((*(hardware_param)).x_resolution) as i32), (((*(hardware_param)).y_resolution) as i32), (((*(hardware_param)).rx_num) as i32), (((*(hardware_param)).tx_num) as i32), (((*(hardware_param)).super_resolution_factor) as i32), (((*(hardware_param)).frame_data_page_size) as i32), (((*(hardware_param)).frame_data_buf_size) as i32), (((*(hardware_param)).raw_data_page_size) as i32), (((*(hardware_param)).raw_data_buf_size) as i32), (((&raw mut (*(hardware_param)).config_file_name)) as *mut u8), (((&raw mut (*(hardware_param)).driver_version)) as *mut u8), (((&raw mut (*(hardware_param)).fw_version)) as *mut u8), (((*((((&raw mut (*(hardware_param)).lockdown_info)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(hardware_param)).lockdown_info)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(hardware_param)).lockdown_info)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (*(hardware_param)).lockdown_info)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (*(hardware_param)).lockdown_info)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (*(hardware_param)).lockdown_info)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32), (((*((((&raw mut (*(hardware_param)).lockdown_info)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as i32), (((*((((&raw mut (*(hardware_param)).lockdown_info)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32)) };
                }
            }
        }
        xiaomi_touch_init_touch_mode(touch_id, dev);
        { let __lp = ((&raw mut (xiaomi_touch).panel_register_mask)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((touch_id) as i32)) as u32))) as u8))); *__lp = __nv; __nv };
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: current panel_register_mask is %d\0".as_ptr()) as *const u8), ((b"register_touch_panel\0".as_ptr()) as *const u8), (609 as i32), (((xiaomi_touch).panel_register_mask) as i32)) };
            }
        }
        if ((!(hardware_operation).is_null()) && (((*(hardware_operation)).set_thermal_temp).is_some())) {
            {
                if ((current_log_level) >= ((((3 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: startup temperature detect thread\0".as_ptr()) as *const u8), ((b"register_touch_panel\0".as_ptr()) as *const u8), (613 as i32)) };
                }
            }
            xiaomi_touch_temp_thread = kthread_create_on_node(Some(xiaomi_touch_temp_thread_func), (((((&raw mut (*(xiaomi_touch_data)).touch_id)) as *mut i8)) as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), ((b"xiaomi_touch_temp_thread\0".as_ptr()) as *mut u8));
            if __kforge_is_err(((xiaomi_touch_temp_thread) as *const core::ffi::c_void)) {
                {
                    if ((current_log_level) >= ((((1 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: Failed to create xiaomi_touch_temp_thread\0".as_ptr()) as *const u8), ((b"register_touch_panel\0".as_ptr()) as *const u8), (619 as i32)) };
                    }
                }
                break '__lbl_err_out;
            }
            {
                __init_waitqueue_head((((&raw mut (*(xiaomi_touch_data)).temp_detect_wait_queue)) as *mut wait_queue_head), ((b"&xiaomi_touch_data->temp_detect_wait_queue\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
            }
            wake_up_process(xiaomi_touch_temp_thread);
        }
        return (0 as i32);
    } // label: err_out
    if ((xiaomi_touch_temp_thread) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct))) {
        kthread_stop(xiaomi_touch_temp_thread);
    }
    return (0 as i32);
    0 as i32
}

// source line 646
#[unsafe(no_mangle)]
pub unsafe extern "C" fn unregister_touch_panel(mut touch_id: i8) {
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_data);
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_driver_param);
    if (!(((((((xiaomi_touch).panel_register_mask) as i32)) & ((((1 as i32)) << ((((touch_id) as i32)) as u32))))) != 0)) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: touch id %d didn't register, break unregister!\0".as_ptr()) as *const u8), ((b"unregister_touch_panel\0".as_ptr()) as *const u8), (652 as i32), ((touch_id) as i32)) };
            }
        }
        return;
    }
    xiaomi_touch_data = get_xiaomi_touch_data(touch_id);
    if !(xiaomi_touch_data).is_null() {
        kzalloc_free((*(xiaomi_touch_data)).frame_data_mmap_base);
        (*(xiaomi_touch_data)).frame_data_mmap_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (*(xiaomi_touch_data)).frame_data_mmap_phy_base = (0 as u64);
        kzalloc_free((*(xiaomi_touch_data)).raw_data_mmap_base);
        (*(xiaomi_touch_data)).raw_data_mmap_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (*(xiaomi_touch_data)).raw_data_mmap_phy_base = (0 as u64);
    }
    xiaomi_touch_remove_proc(touch_id);
    xiaomi_touch_driver_param = get_xiaomi_touch_driver_param(touch_id);
    memset((((((&raw mut (*(xiaomi_touch_driver_param)).hardware_param)) as *mut hardware_param)) as *mut core::ffi::c_void), (0 as i32), (214u64));
    memset((((((&raw mut (*(xiaomi_touch_driver_param)).hardware_operation)) as *mut hardware_operation)) as *mut core::ffi::c_void), (0 as i32), (264u64));
    if !(xiaomi_touch_data).is_null() {
        kzalloc_free((((*(xiaomi_touch_data)).poll_data) as *mut core::ffi::c_void));
        (*(xiaomi_touch_data)).poll_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut htc_ic_polldata);
    }
    { let __lp = ((&raw mut (xiaomi_touch).panel_register_mask)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((((touch_id) as i32)) as u32))))) as u8))); *__lp = __nv; __nv };
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: current panel_register_mask is %d\0".as_ptr()) as *const u8), ((b"unregister_touch_panel\0".as_ptr()) as *const u8), (687 as i32), (((xiaomi_touch).panel_register_mask) as i32)) };
        }
    }
    if ((xiaomi_touch_temp_thread) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct))) {
        atomic_set((((&raw mut (*(xiaomi_touch_data)).temp_detect_ready)) as *mut atomic_t), (0 as i32));
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: stop detect temperature\0".as_ptr()) as *const u8), ((b"unregister_touch_panel\0".as_ptr()) as *const u8), (693 as i32)) };
            }
        }
    }
}

// source line 699
unsafe extern "C" fn xiaomi_touch_resume_work(mut work: *mut work_struct) {
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((10488 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut xiaomi_touch_data) };
    let mut touch_id: i8 = (*(xiaomi_touch_data)).touch_id;
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = get_xiaomi_touch_driver_param(touch_id);
    let mut value: i32 = (0 as i32);
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: touch id %d enter\0".as_ptr()) as *const u8), ((b"xiaomi_touch_resume_work\0".as_ptr()) as *const u8), (710 as i32), ((touch_id) as i32)) };
        }
    }
    if (((!(!(xiaomi_touch_data).is_null()))) || ((!(!(xiaomi_touch_driver_param).is_null())))) {
        return;
    }
    if (!((*(xiaomi_touch_data)).is_suspend)) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: touch id %d is resume, stop resume\0".as_ptr()) as *const u8), ((b"xiaomi_touch_resume_work\0".as_ptr()) as *const u8), (714 as i32), ((touch_id) as i32)) };
            }
        }
        return;
    }
    {
        let mut ts: timespec64 = core::mem::zeroed::<timespec64>();
        let mut tm: tm = core::mem::zeroed::<tm>();
        let mut time_ns: i64 = ktime_get();
        ktime_get_real_ts64((((&raw mut (ts))) as *mut timespec64));
        time64_to_tm((ts).tv_sec, (0 as i32), (((&raw mut (tm))) as *mut tm));
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: %s[ktime:utc] [%llu.%llu : %ld-%02d-%02d %02d:%02d:%02d.%06lu]\n\0".as_ptr()) as *const u8), ((b"xiaomi_touch_resume_work\0".as_ptr()) as *const u8), (717 as i32), ((b"\0".as_ptr()) as *mut u8), { let __a: i64 = time_ns; let __b: i64 = (((1000000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, { let __a: i64 = { let __a: i64 = time_ns; let __b: i64 = (((1000000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }; let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, (((tm).tm_year).wrapping_add((((1900 as i32)) as i64))), (((tm).tm_mon).wrapping_add((1 as i32))), (tm).tm_mday, (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (ts).tv_nsec; let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) };
            }
        }
    }
    if (((*(xiaomi_touch_driver_param)).hardware_operation).ic_resume_suspend).is_some() {
        ((((*(xiaomi_touch_driver_param)).hardware_operation).ic_resume_suspend).unwrap_unchecked())(((1 as i32)) != 0, xiaomi_get_gesture_type(touch_id));
    }
    add_common_data_to_buf(touch_id, (0 as u32), (((27 as i32)) as u32), (1 as i32), (((&raw mut (value))) as *mut i32));
    add_common_data_to_buf(touch_id, (0 as u32), (((1010 as i32)) as u32), (1 as i32), (((&raw mut (xiaomi_touch).charging_status)) as *mut i32));
    if (((*(xiaomi_touch_driver_param)).hardware_operation).ic_set_charge_state).is_some() {
        ((((*(xiaomi_touch_driver_param)).hardware_operation).ic_set_charge_state).unwrap_unchecked())((xiaomi_touch).charging_status);
    }
    (*(xiaomi_touch_data)).is_suspend = ((0 as i32)) != 0;
}

// source line 740
unsafe extern "C" fn xiaomi_touch_suspend_work(mut work: *mut work_struct) {
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((10456 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut xiaomi_touch_data) };
    let mut touch_id: i8 = (*(xiaomi_touch_data)).touch_id;
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = get_xiaomi_touch_driver_param(touch_id);
    let mut value: i32 = (1 as i32);
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: touch id %d enter\0".as_ptr()) as *const u8), ((b"xiaomi_touch_suspend_work\0".as_ptr()) as *const u8), (756 as i32), ((touch_id) as i32)) };
        }
    }
    if (((!(!(xiaomi_touch_data).is_null()))) || ((!(!(xiaomi_touch_driver_param).is_null())))) {
        return;
    }
    if (*(xiaomi_touch_data)).is_suspend {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: touch id %d is suspend, stop suspend\0".as_ptr()) as *const u8), ((b"xiaomi_touch_suspend_work\0".as_ptr()) as *const u8), (760 as i32), ((touch_id) as i32)) };
            }
        }
        return;
    }
    {
        let mut ts: timespec64 = core::mem::zeroed::<timespec64>();
        let mut tm: tm = core::mem::zeroed::<tm>();
        let mut time_ns: i64 = ktime_get();
        ktime_get_real_ts64((((&raw mut (ts))) as *mut timespec64));
        time64_to_tm((ts).tv_sec, (0 as i32), (((&raw mut (tm))) as *mut tm));
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: %s[ktime:utc] [%llu.%llu : %ld-%02d-%02d %02d:%02d:%02d.%06lu]\n\0".as_ptr()) as *const u8), ((b"xiaomi_touch_suspend_work\0".as_ptr()) as *const u8), (763 as i32), ((b"\0".as_ptr()) as *mut u8), { let __a: i64 = time_ns; let __b: i64 = (((1000000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, { let __a: i64 = { let __a: i64 = time_ns; let __b: i64 = (((1000000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }; let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, (((tm).tm_year).wrapping_add((((1900 as i32)) as i64))), (((tm).tm_mon).wrapping_add((1 as i32))), (tm).tm_mday, (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (ts).tv_nsec; let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) };
            }
        }
    }
    if (((*(xiaomi_touch_driver_param)).hardware_operation).ic_resume_suspend).is_some() {
        ((((*(xiaomi_touch_driver_param)).hardware_operation).ic_resume_suspend).unwrap_unchecked())(((0 as i32)) != 0, xiaomi_get_gesture_type(touch_id));
    }
    if (((*(xiaomi_touch_driver_param)).hardware_operation).display_suspend_ready).is_some() {
        ((((*(xiaomi_touch_driver_param)).hardware_operation).display_suspend_ready).unwrap_unchecked())();
    }
    add_common_data_to_buf(touch_id, (0 as u32), (((27 as i32)) as u32), (1 as i32), (((&raw mut (value))) as *mut i32));
    (*(xiaomi_touch_data)).is_suspend = ((1 as i32)) != 0;
    xiaomi_touch_set_finger_qos(touch_id, ((0 as i32)) != 0);
}

// source line 797
unsafe extern "C" fn xiaomi_touch_suspend_tddi(mut touch_id: i8) {
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = get_xiaomi_touch_data(touch_id);
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = get_xiaomi_touch_driver_param(touch_id);
    let mut value: i32 = (1 as i32);
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: touch id %d enter\0".as_ptr()) as *const u8), ((b"xiaomi_touch_suspend_tddi\0".as_ptr()) as *const u8), (804 as i32), ((touch_id) as i32)) };
        }
    }
    if (((!(!(xiaomi_touch_data).is_null()))) || ((!(!(xiaomi_touch_driver_param).is_null())))) {
        return;
    }
    if (*(xiaomi_touch_data)).is_suspend {
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: touch id %d already suspend, skip\0".as_ptr()) as *const u8), ((b"xiaomi_touch_suspend_tddi\0".as_ptr()) as *const u8), (814 as i32), ((touch_id) as i32)) };
            }
        }
        return;
    }
    {
        let mut ts: timespec64 = core::mem::zeroed::<timespec64>();
        let mut tm: tm = core::mem::zeroed::<tm>();
        let mut time_ns: i64 = ktime_get();
        ktime_get_real_ts64((((&raw mut (ts))) as *mut timespec64));
        time64_to_tm((ts).tv_sec, (0 as i32), (((&raw mut (tm))) as *mut tm));
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: %s[ktime:utc] [%llu.%llu : %ld-%02d-%02d %02d:%02d:%02d.%06lu]\n\0".as_ptr()) as *const u8), ((b"xiaomi_touch_suspend_tddi\0".as_ptr()) as *const u8), (817 as i32), ((b"\0".as_ptr()) as *mut u8), { let __a: i64 = time_ns; let __b: i64 = (((1000000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, { let __a: i64 = { let __a: i64 = time_ns; let __b: i64 = (((1000000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }; let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, (((tm).tm_year).wrapping_add((((1900 as i32)) as i64))), (((tm).tm_mon).wrapping_add((1 as i32))), (tm).tm_mday, (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (ts).tv_nsec; let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) };
            }
        }
    }
    if (((*(xiaomi_touch_driver_param)).hardware_operation).ic_resume_suspend).is_some() {
        ((((*(xiaomi_touch_driver_param)).hardware_operation).ic_resume_suspend).unwrap_unchecked())(((0 as i32)) != 0, xiaomi_get_gesture_type(touch_id));
    }
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: suspend to thp\0".as_ptr()) as *const u8), ((b"xiaomi_touch_suspend_tddi\0".as_ptr()) as *const u8), (823 as i32)) };
        }
    }
    add_common_data_to_buf(touch_id, (0 as u32), (((27 as i32)) as u32), (1 as i32), (((&raw mut (value))) as *mut i32));
    (*(xiaomi_touch_data)).is_suspend = ((1 as i32)) != 0;
    xiaomi_touch_set_finger_qos(touch_id, ((0 as i32)) != 0);
}

// source line 881
unsafe extern "C" fn xiaomi_drm_panel_notifier_callback(mut tag: u32, mut notification: *mut panel_event_notification, mut client_data: *mut core::ffi::c_void) {
    let mut touch_id: i64 = ((client_data) as i64);
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = get_xiaomi_touch_data(((touch_id) as i8));
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = get_xiaomi_touch_driver_param(((touch_id) as i8));
    if (((!(!(notification).is_null()))) || (((((touch_id) < ((0 as i64)))) || (((touch_id) >= ((((2 as i32)) as i64))))))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: Invalid data. notification %p, touch_id %ld\0".as_ptr()) as *const u8), ((b"xiaomi_drm_panel_notifier_callback\0".as_ptr()) as *const u8), (895 as i32), notification, touch_id) };
            }
        }
        return;
    }
    if (((*(notification)).notif_type) < ((((4 as i32)) as u32))) {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: Notification type:%d, early_trigger:%d\0".as_ptr()) as *const u8), ((b"xiaomi_drm_panel_notifier_callback\0".as_ptr()) as *const u8), (901 as i32), (*(notification)).notif_type, ((((*(notification)).notif_data).early_trigger) as i32)) };
        }
    }
    match (((*(notification)).notif_type) as i128) {
        2 => '__kf_sw_1: {
            if ((((((*(notification)).notif_data).early_trigger) as i32)) == ((0 as i32))) {
                resume_skip = ((0 as i32)) != 0;
                {
                    if ((current_log_level) >= ((((3 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: TDDI_FB_BLANK_UNBLAN\0".as_ptr()) as *const u8), ((b"xiaomi_drm_panel_notifier_callback\0".as_ptr()) as *const u8), (908 as i32)) };
                    }
                }
                schedule_resume_suspend_work(((touch_id) as i8), ((1 as i32)) != 0);
            }
            break '__kf_sw_1;
        },
        1 | 3 => '__kf_sw_1: {
            if ((((((*(notification)).notif_data).early_trigger) as i32)) == ((1 as i32))) {
                { let mut _wq: *mut workqueue_struct = (*(xiaomi_touch_data)).event_wq;
__flush_workqueue(_wq);
 };
                {
                    if ((current_log_level) >= ((((3 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: TDDI_FB_BLANK %s\0".as_ptr()) as *const u8), ((b"xiaomi_drm_panel_notifier_callback\0".as_ptr()) as *const u8), (928 as i32), (if (((*(notification)).notif_type) == ((((3 as i32)) as u32))) { ((b"LP\0".as_ptr()) as *mut u8) } else { ((b"POWER DOWN\0".as_ptr()) as *mut u8) })) };
                    }
                }
                resume_skip = ((1 as i32)) != 0;
                {
                    if ((current_log_level) >= ((((3 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: resume skip = %d\0".as_ptr()) as *const u8), ((b"xiaomi_drm_panel_notifier_callback\0".as_ptr()) as *const u8), (930 as i32), ((resume_skip) as i32)) };
                    }
                }
                xiaomi_touch_suspend_tddi(((touch_id) as i8));
            }
            if ((((((*(notification)).notif_data).early_trigger) as i32)) == ((0 as i32))) {
                if (((*(xiaomi_touch_driver_param)).hardware_operation).display_suspend_ready).is_some() {
                    ((((*(xiaomi_touch_driver_param)).hardware_operation).display_suspend_ready).unwrap_unchecked())();
                }
                if (((((((*(notification)).notif_type) == ((((3 as i32)) as u32)))) && (((((*(xiaomi_touch_data)).is_suspend) as i32)) != 0))) && ((((*(xiaomi_touch_driver_param)).hardware_operation).ic_gesture_rearm).is_some())) {
                    let mut ret: i32 = ((((*(xiaomi_touch_driver_param)).hardware_operation).ic_gesture_rearm).unwrap_unchecked())();
                    {
                        if ((current_log_level) >= ((((3 as i32)) as u32))) {
                            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: touch id %d gesture re-arm after LP ret %d\0".as_ptr()) as *const u8), ((b"xiaomi_drm_panel_notifier_callback\0".as_ptr()) as *const u8), (960 as i32), ((touch_id) as i32), ret) };
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: notification serviced :%d\0".as_ptr()) as *const u8), ((b"xiaomi_drm_panel_notifier_callback\0".as_ptr()) as *const u8), (978 as i32), (*(notification)).notif_type) };
                }
            }
            break '__kf_sw_1;
        },
    }
    if (((*(notification)).notif_type) < ((((4 as i32)) as u32))) {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: notification complete\0".as_ptr()) as *const u8), ((b"xiaomi_drm_panel_notifier_callback\0".as_ptr()) as *const u8), (982 as i32)) };
        }
    }
}

// source line 986
unsafe extern "C" fn xiaomi_register_panel_notifier_work(mut work: *mut work_struct) {
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((10520 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut xiaomi_touch_data) };
    static mut check_count: i32 = (0 as i32);
    let mut panel: *mut drm_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut count: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut touch_id: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    let mut property_name: *mut u8 = ((b"panel\0".as_ptr()) as *mut u8);
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: Start register panel notifier\0".as_ptr()) as *const u8), ((b"xiaomi_register_panel_notifier_work\0".as_ptr()) as *const u8), (1002 as i32)) };
        }
    }
    count = of_count_phandle_with_args((((*((*(xiaomi_touch_data)).dev)).of_node) as *const device_node), ((property_name) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            node = of_parse_phandle((((*((*(xiaomi_touch_data)).dev)).of_node) as *const device_node), ((property_name) as *const u8), i);
            panel = of_drm_find_panel(((node) as *const device_node));
            if (!(__kforge_is_err(((panel) as *const core::ffi::c_void)))) {
                break '__kf_loop_1;
            } else {
                panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel);
                of_node_put(node);
            }
        }
    }
    if (!(!(panel).is_null())) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: Failed to register panel notifier, try again\0".as_ptr()) as *const u8), ((b"xiaomi_register_panel_notifier_work\0".as_ptr()) as *const u8), (1018 as i32)) };
            }
        }
        if (({ let __old = check_count; let __nv = (__old).wrapping_add(1); check_count = __nv; __old }) < ((30 as i32))) {
            schedule_delayed_work((((&raw mut (*(xiaomi_touch_data)).panel_notifier_register_work)) as *mut delayed_work), msecs_to_jiffies((((500 as i32)) as u32)));
        } else {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: Failed to register panel notifier, not try\0".as_ptr()) as *const u8), ((b"xiaomi_register_panel_notifier_work\0".as_ptr()) as *const u8), (1024 as i32)) };
                }
            }
        }
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_2; }
            if ((xiaomi_touch_data) == ((((((((&raw mut (xiaomi_touch).xiaomi_touch_data)) as *mut xiaomi_touch_data)).wrapping_offset((i) as isize))) as *mut xiaomi_touch_data))) {
                touch_id = ((i) as i64);
                break '__kf_loop_2;
            }
        }
    }
    if ((touch_id) < ((0 as i64))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: can't not find this touch id!\0".as_ptr()) as *const u8), ((b"xiaomi_register_panel_notifier_work\0".as_ptr()) as *const u8), (1037 as i32)) };
            }
        }
        return;
    }
    (*(xiaomi_touch_data)).notifier_cookie = panel_event_notifier_register((((*(xiaomi_touch_data)).panel_event_notifier_tag) as u32), (((*(xiaomi_touch_data)).panel_event_notifier_client) as u32), panel, Some(xiaomi_drm_panel_notifier_callback), ((touch_id) as *mut core::ffi::c_void));
    of_node_put(node);
    if __kforge_is_err((((*(xiaomi_touch_data)).notifier_cookie) as *const core::ffi::c_void)) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: Failed to register for panel events\0".as_ptr()) as *const u8), ((b"xiaomi_register_panel_notifier_work\0".as_ptr()) as *const u8), (1057 as i32)) };
            }
        }
    }
}

// source line 1063
#[unsafe(no_mangle)]
pub unsafe extern "C" fn schedule_resume_suspend_work(mut touch_id: i8, mut resume_work: bool) {
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = get_xiaomi_touch_data(touch_id);
    let mut queue_work_result: bool = ((0 as i32)) != 0;
    if (!(!(xiaomi_touch_data).is_null())) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: xiaomi_touch_data is NULL!\0".as_ptr()) as *const u8), ((b"schedule_resume_suspend_work\0".as_ptr()) as *const u8), (1070 as i32)) };
            }
        }
        return;
    }
    { let mut _wq: *mut workqueue_struct = (*(xiaomi_touch_data)).event_wq;
__flush_workqueue(_wq);
 };
    if resume_work {
        queue_work_result = queue_work((*(xiaomi_touch_data)).event_wq, (((&raw mut (*(xiaomi_touch_data)).resume_work)) as *mut work_struct));
    } else {
        queue_work_result = queue_work((*(xiaomi_touch_data)).event_wq, (((&raw mut (*(xiaomi_touch_data)).suspend_work)) as *mut work_struct));
    }
    if (!(queue_work_result)) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: queue %s work failed, retry\0".as_ptr()) as *const u8), ((b"schedule_resume_suspend_work\0".as_ptr()) as *const u8), (1086 as i32), (if (((resume_work) as i32)) != 0 { ((b"resume\0".as_ptr()) as *mut u8) } else { ((b"suspend\0".as_ptr()) as *mut u8) })) };
            }
        }
    }
}

// source line 1096
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiaomi_register_panel_notifier(mut dev: *mut device, mut touch_id: i8, mut panel_event_notifier_tag: i32, mut panel_event_notifier_client: i32) {
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = get_xiaomi_touch_data(touch_id);
    if ((xiaomi_touch_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_data))) {
        return;
    }
    (*(xiaomi_touch_data)).dev = dev;
    (*(xiaomi_touch_data)).panel_event_notifier_tag = panel_event_notifier_tag;
    (*(xiaomi_touch_data)).panel_event_notifier_client = panel_event_notifier_client;
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut (*(xiaomi_touch_data)).panel_notifier_register_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut (*(xiaomi_touch_data)).panel_notifier_register_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(xiaomi_touch_data)).panel_notifier_register_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (*(xiaomi_touch_data)).panel_notifier_register_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(xiaomi_register_panel_notifier_work);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut (*(xiaomi_touch_data)).panel_notifier_register_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(xiaomi_touch_data)).suspend_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(xiaomi_touch_data)).suspend_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(xiaomi_touch_data)).suspend_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(xiaomi_touch_data)).suspend_work)) as *mut work_struct))).func = Some(xiaomi_touch_suspend_work);
        }
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(xiaomi_touch_data)).resume_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(xiaomi_touch_data)).resume_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(xiaomi_touch_data)).resume_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(xiaomi_touch_data)).resume_work)) as *mut work_struct))).func = Some(xiaomi_touch_resume_work);
        }
    }
    (*(xiaomi_touch_data)).is_suspend = ((1 as i32)) != 0;
    schedule_delayed_work((((&raw mut (*(xiaomi_touch_data)).panel_notifier_register_work)) as *mut delayed_work), msecs_to_jiffies((0 as u32)));
}

// source line 1120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiaomi_unregister_panel_notifier(mut dev: *mut device, mut touch_id: i8) {
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = get_xiaomi_touch_data(touch_id);
    if ((xiaomi_touch_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_data))) {
        return;
    }
    cancel_delayed_work_sync((((&raw mut (*(xiaomi_touch_data)).panel_notifier_register_work)) as *mut delayed_work));
    cancel_work_sync((((&raw mut (*(xiaomi_touch_data)).suspend_work)) as *mut work_struct));
    cancel_work_sync((((&raw mut (*(xiaomi_touch_data)).resume_work)) as *mut work_struct));
    if (!(__kforge_is_err((((*(xiaomi_touch_data)).notifier_cookie) as *const core::ffi::c_void)))) {
        panel_event_notifier_unregister((*(xiaomi_touch_data)).notifier_cookie);
    }
}

// source line 1147
unsafe extern "C" fn xiaomi_get_charging_status() -> i32 {
    let mut usb_psy: *mut power_supply = (core::ptr::null_mut::<core::ffi::c_void>() as *mut power_supply);
    let mut dc_psy: *mut power_supply = (core::ptr::null_mut::<core::ffi::c_void>() as *mut power_supply);
    let mut val: power_supply_propval = core::mem::zeroed::<power_supply_propval>();
    let mut rc: i32 = (0 as i32);
    dc_psy = power_supply_get_by_name(((b"wireless\0".as_ptr()) as *const u8));
    if !(dc_psy).is_null() {
        rc = power_supply_get_property(dc_psy, (((5 as i32)) as u32), (((&raw mut (val))) as *mut power_supply_propval));
        if ((rc) < ((0 as i32))) {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: Couldn't get DC online status, rc=%d\n\0".as_ptr()) as *const u8), ((b"xiaomi_get_charging_status\0".as_ptr()) as *const u8), (1159 as i32), rc) };
            }
        } else {
            if (((val).intval) == ((1 as i32))) {
                return (5 as i32);
            }
        }
    }
    usb_psy = power_supply_get_by_name(((b"usb\0".as_ptr()) as *const u8));
    if !(usb_psy).is_null() {
        rc = power_supply_get_property(usb_psy, (((5 as i32)) as u32), (((&raw mut (val))) as *mut power_supply_propval));
        if ((rc) < ((0 as i32))) {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: Couldn't get usb online status, rc=%d\n\0".as_ptr()) as *const u8), ((b"xiaomi_get_charging_status\0".as_ptr()) as *const u8), (1170 as i32), rc) };
            }
        } else {
            if (((val).intval) == ((1 as i32))) {
                return (3 as i32);
            }
        }
    }
    return (0 as i32);
}

// source line 1177
unsafe extern "C" fn xiaomi_power_supply_work(mut work: *mut work_struct) {
    let mut __loc_xiaomi_touch: *mut xiaomi_touch = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((22584 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut xiaomi_touch) };
    let mut charging_status: i32 = 0 as i32;
    let mut i: i32 = (0 as i32);
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_driver_param);
    charging_status = xiaomi_get_charging_status();
    if ((((charging_status) != ((*(__loc_xiaomi_touch)).charging_status))) || ((((*(__loc_xiaomi_touch)).charging_status) < ((0 as i32))))) {
        (*(__loc_xiaomi_touch)).charging_status = charging_status;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
                xiaomi_touch_driver_param = get_xiaomi_touch_driver_param(((i) as i8));
                if (!(!(xiaomi_touch_driver_param).is_null())) {
                    break '__kf_loop_1;
                }
                add_common_data_to_buf(((i) as i8), (0 as u32), (((1010 as i32)) as u32), (1 as i32), (((&raw mut (charging_status))) as *mut i32));
                if (((*(xiaomi_touch_driver_param)).hardware_operation).ic_set_charge_state).is_some() {
                    ((((*(xiaomi_touch_driver_param)).hardware_operation).ic_set_charge_state).unwrap_unchecked())(charging_status);
                }
            }
        }
    }
}

// source line 1208
unsafe extern "C" fn xiaomi_power_supply_notifier_callback(mut nb: *mut notifier_block, mut event: u64, mut ptr: *mut core::ffi::c_void) -> i32 {
    schedule_work((((&raw mut (xiaomi_touch).power_supply_work)) as *mut work_struct));
    return (0 as i32);
}

// source line 1215
unsafe extern "C" fn xiaomi_register_power_supply_event(mut __loc_xiaomi_touch: *mut xiaomi_touch) {
    let mut retval: i32 = (0 as i32);
    if ((__loc_xiaomi_touch) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch))) {
        return;
    }
    (*(__loc_xiaomi_touch)).charging_status = ((1 as i32)).wrapping_neg();
    ((*(__loc_xiaomi_touch)).power_supply_notifier).notifier_call = Some(xiaomi_power_supply_notifier_callback);
    retval = power_supply_reg_notifier((((&raw mut (*(__loc_xiaomi_touch)).power_supply_notifier)) as *mut notifier_block));
    if ((retval) < ((0 as i32))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: error:%d\n\0".as_ptr()) as *const u8), ((b"xiaomi_register_power_supply_event\0".as_ptr()) as *const u8), (1227 as i32), retval) };
            }
        }
        return;
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(__loc_xiaomi_touch)).power_supply_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(__loc_xiaomi_touch)).power_supply_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(__loc_xiaomi_touch)).power_supply_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(__loc_xiaomi_touch)).power_supply_work)) as *mut work_struct))).func = Some(xiaomi_power_supply_work);
        }
    }
}

// source line 1233
unsafe extern "C" fn xiaomi_unregister_power_supply_event() {
    cancel_work_sync((((&raw mut (xiaomi_touch).power_supply_work)) as *mut work_struct));
    power_supply_unreg_notifier((((&raw mut (xiaomi_touch).power_supply_notifier)) as *mut notifier_block));
}

// source line 1240
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiaomi_touch_mievent_report_int(mut code: u32, mut panel_id: i32, mut fault_name: *const u8, mut vendor_name: *const u8, mut error_code: i64) {
    let mut event: *mut misight_mievent = (core::ptr::null_mut::<core::ffi::c_void>() as *mut misight_mievent);
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: code:%d,fault_name:%s,panel_id:%d,vendor_name:%s,error_code:%ld\n\0".as_ptr()) as *const u8), ((b"xiaomi_touch_mievent_report_int\0".as_ptr()) as *const u8), (1252 as i32), code, fault_name, panel_id, vendor_name, error_code) };
        }
    }
    event = cdev_tevent_alloc(code);
    if (!(!(event).is_null())) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: misight event is error\n\0".as_ptr()) as *const u8), ((b"xiaomi_touch_mievent_report_int\0".as_ptr()) as *const u8), (1255 as i32)) };
            }
        }
        return;
    }
    cdev_tevent_add_int(event, ((b"panel_id\0".as_ptr()) as *const u8), ((panel_id) as i64));
    cdev_tevent_add_str(event, ((b"fault_name\0".as_ptr()) as *const u8), fault_name);
    cdev_tevent_add_str(event, ((b"vendor_name\0".as_ptr()) as *const u8), vendor_name);
    cdev_tevent_add_int(event, ((b"error_code\0".as_ptr()) as *const u8), error_code);
    cdev_tevent_write(event);
    cdev_tevent_destroy(event);
}

// source line 1267
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiaomi_touch_mievent_report_str(mut code: u32, mut panel_id: i32, mut fault_name: *const u8, mut vendor_name: *const u8) {
    let mut event: *mut misight_mievent = (core::ptr::null_mut::<core::ffi::c_void>() as *mut misight_mievent);
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: code:%d,fault_name:%s,panel_id:%d,vendor_name:%s\n\0".as_ptr()) as *const u8), ((b"xiaomi_touch_mievent_report_str\0".as_ptr()) as *const u8), (1278 as i32), code, fault_name, panel_id, vendor_name) };
        }
    }
    event = cdev_tevent_alloc(code);
    if (!(!(event).is_null())) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: misight event is error\n\0".as_ptr()) as *const u8), ((b"xiaomi_touch_mievent_report_str\0".as_ptr()) as *const u8), (1281 as i32)) };
            }
        }
        return;
    }
    cdev_tevent_add_int(event, ((b"panel_id\0".as_ptr()) as *const u8), ((panel_id) as i64));
    cdev_tevent_add_str(event, ((b"fault_name\0".as_ptr()) as *const u8), fault_name);
    cdev_tevent_add_str(event, ((b"vendor_name\0".as_ptr()) as *const u8), vendor_name);
    cdev_tevent_write(event);
    cdev_tevent_destroy(event);
}

// source line 1293
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nfc_to_touch_event(mut touch_id: i8, mut val: u8) {
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = get_xiaomi_touch_driver_param(touch_id);
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: enter touch_id =%d val = %d\0".as_ptr()) as *const u8), ((b"nfc_to_touch_event\0".as_ptr()) as *const u8), (1297 as i32), ((touch_id) as i32), ((val) as i32)) };
        }
    }
    if (!(!(xiaomi_touch_driver_param).is_null())) {
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: Touch panel  id %d hasn't register, return!\0".as_ptr()) as *const u8), ((b"nfc_to_touch_event\0".as_ptr()) as *const u8), (1300 as i32), ((touch_id) as i32)) };
            }
        }
        return;
    }
    if (((*(xiaomi_touch_driver_param)).hardware_operation).set_nfc_to_touch_event).is_some() {
        ((((*(xiaomi_touch_driver_param)).hardware_operation).set_nfc_to_touch_event).unwrap_unchecked())(val);
    } else {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: Non-filp models do not support this function\0".as_ptr()) as *const u8), ((b"nfc_to_touch_event\0".as_ptr()) as *const u8), (1307 as i32)) };
        }
    }
}

// source line 1311
unsafe extern "C" fn xiaomi_touch_probe(mut pdev: *mut platform_device) -> i32 {
    {
        if ((current_log_level) >= ((0 as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_A][%s:%d]: xiaomi_touch ver: %s\0".as_ptr()) as *const u8), ((b"xiaomi_touch_probe\0".as_ptr()) as *const u8), (1313 as i32), ((b"2024.08.30-01\0".as_ptr()) as *mut u8)) };
        }
    }
    memset((((((&raw mut (xiaomi_touch))) as *mut xiaomi_touch)) as *mut core::ffi::c_void), (0 as i32), (22632u64));
    xiaomi_touch_sys_init();
    xiaomi_touch_operation_init((((&raw mut (xiaomi_touch))) as *mut xiaomi_touch));
    xiaomi_register_power_supply_event((((&raw mut (xiaomi_touch))) as *mut xiaomi_touch));
    netlink_init();
    xiaomi_touch_evdev_init((((&raw mut (xiaomi_touch))) as *mut xiaomi_touch));
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: over\0".as_ptr()) as *const u8), ((b"xiaomi_touch_probe\0".as_ptr()) as *const u8), (1323 as i32)) };
        }
    }
    return (0 as i32);
}

// source line 1328
unsafe extern "C" fn xiaomi_touch_remove(mut pdev: *mut platform_device) {
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: enter\0".as_ptr()) as *const u8), ((b"xiaomi_touch_remove\0".as_ptr()) as *const u8), (1330 as i32)) };
        }
    }
    xiaomi_touch_evdev_remove();
    netlink_exit();
    xiaomi_unregister_power_supply_event();
    xiaomi_touch_operation_remove();
    xiaomi_touch_sys_remove();
    memset((((((&raw mut (xiaomi_touch))) as *mut xiaomi_touch)) as *mut core::ffi::c_void), (0 as i32), (22632u64));
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: over\0".as_ptr()) as *const u8), ((b"xiaomi_touch_remove\0".as_ptr()) as *const u8), (1340 as i32)) };
        }
    }
}

// source line 1362
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn xiaomi_touch_init() -> i32 {
    return __platform_driver_register((((&raw mut (xiaomi_touch_device_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"xiaomi_touch\0".as_ptr()) as *const u8));
}

// source line 1367
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn xiaomi_touch_exit() {
    platform_driver_unregister((((&raw mut (xiaomi_touch_device_driver))) as *mut platform_driver));
}

