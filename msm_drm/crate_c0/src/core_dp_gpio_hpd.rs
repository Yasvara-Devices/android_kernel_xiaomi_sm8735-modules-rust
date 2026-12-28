// ===========================================================================
// LAYER 1: Module Core Logic — dp_gpio_hpd
// Source: qcom/opensource/display-drivers/msm/dp/dp_gpio_hpd.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 33
unsafe extern "C" fn dp_gpio_hpd_connect(mut gpio_hpd: *mut dp_gpio_hpd_private, mut hpd: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(gpio_hpd).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_gpio_hpd_connect\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ((*(gpio_hpd)).base).hpd_high = hpd;
        ((*(gpio_hpd)).base).alt_mode_cfg_done = hpd;
        ((*(gpio_hpd)).base).hpd_irq = ((0 as i32)) != 0;
        if (((((!(!((*(gpio_hpd)).cb).is_null()))) || ((!(((*((*(gpio_hpd)).cb)).configure).is_some()))))) || ((!(((*((*(gpio_hpd)).cb)).disconnect).is_some())))) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]invalid cb\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid cb\n\0".as_ptr()) as *const u8), ((b"dp_gpio_hpd_connect\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if hpd {
            rc = (((*((*(gpio_hpd)).cb)).configure).unwrap_unchecked())((*(gpio_hpd)).dev);
        } else {
            rc = (((*((*(gpio_hpd)).cb)).disconnect).unwrap_unchecked())((*(gpio_hpd)).dev);
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 64
unsafe extern "C" fn dp_gpio_hpd_attention(mut gpio_hpd: *mut dp_gpio_hpd_private) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(gpio_hpd).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_gpio_hpd_attention\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ((*(gpio_hpd)).base).hpd_irq = ((1 as i32)) != 0;
        if ((!((*(gpio_hpd)).cb).is_null()) && (((*((*(gpio_hpd)).cb)).attention).is_some())) {
            rc = (((*((*(gpio_hpd)).cb)).attention).unwrap_unchecked())((*(gpio_hpd)).dev);
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 83
unsafe extern "C" fn dp_gpio_isr(mut unused: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut gpio_hpd: *mut dp_gpio_hpd_private = ((data) as *mut dp_gpio_hpd_private);
    let mut disconnect_timeout_retry: u32 = (((50 as i32)) as u32);
    let mut hpd: bool = false;
    let mut i: i32 = 0 as i32;
    if (!(!(gpio_hpd).is_null())) {
        return (0 as u32);
    }
    hpd = (gpio_get_value_cansleep(((*(gpio_hpd)).gpio_cfg).gpio)) != 0;
    if (((!((*(gpio_hpd)).hpd))) && ((((hpd) as i32)) != 0)) {
        (*(gpio_hpd)).hpd = ((1 as i32)) != 0;
        queue_delayed_work(system_wq, (((&raw mut (*(gpio_hpd)).work)) as *mut delayed_work), (0 as u64));
        return (((1 as i32)) as u32);
    }
    if (!((*(gpio_hpd)).hpd)) {
        return (((1 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (disconnect_timeout_retry))) { break '__kf_loop_1; }
            if hpd {
                dp_gpio_hpd_attention(gpio_hpd);
                return (((1 as i32)) as u32);
            }
            usleep_range((((2000 as i32)) as u64), (((2100 as i32)) as u64));
            hpd = (gpio_get_value_cansleep(((*(gpio_hpd)).gpio_cfg).gpio)) != 0;
        }
    }
    (*(gpio_hpd)).hpd = ((0 as i32)) != 0;
    queue_delayed_work(system_wq, (((&raw mut (*(gpio_hpd)).work)) as *mut delayed_work), (0 as u64));
    return (((1 as i32)) as u32);
}

// source line 123
unsafe extern "C" fn dp_gpio_hpd_work(mut work: *mut work_struct) {
    let mut dw: *mut delayed_work = to_delayed_work(work);
    let mut gpio_hpd: *mut dp_gpio_hpd_private = { {
}
(((((((dw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((120 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_gpio_hpd_private) };
    let mut ret: i32 = 0 as i32;
    if (*(gpio_hpd)).hpd {
        devm_free_irq((*(gpio_hpd)).dev, (((*(gpio_hpd)).irq) as u32), ((gpio_hpd) as *mut core::ffi::c_void));
        ret = devm_request_threaded_irq((*(gpio_hpd)).dev, (((*(gpio_hpd)).irq) as u32), (Option::<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>::None), Some(dp_gpio_isr), (((8194 as i32)) as u64), ((b"dp-gpio-intp\0".as_ptr()) as *const u8), ((gpio_hpd) as *mut core::ffi::c_void));
        dp_gpio_hpd_connect(gpio_hpd, ((1 as i32)) != 0);
    } else {
        devm_free_irq((*(gpio_hpd)).dev, (((*(gpio_hpd)).irq) as u32), ((gpio_hpd) as *mut core::ffi::c_void));
        ret = devm_request_threaded_irq((*(gpio_hpd)).dev, (((*(gpio_hpd)).irq) as u32), (Option::<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>::None), Some(dp_gpio_isr), (((8193 as i32)) as u64), ((b"dp-gpio-intp\0".as_ptr()) as *const u8), ((gpio_hpd) as *mut core::ffi::c_void));
        dp_gpio_hpd_connect(gpio_hpd, ((0 as i32)) != 0);
    }
    if ((ret) < ((0 as i32))) {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Cannot claim IRQ dp-gpio-intp\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Cannot claim IRQ dp-gpio-intp\n\0".as_ptr()) as *const u8), ((b"dp_gpio_hpd_work\0".as_ptr()) as *const u8), (*(get_current())).pid) };
    }
}

// source line 154
unsafe extern "C" fn dp_gpio_hpd_simulate_connect(mut dp_hpd: *mut dp_hpd, mut hpd: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut gpio_hpd: *mut dp_gpio_hpd_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_gpio_hpd_private);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(dp_hpd).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_gpio_hpd_simulate_connect\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        gpio_hpd = { {
}
(((((((dp_hpd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_gpio_hpd_private) };
        dp_gpio_hpd_connect(gpio_hpd, hpd);
    } // label: error
    return rc;
    0 as i32
}

// source line 172
unsafe extern "C" fn dp_gpio_hpd_simulate_attention(mut dp_hpd: *mut dp_hpd, mut vdo: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut gpio_hpd: *mut dp_gpio_hpd_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_gpio_hpd_private);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(dp_hpd).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_gpio_hpd_simulate_attention\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        gpio_hpd = { {
}
(((((((dp_hpd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_gpio_hpd_private) };
        dp_gpio_hpd_attention(gpio_hpd);
    } // label: error
    return rc;
    0 as i32
}

// source line 190
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_gpio_hpd_register(mut dp_hpd: *mut dp_hpd) -> i32 {
    let mut gpio_hpd: *mut dp_gpio_hpd_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_gpio_hpd_private);
    let mut edge: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    if (!(!(dp_hpd).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    gpio_hpd = { {
}
(((((((dp_hpd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_gpio_hpd_private) };
    (*(gpio_hpd)).hpd = (gpio_get_value_cansleep(((*(gpio_hpd)).gpio_cfg).gpio)) != 0;
    edge = (if ((((*(gpio_hpd)).hpd) as i32)) != 0 { (2 as i32) } else { (1 as i32) });
    rc = devm_request_threaded_irq((*(gpio_hpd)).dev, (((*(gpio_hpd)).irq) as u32), (Option::<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>::None), Some(dp_gpio_isr), ((((edge) | ((8192 as i32)))) as u64), ((b"dp-gpio-intp\0".as_ptr()) as *const u8), ((gpio_hpd) as *mut core::ffi::c_void));
    if (rc) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Failed to request INTP threaded IRQ: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Failed to request INTP threaded IRQ: %d\n\0".as_ptr()) as *const u8), ((b"dp_gpio_hpd_register\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
        }
        return rc;
    }
    if (*(gpio_hpd)).hpd {
        queue_delayed_work(system_wq, (((&raw mut (*(gpio_hpd)).work)) as *mut delayed_work), (0 as u64));
    }
    return rc;
}

// source line 219
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_gpio_hpd_get(mut dev: *mut device, mut cb: *mut dp_hpd_cb) -> *mut dp_hpd {
    let mut rc: i32 = 0 as i32;
    let mut hpd_gpio_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut gpio_hpd: *mut dp_gpio_hpd_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_gpio_hpd_private);
    let mut pinctrl: dp_pinctrl = core::mem::zeroed::<dp_pinctrl>();
    let mut gpio: u32 = 0 as u32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_error: {
        '__lbl_gpio_error: {
            rc = (0 as i32);
            hpd_gpio_name = ((b"qcom,dp-hpd-gpio\0".as_ptr()) as *const u8);
            pinctrl = { let mut __init: dp_pinctrl = core::mem::zeroed();
__init.pin = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
__init };
            if (((!(!(dev).is_null()))) || ((!(!(cb).is_null())))) {
                {
                    {
                        ipc_logging_context = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid device\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid device\n\0".as_ptr()) as *const u8), ((b"dp_gpio_hpd_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            gpio = ((of_get_named_gpio((((*(dev)).of_node) as *const device_node), hpd_gpio_name, (0 as i32))) as u32);
            if (!(gpio_is_valid(((gpio) as i32)))) {
                {
                    {
                        ipc_logging_context__1 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]%s gpio not specified\n\0".as_ptr()) as *const u8), (*(get_current())).pid, hpd_gpio_name);
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s gpio not specified\n\0".as_ptr()) as *const u8), (*(get_current())).pid, hpd_gpio_name);
                        } else {
                            (0 as i32);
                        }
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            gpio_hpd = ((devm_kzalloc(dev, (224u64), (3264 as u32))) as *mut dp_gpio_hpd_private);
            if (!(!(gpio_hpd).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            (pinctrl).pin = devm_pinctrl_get(dev);
            if (!(IS_ERR_OR_NULL((((pinctrl).pin) as *const core::ffi::c_void)))) {
                (pinctrl).state_hpd_active = pinctrl_lookup_state((pinctrl).pin, ((b"mdss_dp_hpd_active\0".as_ptr()) as *const u8));
                if (!(IS_ERR_OR_NULL((((pinctrl).state_hpd_active) as *const core::ffi::c_void)))) {
                    rc = pinctrl_select_state((pinctrl).pin, (pinctrl).state_hpd_active);
                    if (rc) != 0 {
                        {
                            {
                                ipc_logging_context__2 = get_ipc_log_context();
                                ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]failed to set hpd active state\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                            }
                            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to set hpd active state\n\0".as_ptr()) as *const u8), ((b"dp_gpio_hpd_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                        }
                        break '__lbl_gpio_error;
                    }
                }
            }
            ((*(gpio_hpd)).gpio_cfg).gpio = gpio;
            sized_strscpy((((&raw mut ((*(gpio_hpd)).gpio_cfg).gpio_name)) as *mut u8), hpd_gpio_name, (32 as u64));
            ((*(gpio_hpd)).gpio_cfg).value = (0 as u32);
            rc = gpio_request(((*(gpio_hpd)).gpio_cfg).gpio, (((((&raw mut ((*(gpio_hpd)).gpio_cfg).gpio_name)) as *mut u8)) as *const u8));
            if (rc) != 0 {
                {
                    {
                        ipc_logging_context__3 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]%s: failed to request gpio\n\0".as_ptr()) as *const u8), (*(get_current())).pid, hpd_gpio_name);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]%s: failed to request gpio\n\0".as_ptr()) as *const u8), ((b"dp_gpio_hpd_get\0".as_ptr()) as *const u8), (*(get_current())).pid, hpd_gpio_name) };
                }
                break '__lbl_gpio_error;
            }
            gpio_direction_input(((*(gpio_hpd)).gpio_cfg).gpio);
            (*(gpio_hpd)).dev = dev;
            (*(gpio_hpd)).cb = cb;
            (*(gpio_hpd)).irq = gpio_to_irq(((*(gpio_hpd)).gpio_cfg).gpio);
            {
                {
                    {
                        __init_work((((&raw mut (*((((&raw mut (*(gpio_hpd)).work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                        (*((((&raw mut (*((((&raw mut (*(gpio_hpd)).work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(gpio_hpd)).work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                        (*((((&raw mut (*((((&raw mut (*(gpio_hpd)).work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(dp_gpio_hpd_work);
                    }
                }
                timer_init_key((((&raw mut (*((((&raw mut (*(gpio_hpd)).work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
            }
            ((*(gpio_hpd)).base).simulate_connect = Some(dp_gpio_hpd_simulate_connect);
            ((*(gpio_hpd)).base).simulate_attention = Some(dp_gpio_hpd_simulate_attention);
            ((*(gpio_hpd)).base).register_hpd = Some(dp_gpio_hpd_register);
            return (((&raw mut (*(gpio_hpd)).base)) as *mut dp_hpd);
        } // label: gpio_error
        devm_kfree(dev, ((gpio_hpd) as *const core::ffi::c_void));
    } // label: error
    return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut dp_hpd);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_hpd)
}

// source line 291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_gpio_hpd_put(mut dp_hpd: *mut dp_hpd) {
    let mut gpio_hpd: *mut dp_gpio_hpd_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_gpio_hpd_private);
    if (!(!(dp_hpd).is_null())) {
        return;
    }
    gpio_hpd = { {
}
(((((((dp_hpd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_gpio_hpd_private) };
    gpio_free(((*(gpio_hpd)).gpio_cfg).gpio);
    devm_kfree((*(gpio_hpd)).dev, ((gpio_hpd) as *const core::ffi::c_void));
}

