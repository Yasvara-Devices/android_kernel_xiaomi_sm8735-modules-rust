// ===========================================================================
// LAYER 1: Module Core Logic — ipa_rm_resource
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_rm_resource.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_ipam_t3_init_completion"]
    fn init_completion(x: *mut completion);
}

// source line 19
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_prod_index(mut resource_name: u32) -> i32 {
    let mut result: i32 = ((resource_name) as i32);
    match ((resource_name) as i128) {
        0 | 2 | 4 | 6 | 8 | 10 | 12 | 14 | 16 | 18 | 20 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            result = ((1 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return result;
}

// source line 53
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_cons_index(mut resource_name: u32) -> i32 {
    let mut result: i32 = ((resource_name) as i32);
    match ((resource_name) as i128) {
        1 | 3 | 7 | 15 | 9 | 17 | 19 | 5 | 21 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            result = ((1 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return result;
}

// source line 76
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_resource_consumer_release_work(mut consumer: *mut ipa_rm_resource_cons, mut prev_state: u32, mut notify_completion: bool) -> i32 {
    let mut driver_result: i32 = 0 as i32;
    '__lbl_bail: {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d calling driver CB\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_consumer_release_work\0".as_ptr()) as *const u8), (83 as i32));
                }
            }
        }
        driver_result = (((*(consumer)).release_resource).unwrap_unchecked())();
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d driver CB returned with %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_consumer_release_work\0".as_ptr()) as *const u8), (85 as i32), driver_result);
                }
            }
        }
        if ((driver_result) == (((115 as i32)).wrapping_neg())) {
            driver_result = (0 as i32);
        }
        if ((((driver_result) != ((0 as i32)))) && (((driver_result) != (((115 as i32)).wrapping_neg())))) {
            {
                { {
}
_printk(((b"\x013ipa_rm %s:%d driver CB returned error %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_consumer_release_work\0".as_ptr()) as *const u8), (93 as i32), driver_result) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d driver CB returned error %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_consumer_release_work\0".as_ptr()) as *const u8), (93 as i32), driver_result);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d driver CB returned error %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_consumer_release_work\0".as_ptr()) as *const u8), (93 as i32), driver_result);
                    }
                }
            }
            ((*(consumer)).resource).state = prev_state;
            break '__lbl_bail;
        }
        if ((driver_result) == ((0 as i32))) {
            if notify_completion {
                ipa_rm_resource_consumer_handle_cb(consumer, (((1 as i32)) as u32));
            } else {
                ((*(consumer)).resource).state = (0 as u32);
            }
        }
        complete_all((((&raw mut (*(consumer)).request_consumer_in_progress)) as *mut completion));
        ipa_rm_perf_profile_change(((*(consumer)).resource).name);
    } // label: bail
    return driver_result;
    0 as i32
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_resource_consumer_request_work(mut consumer: *mut ipa_rm_resource_cons, mut prev_state: u32, mut prod_needed_bw: u32, mut notify_completion: bool, mut dec_client_on_err: bool) -> i32 {
    let mut driver_result: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d calling driver CB\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_consumer_request_work\0".as_ptr()) as *const u8), (119 as i32));
            }
        }
    }
    driver_result = (((*(consumer)).request_resource).unwrap_unchecked())();
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d driver CB returned with %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_consumer_request_work\0".as_ptr()) as *const u8), (121 as i32), driver_result);
            }
        }
    }
    if ((driver_result) == ((0 as i32))) {
        if notify_completion {
            ipa_rm_resource_consumer_handle_cb(consumer, (0 as u32));
        } else {
            ((*(consumer)).resource).state = (((2 as i32)) as u32);
            ipa_rm_perf_profile_change(((*(consumer)).resource).name);
            ipa3_resume_resource(((*(consumer)).resource).name);
        }
    } else {
        if ((driver_result) != (((115 as i32)).wrapping_neg())) {
            ((*(consumer)).resource).state = prev_state;
            { let __lp = ((&raw mut ((*(consumer)).resource).needed_bw)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(prod_needed_bw); *__lp = __nv; __nv };
            if dec_client_on_err {
                { let __lp = ((&raw mut (*(consumer)).usage_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            }
        }
    }
    return driver_result;
}

// source line 141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_resource_consumer_request(mut consumer: *mut ipa_rm_resource_cons, mut prod_needed_bw: u32, mut inc_usage_count: bool, mut wake_client: bool) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut prev_state: u32 = 0 as u32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_bail: {
        result = (0 as i32);
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s state: %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_consumer_request\0".as_ptr()) as *const u8), (153 as i32), ipa_rm_resource_str(((*(consumer)).resource).name), ((*(consumer)).resource).state);
                }
            }
        }
        prev_state = ((*(consumer)).resource).state;
        { let __lp = ((&raw mut ((*(consumer)).resource).needed_bw)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(prod_needed_bw); *__lp = __nv; __nv };
        match ((((*(consumer)).resource).state) as i128) {
            0 | 3 => '__kf_sw_1: {
                reinit_completion((((&raw mut (*(consumer)).request_consumer_in_progress)) as *mut completion));
                ((*(consumer)).resource).state = (((1 as i32)) as u32);
                (log_info).file = (if !(strrchr(((b"ipa/ipa_rm_resource.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_rm_resource.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_rm_resource.c\0".as_ptr()) as *mut u8) });
                (log_info).line = (163 as i32);
                (log_info).r#type = (((2 as i32)) as u32);
                (log_info).id_string = ipa_rm_resource_str(((*(consumer)).resource).name);
                if ((((prev_state) == ((((3 as i32)) as u32)))) || (((ipa3_inc_client_enable_clks_no_block((((&raw mut (log_info))) as *mut ipa_active_client_logging_info))) != ((0 as i32))))) {
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d async resume work for %s\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_consumer_request\0".as_ptr()) as *const u8), (167 as i32), ipa_rm_resource_str(((*(consumer)).resource).name));
                            }
                        }
                    }
                    ipa_rm_wq_send_resume_cmd(((*(consumer)).resource).name, prev_state, prod_needed_bw, inc_usage_count);
                    result = ((115 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                result = ipa_rm_resource_consumer_request_work(consumer, prev_state, prod_needed_bw, ((0 as i32)) != 0, inc_usage_count);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                if wake_client {
                    result = ipa_rm_resource_consumer_request_work(consumer, prev_state, prod_needed_bw, ((0 as i32)) != 0, inc_usage_count);
                    break '__kf_sw_1;
                }
                ipa_rm_perf_profile_change(((*(consumer)).resource).name);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                result = ((115 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { let __lp = ((&raw mut ((*(consumer)).resource).needed_bw)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(prod_needed_bw); *__lp = __nv; __nv };
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            },
        }
        if inc_usage_count {
            { let __lp = ((&raw mut (*(consumer)).usage_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    } // label: bail
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s new state: %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_consumer_request\0".as_ptr()) as *const u8), (203 as i32), ipa_rm_resource_str(((*(consumer)).resource).name), ((*(consumer)).resource).state);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d EXIT with %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_consumer_request\0".as_ptr()) as *const u8), (204 as i32), result);
            }
        }
    }
    return result;
    0 as i32
}

// source line 209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_resource_consumer_release(mut consumer: *mut ipa_rm_resource_cons, mut prod_needed_bw: u32, mut dec_usage_count: bool) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut save_state: u32 = 0 as u32;
    '__lbl_bail: {
        result = (0 as i32);
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s state: %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_consumer_release\0".as_ptr()) as *const u8), (219 as i32), ipa_rm_resource_str(((*(consumer)).resource).name), ((*(consumer)).resource).state);
                }
            }
        }
        save_state = ((*(consumer)).resource).state;
        { let __lp = ((&raw mut ((*(consumer)).resource).needed_bw)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(prod_needed_bw); *__lp = __nv; __nv };
        match ((((*(consumer)).resource).state) as i128) {
            0 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            2 | 1 => '__kf_sw_1: {
                if (((((dec_usage_count) as i32)) != 0) && ((((*(consumer)).usage_count) > ((0 as i32))))) {
                    { let __lp = ((&raw mut (*(consumer)).usage_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                }
                if (((*(consumer)).usage_count) == ((0 as i32))) {
                    ((*(consumer)).resource).state = (((3 as i32)) as u32);
                    if ((((save_state) == ((((1 as i32)) as u32)))) || (((ipa3_suspend_resource_no_block(((*(consumer)).resource).name)) != ((0 as i32))))) {
                        ipa_rm_wq_send_suspend_cmd(((*(consumer)).resource).name, save_state, prod_needed_bw);
                        result = ((115 as i32)).wrapping_neg();
                        break '__lbl_bail;
                    }
                    result = ipa_rm_resource_consumer_release_work(consumer, save_state, ((0 as i32)) != 0);
                    break '__lbl_bail;
                } else {
                    if ((((*(consumer)).resource).state) == ((((2 as i32)) as u32))) {
                        ipa_rm_perf_profile_change(((*(consumer)).resource).name);
                    }
                }
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                if (((((dec_usage_count) as i32)) != 0) && ((((*(consumer)).usage_count) > ((0 as i32))))) {
                    { let __lp = ((&raw mut (*(consumer)).usage_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                }
                result = ((115 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            },
        }
    } // label: bail
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s new state: %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_consumer_release\0".as_ptr()) as *const u8), (260 as i32), ipa_rm_resource_str(((*(consumer)).resource).name), ((*(consumer)).resource).state);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d EXIT with %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_consumer_release\0".as_ptr()) as *const u8), (261 as i32), result);
            }
        }
    }
    return result;
    0 as i32
}

// source line 274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_resource_producer_notify_clients(mut producer: *mut ipa_rm_resource_prod, mut event: u32, mut notify_registered_only: bool) {
    let mut reg_info: *mut ipa_rm_notification_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_notification_info);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s event: %d notify_registered_only: %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_producer_notify_clients\0".as_ptr()) as *const u8), (284 as i32), ipa_rm_resource_str(((*(producer)).resource).name), event, ((notify_registered_only) as i32));
            }
        }
    }
    {
        reg_info = { {
}
((((((((*((((&raw mut (*(producer)).event_listeners)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_rm_notification_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa_rm_notification_info = { {
}
(((((((((*(reg_info)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_rm_notification_info) }; reg_info = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(reg_info)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(producer)).event_listeners)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((notify_registered_only) as i32)) != 0) && ((!((*(reg_info)).explicit)))) {
                continue '__kf_loop_1;
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d Notifying %s event: %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_producer_notify_clients\0".as_ptr()) as *const u8), (291 as i32), ipa_rm_resource_str(((*(producer)).resource).name), event);
                    }
                }
            }
            ((((*(reg_info)).reg_params).notify_cb).unwrap_unchecked())(((*(reg_info)).reg_params).user_data, event, (0 as u64));
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d back from client CB\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_producer_notify_clients\0".as_ptr()) as *const u8), (295 as i32));
                    }
                }
            }
        }
    }
}

// source line 299
unsafe extern "C" fn ipa_rm_resource_producer_create(mut resource: *mut *mut ipa_rm_resource, mut producer: *mut *mut ipa_rm_resource_prod, mut create_params: *mut ipa_rm_create_params, mut max_peers: *mut i32) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_bail: {
        '__lbl_register_fail: {
            result = (0 as i32);
            (*(producer)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((56u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((56u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_rm_resource_prod);
            if (((*(producer))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource_prod))) {
                result = ((12 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
            INIT_LIST_HEAD((((&raw mut (*((*(producer)))).event_listeners)) as *mut list_head));
            result = ipa_rm_resource_producer_register((*(producer)), (((&raw mut (*(create_params)).reg_params)) as *mut ipa_rm_register_params), ((0 as i32)) != 0);
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_rm %s:%d ipa_rm_resource_producer_register() failed\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_producer_create\0".as_ptr()) as *const u8), (317 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d ipa_rm_resource_producer_register() failed\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_producer_create\0".as_ptr()) as *const u8), (317 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d ipa_rm_resource_producer_register() failed\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_producer_create\0".as_ptr()) as *const u8), (317 as i32));
                        }
                    }
                }
                break '__lbl_register_fail;
            }
            (*(resource)) = (((*(producer))) as *mut ipa_rm_resource);
            (*((*(resource)))).r#type = (0 as u32);
            (*(max_peers)) = (22 as i32);
            break '__lbl_bail;
        } // label: register_fail
        kfree((((*(producer))) as *const core::ffi::c_void));
    } // label: bail
    return result;
    0 as i32
}

// source line 331
unsafe extern "C" fn ipa_rm_resource_producer_delete(mut producer: *mut ipa_rm_resource_prod) {
    let mut reg_info: *mut ipa_rm_notification_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_notification_info);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut q: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    ipa_rm_resource_producer_release(producer);
    {
        { { let __v: *mut list_head = (*((((&raw mut (*(producer)).event_listeners)) as *mut list_head))).next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; q = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = q; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; q = __v; __v } }; }
            if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (*(producer)).event_listeners)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            reg_info = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_rm_notification_info) };
            list_del(pos);
            kfree(((reg_info) as *const core::ffi::c_void));
        }
    }
}

// source line 347
unsafe extern "C" fn ipa_rm_resource_consumer_create(mut resource: *mut *mut ipa_rm_resource, mut consumer: *mut *mut ipa_rm_resource_cons, mut create_params: *mut ipa_rm_create_params, mut max_peers: *mut i32) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_bail: {
        result = (0 as i32);
        (*(consumer)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((88u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((88u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_rm_resource_cons);
        if (((*(consumer))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource_cons))) {
            result = ((12 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        (*((*(consumer)))).request_resource = (*(create_params)).request_resource;
        (*((*(consumer)))).release_resource = (*(create_params)).release_resource;
        (*(resource)) = (((*(consumer))) as *mut ipa_rm_resource);
        (*((*(resource)))).r#type = (((1 as i32)) as u32);
        init_completion((((&raw mut (*((*(consumer)))).request_consumer_in_progress)) as *mut completion));
        (*(max_peers)) = (22 as i32);
    } // label: bail
    return result;
    0 as i32
}

// source line 378
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_resource_create(mut create_params: *mut ipa_rm_create_params, mut resource: *mut *mut ipa_rm_resource) -> i32 {
    let mut consumer: *mut ipa_rm_resource_cons = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource_cons);
    let mut producer: *mut ipa_rm_resource_prod = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource_prod);
    let mut max_peers: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    '__lbl_bail: {
        '__lbl_peers_alloc_fail: {
            result = (0 as i32);
            if (!(!(create_params).is_null())) {
                result = ((22 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
            if (((((*(create_params)).name) < ((((22 as i32)) as u32)))) && ((((((*(create_params)).name) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
                result = ipa_rm_resource_producer_create(resource, (((&raw mut (producer))) as *mut *mut ipa_rm_resource_prod), create_params, (((&raw mut (max_peers))) as *mut i32));
                if (result) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_rm %s:%d ipa_rm_resource_producer_create failed\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_create\0".as_ptr()) as *const u8), (398 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d ipa_rm_resource_producer_create failed\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_create\0".as_ptr()) as *const u8), (398 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d ipa_rm_resource_producer_create failed\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_create\0".as_ptr()) as *const u8), (398 as i32));
                            }
                        }
                    }
                    break '__lbl_bail;
                }
            } else {
                if (((((*(create_params)).name) < ((((22 as i32)) as u32)))) && ((((((*(create_params)).name) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
                    result = ipa_rm_resource_consumer_create(resource, (((&raw mut (consumer))) as *mut *mut ipa_rm_resource_cons), create_params, (((&raw mut (max_peers))) as *mut i32));
                    if (result) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa_rm %s:%d ipa_rm_resource_producer_create failed\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_create\0".as_ptr()) as *const u8), (407 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d ipa_rm_resource_producer_create failed\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_create\0".as_ptr()) as *const u8), (407 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d ipa_rm_resource_producer_create failed\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_create\0".as_ptr()) as *const u8), (407 as i32));
                                }
                            }
                        }
                        break '__lbl_bail;
                    }
                } else {
                    {
                        { {
}
_printk(((b"\x013ipa_rm %s:%d invalid resource\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_create\0".as_ptr()) as *const u8), (411 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d invalid resource\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_create\0".as_ptr()) as *const u8), (411 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d invalid resource\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_create\0".as_ptr()) as *const u8), (411 as i32));
                            }
                        }
                    }
                    result = ((1 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
            }
            result = ipa_rm_peers_list_create(max_peers, (((&raw mut (*((*(resource)))).peers_list)) as *mut *mut ipa_rm_peers_list));
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_rm %s:%d ipa_rm_peers_list_create failed\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_create\0".as_ptr()) as *const u8), (419 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d ipa_rm_peers_list_create failed\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_create\0".as_ptr()) as *const u8), (419 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d ipa_rm_peers_list_create failed\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_create\0".as_ptr()) as *const u8), (419 as i32));
                        }
                    }
                }
                break '__lbl_peers_alloc_fail;
            }
            (*((*(resource)))).name = (*(create_params)).name;
            (*((*(resource)))).floor_voltage = (*(create_params)).floor_voltage;
            (*((*(resource)))).state = (0 as u32);
            break '__lbl_bail;
        } // label: peers_alloc_fail
        ipa_rm_resource_delete((*(resource)));
    } // label: bail
    return result;
    0 as i32
}

// source line 440
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_resource_delete(mut resource: *mut ipa_rm_resource) -> i32 {
    let mut consumer: *mut ipa_rm_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
    let mut producer: *mut ipa_rm_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
    let mut peers_index: i32 = 0 as i32;
    let mut result: i32 = (0 as i32);
    let mut list_size: i32 = 0 as i32;
    let mut userspace_dep: bool = false;
    if (!(!(resource).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_delete\0".as_ptr()) as *const u8), (450 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_delete\0".as_ptr()) as *const u8), (450 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_delete\0".as_ptr()) as *const u8), (450 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d ENTER with resource %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_delete\0".as_ptr()) as *const u8), (454 as i32), (*(resource)).name);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d ENTER with resource %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_delete\0".as_ptr()) as *const u8), (454 as i32), (*(resource)).name);
            }
        }
    }
    if (((*(resource)).r#type) == ((0 as u32))) {
        if !((*(resource)).peers_list).is_null() {
            list_size = ipa_rm_peers_list_get_size((*(resource)).peers_list);
            {
                peers_index = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = peers_index; let __nv = (__old).wrapping_add(1); peers_index = __nv; __old }; }
                    if !(((peers_index) < (list_size))) { break '__kf_loop_1; }
                    consumer = ipa_rm_peers_list_get_resource(peers_index, (*(resource)).peers_list);
                    if !(consumer).is_null() {
                        userspace_dep = ipa_rm_peers_list_get_userspace_dep(peers_index, (*(resource)).peers_list);
                        ipa_rm_resource_delete_dependency(resource, consumer, userspace_dep);
                    }
                }
            }
        }
        ipa_rm_resource_producer_delete(((resource) as *mut ipa_rm_resource_prod));
    } else {
        if (((*(resource)).r#type) == ((((1 as i32)) as u32))) {
            if !((*(resource)).peers_list).is_null() {
                list_size = ipa_rm_peers_list_get_size((*(resource)).peers_list);
                {
                    peers_index = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = peers_index; let __nv = (__old).wrapping_add(1); peers_index = __nv; __old }; }
                        if !(((peers_index) < (list_size))) { break '__kf_loop_2; }
                        producer = ipa_rm_peers_list_get_resource(peers_index, (*(resource)).peers_list);
                        if !(producer).is_null() {
                            userspace_dep = ipa_rm_peers_list_get_userspace_dep(peers_index, (*(resource)).peers_list);
                            ipa_rm_resource_delete_dependency(producer, resource, userspace_dep);
                        }
                    }
                }
            }
        }
    }
    ipa_rm_peers_list_delete((*(resource)).peers_list);
    kfree(((resource) as *const core::ffi::c_void));
    return result;
}

// source line 519
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_resource_producer_register(mut producer: *mut ipa_rm_resource_prod, mut reg_params: *mut ipa_rm_register_params, mut explicit: bool) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut reg_info: *mut ipa_rm_notification_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_notification_info);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_bail: {
        result = (0 as i32);
        if (((!(!(producer).is_null()))) || ((!(!(reg_params).is_null())))) {
            {
                { {
}
_printk(((b"\x013ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_producer_register\0".as_ptr()) as *const u8), (528 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_producer_register\0".as_ptr()) as *const u8), (528 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_producer_register\0".as_ptr()) as *const u8), (528 as i32));
                    }
                }
            }
            result = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        {
            pos = (*((((&raw mut (*(producer)).event_listeners)) as *mut list_head))).next;
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(pos)).next; pos = __v; __v }; }
                if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (*(producer)).event_listeners)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                reg_info = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_rm_notification_info) };
                if ((((match (((*(reg_info)).reg_params).notify_cb) { Some(__f) => __f as usize, None => 0usize }) as u64)) == (((match ((*(reg_params)).notify_cb) { Some(__f) => __f as usize, None => 0usize }) as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipa_rm %s:%d already registered\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_producer_register\0".as_ptr()) as *const u8), (539 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d already registered\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_producer_register\0".as_ptr()) as *const u8), (539 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d already registered\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_producer_register\0".as_ptr()) as *const u8), (539 as i32));
                            }
                        }
                    }
                    result = ((1 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
            }
        }
        reg_info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_rm_notification_info);
        if ((reg_info) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_notification_info))) {
            result = ((12 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        ((*(reg_info)).reg_params).user_data = (*(reg_params)).user_data;
        ((*(reg_info)).reg_params).notify_cb = (*(reg_params)).notify_cb;
        (*(reg_info)).explicit = explicit;
        INIT_LIST_HEAD((((&raw mut (*(reg_info)).link)) as *mut list_head));
        list_add((((&raw mut (*(reg_info)).link)) as *mut list_head), (((&raw mut (*(producer)).event_listeners)) as *mut list_head));
    } // label: bail
    return result;
    0 as i32
}

// source line 573
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_resource_producer_deregister(mut producer: *mut ipa_rm_resource_prod, mut reg_params: *mut ipa_rm_register_params) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut reg_info: *mut ipa_rm_notification_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_notification_info);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut q: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    '__lbl_bail: {
        result = ((22 as i32)).wrapping_neg();
        if (((!(!(producer).is_null()))) || ((!(!(reg_params).is_null())))) {
            {
                { {
}
_printk(((b"\x013ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_producer_deregister\0".as_ptr()) as *const u8), (581 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_producer_deregister\0".as_ptr()) as *const u8), (581 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_producer_deregister\0".as_ptr()) as *const u8), (581 as i32));
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        {
            { { let __v: *mut list_head = (*((((&raw mut (*(producer)).event_listeners)) as *mut list_head))).next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; q = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = q; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; q = __v; __v } }; }
                if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (*(producer)).event_listeners)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                reg_info = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_rm_notification_info) };
                if ((((match (((*(reg_info)).reg_params).notify_cb) { Some(__f) => __f as usize, None => 0usize }) as u64)) == (((match ((*(reg_params)).notify_cb) { Some(__f) => __f as usize, None => 0usize }) as u64))) {
                    list_del(pos);
                    kfree(((reg_info) as *const core::ffi::c_void));
                    result = (0 as i32);
                    break '__lbl_bail;
                }
            }
        }
    } // label: bail
    return result;
    0 as i32
}

// source line 609
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_resource_add_dependency(mut resource: *mut ipa_rm_resource, mut depends_on: *mut ipa_rm_resource, mut userspace_dep: bool) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut consumer_result: i32 = 0 as i32;
    let mut add_dep_by_userspace: bool = false;
    let mut prev_state: u32 = 0 as u32;
    '__lbl_bail: {
        result = (0 as i32);
        if (((!(!(resource).is_null()))) || ((!(!(depends_on).is_null())))) {
            {
                { {
}
_printk(((b"\x013ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_add_dependency\0".as_ptr()) as *const u8), (618 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_add_dependency\0".as_ptr()) as *const u8), (618 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_add_dependency\0".as_ptr()) as *const u8), (618 as i32));
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if ipa_rm_peers_list_check_dependency((*(resource)).peers_list, (*(resource)).name, (*(depends_on)).peers_list, (*(depends_on)).name, (((&raw mut (add_dep_by_userspace))) as *mut bool)) {
            {
                { {
}
_printk(((b"\x013ipa_rm %s:%d dependency already exists, added by %s\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_add_dependency\0".as_ptr()) as *const u8), (628 as i32), (if (((add_dep_by_userspace) as i32)) != 0 { ((b"userspace\0".as_ptr()) as *mut u8) } else { ((b"kernel\0".as_ptr()) as *mut u8) })) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d dependency already exists, added by %s\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_add_dependency\0".as_ptr()) as *const u8), (628 as i32), (if (((add_dep_by_userspace) as i32)) != 0 { ((b"userspace\0".as_ptr()) as *mut u8) } else { ((b"kernel\0".as_ptr()) as *mut u8) }));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d dependency already exists, added by %s\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_add_dependency\0".as_ptr()) as *const u8), (628 as i32), (if (((add_dep_by_userspace) as i32)) != 0 { ((b"userspace\0".as_ptr()) as *mut u8) } else { ((b"kernel\0".as_ptr()) as *mut u8) }));
                    }
                }
            }
            return ((17 as i32)).wrapping_neg();
        }
        ipa_rm_peers_list_add_peer((*(resource)).peers_list, depends_on, userspace_dep);
        ipa_rm_peers_list_add_peer((*(depends_on)).peers_list, resource, userspace_dep);
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d %s state: %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_add_dependency\0".as_ptr()) as *const u8), (637 as i32), ipa_rm_resource_str((*(resource)).name), (*(resource)).state);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s state: %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_add_dependency\0".as_ptr()) as *const u8), (637 as i32), ipa_rm_resource_str((*(resource)).name), (*(resource)).state);
                }
            }
        }
        { let __lp = ((&raw mut (*(resource)).needed_bw)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(depends_on)).max_bw); *__lp = __nv; __nv };
        match (((*(resource)).state) as i128) {
            0 | 3 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            2 | 1 => '__kf_sw_1: {
                {
                    prev_state = (*(resource)).state;
                    (*(resource)).state = (((1 as i32)) as u32);
                    { let __lp = ((&raw mut (*(((resource) as *mut ipa_rm_resource_prod))).pending_request)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    consumer_result = ipa_rm_resource_consumer_request(((depends_on) as *mut ipa_rm_resource_cons), (*(resource)).max_bw, ((1 as i32)) != 0, ((0 as i32)) != 0);
                    if ((consumer_result) != (((115 as i32)).wrapping_neg())) {
                        (*(resource)).state = prev_state;
                        { let __lp = ((&raw mut (*(((resource) as *mut ipa_rm_resource_prod))).pending_request)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                        ipa_rm_perf_profile_change((*(resource)).name);
                    }
                    result = consumer_result;
                    break '__kf_sw_1;
                }
            },
            _ => '__kf_sw_1: {
                {
                    { {
}
_printk(((b"\x013ipa_rm %s:%d invalid state\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_add_dependency\0".as_ptr()) as *const u8), (666 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d invalid state\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_add_dependency\0".as_ptr()) as *const u8), (666 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d invalid state\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_add_dependency\0".as_ptr()) as *const u8), (666 as i32));
                        }
                    }
                }
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            },
        }
    } // label: bail
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d %s new state: %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_add_dependency\0".as_ptr()) as *const u8), (672 as i32), ipa_rm_resource_str((*(resource)).name), (*(resource)).state);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s new state: %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_add_dependency\0".as_ptr()) as *const u8), (672 as i32), ipa_rm_resource_str((*(resource)).name), (*(resource)).state);
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d EXIT with %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_add_dependency\0".as_ptr()) as *const u8), (673 as i32), result);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d EXIT with %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_add_dependency\0".as_ptr()) as *const u8), (673 as i32), result);
            }
        }
    }
    return result;
    0 as i32
}

// source line 688
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_resource_delete_dependency(mut resource: *mut ipa_rm_resource, mut depends_on: *mut ipa_rm_resource, mut userspace_dep: bool) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut state_changed: bool = false;
    let mut release_consumer: bool = false;
    let mut evt: u32 = 0 as u32;
    let mut add_dep_by_userspace: bool = false;
    '__lbl_bail: {
        result = (0 as i32);
        state_changed = ((0 as i32)) != 0;
        release_consumer = ((0 as i32)) != 0;
        if (((!(!(resource).is_null()))) || ((!(!(depends_on).is_null())))) {
            {
                { {
}
_printk(((b"\x013ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_delete_dependency\0".as_ptr()) as *const u8), (699 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_delete_dependency\0".as_ptr()) as *const u8), (699 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_delete_dependency\0".as_ptr()) as *const u8), (699 as i32));
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (!(ipa_rm_peers_list_check_dependency((*(resource)).peers_list, (*(resource)).name, (*(depends_on)).peers_list, (*(depends_on)).name, (((&raw mut (add_dep_by_userspace))) as *mut bool)))) {
            {
                { {
}
_printk(((b"\x013ipa_rm %s:%d dependency does not exist\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_delete_dependency\0".as_ptr()) as *const u8), (708 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d dependency does not exist\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_delete_dependency\0".as_ptr()) as *const u8), (708 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d dependency does not exist\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_delete_dependency\0".as_ptr()) as *const u8), (708 as i32));
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if ((((add_dep_by_userspace) as i32)) != (((userspace_dep) as i32))) {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d dependency was added by %s\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_delete_dependency\0".as_ptr()) as *const u8), (718 as i32), (if (((add_dep_by_userspace) as i32)) != 0 { ((b"userspace\0".as_ptr()) as *mut u8) } else { ((b"kernel\0".as_ptr()) as *mut u8) }));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d dependency was added by %s\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_delete_dependency\0".as_ptr()) as *const u8), (718 as i32), (if (((add_dep_by_userspace) as i32)) != 0 { ((b"userspace\0".as_ptr()) as *mut u8) } else { ((b"kernel\0".as_ptr()) as *mut u8) }));
                    }
                }
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d ignore request to delete dependency by %s\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_delete_dependency\0".as_ptr()) as *const u8), (720 as i32), (if (((userspace_dep) as i32)) != 0 { ((b"userspace\0".as_ptr()) as *mut u8) } else { ((b"kernel\0".as_ptr()) as *mut u8) }));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d ignore request to delete dependency by %s\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_delete_dependency\0".as_ptr()) as *const u8), (720 as i32), (if (((userspace_dep) as i32)) != 0 { ((b"userspace\0".as_ptr()) as *mut u8) } else { ((b"kernel\0".as_ptr()) as *mut u8) }));
                    }
                }
            }
            return (0 as i32);
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d %s state: %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_delete_dependency\0".as_ptr()) as *const u8), (725 as i32), ipa_rm_resource_str((*(resource)).name), (*(resource)).state);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s state: %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_delete_dependency\0".as_ptr()) as *const u8), (725 as i32), ipa_rm_resource_str((*(resource)).name), (*(resource)).state);
                }
            }
        }
        { let __lp = ((&raw mut (*(resource)).needed_bw)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((*(depends_on)).max_bw); *__lp = __nv; __nv };
        match (((*(resource)).state) as i128) {
            0 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                ipa_rm_perf_profile_change((*(resource)).name);
                release_consumer = ((1 as i32)) != 0;
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                if (((*(((resource) as *mut ipa_rm_resource_prod))).pending_release) > ((0 as i32))) {
                    { let __lp = ((&raw mut (*(((resource) as *mut ipa_rm_resource_prod))).pending_release)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                }
                if (((((*(depends_on)).state) == ((((3 as i32)) as u32)))) && ((((*(((resource) as *mut ipa_rm_resource_prod))).pending_release) == ((0 as i32))))) {
                    (*(resource)).state = (0 as u32);
                    state_changed = ((1 as i32)) != 0;
                    evt = (((1 as i32)) as u32);
                    ipa_rm_perf_profile_change((*(resource)).name);
                }
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                release_consumer = ((1 as i32)) != 0;
                if (((*(((resource) as *mut ipa_rm_resource_prod))).pending_request) > ((0 as i32))) {
                    { let __lp = ((&raw mut (*(((resource) as *mut ipa_rm_resource_prod))).pending_request)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                }
                if (((((*(depends_on)).state) == ((((1 as i32)) as u32)))) && ((((*(((resource) as *mut ipa_rm_resource_prod))).pending_request) == ((0 as i32))))) {
                    (*(resource)).state = (((2 as i32)) as u32);
                    state_changed = ((1 as i32)) != 0;
                    evt = (0 as u32);
                    ipa_rm_perf_profile_change((*(resource)).name);
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                result = ((22 as i32)).wrapping_neg();
                break '__lbl_bail;
            },
        }
        if state_changed {
            ipa_rm_wq_send_cmd((0 as u32), (*(resource)).name, evt, ((0 as i32)) != 0);
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d %s new state: %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_delete_dependency\0".as_ptr()) as *const u8), (775 as i32), ipa_rm_resource_str((*(resource)).name), (*(resource)).state);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s new state: %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_delete_dependency\0".as_ptr()) as *const u8), (775 as i32), ipa_rm_resource_str((*(resource)).name), (*(resource)).state);
                }
            }
        }
        ipa_rm_peers_list_remove_peer((*(resource)).peers_list, (*(depends_on)).name);
        ipa_rm_peers_list_remove_peer((*(depends_on)).peers_list, (*(resource)).name);
        if release_consumer {
            ipa_rm_resource_consumer_release(((depends_on) as *mut ipa_rm_resource_cons), (*(resource)).max_bw, ((1 as i32)) != 0);
        }
    } // label: bail
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d EXIT with %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_delete_dependency\0".as_ptr()) as *const u8), (786 as i32), result);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d EXIT with %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_delete_dependency\0".as_ptr()) as *const u8), (786 as i32), result);
            }
        }
    }
    return result;
    0 as i32
}

// source line 797
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_resource_producer_request(mut producer: *mut ipa_rm_resource_prod) -> i32 {
    let mut peers_index: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut consumer: *mut ipa_rm_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
    let mut consumer_result: i32 = 0 as i32;
    let mut state: u32 = 0 as u32;
    '__lbl_bail: {
        '__lbl_unlock_and_bail: {
            result = (0 as i32);
            state = ((*(producer)).resource).state;
            match ((((*(producer)).resource).state) as i128) {
                0 | 3 => '__kf_sw_1: {
                    ((*(producer)).resource).state = (((1 as i32)) as u32);
                    break '__kf_sw_1;
                },
                2 => '__kf_sw_1: {
                    break '__lbl_unlock_and_bail;
                },
                1 => '__kf_sw_1: {
                    result = ((115 as i32)).wrapping_neg();
                    break '__lbl_unlock_and_bail;
                },
                _ => '__kf_sw_1: {
                    result = ((22 as i32)).wrapping_neg();
                    break '__lbl_unlock_and_bail;
                },
            }
            (*(producer)).pending_request = (0 as i32);
            {
                peers_index = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = peers_index; let __nv = (__old).wrapping_add(1); peers_index = __nv; __old }; }
                    if !(((peers_index) < (ipa_rm_peers_list_get_size(((*(producer)).resource).peers_list)))) { break '__kf_loop_2; }
                    consumer = ipa_rm_peers_list_get_resource(peers_index, ((*(producer)).resource).peers_list);
                    if !(consumer).is_null() {
                        { let __lp = ((&raw mut (*(producer)).pending_request)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        consumer_result = ipa_rm_resource_consumer_request(((consumer) as *mut ipa_rm_resource_cons), ((*(producer)).resource).max_bw, ((1 as i32)) != 0, ((0 as i32)) != 0);
                        if ((consumer_result) == (((115 as i32)).wrapping_neg())) {
                            result = ((115 as i32)).wrapping_neg();
                        } else {
                            { let __lp = ((&raw mut (*(producer)).pending_request)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                            if ((consumer_result) != ((0 as i32))) {
                                result = consumer_result;
                                break '__lbl_bail;
                            }
                        }
                    }
                }
            }
            if (((*(producer)).pending_request) == ((0 as i32))) {
                ((*(producer)).resource).state = (((2 as i32)) as u32);
                ipa_rm_perf_profile_change(((*(producer)).resource).name);
                ipa_rm_wq_send_cmd((0 as u32), ((*(producer)).resource).name, (0 as u32), ((1 as i32)) != 0);
                result = (0 as i32);
            }
        } // label: unlock_and_bail
        if ((state) != (((*(producer)).resource).state)) {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s state changed %d->%d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_producer_request\0".as_ptr()) as *const u8), (860 as i32), ipa_rm_resource_str(((*(producer)).resource).name), state, ((*(producer)).resource).state);
                }
            }
        }
    } // label: bail
    return result;
    0 as i32
}

// source line 872
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_resource_producer_release(mut producer: *mut ipa_rm_resource_prod) -> i32 {
    let mut peers_index: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut consumer: *mut ipa_rm_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
    let mut consumer_result: i32 = 0 as i32;
    let mut state: u32 = 0 as u32;
    '__lbl_bail: {
        result = (0 as i32);
        state = ((*(producer)).resource).state;
        match ((((*(producer)).resource).state) as i128) {
            0 => '__kf_sw_1: {
                break '__lbl_bail;
            },
            2 | 1 => '__kf_sw_1: {
                ((*(producer)).resource).state = (((3 as i32)) as u32);
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                result = ((115 as i32)).wrapping_neg();
                break '__lbl_bail;
            },
            _ => '__kf_sw_1: {
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            },
        }
        (*(producer)).pending_release = (0 as i32);
        {
            peers_index = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = peers_index; let __nv = (__old).wrapping_add(1); peers_index = __nv; __old }; }
                if !(((peers_index) < (ipa_rm_peers_list_get_size(((*(producer)).resource).peers_list)))) { break '__kf_loop_2; }
                consumer = ipa_rm_peers_list_get_resource(peers_index, ((*(producer)).resource).peers_list);
                if !(consumer).is_null() {
                    { let __lp = ((&raw mut (*(producer)).pending_release)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    consumer_result = ipa_rm_resource_consumer_release(((consumer) as *mut ipa_rm_resource_cons), ((*(producer)).resource).max_bw, ((1 as i32)) != 0);
                    { let __lp = ((&raw mut (*(producer)).pending_release)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                }
            }
        }
        if (((*(producer)).pending_release) == ((0 as i32))) {
            ((*(producer)).resource).state = (0 as u32);
            ipa_rm_perf_profile_change(((*(producer)).resource).name);
            ipa_rm_wq_send_cmd((0 as u32), ((*(producer)).resource).name, (((1 as i32)) as u32), ((1 as i32)) != 0);
        }
    } // label: bail
    if ((state) != (((*(producer)).resource).state)) {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s state changed %d->%d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_producer_release\0".as_ptr()) as *const u8), (926 as i32), ipa_rm_resource_str(((*(producer)).resource).name), state, ((*(producer)).resource).state);
            }
        }
    }
    return result;
    0 as i32
}

// source line 931
unsafe extern "C" fn ipa_rm_resource_producer_handle_cb(mut producer: *mut ipa_rm_resource_prod, mut event: u32) {
    '__lbl_bail: {
        '__lbl_unlock_and_bail: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s state: %d event: %d pending_request: %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_producer_handle_cb\0".as_ptr()) as *const u8), (939 as i32), ipa_rm_resource_str(((*(producer)).resource).name), ((*(producer)).resource).state, event, (*(producer)).pending_request);
                    }
                }
            }
            match ((((*(producer)).resource).state) as i128) {
                1 => '__kf_sw_1: {
                    if ((event) != ((0 as u32))) {
                        break '__lbl_unlock_and_bail;
                    }
                    if (((*(producer)).pending_request) > ((0 as i32))) {
                        { let __lp = ((&raw mut (*(producer)).pending_request)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                        if (((*(producer)).pending_request) == ((0 as i32))) {
                            ((*(producer)).resource).state = (((2 as i32)) as u32);
                            ipa_rm_perf_profile_change(((*(producer)).resource).name);
                            ipa_rm_resource_producer_notify_clients(producer, (0 as u32), ((0 as i32)) != 0);
                            break '__lbl_bail;
                        }
                    }
                    break '__kf_sw_1;
                },
                3 => '__kf_sw_1: {
                    if ((event) != ((((1 as i32)) as u32))) {
                        break '__lbl_unlock_and_bail;
                    }
                    if (((*(producer)).pending_release) > ((0 as i32))) {
                        { let __lp = ((&raw mut (*(producer)).pending_release)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                        if (((*(producer)).pending_release) == ((0 as i32))) {
                            ((*(producer)).resource).state = (0 as u32);
                            ipa_rm_perf_profile_change(((*(producer)).resource).name);
                            ipa_rm_resource_producer_notify_clients(producer, (((1 as i32)) as u32), ((0 as i32)) != 0);
                            break '__lbl_bail;
                        }
                    }
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    break '__lbl_unlock_and_bail;
                },
            }
        } // label: unlock_and_bail
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s new state: %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_producer_handle_cb\0".as_ptr()) as *const u8), (986 as i32), ipa_rm_resource_str(((*(producer)).resource).name), ((*(producer)).resource).state);
                }
            }
        }
    } // label: bail
    return;
}

// source line 997
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_resource_consumer_handle_cb(mut consumer: *mut ipa_rm_resource_cons, mut event: u32) {
    let mut peers_index: i32 = 0 as i32;
    let mut producer: *mut ipa_rm_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
    '__lbl_bail: {
        if (!(!(consumer).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_consumer_handle_cb\0".as_ptr()) as *const u8), (1004 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_consumer_handle_cb\0".as_ptr()) as *const u8), (1004 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_consumer_handle_cb\0".as_ptr()) as *const u8), (1004 as i32));
                    }
                }
            }
            return;
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s state: %d event: %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_consumer_handle_cb\0".as_ptr()) as *const u8), (1010 as i32), ipa_rm_resource_str(((*(consumer)).resource).name), ((*(consumer)).resource).state, event);
                }
            }
        }
        match ((((*(consumer)).resource).state) as i128) {
            1 => '__kf_sw_1: {
                if ((event) == ((((1 as i32)) as u32))) {
                    break '__lbl_bail;
                }
                ((*(consumer)).resource).state = (((2 as i32)) as u32);
                ipa_rm_perf_profile_change(((*(consumer)).resource).name);
                ipa3_resume_resource(((*(consumer)).resource).name);
                complete_all((((&raw mut (*(consumer)).request_consumer_in_progress)) as *mut completion));
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                if ((event) == ((0 as u32))) {
                    break '__lbl_bail;
                }
                ((*(consumer)).resource).state = (0 as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__lbl_bail;
            },
        }
        {
            peers_index = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = peers_index; let __nv = (__old).wrapping_add(1); peers_index = __nv; __old }; }
                if !(((peers_index) < (ipa_rm_peers_list_get_size(((*(consumer)).resource).peers_list)))) { break '__kf_loop_2; }
                producer = ipa_rm_peers_list_get_resource(peers_index, ((*(consumer)).resource).peers_list);
                if !(producer).is_null() {
                    ipa_rm_resource_producer_handle_cb(((producer) as *mut ipa_rm_resource_prod), event);
                }
            }
        }
        return;
    } // label: bail
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s new state: %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_consumer_handle_cb\0".as_ptr()) as *const u8), (1049 as i32), ipa_rm_resource_str(((*(consumer)).resource).name), ((*(consumer)).resource).state);
            }
        }
    }
}

// source line 1062
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_resource_set_perf_profile(mut resource: *mut ipa_rm_resource, mut profile: *mut ipa_rm_perf_profile) -> i32 {
    let mut peers_index: i32 = 0 as i32;
    let mut peer: *mut ipa_rm_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
    if (((!(!(resource).is_null()))) || ((!(!(profile).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_set_perf_profile\0".as_ptr()) as *const u8), (1069 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_set_perf_profile\0".as_ptr()) as *const u8), (1069 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_set_perf_profile\0".as_ptr()) as *const u8), (1069 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(profile)).max_supported_bandwidth_mbps) == ((*(resource)).max_bw)) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d same profile\n\0".as_ptr()) as *const u8), ((b"ipa_rm_resource_set_perf_profile\0".as_ptr()) as *const u8), (1074 as i32));
                }
            }
        }
        return (0 as i32);
    }
    if (((((((*(resource)).r#type) == ((0 as u32)))) && ((((((*(resource)).state) == ((((2 as i32)) as u32)))) || ((((*(resource)).state) == ((((1 as i32)) as u32)))))))) || ((((*(resource)).r#type) == ((((1 as i32)) as u32))))) {
        {
            peers_index = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = peers_index; let __nv = (__old).wrapping_add(1); peers_index = __nv; __old }; }
                if !(((peers_index) < (ipa_rm_peers_list_get_size((*(resource)).peers_list)))) { break '__kf_loop_1; }
                peer = ipa_rm_peers_list_get_resource(peers_index, (*(resource)).peers_list);
                if (!(!(peer).is_null())) {
                    continue '__kf_loop_1;
                }
                { let __lp = ((&raw mut (*(peer)).needed_bw)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((*(resource)).max_bw); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(peer)).needed_bw)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(profile)).max_supported_bandwidth_mbps); *__lp = __nv; __nv };
                if (((*(peer)).state) == ((((2 as i32)) as u32))) {
                    ipa_rm_perf_profile_change((*(peer)).name);
                }
            }
        }
    }
    (*(resource)).max_bw = (*(profile)).max_supported_bandwidth_mbps;
    if (((*(resource)).state) == ((((2 as i32)) as u32))) {
        ipa_rm_perf_profile_change((*(resource)).name);
    }
    return (0 as i32);
}

// source line 1116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_resource_producer_print_stat(mut resource: *mut ipa_rm_resource, mut buf: *mut u8, mut size: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut nbytes: i32 = 0 as i32;
    let mut cnt: i32 = (0 as i32);
    let mut consumer: *mut ipa_rm_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
    if (((!(!(buf).is_null()))) || (((size) < ((0 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    nbytes = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ipa_rm_resource_str((*(resource)).name));
    { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
    nbytes = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"[%d, \0".as_ptr()) as *const u8), (*(resource)).max_bw);
    { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
    match (((*(resource)).state) as i128) {
        0 => '__kf_sw_1: {
            nbytes = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"Released] -> \0".as_ptr()) as *const u8));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            nbytes = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"Request In Progress] -> \0".as_ptr()) as *const u8));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            nbytes = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"Granted] -> \0".as_ptr()) as *const u8));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            nbytes = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"Release In Progress] -> \0".as_ptr()) as *const u8));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((1 as i32)).wrapping_neg();
        },
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((*((*(resource)).peers_list)).max_peers))) { break '__kf_loop_2; }
            consumer = ipa_rm_peers_list_get_resource(i, (*(resource)).peers_list);
            if !(consumer).is_null() {
                nbytes = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ipa_rm_resource_str((*(consumer)).name));
                { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                nbytes = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"[%d, \0".as_ptr()) as *const u8), (*(consumer)).max_bw);
                { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                match (((*(consumer)).state) as i128) {
                    0 => '__kf_sw_3: {
                        nbytes = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"Released], \0".as_ptr()) as *const u8));
                        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                        break '__kf_sw_3;
                    },
                    1 => '__kf_sw_3: {
                        nbytes = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"Request In Progress], \0".as_ptr()) as *const u8));
                        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                        break '__kf_sw_3;
                    },
                    2 => '__kf_sw_3: {
                        nbytes = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"Granted], \0".as_ptr()) as *const u8));
                        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                        break '__kf_sw_3;
                    },
                    3 => '__kf_sw_3: {
                        nbytes = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"Release In Progress], \0".as_ptr()) as *const u8));
                        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                        break '__kf_sw_3;
                    },
                    _ => '__kf_sw_3: {
                        return ((1 as i32)).wrapping_neg();
                    },
                }
            }
        }
    }
    nbytes = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"\n\0".as_ptr()) as *const u8));
    { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
    return cnt;
}

