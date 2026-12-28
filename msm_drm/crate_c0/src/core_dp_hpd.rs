// ===========================================================================
// LAYER 1: Module Core Logic — dp_hpd
// Source: qcom/opensource/display-drivers/msm/dp/dp_hpd.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 20
unsafe extern "C" fn dp_hpd_host_init(mut dp_hpd: *mut dp_hpd, mut catalog: *mut dp_catalog_hpd) {
    if (!(!(catalog).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_hpd_host_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    (((*(catalog)).config_hpd).unwrap_unchecked())(catalog, ((1 as i32)) != 0);
}

// source line 30
unsafe extern "C" fn dp_hpd_host_deinit(mut dp_hpd: *mut dp_hpd, mut catalog: *mut dp_catalog_hpd) {
    if (!(!(catalog).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_hpd_host_deinit\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    (((*(catalog)).config_hpd).unwrap_unchecked())(catalog, ((0 as i32)) != 0);
}

// source line 40
unsafe extern "C" fn dp_hpd_isr(mut dp_hpd: *mut dp_hpd) {
}

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_hpd_get(mut dev: *mut device, mut parser: *mut dp_parser, mut catalog: *mut dp_catalog_hpd, mut aux_bridge: *mut dp_aux_bridge, mut cb: *mut dp_hpd_cb) -> *mut dp_hpd {
    let mut dp_hpd: *mut dp_hpd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_hpd);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        '__lbl_config: {
            dp_hpd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_hpd);
            if ((!(aux_bridge).is_null()) && (((((*(aux_bridge)).flag) & ((((1 as i32)) as u32)))) != 0)) {
                dp_hpd = dp_bridge_hpd_get(dev, cb, aux_bridge);
                if (!(__kforge_is_err(((dp_hpd) as *const core::ffi::c_void)))) {
                    (*(dp_hpd)).r#type = (((4 as i32)) as u32);
                    break '__lbl_config;
                }
            }
            dp_hpd = dp_lphw_hpd_get(dev, parser, catalog, cb);
            if (!(IS_ERR_OR_NULL(((dp_hpd) as *const core::ffi::c_void)))) {
                (*(dp_hpd)).r#type = (((3 as i32)) as u32);
                break '__lbl_config;
            }
            dp_hpd = dp_gpio_hpd_get(dev, cb);
            if (!(IS_ERR_OR_NULL(((dp_hpd) as *const core::ffi::c_void)))) {
                (*(dp_hpd)).r#type = (((2 as i32)) as u32);
                break '__lbl_config;
            }
            dp_hpd = dp_altmode_get(dev, cb);
            if (!(IS_ERR_OR_NULL(((dp_hpd) as *const core::ffi::c_void)))) {
                (*(dp_hpd)).r#type = (0 as u32);
                break '__lbl_config;
            }
            dp_hpd = dp_usbpd_get(dev, cb);
            if (!(IS_ERR_OR_NULL(((dp_hpd) as *const core::ffi::c_void)))) {
                (*(dp_hpd)).r#type = (((1 as i32)) as u32);
                break '__lbl_config;
            }
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Failed to detect HPD type\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Failed to detect HPD type\n\0".as_ptr()) as *const u8), ((b"dp_hpd_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_end;
        } // label: config
        if (!(((*(dp_hpd)).host_init).is_some())) {
            (*(dp_hpd)).host_init = Some(dp_hpd_host_init);
        }
        if (!(((*(dp_hpd)).host_deinit).is_some())) {
            (*(dp_hpd)).host_deinit = Some(dp_hpd_host_deinit);
        }
        if (!(((*(dp_hpd)).isr).is_some())) {
            (*(dp_hpd)).isr = Some(dp_hpd_isr);
        }
    } // label: end
    return dp_hpd;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_hpd)
}

// source line 98
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_hpd_put(mut dp_hpd: *mut dp_hpd) {
    if (!(!(dp_hpd).is_null())) {
        return;
    }
    match (((*(dp_hpd)).r#type) as i128) {
        1 => '__kf_sw_1: {
            dp_usbpd_put(dp_hpd);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            dp_altmode_put(dp_hpd);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            dp_gpio_hpd_put(dp_hpd);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            dp_lphw_hpd_put(dp_hpd);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            dp_bridge_hpd_put(dp_hpd);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]unknown hpd type %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_hpd)).r#type);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]unknown hpd type %d\n\0".as_ptr()) as *const u8), ((b"dp_hpd_put\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_hpd)).r#type) };
            }
            break '__kf_sw_1;
        },
    }
}

