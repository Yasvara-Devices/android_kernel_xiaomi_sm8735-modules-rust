// ===========================================================================
// LAYER 1: Module Core Logic — soundwire
// Source: qcom/opensource/audio-kernel/soc/soundwire.c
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
    pub static mut board_list: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (board_list))) as *mut list_head);
__init.prev = (((&raw mut (board_list))) as *mut list_head);
__init } };
    pub static mut swr_master_list: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (swr_master_list))) as *mut list_head);
__init.prev = (((&raw mut (swr_master_list))) as *mut list_head);
__init } };
    pub static mut board_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut master_idr: idr = unsafe { { let mut __init: idr = core::mem::zeroed();
__init.idr_rt.xa_lock.rlock.raw_lock.val.counter = (0 as i32);
__init.idr_rt.xa_flags = (16777220 as u32);
__init.idr_rt.xa_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init.idr_base = (0 as u32);
__init.idr_next = (0 as u32);
__init } };
    pub static mut swr_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut swr_dev_type: device_type = unsafe { { let mut __init: device_type = core::mem::zeroed();
__init.groups = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const attribute_group);
__init.uevent = (Option::<unsafe extern "C" fn(*const device, *mut kobj_uevent_env) -> i32>::None);
__init.release = Some(swr_dev_release);
__init } };
    pub static mut swr_master_type: device_type = unsafe { { let mut __init: device_type = core::mem::zeroed();
__init.groups = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const attribute_group);
__init.release = Some(swr_master_release);
__init } };
    pub static soundwire_pm: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend = Some(swr_pm_suspend);
__init.resume = Some(swr_pm_resume);
__init.runtime_suspend = Some(pm_generic_suspend);
__init.runtime_resume = Some(pm_generic_resume);
__init.runtime_idle = (Option::<unsafe extern "C" fn(*mut device) -> i32>::None);
__init } };
    #[unsafe(no_mangle)]
    pub static mut soundwire_dev: device = unsafe { { let mut __init: device = core::mem::zeroed();
__init.init_name = ((b"soundwire\0".as_ptr()) as *const u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut soundwire_type: bus_type = unsafe { { let mut __init: bus_type = core::mem::zeroed();
__init.name = ((b"soundwire\0".as_ptr()) as *const u8);
__init.r#match = Some(swr_device_match);
__init.pm = (((&raw const (soundwire_pm))) as *const dev_pm_ops);
__init } };
}
use __globals::board_list;
use __globals::swr_master_list;
use __globals::board_lock;
use __globals::master_idr;
use __globals::swr_lock;
use __globals::swr_dev_type;
use __globals::swr_master_type;
use __globals::soundwire_pm;
pub use __globals::soundwire_dev;
pub use __globals::soundwire_type;

core::arch::global_asm!(".globl init_module\n.set init_module, soundwire_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, soundwire_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_swr_remove_device: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad swr_remove_device ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_swr_new_device: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad swr_new_device ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_of_register_swr_devices: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad of_register_swr_devices ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_swr_port_response: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad swr_port_response ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_swr_remove_from_group: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad swr_remove_from_group ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_swr_slvdev_datapath_control: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad swr_slvdev_datapath_control ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_swr_connect_port: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad swr_connect_port ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_swr_disconnect_port: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad swr_disconnect_port ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_swr_get_logical_dev_num: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad swr_get_logical_dev_num ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_swr_init_port_params: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad swr_init_port_params ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_swr_device_wakeup_vote: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad swr_device_wakeup_vote ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_swr_device_wakeup_unvote: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad swr_device_wakeup_unvote ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_swr_read: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad swr_read ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_swr_bulk_write: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad swr_bulk_write ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_swr_write: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad swr_write ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_swr_device_up: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad swr_device_up ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_swr_device_down: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad swr_device_down ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_swr_reset_device: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad swr_reset_device ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_swr_set_device_group: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad swr_set_device_group ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_swr_driver_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad swr_driver_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_swr_driver_unregister: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad swr_driver_unregister ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_swr_master_add_boarddevices: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad swr_master_add_boarddevices ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_get_matching_swr_slave_device: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad get_matching_swr_slave_device ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_swr_unregister_master: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad swr_unregister_master ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_swr_register_master: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad swr_register_master ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_soundwire_type: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad soundwire_type ; .previous");

// source line 34
unsafe extern "C" fn swr_master_put(mut master: *mut swr_master) {
    if !(master).is_null() {
        put_device((((&raw mut (*(master)).dev)) as *mut device));
    }
}

// source line 40
unsafe extern "C" fn swr_master_get(mut master: *mut swr_master) -> *mut swr_master {
    if (((!(!(master).is_null()))) || ((!(!(get_device((((&raw mut (*(master)).dev)) as *mut device))).is_null())))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_master);
    }
    return master;
}

// source line 47
unsafe extern "C" fn swr_dev_release(mut dev: *mut device) {
    let mut swr_dev: *mut swr_device = to_swr_device(dev);
    let mut master: *mut swr_master = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_master);
    if (!(!(swr_dev).is_null())) {
        return;
    }
    master = (*(swr_dev)).master;
    if (!(!(master).is_null())) {
        return;
    }
    mutex_lock((((&raw mut (*(master)).mlock)) as *mut mutex));
    list_del_init((((&raw mut (*(swr_dev)).dev_list)) as *mut list_head));
    mutex_unlock((((&raw mut (*(master)).mlock)) as *mut mutex));
    swr_master_put((*(swr_dev)).master);
    kfree(((swr_dev) as *const core::ffi::c_void));
}

// source line 72
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swr_remove_device(mut swr_dev: *mut swr_device) {
    let mut swr_dev_loop: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut safe: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    {
        { { let __v: *mut swr_device = { {
}
((((((((*((((&raw mut (*((*(swr_dev)).master)).devices)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) }; swr_dev_loop = __v; __v }; { let __v: *mut swr_device = { {
}
(((((((((*(swr_dev_loop)).dev_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) }; safe = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut swr_device = safe; swr_dev_loop = __v; __v }; { let __v: *mut swr_device = { {
}
(((((((((*(safe)).dev_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) }; safe = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(swr_dev_loop)).dev_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*((*(swr_dev)).master)).devices)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((swr_dev) == (swr_dev_loop)) {
                list_del_init((((&raw mut (*(swr_dev_loop)).dev_list)) as *mut list_head));
            }
        }
    }
}

// source line 102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swr_new_device(mut master: *mut swr_master, mut info: *const swr_boardinfo) -> *mut swr_device {
    let mut result: i32 = 0 as i32;
    let mut swr: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_err_out: {
        if (((!(!(master).is_null()))) || ((!(!(swr_master_get(master)).is_null())))) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_new_device\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: master is NULL\n\0".as_ptr()) as *const u8), ((b"swr_new_device\0".as_ptr()) as *const u8)) };
}
 };
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
        }
        swr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((928u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((928u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut swr_device);
        if (!(!(swr).is_null())) {
            put_device((((&raw mut (*(master)).dev)) as *mut device));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
        }
        (*(swr)).master = master;
        (*(swr)).addr = (*(info)).addr;
        sized_strscpy((((&raw mut (*(swr)).name)) as *mut u8), (((&raw const (*(info)).name)) as *const u8), (32 as u64));
        ((*(swr)).dev).r#type = (((((&raw mut (swr_dev_type))) as *mut device_type)) as *const device_type);
        ((*(swr)).dev).parent = (((&raw mut (*(master)).dev)) as *mut device);
        ((*(swr)).dev).bus = (((((&raw mut (soundwire_type))) as *mut bus_type)) as *const bus_type);
        ((*(swr)).dev).release = Some(swr_dev_release);
        ((*(swr)).dev).of_node = (*(info)).of_node;
        mutex_lock((((&raw mut (*(master)).mlock)) as *mut mutex));
        list_add_tail((((&raw mut (*(swr)).dev_list)) as *mut list_head), (((&raw mut (*(master)).devices)) as *mut list_head));
        mutex_unlock((((&raw mut (*(master)).mlock)) as *mut mutex));
        dev_set_name((((&raw mut (*(swr)).dev)) as *mut device), ((b"%s.%llx\0".as_ptr()) as *const u8), (((&raw mut (*(swr)).name)) as *mut u8), (*(swr)).addr);
        result = device_register((((&raw mut (*(swr)).dev)) as *mut device));
        if (result) != 0 {
            {
                if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"swr_new_device\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((((&raw mut (*(master)).dev)) as *mut device)) as *const device), ((b"device [%s] register failed err %d\n\0".as_ptr()) as *const u8), (((&raw mut (*(swr)).name)) as *mut u8), result);
 };
                }
            }
            break '__lbl_err_out;
        }
        {  };
        return swr;
    } // label: err_out
    {  };
    swr_master_put(master);
    list_del_init((((&raw mut (*(swr)).dev_list)) as *mut list_head));
    kfree(((swr) as *const core::ffi::c_void));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device)
}

// source line 159
#[unsafe(no_mangle)]
pub unsafe extern "C" fn of_register_swr_devices(mut master: *mut swr_master) -> i32 {
    let mut swr: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    if (!(!(((*(master)).dev).of_node).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        node = of_get_next_available_child(((((*(master)).dev).of_node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_available_child(((((*(master)).dev).of_node) as *const device_node), node); node = __v; __v }; }
            if !(((node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
            let mut info: swr_boardinfo = core::mem::zeroed::<swr_boardinfo>();
            let mut addr: u64 = 0 as u64;
            {  };
            if ((of_alias_from_compatible(((node) as *const device_node), (((&raw mut (info).name)) as *mut u8), (((32u64)) as i32))) < ((0 as i32))) {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"of_register_swr_devices\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((((&raw mut (*(master)).dev)) as *mut device)) as *const device), ((b"of_swr:modalias failure %s\n\0".as_ptr()) as *const u8), (*(node)).full_name);
 };
                    }
                }
                continue '__kf_loop_1;
            }
            if (of_property_read_u64(((node) as *const device_node), ((b"reg\0".as_ptr()) as *const u8), (((&raw mut (addr))) as *mut u64))) != 0 {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"of_register_swr_devices\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((((&raw mut (*(master)).dev)) as *mut device)) as *const device), ((b"of_swr:invalid reg %s\n\0".as_ptr()) as *const u8), (*(node)).full_name);
 };
                    }
                }
                continue '__kf_loop_1;
            }
            (info).addr = addr;
            (info).of_node = of_node_get(node);
            swr = swr_new_device(master, (((((&raw mut (info))) as *mut swr_boardinfo)) as *const swr_boardinfo));
            if (!(!(swr).is_null())) {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"of_register_swr_devices\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((((&raw mut (*(master)).dev)) as *mut device)) as *const device), ((b"of_swr: Register failed %s\n\0".as_ptr()) as *const u8), (*(node)).full_name);
 };
                    }
                }
                of_node_put(node);
                continue '__kf_loop_1;
            }
        }
    }
    return (0 as i32);
}

// source line 205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swr_port_response(mut mstr: *mut swr_master, mut tid: u8) {
    let mut txn: *mut swr_params = (*((*(mstr)).port_txn).wrapping_offset((tid) as isize));
    if ((txn) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_params))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_port_response\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((((&raw mut (*(mstr)).dev)) as *mut device)) as *const device), ((b"%s: transaction is already NULL\n\0".as_ptr()) as *const u8), ((b"swr_port_response\0".as_ptr()) as *const u8));
 };
            }
        }
        return;
    }
    (*((*(mstr)).port_txn).wrapping_offset((tid) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_params);
    kfree(((txn) as *const core::ffi::c_void));
}

// source line 228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swr_remove_from_group(mut dev: *mut swr_device, mut dev_num: u8) -> i32 {
    let mut master: *mut swr_master = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_master);
    if (!(!(dev).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    master = (*(dev)).master;
    if (!(!(master).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(dev)).group_id) != 0)) {
        return (0 as i32);
    }
    if (((((*(master)).gr_sid) as i32)) != (((dev_num) as i32))) {
        return (0 as i32);
    }
    if ((((*(master)).remove_from_group).is_some()) && (((((((*(master)).remove_from_group).unwrap_unchecked())(master)) as i32)) != 0)) {
        {  };
    }
    return (0 as i32);
}

// source line 261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swr_slvdev_datapath_control(mut dev: *mut swr_device, mut dev_num: u8, mut enable: bool) -> i32 {
    let mut master: *mut swr_master = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_master);
    let mut ret: i32 = (0 as i32);
    if (!(!(dev).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    master = (*(dev)).master;
    if (!(!(master).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((*(dev)).group_id) != 0 {
        if (((((*(master)).gr_sid) as i32)) != (((dev_num) as i32))) {
            if (!(((*(master)).gr_sid) != 0)) {
                (*(master)).gr_sid = dev_num;
            } else {
                return (0 as i32);
            }
        }
    }
    if ((*(master)).slvdev_datapath_control).is_some() {
        ret = (((*(master)).slvdev_datapath_control).unwrap_unchecked())(master, enable);
    }
    return ret;
}

// source line 305
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swr_connect_port(mut dev: *mut swr_device, mut port_id: *mut u8, mut num_port: u8, mut ch_mask: *mut u8, mut ch_rate: *mut u32, mut num_ch: *mut u8, mut port_type: *mut u8) -> i32 {
    let mut i: u8 = (0 as u8);
    let mut ret: i32 = (0 as i32);
    let mut txn: *mut swr_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_params);
    let mut temp_txn: *mut *mut swr_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut swr_params);
    let mut master: *mut swr_master = (*(dev)).master;
    if (!(!(master).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_connect_port\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Master is NULL\n\0".as_ptr()) as *const u8), ((b"swr_connect_port\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((num_port) as i32)) > ((14 as i32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_connect_port\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((((&raw mut (*(master)).dev)) as *mut device)) as *const device), ((b"%s: num_port %d exceeds max port %d\n\0".as_ptr()) as *const u8), ((b"swr_connect_port\0".as_ptr()) as *const u8), ((num_port) as i32), (14 as i32));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    txn = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((116u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((116u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut swr_params);
    if (!(!(txn).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(master)).mlock)) as *mut mutex));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(master)).last_tid) as i32)))) { break '__kf_loop_1; }
            if (((*((*(master)).port_txn).wrapping_offset((i) as isize))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_params))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) as i32)) >= ((((*(master)).last_tid) as i32))) {
        if (((((*(master)).last_tid) as i32)) == ((255 as i32))) {
            mutex_unlock((((&raw mut (*(master)).mlock)) as *mut mutex));
            kfree(((txn) as *const core::ffi::c_void));
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_connect_port\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((((&raw mut (*(master)).dev)) as *mut device)) as *const device), ((b"%s Max tid reached\n\0".as_ptr()) as *const u8), ((b"swr_connect_port\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        temp_txn = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = krealloc_node_align_noprof((((*(master)).port_txn) as *const core::ffi::c_void), ((((((((i) as i32)).wrapping_add((1 as i32)))) as u64)).wrapping_mul((8u64))), (((1 as i32)) as u64), (3264 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = krealloc_node_align_noprof((((*(master)).port_txn) as *const core::ffi::c_void), ((((((((i) as i32)).wrapping_add((1 as i32)))) as u64)).wrapping_mul((8u64))), (((1 as i32)) as u64), (3264 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut *mut swr_params);
        if (!(!(temp_txn).is_null())) {
            mutex_unlock((((&raw mut (*(master)).mlock)) as *mut mutex));
            kfree(((txn) as *const core::ffi::c_void));
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_connect_port\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((((&raw mut (*(master)).dev)) as *mut device)) as *const device), ((b"%s Not able to allocate\nmaster port transaction memory\n\0".as_ptr()) as *const u8), ((b"swr_connect_port\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        (*(master)).port_txn = temp_txn;
        { let __lp = ((&raw mut (*(master)).last_tid)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    (*((*(master)).port_txn).wrapping_offset((i) as isize)) = txn;
    mutex_unlock((((&raw mut (*(master)).mlock)) as *mut mutex));
    (*(txn)).tid = i;
    (*(txn)).dev_num = (*(dev)).dev_num;
    (*(txn)).num_port = num_port;
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_port) as i32)))) { break '__kf_loop_2; }
            (*((((&raw mut (*(txn)).port_id)) as *mut u8)).wrapping_offset((i) as isize)) = (*(port_id).wrapping_offset((i) as isize));
            (*((((&raw mut (*(txn)).num_ch)) as *mut u8)).wrapping_offset((i) as isize)) = (*(num_ch).wrapping_offset((i) as isize));
            (*((((&raw mut (*(txn)).ch_rate)) as *mut u32)).wrapping_offset((i) as isize)) = (*(ch_rate).wrapping_offset((i) as isize));
            (*((((&raw mut (*(txn)).ch_en)) as *mut u8)).wrapping_offset((i) as isize)) = (*(ch_mask).wrapping_offset((i) as isize));
            (*((((&raw mut (*(txn)).port_type)) as *mut u8)).wrapping_offset((i) as isize)) = (*(port_type).wrapping_offset((i) as isize));
        }
    }
    ret = (((*(master)).connect_port).unwrap_unchecked())(master, txn);
    return ret;
}

// source line 390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swr_disconnect_port(mut dev: *mut swr_device, mut port_id: *mut u8, mut num_port: u8, mut ch_mask: *mut u8, mut port_type: *mut u8) -> i32 {
    let mut i: u8 = (0 as u8);
    let mut ret: i32 = 0 as i32;
    let mut txn: *mut swr_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_params);
    let mut temp_txn: *mut *mut swr_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut swr_params);
    let mut master: *mut swr_master = (*(dev)).master;
    if (!(!(master).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_disconnect_port\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Master is NULL\n\0".as_ptr()) as *const u8), ((b"swr_disconnect_port\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((num_port) as i32)) > ((14 as i32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_disconnect_port\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((((&raw mut (*(master)).dev)) as *mut device)) as *const device), ((b"%s: num_port %d exceeds max port %d\n\0".as_ptr()) as *const u8), ((b"swr_disconnect_port\0".as_ptr()) as *const u8), ((num_port) as i32), (14 as i32));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    txn = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((116u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((116u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut swr_params);
    if (!(!(txn).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(master)).mlock)) as *mut mutex));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(master)).last_tid) as i32)))) { break '__kf_loop_1; }
            if (((*((*(master)).port_txn).wrapping_offset((i) as isize))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_params))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) as i32)) >= ((((*(master)).last_tid) as i32))) {
        if (((((*(master)).last_tid) as i32)) == ((255 as i32))) {
            mutex_unlock((((&raw mut (*(master)).mlock)) as *mut mutex));
            kfree(((txn) as *const core::ffi::c_void));
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_disconnect_port\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((((&raw mut (*(master)).dev)) as *mut device)) as *const device), ((b"%s Max tid reached\n\0".as_ptr()) as *const u8), ((b"swr_disconnect_port\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        temp_txn = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = krealloc_node_align_noprof((((*(master)).port_txn) as *const core::ffi::c_void), ((((((((i) as i32)).wrapping_add((1 as i32)))) as u64)).wrapping_mul((8u64))), (((1 as i32)) as u64), (3264 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = krealloc_node_align_noprof((((*(master)).port_txn) as *const core::ffi::c_void), ((((((((i) as i32)).wrapping_add((1 as i32)))) as u64)).wrapping_mul((8u64))), (((1 as i32)) as u64), (3264 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut *mut swr_params);
        if (!(!(temp_txn).is_null())) {
            mutex_unlock((((&raw mut (*(master)).mlock)) as *mut mutex));
            kfree(((txn) as *const core::ffi::c_void));
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_disconnect_port\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((((&raw mut (*(master)).dev)) as *mut device)) as *const device), ((b"%s Not able to allocate\nmaster port transaction memory\n\0".as_ptr()) as *const u8), ((b"swr_disconnect_port\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        (*(master)).port_txn = temp_txn;
        { let __lp = ((&raw mut (*(master)).last_tid)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    (*((*(master)).port_txn).wrapping_offset((i) as isize)) = txn;
    mutex_unlock((((&raw mut (*(master)).mlock)) as *mut mutex));
    (*(txn)).tid = i;
    (*(txn)).dev_num = (*(dev)).dev_num;
    (*(txn)).num_port = num_port;
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_port) as i32)))) { break '__kf_loop_2; }
            (*((((&raw mut (*(txn)).port_id)) as *mut u8)).wrapping_offset((i) as isize)) = (*(port_id).wrapping_offset((i) as isize));
            (*((((&raw mut (*(txn)).ch_en)) as *mut u8)).wrapping_offset((i) as isize)) = (*(ch_mask).wrapping_offset((i) as isize));
            (*((((&raw mut (*(txn)).port_type)) as *mut u8)).wrapping_offset((i) as isize)) = (*(port_type).wrapping_offset((i) as isize));
        }
    }
    ret = (((*(master)).disconnect_port).unwrap_unchecked())(master, txn);
    return ret;
}

// source line 465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swr_get_logical_dev_num(mut dev: *mut swr_device, mut dev_id: u64, mut dev_num: *mut u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut master: *mut swr_master = (*(dev)).master;
    if (!(!(master).is_null())) {
        { {
}
_printk(((b"\x013%s: Master is NULL\n\0".as_ptr()) as *const u8), ((b"swr_get_logical_dev_num\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(master)).mlock)) as *mut mutex));
    ret = (((*(master)).get_logical_dev_num).unwrap_unchecked())(master, dev_id, dev_num);
    mutex_unlock((((&raw mut (*(master)).mlock)) as *mut mutex));
    return ret;
}

// source line 490
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swr_init_port_params(mut dev: *mut swr_device, mut num_ports: u32, mut pp: *mut swr_dev_frame_config) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut master: *mut swr_master = (*(dev)).master;
    if (!(!(master).is_null())) {
        { {
}
_printk(((b"\x013%s: Master is NULL\n\0".as_ptr()) as *const u8), ((b"swr_init_port_params\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(master)).mlock)) as *mut mutex));
    ret = (((*(master)).init_port_params).unwrap_unchecked())(master, (((*(dev)).dev_num) as u32), num_ports, pp);
    mutex_unlock((((&raw mut (*(master)).mlock)) as *mut mutex));
    return ret;
}

// source line 515
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swr_device_wakeup_vote(mut dev: *mut swr_device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut master: *mut swr_master = (*(dev)).master;
    if (!(!(master).is_null())) {
        { {
}
_printk(((b"\x013%s: Master is NULL\n\0".as_ptr()) as *const u8), ((b"swr_device_wakeup_vote\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(master)).mlock)) as *mut mutex));
    if ((*(master)).device_wakeup_vote).is_some() {
        (((*(master)).device_wakeup_vote).unwrap_unchecked())(master);
    } else {
        ret = ((22 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(master)).mlock)) as *mut mutex));
    return ret;
}

// source line 543
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swr_device_wakeup_unvote(mut dev: *mut swr_device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut master: *mut swr_master = (*(dev)).master;
    if (!(!(master).is_null())) {
        { {
}
_printk(((b"\x013%s: Master is NULL\n\0".as_ptr()) as *const u8), ((b"swr_device_wakeup_unvote\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(master)).mlock)) as *mut mutex));
    if ((*(master)).device_wakeup_unvote).is_some() {
        (((*(master)).device_wakeup_unvote).unwrap_unchecked())(master);
    } else {
        ret = ((22 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(master)).mlock)) as *mut mutex));
    return ret;
}

// source line 574
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swr_read(mut dev: *mut swr_device, mut dev_num: u8, mut reg_addr: u16, mut buf: *mut core::ffi::c_void, mut len: u32) -> i32 {
    let mut master: *mut swr_master = (*(dev)).master;
    if (!(!(master).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    return (((*(master)).read).unwrap_unchecked())(master, dev_num, reg_addr, buf, len);
}

// source line 596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swr_bulk_write(mut dev: *mut swr_device, mut dev_num: u8, mut reg: *mut core::ffi::c_void, mut buf: *const core::ffi::c_void, mut len: u64) -> i32 {
    let mut master: *mut swr_master = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_master);
    if (((!(!(dev).is_null()))) || ((!(!((*(dev)).master).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    master = (*(dev)).master;
    if ((*(dev)).group_id) != 0 {
        if (((((*(master)).gr_sid) as i32)) != (((dev_num) as i32))) {
            if (!(((*(master)).gr_sid) != 0)) {
                (*(master)).gr_sid = dev_num;
            } else {
                return (0 as i32);
            }
        }
        dev_num = (*(dev)).group_id;
    }
    if ((*(master)).bulk_write).is_some() {
        return (((*(master)).bulk_write).unwrap_unchecked())(master, dev_num, reg, buf, len);
    }
    return ((95 as i32)).wrapping_neg();
}

// source line 631
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swr_write(mut dev: *mut swr_device, mut dev_num: u8, mut reg_addr: u16, mut buf: *const core::ffi::c_void) -> i32 {
    let mut master: *mut swr_master = (*(dev)).master;
    if (!(!(master).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((*(dev)).group_id) != 0 {
        if (((((*(master)).gr_sid) as i32)) != (((dev_num) as i32))) {
            if (!(((*(master)).gr_sid) != 0)) {
                (*(master)).gr_sid = dev_num;
            } else {
                return (0 as i32);
            }
        }
        dev_num = (*(dev)).group_id;
    }
    return (((*(master)).write).unwrap_unchecked())(master, dev_num, reg_addr, buf);
}

// source line 660
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swr_device_up(mut swr_dev: *mut swr_device) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut sdrv: *const swr_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *const swr_driver);
    if (!(!(swr_dev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    dev = (((&raw mut (*(swr_dev)).dev)) as *mut device);
    sdrv = ((to_swr_driver((*(dev)).driver)) as *const swr_driver);
    if (!(!(sdrv).is_null())) {
        return (0 as i32);
    }
    if ((*(sdrv)).device_up).is_some() {
        return (((*(sdrv)).device_up).unwrap_unchecked())(to_swr_device(dev));
    }
    return ((19 as i32)).wrapping_neg();
}

// source line 688
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swr_device_down(mut swr_dev: *mut swr_device) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut sdrv: *const swr_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *const swr_driver);
    if (!(!(swr_dev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    dev = (((&raw mut (*(swr_dev)).dev)) as *mut device);
    sdrv = ((to_swr_driver((*(dev)).driver)) as *const swr_driver);
    if (!(!(sdrv).is_null())) {
        return (0 as i32);
    }
    if ((*(sdrv)).device_down).is_some() {
        return (((*(sdrv)).device_down).unwrap_unchecked())(to_swr_device(dev));
    }
    return ((19 as i32)).wrapping_neg();
}

// source line 717
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swr_reset_device(mut swr_dev: *mut swr_device) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut sdrv: *const swr_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *const swr_driver);
    if (!(!(swr_dev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    dev = (((&raw mut (*(swr_dev)).dev)) as *mut device);
    sdrv = ((to_swr_driver((*(dev)).driver)) as *const swr_driver);
    if (!(!(sdrv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((*(sdrv)).reset_device).is_some() {
        return (((*(sdrv)).reset_device).unwrap_unchecked())(to_swr_device(dev));
    }
    return ((19 as i32)).wrapping_neg();
}

// source line 746
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swr_set_device_group(mut swr_dev: *mut swr_device, mut id: u8) -> i32 {
    let mut master: *mut swr_master = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_master);
    if (!(!(swr_dev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(swr_dev)).group_id = id;
    master = (*(swr_dev)).master;
    if (((!((id) != 0))) && (!(master).is_null())) {
        (*(master)).gr_sid = (0 as u8);
    }
    return (0 as i32);
}

// source line 762
unsafe extern "C" fn swr_drv_probe(mut dev: *mut device) -> i32 {
    let mut sdrv: *const swr_driver = ((to_swr_driver((*(dev)).driver)) as *const swr_driver);
    if (!(!(sdrv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((*(sdrv)).probe).is_some() {
        return (((*(sdrv)).probe).unwrap_unchecked())(to_swr_device(dev));
    }
    return ((19 as i32)).wrapping_neg();
}

// source line 774
unsafe extern "C" fn swr_drv_remove(mut dev: *mut device) -> i32 {
    let mut sdrv: *const swr_driver = ((to_swr_driver((*(dev)).driver)) as *const swr_driver);
    if (!(!(sdrv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((*(sdrv)).remove).is_some() {
        return (((*(sdrv)).remove).unwrap_unchecked())(to_swr_device(dev));
    }
    return ((19 as i32)).wrapping_neg();
}

// source line 786
unsafe extern "C" fn swr_drv_shutdown(mut dev: *mut device) {
    let mut sdrv: *const swr_driver = ((to_swr_driver((*(dev)).driver)) as *const swr_driver);
    if (!(!(sdrv).is_null())) {
        return;
    }
    if ((*(sdrv)).shutdown).is_some() {
        (((*(sdrv)).shutdown).unwrap_unchecked())(to_swr_device(dev));
    }
}

// source line 802
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swr_driver_register(mut drv: *mut swr_driver) -> i32 {
    ((*(drv)).driver).bus = (((((&raw mut (soundwire_type))) as *mut bus_type)) as *const bus_type);
    if ((*(drv)).probe).is_some() {
        ((*(drv)).driver).probe = Some(swr_drv_probe);
    }
    if ((*(drv)).remove).is_some() {
        ((*(drv)).driver).remove = Some(swr_drv_remove);
    }
    if ((*(drv)).shutdown).is_some() {
        ((*(drv)).driver).shutdown = Some(swr_drv_shutdown);
    }
    return driver_register((((&raw mut (*(drv)).driver)) as *mut device_driver));
}

// source line 821
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swr_driver_unregister(mut drv: *mut swr_driver) {
    if !(drv).is_null() {
        driver_unregister((((&raw mut (*(drv)).driver)) as *mut device_driver));
    }
}

// source line 828
unsafe extern "C" fn swr_match_ctrl_to_boardinfo(mut master: *mut swr_master, mut bi: *mut swr_boardinfo) {
    let mut swr: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    if (((*(master)).bus_num) != ((((*(bi)).bus_num) as u32))) {
        {  };
        return;
    }
    swr = swr_new_device(master, ((bi) as *const swr_boardinfo));
    if (!(!(swr).is_null())) {
        { {
}
_dev_err((((((&raw mut (*(master)).dev)) as *mut device)) as *const device), ((b"can't create new device for %s\n\0".as_ptr()) as *const u8), (((&raw mut (*((*(bi)).swr_slave)).name)) as *mut u8));
 };
    }
}

// source line 854
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swr_master_add_boarddevices(mut master: *mut swr_master) {
    let mut bi: *mut boardinfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut boardinfo);
    mutex_lock((((&raw mut (board_lock))) as *mut mutex));
    list_add_tail((((&raw mut (*(master)).list)) as *mut list_head), (((&raw mut (swr_master_list))) as *mut list_head));
    {
        bi = { {
}
((((((((*((((&raw mut (board_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut boardinfo) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut boardinfo = { {
}
(((((((((*(bi)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut boardinfo) }; bi = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(bi)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (board_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            swr_match_ctrl_to_boardinfo(master, (((&raw mut (*(bi)).board_info)) as *mut swr_boardinfo));
        }
    }
    mutex_unlock((((&raw mut (board_lock))) as *mut mutex));
}

// source line 866
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_matching_swr_slave_device(mut np: *mut device_node) -> *mut swr_device {
    let mut swr: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut master: *mut swr_master = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_master);
    let mut found: bool = false;
    '__lbl_exit: {
        swr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
        found = ((0 as i32)) != 0;
        mutex_lock((((&raw mut (board_lock))) as *mut mutex));
        {
            master = { {
}
((((((((*((((&raw mut (swr_master_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((824 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_master) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut swr_master = { {
}
(((((((((*(master)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((824 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_master) }; master = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(master)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (swr_master_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                mutex_lock((((&raw mut (*(master)).mlock)) as *mut mutex));
                {
                    swr = { {
}
((((((((*((((&raw mut (*(master)).devices)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) };
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut swr_device = { {
}
(((((((((*(swr)).dev_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_device) }; swr = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(swr)).dev_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(master)).devices)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                        if ((((*(swr)).dev).of_node) == (np)) {
                            found = ((1 as i32)) != 0;
                            mutex_unlock((((&raw mut (*(master)).mlock)) as *mut mutex));
                            break '__lbl_exit;
                        }
                    }
                }
                mutex_unlock((((&raw mut (*(master)).mlock)) as *mut mutex));
            }
        }
    } // label: exit
    mutex_unlock((((&raw mut (board_lock))) as *mut mutex));
    if (!(found)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    }
    return swr;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device)
}

// source line 892
unsafe extern "C" fn swr_unregister_device(mut swr: *mut swr_device) {
    if !(swr).is_null() {
        device_unregister((((&raw mut (*(swr)).dev)) as *mut device));
    }
}

// source line 898
unsafe extern "C" fn swr_master_release(mut dev: *mut device) {
}

// source line 909
unsafe extern "C" fn __unregister(mut dev: *mut device, mut null: *mut core::ffi::c_void) -> i32 {
    swr_unregister_device(to_swr_device(dev));
    return (0 as i32);
}

// source line 922
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swr_unregister_master(mut master: *mut swr_master) {
    let mut dummy: i32 = 0 as i32;
    let mut m_ctrl: *mut swr_master = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_master);
    mutex_lock((((&raw mut (swr_lock))) as *mut mutex));
    m_ctrl = ((idr_find((((((&raw mut (master_idr))) as *mut idr)) as *const idr), (((*(master)).bus_num) as u64))) as *mut swr_master);
    mutex_unlock((((&raw mut (swr_lock))) as *mut mutex));
    if ((m_ctrl) != (master)) {
        return;
    }
    mutex_lock((((&raw mut (board_lock))) as *mut mutex));
    list_del((((&raw mut (*(master)).list)) as *mut list_head));
    mutex_unlock((((&raw mut (board_lock))) as *mut mutex));
    mutex_lock((((&raw mut (swr_lock))) as *mut mutex));
    idr_remove((((&raw mut (master_idr))) as *mut idr), (((*(master)).bus_num) as u64));
    mutex_unlock((((&raw mut (swr_lock))) as *mut mutex));
    dummy = device_for_each_child((((&raw mut (*(master)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), Some(__unregister));
    device_unregister((((&raw mut (*(master)).dev)) as *mut device));
}

// source line 955
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swr_register_master(mut master: *mut swr_master) -> i32 {
    let mut id: i32 = 0 as i32;
    let mut status: i32 = 0 as i32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_done: {
        status = (0 as i32);
        mutex_lock((((&raw mut (swr_lock))) as *mut mutex));
        id = of_alias_get_id(((((*(master)).dev).of_node) as *const device_node), ((b"swr\0".as_ptr()) as *const u8));
        if ((id) >= ((0 as i32))) {
            (*(master)).bus_num = ((id) as u32);
        }
        id = idr_alloc((((&raw mut (master_idr))) as *mut idr), ((master) as *mut core::ffi::c_void), (((*(master)).bus_num) as i32), (((((*(master)).bus_num).wrapping_add((((1 as i32)) as u32)))) as i32), (3264 as u32));
        mutex_unlock((((&raw mut (swr_lock))) as *mut mutex));
        if ((id) < ((0 as i32))) {
            return id;
        }
        (*(master)).bus_num = ((id) as u32);
        dev_set_name((((&raw mut (*(master)).dev)) as *mut device), ((b"swr%u\0".as_ptr()) as *const u8), (*(master)).bus_num);
        ((*(master)).dev).bus = (((((&raw mut (soundwire_type))) as *mut bus_type)) as *const bus_type);
        ((*(master)).dev).r#type = (((((&raw mut (swr_master_type))) as *mut device_type)) as *const device_type);
        {
            __mutex_init((((&raw mut (*(master)).mlock)) as *mut mutex), ((b"&master->mlock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        status = device_register((((&raw mut (*(master)).dev)) as *mut device));
        if ((status) < ((0 as i32))) {
            break '__lbl_done;
        }
        INIT_LIST_HEAD((((&raw mut (*(master)).devices)) as *mut list_head));
        (0 as i32);
        return (0 as i32);
    } // label: done
    idr_remove((((&raw mut (master_idr))) as *mut idr), (((*(master)).bus_num) as u64));
    return status;
    0 as i32
}

// source line 1000
unsafe extern "C" fn swr_match(mut id: *const swr_device_id, mut swr_dev: *const swr_device) -> *const swr_device_id {
    '__kf_loop_1: while ((*((((&raw const (*(id)).name)) as *const u8)).wrapping_offset(((0 as i32)) as isize))) != 0 {
        if ((strcmp((((&raw const (*(swr_dev)).name)) as *const u8), (((&raw const (*(id)).name)) as *const u8))) == ((0 as i32))) {
            return id;
        }
        { let __old = id; let __nv = (__old).wrapping_offset(1); id = __nv; __old };
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *const swr_device_id);
}

// source line 1011
unsafe extern "C" fn swr_device_match(mut dev: *mut device, mut driver: *const device_driver) -> i32 {
    let mut swr_dev: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut drv: *const swr_driver = { {
}
(((((((driver) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *const swr_driver) };
    if (!(!(drv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(dev)).r#type) == ((((((&raw mut (swr_dev_type))) as *mut device_type)) as *const device_type))) {
        swr_dev = to_swr_device(dev);
        if (!(!(swr_dev).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        return (0 as i32);
    }
    if !((*(drv)).id_table).is_null() {
        return ((((swr_match((*(drv)).id_table, ((swr_dev) as *const swr_device))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const swr_device_id)))) as i32);
    }
    if !((*(driver)).name).is_null() {
        return ((((strcmp((((((&raw mut (*(swr_dev)).name)) as *mut u8)) as *const u8), (*(driver)).name)) == ((0 as i32)))) as i32);
    }
    return (0 as i32);
}

// source line 1035
unsafe extern "C" fn swr_legacy_suspend(mut dev: *mut device, mut mesg: pm_message) -> i32 {
    let mut swr_dev: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut driver: *mut swr_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_driver);
    if (((*(dev)).r#type) == ((((((&raw mut (swr_dev_type))) as *mut device_type)) as *const device_type))) {
        swr_dev = to_swr_device(dev);
    }
    if (((!(!(swr_dev).is_null()))) || ((!(!((*(dev)).driver).is_null())))) {
        return (0 as i32);
    }
    driver = to_swr_driver((*(dev)).driver);
    if (!(((*(driver)).suspend).is_some())) {
        return (0 as i32);
    }
    return (((*(driver)).suspend).unwrap_unchecked())(swr_dev, mesg);
}

// source line 1053
unsafe extern "C" fn swr_legacy_resume(mut dev: *mut device) -> i32 {
    let mut swr_dev: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut driver: *mut swr_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_driver);
    if (((*(dev)).r#type) == ((((((&raw mut (swr_dev_type))) as *mut device_type)) as *const device_type))) {
        swr_dev = to_swr_device(dev);
    }
    if (((!(!(swr_dev).is_null()))) || ((!(!((*(dev)).driver).is_null())))) {
        return (0 as i32);
    }
    driver = to_swr_driver((*(dev)).driver);
    if (!(((*(driver)).resume).is_some())) {
        return (0 as i32);
    }
    return (((*(driver)).resume).unwrap_unchecked())(swr_dev);
}

// source line 1071
unsafe extern "C" fn swr_pm_suspend(mut dev: *mut device) -> i32 {
    let mut pm: *const dev_pm_ops = (if !((*(dev)).driver).is_null() { (*((*(dev)).driver)).pm } else { (core::ptr::null_mut::<core::ffi::c_void>() as *const dev_pm_ops) });
    if !(pm).is_null() {
        return pm_generic_suspend(dev);
    } else {
        return swr_legacy_suspend(dev, { let mut __init: pm_message = core::mem::zeroed();
__init.event = (2 as i32);
__init });
    }
    0 as i32
}

// source line 1081
unsafe extern "C" fn swr_pm_resume(mut dev: *mut device) -> i32 {
    let mut pm: *const dev_pm_ops = (if !((*(dev)).driver).is_null() { (*((*(dev)).driver)).pm } else { (core::ptr::null_mut::<core::ffi::c_void>() as *const dev_pm_ops) });
    if !(pm).is_null() {
        return pm_generic_resume(dev);
    } else {
        return swr_legacy_resume(dev);
    }
    0 as i32
}

// source line 1116
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn soundwire_exit() {
    device_unregister((((&raw mut (soundwire_dev))) as *mut device));
    bus_unregister((((((&raw mut (soundwire_type))) as *mut bus_type)) as *const bus_type));
}

// source line 1122
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn soundwire_init() -> i32 {
    let mut retval: i32 = bus_register((((((&raw mut (soundwire_type))) as *mut bus_type)) as *const bus_type));
    if (!((retval) != 0)) {
        retval = device_register((((&raw mut (soundwire_dev))) as *mut device));
    }
    if (retval) != 0 {
        bus_unregister((((((&raw mut (soundwire_type))) as *mut bus_type)) as *const bus_type));
    }
    return retval;
}

