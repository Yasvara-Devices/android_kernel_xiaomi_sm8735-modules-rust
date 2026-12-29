// ===========================================================================
// LAYER 1: Module Core Logic — mi_disp_file
// Source: qcom/opensource/display-drivers/msm/mi_disp/mi_disp_file.c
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
    pub static disp_ioctls: [disp_ioctl_desc; 17] = unsafe { { let mut __init: [disp_ioctl_desc; 17] = core::mem::zeroed();
__init[0].cmd = (((2148287488 as u64)) as u32);
__init[0].func = Some(mi_disp_ioctl_get_version);
__init[0].name = ((b"MI_DISP_IOCTL_VERSION\0".as_ptr()) as *const u8);
__init[1].cmd = (((3224388609 as u64)) as u32);
__init[1].func = Some(mi_disp_ioctl_set_feature);
__init[1].name = ((b"MI_DISP_IOCTL_SET_FEATURE\0".as_ptr()) as *const u8);
__init[2].cmd = (((1074545666 as u64)) as u32);
__init[2].func = Some(mi_disp_ioctl_set_doze_brightness);
__init[2].name = ((b"MI_DISP_IOCTL_SET_DOZE_BRIGHTNESS\0".as_ptr()) as *const u8);
__init[3].cmd = (((2148287491 as u64)) as u32);
__init[3].func = Some(mi_disp_ioctl_get_doze_brightness);
__init[3].name = ((b"MI_DISP_IOCTL_GET_DOZE_BRIGHTNESS\0".as_ptr()) as *const u8);
__init[4].cmd = (((3222815748 as u64)) as u32);
__init[4].func = Some(mi_disp_ioctl_get_panel_info);
__init[4].name = ((b"MI_DISP_IOCTL_GET_PANEL_INFO\0".as_ptr()) as *const u8);
__init[5].cmd = (((3222815749 as u64)) as u32);
__init[5].func = Some(mi_disp_ioctl_get_wp_info);
__init[5].name = ((b"MI_DISP_IOCTL_GET_WP_INFO\0".as_ptr()) as *const u8);
__init[6].cmd = (((2149336070 as u64)) as u32);
__init[6].func = Some(mi_disp_ioctl_get_fps);
__init[6].name = ((b"MI_DISP_IOCTL_GET_FPS\0".as_ptr()) as *const u8);
__init[7].cmd = (((1074545671 as u64)) as u32);
__init[7].func = Some(mi_disp_ioctl_register_event);
__init[7].name = ((b"MI_DISP_IOCTL_REGISTER_EVENT\0".as_ptr()) as *const u8);
__init[8].cmd = (((1074545672 as u64)) as u32);
__init[8].func = Some(mi_disp_ioctl_deregister_event);
__init[8].name = ((b"MI_DISP_IOCTL_DEREGISTER_EVENT\0".as_ptr()) as *const u8);
__init[9].cmd = (((1076380681 as u64)) as u32);
__init[9].func = Some(mi_disp_ioctl_write_dsi_cmd);
__init[9].name = ((b"MI_DISP_IOCTL_WRITE_DSI_CMD\0".as_ptr()) as *const u8);
__init[10].cmd = (((3223864330 as u64)) as u32);
__init[10].func = Some(mi_disp_ioctl_read_dsi_cmd);
__init[10].name = ((b"MI_DISP_IOCTL_READ_DSI_CMD\0".as_ptr()) as *const u8);
__init[11].cmd = (((2148549643 as u64)) as u32);
__init[11].func = Some(mi_disp_ioctl_get_brightness);
__init[11].name = ((b"MI_DISP_IOCTL_GET_BRIGHTNESS\0".as_ptr()) as *const u8);
__init[15].cmd = (((3224388623 as u64)) as u32);
__init[15].func = Some(mi_disp_ioctl_get_feature);
__init[15].name = ((b"MI_DISP_IOCTL_GET_FEATURE\0".as_ptr()) as *const u8);
__init[14].cmd = (((1074545678 as u64)) as u32);
__init[14].func = Some(mi_disp_ioctl_set_local_hbm);
__init[14].name = ((b"MI_DISP_IOCTL_SET_LOCAL_HBM\0".as_ptr()) as *const u8);
__init[13].cmd = (((3224388621 as u64)) as u32);
__init[13].func = Some(mi_disp_ioctl_set_count_info);
__init[13].name = ((b"MI_DISP_IOCTL_SET_COUNT_INFO\0".as_ptr()) as *const u8);
__init[16].cmd = (((3222029328 as u64)) as u32);
__init[16].func = Some(mi_disp_ioctl_set_fp_unlock_state);
__init[16].name = ((b"MI_DISP_IOCTL_SET_FP_UNLOCK_STATE\0".as_ptr()) as *const u8);
__init } };
}
use __globals::disp_ioctls;

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut client: *mut disp_feature_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_feature_client);
    let mut df: *mut disp_feature = mi_get_disp_feature();
    client = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((136u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((136u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut disp_feature_client);
    if (!(!(client).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(client)).df = df;
    INIT_LIST_HEAD((((&raw mut (*(client)).link)) as *mut list_head));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (*(client)).event_wait)) as *mut wait_queue_head), ((b"&client->event_wait\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    memset((((((&raw mut (*(client)).disp)) as *mut disp_display_client)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    INIT_LIST_HEAD((((&raw mut (*(client)).event_list)) as *mut list_head));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(client)).event_lock)) as *mut mutex), ((b"&client->event_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(client)).client_lock)) as *mut mutex), ((b"&client->client_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    (*(client)).event_space = (((4096 as i32)) as u32);
    let mut __disp_flags: u64 = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(df)).client_spinlock)) as *mut spinlock)));
    list_add_tail((((&raw mut (*(client)).link)) as *mut list_head), (((&raw mut (*(df)).client_list)) as *mut list_head));
    spin_unlock_irqrestore((((&raw mut (*(df)).client_spinlock)) as *mut spinlock), __disp_flags);
    (*(file)).private_data = ((client) as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_release(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    let mut client: *mut disp_feature_client = (((*(filp)).private_data) as *mut disp_feature_client);
    let mut df: *mut disp_feature = (*(client)).df;
    let mut e: *mut disp_pending_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_pending_event);
    let mut et: *mut disp_pending_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_pending_event);
    let mut flags: u64 = 0 as u64;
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
    list_del((((&raw mut (*(client)).link)) as *mut list_head));
    {
        { { let __v: *mut disp_pending_event = { {
}
((((((((*((((&raw mut (*(client)).event_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut disp_pending_event) }; e = __v; __v }; { let __v: *mut disp_pending_event = { {
}
(((((((((*(e)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut disp_pending_event) }; et = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut disp_pending_event = et; e = __v; __v }; { let __v: *mut disp_pending_event = { {
}
(((((((((*(et)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut disp_pending_event) }; et = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(e)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(client)).event_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(e)).link)) as *mut list_head));
            kfree(((e) as *const core::ffi::c_void));
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(df)).client_spinlock)) as *mut spinlock), flags);
    kfree(((client) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 85
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_poll(mut filp: *mut file, mut wait: *mut poll_table_struct) -> u32 {
    let mut client: *mut disp_feature_client = (((*(filp)).private_data) as *mut disp_feature_client);
    let mut mask: u32 = (0 as u32);
    poll_wait(filp, (((&raw mut (*(client)).event_wait)) as *mut wait_queue_head), wait);
    if (!((list_empty((((((&raw mut (*(client)).event_list)) as *mut list_head)) as *const list_head))) != 0)) {
        { let __old = mask; let __nv = (__old | ((65 as u32))); mask = __nv; __nv };
    }
    return mask;
}

// source line 98
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_read(mut filp: *mut file, mut buffer: *mut u8, mut count: u64, mut offset: *mut i64) -> i64 {
    let mut client: *mut disp_feature_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_feature_client);
    let mut df: *mut disp_feature = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_feature);
    let mut ret: i32 = 0 as i32;
    let mut e: *mut disp_pending_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_pending_event);
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut length: u32 = 0 as u32;
    let mut copy_length: u32 = 0 as u32;
    let mut partial_read: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                client = (((*(filp)).private_data) as *mut disp_feature_client);
                df = (*(client)).df;
                ret = (0 as i32);
                ret = mutex_lock_interruptible((((&raw mut (*(client)).event_lock)) as *mut mutex));
                if (ret) != 0 {
                    return ((ret) as i64);
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                e = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_pending_event);
                spin_lock_irq((((&raw mut (*(df)).client_spinlock)) as *mut spinlock));
                if (!((list_empty((((((&raw mut (*(client)).event_list)) as *mut list_head)) as *const list_head))) != 0)) {
                    e = { {
}
((((((((*((((&raw mut (*(client)).event_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut disp_pending_event) };
                    { let __lp = ((&raw mut (*(client)).event_space)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(e)).event).base).length); *__lp = __nv; __nv };
                    list_del((((&raw mut (*(e)).link)) as *mut list_head));
                }
                spin_unlock_irq((((&raw mut (*(df)).client_spinlock)) as *mut spinlock));
                if (!(((e) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_pending_event))))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                {
                    if (ret) != 0 {
                        __kforge_lbl = 8; continue '__kforge_sm;
                    }
                    if ((((*(filp)).f_flags) & ((((2048 as i32)) as u32)))) != 0 {
                        ret = ((11 as i32)).wrapping_neg();
                        __kforge_lbl = 8; continue '__kforge_sm;
                    }
                    mutex_unlock((((&raw mut (*(client)).event_lock)) as *mut mutex));
                    ret = { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((!((list_empty((((((&raw mut (*(client)).event_list)) as *mut list_head)) as *const list_head))) != 0)))) {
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
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(client)).event_wait)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (!((list_empty((((((&raw mut (*(client)).event_list)) as *mut list_head)) as *const list_head))) != 0)) {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (!((list_empty((((((&raw mut (*(client)).event_list)) as *mut list_head)) as *const list_head))) != 0)) {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(client)).event_wait)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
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
                    if ((ret) >= ((0 as i32))) {
                        ret = mutex_lock_interruptible((((&raw mut (*(client)).event_lock)) as *mut mutex));
                    }
                    if (ret) != 0 {
                        return ((ret) as i64);
                    }
                }
                __kforge_lbl = 6; continue '__kforge_sm;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_else_1
            2 => {
                length = (((*(e)).event).base).length;
                copy_length = ((length).wrapping_sub((((*(e)).offset) as u32)));
                partial_read = ((0 as i32)) != 0;
                (0 as i32);
                if ((((copy_length) as u64)) > (((count).wrapping_sub(((ret) as u64))))) {
                    copy_length = ((((count).wrapping_sub(((ret) as u64)))) as u32);
                    partial_read = ((1 as i32)) != 0;
                }
                (0 as i32);
                (0 as i32);
                (0 as i32);
                if (copy_to_user((((buffer).wrapping_offset((ret) as isize)) as *mut core::ffi::c_void), ((((((((&raw mut (*(e)).event)) as *mut disp_event_resp)) as *mut u8)).wrapping_offset(((*(e)).offset) as isize)) as *const core::ffi::c_void), ((copy_length) as u64))) != 0 {
                    if ((ret) == ((0 as i32))) {
                        ret = ((14 as i32)).wrapping_neg();
                    }
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                { let __old = ret; let __nv = __old.wrapping_add(((copy_length) as i32)); ret = __nv; __nv };
                if (!(partial_read)) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                { let __lp = ((&raw mut (*(e)).offset)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(((copy_length) as i32)); *__lp = __nv; __nv };
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: put_back_event
            3 => {
                (0 as i32);
                spin_lock_irq((((&raw mut (*(df)).client_spinlock)) as *mut spinlock));
                { let __lp = ((&raw mut (*(client)).event_space)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(length); *__lp = __nv; __nv };
                list_add((((&raw mut (*(e)).link)) as *mut list_head), (((&raw mut (*(client)).event_list)) as *mut list_head));
                spin_unlock_irq((((&raw mut (*(df)).client_spinlock)) as *mut spinlock));
                __wake_up((((&raw mut (*(client)).event_wait)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                __kforge_lbl = 8; continue '__kforge_sm;
                __kforge_lbl = 5; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_if_else_2
            4 => {
                {
                    kfree(((e) as *const core::ffi::c_void));
                }
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_2
            5 => {
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_1
            6 => {
                __kforge_lbl = 7;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            7 => {
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 8;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            8 => {
                mutex_unlock((((&raw mut (*(client)).event_lock)) as *mut mutex));
                return ((ret) as i64);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i64
}

// source line 191
unsafe extern "C" fn mi_disp_ioctl_get_version(mut client: *mut disp_feature_client, mut data: *mut core::ffi::c_void) -> i32 {
    let mut df: *mut disp_feature = (*(client)).df;
    let mut version: *mut disp_version = ((data) as *mut disp_version);
    (*(version)).version = (*(df)).version;
    return (0 as i32);
}

// source line 202
unsafe extern "C" fn mi_disp_set_feature_work_handler(mut work: *mut kthread_work) {
    let mut cur_work: *mut disp_work = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut disp_work) };
    let mut dd_ptr: *mut disp_display = (*(cur_work)).dd_ptr;
    let mut ctl: *mut disp_feature_ctl = (((*(cur_work)).data) as *mut disp_feature_ctl);
    mi_dsi_display_set_disp_param((*(dd_ptr)).display, ctl);
    kfree(((cur_work) as *const core::ffi::c_void));
}

// source line 214
unsafe extern "C" fn mi_disp_set_feature_queue_work(mut dd_ptr: *mut disp_display, mut data: *mut core::ffi::c_void, mut size: u32) -> i32 {
    let mut cur_work: *mut disp_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_work);
    cur_work = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((64u64)).wrapping_add(((size) as u64))), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((64u64)).wrapping_add(((size) as u64))), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut disp_work);
    if (!(!(cur_work).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        memset((((((&raw mut (*(cur_work)).work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(cur_work)).work)) as *mut kthread_work))).node)) as *mut list_head));
        (*((((&raw mut (*(cur_work)).work)) as *mut kthread_work))).func = Some(mi_disp_set_feature_work_handler);
    }
    (*(cur_work)).dd_ptr = dd_ptr;
    (*(cur_work)).wq = (((&raw mut (*(dd_ptr)).pending_wq)) as *mut wait_queue_head);
    (*(cur_work)).data = (((((cur_work) as *mut u8)).wrapping_offset(((64u64)) as isize)) as *mut core::ffi::c_void);
    memcpy((*(cur_work)).data, ((data) as *const core::ffi::c_void), ((size) as u64));
    kthread_queue_work((*(dd_ptr)).worker, (((&raw mut (*(cur_work)).work)) as *mut kthread_work));
    return (0 as i32);
}

// source line 234
unsafe extern "C" fn mi_disp_ioctl_set_feature(mut client: *mut disp_feature_client, mut data: *mut core::ffi::c_void) -> i32 {
    let mut df: *mut disp_feature = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_feature);
    let mut req: *mut disp_feature_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_feature_req);
    let mut disp_id: u32 = 0 as u32;
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut ctl: disp_feature_ctl = core::mem::zeroed::<disp_feature_ctl>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        '__lbl_err_free_tx: {
            '__lbl_err_free_rx: {
                df = (*(client)).df;
                req = ((data) as *mut disp_feature_req);
                disp_id = ((*(req)).base).disp_id;
                dd_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
                ret = (0 as i32);
                ret = mutex_lock_interruptible((((&raw mut (*(client)).client_lock)) as *mut mutex));
                if (ret) != 0 {
                    return ret;
                }
                memset((((((&raw mut (ctl))) as *mut disp_feature_ctl)) as *mut core::ffi::c_void), (0 as i32), (40u64));
                if (is_support_disp_id(disp_id)) != 0 {
                    dd_ptr = (((((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))) as *mut disp_display);
                    if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
                        (ctl).feature_id = (*(req)).feature_id;
                        (ctl).feature_val = (*(req)).feature_val;
                        (0 as i32);
                        if (is_support_disp_feature_id((ctl).feature_id)) != 0 {
                            if ((*(req)).tx_len) != 0 {
                                (ctl).tx_len = (*(req)).tx_len;
                                (ctl).tx_ptr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((ctl).tx_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((ctl).tx_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
                                if (!(!((ctl).tx_ptr).is_null())) {
                                    ret = ((12 as i32)).wrapping_neg();
                                    break '__lbl_exit;
                                }
                                if ((copy_from_user((((ctl).tx_ptr) as *mut core::ffi::c_void), (((((*(req)).tx_ptr) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((ctl).tx_len) as u64))) != ((0 as u64))) {
                                    ret = ((14 as i32)).wrapping_neg();
                                    break '__lbl_err_free_tx;
                                }
                            }
                            if ((*(req)).rx_len) != 0 {
                                (ctl).rx_len = (*(req)).rx_len;
                                (ctl).rx_ptr = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((((ctl).rx_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((((ctl).rx_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
                                if (!(!((ctl).rx_ptr).is_null())) {
                                    ret = ((12 as i32)).wrapping_neg();
                                    break '__lbl_err_free_tx;
                                }
                            }
                            if ((((*(req)).base).flag) == ((((1 as i32)) as u32))) {
                                ret = mi_disp_set_feature_queue_work(dd_ptr, (((((&raw mut (ctl))) as *mut disp_feature_ctl)) as *mut core::ffi::c_void), (((40u64)) as u32));
                            } else {
                                ret = mi_dsi_display_set_disp_param((*(dd_ptr)).display, (((&raw mut (ctl))) as *mut disp_feature_ctl));
                            }
                            if ((((*(req)).rx_len) != 0) && ((!((ret) != 0)))) {
                                if ((copy_to_user((((*(req)).rx_ptr) as *mut core::ffi::c_void), (((ctl).rx_ptr) as *const core::ffi::c_void), (((ctl).rx_len) as u64))) != ((0 as u64))) {
                                    ret = ((14 as i32)).wrapping_neg();
                                    break '__lbl_err_free_rx;
                                }
                            }
                        } else {
                            { {
}
_printk(((b"\x013mi_disp_file:[%s:%d] unsupported disp feature id\n\0".as_ptr()) as *const u8), ((b"mi_disp_ioctl_set_feature\0".as_ptr()) as *const u8), (306 as i32)) };
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_exit;
                        }
                    } else {
                        (0 as i32);
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit;
                    }
                } else {
                    (0 as i32);
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
            } // label: err_free_rx
            if ((((ctl).rx_len) != 0) && (!((ctl).rx_ptr).is_null())) {
                kfree((((ctl).rx_ptr) as *const core::ffi::c_void));
            }
        } // label: err_free_tx
        if ((((ctl).tx_len) != 0) && (!((ctl).tx_ptr).is_null())) {
            kfree((((ctl).tx_ptr) as *const core::ffi::c_void));
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(client)).client_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 333
unsafe extern "C" fn mi_disp_ioctl_get_feature(mut client: *mut disp_feature_client, mut data: *mut core::ffi::c_void) -> i32 {
    let mut df: *mut disp_feature = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_feature);
    let mut req: *mut disp_feature_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_feature_req);
    let mut disp_id: u32 = 0 as u32;
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut ctl: disp_feature_ctl = core::mem::zeroed::<disp_feature_ctl>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        '__lbl_err_free_tx: {
            '__lbl_err_free_rx: {
                df = (*(client)).df;
                req = ((data) as *mut disp_feature_req);
                disp_id = ((*(req)).base).disp_id;
                dd_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
                ret = (0 as i32);
                ret = mutex_lock_interruptible((((&raw mut (*(client)).client_lock)) as *mut mutex));
                if (ret) != 0 {
                    return ret;
                }
                memset((((((&raw mut (ctl))) as *mut disp_feature_ctl)) as *mut core::ffi::c_void), (0 as i32), (40u64));
                if (is_support_disp_id(disp_id)) != 0 {
                    dd_ptr = (((((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))) as *mut disp_display);
                    if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
                        (ctl).feature_id = (*(req)).feature_id;
                        (0 as i32);
                        if (is_support_disp_feature_id((ctl).feature_id)) != 0 {
                            if ((*(req)).tx_len) != 0 {
                                (ctl).tx_len = (*(req)).tx_len;
                                (ctl).tx_ptr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((ctl).tx_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((ctl).tx_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
                                if (!(!((ctl).tx_ptr).is_null())) {
                                    ret = ((12 as i32)).wrapping_neg();
                                    break '__lbl_exit;
                                }
                                if ((copy_from_user((((ctl).tx_ptr) as *mut core::ffi::c_void), (((((*(req)).tx_ptr) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((ctl).tx_len) as u64))) != ((0 as u64))) {
                                    ret = ((14 as i32)).wrapping_neg();
                                    break '__lbl_err_free_tx;
                                }
                            }
                            if ((*(req)).rx_len) != 0 {
                                (ctl).rx_len = (*(req)).rx_len;
                                (ctl).rx_ptr = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((((ctl).rx_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((((ctl).rx_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
                                if (!(!((ctl).rx_ptr).is_null())) {
                                    ret = ((12 as i32)).wrapping_neg();
                                    break '__lbl_err_free_tx;
                                }
                            }
                            ret = mi_dsi_display_get_disp_param((*(dd_ptr)).display, (((&raw mut (ctl))) as *mut disp_feature_ctl));
                            if (!((ret) != 0)) {
                                (*(req)).feature_val = (ctl).feature_val;
                                if ((*(req)).rx_len) != 0 {
                                    if ((copy_to_user((((*(req)).rx_ptr) as *mut core::ffi::c_void), (((ctl).rx_ptr) as *const core::ffi::c_void), (((ctl).rx_len) as u64))) != ((0 as u64))) {
                                        ret = ((14 as i32)).wrapping_neg();
                                        break '__lbl_err_free_rx;
                                    }
                                }
                            }
                        } else {
                            { {
}
_printk(((b"\x013mi_disp_file:[%s:%d] unsupported disp feature id\n\0".as_ptr()) as *const u8), ((b"mi_disp_ioctl_get_feature\0".as_ptr()) as *const u8), (401 as i32)) };
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_exit;
                        }
                    } else {
                        (0 as i32);
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit;
                    }
                } else {
                    (0 as i32);
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
            } // label: err_free_rx
            if ((((ctl).rx_len) != 0) && (!((ctl).rx_ptr).is_null())) {
                kfree((((ctl).rx_ptr) as *const core::ffi::c_void));
            }
        } // label: err_free_tx
        if ((((ctl).tx_len) != 0) && (!((ctl).tx_ptr).is_null())) {
            kfree((((ctl).tx_ptr) as *const core::ffi::c_void));
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(client)).client_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 428
unsafe extern "C" fn mi_disp_ioctl_set_local_hbm(mut client: *mut disp_feature_client, mut data: *mut core::ffi::c_void) -> i32 {
    let mut df: *mut disp_feature = (*(client)).df;
    let mut req: *mut disp_local_hbm_req = ((data) as *mut disp_local_hbm_req);
    let mut disp_id: u32 = ((*(req)).base).disp_id;
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut local_hbm_value: u32 = 0 as u32;
    let mut ret: i32 = (0 as i32);
    ret = mutex_lock_interruptible((((&raw mut (*(client)).client_lock)) as *mut mutex));
    if (ret) != 0 {
        return ret;
    }
    local_hbm_value = (*(req)).local_hbm_value;
    if (is_support_disp_id(disp_id)) != 0 {
        dd_ptr = (((((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))) as *mut disp_display);
        if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
            (0 as i32);
            ret = mi_disp_set_local_hbm(((disp_id) as i32), ((local_hbm_value) as i32));
        } else {
            (0 as i32);
            ret = ((22 as i32)).wrapping_neg();
        }
    } else {
        (0 as i32);
        ret = ((22 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(client)).client_lock)) as *mut mutex));
    return ret;
}

// source line 465
unsafe extern "C" fn mi_disp_set_doze_brightness_work_handler(mut work: *mut kthread_work) {
    let mut cur_work: *mut disp_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_work);
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut doze_brightness: u32 = 0 as u32;
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut ret: i32 = 0 as i32;
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __ret__2: i32 = 0 as i32;
    let mut __wq_entry__3: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__4: i64 = 0 as i64;
    let mut __int__5: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                cur_work = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut disp_work) };
                dd_ptr = (*(cur_work)).dd_ptr;
                doze_brightness = (*((((*(cur_work)).data) as *mut u32)));
                display = (((*(dd_ptr)).display) as *mut dsi_display);
                ret = (0 as i32);
                if (is_support_doze_brightness(doze_brightness)) != 0 {
                    atomic_inc((((&raw mut (*(dd_ptr)).pending_doze_cnt)) as *mut atomic_t));
                    (0 as i32);
                    if ((doze_brightness) == ((0 as u32))) {
                        ret = { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!(dsi_panel_initialized((*(display)).panel))) {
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
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((*(cur_work)).wq) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if dsi_panel_initialized((*(display)).panel) {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if dsi_panel_initialized((*(display)).panel) {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((*(cur_work)).wq) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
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
                        if (ret) != 0 {
                            (0 as i32);
                            atomic_add_unless((((&raw mut (*(dd_ptr)).pending_doze_cnt)) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32));
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                        mi_dsi_display_set_doze_brightness((*(dd_ptr)).display, doze_brightness);
                    } else {
                        ret = { let mut __ret__2: i32 = (0 as i32);
{
    {
    }
}
if (!(is_aod_and_panel_initialized((*(display)).panel))) {
    __ret__2 = (({ let mut __wq_entry__3: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__4: i64 = 0 as i64;
let mut __int__5: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__4 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry__3))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int__5 = prepare_to_wait_event((((*(cur_work)).wq) as *mut wait_queue_head), (((&raw mut (__wq_entry__3))) as *mut wait_queue_entry), (1 as i32));
        if is_aod_and_panel_initialized((*(display)).panel) {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int__5) != 0)) {
            __ret__4 = __int__5;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if is_aod_and_panel_initialized((*(display)).panel) {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((*(cur_work)).wq) as *mut wait_queue_head), (((&raw mut (__wq_entry__3))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__4 }) as i32);
}
__ret__2 };
                        if (ret) != 0 {
                            (0 as i32);
                            atomic_add_unless((((&raw mut (*(dd_ptr)).pending_doze_cnt)) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32));
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                        mi_dsi_display_set_doze_brightness((*(dd_ptr)).display, doze_brightness);
                    }
                    atomic_add_unless((((&raw mut (*(dd_ptr)).pending_doze_cnt)) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32));
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: exit
            1 => {
                kfree(((cur_work) as *const core::ffi::c_void));
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 514
unsafe extern "C" fn mi_disp_set_doze_brightness_queue_work(mut dd_ptr: *mut disp_display, mut data: *mut core::ffi::c_void, mut size: u32) -> i32 {
    let mut cur_work: *mut disp_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_work);
    cur_work = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((64u64)).wrapping_add(((size) as u64))), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((64u64)).wrapping_add(((size) as u64))), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut disp_work);
    if (!(!(cur_work).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        memset((((((&raw mut (*(cur_work)).work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(cur_work)).work)) as *mut kthread_work))).node)) as *mut list_head));
        (*((((&raw mut (*(cur_work)).work)) as *mut kthread_work))).func = Some(mi_disp_set_doze_brightness_work_handler);
    }
    (*(cur_work)).dd_ptr = dd_ptr;
    (*(cur_work)).wq = (((&raw mut (*(dd_ptr)).pending_wq)) as *mut wait_queue_head);
    (*(cur_work)).data = (((((cur_work) as *mut u8)).wrapping_offset(((64u64)) as isize)) as *mut core::ffi::c_void);
    memcpy((*(cur_work)).data, ((data) as *const core::ffi::c_void), ((size) as u64));
    kthread_queue_work((*(dd_ptr)).worker, (((&raw mut (*(cur_work)).work)) as *mut kthread_work));
    return (0 as i32);
}

// source line 535
unsafe extern "C" fn mi_disp_ioctl_set_doze_brightness(mut client: *mut disp_feature_client, mut data: *mut core::ffi::c_void) -> i32 {
    let mut df: *mut disp_feature = (*(client)).df;
    let mut req: *mut disp_doze_brightness_req = ((data) as *mut disp_doze_brightness_req);
    let mut disp_id: u32 = ((*(req)).base).disp_id;
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut doze_brightness: u32 = 0 as u32;
    let mut ret: i32 = (0 as i32);
    ret = mutex_lock_interruptible((((&raw mut (*(client)).client_lock)) as *mut mutex));
    if (ret) != 0 {
        return ret;
    }
    doze_brightness = (*(req)).doze_brightness;
    if (is_support_disp_id(disp_id)) != 0 {
        dd_ptr = (((((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))) as *mut disp_display);
        if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
            (0 as i32);
            if ((((*(req)).base).flag) == ((((1 as i32)) as u32))) {
                ret = mi_disp_set_doze_brightness_queue_work(dd_ptr, (((((&raw mut (doze_brightness))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
            } else {
                ret = mi_dsi_display_set_doze_brightness((*(dd_ptr)).display, doze_brightness);
            }
        } else {
            (0 as i32);
            ret = ((22 as i32)).wrapping_neg();
        }
    } else {
        (0 as i32);
        ret = ((22 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(client)).client_lock)) as *mut mutex));
    return ret;
}

// source line 578
unsafe extern "C" fn mi_disp_ioctl_get_doze_brightness(mut client: *mut disp_feature_client, mut data: *mut core::ffi::c_void) -> i32 {
    let mut df: *mut disp_feature = (*(client)).df;
    let mut req: *mut disp_doze_brightness_req = ((data) as *mut disp_doze_brightness_req);
    let mut disp_id: u32 = ((*(req)).base).disp_id;
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut ret: i32 = (0 as i32);
    ret = mutex_lock_interruptible((((&raw mut (*(client)).client_lock)) as *mut mutex));
    if (ret) != 0 {
        return ret;
    }
    if (is_support_disp_id(disp_id)) != 0 {
        dd_ptr = (((((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))) as *mut disp_display);
        if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
            ret = mi_dsi_display_get_doze_brightness((*(dd_ptr)).display, (((&raw mut (*(req)).doze_brightness)) as *mut u32));
        } else {
            (0 as i32);
            ret = ((22 as i32)).wrapping_neg();
        }
    } else {
        (0 as i32);
        ret = ((22 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(client)).client_lock)) as *mut mutex));
    return ret;
}

// source line 610
unsafe extern "C" fn mi_disp_ioctl_get_panel_info(mut client: *mut disp_feature_client, mut data: *mut core::ffi::c_void) -> i32 {
    let mut df: *mut disp_feature = (*(client)).df;
    let mut req: *mut disp_panel_info = ((data) as *mut disp_panel_info);
    let mut disp_id: u32 = ((*(req)).base).disp_id;
    let mut buf: *mut u8 = (*(req)).info;
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut panel_name: [u8; 128] = { let mut __init: [u8; 128] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut len: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    if (is_support_disp_id(disp_id)) != 0 {
        dd_ptr = (((((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))) as *mut disp_display);
        if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
            len = ((mi_dsi_display_read_panel_info((*(dd_ptr)).display, (((&raw mut (panel_name))) as *mut u8), (128u64))) as i32);
            if ((((len) as u32)) > ((*(req)).info_len)) {
                len = (((*(req)).info_len) as i32);
            }
            (*(req)).info_len = ((strlen((((((&raw mut (panel_name))) as *mut u8)) as *const u8))) as u32);
            if (((len) != 0) && (!(buf).is_null())) {
                if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (panel_name))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0 {
                    ret = ((14 as i32)).wrapping_neg();
                }
            }
        } else {
            (0 as i32);
            ret = ((22 as i32)).wrapping_neg();
        }
    } else {
        (0 as i32);
        ret = ((22 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 649
unsafe extern "C" fn mi_disp_ioctl_get_wp_info(mut client: *mut disp_feature_client, mut data: *mut core::ffi::c_void) -> i32 {
    let mut df: *mut disp_feature = (*(client)).df;
    let mut req: *mut disp_wp_info = ((data) as *mut disp_wp_info);
    let mut disp_id: u32 = ((*(req)).base).disp_id;
    let mut buf: *mut u8 = (*(req)).info;
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut wp_info: [u8; 64] = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut len: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    if (is_support_disp_id(disp_id)) != 0 {
        dd_ptr = (((((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))) as *mut disp_display);
        if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
            len = ((mi_dsi_display_read_wp_info((*(dd_ptr)).display, (((&raw mut (wp_info))) as *mut u8), (64u64))) as i32);
            if ((((len) as u32)) > ((*(req)).info_len)) {
                len = (((*(req)).info_len) as i32);
            }
            (*(req)).info_len = ((strlen((((((&raw mut (wp_info))) as *mut u8)) as *const u8))) as u32);
            if (((len) != 0) && (!(buf).is_null())) {
                if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (wp_info))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0 {
                    ret = ((14 as i32)).wrapping_neg();
                }
            }
        } else {
            (0 as i32);
            ret = ((22 as i32)).wrapping_neg();
        }
    } else {
        (0 as i32);
        ret = ((22 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 687
unsafe extern "C" fn mi_disp_ioctl_get_fps(mut client: *mut disp_feature_client, mut data: *mut core::ffi::c_void) -> i32 {
    let mut df: *mut disp_feature = (*(client)).df;
    let mut req: *mut disp_fps_info = ((data) as *mut disp_fps_info);
    let mut disp_id: u32 = ((*(req)).base).disp_id;
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut ret: i32 = (0 as i32);
    if (is_support_disp_id(disp_id)) != 0 {
        dd_ptr = (((((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))) as *mut disp_display);
        if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
            ret = mi_dsi_display_get_fps((*(dd_ptr)).display, req);
        } else {
            (0 as i32);
            ret = ((22 as i32)).wrapping_neg();
        }
    } else {
        (0 as i32);
        ret = ((22 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 712
unsafe extern "C" fn mi_disp_ioctl_register_event(mut client: *mut disp_feature_client, mut data: *mut core::ffi::c_void) -> i32 {
    let mut req: *mut disp_event_req = ((data) as *mut disp_event_req);
    let mut disp_id: u32 = ((*(req)).base).disp_id;
    let mut r#type: u32 = (*(req)).r#type;
    let mut ret: i32 = (0 as i32);
    ret = mutex_lock_interruptible((((&raw mut (*(client)).event_lock)) as *mut mutex));
    if (ret) != 0 {
        return ret;
    }
    if (is_support_disp_id(disp_id)) != 0 {
        if (is_support_disp_event_type(r#type)) != 0 {
            if (((generic_test_bit(((r#type) as u64), (((((&raw mut ((*((((&raw mut (*(client)).disp)) as *mut disp_display_client)).wrapping_offset((disp_id) as isize))).evbit)) as *mut u64)) as *const u64))) as i32)) != 0 {
                (0 as i32);
            } else {
                set_bit(((r#type) as i64), (((((&raw mut ((*((((&raw mut (*(client)).disp)) as *mut disp_display_client)).wrapping_offset((disp_id) as isize))).evbit)) as *mut u64)) as *mut u64));
                (0 as i32);
            }
        } else {
            (0 as i32);
            ret = ((22 as i32)).wrapping_neg();
        }
    } else {
        (0 as i32);
        ret = ((22 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(client)).event_lock)) as *mut mutex));
    return ret;
}

// source line 750
unsafe extern "C" fn mi_disp_ioctl_deregister_event(mut client: *mut disp_feature_client, mut data: *mut core::ffi::c_void) -> i32 {
    let mut req: *mut disp_event_req = ((data) as *mut disp_event_req);
    let mut disp_id: u32 = ((*(req)).base).disp_id;
    let mut r#type: u32 = (*(req)).r#type;
    let mut ret: i32 = (0 as i32);
    ret = mutex_lock_interruptible((((&raw mut (*(client)).event_lock)) as *mut mutex));
    if (ret) != 0 {
        return ret;
    }
    if (is_support_disp_id(disp_id)) != 0 {
        if (is_support_disp_event_type(r#type)) != 0 {
            if (((generic_test_bit(((r#type) as u64), (((((&raw mut ((*((((&raw mut (*(client)).disp)) as *mut disp_display_client)).wrapping_offset((disp_id) as isize))).evbit)) as *mut u64)) as *const u64))) as i32)) != 0 {
                clear_bit(((r#type) as i64), (((((&raw mut ((*((((&raw mut (*(client)).disp)) as *mut disp_display_client)).wrapping_offset((disp_id) as isize))).evbit)) as *mut u64)) as *mut u64));
                (0 as i32);
            } else {
                (0 as i32);
            }
        } else {
            (0 as i32);
            ret = ((22 as i32)).wrapping_neg();
        }
    } else {
        (0 as i32);
        ret = ((22 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(client)).event_lock)) as *mut mutex));
    return ret;
}

// source line 789
unsafe extern "C" fn mi_disp_ioctl_write_dsi_cmd(mut client: *mut disp_feature_client, mut data: *mut core::ffi::c_void) -> i32 {
    let mut df: *mut disp_feature = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_feature);
    let mut req: *mut disp_dsi_cmd_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_dsi_cmd_req);
    let mut disp_id: u32 = 0 as u32;
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut ctl: dsi_cmd_rw_ctl = core::mem::zeroed::<dsi_cmd_rw_ctl>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        '__lbl_err_free_tx: {
            df = (*(client)).df;
            req = ((data) as *mut disp_dsi_cmd_req);
            disp_id = ((*(req)).base).disp_id;
            dd_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
            ret = (0 as i32);
            ret = mutex_lock_interruptible((((&raw mut (*(client)).client_lock)) as *mut mutex));
            if (ret) != 0 {
                return ret;
            }
            memset((((((&raw mut (ctl))) as *mut dsi_cmd_rw_ctl)) as *mut core::ffi::c_void), (0 as i32), (32u64));
            if (is_support_disp_id(disp_id)) != 0 {
                dd_ptr = (((((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))) as *mut disp_display);
                if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
                    (ctl).tx_state = (*(req)).tx_state;
                    if (!(((*(req)).tx_len) != 0)) {
                        { {
}
_printk(((b"\x013mi_disp_file:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_disp_ioctl_write_dsi_cmd\0".as_ptr()) as *const u8), (810 as i32)) };
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit;
                    }
                    (ctl).tx_len = (*(req)).tx_len;
                    (ctl).tx_ptr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((ctl).tx_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((ctl).tx_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
                    if (!(!((ctl).tx_ptr).is_null())) {
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_exit;
                    }
                    if ((copy_from_user((((ctl).tx_ptr) as *mut core::ffi::c_void), (((((*(req)).tx_ptr) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((ctl).tx_len) as u64))) != ((0 as u64))) {
                        ret = ((14 as i32)).wrapping_neg();
                        break '__lbl_err_free_tx;
                    }
                    ret = mi_dsi_display_write_dsi_cmd((*(dd_ptr)).display, (((&raw mut (ctl))) as *mut dsi_cmd_rw_ctl));
                } else {
                    (0 as i32);
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
            } else {
                (0 as i32);
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_exit;
            }
        } // label: err_free_tx
        if ((((ctl).tx_len) != 0) && (!((ctl).tx_ptr).is_null())) {
            kfree((((ctl).tx_ptr) as *const core::ffi::c_void));
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(client)).client_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 849
unsafe extern "C" fn mi_disp_ioctl_read_dsi_cmd(mut client: *mut disp_feature_client, mut data: *mut core::ffi::c_void) -> i32 {
    let mut df: *mut disp_feature = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_feature);
    let mut req: *mut disp_dsi_cmd_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_dsi_cmd_req);
    let mut disp_id: u32 = 0 as u32;
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut ctl: dsi_cmd_rw_ctl = core::mem::zeroed::<dsi_cmd_rw_ctl>();
    let mut recv_buf_len: u32 = 0 as u32;
    let mut recv_len: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        '__lbl_err_free_tx: {
            '__lbl_err_free_rx: {
                df = (*(client)).df;
                req = ((data) as *mut disp_dsi_cmd_req);
                disp_id = ((*(req)).base).disp_id;
                dd_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
                ret = (0 as i32);
                i = (0 as i32);
                ret = mutex_lock_interruptible((((&raw mut (*(client)).client_lock)) as *mut mutex));
                if (ret) != 0 {
                    return ret;
                }
                memset((((((&raw mut (ctl))) as *mut dsi_cmd_rw_ctl)) as *mut core::ffi::c_void), (0 as i32), (32u64));
                if (is_support_disp_id(disp_id)) != 0 {
                    dd_ptr = (((((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))) as *mut disp_display);
                    if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
                        (ctl).tx_state = (*(req)).tx_state;
                        if (((!(((*(req)).tx_len) != 0))) || ((!(((*(req)).rx_len) != 0)))) {
                            { {
}
_printk(((b"\x013mi_disp_file:[%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_disp_ioctl_read_dsi_cmd\0".as_ptr()) as *const u8), (873 as i32)) };
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_exit;
                        }
                        (ctl).tx_len = (*(req)).tx_len;
                        (ctl).tx_ptr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((ctl).tx_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((ctl).tx_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
                        if (!(!((ctl).tx_ptr).is_null())) {
                            ret = ((12 as i32)).wrapping_neg();
                            break '__lbl_exit;
                        }
                        if ((copy_from_user((((ctl).tx_ptr) as *mut core::ffi::c_void), (((((*(req)).tx_ptr) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((ctl).tx_len) as u64))) != ((0 as u64))) {
                            ret = ((14 as i32)).wrapping_neg();
                            break '__lbl_err_free_tx;
                        }
                        (ctl).rx_len = (*(req)).rx_len;
                        recv_buf_len = (((((((ctl).rx_len).wrapping_add((((3 as i32)) as u32)))) >> (((2 as i32)) as u32))) << (((2 as i32)) as u32));
                        (ctl).rx_ptr = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(((recv_buf_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(((recv_buf_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
                        if (!(!((ctl).rx_ptr).is_null())) {
                            ret = ((12 as i32)).wrapping_neg();
                            break '__lbl_err_free_tx;
                        }
                        recv_len = mi_dsi_display_read_dsi_cmd((*(dd_ptr)).display, (((&raw mut (ctl))) as *mut dsi_cmd_rw_ctl));
                        if ((((recv_len) <= ((0 as i32)))) || (((((recv_len) as u32)) != ((ctl).rx_len)))) {
                            { {
}
_printk(((b"\x013mi_disp_file:[%s:%d] read dsi cmd transfer failed rc = %d\n\0".as_ptr()) as *const u8), ((b"mi_disp_ioctl_read_dsi_cmd\0".as_ptr()) as *const u8), (904 as i32), ret) };
                            ret = ((11 as i32)).wrapping_neg();
                            break '__lbl_err_free_rx;
                        } else {
                            if ((copy_to_user((((*(req)).rx_ptr) as *mut core::ffi::c_void), (((ctl).rx_ptr) as *const core::ffi::c_void), (((ctl).rx_len) as u64))) != ((0 as u64))) {
                                ret = ((14 as i32)).wrapping_neg();
                                break '__lbl_err_free_rx;
                            }
                        }
                        ret = (0 as i32);
                        (0 as i32);
                        {
                            i = (0 as i32);
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as u32)) < ((ctl).rx_len))) { break '__kf_loop_1; }
                                (0 as i32);
                            }
                        }
                    } else {
                        (0 as i32);
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit;
                    }
                } else {
                    (0 as i32);
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
            } // label: err_free_rx
            if ((((ctl).rx_len) != 0) && (!((ctl).rx_ptr).is_null())) {
                kfree((((ctl).rx_ptr) as *const core::ffi::c_void));
            }
        } // label: err_free_tx
        if ((((ctl).tx_len) != 0) && (!((ctl).tx_ptr).is_null())) {
            kfree((((ctl).tx_ptr) as *const core::ffi::c_void));
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(client)).client_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 943
unsafe extern "C" fn mi_disp_ioctl_get_brightness(mut client: *mut disp_feature_client, mut data: *mut core::ffi::c_void) -> i32 {
    let mut df: *mut disp_feature = (*(client)).df;
    let mut req: *mut disp_brightness_req = ((data) as *mut disp_brightness_req);
    let mut disp_id: u32 = ((*(req)).base).disp_id;
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut ret: i32 = (0 as i32);
    ret = mutex_lock_interruptible((((&raw mut (*(client)).client_lock)) as *mut mutex));
    if (ret) != 0 {
        return ret;
    }
    if (is_support_disp_id(disp_id)) != 0 {
        dd_ptr = (((((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))) as *mut disp_display);
        if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
            ret = mi_dsi_display_get_brightness((*(dd_ptr)).display, (((&raw mut (*(req)).brightness)) as *mut u32));
            ret = mi_dsi_display_get_brightness_clone((*(dd_ptr)).display, (((&raw mut (*(req)).brightness_clone)) as *mut u32));
        } else {
            (0 as i32);
            ret = ((22 as i32)).wrapping_neg();
        }
    } else {
        (0 as i32);
        ret = ((22 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(client)).client_lock)) as *mut mutex));
    return ret;
}

// source line 977
unsafe extern "C" fn mi_disp_ioctl_set_count_info_work_handler(mut work: *mut kthread_work) {
    let mut cur_work: *mut disp_work = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut disp_work) };
    let mut dd_ptr: *mut disp_display = (*(cur_work)).dd_ptr;
    let mut count_info: *mut disp_count_info = (((*(cur_work)).data) as *mut disp_count_info);
    mi_dsi_display_set_count_info((*(dd_ptr)).display, count_info);
    kfree(((cur_work) as *const core::ffi::c_void));
}

// source line 989
unsafe extern "C" fn mi_disp_ioctl_set_count_info_queue_work(mut dd_ptr: *mut disp_display, mut data: *mut core::ffi::c_void, mut size: u32) -> i32 {
    let mut cur_work: *mut disp_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_work);
    cur_work = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((64u64)).wrapping_add(((size) as u64))), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((64u64)).wrapping_add(((size) as u64))), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut disp_work);
    if (!(!(cur_work).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        memset((((((&raw mut (*(cur_work)).work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(cur_work)).work)) as *mut kthread_work))).node)) as *mut list_head));
        (*((((&raw mut (*(cur_work)).work)) as *mut kthread_work))).func = Some(mi_disp_ioctl_set_count_info_work_handler);
    }
    (*(cur_work)).dd_ptr = dd_ptr;
    (*(cur_work)).wq = (((&raw mut (*(dd_ptr)).pending_wq)) as *mut wait_queue_head);
    (*(cur_work)).data = (((((cur_work) as *mut u8)).wrapping_offset(((64u64)) as isize)) as *mut core::ffi::c_void);
    memcpy((*(cur_work)).data, ((data) as *const core::ffi::c_void), ((size) as u64));
    kthread_queue_work((*(dd_ptr)).worker, (((&raw mut (*(cur_work)).work)) as *mut kthread_work));
    return (0 as i32);
}

// source line 1010
unsafe extern "C" fn mi_disp_ioctl_set_count_info(mut client: *mut disp_feature_client, mut data: *mut core::ffi::c_void) -> i32 {
    let mut df: *mut disp_feature = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_feature);
    let mut req: *mut disp_count_info_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_count_info_req);
    let mut disp_id: u32 = 0 as u32;
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut count_info: disp_count_info = core::mem::zeroed::<disp_count_info>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        '__lbl_err_free_tx: {
            '__lbl_err_free_rx: {
                df = (*(client)).df;
                req = ((data) as *mut disp_count_info_req);
                disp_id = ((*(req)).base).disp_id;
                dd_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
                ret = (0 as i32);
                ret = mutex_lock_interruptible((((&raw mut (*(client)).client_lock)) as *mut mutex));
                if (ret) != 0 {
                    return ret;
                }
                memset((((((&raw mut (count_info))) as *mut disp_count_info)) as *mut core::ffi::c_void), (0 as i32), (40u64));
                if (is_support_disp_id(disp_id)) != 0 {
                    dd_ptr = (((((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))) as *mut disp_display);
                    if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
                        (count_info).count_info_type = (*(req)).count_info_type;
                        (count_info).count_info_val = (*(req)).count_info_val;
                        (0 as i32);
                        if (is_support_disp_count_info_type((count_info).count_info_type)) != 0 {
                            if ((*(req)).tx_len) != 0 {
                                (count_info).tx_len = (*(req)).tx_len;
                                (count_info).tx_ptr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((count_info).tx_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((count_info).tx_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
                                if (!(!((count_info).tx_ptr).is_null())) {
                                    ret = ((12 as i32)).wrapping_neg();
                                    break '__lbl_exit;
                                }
                                if ((copy_from_user((((count_info).tx_ptr) as *mut core::ffi::c_void), (((((*(req)).tx_ptr) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((count_info).tx_len) as u64))) != ((0 as u64))) {
                                    ret = ((14 as i32)).wrapping_neg();
                                    break '__lbl_err_free_tx;
                                }
                            }
                            if ((*(req)).rx_len) != 0 {
                                (count_info).rx_len = (*(req)).rx_len;
                                (count_info).rx_ptr = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((((count_info).rx_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((((count_info).rx_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
                                if (!(!((count_info).rx_ptr).is_null())) {
                                    ret = ((12 as i32)).wrapping_neg();
                                    break '__lbl_err_free_tx;
                                }
                            }
                            if ((((*(req)).base).flag) == ((((1 as i32)) as u32))) {
                                ret = mi_disp_ioctl_set_count_info_queue_work(dd_ptr, (((((&raw mut (count_info))) as *mut disp_count_info)) as *mut core::ffi::c_void), (((40u64)) as u32));
                            } else {
                                ret = mi_dsi_display_set_count_info((*(dd_ptr)).display, (((&raw mut (count_info))) as *mut disp_count_info));
                            }
                            if ((((*(req)).rx_len) != 0) && ((!((ret) != 0)))) {
                                if ((copy_to_user((((*(req)).rx_ptr) as *mut core::ffi::c_void), (((count_info).rx_ptr) as *const core::ffi::c_void), (((count_info).rx_len) as u64))) != ((0 as u64))) {
                                    ret = ((14 as i32)).wrapping_neg();
                                    break '__lbl_err_free_rx;
                                }
                            }
                        } else {
                            { {
}
_printk(((b"\x013mi_disp_file:[%s:%d] unsupported disp count info type\n\0".as_ptr()) as *const u8), ((b"mi_disp_ioctl_set_count_info\0".as_ptr()) as *const u8), (1086 as i32)) };
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_exit;
                        }
                    } else {
                        (0 as i32);
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit;
                    }
                } else {
                    (0 as i32);
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
            } // label: err_free_rx
            if ((((count_info).rx_len) != 0) && (!((count_info).rx_ptr).is_null())) {
                kfree((((count_info).rx_ptr) as *const core::ffi::c_void));
            }
        } // label: err_free_tx
        if ((((count_info).tx_len) != 0) && (!((count_info).tx_ptr).is_null())) {
            kfree((((count_info).tx_ptr) as *const core::ffi::c_void));
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(client)).client_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 1113
unsafe extern "C" fn mi_disp_ioctl_set_fp_unlock_state(mut client: *mut disp_feature_client, mut data: *mut core::ffi::c_void) -> i32 {
    let mut df: *mut disp_feature = (*(client)).df;
    let mut fp_state: *mut disp_fingerprint_unlock_state = ((data) as *mut disp_fingerprint_unlock_state);
    let mut disp_id: u32 = ((*(fp_state)).base).disp_id;
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut fp_unlock_value: u32 = 0 as u32;
    let mut ret: i32 = (0 as i32);
    ret = mutex_lock_interruptible((((&raw mut (*(client)).client_lock)) as *mut mutex));
    if (ret) != 0 {
        return ret;
    }
    fp_unlock_value = (*(fp_state)).fp_unlock_value;
    if (is_support_disp_id(disp_id)) != 0 {
        dd_ptr = (((((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))) as *mut disp_display);
        if (((*(dd_ptr)).intf_type) == ((0 as i32))) {
            ret = mi_dsi_display_set_fp_unlock_state((*(dd_ptr)).display, fp_unlock_value);
        } else {
            (0 as i32);
            ret = ((22 as i32)).wrapping_neg();
        }
    } else {
        (0 as i32);
        ret = ((22 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(client)).client_lock)) as *mut mutex));
    return ret;
}

// source line 1180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_ioctl(mut filp: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut client: *mut disp_feature_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_feature_client);
    let mut ioctl: *const disp_ioctl_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *const disp_ioctl_desc);
    let mut func: Option<unsafe extern "C" fn(*mut disp_feature_client, *mut core::ffi::c_void) -> i32> = (Option::<unsafe extern "C" fn(*mut disp_feature_client, *mut core::ffi::c_void) -> i32>::None);
    let mut nr: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut stack_kdata: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut kdata: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut in_size: u32 = 0 as u32;
    let mut out_size: u32 = 0 as u32;
    let mut drv_size: u32 = 0 as u32;
    let mut ksize: u32 = 0 as u32;
    let mut __UNIQUE_ID_x__722: u32 = 0 as u32;
    let mut __UNIQUE_ID_x__719: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__720: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__723: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_i1: {
        client = (((*(filp)).private_data) as *mut disp_feature_client);
        ioctl = (core::ptr::null_mut::<core::ffi::c_void>() as *const disp_ioctl_desc);
        nr = ((cmd) & ((((255 as i32)) as u32)));
        ret = ((22 as i32)).wrapping_neg();
        kdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        if ((((nr) as u64)) >= ((17 as u64))) {
            break '__lbl_err_i1;
        }
        ioctl = (((((((&raw const (disp_ioctls))) as *const disp_ioctl_desc)).wrapping_offset((nr) as isize))) as *const disp_ioctl_desc);
        drv_size = (((((*(ioctl)).cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32)));
        out_size = { let __v: u32 = ((((cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32))); in_size = __v; __v };
        if ((((((cmd) & ((*(ioctl)).cmd))) & ((1073741824 as u32)))) == ((0 as u32))) {
            in_size = (0 as u32);
        }
        if ((((((cmd) & ((*(ioctl)).cmd))) & ((2147483648 as u32)))) == ((0 as u32))) {
            out_size = (0 as u32);
        }
        ksize = { let mut __UNIQUE_ID_x__722: u32 = { let mut __UNIQUE_ID_x__719: u32 = in_size;
let mut __UNIQUE_ID_y__720: u32 = out_size;
{
    {
    }
}
(if ((__UNIQUE_ID_x__719) > (__UNIQUE_ID_y__720)) { __UNIQUE_ID_x__719 } else { __UNIQUE_ID_y__720 }) };
let mut __UNIQUE_ID_y__723: u32 = drv_size;
{
    {
    }
}
(if ((__UNIQUE_ID_x__722) > (__UNIQUE_ID_y__723)) { __UNIQUE_ID_x__722 } else { __UNIQUE_ID_y__723 }) };
        (0 as i32);
        func = (*(ioctl)).func;
        if core::hint::unlikely((!((func).is_some()))) {
            (0 as i32);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err_i1;
        }
        if ((((ksize) as u64)) <= ((128u64))) {
            kdata = (((&raw mut (stack_kdata))) as *mut u8);
        } else {
            kdata = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((ksize) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((ksize) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if (!(!(kdata).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_err_i1;
            }
        }
        if ((copy_from_user(((kdata) as *mut core::ffi::c_void), ((((arg) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((in_size) as u64))) != ((0 as u64))) {
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_err_i1;
        }
        if ((ksize) > (in_size)) {
            memset((((kdata).wrapping_offset((in_size) as isize)) as *mut core::ffi::c_void), (0 as i32), ((((ksize).wrapping_sub(in_size))) as u64));
        }
        ret = ((func).unwrap_unchecked())(client, ((kdata) as *mut core::ffi::c_void));
        if ((copy_to_user(((arg) as *mut core::ffi::c_void), ((kdata) as *const core::ffi::c_void), ((out_size) as u64))) != ((0 as u64))) {
            ret = ((14 as i32)).wrapping_neg();
        }
    } // label: err_i1
    if (!(!(ioctl).is_null())) {
        (0 as i32);
    }
    if ((kdata) != ((((&raw mut (stack_kdata))) as *mut u8))) {
        kfree(((kdata) as *const core::ffi::c_void));
    }
    if (ret) != 0 {
        (0 as i32);
    }
    return ((ret) as i64);
    0 as i64
}

