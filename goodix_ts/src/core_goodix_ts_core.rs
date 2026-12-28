// ===========================================================================
// LAYER 1: Module Core Logic — goodix_ts_core
// Source: qcom/opensource/touch-drivers/goodix_berlin_driver/goodix_ts_core.c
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
    pub static mut active_panel: *mut drm_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel);
    #[unsafe(no_mangle)]
    pub static mut goodix_modules: goodix_module = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut core_module_prob_sate: i32 = (0 as i32);
    #[unsafe(no_mangle)]
    pub static mut goodix_later_init_tmutex: mutex = unsafe { core::mem::zeroed() };
    pub static goodix_ext_ops: sysfs_ops = unsafe { { let mut __init: sysfs_ops = core::mem::zeroed();
__init.show = Some(goodix_ext_sysfs_show);
__init.store = Some(goodix_ext_sysfs_store);
__init } };
    pub static mut goodix_ext_ktype: kobj_type = unsafe { { let mut __init: kobj_type = core::mem::zeroed();
__init.release = Some(goodix_ext_sysfs_release);
__init.sysfs_ops = (((&raw const (goodix_ext_ops))) as *const sysfs_ops);
__init } };
    pub static mut rw_addr: u32 = 0 as u32;
    pub static mut rw_len: u32 = 0 as u32;
    pub static mut rw_flag: u8 = 0 as u8;
    pub static mut store_buf: [u8; 32] = [0 as u8; 32];
    pub static mut show_buf: [u8; 4096] = [0 as u8; 4096];
    pub static mut dev_attr_driver_info: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"driver_info\0".as_ptr()) as *const u8);
__init.attr.mode = (((288 as i32)) as u16);
__init.show = Some(driver_info_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_chip_info: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"chip_info\0".as_ptr()) as *const u8);
__init.attr.mode = (((288 as i32)) as u16);
__init.show = Some(chip_info_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_reset: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"reset\0".as_ptr()) as *const u8);
__init.attr.mode = (((144 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(goodix_ts_reset_store);
__init } };
    pub static mut dev_attr_send_cfg: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"send_cfg\0".as_ptr()) as *const u8);
__init.attr.mode = (((144 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(goodix_ts_send_cfg_store);
__init } };
    pub static mut dev_attr_read_cfg: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"read_cfg\0".as_ptr()) as *const u8);
__init.attr.mode = (((288 as i32)) as u16);
__init.show = Some(read_cfg_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_reg_rw: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"reg_rw\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(goodix_ts_reg_rw_show);
__init.store = Some(goodix_ts_reg_rw_store);
__init } };
    pub static mut dev_attr_irq_info: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"irq_info\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(goodix_ts_irq_info_show);
__init.store = Some(goodix_ts_irq_info_store);
__init } };
    pub static mut dev_attr_esd_info: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"esd_info\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(goodix_ts_esd_info_show);
__init.store = Some(goodix_ts_esd_info_store);
__init } };
    pub static mut dev_attr_debug_log: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"debug_log\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(goodix_ts_debug_log_show);
__init.store = Some(goodix_ts_debug_log_store);
__init } };
    pub static mut sysfs_attrs: [*mut attribute; 10] = unsafe { { let mut __init: [*mut attribute; 10] = core::mem::zeroed();
__init[0] = (((&raw mut (dev_attr_driver_info).attr)) as *mut attribute);
__init[1] = (((&raw mut (dev_attr_chip_info).attr)) as *mut attribute);
__init[2] = (((&raw mut (dev_attr_reset).attr)) as *mut attribute);
__init[3] = (((&raw mut (dev_attr_send_cfg).attr)) as *mut attribute);
__init[4] = (((&raw mut (dev_attr_read_cfg).attr)) as *mut attribute);
__init[5] = (((&raw mut (dev_attr_reg_rw).attr)) as *mut attribute);
__init[6] = (((&raw mut (dev_attr_irq_info).attr)) as *mut attribute);
__init[7] = (((&raw mut (dev_attr_esd_info).attr)) as *mut attribute);
__init[8] = (((&raw mut (dev_attr_debug_log).attr)) as *mut attribute);
__init[9] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static sysfs_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (sysfs_attrs))) as *mut *mut attribute);
__init } };
    pub static rawdata_proc_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_open = Some(rawdata_proc_open);
__init.proc_read = Some(seq_read);
__init.proc_lseek = Some(seq_lseek);
__init.proc_release = Some(single_release);
__init } };
    pub static mut ts_notifier_list: blocking_notifier_head = unsafe { { let mut __init: blocking_notifier_head = core::mem::zeroed();
__init.rwsem.count.counter = (0 as i64);
__init.rwsem.owner.counter = (0 as i64);
__init.rwsem.osq.tail.counter = (0 as i32);
__init.rwsem.wait_lock.raw_lock.val.counter = (0 as i32);
__init.rwsem.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rwsem_waiter);
__init.head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut notifier_block);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static ts_core_ids: [platform_device_id; 3] = unsafe { { let mut __init: [platform_device_id; 3] = core::mem::zeroed();
__init[0].name[0] = 103u8;
__init[0].name[1] = 111u8;
__init[0].name[2] = 111u8;
__init[0].name[3] = 100u8;
__init[0].name[4] = 105u8;
__init[0].name[5] = 120u8;
__init[0].name[6] = 95u8;
__init[0].name[7] = 116u8;
__init[0].name[8] = 115u8;
__init[1].name[0] = 103u8;
__init[1].name[1] = 111u8;
__init[1].name[2] = 111u8;
__init[1].name[3] = 100u8;
__init[1].name[4] = 105u8;
__init[1].name[5] = 120u8;
__init[1].name[6] = 95u8;
__init[1].name[7] = 116u8;
__init[1].name[8] = 115u8;
__init[1].name[9] = 50u8;
__init } };
    pub static mut goodix_ts_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.driver.name = ((b"goodix_ts\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.probe = Some(goodix_ts_probe);
__init.remove = Some(goodix_ts_remove);
__init.id_table = (((&raw const (ts_core_ids))) as *const platform_device_id);
__init } };
}
use __globals::active_panel;
pub use __globals::goodix_modules;
pub use __globals::core_module_prob_sate;
pub use __globals::goodix_later_init_tmutex;
use __globals::goodix_ext_ops;
use __globals::goodix_ext_ktype;
use __globals::rw_addr;
use __globals::rw_len;
use __globals::rw_flag;
use __globals::store_buf;
use __globals::show_buf;
use __globals::dev_attr_driver_info;
use __globals::dev_attr_chip_info;
use __globals::dev_attr_reset;
use __globals::dev_attr_send_cfg;
use __globals::dev_attr_read_cfg;
use __globals::dev_attr_reg_rw;
use __globals::dev_attr_irq_info;
use __globals::dev_attr_esd_info;
use __globals::dev_attr_debug_log;
use __globals::sysfs_attrs;
use __globals::sysfs_group;
use __globals::rawdata_proc_fops;
use __globals::ts_notifier_list;
use __globals::ts_core_ids;
use __globals::goodix_ts_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_goodix_ts__platform__ts_core_ids\n.set __mod_device_table__kmod_goodix_ts__platform__ts_core_ids, ts_core_ids\n.type __mod_device_table__kmod_goodix_ts__platform__ts_core_ids, %object\n.size __mod_device_table__kmod_goodix_ts__platform__ts_core_ids, 96");
core::arch::global_asm!(".globl init_module\n.set init_module, goodix_ts_core_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, goodix_ts_core_exit");

// source line 41
unsafe extern "C" fn goodix_register_for_panel_events(mut dp: *mut device_node, mut cd: *mut goodix_ts_core) {
    let mut cookie: *mut core::ffi::c_void = panel_event_notifier_register((((1 as i32)) as u32), (0 as u32), active_panel, Some(goodix_panel_notifier_callback), ((cd) as *mut core::ffi::c_void));
    if (!(!(cookie).is_null())) {
        { {
}
_printk(((b"\x013Failed to register for panel events\n\0".as_ptr()) as *const u8)) };
        return;
    }
    {
        if debug_log_flag {
            { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] registered for panel notifications panel: 0x%pK\n\n\0".as_ptr()) as *const u8), ((b"goodix_register_for_panel_events\0".as_ptr()) as *const u8), (55 as i32), active_panel) };
        }
    }
    (*(cd)).notifier_cookie = cookie;
}

// source line 74
unsafe extern "C" fn __do_register_ext_module(mut module: *mut goodix_ext_module) -> i32 {
    let mut ext_module: *mut goodix_ext_module = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ext_module);
    let mut next: *mut goodix_ext_module = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ext_module);
    let mut insert_point: *mut list_head = (((&raw mut (goodix_modules).head)) as *mut list_head);
    if (((*(module)).priority) == ((0 as u32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Priority of module [%s] needs to be set\n\0".as_ptr()) as *const u8), ((b"__do_register_ext_module\0".as_ptr()) as *const u8), (82 as i32), (*(module)).name) };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (goodix_modules).mutex)) as *mut mutex));
    if (!((list_empty((((((&raw mut (goodix_modules).head)) as *mut list_head)) as *const list_head))) != 0)) {
        {
            { { let __v: *mut goodix_ext_module = { {
}
((((((((*((((&raw mut (goodix_modules).head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) }; ext_module = __v; __v }; { let __v: *mut goodix_ext_module = { {
}
(((((((((*(ext_module)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) }; next = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut goodix_ext_module = next; ext_module = __v; __v }; { let __v: *mut goodix_ext_module = { {
}
(((((((((*(next)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) }; next = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(ext_module)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (goodix_modules).head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if ((ext_module) == (module)) {
                    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Module [%s] already exists\n\0".as_ptr()) as *const u8), ((b"__do_register_ext_module\0".as_ptr()) as *const u8), (92 as i32), (*(module)).name) };
                    mutex_unlock((((&raw mut (goodix_modules).mutex)) as *mut mutex));
                    return (0 as i32);
                }
            }
        }
        {
            { { let __v: *mut goodix_ext_module = { {
}
((((((((*((((&raw mut (goodix_modules).head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) }; ext_module = __v; __v }; { let __v: *mut goodix_ext_module = { {
}
(((((((((*(ext_module)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) }; next = __v; __v } };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut goodix_ext_module = next; ext_module = __v; __v }; { let __v: *mut goodix_ext_module = { {
}
(((((((((*(next)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) }; next = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(ext_module)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (goodix_modules).head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                if (((*(ext_module)).priority) >= ((*(module)).priority)) {
                    insert_point = (((&raw mut (*(ext_module)).list)) as *mut list_head);
                    break '__kf_loop_2;
                }
            }
        }
    }
    if ((!((*(module)).funcs).is_null()) && (((*((*(module)).funcs)).init).is_some())) {
        if (((((*((*(module)).funcs)).init).unwrap_unchecked())((goodix_modules).core_data, module)) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Module [%s] init error\n\0".as_ptr()) as *const u8), ((b"__do_register_ext_module\0".as_ptr()) as *const u8), (112 as i32), (if !((*(module)).name).is_null() { (*(module)).name } else { ((b" \0".as_ptr()) as *mut u8) })) };
            mutex_unlock((((&raw mut (goodix_modules).mutex)) as *mut mutex));
            return ((14 as i32)).wrapping_neg();
        }
    }
    list_add((((&raw mut (*(module)).list)) as *mut list_head), (*(insert_point)).prev);
    mutex_unlock((((&raw mut (goodix_modules).mutex)) as *mut mutex));
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Module [%s] registered,priority:%u\n\0".as_ptr()) as *const u8), ((b"__do_register_ext_module\0".as_ptr()) as *const u8), (122 as i32), (*(module)).name, (*(module)).priority) };
    return (0 as i32);
}

// source line 126
unsafe extern "C" fn goodix_register_ext_module_work(mut work: *mut work_struct) {
    let mut module: *mut goodix_ext_module = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((112 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) };
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] module register work IN\n\0".as_ptr()) as *const u8), ((b"goodix_register_ext_module_work\0".as_ptr()) as *const u8), (131 as i32)) };
    if ((core_module_prob_sate) != ((1 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Can't register ext_module core error\n\0".as_ptr()) as *const u8), ((b"goodix_register_ext_module_work\0".as_ptr()) as *const u8), (135 as i32)) };
        return;
    }
    if (__do_register_ext_module(module)) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed register module: %s\n\0".as_ptr()) as *const u8), ((b"goodix_register_ext_module_work\0".as_ptr()) as *const u8), (140 as i32), (*(module)).name) };
    } else {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] success register module: %s\n\0".as_ptr()) as *const u8), ((b"goodix_register_ext_module_work\0".as_ptr()) as *const u8), (142 as i32), (*(module)).name) };
    }
}

// source line 145
unsafe extern "C" fn goodix_core_module_init() {
    if (goodix_modules).initilized {
        return;
    }
    (goodix_modules).initilized = ((1 as i32)) != 0;
    INIT_LIST_HEAD((((&raw mut (goodix_modules).head)) as *mut list_head));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (goodix_modules).mutex)) as *mut mutex), ((b"&goodix_modules.mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
}

// source line 163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn goodix_register_ext_module(mut module: *mut goodix_ext_module) -> i32 {
    if (!(!(module).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] IN\n\0".as_ptr()) as *const u8), ((b"goodix_register_ext_module\0".as_ptr()) as *const u8), (168 as i32)) };
    goodix_core_module_init();
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(module)).work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(module)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(module)).work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(module)).work)) as *mut work_struct))).func = Some(goodix_register_ext_module_work);
        }
    }
    schedule_work((((&raw mut (*(module)).work)) as *mut work_struct));
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] OUT\n\0".as_ptr()) as *const u8), ((b"goodix_register_ext_module\0".as_ptr()) as *const u8), (174 as i32)) };
    return (0 as i32);
}

// source line 182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn goodix_register_ext_module_no_wait(mut module: *mut goodix_ext_module) -> i32 {
    if (!(!(module).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] IN\n\0".as_ptr()) as *const u8), ((b"goodix_register_ext_module_no_wait\0".as_ptr()) as *const u8), (187 as i32)) };
    goodix_core_module_init();
    if ((core_module_prob_sate) != ((1 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Can't register ext_module core error\n\0".as_ptr()) as *const u8), ((b"goodix_register_ext_module_no_wait\0".as_ptr()) as *const u8), (191 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    return __do_register_ext_module(module);
}

// source line 204
#[unsafe(no_mangle)]
pub unsafe extern "C" fn goodix_unregister_ext_module(mut module: *mut goodix_ext_module) -> i32 {
    let mut ext_module: *mut goodix_ext_module = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ext_module);
    let mut next: *mut goodix_ext_module = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ext_module);
    let mut found: bool = ((0 as i32)) != 0;
    if (!(!(module).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!((goodix_modules).initilized)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((goodix_modules).core_data).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (goodix_modules).mutex)) as *mut mutex));
    if (!((list_empty((((((&raw mut (goodix_modules).head)) as *mut list_head)) as *const list_head))) != 0)) {
        {
            { { let __v: *mut goodix_ext_module = { {
}
((((((((*((((&raw mut (goodix_modules).head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) }; ext_module = __v; __v }; { let __v: *mut goodix_ext_module = { {
}
(((((((((*(ext_module)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) }; next = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut goodix_ext_module = next; ext_module = __v; __v }; { let __v: *mut goodix_ext_module = { {
}
(((((((((*(next)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) }; next = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(ext_module)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (goodix_modules).head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if ((ext_module) == (module)) {
                    found = ((1 as i32)) != 0;
                    break '__kf_loop_1;
                }
            }
        }
    } else {
        mutex_unlock((((&raw mut (goodix_modules).mutex)) as *mut mutex));
        return (0 as i32);
    }
    if (!(found)) {
        {
            if debug_log_flag {
                { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] Module [%s] never registed\n\0".as_ptr()) as *const u8), ((b"goodix_unregister_ext_module\0".as_ptr()) as *const u8), (234 as i32), (*(module)).name) };
            }
        }
        mutex_unlock((((&raw mut (goodix_modules).mutex)) as *mut mutex));
        return (0 as i32);
    }
    list_del((((&raw mut (*(module)).list)) as *mut list_head));
    mutex_unlock((((&raw mut (goodix_modules).mutex)) as *mut mutex));
    if ((!((*(module)).funcs).is_null()) && (((*((*(module)).funcs)).exit).is_some())) {
        (((*((*(module)).funcs)).exit).unwrap_unchecked())((goodix_modules).core_data, module);
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Moudle [%s] unregistered\n\0".as_ptr()) as *const u8), ((b"goodix_unregister_ext_module\0".as_ptr()) as *const u8), (246 as i32), (if !((*(module)).name).is_null() { (*(module)).name } else { ((b" \0".as_ptr()) as *mut u8) })) };
    return (0 as i32);
}

// source line 250
unsafe extern "C" fn goodix_ext_sysfs_release(mut kobj: *mut kobject) {
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Kobject released!\n\0".as_ptr()) as *const u8), ((b"goodix_ext_sysfs_release\0".as_ptr()) as *const u8), (252 as i32)) };
}

// source line 260
unsafe extern "C" fn goodix_ext_sysfs_show(mut kobj: *mut kobject, mut attr: *mut attribute, mut buf: *mut u8) -> i64 {
    let mut module: *mut goodix_ext_module = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) };
    let mut ext_attr: *mut goodix_ext_attribute = { {
}
(((((((attr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_attribute) };
    if ((*(ext_attr)).show).is_some() {
        return (((*(ext_attr)).show).unwrap_unchecked())(module, buf);
    }
    return ((((5 as i32)).wrapping_neg()) as i64);
}

// source line 272
unsafe extern "C" fn goodix_ext_sysfs_store(mut kobj: *mut kobject, mut attr: *mut attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut module: *mut goodix_ext_module = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) };
    let mut ext_attr: *mut goodix_ext_attribute = { {
}
(((((((attr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_attribute) };
    if ((*(ext_attr)).store).is_some() {
        return (((*(ext_attr)).store).unwrap_unchecked())(module, buf, count);
    }
    return ((((5 as i32)).wrapping_neg()) as i64);
}

// source line 294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn goodix_get_default_ktype() -> *mut kobj_type {
    return (((&raw mut (goodix_ext_ktype))) as *mut kobj_type);
}

// source line 299
#[unsafe(no_mangle)]
pub unsafe extern "C" fn goodix_get_default_kobj() -> *mut kobject {
    let mut kobj: *mut kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    if ((!((goodix_modules).core_data).is_null()) && (!((*((goodix_modules).core_data)).pdev).is_null())) {
        kobj = (((&raw mut ((*((*((goodix_modules).core_data)).pdev)).dev).kobj)) as *mut kobject);
    }
    return kobj;
}

// source line 310
unsafe extern "C" fn driver_info_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((snprintf(buf, (4096 as u64), ((b"DriverVersion:%s\n\0".as_ptr()) as *const u8), ((b"v1.2.4\0".as_ptr()) as *mut u8))) as i64);
}

// source line 318
unsafe extern "C" fn chip_info_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut cd: *mut goodix_ts_core = ((dev_get_drvdata(((dev) as *const device))) as *mut goodix_ts_core);
    let mut hw_ops: *mut goodix_ts_hw_ops = (*(cd)).hw_ops;
    let mut chip_ver: goodix_fw_version = core::mem::zeroed::<goodix_fw_version>();
    let mut ic_info: goodix_ic_info = core::mem::zeroed::<goodix_ic_info>();
    let mut temp_pid: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ret: i32 = 0 as i32;
    let mut cnt: i32 = ((22 as i32)).wrapping_neg();
    if ((*(hw_ops)).read_version).is_some() {
        ret = (((*(hw_ops)).read_version).unwrap_unchecked())(cd, (((&raw mut (chip_ver))) as *mut goodix_fw_version));
        if (!((ret) != 0)) {
            memcpy((((((&raw mut (temp_pid))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (chip_ver).rom_pid)) as *mut u8)) as *const core::ffi::c_void), (6u64));
            cnt = snprintf(((((buf).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (4096 as u64), ((b"rom_pid:%s\nrom_vid:%02x%02x%02x\n\0".as_ptr()) as *const u8), (((&raw mut (temp_pid))) as *mut u8), (((*((((&raw mut (chip_ver).rom_vid)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (chip_ver).rom_vid)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (chip_ver).rom_vid)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32));
            { let __old = cnt; let __nv = __old.wrapping_add(snprintf(((((buf).wrapping_offset((cnt) as isize))) as *mut u8), (4096 as u64), ((b"patch_pid:%s\npatch_vid:%02x%02x%02x%02x\n\0".as_ptr()) as *const u8), (((&raw mut (chip_ver).patch_pid)) as *mut u8), (((*((((&raw mut (chip_ver).patch_vid)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (chip_ver).patch_vid)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (chip_ver).patch_vid)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (chip_ver).patch_vid)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32))); cnt = __nv; __nv };
            { let __old = cnt; let __nv = __old.wrapping_add(snprintf(((((buf).wrapping_offset((cnt) as isize))) as *mut u8), (4096 as u64), ((b"sensorid:%d\n\0".as_ptr()) as *const u8), (((chip_ver).sensor_id) as i32))); cnt = __nv; __nv };
        }
    }
    if ((*(hw_ops)).get_ic_info).is_some() {
        ret = (((*(hw_ops)).get_ic_info).unwrap_unchecked())(cd, (((&raw mut (ic_info))) as *mut goodix_ic_info));
        if (!((ret) != 0)) {
            { let __old = cnt; let __nv = __old.wrapping_add(snprintf(((((buf).wrapping_offset((cnt) as isize))) as *mut u8), (4096 as u64), ((b"config_id:%x\n\0".as_ptr()) as *const u8), goodix_ic_info_version::__fld_get_config_id((((&raw mut (ic_info).version)) as *const goodix_ic_info_version)))); cnt = __nv; __nv };
            { let __old = cnt; let __nv = __old.wrapping_add(snprintf(((((buf).wrapping_offset((cnt) as isize))) as *mut u8), (4096 as u64), ((b"config_version:%x\n\0".as_ptr()) as *const u8), ((((ic_info).version).config_version) as i32))); cnt = __nv; __nv };
        }
    }
    return ((cnt) as i64);
}

// source line 364
unsafe extern "C" fn goodix_ts_reset_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut core_data: *mut goodix_ts_core = ((dev_get_drvdata(((dev) as *const device))) as *mut goodix_ts_core);
    let mut hw_ops: *mut goodix_ts_hw_ops = (*(core_data)).hw_ops;
    if (((!(!(buf).is_null()))) || (((count) <= ((0 as u64))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((48 as i32))) {
        (((*(hw_ops)).reset).unwrap_unchecked())(core_data, (100 as i32));
    }
    return ((count) as i64);
}

// source line 380
unsafe extern "C" fn read_cfg_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut core_data: *mut goodix_ts_core = ((dev_get_drvdata(((dev) as *const device))) as *mut goodix_ts_core);
    let mut hw_ops: *mut goodix_ts_hw_ops = (*(core_data)).hw_ops;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut offset: i32 = 0 as i32;
    let mut cfg_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    cfg_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4096 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4096 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(cfg_buf).is_null())) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    if ((*(hw_ops)).read_config).is_some() {
        ret = (((*(hw_ops)).read_config).unwrap_unchecked())(core_data, cfg_buf, (((4096 as u64)) as i32));
    } else {
        ret = ((22 as i32)).wrapping_neg();
    }
    if ((ret) > ((0 as i32))) {
        offset = (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((200 as i32)))) { break '__kf_loop_1; }
                { let __old = offset; let __nv = __old.wrapping_add(snprintf(((((buf).wrapping_offset((offset) as isize))) as *mut u8), (((4096 as u64)).wrapping_sub(((offset) as u64))), ((b"%02x,\0".as_ptr()) as *const u8), (((*(cfg_buf).wrapping_offset((i) as isize))) as i32))); offset = __nv; __nv };
                if (({ let __a: i32 = ((i).wrapping_add((1 as i32))); let __b: i32 = (20 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as i32))) {
                    (*(buf).wrapping_offset(({ let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old }) as isize)) = (((10 as i32)) as u8);
                }
            }
        }
    }
    kfree(((cfg_buf) as *const core::ffi::c_void));
    if ((ret) <= ((0 as i32))) {
        return ((ret) as i64);
    }
    return ((offset) as i64);
}

// source line 417
unsafe extern "C" fn ascii2hex(mut a: u8) -> u8 {
    let mut value: i8 = (0 as i8);
    if ((((((a) as i32)) >= ((48 as i32)))) && (((((a) as i32)) <= ((57 as i32))))) {
        value = ((((((a) as i32)).wrapping_sub((48 as i32)))) as i8);
    } else {
        if ((((((a) as i32)) >= ((65 as i32)))) && (((((a) as i32)) <= ((70 as i32))))) {
            value = ((((((((a) as i32)).wrapping_sub((65 as i32)))).wrapping_add((10 as i32)))) as i8);
        } else {
            if ((((((a) as i32)) >= ((97 as i32)))) && (((((a) as i32)) <= ((102 as i32))))) {
                value = ((((((((a) as i32)).wrapping_sub((97 as i32)))).wrapping_add((10 as i32)))) as i8);
            } else {
                value = (((255 as i32)) as i8);
            }
        }
    }
    return ((value) as u8);
}

// source line 433
unsafe extern "C" fn goodix_ts_convert_0x_data(mut buf: *const u8, mut buf_size: i32, mut out_buf: *mut u8, mut out_buf_len: *mut i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut m_size: i32 = (0 as i32);
    let mut temp_index: i32 = (0 as i32);
    let mut high: u8 = 0 as u8;
    let mut low: u8 = 0 as u8;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (buf_size))) { break '__kf_loop_1; }
            if (((((((*(buf).wrapping_offset((i) as isize))) as i32)) == ((120 as i32)))) || ((((((*(buf).wrapping_offset((i) as isize))) as i32)) == ((88 as i32))))) {
                { let __old = m_size; let __nv = (__old).wrapping_add(1); m_size = __nv; __old };
            }
        }
    }
    if ((m_size) <= ((1 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] cfg file ERROR, valid data count:%d\n\0".as_ptr()) as *const u8), ((b"goodix_ts_convert_0x_data\0".as_ptr()) as *const u8), (446 as i32), m_size) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(out_buf_len)) = m_size;
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (buf_size))) { break '__kf_loop_2; }
            if (((((((*(buf).wrapping_offset((i) as isize))) as i32)) != ((120 as i32)))) && ((((((*(buf).wrapping_offset((i) as isize))) as i32)) != ((88 as i32))))) {
                continue '__kf_loop_2;
            }
            if ((temp_index) >= (m_size)) {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] exchange cfg data error, overflow, temp_index:%d,m_size:%d\n\0".as_ptr()) as *const u8), ((b"goodix_ts_convert_0x_data\0".as_ptr()) as *const u8), (457 as i32), temp_index, m_size) };
                return ((22 as i32)).wrapping_neg();
            }
            high = ascii2hex((*(buf).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize)));
            low = ascii2hex((*(buf).wrapping_offset((((i).wrapping_add((2 as i32)))) as isize)));
            if ((((((high) as i32)) == ((255 as i32)))) || (((((low) as i32)) == ((255 as i32))))) {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed convert: 0x%x, 0x%x\n\0".as_ptr()) as *const u8), ((b"goodix_ts_convert_0x_data\0".as_ptr()) as *const u8), (464 as i32), (((*(buf).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as i32), (((*(buf).wrapping_offset((((i).wrapping_add((2 as i32)))) as isize))) as i32)) };
                return ((22 as i32)).wrapping_neg();
            }
            (*(out_buf).wrapping_offset(({ let __old = temp_index; let __nv = (__old).wrapping_add(1); temp_index = __nv; __old }) as isize)) = ((((((((high) as i32)) << (((4 as i32)) as u32))).wrapping_add(((low) as i32)))) as u8);
        }
    }
    return (0 as i32);
}

// source line 473
unsafe extern "C" fn goodix_ts_send_cfg_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut core_data: *mut goodix_ts_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ts_core);
    let mut hw_ops: *mut goodix_ts_hw_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ts_hw_ops);
    let mut config: *mut goodix_ic_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ic_config);
    let mut cfg_img: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        core_data = ((dev_get_drvdata(((dev) as *const device))) as *mut goodix_ts_core);
        hw_ops = (*(core_data)).hw_ops;
        config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ic_config);
        cfg_img = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
        if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((49 as i32))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        (((*(hw_ops)).irq_enable).unwrap_unchecked())(core_data, ((0 as i32)) != 0);
        ret = request_firmware((((&raw mut (cfg_img))) as *mut *const firmware), ((b"goodix_cfg_group.cfg\0".as_ptr()) as *const u8), dev);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] cfg file [%s] not available,errno:%d\n\0".as_ptr()) as *const u8), ((b"goodix_ts_send_cfg_store\0".as_ptr()) as *const u8), (491 as i32), ((b"goodix_cfg_group.cfg\0".as_ptr()) as *mut u8), ret) };
            break '__lbl_exit;
        } else {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] cfg file [%s] is ready\n\0".as_ptr()) as *const u8), ((b"goodix_ts_send_cfg_store\0".as_ptr()) as *const u8), (494 as i32), ((b"goodix_cfg_group.cfg\0".as_ptr()) as *mut u8)) };
        }
        config = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4100u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4100u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut goodix_ic_config);
        if (!(!(config).is_null())) {
            break '__lbl_exit;
        }
        if (goodix_ts_convert_0x_data((*(cfg_img)).data, (((*(cfg_img)).size) as i32), (((&raw mut (*(config)).data)) as *mut u8), (((&raw mut (*(config)).len)) as *mut i32))) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] convert config data FAILED\n\0".as_ptr()) as *const u8), ((b"goodix_ts_send_cfg_store\0".as_ptr()) as *const u8), (502 as i32)) };
            break '__lbl_exit;
        }
        if ((*(hw_ops)).send_config).is_some() {
            ret = (((*(hw_ops)).send_config).unwrap_unchecked())(core_data, (((&raw mut (*(config)).data)) as *mut u8), (*(config)).len);
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] send config failed\n\0".as_ptr()) as *const u8), ((b"goodix_ts_send_cfg_store\0".as_ptr()) as *const u8), (509 as i32)) };
            }
        }
    } // label: exit
    (((*(hw_ops)).irq_enable).unwrap_unchecked())(core_data, ((1 as i32)) != 0);
    kfree(((config) as *const core::ffi::c_void));
    if !(cfg_img).is_null() {
        release_firmware(cfg_img);
    }
    return ((count) as i64);
    0 as i64
}

// source line 527
unsafe extern "C" fn goodix_ts_reg_rw_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut core_data: *mut goodix_ts_core = ((dev_get_drvdata(((dev) as *const device))) as *mut goodix_ts_core);
    let mut hw_ops: *mut goodix_ts_hw_ops = (*(core_data)).hw_ops;
    let mut ret: i32 = 0 as i32;
    if (((!((rw_addr) != 0))) || ((!((rw_len) != 0)))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] address(0x%x) and length(%d) can't be null\n\0".as_ptr()) as *const u8), ((b"goodix_ts_reg_rw_show\0".as_ptr()) as *const u8), (536 as i32), rw_addr, rw_len) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((((rw_flag) as i32)) != ((1 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] invalid rw flag %d, only support [1/2]\n\0".as_ptr()) as *const u8), ((b"goodix_ts_reg_rw_show\0".as_ptr()) as *const u8), (541 as i32), ((rw_flag) as i32)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = (((*(hw_ops)).read).unwrap_unchecked())(core_data, rw_addr, (((&raw mut (show_buf))) as *mut u8), rw_len);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed read addr(%x) length(%d)\n\0".as_ptr()) as *const u8), ((b"goodix_ts_reg_rw_show\0".as_ptr()) as *const u8), (547 as i32), rw_addr, rw_len) };
        return ((snprintf(buf, (4096 as u64), ((b"failed read addr(%x), len(%d)\n\0".as_ptr()) as *const u8), rw_addr, rw_len)) as i64);
    }
    return ((snprintf(buf, (4096 as u64), ((b"0x%x,%d {%*ph}\n\0".as_ptr()) as *const u8), rw_addr, rw_len, rw_len, (((&raw mut (show_buf))) as *mut u8))) as i64);
}

// source line 557
unsafe extern "C" fn goodix_ts_reg_rw_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut core_data: *mut goodix_ts_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ts_core);
    let mut hw_ops: *mut goodix_ts_hw_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ts_hw_ops);
    let mut pos: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut result: i64 = 0 as i64;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_err_out: {
        core_data = ((dev_get_drvdata(((dev) as *const device))) as *mut goodix_ts_core);
        hw_ops = (*(core_data)).hw_ops;
        pos = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        token = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        result = (0 as i64);
        if (((!(!(buf).is_null()))) || ((!((count) != 0)))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] invalid parame\n\0".as_ptr()) as *const u8), ((b"goodix_ts_reg_rw_store\0".as_ptr()) as *const u8), (570 as i32)) };
            break '__lbl_err_out;
        }
        if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((114 as i32))) {
            rw_flag = (((1 as i32)) as u8);
        } else {
            if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((119 as i32))) {
                rw_flag = (((2 as i32)) as u8);
            } else {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] string must start with 'r/w'\n\0".as_ptr()) as *const u8), ((b"goodix_ts_reg_rw_store\0".as_ptr()) as *const u8), (579 as i32)) };
                break '__lbl_err_out;
            }
        }
        pos = ((buf) as *mut u8);
        { let __old = pos; let __nv = __old.wrapping_offset(((2 as i32)) as isize); pos = __nv; __nv };
        token = strsep((((&raw mut (pos))) as *mut *mut u8), ((b":\0".as_ptr()) as *const u8));
        if (!(!(token).is_null())) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] invalid address info\n\0".as_ptr()) as *const u8), ((b"goodix_ts_reg_rw_store\0".as_ptr()) as *const u8), (588 as i32)) };
            break '__lbl_err_out;
        } else {
            if (kstrtol(((token) as *const u8), (((16 as i32)) as u32), (((&raw mut (result))) as *mut i64))) != 0 {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed get addr info\n\0".as_ptr()) as *const u8), ((b"goodix_ts_reg_rw_store\0".as_ptr()) as *const u8), (592 as i32)) };
                break '__lbl_err_out;
            }
            rw_addr = ((result) as u32);
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] rw addr is 0x%x\n\0".as_ptr()) as *const u8), ((b"goodix_ts_reg_rw_store\0".as_ptr()) as *const u8), (596 as i32), rw_addr) };
        }
        token = strsep((((&raw mut (pos))) as *mut *mut u8), ((b":\0".as_ptr()) as *const u8));
        if (!(!(token).is_null())) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] invalid length info\n\0".as_ptr()) as *const u8), ((b"goodix_ts_reg_rw_store\0".as_ptr()) as *const u8), (602 as i32)) };
            break '__lbl_err_out;
        } else {
            if (kstrtol(((token) as *const u8), (0 as u32), (((&raw mut (result))) as *mut i64))) != 0 {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed get length info\n\0".as_ptr()) as *const u8), ((b"goodix_ts_reg_rw_store\0".as_ptr()) as *const u8), (606 as i32)) };
                break '__lbl_err_out;
            }
            rw_len = ((result) as u32);
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] rw length info is %d\n\0".as_ptr()) as *const u8), ((b"goodix_ts_reg_rw_store\0".as_ptr()) as *const u8), (610 as i32), rw_len) };
            if ((((rw_len) as u64)) > ((32u64))) {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] data len > %lu\n\0".as_ptr()) as *const u8), ((b"goodix_ts_reg_rw_store\0".as_ptr()) as *const u8), (612 as i32), (32u64)) };
                break '__lbl_err_out;
            }
        }
        if ((((rw_flag) as i32)) == ((1 as i32))) {
            return ((count) as i64);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (rw_len))) { break '__kf_loop_1; }
                token = strsep((((&raw mut (pos))) as *mut *mut u8), ((b":\0".as_ptr()) as *const u8));
                if (!(!(token).is_null())) {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] invalid data info\n\0".as_ptr()) as *const u8), ((b"goodix_ts_reg_rw_store\0".as_ptr()) as *const u8), (623 as i32)) };
                    break '__lbl_err_out;
                } else {
                    if (kstrtol(((token) as *const u8), (((16 as i32)) as u32), (((&raw mut (result))) as *mut i64))) != 0 {
                        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed get data[%d] info\n\0".as_ptr()) as *const u8), ((b"goodix_ts_reg_rw_store\0".as_ptr()) as *const u8), (627 as i32), i) };
                        break '__lbl_err_out;
                    }
                    (*((((&raw mut (store_buf))) as *mut u8)).wrapping_offset((i) as isize)) = ((result) as u8);
                    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] get data[%d]=0x%x\n\0".as_ptr()) as *const u8), ((b"goodix_ts_reg_rw_store\0".as_ptr()) as *const u8), (631 as i32), i, (((*((((&raw mut (store_buf))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) };
                }
            }
        }
        ret = (((*(hw_ops)).write).unwrap_unchecked())(core_data, rw_addr, (((&raw mut (store_buf))) as *mut u8), rw_len);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed write addr(%x) data %*ph\n\0".as_ptr()) as *const u8), ((b"goodix_ts_reg_rw_store\0".as_ptr()) as *const u8), (637 as i32), rw_addr, rw_len, (((&raw mut (store_buf))) as *mut u8)) };
            break '__lbl_err_out;
        }
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] %s write to addr (%x) with data %*ph\n\0".as_ptr()) as *const u8), ((b"goodix_ts_reg_rw_store\0".as_ptr()) as *const u8), (642 as i32), ((b"success\0".as_ptr()) as *mut u8), rw_addr, rw_len, (((&raw mut (store_buf))) as *mut u8)) };
        return ((count) as i64);
    } // label: err_out
    snprintf((((&raw mut (show_buf))) as *mut u8), (4096 as u64), ((b"%s\n\0".as_ptr()) as *const u8), ((b"invalid params, format{r/w:4100:length:[41:21:31]}\0".as_ptr()) as *mut u8));
    return ((((22 as i32)).wrapping_neg()) as i64);
    0 as i64
}

// source line 653
unsafe extern "C" fn goodix_ts_irq_info_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut core_data: *mut goodix_ts_core = ((dev_get_drvdata(((dev) as *const device))) as *mut goodix_ts_core);
    let mut desc: *mut irq_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut irq_desc);
    let mut offset: u64 = (0 as u64);
    let mut r: i32 = snprintf(((((buf).wrapping_offset((offset) as isize))) as *mut u8), (4096 as u64), ((b"irq:%u\n\0".as_ptr()) as *const u8), (*(core_data)).irq);
    if ((r) < ((0 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    { let __old = offset; let __nv = __old.wrapping_add(((r) as u64)); offset = __nv; __nv };
    r = snprintf(((((buf).wrapping_offset((offset) as isize))) as *mut u8), (((4096 as u64)).wrapping_sub(offset)), ((b"state:%s\n\0".as_ptr()) as *const u8), (if (atomic_read((((((&raw mut (*(core_data)).irq_enabled)) as *mut atomic_t)) as *const atomic_t))) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
    if ((r) < ((0 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    desc = irq_to_desc((((*(core_data)).irq) as u32));
    { let __old = offset; let __nv = __old.wrapping_add(((r) as u64)); offset = __nv; __nv };
    r = snprintf(((((buf).wrapping_offset((offset) as isize))) as *mut u8), (((4096 as u64)).wrapping_sub(offset)), ((b"disable-depth:%d\n\0".as_ptr()) as *const u8), (*(desc)).depth);
    if ((r) < ((0 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    { let __old = offset; let __nv = __old.wrapping_add(((r) as u64)); offset = __nv; __nv };
    r = snprintf(((((buf).wrapping_offset((offset) as isize))) as *mut u8), (((4096 as u64)).wrapping_sub(offset)), ((b"trigger-count:%zu\n\0".as_ptr()) as *const u8), (*(core_data)).irq_trig_cnt);
    if ((r) < ((0 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    { let __old = offset; let __nv = __old.wrapping_add(((r) as u64)); offset = __nv; __nv };
    r = snprintf(((((buf).wrapping_offset((offset) as isize))) as *mut u8), (((4096 as u64)).wrapping_sub(offset)), ((b"echo 0/1 > irq_info to disable/enable irq\n\0".as_ptr()) as *const u8));
    if ((r) < ((0 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    { let __old = offset; let __nv = __old.wrapping_add(((r) as u64)); offset = __nv; __nv };
    return ((offset) as i64);
}

// source line 695
unsafe extern "C" fn goodix_ts_irq_info_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut core_data: *mut goodix_ts_core = ((dev_get_drvdata(((dev) as *const device))) as *mut goodix_ts_core);
    let mut hw_ops: *mut goodix_ts_hw_ops = (*(core_data)).hw_ops;
    if (((!(!(buf).is_null()))) || (((count) <= ((0 as u64))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((48 as i32))) {
        (((*(hw_ops)).irq_enable).unwrap_unchecked())(core_data, ((1 as i32)) != 0);
    } else {
        (((*(hw_ops)).irq_enable).unwrap_unchecked())(core_data, ((0 as i32)) != 0);
    }
    return ((count) as i64);
}

// source line 713
unsafe extern "C" fn goodix_ts_esd_info_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut core_data: *mut goodix_ts_core = ((dev_get_drvdata(((dev) as *const device))) as *mut goodix_ts_core);
    let mut ts_esd: *mut goodix_ts_esd = (((&raw mut (*(core_data)).ts_esd)) as *mut goodix_ts_esd);
    let mut r: i32 = (0 as i32);
    r = snprintf(buf, (4096 as u64), ((b"state:%s\n\0".as_ptr()) as *const u8), (if (atomic_read((((((&raw mut (*(ts_esd)).esd_on)) as *mut atomic_t)) as *const atomic_t))) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
    return ((r) as i64);
}

// source line 728
unsafe extern "C" fn goodix_ts_esd_info_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut core_data: *mut goodix_ts_core = ((dev_get_drvdata(((dev) as *const device))) as *mut goodix_ts_core);
    if (((!(!(buf).is_null()))) || (((count) <= ((0 as u64))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((48 as i32))) {
        if (!((*(core_data)).esd_initialized)) {
            goodix_ts_esd_init(core_data);
        }
        goodix_ts_blocking_notify((((6 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } else {
        if (*(core_data)).esd_initialized {
            goodix_ts_blocking_notify((((5 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    return ((count) as i64);
}

// source line 749
unsafe extern "C" fn goodix_ts_debug_log_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut r: i32 = (0 as i32);
    r = snprintf(buf, (4096 as u64), ((b"state:%s\n\0".as_ptr()) as *const u8), (if (((debug_log_flag) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
    return ((r) as i64);
}

// source line 762
unsafe extern "C" fn goodix_ts_debug_log_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    if (((!(!(buf).is_null()))) || (((count) <= ((0 as u64))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((48 as i32))) {
        debug_log_flag = ((1 as i32)) != 0;
    } else {
        debug_log_flag = ((0 as i32)) != 0;
    }
    return ((count) as i64);
}

// source line 812
unsafe extern "C" fn goodix_ts_sysfs_init(mut core_data: *mut goodix_ts_core) -> i32 {
    let mut ret: i32 = sysfs_create_group((((&raw mut ((*((*(core_data)).pdev)).dev).kobj)) as *mut kobject), (((&raw const (sysfs_group))) as *const attribute_group));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed create core sysfs group\n\0".as_ptr()) as *const u8), ((b"goodix_ts_sysfs_init\0".as_ptr()) as *const u8), (818 as i32)) };
        return ret;
    }
    return ret;
}

// source line 825
unsafe extern "C" fn goodix_ts_sysfs_exit(mut core_data: *mut goodix_ts_core) {
    sysfs_remove_group((((&raw mut ((*((*(core_data)).pdev)).dev).kobj)) as *mut kobject), (((&raw const (sysfs_group))) as *const attribute_group));
}

// source line 831
unsafe extern "C" fn rawdata_proc_show(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    let mut info: *mut ts_rawdata_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ts_rawdata_info);
    let mut cd: *mut goodix_ts_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ts_core);
    let mut tx: i32 = 0 as i32;
    let mut rx: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        cd = (((*(m)).private) as *mut goodix_ts_core);
        if (((((!(!(m).is_null()))) || ((!(!(v).is_null()))))) || ((!(!(cd).is_null())))) {
            return ((5 as i32)).wrapping_neg();
        }
        info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((14104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((14104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ts_rawdata_info);
        if (!(!(info).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        ret = (((*((*(cd)).hw_ops)).get_capacitance_data).unwrap_unchecked())(cd, info);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed to get_capacitance_data, exit!\n\0".as_ptr()) as *const u8), ((b"rawdata_proc_show\0".as_ptr()) as *const u8), (850 as i32)) };
            break '__lbl_exit;
        }
        rx = (((*((((&raw mut (*(info)).buff)) as *mut i16)).wrapping_offset(((0 as i32)) as isize))) as i32);
        tx = (((*((((&raw mut (*(info)).buff)) as *mut i16)).wrapping_offset(((1 as i32)) as isize))) as i32);
        seq_printf(m, ((b"TX:%d  RX:%d\n\0".as_ptr()) as *const u8), tx, rx);
        seq_puts(m, ((b"mutual_rawdata:\n\0".as_ptr()) as *const u8));
        index = (2 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((tx).wrapping_mul(rx))))) { break '__kf_loop_1; }
                seq_printf(m, ((b"%5d,\0".as_ptr()) as *const u8), (((*((((&raw mut (*(info)).buff)) as *mut i16)).wrapping_offset((((index).wrapping_add(i))) as isize))) as i32));
                if (({ let __a: i32 = ((i).wrapping_add((1 as i32))); let __b: i32 = tx; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as i32))) {
                    seq_puts(m, ((b"\n\0".as_ptr()) as *const u8));
                }
            }
        }
        seq_puts(m, ((b"mutual_diffdata:\n\0".as_ptr()) as *const u8));
        { let __old = index; let __nv = __old.wrapping_add(((tx).wrapping_mul(rx))); index = __nv; __nv };
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((tx).wrapping_mul(rx))))) { break '__kf_loop_2; }
                seq_printf(m, ((b"%3d,\0".as_ptr()) as *const u8), (((*((((&raw mut (*(info)).buff)) as *mut i16)).wrapping_offset((((index).wrapping_add(i))) as isize))) as i32));
                if (({ let __a: i32 = ((i).wrapping_add((1 as i32))); let __b: i32 = tx; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as i32))) {
                    seq_puts(m, ((b"\n\0".as_ptr()) as *const u8));
                }
            }
        }
    } // label: exit
    kfree(((info) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 877
unsafe extern "C" fn rawdata_proc_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open_size(file, Some(rawdata_proc_show), pde_data(((inode) as *const inode)), (40960 as u64));
}

// source line 904
unsafe extern "C" fn goodix_ts_procfs_init(mut core_data: *mut goodix_ts_core) {
    let mut proc_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    if (!(!(proc_mkdir(((b"goodix_ts\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))).is_null())) {
        return;
    }
    proc_entry = proc_create_data(((b"goodix_ts/tp_capacitance_data\0".as_ptr()) as *const u8), (((436 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (rawdata_proc_fops))) as *const proc_ops), ((core_data) as *mut core::ffi::c_void));
    if (!(!(proc_entry).is_null())) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed to create proc entry\n\0".as_ptr()) as *const u8), ((b"goodix_ts_procfs_init\0".as_ptr()) as *const u8), (913 as i32)) };
    }
}

// source line 916
unsafe extern "C" fn goodix_ts_procfs_exit(mut core_data: *mut goodix_ts_core) {
    remove_proc_entry(((b"goodix_ts/tp_capacitance_data\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
    remove_proc_entry(((b"goodix_ts\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
}

// source line 929
unsafe extern "C" fn goodix_ts_register_notifier(mut nb: *mut notifier_block) -> i32 {
    return blocking_notifier_chain_register((((&raw mut (ts_notifier_list))) as *mut blocking_notifier_head), nb);
}

// source line 939
unsafe extern "C" fn goodix_ts_unregister_notifier(mut nb: *mut notifier_block) -> i32 {
    return blocking_notifier_chain_unregister((((&raw mut (ts_notifier_list))) as *mut blocking_notifier_head), nb);
}

// source line 948
#[unsafe(no_mangle)]
pub unsafe extern "C" fn goodix_ts_blocking_notify(mut evt: u32, mut v: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = blocking_notifier_call_chain((((&raw mut (ts_notifier_list))) as *mut blocking_notifier_head), ((evt) as u64), v);
    return ret;
}

// source line 964
unsafe extern "C" fn goodix_parse_dt_resolution(mut node: *mut device_node, mut board_data: *mut goodix_ts_board_data) -> i32 {
    let mut ret: i32 = of_property_read_u32(((node) as *const device_node), ((b"goodix,panel-max-x\0".as_ptr()) as *const u8), (((&raw mut (*(board_data)).panel_max_x)) as *mut u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed get panel-max-x\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt_resolution\0".as_ptr()) as *const u8), (972 as i32)) };
        return ret;
    }
    ret = of_property_read_u32(((node) as *const device_node), ((b"goodix,panel-max-y\0".as_ptr()) as *const u8), (((&raw mut (*(board_data)).panel_max_y)) as *mut u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed get panel-max-y\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt_resolution\0".as_ptr()) as *const u8), (979 as i32)) };
        return ret;
    }
    (*(board_data)).invert_xy = of_property_read_bool(((node) as *const device_node), ((b"invert_xy\0".as_ptr()) as *const u8));
    if (*(board_data)).invert_xy {
        {
            let mut __tmp: u32 = (*(board_data)).panel_max_x;
            (*(board_data)).panel_max_x = (*(board_data)).panel_max_y;
            (*(board_data)).panel_max_y = __tmp;
        }
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Panel max x and max y inverted\n\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt_resolution\0".as_ptr()) as *const u8), (987 as i32)) };
    }
    ret = of_property_read_u32(((node) as *const device_node), ((b"goodix,panel-max-w\0".as_ptr()) as *const u8), (((&raw mut (*(board_data)).panel_max_w)) as *mut u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed get panel-max-w\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt_resolution\0".as_ptr()) as *const u8), (993 as i32)) };
        return ret;
    }
    ret = of_property_read_u32(((node) as *const device_node), ((b"goodix,panel-max-p\0".as_ptr()) as *const u8), (((&raw mut (*(board_data)).panel_max_p)) as *mut u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed get panel-max-p, use default\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt_resolution\0".as_ptr()) as *const u8), (1000 as i32)) };
        (*(board_data)).panel_max_p = (((4096 as i32)) as u32);
    }
    return (0 as i32);
}

// source line 1013
unsafe extern "C" fn goodix_parse_dt(mut node: *mut device_node, mut board_data: *mut goodix_ts_board_data) -> i32 {
    let mut name_tmp: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut r: i32 = 0 as i32;
    if (!(!(board_data).is_null())) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] invalid board data\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt\0".as_ptr()) as *const u8), (1020 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    r = of_get_named_gpio(((node) as *const device_node), ((b"goodix,avdd-gpio\0".as_ptr()) as *const u8), (0 as i32));
    if ((r) < ((0 as i32))) {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] can't find avdd-gpio, use other power supply\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt\0".as_ptr()) as *const u8), (1026 as i32)) };
        (*(board_data)).avdd_gpio = (0 as i32);
    } else {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] get avdd-gpio[%d] from dt\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt\0".as_ptr()) as *const u8), (1029 as i32), r) };
        (*(board_data)).avdd_gpio = r;
    }
    r = of_get_named_gpio(((node) as *const device_node), ((b"goodix,iovdd-gpio\0".as_ptr()) as *const u8), (0 as i32));
    if ((r) < ((0 as i32))) {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] can't find iovdd-gpio, use other power supply\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt\0".as_ptr()) as *const u8), (1035 as i32)) };
        (*(board_data)).iovdd_gpio = (0 as i32);
    } else {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] get iovdd-gpio[%d] from dt\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt\0".as_ptr()) as *const u8), (1038 as i32), r) };
        (*(board_data)).iovdd_gpio = r;
    }
    r = of_get_named_gpio(((node) as *const device_node), ((b"goodix,reset-gpio\0".as_ptr()) as *const u8), (0 as i32));
    if ((r) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] invalid reset-gpio in dt: %d\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt\0".as_ptr()) as *const u8), (1045 as i32), r) };
        return ((22 as i32)).wrapping_neg();
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] get reset-gpio[%d] from dt\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt\0".as_ptr()) as *const u8), (1048 as i32), r) };
    (*(board_data)).reset_gpio = r;
    r = of_get_named_gpio(((node) as *const device_node), ((b"goodix,irq-gpio\0".as_ptr()) as *const u8), (0 as i32));
    if ((r) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] invalid irq-gpio in dt: %d\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt\0".as_ptr()) as *const u8), (1053 as i32), r) };
        return ((22 as i32)).wrapping_neg();
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] get irq-gpio[%d] from dt\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt\0".as_ptr()) as *const u8), (1056 as i32), r) };
    (*(board_data)).irq_gpio = r;
    r = of_property_read_u32(((node) as *const device_node), ((b"goodix,irq-flags\0".as_ptr()) as *const u8), (((&raw mut (*(board_data)).irq_flags)) as *mut u32));
    if (r) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] invalid irq-flags\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt\0".as_ptr()) as *const u8), (1062 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (*(board_data)).avdd_name)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    r = of_property_read_string(((node) as *const device_node), ((b"goodix,avdd-name\0".as_ptr()) as *const u8), (((&raw mut (name_tmp))) as *mut *const u8));
    if (!((r) != 0)) {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] avdd name from dt: %s\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt\0".as_ptr()) as *const u8), (1070 as i32), name_tmp) };
        if ((strlen(name_tmp)) < ((32u64))) {
            sized_strscpy((((&raw mut (*(board_data)).avdd_name)) as *mut u8), name_tmp, (32 as u64));
        } else {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] invalied avdd name length: %ld > %ld\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt\0".as_ptr()) as *const u8), (1077 as i32), strlen(name_tmp), (32u64)) };
        }
    }
    memset((((((&raw mut (*(board_data)).iovdd_name)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    r = of_property_read_string(((node) as *const device_node), ((b"goodix,iovdd-name\0".as_ptr()) as *const u8), (((&raw mut (name_tmp))) as *mut *const u8));
    if (!((r) != 0)) {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] iovdd name from dt: %s\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt\0".as_ptr()) as *const u8), (1083 as i32), name_tmp) };
        if ((strlen(name_tmp)) < ((32u64))) {
            sized_strscpy((((&raw mut (*(board_data)).iovdd_name)) as *mut u8), name_tmp, (32 as u64));
        } else {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] invalied iovdd name length: %ld > %ld\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt\0".as_ptr()) as *const u8), (1090 as i32), strlen(name_tmp), (32u64)) };
        }
    }
    r = of_property_read_string(((node) as *const device_node), ((b"goodix,firmware-name\0".as_ptr()) as *const u8), (((&raw mut (name_tmp))) as *mut *const u8));
    if (!((r) != 0)) {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] firmware name from dt: %s\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt\0".as_ptr()) as *const u8), (1096 as i32), name_tmp) };
        sized_strscpy((((&raw mut (*(board_data)).fw_name)) as *mut u8), name_tmp, (32 as u64));
    } else {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] can't find firmware name, use default: %s\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt\0".as_ptr()) as *const u8), (1101 as i32), ((b"goodix_firmware.bin\0".as_ptr()) as *mut u8)) };
        sized_strscpy((((&raw mut (*(board_data)).fw_name)) as *mut u8), ((b"goodix_firmware.bin\0".as_ptr()) as *const u8), (32 as u64));
    }
    r = of_property_read_string(((node) as *const device_node), ((b"goodix,config-name\0".as_ptr()) as *const u8), (((&raw mut (name_tmp))) as *mut *const u8));
    if (!((r) != 0)) {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] config name from dt: %s\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt\0".as_ptr()) as *const u8), (1110 as i32), name_tmp) };
        sized_strscpy((((&raw mut (*(board_data)).cfg_bin_name)) as *mut u8), name_tmp, (32 as u64));
    } else {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] can't find config name, use default: %s\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt\0".as_ptr()) as *const u8), (1115 as i32), ((b"goodix_cfg_group.bin\0".as_ptr()) as *mut u8)) };
        sized_strscpy((((&raw mut (*(board_data)).cfg_bin_name)) as *mut u8), ((b"goodix_cfg_group.bin\0".as_ptr()) as *const u8), (32 as u64));
    }
    r = goodix_parse_dt_resolution(node, board_data);
    if (r) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to parse resolutions:%d\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt\0".as_ptr()) as *const u8), (1124 as i32), r) };
        return r;
    }
    (*(board_data)).pen_enable = of_property_read_bool(((node) as *const device_node), ((b"goodix,pen-enable\0".as_ptr()) as *const u8));
    if (*(board_data)).pen_enable {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] goodix pen enabled\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt\0".as_ptr()) as *const u8), (1133 as i32)) };
    }
    {
        if debug_log_flag {
            { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] [DT]x:%d, y:%d, w:%d, p:%d\n\0".as_ptr()) as *const u8), ((b"goodix_parse_dt\0".as_ptr()) as *const u8), (1137 as i32), (*(board_data)).panel_max_x, (*(board_data)).panel_max_y, (*(board_data)).panel_max_w, (*(board_data)).panel_max_p) };
        }
    }
    return (0 as i32);
}

// source line 1142
unsafe extern "C" fn goodix_ts_report_pen(mut dev: *mut input_dev, mut pen_data: *mut goodix_pen_data) {
    let mut i: i32 = 0 as i32;
    mutex_lock((((&raw mut (*(dev)).mutex)) as *mut mutex));
    if ((((*(pen_data)).coords).status) == ((2 as i32))) {
        input_report_key(dev, (((330 as i32)) as u32), (1 as i32));
        input_report_key(dev, ((((*(pen_data)).coords).tool_type) as u32), (1 as i32));
        input_report_abs(dev, (0 as u32), ((((*(pen_data)).coords).x) as i32));
        input_report_abs(dev, (((1 as i32)) as u32), ((((*(pen_data)).coords).y) as i32));
        input_report_abs(dev, (((24 as i32)) as u32), ((((*(pen_data)).coords).p) as i32));
        input_report_abs(dev, (((26 as i32)) as u32), ((((*(pen_data)).coords).tilt_x) as i32));
        input_report_abs(dev, (((27 as i32)) as u32), ((((*(pen_data)).coords).tilt_y) as i32));
        {
            if debug_log_flag {
                { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] pen_data:x %d, y %d, p %d, tilt_x %d tilt_y %d key[%d %d]\n\0".as_ptr()) as *const u8), ((b"goodix_ts_report_pen\0".as_ptr()) as *const u8), (1162 as i32), ((*(pen_data)).coords).x, ((*(pen_data)).coords).y, ((*(pen_data)).coords).p, ((((*(pen_data)).coords).tilt_x) as i32), ((((*(pen_data)).coords).tilt_y) as i32), (if ((((*((((&raw mut (*(pen_data)).keys)) as *mut goodix_ts_key)).wrapping_offset(((0 as i32)) as isize))).status) == ((2 as i32))) { (1 as i32) } else { (0 as i32) }), (if ((((*((((&raw mut (*(pen_data)).keys)) as *mut goodix_ts_key)).wrapping_offset(((1 as i32)) as isize))).status) == ((2 as i32))) { (1 as i32) } else { (0 as i32) })) };
            }
        }
    } else {
        input_report_key(dev, (((330 as i32)) as u32), (0 as i32));
        input_report_key(dev, ((((*(pen_data)).coords).tool_type) as u32), (0 as i32));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(pen_data)).keys)) as *mut goodix_ts_key)).wrapping_offset((i) as isize))).status) == ((2 as i32))) {
                input_report_key(dev, ((((*((((&raw mut (*(pen_data)).keys)) as *mut goodix_ts_key)).wrapping_offset((i) as isize))).code) as u32), (1 as i32));
            } else {
                input_report_key(dev, ((((*((((&raw mut (*(pen_data)).keys)) as *mut goodix_ts_key)).wrapping_offset((i) as isize))).code) as u32), (0 as i32));
            }
        }
    }
    input_sync(dev);
    mutex_unlock((((&raw mut (*(dev)).mutex)) as *mut mutex));
}

// source line 1179
unsafe extern "C" fn goodix_ts_report_finger(mut dev: *mut input_dev, mut touch_data: *mut goodix_touch_data, mut invert_xy: bool) {
    let mut touch_num: u32 = (((*(touch_data)).touch_num) as u32);
    let mut i: i32 = 0 as i32;
    mutex_lock((((&raw mut (*(dev)).mutex)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((10 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(touch_data)).coords)) as *mut goodix_ts_coords)).wrapping_offset((i) as isize))).status) == ((2 as i32))) {
                {
                    if debug_log_flag {
                        { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] report: id[%d], x %d, y %d, w %d\n\0".as_ptr()) as *const u8), ((b"goodix_ts_report_finger\0".as_ptr()) as *const u8), (1193 as i32), i, ((*((((&raw mut (*(touch_data)).coords)) as *mut goodix_ts_coords)).wrapping_offset((i) as isize))).x, ((*((((&raw mut (*(touch_data)).coords)) as *mut goodix_ts_coords)).wrapping_offset((i) as isize))).y, ((*((((&raw mut (*(touch_data)).coords)) as *mut goodix_ts_coords)).wrapping_offset((i) as isize))).w) };
                    }
                }
                if invert_xy {
                    let mut __tmp: u32 = ((*((((&raw mut (*(touch_data)).coords)) as *mut goodix_ts_coords)).wrapping_offset((i) as isize))).x;
                    ((*((((&raw mut (*(touch_data)).coords)) as *mut goodix_ts_coords)).wrapping_offset((i) as isize))).x = ((*((((&raw mut (*(touch_data)).coords)) as *mut goodix_ts_coords)).wrapping_offset((i) as isize))).y;
                    ((*((((&raw mut (*(touch_data)).coords)) as *mut goodix_ts_coords)).wrapping_offset((i) as isize))).y = __tmp;
                }
                input_mt_slot(dev, i);
                input_mt_report_slot_state(dev, (0 as u32), ((1 as i32)) != 0);
                input_report_abs(dev, (((53 as i32)) as u32), ((((*((((&raw mut (*(touch_data)).coords)) as *mut goodix_ts_coords)).wrapping_offset((i) as isize))).x) as i32));
                input_report_abs(dev, (((54 as i32)) as u32), ((((*((((&raw mut (*(touch_data)).coords)) as *mut goodix_ts_coords)).wrapping_offset((i) as isize))).y) as i32));
                input_report_abs(dev, (((48 as i32)) as u32), ((((*((((&raw mut (*(touch_data)).coords)) as *mut goodix_ts_coords)).wrapping_offset((i) as isize))).w) as i32));
            } else {
                input_mt_slot(dev, i);
                input_mt_report_slot_state(dev, (0 as u32), ((0 as i32)) != 0);
            }
        }
    }
    input_report_key(dev, (((330 as i32)) as u32), (if ((touch_num) > ((0 as u32))) { (1 as i32) } else { (0 as i32) }));
    input_sync(dev);
    mutex_unlock((((&raw mut (*(dev)).mutex)) as *mut mutex));
}

// source line 1219
unsafe extern "C" fn goodix_ts_request_handle(mut cd: *mut goodix_ts_core, mut ts_event: *mut goodix_ts_event) -> i32 {
    let mut hw_ops: *mut goodix_ts_hw_ops = (*(cd)).hw_ops;
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    if (((((*(ts_event)).request_code) as i32)) == ((1 as i32))) {
        ret = goodix_send_ic_config(cd, (1 as i32));
    } else {
        if (((((*(ts_event)).request_code) as i32)) == ((3 as i32))) {
            ret = (((*(hw_ops)).reset).unwrap_unchecked())(cd, (100 as i32));
        } else {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] can not handle request type 0x%x\n\0".as_ptr()) as *const u8), ((b"goodix_ts_request_handle\0".as_ptr()) as *const u8), (1231 as i32), (((*(ts_event)).request_code) as i32)) };
        }
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed handle request 0x%x\n\0".as_ptr()) as *const u8), ((b"goodix_ts_request_handle\0".as_ptr()) as *const u8), (1234 as i32), (((*(ts_event)).request_code) as i32)) };
    } else {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] success handle ic request 0x%x\n\0".as_ptr()) as *const u8), ((b"goodix_ts_request_handle\0".as_ptr()) as *const u8), (1237 as i32), (((*(ts_event)).request_code) as i32)) };
    }
    return ret;
}

// source line 1249
unsafe extern "C" fn goodix_ts_threadirq_func(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut core_data: *mut goodix_ts_core = ((data) as *mut goodix_ts_core);
    let mut hw_ops: *mut goodix_ts_hw_ops = (*(core_data)).hw_ops;
    let mut ext_module: *mut goodix_ext_module = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ext_module);
    let mut next: *mut goodix_ext_module = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ext_module);
    let mut ts_event: *mut goodix_ts_event = (((&raw mut (*(core_data)).ts_event)) as *mut goodix_ts_event);
    let mut ts_esd: *mut goodix_ts_esd = (((&raw mut (*(core_data)).ts_esd)) as *mut goodix_ts_esd);
    let mut ret: i32 = 0 as i32;
    (*(ts_esd)).irq_status = ((1 as i32)) != 0;
    { let __lp = ((&raw mut (*(core_data)).irq_trig_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    mutex_lock((((&raw mut (goodix_modules).mutex)) as *mut mutex));
    {
        { { let __v: *mut goodix_ext_module = { {
}
((((((((*((((&raw mut (goodix_modules).head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) }; ext_module = __v; __v }; { let __v: *mut goodix_ext_module = { {
}
(((((((((*(ext_module)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut goodix_ext_module = next; ext_module = __v; __v }; { let __v: *mut goodix_ext_module = { {
}
(((((((((*(next)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(ext_module)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (goodix_modules).head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((*((*(ext_module)).funcs)).irq_event).is_some())) {
                continue '__kf_loop_1;
            }
            ret = (((*((*(ext_module)).funcs)).irq_event).unwrap_unchecked())(core_data, ext_module);
            if ((ret) == ((1 as i32))) {
                mutex_unlock((((&raw mut (goodix_modules).mutex)) as *mut mutex));
                return (((1 as i32)) as u32);
            }
        }
    }
    mutex_unlock((((&raw mut (goodix_modules).mutex)) as *mut mutex));
    ret = (((*(hw_ops)).event_handler).unwrap_unchecked())(core_data, ts_event);
    if core::hint::likely((!((ret) != 0))) {
        if (((*(ts_event)).event_type) == ((((1 as i32)) as u32))) {
            goodix_ts_report_finger((*(core_data)).input_dev, (((&raw mut (*(ts_event)).touch_data)) as *mut goodix_touch_data), ((*(core_data)).board_data).invert_xy);
        }
        if (((((((*(core_data)).board_data).pen_enable) as i32)) != 0) && ((((*(ts_event)).event_type) == ((((2 as i32)) as u32))))) {
            goodix_ts_report_pen((*(core_data)).pen_dev, (((&raw mut (*(ts_event)).pen_data)) as *mut goodix_pen_data));
        }
        if (((*(ts_event)).event_type) == ((((4 as i32)) as u32))) {
            goodix_ts_request_handle(core_data, ts_event);
        }
    }
    return (((1 as i32)) as u32);
}

// source line 1300
unsafe extern "C" fn goodix_ts_irq_setup(mut core_data: *mut goodix_ts_core) -> i32 {
    let mut ts_bdata: *const goodix_ts_board_data = ((board_data(core_data)) as *const goodix_ts_board_data);
    let mut ret: i32 = 0 as i32;
    (*(core_data)).irq = gpio_to_irq((((*(ts_bdata)).irq_gpio) as u32));
    if (((*(core_data)).irq) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed get irq num %d\n\0".as_ptr()) as *const u8), ((b"goodix_ts_irq_setup\0".as_ptr()) as *const u8), (1308 as i32), (*(core_data)).irq) };
        return ((22 as i32)).wrapping_neg();
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] IRQ:%u,flags:%d\n\0".as_ptr()) as *const u8), ((b"goodix_ts_irq_setup\0".as_ptr()) as *const u8), (1312 as i32), (*(core_data)).irq, (((*(ts_bdata)).irq_flags) as i32)) };
    ret = devm_request_threaded_irq((((&raw mut (*((*(core_data)).pdev)).dev)) as *mut device), (((*(core_data)).irq) as u32), (Option::<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>::None), Some(goodix_irq_handler), (((((*(ts_bdata)).irq_flags) | ((((8192 as i32)) as u32)))) as u64), ((b"goodix_ts\0".as_ptr()) as *const u8), ((core_data) as *mut core::ffi::c_void));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to requeset threaded irq:%d\n\0".as_ptr()) as *const u8), ((b"goodix_ts_irq_setup\0".as_ptr()) as *const u8), (1320 as i32), ret) };
    } else {
        atomic_set((((&raw mut (*(core_data)).irq_enabled)) as *mut atomic_t), (1 as i32));
    }
    return ret;
}

// source line 1332
unsafe extern "C" fn goodix_ts_power_init(mut core_data: *mut goodix_ts_core) -> i32 {
    let mut ts_bdata: *mut goodix_ts_board_data = board_data(core_data);
    let mut dev: *mut device = (*((*(core_data)).bus)).dev;
    let mut ret: i32 = (0 as i32);
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Power init\n\0".as_ptr()) as *const u8), ((b"goodix_ts_power_init\0".as_ptr()) as *const u8), (1338 as i32)) };
    if (strlen((((((&raw mut (*(ts_bdata)).avdd_name)) as *mut u8)) as *const u8))) != 0 {
        (*(core_data)).avdd = devm_regulator_get(dev, (((((&raw mut (*(ts_bdata)).avdd_name)) as *mut u8)) as *const u8));
        if IS_ERR_OR_NULL((((*(core_data)).avdd) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err((((*(core_data)).avdd) as *const core::ffi::c_void))) as i32);
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to get regulator avdd:%d\n\0".as_ptr()) as *const u8), ((b"goodix_ts_power_init\0".as_ptr()) as *const u8), (1343 as i32), ret) };
            (*(core_data)).avdd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
            return ret;
        }
    } else {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Avdd name is NULL\n\0".as_ptr()) as *const u8), ((b"goodix_ts_power_init\0".as_ptr()) as *const u8), (1348 as i32)) };
    }
    if (strlen((((((&raw mut (*(ts_bdata)).iovdd_name)) as *mut u8)) as *const u8))) != 0 {
        (*(core_data)).iovdd = devm_regulator_get(dev, (((((&raw mut (*(ts_bdata)).iovdd_name)) as *mut u8)) as *const u8));
        if IS_ERR_OR_NULL((((*(core_data)).iovdd) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err((((*(core_data)).iovdd) as *const core::ffi::c_void))) as i32);
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to get regulator iovdd:%d\n\0".as_ptr()) as *const u8), ((b"goodix_ts_power_init\0".as_ptr()) as *const u8), (1355 as i32), ret) };
            (*(core_data)).iovdd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
        }
    } else {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] iovdd name is NULL\n\0".as_ptr()) as *const u8), ((b"goodix_ts_power_init\0".as_ptr()) as *const u8), (1359 as i32)) };
    }
    return ret;
}

// source line 1369
unsafe extern "C" fn goodix_ts_power_on(mut cd: *mut goodix_ts_core) -> i32 {
    let mut ret: i32 = (0 as i32);
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Device power on\n\0".as_ptr()) as *const u8), ((b"goodix_ts_power_on\0".as_ptr()) as *const u8), (1373 as i32)) };
    if ((*(cd)).power_on) != 0 {
        return (0 as i32);
    }
    ret = (((*((*(cd)).hw_ops)).power_on).unwrap_unchecked())(cd, ((1 as i32)) != 0);
    if (!((ret) != 0)) {
        (*(cd)).power_on = (1 as i32);
    } else {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed power on, %d\n\0".as_ptr()) as *const u8), ((b"goodix_ts_power_on\0".as_ptr()) as *const u8), (1381 as i32), ret) };
    }
    return ret;
}

// source line 1390
unsafe extern "C" fn goodix_ts_power_off(mut cd: *mut goodix_ts_core) -> i32 {
    let mut ret: i32 = 0 as i32;
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Device power off\n\0".as_ptr()) as *const u8), ((b"goodix_ts_power_off\0".as_ptr()) as *const u8), (1394 as i32)) };
    if (!(((*(cd)).power_on) != 0)) {
        return (0 as i32);
    }
    ret = (((*((*(cd)).hw_ops)).power_on).unwrap_unchecked())(cd, ((0 as i32)) != 0);
    if (!((ret) != 0)) {
        (*(cd)).power_on = (0 as i32);
    } else {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed power off, %d\n\0".as_ptr()) as *const u8), ((b"goodix_ts_power_off\0".as_ptr()) as *const u8), (1402 as i32), ret) };
    }
    return ret;
}

// source line 1412
unsafe extern "C" fn goodix_ts_gpio_setup(mut core_data: *mut goodix_ts_core) -> i32 {
    let mut ts_bdata: *mut goodix_ts_board_data = board_data(core_data);
    let mut r: i32 = (0 as i32);
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] GPIO setup,reset-gpio:%d, irq-gpio:%d\n\0".as_ptr()) as *const u8), ((b"goodix_ts_gpio_setup\0".as_ptr()) as *const u8), (1418 as i32), (*(ts_bdata)).reset_gpio, (*(ts_bdata)).irq_gpio) };
    r = devm_gpio_request_one((((&raw mut (*((*(core_data)).pdev)).dev)) as *mut device), (((*(ts_bdata)).reset_gpio) as u32), (0 as u64), ((b"ts_reset_gpio\0".as_ptr()) as *const u8));
    if ((r) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to request reset gpio, r:%d\n\0".as_ptr()) as *const u8), ((b"goodix_ts_gpio_setup\0".as_ptr()) as *const u8), (1427 as i32), r) };
        return r;
    }
    r = devm_gpio_request_one((((&raw mut (*((*(core_data)).pdev)).dev)) as *mut device), (((*(ts_bdata)).irq_gpio) as u32), (((1 as i32)) as u64), ((b"ts_irq_gpio\0".as_ptr()) as *const u8));
    if ((r) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to request irq gpio, r:%d\n\0".as_ptr()) as *const u8), ((b"goodix_ts_gpio_setup\0".as_ptr()) as *const u8), (1435 as i32), r) };
        return r;
    }
    if (((*(ts_bdata)).avdd_gpio) > ((0 as i32))) {
        r = devm_gpio_request_one((((&raw mut (*((*(core_data)).pdev)).dev)) as *mut device), (((*(ts_bdata)).avdd_gpio) as u32), (0 as u64), ((b"ts_avdd_gpio\0".as_ptr()) as *const u8));
        if ((r) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to request avdd-gpio, r:%d\n\0".as_ptr()) as *const u8), ((b"goodix_ts_gpio_setup\0".as_ptr()) as *const u8), (1444 as i32), r) };
            return r;
        }
    }
    if (((*(ts_bdata)).iovdd_gpio) > ((0 as i32))) {
        r = devm_gpio_request_one((((&raw mut (*((*(core_data)).pdev)).dev)) as *mut device), (((*(ts_bdata)).iovdd_gpio) as u32), (0 as u64), ((b"ts_iovdd_gpio\0".as_ptr()) as *const u8));
        if ((r) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to request iovdd-gpio, r:%d\n\0".as_ptr()) as *const u8), ((b"goodix_ts_gpio_setup\0".as_ptr()) as *const u8), (1454 as i32), r) };
            return r;
        }
    }
    return (0 as i32);
}

// source line 1468
unsafe extern "C" fn goodix_ts_input_dev_config(mut core_data: *mut goodix_ts_core) -> i32 {
    let mut ts_bdata: *mut goodix_ts_board_data = board_data(core_data);
    let mut input_dev: *mut input_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
    let mut r: i32 = 0 as i32;
    input_dev = input_allocate_device();
    if (!(!(input_dev).is_null())) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to allocated input device\n\0".as_ptr()) as *const u8), ((b"goodix_ts_input_dev_config\0".as_ptr()) as *const u8), (1476 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    (*(core_data)).input_dev = input_dev;
    input_set_drvdata(input_dev, ((core_data) as *mut core::ffi::c_void));
    (*(input_dev)).name = ((b"goodix_ts\0".as_ptr()) as *const u8);
    (*(input_dev)).phys = ((b"goodix_ts/input0\0".as_ptr()) as *const u8);
    ((*(input_dev)).id).product = (((57005 as i32)) as u16);
    ((*(input_dev)).id).vendor = (((48879 as i32)) as u16);
    ((*(input_dev)).id).version = (((10427 as i32)) as u16);
    ((*(input_dev)).dev).parent = (*((*(core_data)).bus)).dev;
    set_bit((0 as i64), (((((&raw mut (*(input_dev)).evbit)) as *mut u64)) as *mut u64));
    set_bit((((1 as i32)) as i64), (((((&raw mut (*(input_dev)).evbit)) as *mut u64)) as *mut u64));
    set_bit((((3 as i32)) as i64), (((((&raw mut (*(input_dev)).evbit)) as *mut u64)) as *mut u64));
    set_bit((((330 as i32)) as i64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64));
    set_bit((((325 as i32)) as i64), (((((&raw mut (*(input_dev)).keybit)) as *mut u64)) as *mut u64));
    set_bit((((1 as i32)) as i64), (((((&raw mut (*(input_dev)).propbit)) as *mut u64)) as *mut u64));
    input_set_abs_params(input_dev, (((53 as i32)) as u32), (0 as i32), (((*(ts_bdata)).panel_max_x) as i32), (0 as i32), (0 as i32));
    input_set_abs_params(input_dev, (((54 as i32)) as u32), (0 as i32), (((*(ts_bdata)).panel_max_y) as i32), (0 as i32), (0 as i32));
    input_set_abs_params(input_dev, (((48 as i32)) as u32), (0 as i32), (((*(ts_bdata)).panel_max_w) as i32), (0 as i32), (0 as i32));
    input_mt_init_slots(input_dev, (((10 as i32)) as u32), (((2 as i32)) as u32));
    input_set_capability(input_dev, (((1 as i32)) as u32), (((116 as i32)) as u32));
    input_set_capability(input_dev, (((1 as i32)) as u32), (((143 as i32)) as u32));
    input_set_capability(input_dev, (((1 as i32)) as u32), (((354 as i32)) as u32));
    r = input_register_device(input_dev);
    if ((r) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Unable to register input device\n\0".as_ptr()) as *const u8), ((b"goodix_ts_input_dev_config\0".as_ptr()) as *const u8), (1519 as i32)) };
        input_free_device(input_dev);
        return r;
    }
    return (0 as i32);
}

// source line 1527
unsafe extern "C" fn goodix_ts_pen_dev_config(mut core_data: *mut goodix_ts_core) -> i32 {
    let mut ts_bdata: *mut goodix_ts_board_data = board_data(core_data);
    let mut pen_dev: *mut input_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
    let mut r: i32 = 0 as i32;
    pen_dev = input_allocate_device();
    if (!(!(pen_dev).is_null())) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to allocated pen device\n\0".as_ptr()) as *const u8), ((b"goodix_ts_pen_dev_config\0".as_ptr()) as *const u8), (1535 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    (*(core_data)).pen_dev = pen_dev;
    input_set_drvdata(pen_dev, ((core_data) as *mut core::ffi::c_void));
    (*(pen_dev)).name = ((b"goodix_ts,pen\0".as_ptr()) as *const u8);
    ((*(pen_dev)).id).product = (((57005 as i32)) as u16);
    ((*(pen_dev)).id).vendor = (((48879 as i32)) as u16);
    ((*(pen_dev)).id).version = (((10427 as i32)) as u16);
    { let __lp = ((((((&raw mut (*(pen_dev)).evbit)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old | ((10 as u64))); *__lp = __nv; __nv };
    set_bit((0 as i64), (((((&raw mut (*(pen_dev)).absbit)) as *mut u64)) as *mut u64));
    set_bit((((1 as i32)) as i64), (((((&raw mut (*(pen_dev)).absbit)) as *mut u64)) as *mut u64));
    set_bit((((26 as i32)) as i64), (((((&raw mut (*(pen_dev)).absbit)) as *mut u64)) as *mut u64));
    set_bit((((27 as i32)) as i64), (((((&raw mut (*(pen_dev)).absbit)) as *mut u64)) as *mut u64));
    set_bit((((331 as i32)) as i64), (((((&raw mut (*(pen_dev)).keybit)) as *mut u64)) as *mut u64));
    set_bit((((332 as i32)) as i64), (((((&raw mut (*(pen_dev)).keybit)) as *mut u64)) as *mut u64));
    set_bit((((330 as i32)) as i64), (((((&raw mut (*(pen_dev)).keybit)) as *mut u64)) as *mut u64));
    set_bit((((320 as i32)) as i64), (((((&raw mut (*(pen_dev)).keybit)) as *mut u64)) as *mut u64));
    set_bit((((1 as i32)) as i64), (((((&raw mut (*(pen_dev)).propbit)) as *mut u64)) as *mut u64));
    input_set_abs_params(pen_dev, (0 as u32), (0 as i32), (((*(ts_bdata)).panel_max_x) as i32), (0 as i32), (0 as i32));
    input_set_abs_params(pen_dev, (((1 as i32)) as u32), (0 as i32), (((*(ts_bdata)).panel_max_y) as i32), (0 as i32), (0 as i32));
    input_set_abs_params(pen_dev, (((24 as i32)) as u32), (0 as i32), (((*(ts_bdata)).panel_max_p) as i32), (0 as i32), (0 as i32));
    input_set_abs_params(pen_dev, (((26 as i32)) as u32), ((90 as i32)).wrapping_neg(), (90 as i32), (0 as i32), (0 as i32));
    input_set_abs_params(pen_dev, (((27 as i32)) as u32), ((90 as i32)).wrapping_neg(), (90 as i32), (0 as i32), (0 as i32));
    r = input_register_device(pen_dev);
    if ((r) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Unable to register pen device\n\0".as_ptr()) as *const u8), ((b"goodix_ts_pen_dev_config\0".as_ptr()) as *const u8), (1568 as i32)) };
        input_free_device(pen_dev);
        return r;
    }
    return (0 as i32);
}

// source line 1576
unsafe extern "C" fn goodix_ts_input_dev_remove(mut core_data: *mut goodix_ts_core) {
    if (!(!((*(core_data)).input_dev).is_null())) {
        return;
    }
    input_unregister_device((*(core_data)).input_dev);
    input_free_device((*(core_data)).input_dev);
    (*(core_data)).input_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
}

// source line 1585
unsafe extern "C" fn goodix_ts_pen_dev_remove(mut core_data: *mut goodix_ts_core) {
    if (!(!((*(core_data)).pen_dev).is_null())) {
        return;
    }
    input_unregister_device((*(core_data)).pen_dev);
    input_free_device((*(core_data)).pen_dev);
    (*(core_data)).pen_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
}

// source line 1598
unsafe extern "C" fn goodix_ts_esd_work(mut work: *mut work_struct) {
    let mut dwork: *mut delayed_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut delayed_work);
    let mut ts_esd: *mut goodix_ts_esd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ts_esd);
    let mut cd: *mut goodix_ts_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ts_core);
    let mut hw_ops: *const goodix_ts_hw_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *const goodix_ts_hw_ops);
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        dwork = to_delayed_work(work);
        ts_esd = { {
}
(((((((dwork) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ts_esd) };
        cd = { {
}
(((((((ts_esd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((904 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ts_core) };
        hw_ops = (((*(cd)).hw_ops) as *const goodix_ts_hw_ops);
        ret = (0 as i32);
        if (*(ts_esd)).irq_status {
            break '__lbl_exit;
        }
        if (!((atomic_read((((((&raw mut (*(ts_esd)).esd_on)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            return;
        }
        if (!(((*(hw_ops)).esd_check).is_some())) {
            return;
        }
        ret = (((*(hw_ops)).esd_check).unwrap_unchecked())(cd);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] esd check failed\n\0".as_ptr()) as *const u8), ((b"goodix_ts_esd_work\0".as_ptr()) as *const u8), (1619 as i32)) };
            goodix_ts_power_off(cd);
            usleep_range((((5000 as i32)) as u64), (((5100 as i32)) as u64));
            goodix_ts_power_on(cd);
        }
    } // label: exit
    (*(ts_esd)).irq_status = ((0 as i32)) != 0;
    if (atomic_read((((((&raw mut (*(ts_esd)).esd_on)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        schedule_delayed_work((((&raw mut (*(ts_esd)).esd_work)) as *mut delayed_work), (((600 as i32)) as u64));
    }
}

// source line 1634
unsafe extern "C" fn goodix_ts_esd_on(mut cd: *mut goodix_ts_core) {
    let mut misc: *mut goodix_ic_info_misc = (((&raw mut ((*(cd)).ic_info).misc)) as *mut goodix_ic_info_misc);
    let mut ts_esd: *mut goodix_ts_esd = (((&raw mut (*(cd)).ts_esd)) as *mut goodix_ts_esd);
    if (!((goodix_ic_info_misc::__fld_get_esd_addr(((misc) as *const goodix_ic_info_misc))) != 0)) {
        return;
    }
    if (atomic_read((((((&raw mut (*(ts_esd)).esd_on)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        return;
    }
    atomic_set((((&raw mut (*(ts_esd)).esd_on)) as *mut atomic_t), (1 as i32));
    if (!(schedule_delayed_work((((&raw mut (*(ts_esd)).esd_work)) as *mut delayed_work), (((600 as i32)) as u64)))) {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] esd work already in workqueue\n\0".as_ptr()) as *const u8), ((b"goodix_ts_esd_on\0".as_ptr()) as *const u8), (1647 as i32)) };
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] esd on\n\0".as_ptr()) as *const u8), ((b"goodix_ts_esd_on\0".as_ptr()) as *const u8), (1649 as i32)) };
}

// source line 1655
unsafe extern "C" fn goodix_ts_esd_off(mut cd: *mut goodix_ts_core) {
    let mut ts_esd: *mut goodix_ts_esd = (((&raw mut (*(cd)).ts_esd)) as *mut goodix_ts_esd);
    let mut ret: i32 = 0 as i32;
    if (!((atomic_read((((((&raw mut (*(ts_esd)).esd_on)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        return;
    }
    atomic_set((((&raw mut (*(ts_esd)).esd_on)) as *mut atomic_t), (0 as i32));
    ret = ((cancel_delayed_work_sync((((&raw mut (*(ts_esd)).esd_work)) as *mut delayed_work))) as i32);
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Esd off, esd work state %d\n\0".as_ptr()) as *const u8), ((b"goodix_ts_esd_off\0".as_ptr()) as *const u8), (1665 as i32), ret) };
}

// source line 1677
unsafe extern "C" fn goodix_esd_notifier_callback(mut nb: *mut notifier_block, mut action: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ts_esd: *mut goodix_ts_esd = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ts_esd) };
    match ((action) as i128) {
        0 | 3 | 5 => '__kf_sw_1: {
            goodix_ts_esd_off((*(ts_esd)).ts_core);
            break '__kf_sw_1;
        },
        1 | 2 | 4 | 6 => '__kf_sw_1: {
            goodix_ts_esd_on((*(ts_esd)).ts_core);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 1705
#[unsafe(no_mangle)]
pub unsafe extern "C" fn goodix_ts_esd_init(mut cd: *mut goodix_ts_core) -> i32 {
    let mut misc: *mut goodix_ic_info_misc = (((&raw mut ((*(cd)).ic_info).misc)) as *mut goodix_ic_info_misc);
    let mut ts_esd: *mut goodix_ts_esd = (((&raw mut (*(cd)).ts_esd)) as *mut goodix_ts_esd);
    if (((!(((*((*(cd)).hw_ops)).esd_check).is_some()))) || ((!((goodix_ic_info_misc::__fld_get_esd_addr(((misc) as *const goodix_ic_info_misc))) != 0)))) {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] missing key info for esd check\n\0".as_ptr()) as *const u8), ((b"goodix_ts_esd_init\0".as_ptr()) as *const u8), (1711 as i32)) };
        return (0 as i32);
    }
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut (*(ts_esd)).esd_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut (*(ts_esd)).esd_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(ts_esd)).esd_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (*(ts_esd)).esd_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(goodix_ts_esd_work);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut (*(ts_esd)).esd_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    (*(ts_esd)).ts_core = cd;
    atomic_set((((&raw mut (*(ts_esd)).esd_on)) as *mut atomic_t), (0 as i32));
    ((*(ts_esd)).esd_notifier).notifier_call = Some(goodix_esd_notifier_callback);
    goodix_ts_register_notifier((((&raw mut (*(ts_esd)).esd_notifier)) as *mut notifier_block));
    goodix_ts_esd_on(cd);
    (*(cd)).esd_initialized = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 1726
unsafe extern "C" fn goodix_ts_release_connects(mut core_data: *mut goodix_ts_core) {
    let mut input_dev: *mut input_dev = (*(core_data)).input_dev;
    let mut i: i32 = 0 as i32;
    mutex_lock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((10 as i32)))) { break '__kf_loop_1; }
            input_mt_slot(input_dev, i);
            input_mt_report_slot_state(input_dev, (0 as u32), ((0 as i32)) != 0);
        }
    }
    input_report_key(input_dev, (((330 as i32)) as u32), (0 as i32));
    input_mt_sync_frame(input_dev);
    input_sync(input_dev);
    mutex_unlock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
}

// source line 1750
unsafe extern "C" fn goodix_ts_suspend(mut core_data: *mut goodix_ts_core) -> i32 {
    let mut ext_module: *mut goodix_ext_module = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ext_module);
    let mut next: *mut goodix_ext_module = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ext_module);
    let mut hw_ops: *mut goodix_ts_hw_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ts_hw_ops);
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        hw_ops = (*(core_data)).hw_ops;
        if (((((*(core_data)).init_stage) < ((3 as i32)))) || ((atomic_read((((((&raw mut (*(core_data)).suspended)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            return (0 as i32);
        }
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Suspend start\n\0".as_ptr()) as *const u8), ((b"goodix_ts_suspend\0".as_ptr()) as *const u8), (1760 as i32)) };
        atomic_set((((&raw mut (*(core_data)).suspended)) as *mut atomic_t), (1 as i32));
        (((*(hw_ops)).irq_enable).unwrap_unchecked())(core_data, ((0 as i32)) != 0);
        goodix_ts_blocking_notify((((3 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        mutex_lock((((&raw mut (goodix_modules).mutex)) as *mut mutex));
        if (!((list_empty((((((&raw mut (goodix_modules).head)) as *mut list_head)) as *const list_head))) != 0)) {
            {
                { { let __v: *mut goodix_ext_module = { {
}
((((((((*((((&raw mut (goodix_modules).head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) }; ext_module = __v; __v }; { let __v: *mut goodix_ext_module = { {
}
(((((((((*(ext_module)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) }; next = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut goodix_ext_module = next; ext_module = __v; __v }; { let __v: *mut goodix_ext_module = { {
}
(((((((((*(next)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) }; next = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(ext_module)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (goodix_modules).head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if (!(((*((*(ext_module)).funcs)).before_suspend).is_some())) {
                        continue '__kf_loop_1;
                    }
                    ret = (((*((*(ext_module)).funcs)).before_suspend).unwrap_unchecked())(core_data, ext_module);
                    if ((ret) == ((1 as i32))) {
                        mutex_unlock((((&raw mut (goodix_modules).mutex)) as *mut mutex));
                        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Canceled by module:%s\n\0".as_ptr()) as *const u8), ((b"goodix_ts_suspend\0".as_ptr()) as *const u8), (1783 as i32), (*(ext_module)).name) };
                        break '__lbl_out;
                    }
                }
            }
        }
        mutex_unlock((((&raw mut (goodix_modules).mutex)) as *mut mutex));
        if ((*(hw_ops)).suspend).is_some() {
            (((*(hw_ops)).suspend).unwrap_unchecked())(core_data);
        }
        mutex_lock((((&raw mut (goodix_modules).mutex)) as *mut mutex));
        if (!((list_empty((((((&raw mut (goodix_modules).head)) as *mut list_head)) as *const list_head))) != 0)) {
            {
                { { let __v: *mut goodix_ext_module = { {
}
((((((((*((((&raw mut (goodix_modules).head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) }; ext_module = __v; __v }; { let __v: *mut goodix_ext_module = { {
}
(((((((((*(ext_module)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) }; next = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut goodix_ext_module = next; ext_module = __v; __v }; { let __v: *mut goodix_ext_module = { {
}
(((((((((*(next)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) }; next = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(ext_module)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (goodix_modules).head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if (!(((*((*(ext_module)).funcs)).after_suspend).is_some())) {
                        continue '__kf_loop_2;
                    }
                    ret = (((*((*(ext_module)).funcs)).after_suspend).unwrap_unchecked())(core_data, ext_module);
                    if ((ret) == ((1 as i32))) {
                        mutex_unlock((((&raw mut (goodix_modules).mutex)) as *mut mutex));
                        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Canceled by module:%s\n\0".as_ptr()) as *const u8), ((b"goodix_ts_suspend\0".as_ptr()) as *const u8), (1806 as i32), (*(ext_module)).name) };
                        break '__lbl_out;
                    }
                }
            }
        }
        mutex_unlock((((&raw mut (goodix_modules).mutex)) as *mut mutex));
    } // label: out
    goodix_ts_release_connects(core_data);
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Suspend end\n\0".as_ptr()) as *const u8), ((b"goodix_ts_suspend\0".as_ptr()) as *const u8), (1815 as i32)) };
    return (0 as i32);
    0 as i32
}

// source line 1823
unsafe extern "C" fn goodix_ts_resume(mut core_data: *mut goodix_ts_core) -> i32 {
    let mut ext_module: *mut goodix_ext_module = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ext_module);
    let mut next: *mut goodix_ext_module = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ext_module);
    let mut hw_ops: *mut goodix_ts_hw_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ts_hw_ops);
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        hw_ops = (*(core_data)).hw_ops;
        if (((((*(core_data)).init_stage) < ((3 as i32)))) || ((!((atomic_read((((((&raw mut (*(core_data)).suspended)) as *mut atomic_t)) as *const atomic_t))) != 0)))) {
            return (0 as i32);
        }
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Resume start\n\0".as_ptr()) as *const u8), ((b"goodix_ts_resume\0".as_ptr()) as *const u8), (1833 as i32)) };
        atomic_set((((&raw mut (*(core_data)).suspended)) as *mut atomic_t), (0 as i32));
        (((*(hw_ops)).irq_enable).unwrap_unchecked())(core_data, ((0 as i32)) != 0);
        mutex_lock((((&raw mut (goodix_modules).mutex)) as *mut mutex));
        if (!((list_empty((((((&raw mut (goodix_modules).head)) as *mut list_head)) as *const list_head))) != 0)) {
            {
                { { let __v: *mut goodix_ext_module = { {
}
((((((((*((((&raw mut (goodix_modules).head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) }; ext_module = __v; __v }; { let __v: *mut goodix_ext_module = { {
}
(((((((((*(ext_module)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) }; next = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut goodix_ext_module = next; ext_module = __v; __v }; { let __v: *mut goodix_ext_module = { {
}
(((((((((*(next)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) }; next = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(ext_module)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (goodix_modules).head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if (!(((*((*(ext_module)).funcs)).before_resume).is_some())) {
                        continue '__kf_loop_1;
                    }
                    ret = (((*((*(ext_module)).funcs)).before_resume).unwrap_unchecked())(core_data, ext_module);
                    if ((ret) == ((1 as i32))) {
                        mutex_unlock((((&raw mut (goodix_modules).mutex)) as *mut mutex));
                        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Canceled by module:%s\n\0".as_ptr()) as *const u8), ((b"goodix_ts_resume\0".as_ptr()) as *const u8), (1847 as i32), (*(ext_module)).name) };
                        break '__lbl_out;
                    }
                }
            }
        }
        mutex_unlock((((&raw mut (goodix_modules).mutex)) as *mut mutex));
        if ((*(hw_ops)).resume).is_some() {
            (((*(hw_ops)).resume).unwrap_unchecked())(core_data);
        }
        mutex_lock((((&raw mut (goodix_modules).mutex)) as *mut mutex));
        if (!((list_empty((((((&raw mut (goodix_modules).head)) as *mut list_head)) as *const list_head))) != 0)) {
            {
                { { let __v: *mut goodix_ext_module = { {
}
((((((((*((((&raw mut (goodix_modules).head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) }; ext_module = __v; __v }; { let __v: *mut goodix_ext_module = { {
}
(((((((((*(ext_module)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) }; next = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut goodix_ext_module = next; ext_module = __v; __v }; { let __v: *mut goodix_ext_module = { {
}
(((((((((*(next)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ext_module) }; next = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(ext_module)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (goodix_modules).head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if (!(((*((*(ext_module)).funcs)).after_resume).is_some())) {
                        continue '__kf_loop_2;
                    }
                    ret = (((*((*(ext_module)).funcs)).after_resume).unwrap_unchecked())(core_data, ext_module);
                    if ((ret) == ((1 as i32))) {
                        mutex_unlock((((&raw mut (goodix_modules).mutex)) as *mut mutex));
                        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Canceled by module:%s\n\0".as_ptr()) as *const u8), ((b"goodix_ts_resume\0".as_ptr()) as *const u8), (1869 as i32), (*(ext_module)).name) };
                        break '__lbl_out;
                    }
                }
            }
        }
        mutex_unlock((((&raw mut (goodix_modules).mutex)) as *mut mutex));
    } // label: out
    (((*(hw_ops)).irq_enable).unwrap_unchecked())(core_data, ((1 as i32)) != 0);
    goodix_ts_blocking_notify((((4 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Resume end\n\0".as_ptr()) as *const u8), ((b"goodix_ts_resume\0".as_ptr()) as *const u8), (1881 as i32)) };
    return (0 as i32);
    0 as i32
}

// source line 1887
unsafe extern "C" fn goodix_panel_notifier_callback(mut tag: u32, mut notification: *mut panel_event_notification, mut client_data: *mut core::ffi::c_void) {
    let mut core_data: *mut goodix_ts_core = ((client_data) as *mut goodix_ts_core);
    if (!(!(notification).is_null())) {
        { {
}
_printk(((b"\x013Invalid notification\n\0".as_ptr()) as *const u8)) };
        return;
    }
    {
        if debug_log_flag {
            { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] Notification type:%d, early_trigger:%d\n\0".as_ptr()) as *const u8), ((b"goodix_panel_notifier_callback\0".as_ptr()) as *const u8), (1899 as i32), (*(notification)).notif_type, ((((*(notification)).notif_data).early_trigger) as i32)) };
        }
    }
    match (((*(notification)).notif_type) as i128) {
        2 => '__kf_sw_1: {
            if (!(((*(notification)).notif_data).early_trigger)) {
                goodix_ts_resume(core_data);
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if ((*(notification)).notif_data).early_trigger {
                goodix_ts_suspend(core_data);
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            {
                if debug_log_flag {
                    { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] received lp event\n\n\0".as_ptr()) as *const u8), ((b"goodix_panel_notifier_callback\0".as_ptr()) as *const u8), (1912 as i32)) };
                }
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            {
                if debug_log_flag {
                    { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] Received fps change old fps:%d new fps:%d\n\n\0".as_ptr()) as *const u8), ((b"goodix_panel_notifier_callback\0".as_ptr()) as *const u8), (1918 as i32), ((*(notification)).notif_data).old_fps, ((*(notification)).notif_data).new_fps) };
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if debug_log_flag {
                    { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] notification serviced :%d\n\n\0".as_ptr()) as *const u8), ((b"goodix_panel_notifier_callback\0".as_ptr()) as *const u8), (1923 as i32), (*(notification)).notif_type) };
                }
            }
            break '__kf_sw_1;
        },
    }
}

// source line 1990
unsafe extern "C" fn goodix_generic_noti_callback(mut __kw_self: *mut notifier_block, mut action: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut cd: *mut goodix_ts_core = { {
}
(((((((__kw_self) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((880 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut goodix_ts_core) };
    let mut hw_ops: *const goodix_ts_hw_ops = (((*(cd)).hw_ops) as *const goodix_ts_hw_ops);
    if (((*(cd)).init_stage) < ((3 as i32))) {
        return (0 as i32);
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] notify event type 0x%x\n\0".as_ptr()) as *const u8), ((b"goodix_generic_noti_callback\0".as_ptr()) as *const u8), (2000 as i32), ((action) as u32)) };
    match ((action) as i128) {
        0 => '__kf_sw_1: {
            (((*(hw_ops)).irq_enable).unwrap_unchecked())(cd, ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        2 | 1 => '__kf_sw_1: {
            if ((((*(hw_ops)).read_version).unwrap_unchecked())(cd, (((&raw mut (*(cd)).fw_version)) as *mut goodix_fw_version))) != 0 {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] failed read fw version info[ignore]\n\0".as_ptr()) as *const u8), ((b"goodix_generic_noti_callback\0".as_ptr()) as *const u8), (2008 as i32)) };
            }
            (((*(hw_ops)).irq_enable).unwrap_unchecked())(cd, ((1 as i32)) != 0);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 2017
unsafe extern "C" fn goodix_ts_stage2_init(mut cd: *mut goodix_ts_core) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut bus_interface: *mut goodix_bus_interface = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_bus_interface);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut is_primary: bool = false;
    '__lbl_err_finger: {
        '__lbl_exit: {
            bus_interface = (*(cd)).bus;
            node = (*((*(bus_interface)).dev)).of_node;
            is_primary = ((if ((goodix_get_touch_type(node)) == ((0 as i32))) { (1 as i32) } else { (0 as i32) })) != 0;
            ret = goodix_ts_input_dev_config(cd);
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed set input device\n\0".as_ptr()) as *const u8), ((b"goodix_ts_stage2_init\0".as_ptr()) as *const u8), (2032 as i32)) };
                return ret;
            }
            if ((*(cd)).board_data).pen_enable {
                ret = goodix_ts_pen_dev_config(cd);
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed set pen device\n\0".as_ptr()) as *const u8), ((b"goodix_ts_stage2_init\0".as_ptr()) as *const u8), (2039 as i32)) };
                    break '__lbl_err_finger;
                }
            }
            ret = goodix_ts_irq_setup(cd);
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] failed set irq\n\0".as_ptr()) as *const u8), ((b"goodix_ts_stage2_init\0".as_ptr()) as *const u8), (2049 as i32)) };
                break '__lbl_exit;
            }
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] success register irq\n\0".as_ptr()) as *const u8), ((b"goodix_ts_stage2_init\0".as_ptr()) as *const u8), (2052 as i32)) };
            if (((((((is_primary) as i32)) != 0) && (!((*(cd)).touch_environment).is_null()))) && ((!((strcmp((*(cd)).touch_environment, ((b"pvm\0".as_ptr()) as *const u8))) != 0)))) {
                goodix_register_for_panel_events((*((*((*(cd)).bus)).dev)).of_node, cd);
            }
            goodix_ts_sysfs_init(cd);
            if (!(is_primary)) {
                return (0 as i32);
            }
            goodix_ts_procfs_init(cd);
            inspect_module_init();
            return (0 as i32);
        } // label: exit
        goodix_ts_pen_dev_remove(cd);
    } // label: err_finger
    goodix_ts_input_dev_remove(cd);
    return ret;
    0 as i32
}

// source line 2091
unsafe extern "C" fn goodix_send_ic_config(mut cd: *mut goodix_ts_core, mut r#type: i32) -> i32 {
    let mut config_id: u32 = 0 as u32;
    let mut cfg: *mut goodix_ic_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ic_config);
    if ((r#type) >= ((8 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] unsupproted config type %d\n\0".as_ptr()) as *const u8), ((b"goodix_send_ic_config\0".as_ptr()) as *const u8), (2097 as i32), r#type) };
        return ((22 as i32)).wrapping_neg();
    }
    cfg = (*((((&raw mut (*(cd)).ic_configs)) as *mut *mut goodix_ic_config)).wrapping_offset((r#type) as isize));
    if (((!(!(cfg).is_null()))) || ((((*(cfg)).len) <= ((0 as i32))))) {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] no valid normal config found\n\0".as_ptr()) as *const u8), ((b"goodix_send_ic_config\0".as_ptr()) as *const u8), (2103 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    config_id = goodix_get_file_config_id((((&raw mut (*(cfg)).data)) as *mut u8));
    if ((goodix_ic_info_version::__fld_get_config_id((((&raw mut ((*(cd)).ic_info).version)) as *const goodix_ic_info_version))) == (config_id)) {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] config id is equal 0x%x, skiped\n\0".as_ptr()) as *const u8), ((b"goodix_send_ic_config\0".as_ptr()) as *const u8), (2109 as i32), config_id) };
        return (0 as i32);
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] try send config, id=0x%x\n\0".as_ptr()) as *const u8), ((b"goodix_send_ic_config\0".as_ptr()) as *const u8), (2113 as i32), config_id) };
    return (((*((*(cd)).hw_ops)).send_config).unwrap_unchecked())(cd, (((&raw mut (*(cfg)).data)) as *mut u8), (*(cfg)).len);
}

// source line 2124
unsafe extern "C" fn goodix_later_init_thread(mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut update_flag: i32 = 0 as i32;
    let mut cd: *mut goodix_ts_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ts_core);
    let mut hw_ops: *mut goodix_ts_hw_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ts_hw_ops);
    '__lbl_err_out: {
        '__lbl_uninit_fw: {
            '__lbl_upgrade: {
                update_flag = (66 as i32);
                cd = ((data) as *mut goodix_ts_core);
                hw_ops = (*(cd)).hw_ops;
                mutex_lock((((&raw mut (goodix_later_init_tmutex))) as *mut mutex));
                ret = (((*((*(cd)).hw_ops)).read_version).unwrap_unchecked())(cd, (((&raw mut (*(cd)).fw_version)) as *mut goodix_fw_version));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed to get version info, try to upgrade\n\0".as_ptr()) as *const u8), ((b"goodix_later_init_thread\0".as_ptr()) as *const u8), (2139 as i32)) };
                    { let __old = update_flag; let __nv = (__old | ((1 as i32))); update_flag = __nv; __nv };
                    break '__lbl_upgrade;
                }
                ret = goodix_get_config_proc(cd);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] no valid ic config found\n\0".as_ptr()) as *const u8), ((b"goodix_later_init_thread\0".as_ptr()) as *const u8), (2147 as i32)) };
                } else {
                    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] success get valid ic config\n\0".as_ptr()) as *const u8), ((b"goodix_later_init_thread\0".as_ptr()) as *const u8), (2149 as i32)) };
                }
            } // label: upgrade
            ret = goodix_fw_update_init(cd);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed init fw update module\n\0".as_ptr()) as *const u8), ((b"goodix_later_init_thread\0".as_ptr()) as *const u8), (2155 as i32)) };
                break '__lbl_err_out;
            }
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] update flag: 0x%X\n\0".as_ptr()) as *const u8), ((b"goodix_later_init_thread\0".as_ptr()) as *const u8), (2159 as i32), update_flag) };
            ret = goodix_do_fw_update((*((((&raw mut (*(cd)).ic_configs)) as *mut *mut goodix_ic_config)).wrapping_offset(((1 as i32)) as isize)), update_flag);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed do fw update\n\0".as_ptr()) as *const u8), ((b"goodix_later_init_thread\0".as_ptr()) as *const u8), (2163 as i32)) };
            }
            ret = (((*(hw_ops)).read_version).unwrap_unchecked())(cd, (((&raw mut (*(cd)).fw_version)) as *mut goodix_fw_version));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] invalid fw version, abort\n\0".as_ptr()) as *const u8), ((b"goodix_later_init_thread\0".as_ptr()) as *const u8), (2172 as i32)) };
                break '__lbl_uninit_fw;
            }
            ret = (((*(hw_ops)).get_ic_info).unwrap_unchecked())(cd, (((&raw mut (*(cd)).ic_info)) as *mut goodix_ic_info));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] invalid ic info, abort\n\0".as_ptr()) as *const u8), ((b"goodix_later_init_thread\0".as_ptr()) as *const u8), (2177 as i32)) };
                break '__lbl_uninit_fw;
            }
            goodix_send_ic_config(cd, (1 as i32));
            ret = goodix_ts_stage2_init(cd);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] stage2 init failed\n\0".as_ptr()) as *const u8), ((b"goodix_later_init_thread\0".as_ptr()) as *const u8), (2191 as i32)) };
                break '__lbl_uninit_fw;
            }
            (*(cd)).init_stage = (3 as i32);
            mutex_unlock((((&raw mut (goodix_later_init_tmutex))) as *mut mutex));
            return (0 as i32);
        } // label: uninit_fw
        goodix_fw_update_uninit();
    } // label: err_out
    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] stage2 init failed\n\0".as_ptr()) as *const u8), ((b"goodix_later_init_thread\0".as_ptr()) as *const u8), (2201 as i32)) };
    (*(cd)).init_stage = (1 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            kfree((((*((((&raw mut (*(cd)).ic_configs)) as *mut *mut goodix_ic_config)).wrapping_offset((i) as isize))) as *const core::ffi::c_void));
            (*((((&raw mut (*(cd)).ic_configs)) as *mut *mut goodix_ic_config)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ic_config);
        }
    }
    mutex_unlock((((&raw mut (goodix_later_init_tmutex))) as *mut mutex));
    return ret;
    0 as i32
}

// source line 2211
unsafe extern "C" fn goodix_start_later_init(mut ts_core: *mut goodix_ts_core) -> i32 {
    let mut init_thrd: *mut task_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    init_thrd = { let mut __k: *mut task_struct = kthread_create_on_node(Some(goodix_later_init_thread), ((ts_core) as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), ((b"goodix_init_thread\0".as_ptr()) as *mut u8));
if (!(__kforge_is_err(((__k) as *const core::ffi::c_void)))) {
    wake_up_process(__k);
}
__k };
    if IS_ERR_OR_NULL(((init_thrd) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to create update thread:%ld\n\0".as_ptr()) as *const u8), ((b"goodix_start_later_init\0".as_ptr()) as *const u8), (2219 as i32), __kforge_ptr_err(((init_thrd) as *const core::ffi::c_void))) };
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2226
unsafe extern "C" fn goodix_check_dt(mut np: *mut device_node) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut panel: *mut drm_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel);
    count = of_count_phandle_with_args(((np) as *const device_node), ((b"panel\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
    if ((count) <= ((0 as i32))) {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            node = of_parse_phandle(((np) as *const device_node), ((b"panel\0".as_ptr()) as *const u8), i);
            panel = of_drm_find_panel(((node) as *const device_node));
            of_node_put(node);
            if (!(__kforge_is_err(((panel) as *const core::ffi::c_void)))) {
                active_panel = panel;
                return (0 as i32);
            }
        }
    }
    return ((__kforge_ptr_err(((panel) as *const core::ffi::c_void))) as i32);
}

// source line 2250
unsafe extern "C" fn goodix_check_default_tp(mut dt: *mut device_node, mut prop: *const u8) -> i32 {
    let mut active_tp: *mut *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8);
    let mut count: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut score: i32 = 0 as i32;
    let mut active: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        active_tp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8);
        score = (0 as i32);
        count = of_property_count_strings((((*(dt)).parent) as *const device_node), prop);
        if ((((count) <= ((0 as i32)))) || (((count) > ((3 as i32))))) {
            return ((19 as i32)).wrapping_neg();
        }
        active_tp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *const u8);
        if (!(!(active_tp).is_null())) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] FTS alloc failed\n\n\0".as_ptr()) as *const u8), ((b"goodix_check_default_tp\0".as_ptr()) as *const u8), (2263 as i32)) };
            return ((12 as i32)).wrapping_neg();
        }
        ret = of_property_read_string_array((((*(dt)).parent) as *const device_node), prop, active_tp, ((count) as u64));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] fail to read %s %d\n\n\0".as_ptr()) as *const u8), ((b"goodix_check_default_tp\0".as_ptr()) as *const u8), (2270 as i32), prop, ret) };
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (count))) { break '__kf_loop_1; }
                active = (*(active_tp).wrapping_offset((i) as isize));
                if ((active) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8))) {
                    tmp = of_device_is_compatible(((dt) as *const device_node), active);
                    if ((tmp) > ((0 as i32))) {
                        { let __old = score; let __nv = (__old).wrapping_add(1); score = __nv; __old };
                    }
                }
            }
        }
        if ((score) <= ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] not match this driver\n\n\0".as_ptr()) as *const u8), ((b"goodix_check_default_tp\0".as_ptr()) as *const u8), (2285 as i32)) };
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = (0 as i32);
    } // label: out
    kfree(((active_tp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2297
unsafe extern "C" fn goodix_ts_suspend_helper(mut data: *mut core::ffi::c_void) -> i32 {
    let mut core_data: *mut goodix_ts_core = ((data) as *mut goodix_ts_core);
    if (((!(!(core_data).is_null()))) || ((!((*(core_data)).ready)))) {
        return (0 as i32);
    }
    return goodix_ts_suspend(core_data);
}

// source line 2307
unsafe extern "C" fn goodix_ts_resume_helper(mut data: *mut core::ffi::c_void) -> i32 {
    let mut core_data: *mut goodix_ts_core = ((data) as *mut goodix_ts_core);
    if (((!(!(core_data).is_null()))) || ((!((*(core_data)).ready)))) {
        return (0 as i32);
    }
    return goodix_ts_resume(core_data);
}

// source line 2317
unsafe extern "C" fn goodix_ts_enable_touch_irq(mut data: *mut core::ffi::c_void, mut enable: bool) -> i32 {
    let mut core_data: *mut goodix_ts_core = ((data) as *mut goodix_ts_core);
    let mut hw_ops: *mut goodix_ts_hw_ops = (*(core_data)).hw_ops;
    (((*(hw_ops)).irq_enable).unwrap_unchecked())(core_data, enable);
    return (0 as i32);
}

// source line 2326
unsafe extern "C" fn goodix_ts_pre_la_tui_enable(mut data: *mut core::ffi::c_void) -> i32 {
    let mut core_data: *mut goodix_ts_core = ((data) as *mut goodix_ts_core);
    let mut ts_esd: *mut goodix_ts_esd = (((&raw mut (*(core_data)).ts_esd)) as *mut goodix_ts_esd);
    mutex_lock((((&raw mut (*(core_data)).tui_transition_lock)) as *mut mutex));
    atomic_set((((&raw mut (*(ts_esd)).esd_on)) as *mut atomic_t), (0 as i32));
    return (0 as i32);
}

// source line 2337
unsafe extern "C" fn goodix_ts_post_la_tui_enable(mut data: *mut core::ffi::c_void) -> i32 {
    let mut core_data: *mut goodix_ts_core = ((data) as *mut goodix_ts_core);
    goodix_ts_release_connects(core_data);
    mutex_unlock((((&raw mut (*(core_data)).tui_transition_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 2346
unsafe extern "C" fn goodix_ts_post_la_tui_disable(mut data: *mut core::ffi::c_void) -> i32 {
    let mut core_data: *mut goodix_ts_core = ((data) as *mut goodix_ts_core);
    let mut ts_esd: *mut goodix_ts_esd = (((&raw mut (*(core_data)).ts_esd)) as *mut goodix_ts_esd);
    atomic_set((((&raw mut (*(ts_esd)).esd_on)) as *mut atomic_t), (1 as i32));
    return (0 as i32);
}

// source line 2355
unsafe extern "C" fn goodix_ts_post_le_tui_enable(mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cd: *mut goodix_ts_core = ((data) as *mut goodix_ts_core);
    let mut hw_ops: *mut goodix_ts_hw_ops = (*(cd)).hw_ops;
    ret = (((*(hw_ops)).read_version).unwrap_unchecked())(cd, (((&raw mut (*(cd)).fw_version)) as *mut goodix_fw_version));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] invalid fw version, abort\n\0".as_ptr()) as *const u8), ((b"goodix_ts_post_le_tui_enable\0".as_ptr()) as *const u8), (2363 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = (((*(hw_ops)).get_ic_info).unwrap_unchecked())(cd, (((&raw mut (*(cd)).ic_info)) as *mut goodix_ic_info));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] invalid ic info, abort\n\0".as_ptr()) as *const u8), ((b"goodix_ts_post_le_tui_enable\0".as_ptr()) as *const u8), (2368 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2374
unsafe extern "C" fn goodix_ts_post_le_tui_disable(mut data: *mut core::ffi::c_void) -> i32 {
    let mut core_data: *mut goodix_ts_core = ((data) as *mut goodix_ts_core);
    goodix_ts_release_connects(core_data);
    return (0 as i32);
}

// source line 2382
unsafe extern "C" fn goodix_ts_get_irq_num(mut data: *mut core::ffi::c_void) -> i32 {
    let mut core_data: *mut goodix_ts_core = ((data) as *mut goodix_ts_core);
    return (*(core_data)).irq;
}

// source line 2389
unsafe extern "C" fn goodix_irq_handler(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut core_data: *mut goodix_ts_core = ((data) as *mut goodix_ts_core);
    if (!((mutex_trylock((((&raw mut (*(core_data)).tui_transition_lock)) as *mut mutex))) != 0)) {
        return (((1 as i32)) as u32);
    }
    goodix_ts_threadirq_func(irq, data);
    mutex_unlock((((&raw mut (*(core_data)).tui_transition_lock)) as *mut mutex));
    return (((1 as i32)) as u32);
}

// source line 2402
unsafe extern "C" fn goodix_ts_fill_qts_vendor_data(mut qts_vendor_data: *mut qts_vendor_data, mut core_data: *mut goodix_ts_core) {
    let mut bus_interface: *mut goodix_bus_interface = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_bus_interface);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut touch_type: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut rc: i32 = (0 as i32);
    bus_interface = (*(core_data)).bus;
    node = (*((*(bus_interface)).dev)).of_node;
    rc = of_property_read_string(((node) as *const device_node), ((b"goodix,touch-type\0".as_ptr()) as *const u8), (((&raw mut (touch_type))) as *mut *const u8));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] No touch type\n\n\0".as_ptr()) as *const u8), ((b"goodix_ts_fill_qts_vendor_data\0".as_ptr()) as *const u8), (2415 as i32)) };
        return;
    }
    if (!((strcmp(touch_type, ((b"primary\0".as_ptr()) as *const u8))) != 0)) {
        (*(qts_vendor_data)).client_type = (0 as u32);
    } else {
        (*(qts_vendor_data)).client_type = (((1 as i32)) as u32);
    }
    match (((*(bus_interface)).bus_type) as i128) {
        0 => '__kf_sw_1: {
            (*(qts_vendor_data)).client = { {
}
((((((((*(bus_interface)).dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_client) };
            (*(qts_vendor_data)).spi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spi_device);
            (*(qts_vendor_data)).bus_type = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(qts_vendor_data)).client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client);
            (*(qts_vendor_data)).spi = { {
}
((((((((*(bus_interface)).dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut spi_device) };
            (*(qts_vendor_data)).bus_type = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Invalid bus type :%d\n\n\0".as_ptr()) as *const u8), ((b"goodix_ts_fill_qts_vendor_data\0".as_ptr()) as *const u8), (2439 as i32), (*(bus_interface)).bus_type) };
            break '__kf_sw_1;
        },
    }
    (*(qts_vendor_data)).vendor_data = ((core_data) as *mut core::ffi::c_void);
    (*(qts_vendor_data)).schedule_suspend = ((0 as i32)) != 0;
    (*(qts_vendor_data)).schedule_resume = ((0 as i32)) != 0;
    ((*(qts_vendor_data)).qts_vendor_ops).suspend = Some(goodix_ts_suspend_helper);
    ((*(qts_vendor_data)).qts_vendor_ops).resume = Some(goodix_ts_resume_helper);
    ((*(qts_vendor_data)).qts_vendor_ops).enable_touch_irq = Some(goodix_ts_enable_touch_irq);
    ((*(qts_vendor_data)).qts_vendor_ops).get_irq_num = Some(goodix_ts_get_irq_num);
    ((*(qts_vendor_data)).qts_vendor_ops).pre_la_tui_enable = Some(goodix_ts_pre_la_tui_enable);
    ((*(qts_vendor_data)).qts_vendor_ops).post_la_tui_enable = Some(goodix_ts_post_la_tui_enable);
    ((*(qts_vendor_data)).qts_vendor_ops).pre_la_tui_disable = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>::None);
    ((*(qts_vendor_data)).qts_vendor_ops).post_la_tui_disable = Some(goodix_ts_post_la_tui_disable);
    ((*(qts_vendor_data)).qts_vendor_ops).pre_le_tui_enable = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>::None);
    ((*(qts_vendor_data)).qts_vendor_ops).post_le_tui_enable = Some(goodix_ts_post_le_tui_enable);
    ((*(qts_vendor_data)).qts_vendor_ops).pre_le_tui_disable = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>::None);
    ((*(qts_vendor_data)).qts_vendor_ops).post_le_tui_disable = Some(goodix_ts_post_le_tui_disable);
    ((*(qts_vendor_data)).qts_vendor_ops).irq_handler = Some(goodix_irq_handler);
}

// source line 2465
unsafe extern "C" fn goodix_ts_probe(mut pdev: *mut platform_device) -> i32 {
    let mut core_data: *mut goodix_ts_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ts_core);
    let mut bus_interface: *mut goodix_bus_interface = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_bus_interface);
    let mut ret: i32 = 0 as i32;
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut qts_en: bool = false;
    let mut qts_vendor_data: qts_vendor_data = core::mem::zeroed::<qts_vendor_data>();
    let mut is_primary: bool = false;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err_out: {
        core_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ts_core);
        qts_en = ((0 as i32)) != 0;
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] goodix_ts_probe IN\n\0".as_ptr()) as *const u8), ((b"goodix_ts_probe\0".as_ptr()) as *const u8), (2475 as i32)) };
        if (!((core_module_prob_sate) != 0)) {
            __mutex_init((((&raw mut (goodix_later_init_tmutex))) as *mut mutex), ((b"&goodix_later_init_tmutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        bus_interface = ((((*(pdev)).dev).platform_data) as *mut goodix_bus_interface);
        if (!(!(bus_interface).is_null())) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Invalid touch device\n\0".as_ptr()) as *const u8), ((b"goodix_ts_probe\0".as_ptr()) as *const u8), (2482 as i32)) };
            core_module_prob_sate = ((-1i128) as i32);
            return ((19 as i32)).wrapping_neg();
        }
        node = (*((*(bus_interface)).dev)).of_node;
        is_primary = ((if ((goodix_get_touch_type(node)) == ((0 as i32))) { (1 as i32) } else { (0 as i32) })) != 0;
        ret = goodix_check_dt(node);
        if ((ret) == (((517 as i32)).wrapping_neg())) {
            return ret;
        }
        if (ret) != 0 {
            if (!((goodix_check_default_tp(node, ((b"qcom,touch-active\0".as_ptr()) as *const u8))) != 0)) {
                ret = ((517 as i32)).wrapping_neg();
            } else {
                ret = ((19 as i32)).wrapping_neg();
            }
            return ret;
        }
        core_data = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (1112u64), (3264 as u32))) as *mut goodix_ts_core);
        if (!(!(core_data).is_null())) {
            core_module_prob_sate = ((-1i128) as i32);
            return ((12 as i32)).wrapping_neg();
        }
        (*(core_data)).bus = bus_interface;
        if ((((1 as i32)) != 0) && (!((*((*(bus_interface)).dev)).of_node).is_null())) {
            ret = goodix_parse_dt(node, (((&raw mut (*(core_data)).board_data)) as *mut goodix_ts_board_data));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed parse device info form dts, %d\n\0".as_ptr()) as *const u8), ((b"goodix_ts_probe\0".as_ptr()) as *const u8), (2517 as i32), ret) };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_err_out;
            }
            of_property_read_string(((node) as *const device_node), ((b"qcom,touch-environment\0".as_ptr()) as *const u8), (((&raw mut (*(core_data)).touch_environment)) as *mut *const u8));
        } else {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] no valid device tree node found\n\0".as_ptr()) as *const u8), ((b"goodix_ts_probe\0".as_ptr()) as *const u8), (2526 as i32)) };
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_err_out;
        }
        (*(core_data)).hw_ops = goodix_get_hw_ops();
        if (!(!((*(core_data)).hw_ops).is_null())) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] hw ops is NULL\n\0".as_ptr()) as *const u8), ((b"goodix_ts_probe\0".as_ptr()) as *const u8), (2533 as i32)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err_out;
        }
        if is_primary {
            goodix_core_module_init();
        }
        (*(core_data)).pdev = pdev;
        platform_set_drvdata(pdev, ((core_data) as *mut core::ffi::c_void));
        ret = goodix_ts_gpio_setup(core_data);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed init gpio\n\0".as_ptr()) as *const u8), ((b"goodix_ts_probe\0".as_ptr()) as *const u8), (2550 as i32)) };
            break '__lbl_err_out;
        }
        ret = goodix_ts_power_init(core_data);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed init power\n\0".as_ptr()) as *const u8), ((b"goodix_ts_probe\0".as_ptr()) as *const u8), (2556 as i32)) };
            break '__lbl_err_out;
        }
        ret = goodix_ts_power_on(core_data);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed power on\n\0".as_ptr()) as *const u8), ((b"goodix_ts_probe\0".as_ptr()) as *const u8), (2562 as i32)) };
            break '__lbl_err_out;
        }
        qts_en = of_property_read_bool(((node) as *const device_node), ((b"goodix,qts_en\0".as_ptr()) as *const u8));
        if qts_en {
            {
                __mutex_init((((&raw mut (*(core_data)).tui_transition_lock)) as *mut mutex), ((b"&core_data->tui_transition_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
            }
            goodix_ts_fill_qts_vendor_data((((&raw mut (qts_vendor_data))) as *mut qts_vendor_data), core_data);
            ret = qts_client_register((((&raw mut (qts_vendor_data))) as *mut qts_vendor_data));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013qts client register failed, rc %d\n\0".as_ptr()) as *const u8), ret) };
                break '__lbl_err_out;
            }
            (*(core_data)).qts_en = qts_en;
        }
        ((*(core_data)).ts_notifier).notifier_call = Some(goodix_generic_noti_callback);
        goodix_ts_register_notifier((((&raw mut (*(core_data)).ts_notifier)) as *mut notifier_block));
        if is_primary {
            goodix_tools_init();
        }
        (*(core_data)).init_stage = (2 as i32);
        (goodix_modules).core_data = core_data;
        core_module_prob_sate = (1 as i32);
        (*(core_data)).ready = ((1 as i32)) != 0;
        goodix_start_later_init(core_data);
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] goodix_ts_core probe success\n\0".as_ptr()) as *const u8), ((b"goodix_ts_probe\0".as_ptr()) as *const u8), (2599 as i32)) };
        return (0 as i32);
    } // label: err_out
    devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((core_data) as *const core::ffi::c_void));
    core_module_prob_sate = ((-1i128) as i32);
    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] goodix_ts_core failed, ret:%d\n\0".as_ptr()) as *const u8), ((b"goodix_ts_probe\0".as_ptr()) as *const u8), (2605 as i32), ret) };
    return ret;
    0 as i32
}

// source line 2610
unsafe extern "C" fn goodix_ts_remove(mut pdev: *mut platform_device) {
    let mut core_data: *mut goodix_ts_core = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut goodix_ts_core);
    let mut hw_ops: *mut goodix_ts_hw_ops = (*(core_data)).hw_ops;
    let mut ts_esd: *mut goodix_ts_esd = (((&raw mut (*(core_data)).ts_esd)) as *mut goodix_ts_esd);
    goodix_ts_unregister_notifier((((&raw mut (*(core_data)).ts_notifier)) as *mut notifier_block));
    goodix_tools_exit();
    if (((*(core_data)).init_stage) >= ((3 as i32))) {
        inspect_module_exit();
        (((*(hw_ops)).irq_enable).unwrap_unchecked())(core_data, ((0 as i32)) != 0);
        if !((*(core_data)).notifier_cookie).is_null() {
            panel_event_notifier_unregister((*(core_data)).notifier_cookie);
        }
        core_module_prob_sate = ((-2i128) as i32);
        if (atomic_read((((((&raw mut ((*(core_data)).ts_esd).esd_on)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            goodix_ts_esd_off(core_data);
        }
        goodix_ts_unregister_notifier((((&raw mut (*(ts_esd)).esd_notifier)) as *mut notifier_block));
        goodix_fw_update_uninit();
        goodix_ts_input_dev_remove(core_data);
        goodix_ts_pen_dev_remove(core_data);
        goodix_ts_sysfs_exit(core_data);
        goodix_ts_procfs_exit(core_data);
        goodix_ts_power_off(core_data);
    }
}

// source line 2682
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn goodix_ts_core_init() -> i32 {
    let mut ret: i32 = (0 as i32);
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Core layer init:%s\n\0".as_ptr()) as *const u8), ((b"goodix_ts_core_init\0".as_ptr()) as *const u8), (2686 as i32), ((b"v1.2.4\0".as_ptr()) as *mut u8)) };
    ret = goodix_spi_bus_init();
    { let __old = ret; let __nv = (__old | (goodix_i2c_bus_init())); ret = __nv; __nv };
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed add bus driver\n\0".as_ptr()) as *const u8), ((b"goodix_ts_core_init\0".as_ptr()) as *const u8), (2691 as i32)) };
        return ret;
    }
    return __platform_driver_register((((&raw mut (goodix_ts_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"goodix_ts\0".as_ptr()) as *const u8));
}

// source line 2697
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn goodix_ts_core_exit() {
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Core layer exit\n\0".as_ptr()) as *const u8), ((b"goodix_ts_core_exit\0".as_ptr()) as *const u8), (2699 as i32)) };
    platform_driver_unregister((((&raw mut (goodix_ts_driver))) as *mut platform_driver));
    goodix_spi_bus_exit();
    goodix_i2c_bus_exit();
}

