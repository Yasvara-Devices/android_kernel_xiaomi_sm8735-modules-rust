// ===========================================================================
// LAYER 1: Module Core Logic — dp_lphw_hpd
// Source: qcom/opensource/display-drivers/msm/dp/dp_lphw_hpd.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 39
unsafe extern "C" fn dp_lphw_hpd_attention(mut work: *mut work_struct) {
    let mut lphw_hpd: *mut dp_lphw_hpd_private = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((296 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_lphw_hpd_private) };
    if (!(!(lphw_hpd).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_lphw_hpd_attention\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    ((*(lphw_hpd)).base).hpd_irq = ((1 as i32)) != 0;
    if ((!((*(lphw_hpd)).cb).is_null()) && (((*((*(lphw_hpd)).cb)).attention).is_some())) {
        (((*((*(lphw_hpd)).cb)).attention).unwrap_unchecked())((*(lphw_hpd)).dev);
    }
}

// source line 55
unsafe extern "C" fn dp_lphw_hpd_connect(mut work: *mut work_struct) {
    let mut lphw_hpd: *mut dp_lphw_hpd_private = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((232 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_lphw_hpd_private) };
    if (!(!(lphw_hpd).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_lphw_hpd_connect\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    ((*(lphw_hpd)).base).hpd_high = ((1 as i32)) != 0;
    ((*(lphw_hpd)).base).alt_mode_cfg_done = ((1 as i32)) != 0;
    ((*(lphw_hpd)).base).hpd_irq = ((0 as i32)) != 0;
    if ((!((*(lphw_hpd)).cb).is_null()) && (((*((*(lphw_hpd)).cb)).configure).is_some())) {
        (((*((*(lphw_hpd)).cb)).configure).unwrap_unchecked())((*(lphw_hpd)).dev);
    }
}

// source line 73
unsafe extern "C" fn dp_lphw_hpd_disconnect(mut work: *mut work_struct) {
    let mut lphw_hpd: *mut dp_lphw_hpd_private = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((264 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_lphw_hpd_private) };
    if (!(!(lphw_hpd).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_lphw_hpd_disconnect\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    ((*(lphw_hpd)).base).hpd_high = ((0 as i32)) != 0;
    ((*(lphw_hpd)).base).alt_mode_cfg_done = ((0 as i32)) != 0;
    ((*(lphw_hpd)).base).hpd_irq = ((0 as i32)) != 0;
    if ((!((*(lphw_hpd)).cb).is_null()) && (((*((*(lphw_hpd)).cb)).disconnect).is_some())) {
        (((*((*(lphw_hpd)).cb)).disconnect).unwrap_unchecked())((*(lphw_hpd)).dev);
    }
}

// source line 91
unsafe extern "C" fn dp_tlmm_isr(mut unused: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut lphw_hpd: *mut dp_lphw_hpd_private = ((data) as *mut dp_lphw_hpd_private);
    let mut hpd: bool = false;
    if (!(!(lphw_hpd).is_null())) {
        return (0 as u32);
    }
    usleep_range((((99000 as i32)) as u64), (((100000 as i32)) as u64));
    hpd = (gpio_get_value_cansleep(((*(lphw_hpd)).gpio_cfg).gpio)) != 0;
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]lphw_hpd state = %d, new hpd state = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(lphw_hpd)).hpd) as i32), ((hpd) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]lphw_hpd state = %d, new hpd state = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(lphw_hpd)).hpd) as i32), ((hpd) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    if (((!((*(lphw_hpd)).hpd))) && ((((hpd) as i32)) != 0)) {
        (*(lphw_hpd)).hpd = ((1 as i32)) != 0;
        queue_work((*(lphw_hpd)).connect_wq, (((&raw mut (*(lphw_hpd)).connect)) as *mut work_struct));
    }
    return (((1 as i32)) as u32);
}

// source line 117
unsafe extern "C" fn dp_lphw_hpd_host_init(mut dp_hpd: *mut dp_hpd, mut catalog: *mut dp_catalog_hpd) {
    let mut lphw_hpd: *mut dp_lphw_hpd_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_lphw_hpd_private);
    if (!(!(dp_hpd).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_lphw_hpd_host_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    lphw_hpd = { {
}
(((((((dp_hpd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_lphw_hpd_private) };
    (((*((*(lphw_hpd)).catalog)).config_hpd).unwrap_unchecked())((*(lphw_hpd)).catalog, ((1 as i32)) != 0);
    disable_irq((((*(lphw_hpd)).irq) as u32));
}

// source line 139
unsafe extern "C" fn dp_lphw_hpd_host_deinit(mut dp_hpd: *mut dp_hpd, mut catalog: *mut dp_catalog_hpd) {
    let mut lphw_hpd: *mut dp_lphw_hpd_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_lphw_hpd_private);
    if (!(!(dp_hpd).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_lphw_hpd_host_deinit\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    lphw_hpd = { {
}
(((((((dp_hpd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_lphw_hpd_private) };
    enable_irq((((*(lphw_hpd)).irq) as u32));
    (((*((*(lphw_hpd)).catalog)).config_hpd).unwrap_unchecked())((*(lphw_hpd)).catalog, ((0 as i32)) != 0);
}

// source line 157
unsafe extern "C" fn dp_lphw_hpd_isr(mut dp_hpd: *mut dp_hpd) {
    let mut lphw_hpd: *mut dp_lphw_hpd_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_lphw_hpd_private);
    let mut isr: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    if (!(!(dp_hpd).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_lphw_hpd_isr\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    lphw_hpd = { {
}
(((((((dp_hpd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_lphw_hpd_private) };
    isr = (((*((*(lphw_hpd)).catalog)).get_interrupt).unwrap_unchecked())((*(lphw_hpd)).catalog);
    if (((((isr) as u64)) & ((8 as u64)))) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]disconnect interrupt, hpd isr state: 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, isr);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]disconnect interrupt, hpd isr state: 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, isr);
                } else {
                    (0 as i32);
                }
            }
        }
        if ((*(lphw_hpd)).base).hpd_high {
            (*(lphw_hpd)).hpd = ((0 as i32)) != 0;
            ((*(lphw_hpd)).base).hpd_high = ((0 as i32)) != 0;
            ((*(lphw_hpd)).base).alt_mode_cfg_done = ((0 as i32)) != 0;
            ((*(lphw_hpd)).base).hpd_irq = ((0 as i32)) != 0;
            rc = ((queue_work((*(lphw_hpd)).connect_wq, (((&raw mut (*(lphw_hpd)).disconnect)) as *mut work_struct))) as i32);
            if (!((rc) != 0)) {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]disconnect not queued\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]disconnect not queued\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
        } else {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]already disconnected\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]already disconnected\n\0".as_ptr()) as *const u8), ((b"dp_lphw_hpd_isr\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
        }
    } else {
        if (((((isr) as u64)) & ((2 as u64)))) != 0 {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]hpd_irq interrupt, hpd isr state: 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, isr);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]hpd_irq interrupt, hpd isr state: 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, isr);
                    } else {
                        (0 as i32);
                    }
                }
            }
            rc = ((queue_work((*(lphw_hpd)).connect_wq, (((&raw mut (*(lphw_hpd)).attention)) as *mut work_struct))) as i32);
            if (!((rc) != 0)) {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]attention not queued\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]attention not queued\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
        }
    }
}

// source line 200
unsafe extern "C" fn dp_lphw_hpd_simulate_connect(mut dp_hpd: *mut dp_hpd, mut hpd: bool) -> i32 {
    let mut lphw_hpd: *mut dp_lphw_hpd_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_lphw_hpd_private);
    if (!(!(dp_hpd).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_lphw_hpd_simulate_connect\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    lphw_hpd = { {
}
(((((((dp_hpd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_lphw_hpd_private) };
    ((*(lphw_hpd)).base).hpd_high = hpd;
    ((*(lphw_hpd)).base).alt_mode_cfg_done = hpd;
    ((*(lphw_hpd)).base).hpd_irq = ((0 as i32)) != 0;
    if (((((!(!((*(lphw_hpd)).cb).is_null()))) || ((!(((*((*(lphw_hpd)).cb)).configure).is_some()))))) || ((!(((*((*(lphw_hpd)).cb)).disconnect).is_some())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid callback\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid callback\n\0".as_ptr()) as *const u8), ((b"dp_lphw_hpd_simulate_connect\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if hpd {
        (((*((*(lphw_hpd)).cb)).configure).unwrap_unchecked())((*(lphw_hpd)).dev);
    } else {
        (((*((*(lphw_hpd)).cb)).disconnect).unwrap_unchecked())((*(lphw_hpd)).dev);
    }
    return (0 as i32);
}

// source line 229
unsafe extern "C" fn dp_lphw_hpd_simulate_attention(mut dp_hpd: *mut dp_hpd, mut vdo: i32) -> i32 {
    let mut lphw_hpd: *mut dp_lphw_hpd_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_lphw_hpd_private);
    if (!(!(dp_hpd).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_lphw_hpd_simulate_attention\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    lphw_hpd = { {
}
(((((((dp_hpd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_lphw_hpd_private) };
    ((*(lphw_hpd)).base).hpd_irq = ((1 as i32)) != 0;
    if ((!((*(lphw_hpd)).cb).is_null()) && (((*((*(lphw_hpd)).cb)).attention).is_some())) {
        (((*((*(lphw_hpd)).cb)).attention).unwrap_unchecked())((*(lphw_hpd)).dev);
    }
    return (0 as i32);
}

// source line 248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_lphw_hpd_register(mut dp_hpd: *mut dp_hpd) -> i32 {
    let mut lphw_hpd: *mut dp_lphw_hpd_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_lphw_hpd_private);
    let mut rc: i32 = (0 as i32);
    if (!(!(dp_hpd).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    lphw_hpd = { {
}
(((((((dp_hpd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_lphw_hpd_private) };
    (*(lphw_hpd)).hpd = (gpio_get_value_cansleep(((*(lphw_hpd)).gpio_cfg).gpio)) != 0;
    rc = devm_request_threaded_irq((*(lphw_hpd)).dev, (((*(lphw_hpd)).irq) as u32), (Option::<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>::None), Some(dp_tlmm_isr), (((8193 as i32)) as u64), ((b"dp-gpio-intp\0".as_ptr()) as *const u8), ((lphw_hpd) as *mut core::ffi::c_void));
    if (rc) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Failed to request INTP threaded IRQ: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Failed to request INTP threaded IRQ: %d\n\0".as_ptr()) as *const u8), ((b"dp_lphw_hpd_register\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
        }
        return rc;
    }
    enable_irq_wake((((*(lphw_hpd)).irq) as u32));
    if (*(lphw_hpd)).hpd {
        queue_work((*(lphw_hpd)).connect_wq, (((&raw mut (*(lphw_hpd)).connect)) as *mut work_struct));
    }
    return rc;
}

// source line 276
unsafe extern "C" fn dp_lphw_hpd_deinit(mut lphw_hpd: *mut dp_lphw_hpd_private) {
    let mut parser: *mut dp_parser = (*(lphw_hpd)).parser;
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset(((2 as i32)) as isize))).num_vreg))) { break '__kf_loop_1; }
            if (!((strcmp((((((&raw mut ((*(((*((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset(((2 as i32)) as isize))).vreg_config).wrapping_offset((i) as isize))).vreg_name)) as *mut u8)) as *const u8), ((b"hpd-pwr\0".as_ptr()) as *const u8))) != 0)) {
                if (msm_dss_enable_vreg(((((((*((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset(((2 as i32)) as isize))).vreg_config).wrapping_offset((i) as isize))) as *mut dss_vreg), (1 as i32), (0 as i32))) != 0 {
                    {
                        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[e][%-4d]hpd-pwr vreg not disabled\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]hpd-pwr vreg not disabled\n\0".as_ptr()) as *const u8), ((b"dp_lphw_hpd_deinit\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                break '__kf_loop_1;
            }
        }
    }
}

// source line 296
unsafe extern "C" fn dp_lphw_hpd_init(mut lphw_hpd: *mut dp_lphw_hpd_private) {
    let mut pinctrl: dp_pinctrl = { let mut __init: dp_pinctrl = core::mem::zeroed();
__init.pin = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
__init };
    let mut parser: *mut dp_parser = (*(lphw_hpd)).parser;
    let mut i: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset(((2 as i32)) as isize))).num_vreg))) { break '__kf_loop_1; }
            if (!((strcmp((((((&raw mut ((*(((*((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset(((2 as i32)) as isize))).vreg_config).wrapping_offset((i) as isize))).vreg_name)) as *mut u8)) as *const u8), ((b"hpd-pwr\0".as_ptr()) as *const u8))) != 0)) {
                if (msm_dss_enable_vreg(((((((*((((&raw mut (*(parser)).mp)) as *mut dss_module_power)).wrapping_offset(((2 as i32)) as isize))).vreg_config).wrapping_offset((i) as isize))) as *mut dss_vreg), (1 as i32), (1 as i32))) != 0 {
                    {
                        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[e][%-4d]hpd-pwr vreg not enabled\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]hpd-pwr vreg not enabled\n\0".as_ptr()) as *const u8), ((b"dp_lphw_hpd_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                break '__kf_loop_1;
            }
        }
    }
    (pinctrl).pin = devm_pinctrl_get((*(lphw_hpd)).dev);
    if (!(IS_ERR_OR_NULL((((pinctrl).pin) as *const core::ffi::c_void)))) {
        (pinctrl).state_hpd_active = pinctrl_lookup_state((pinctrl).pin, ((b"mdss_dp_hpd_active\0".as_ptr()) as *const u8));
        if (!(IS_ERR_OR_NULL((((pinctrl).state_hpd_active) as *const core::ffi::c_void)))) {
            rc = pinctrl_select_state((pinctrl).pin, (pinctrl).state_hpd_active);
            if (rc) != 0 {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to set hpd_active state\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to set hpd_active state\n\0".as_ptr()) as *const u8), ((b"dp_lphw_hpd_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
        }
        (pinctrl).state_hpd_tlmm = { let __lp = ((&raw mut (pinctrl).state_hpd_ctrl)) as *mut *mut pinctrl_state; let __v: *mut pinctrl_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state); *__lp = __v; __v };
    }
}

// source line 332
unsafe extern "C" fn dp_lphw_hpd_create_workqueue(mut lphw_hpd: *mut dp_lphw_hpd_private) -> i32 {
    (*(lphw_hpd)).connect_wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"dp_lphw_work\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"dp_lphw_work\0".as_ptr()) as *mut u8));
}
_res } };
    if IS_ERR_OR_NULL((((*(lphw_hpd)).connect_wq) as *const core::ffi::c_void)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Error creating connect_wq\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Error creating connect_wq\n\0".as_ptr()) as *const u8), ((b"dp_lphw_hpd_create_workqueue\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((1 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(lphw_hpd)).connect)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(lphw_hpd)).connect)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(lphw_hpd)).connect)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(lphw_hpd)).connect)) as *mut work_struct))).func = Some(dp_lphw_hpd_connect);
        }
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(lphw_hpd)).disconnect)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(lphw_hpd)).disconnect)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(lphw_hpd)).disconnect)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(lphw_hpd)).disconnect)) as *mut work_struct))).func = Some(dp_lphw_hpd_disconnect);
        }
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(lphw_hpd)).attention)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(lphw_hpd)).attention)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(lphw_hpd)).attention)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(lphw_hpd)).attention)) as *mut work_struct))).func = Some(dp_lphw_hpd_attention);
        }
    }
    return (0 as i32);
}

// source line 347
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_lphw_hpd_get(mut dev: *mut device, mut parser: *mut dp_parser, mut catalog: *mut dp_catalog_hpd, mut cb: *mut dp_hpd_cb) -> *mut dp_hpd {
    let mut rc: i32 = 0 as i32;
    let mut hpd_gpio_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut lphw_hpd: *mut dp_lphw_hpd_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_lphw_hpd_private);
    let mut gpio: u32 = 0 as u32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error: {
        '__lbl_gpio_error: {
            rc = (0 as i32);
            hpd_gpio_name = ((b"qcom,dp-hpd-gpio\0".as_ptr()) as *const u8);
            lphw_hpd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_lphw_hpd_private);
            if (((((!(!(dev).is_null()))) || ((!(!(parser).is_null()))))) || ((!(!(cb).is_null())))) {
                {
                    {
                        ipc_logging_context = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid device\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid device\n\0".as_ptr()) as *const u8), ((b"dp_lphw_hpd_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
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
            lphw_hpd = ((devm_kzalloc(dev, (344u64), (3264 as u32))) as *mut dp_lphw_hpd_private);
            if (!(!(lphw_hpd).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            ((*(lphw_hpd)).gpio_cfg).gpio = gpio;
            sized_strscpy((((&raw mut ((*(lphw_hpd)).gpio_cfg).gpio_name)) as *mut u8), hpd_gpio_name, (32 as u64));
            ((*(lphw_hpd)).gpio_cfg).value = (0 as u32);
            rc = gpio_request(((*(lphw_hpd)).gpio_cfg).gpio, (((((&raw mut ((*(lphw_hpd)).gpio_cfg).gpio_name)) as *mut u8)) as *const u8));
            if (rc) != 0 {
                {
                    {
                        ipc_logging_context__2 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]%s: failed to request gpio\n\0".as_ptr()) as *const u8), (*(get_current())).pid, hpd_gpio_name);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]%s: failed to request gpio\n\0".as_ptr()) as *const u8), ((b"dp_lphw_hpd_get\0".as_ptr()) as *const u8), (*(get_current())).pid, hpd_gpio_name) };
                }
                break '__lbl_gpio_error;
            }
            gpio_direction_input(((*(lphw_hpd)).gpio_cfg).gpio);
            (*(lphw_hpd)).dev = dev;
            (*(lphw_hpd)).cb = cb;
            (*(lphw_hpd)).irq = gpio_to_irq(((*(lphw_hpd)).gpio_cfg).gpio);
            rc = dp_lphw_hpd_create_workqueue(lphw_hpd);
            if (rc) != 0 {
                {
                    {
                        ipc_logging_context__3 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]Failed to create a dp_hpd workqueue\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Failed to create a dp_hpd workqueue\n\0".as_ptr()) as *const u8), ((b"dp_lphw_hpd_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                break '__lbl_gpio_error;
            }
            (*(lphw_hpd)).parser = parser;
            (*(lphw_hpd)).catalog = catalog;
            ((*(lphw_hpd)).base).isr = Some(dp_lphw_hpd_isr);
            ((*(lphw_hpd)).base).host_init = Some(dp_lphw_hpd_host_init);
            ((*(lphw_hpd)).base).host_deinit = Some(dp_lphw_hpd_host_deinit);
            ((*(lphw_hpd)).base).simulate_connect = Some(dp_lphw_hpd_simulate_connect);
            ((*(lphw_hpd)).base).simulate_attention = Some(dp_lphw_hpd_simulate_attention);
            ((*(lphw_hpd)).base).register_hpd = Some(dp_lphw_hpd_register);
            dp_lphw_hpd_init(lphw_hpd);
            return (((&raw mut (*(lphw_hpd)).base)) as *mut dp_hpd);
        } // label: gpio_error
        devm_kfree(dev, ((lphw_hpd) as *const core::ffi::c_void));
    } // label: error
    return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut dp_hpd);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_hpd)
}

// source line 416
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_lphw_hpd_put(mut dp_hpd: *mut dp_hpd) {
    let mut lphw_hpd: *mut dp_lphw_hpd_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_lphw_hpd_private);
    if (!(!(dp_hpd).is_null())) {
        return;
    }
    lphw_hpd = { {
}
(((((((dp_hpd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_lphw_hpd_private) };
    dp_lphw_hpd_deinit(lphw_hpd);
    gpio_free(((*(lphw_hpd)).gpio_cfg).gpio);
    devm_kfree((*(lphw_hpd)).dev, ((lphw_hpd) as *const core::ffi::c_void));
}

