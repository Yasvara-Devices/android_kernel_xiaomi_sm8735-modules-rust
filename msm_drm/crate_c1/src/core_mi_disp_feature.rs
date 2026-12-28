// ===========================================================================
// LAYER 1: Module Core Logic — mi_disp_feature
// Source: qcom/opensource/display-drivers/msm/mi_disp/mi_disp_feature.c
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
    #[unsafe(no_mangle)]
    pub static mut g_disp_feature: *mut disp_feature = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_feature);
    pub static disp_feature_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(mi_disp_open);
__init.release = Some(mi_disp_release);
__init.unlocked_ioctl = Some(mi_disp_ioctl);
__init.poll = Some(mi_disp_poll);
__init.read = Some(mi_disp_read);
__init } };
}
pub use __globals::g_disp_feature;
use __globals::disp_feature_fops;

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_get_disp_feature() -> *mut disp_feature {
    let mut ret: i32 = (0 as i32);
    if (!(!(g_disp_feature).is_null())) {
        ret = mi_disp_feature_init();
        if ((ret) < ((0 as i32))) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_feature);
        }
    }
    return g_disp_feature;
}

// source line 52
unsafe extern "C" fn mi_disp_feature_thread_create(mut df: *mut disp_feature, mut disp_id: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    if (((!(!(df).is_null()))) || ((!((is_support_disp_id(((disp_id) as u32))) != 0)))) {
        { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_thread_create\0".as_ptr()) as *const u8), (58 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    dd_ptr = (((((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))) as *mut disp_display);
    (*(dd_ptr)).worker = kthread_create_worker_on_node((0 as u32), ((1 as i32)).wrapping_neg(), ((b"disp_feature:%d\0".as_ptr()) as *mut u8), disp_id);
    if __kforge_is_err((((*(dd_ptr)).worker) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] failed to create disp_feature:%d kthread\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_thread_create\0".as_ptr()) as *const u8), (67 as i32), disp_id) };
        return ((__kforge_ptr_err((((*(dd_ptr)).worker) as *const core::ffi::c_void))) as i32);
    }
    sched_set_fifo((*((*(dd_ptr)).worker)).task);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (*(dd_ptr)).pending_wq)) as *mut wait_queue_head), ((b"&dd_ptr->pending_wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    atomic_set((((&raw mut (*(dd_ptr)).pending_doze_cnt)) as *mut atomic_t), (0 as i32));
    (0 as i32);
    return ret;
}

// source line 81
unsafe extern "C" fn mi_disp_feature_thread_destroy(mut df: *mut disp_feature, mut disp_id: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    if (((!(!(df).is_null()))) || ((!((is_support_disp_id(((disp_id) as u32))) != 0)))) {
        { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_thread_destroy\0".as_ptr()) as *const u8), (87 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    dd_ptr = (((((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))) as *mut disp_display);
    if !((*(dd_ptr)).worker).is_null() {
        kthread_destroy_worker((*(dd_ptr)).worker);
    }
    (0 as i32);
    return ret;
}

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_feature_attach_display(mut display: *mut core::ffi::c_void, mut disp_id: i32, mut intf_type: i32) -> i32 {
    let mut df: *mut disp_feature = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_feature);
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut ret: i32 = 0 as i32;
    '__lbl_err_exit: {
        '__lbl_err_dev: {
            '__lbl_err_sysfs: {
                '__lbl_err_feature_thread: {
                    '__lbl_err_fod_thread: {
                        '__lbl_err_procfs: {
                            df = mi_get_disp_feature();
                            dd_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
                            ret = (0 as i32);
                            if (!(!(df).is_null())) {
                                { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] mi_get_disp_feature failed\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_attach_display\0".as_ptr()) as *const u8), (108 as i32)) };
                                return ((19 as i32)).wrapping_neg();
                            }
                            if (!(!(display).is_null())) {
                                { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] invalid display param\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_attach_display\0".as_ptr()) as *const u8), (113 as i32)) };
                                return ((22 as i32)).wrapping_neg();
                            }
                            if (((!((is_support_disp_id(((disp_id) as u32))) != 0))) || ((!(is_support_disp_intf_type(intf_type))))) {
                                { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] unknown disp_id(%d) or intf_type(%d) params\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_attach_display\0".as_ptr()) as *const u8), (120 as i32), disp_id, intf_type) };
                                return ((22 as i32)).wrapping_neg();
                            }
                            dd_ptr = (((((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))) as *mut disp_display);
                            (*(dd_ptr)).display = display;
                            (*(dd_ptr)).disp_id = disp_id;
                            (*(dd_ptr)).intf_type = intf_type;
                            (*(dd_ptr)).dev = device_create((((*(df)).class) as *const class), (*(df)).pdev, (0 as u32), ((dd_ptr) as *mut core::ffi::c_void), ((b"disp-%s-%d\0".as_ptr()) as *const u8), get_disp_intf_type_name(intf_type), disp_id);
                            if __kforge_is_err((((*(dd_ptr)).dev) as *const core::ffi::c_void)) {
                                { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] create device failed for disp-%s-%d\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_attach_display\0".as_ptr()) as *const u8), (135 as i32), get_disp_intf_type_name(intf_type), disp_id) };
                                ret = ((19 as i32)).wrapping_neg();
                                break '__lbl_err_exit;
                            }
                            ret = mi_disp_create_device_attributes((*(dd_ptr)).dev);
                            if ((ret) < ((0 as i32))) {
                                { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] failed to create sysfs attrs\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_attach_display\0".as_ptr()) as *const u8), (142 as i32)) };
                                break '__lbl_err_dev;
                            }
                            ret = mi_disp_feature_thread_create(df, disp_id);
                            if (ret) != 0 {
                                { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] failed to create disp_feature kthread\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_attach_display\0".as_ptr()) as *const u8), (148 as i32)) };
                                break '__lbl_err_sysfs;
                            }
                            ret = mi_disp_lhbm_fod_thread_create(df, disp_id);
                            if (ret) != 0 {
                                { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] failed to create fod_thread kthread\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_attach_display\0".as_ptr()) as *const u8), (154 as i32)) };
                                break '__lbl_err_feature_thread;
                            }
                            ret = mi_disp_procfs_init(((dd_ptr) as *mut core::ffi::c_void), disp_id);
                            if (ret) != 0 {
                                { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] failed to create procfs entry\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_attach_display\0".as_ptr()) as *const u8), (160 as i32)) };
                                break '__lbl_err_fod_thread;
                            }
                            ret = mi_disp_debugfs_init(((dd_ptr) as *mut core::ffi::c_void), disp_id);
                            if (ret) != 0 {
                                { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] failed to create debugfs entry\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_attach_display\0".as_ptr()) as *const u8), (166 as i32)) };
                                break '__lbl_err_procfs;
                            }
                            (0 as i32);
                            return (0 as i32);
                        } // label: err_procfs
                        mi_disp_procfs_deinit(((dd_ptr) as *mut core::ffi::c_void), disp_id);
                    } // label: err_fod_thread
                    mi_disp_lhbm_fod_thread_destroy(df, disp_id);
                } // label: err_feature_thread
                mi_disp_feature_thread_destroy(df, disp_id);
            } // label: err_sysfs
            mi_disp_remove_device_attributes((*(dd_ptr)).dev);
        } // label: err_dev
        device_unregister((*(dd_ptr)).dev);
        (*(dd_ptr)).dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    } // label: err_exit
    return ret;
    0 as i32
}

// source line 191
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_feature_detach_display(mut display: *mut core::ffi::c_void, mut disp_id: i32, mut intf_type: i32) -> i32 {
    let mut df: *mut disp_feature = mi_get_disp_feature();
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut ret: i32 = (0 as i32);
    if (!(!(df).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (!(!(display).is_null())) {
        { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] invalid display param\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_detach_display\0".as_ptr()) as *const u8), (202 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!((is_support_disp_id(((disp_id) as u32))) != 0))) || ((!(is_support_disp_intf_type(intf_type))))) {
        { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] unknown disp_id(%d) or intf_type(%d) params\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_detach_display\0".as_ptr()) as *const u8), (209 as i32), disp_id, intf_type) };
        return ((22 as i32)).wrapping_neg();
    }
    dd_ptr = (((((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))) as *mut disp_display);
    if (((*(dd_ptr)).display) != (display)) {
        { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] please check display param\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_detach_display\0".as_ptr()) as *const u8), (216 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = mi_disp_debugfs_deinit(((dd_ptr) as *mut core::ffi::c_void), disp_id);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] failed to remove debugfs entry\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_detach_display\0".as_ptr()) as *const u8), (222 as i32)) };
    }
    ret = mi_disp_procfs_deinit(((dd_ptr) as *mut core::ffi::c_void), disp_id);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] failed to remove procfs entry\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_detach_display\0".as_ptr()) as *const u8), (226 as i32)) };
    }
    ret = mi_disp_lhbm_fod_thread_destroy(df, disp_id);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] failed to destroy disp_fod kthread\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_detach_display\0".as_ptr()) as *const u8), (230 as i32)) };
    }
    ret = mi_disp_feature_thread_destroy(df, disp_id);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] failed to destroy disp_feature kthread\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_detach_display\0".as_ptr()) as *const u8), (234 as i32)) };
    }
    mi_disp_remove_device_attributes((*(dd_ptr)).dev);
    device_unregister((*(dd_ptr)).dev);
    (*(dd_ptr)).dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    (*(dd_ptr)).display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(dd_ptr)).intf_type = (3 as i32);
    (0 as i32);
    return ret;
}

// source line 251
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_feature_event_notify(mut event: *mut disp_event, mut payload: *mut u8) {
    let mut df: *mut disp_feature = mi_get_disp_feature();
    let mut client: *mut disp_feature_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_feature_client);
    let mut flags: u64 = 0 as u64;
    let mut notify: *mut disp_pending_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_pending_event);
    let mut len: i32 = (0 as i32);
    if (((((((!(!(df).is_null()))) || ((!(!(event).is_null()))))) || ((!(((*(event)).length) != 0))))) || ((!(!(payload).is_null())))) {
        { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] dev %pK, event %pK disp_id %d len %d payload %pK\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_event_notify\0".as_ptr()) as *const u8), (262 as i32), df, event, (if !(event).is_null() { (*(event)).disp_id } else { ((1 as i32)).wrapping_neg() }), (if !(event).is_null() { (*(event)).length } else { ((((1 as i32)).wrapping_neg()) as u32) }), payload) };
        return;
    }
    if (((!((is_support_disp_id((((*(event)).disp_id) as u32))) != 0))) || ((!((is_support_disp_event_type((*(event)).r#type)) != 0)))) {
        { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] invalid display id(%d) or event type(%d)!\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_event_notify\0".as_ptr()) as *const u8), (269 as i32), (*(event)).disp_id, (*(event)).r#type) };
        return;
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(df)).client_spinlock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        client = { {
}
((((((((*((((&raw mut (*(df)).client_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut disp_feature_client) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut disp_feature_client = { {
}
(((((((((*(client)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut disp_feature_client) }; client = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(client)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(df)).client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!((((generic_test_bit((((*(event)).r#type) as u64), (((((&raw mut ((*((((&raw mut (*(client)).disp)) as *mut disp_display_client)).wrapping_offset(((*(event)).disp_id) as isize))).evbit)) as *mut u64)) as *const u64))) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            len = (((((32u64)).wrapping_add((((*(event)).length) as u64)))) as i32);
            if (((*(client)).event_space) < (((len) as u32))) {
                (0 as i32);
                continue '__kf_loop_1;
            }
            notify = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((len) as u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((len) as u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut disp_pending_event);
            if (!(!(notify).is_null())) {
                continue '__kf_loop_1;
            }
            (*(notify)).offset = (0 as i32);
            (((*(notify)).event).base).disp_id = (*(event)).disp_id;
            (((*(notify)).event).base).r#type = (*(event)).r#type;
            (((*(notify)).event).base).length = (((((12u64)).wrapping_add((((*(event)).length) as u64)))) as u32);
            memcpy((((((&raw mut ((*(notify)).event).data)) as *mut u8)) as *mut core::ffi::c_void), ((payload) as *const core::ffi::c_void), (((*(event)).length) as u64));
            { let __lp = ((&raw mut (*(client)).event_space)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((((*(notify)).event).base).length); *__lp = __nv; __nv };
            list_add_tail((((&raw mut (*(notify)).link)) as *mut list_head), (((&raw mut (*(client)).event_list)) as *mut list_head));
            (0 as i32);
            (0 as i32);
            __wake_up((((&raw mut (*(client)).event_wait)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(df)).client_spinlock)) as *mut spinlock), flags);
}

// source line 311
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_feature_event_notify_by_type(mut disp_id: i32, mut r#type: u32, mut len: u32, mut val: u64) -> i32 {
    let mut event: disp_event = core::mem::zeroed::<disp_event>();
    if (((!((is_support_disp_id(((disp_id) as u32))) != 0))) || ((!((is_support_disp_event_type(r#type)) != 0)))) {
        { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] invalid display id(%d) or event type(%d)!\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_event_notify_by_type\0".as_ptr()) as *const u8), (318 as i32), disp_id, r#type) };
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (event))) as *mut disp_event)) as *mut core::ffi::c_void), (0 as i32), (12u64));
    (event).disp_id = disp_id;
    (event).r#type = r#type;
    (event).length = len;
    mi_disp_feature_event_notify((((&raw mut (event))) as *mut disp_event), (((((&raw mut (val))) as *mut u64)) as *mut u8));
    return (0 as i32);
}

// source line 331
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_feature_sysfs_notify(mut disp_id: i32, mut sysfs_node: i32) {
    let mut df: *mut disp_feature = mi_get_disp_feature();
    if (!(!(df).is_null())) {
        return;
    }
    if (((is_support_disp_id(((disp_id) as u32))) != 0) && ((((is_support_disp_sysfs_node(sysfs_node)) as i32)) != 0)) {
        sysfs_notify((((&raw mut (*(((*((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))).dev)).kobj)) as *mut kobject), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), get_disp_sysfs_node_name(sysfs_node));
    } else {
        { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] invalid display id(%d) or sysfs_node(%d)!\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_sysfs_notify\0".as_ptr()) as *const u8), (344 as i32), disp_id, sysfs_node) };
    }
}

// source line 363
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_feature_init() -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut df: *mut disp_feature = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_feature);
    let mut disp_core: *mut disp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_core);
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err_core_deinit: {
        '__lbl_err_alloc_mem: {
            '__lbl_err_cdev_register: {
                ret = (0 as i32);
                df = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_feature);
                disp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_core);
                ret = mi_disp_core_init();
                if ((ret) < ((0 as i32))) {
                    return ((19 as i32)).wrapping_neg();
                }
                mi_disp_log_init();
                disp_core = mi_get_disp_core();
                if (!(!(disp_core).is_null())) {
                    return ((19 as i32)).wrapping_neg();
                }
                if !(g_disp_feature).is_null() {
                    (0 as i32);
                    return (0 as i32);
                }
                df = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((296u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((296u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut disp_feature);
                if (!(!(df).is_null())) {
                    { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] can not allocate Buffer\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_init\0".as_ptr()) as *const u8), (387 as i32)) };
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_err_core_deinit;
                }
                ret = mi_disp_cdev_register(((b"disp_feature\0".as_ptr()) as *const u8), (((&raw const (disp_feature_fops))) as *const file_operations), (((&raw mut (*(df)).cdev)) as *mut *mut cdev));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] cdev register failed for %s\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_init\0".as_ptr()) as *const u8), (396 as i32), ((b"disp_feature\0".as_ptr()) as *mut u8)) };
                    break '__lbl_err_alloc_mem;
                }
                (*(df)).dev_id = (*((*(df)).cdev)).dev;
                (*(df)).class = (*(disp_core)).class;
                (*(df)).pdev = device_create((((*(df)).class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), (*(df)).dev_id, ((df) as *mut core::ffi::c_void), ((b"disp_feature\0".as_ptr()) as *const u8));
                if __kforge_is_err((((*(df)).pdev) as *const core::ffi::c_void)) {
                    { {
}
_printk(((b"\x013mi_disp_feature:[%s:%d] create device failed for %s\n\0".as_ptr()) as *const u8), ((b"mi_disp_feature_init\0".as_ptr()) as *const u8), (406 as i32), ((b"disp_feature\0".as_ptr()) as *mut u8)) };
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_err_cdev_register;
                }
                (*(df)).version = (((256 as i32)) as u32);
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
                        ((*((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((i) as isize))).dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
                        ((*((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((i) as isize))).display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                        ((*((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((i) as isize))).disp_id = (2 as i32);
                        ((*((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((i) as isize))).intf_type = (3 as i32);
                        {
                            __mutex_init((((&raw mut ((*((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((i) as isize))).mutex_lock)) as *mut mutex), ((b"&df->d_display[i].mutex_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                        }
                    }
                }
                INIT_LIST_HEAD((((&raw mut (*(df)).client_list)) as *mut list_head));
                {
                    spinlock_check((((&raw mut (*(df)).client_spinlock)) as *mut spinlock));
                    (*((((&raw mut (*(df)).client_spinlock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                }
                g_disp_feature = df;
                (0 as i32);
                return (0 as i32);
            } // label: err_cdev_register
            mi_disp_cdev_unregister((*(df)).cdev);
        } // label: err_alloc_mem
        kfree(((df) as *const core::ffi::c_void));
    } // label: err_core_deinit
    mi_disp_core_deinit();
    return ret;
    0 as i32
}

// source line 437
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_feature_deinit() {
    if (!(!(g_disp_feature).is_null())) {
        return;
    }
    device_destroy((((*(g_disp_feature)).class) as *const class), (*(g_disp_feature)).dev_id);
    mi_disp_cdev_unregister((*(g_disp_feature)).cdev);
    kfree(((g_disp_feature) as *const core::ffi::c_void));
    g_disp_feature = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_feature);
    mi_disp_log_deinit();
    mi_disp_core_deinit();
}

