// ===========================================================================
// LAYER 1: Module Core Logic — dp_altmode
// Source: qcom/opensource/display-drivers/msm/dp/dp_altmode.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 53
unsafe extern "C" fn dp_altmode_set_usb_dp_mode(mut altmode: *mut dp_altmode_private) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut usb_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut usb_pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut timeout: i32 = (250 as i32);
    if (((!(!(altmode).is_null()))) || ((!(!((*(altmode)).dev).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid args\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid args\n\0".as_ptr()) as *const u8), ((b"dp_altmode_set_usb_dp_mode\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    np = (*((*(altmode)).dev)).of_node;
    usb_node = of_parse_phandle(((np) as *const device_node), ((b"usb-controller\0".as_ptr()) as *const u8), (0 as i32));
    if (!(!(usb_node).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]unable to get usb node\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]unable to get usb node\n\0".as_ptr()) as *const u8), ((b"dp_altmode_set_usb_dp_mode\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    usb_pdev = of_find_device_by_node(usb_node);
    if (!(!(usb_pdev).is_null())) {
        of_node_put(usb_node);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]unable to get usb pdev\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]unable to get usb pdev\n\0".as_ptr()) as *const u8), ((b"dp_altmode_set_usb_dp_mode\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    '__kf_loop_1: while (timeout) != 0 {
        rc = dwc3_msm_set_dp_mode((((&raw mut (*(usb_pdev)).dev)) as *mut device), (*(altmode)).connected, (((*(altmode)).lanes) as i32), (((((*(altmode)).dp_altmode).base).orientation) as i32), (((65281 as i32)) as u16), (((*(altmode)).pin_assign) as i32), (((*(altmode)).hpd_state) as i32), (((*(altmode)).hpd_irq) as i32));
        if ((((rc) != (((16 as i32)).wrapping_neg()))) && (((rc) != (((11 as i32)).wrapping_neg())))) {
            break '__kf_loop_1;
        }
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[w][%-4d]USB busy, retry\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]USB busy, retry\n\0".as_ptr()) as *const u8), ((b"dp_altmode_set_usb_dp_mode\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        msleep((((20 as i32)) as u32));
        { let __old = timeout; let __nv = (__old).wrapping_sub(1); timeout = __nv; __old };
    }
    of_node_put(usb_node);
    platform_device_put(usb_pdev);
    if (rc) != 0 {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Error releasing SS lanes: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
        }
        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Error releasing SS lanes: %d\n\0".as_ptr()) as *const u8), ((b"dp_altmode_set_usb_dp_mode\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
    }
    return rc;
}

// source line 103
unsafe extern "C" fn dp_altmode_send_pan_ack(mut amclient: *mut altmode_client, mut port_index: u8) {
    let mut rc: i32 = 0 as i32;
    let mut ack: altmode_pan_ack_msg = core::mem::zeroed::<altmode_pan_ack_msg>();
    (ack).cmd_type = (((17 as i32)) as u32);
    (ack).port_index = port_index;
    rc = altmode_send_data(amclient, (((((&raw mut (ack))) as *mut altmode_pan_ack_msg)) as *mut core::ffi::c_void), (8u64));
    if ((rc) < ((0 as i32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed: %d\n\0".as_ptr()) as *const u8), ((b"dp_altmode_send_pan_ack\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
        }
        return;
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]port=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((port_index) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]port=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((port_index) as i32));
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 121
unsafe extern "C" fn dp_altmode_notify(mut r#priv: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void, mut len: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut timeout: i32 = 0 as i32;
    let mut altmode: *mut dp_altmode_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_altmode_private);
    let mut port_index: u8 = 0 as u8;
    let mut dp_data: u8 = 0 as u8;
    let mut orientation: u8 = 0 as u8;
    let mut payload: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pin: u8 = 0 as u8;
    let mut hpd_state: u8 = 0 as u8;
    let mut hpd_irq: u8 = 0 as u8;
    let mut force_multi_func: bool = false;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__6: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_ack: {
        rc = (0 as i32);
        timeout = (6 as i32);
        altmode = ((r#priv) as *mut dp_altmode_private);
        payload = ((data) as *mut u8);
        force_multi_func = (((*(altmode)).dp_altmode).base).force_multi_func;
        port_index = (*(payload).wrapping_offset(((0 as i32)) as isize));
        orientation = (*(payload).wrapping_offset(((1 as i32)) as isize));
        dp_data = (*(payload).wrapping_offset(((8 as i32)) as isize));
        pin = ((((((dp_data) as i32)) & ((63 as i32)))) as u8);
        hpd_state = ((((((((dp_data) as i32)) & ((64 as i32)))) >> (((6 as i32)) as u32))) as u8);
        hpd_irq = ((((((((dp_data) as i32)) & ((128 as i32)))) >> (((7 as i32)) as u32))) as u8);
        (*(altmode)).pin_assign = pin;
        (*(altmode)).hpd_state = hpd_state;
        (*(altmode)).hpd_irq = hpd_irq;
        (((*(altmode)).dp_altmode).base).hpd_high = (!((!((hpd_state) != 0))));
        (((*(altmode)).dp_altmode).base).hpd_irq = (!((!((hpd_irq) != 0))));
        (((*(altmode)).dp_altmode).base).multi_func = ((if (((force_multi_func) as i32)) != 0 { (1 as i32) } else { (((!(((((((((pin) as i32)) == ((3 as i32)))) || (((((pin) as i32)) == ((5 as i32)))))) || (((((pin) as i32)) == ((0 as i32)))))))) as i32) })) != 0;
        {
            {
                ipc_logging_context = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]payload=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((dp_data) as i32));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]payload=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((dp_data) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
        {
            {
                ipc_logging_context__1 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]port_index=%d, orientation=%d, pin=%d, hpd_state=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((port_index) as i32), ((orientation) as i32), ((pin) as i32), ((hpd_state) as i32));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]port_index=%d, orientation=%d, pin=%d, hpd_state=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((port_index) as i32), ((orientation) as i32), ((pin) as i32), ((hpd_state) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
        {
            {
                ipc_logging_context__2 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]multi_func=%d, hpd_high=%d, hpd_irq=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((((*(altmode)).dp_altmode).base).multi_func) as i32), (((((*(altmode)).dp_altmode).base).hpd_high) as i32), (((((*(altmode)).dp_altmode).base).hpd_irq) as i32));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]multi_func=%d, hpd_high=%d, hpd_irq=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((((*(altmode)).dp_altmode).base).multi_func) as i32), (((((*(altmode)).dp_altmode).base).hpd_high) as i32), (((((*(altmode)).dp_altmode).base).hpd_irq) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
        {
            {
                ipc_logging_context__3 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__3, ((b"[d][%-4d]connected=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(altmode)).connected) as i32));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]connected=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(altmode)).connected) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_altmode_notify\0".as_ptr()) as *const u8), (161 as i32), (8 as i32), ((dp_data) as i32), ((port_index) as i32), ((orientation) as i32), ((pin) as i32), ((hpd_state) as i32), (((((*(altmode)).dp_altmode).base).multi_func) as i32), (((((*(altmode)).dp_altmode).base).hpd_high) as i32), (((((*(altmode)).dp_altmode).base).hpd_irq) as i32), (((*(altmode)).connected) as i32), (3235823343 as u32));
        (0 as i32);
        (0 as i32);
        (0 as i32);
        (0 as i32);
        if (!((pin) != 0)) {
            if (*(altmode)).connected {
                (*(altmode)).connected = ((0 as i32)) != 0;
                (((*(altmode)).dp_altmode).base).alt_mode_cfg_done = ((0 as i32)) != 0;
                (((*(altmode)).dp_altmode).base).orientation = (0 as u32);
                if ((!((*(altmode)).dp_cb).is_null()) && (((*((*(altmode)).dp_cb)).disconnect).is_some())) {
                    (((*((*(altmode)).dp_cb)).disconnect).unwrap_unchecked())((*(altmode)).dev);
                }
                rc = dp_altmode_set_usb_dp_mode(altmode);
                if (rc) != 0 {
                    {
                        ipc_logging_context__4 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__4, ((b"[e][%-4d]failed to clear usb dp mode, rc: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to clear usb dp mode, rc: %d\n\0".as_ptr()) as *const u8), ((b"dp_altmode_notify\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                }
            }
            break '__lbl_ack;
        }
        if (!((*(altmode)).connected)) {
            (*(altmode)).connected = ((1 as i32)) != 0;
            (((*(altmode)).dp_altmode).base).alt_mode_cfg_done = ((1 as i32)) != 0;
            (*(altmode)).forced_disconnect = ((0 as i32)) != 0;
            (*(altmode)).lanes = (((4 as i32)) as u32);
            if (((*(altmode)).dp_altmode).base).multi_func {
                (*(altmode)).lanes = (((2 as i32)) as u32);
            }
            {
                {
                    ipc_logging_context__5 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__5, ((b"[d][%-4d]Connected=%d, lanes=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(altmode)).connected) as i32), (*(altmode)).lanes);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Connected=%d, lanes=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(altmode)).connected) as i32), (*(altmode)).lanes);
                    } else {
                        (0 as i32);
                    }
                }
            }
            match ((((orientation) as i32)) as i128) {
                0 => '__kf_sw_1: {
                    orientation = (((1 as i32)) as u8);
                    break '__kf_sw_1;
                },
                1 => '__kf_sw_1: {
                    orientation = (((2 as i32)) as u8);
                    break '__kf_sw_1;
                },
                2 => '__kf_sw_1: {
                    orientation = (0 as u8);
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    orientation = (0 as u8);
                    break '__kf_sw_1;
                },
            }
            (((*(altmode)).dp_altmode).base).orientation = ((orientation) as u32);
            rc = dp_altmode_set_usb_dp_mode(altmode);
            if (rc) != 0 {
                break '__lbl_ack;
            }
            if ((!((*(altmode)).dp_cb).is_null()) && (((*((*(altmode)).dp_cb)).configure).is_some())) {
                (((*((*(altmode)).dp_cb)).configure).unwrap_unchecked())((*(altmode)).dev);
            }
            break '__lbl_ack;
        }
        if (*(altmode)).forced_disconnect {
            break '__lbl_ack;
        }
        '__kf_loop_2: while (timeout) != 0 {
            { let __old = timeout; let __nv = (__old).wrapping_sub(1); timeout = __nv; __old };
            msleep((((50 as i32)) as u32));
            if ((!((*(altmode)).dp_cb).is_null()) && (((*((*(altmode)).dp_cb)).attention).is_some())) {
                (((*((*(altmode)).dp_cb)).attention).unwrap_unchecked())((*(altmode)).dev);
            }
        }
        {
            {
                ipc_logging_context__6 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__6, ((b"[i][%-4d]Callback DP display attention\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]Callback DP display attention\n\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                } else {
                    { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]Callback DP display attention\n\0".as_ptr()) as *const u8), ((b"dp_altmode_notify\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
            }
        }
    } // label: ack
    dp_altmode_send_pan_ack((*(altmode)).amclient, port_index);
    return rc;
    0 as i32
}

// source line 254
unsafe extern "C" fn dp_altmode_register(mut r#priv: *mut core::ffi::c_void) {
    let mut altmode: *mut dp_altmode_private = ((r#priv) as *mut dp_altmode_private);
    let mut cd: altmode_client_data = { let mut __init: altmode_client_data = core::mem::zeroed();
__init.callback = Some(dp_altmode_notify);
__init };
    (cd).name = ((b"displayport\0".as_ptr()) as *const u8);
    (cd).svid = (((65281 as i32)) as u16);
    (cd).r#priv = ((altmode) as *mut core::ffi::c_void);
    (*(altmode)).amclient = altmode_register_client((*(altmode)).dev, (((((&raw mut (cd))) as *mut altmode_client_data)) as *const altmode_client_data));
    if IS_ERR_OR_NULL((((*(altmode)).amclient) as *const core::ffi::c_void)) {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to register as client: %ld\n\0".as_ptr()) as *const u8), (*(get_current())).pid, __kforge_ptr_err((((*(altmode)).amclient) as *const core::ffi::c_void)));
        }
        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to register as client: %ld\n\0".as_ptr()) as *const u8), ((b"dp_altmode_register\0".as_ptr()) as *const u8), (*(get_current())).pid, __kforge_ptr_err((((*(altmode)).amclient) as *const core::ffi::c_void))) };
    } else {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]success\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]success\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 273
unsafe extern "C" fn dp_altmode_simulate_connect(mut dp_hpd: *mut dp_hpd, mut hpd: bool) -> i32 {
    let mut dp_altmode: *mut dp_altmode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_altmode);
    let mut altmode: *mut dp_altmode_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_altmode_private);
    dp_altmode = { {
}
(((((((dp_hpd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_altmode) };
    altmode = { {
}
(((((((dp_altmode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_altmode_private) };
    ((*(dp_altmode)).base).hpd_high = hpd;
    (*(altmode)).forced_disconnect = (!(hpd));
    (((*(altmode)).dp_altmode).base).alt_mode_cfg_done = hpd;
    if hpd {
        (((*((*(altmode)).dp_cb)).configure).unwrap_unchecked())((*(altmode)).dev);
    } else {
        (((*((*(altmode)).dp_cb)).disconnect).unwrap_unchecked())((*(altmode)).dev);
    }
    return (0 as i32);
}

// source line 294
unsafe extern "C" fn dp_altmode_simulate_attention(mut dp_hpd: *mut dp_hpd, mut vdo: i32) -> i32 {
    let mut dp_altmode: *mut dp_altmode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_altmode);
    let mut altmode: *mut dp_altmode_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_altmode_private);
    let mut status: *mut dp_altmode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_altmode);
    dp_altmode = { {
}
(((((((dp_hpd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_altmode) };
    altmode = { {
}
(((((((dp_altmode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_altmode_private) };
    status = (((&raw mut (*(altmode)).dp_altmode)) as *mut dp_altmode);
    ((*(status)).base).hpd_high = ((if (((((vdo) as u64)) & ((128 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    ((*(status)).base).hpd_irq = ((if (((((vdo) as u64)) & ((256 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    if ((!((*(altmode)).dp_cb).is_null()) && (((*((*(altmode)).dp_cb)).attention).is_some())) {
        (((*((*(altmode)).dp_cb)).attention).unwrap_unchecked())((*(altmode)).dev);
    }
    return (0 as i32);
}

// source line 315
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_altmode_get(mut dev: *mut device, mut cb: *mut dp_hpd_cb) -> *mut dp_hpd {
    let mut rc: i32 = 0 as i32;
    let mut altmode: *mut dp_altmode_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_altmode_private);
    let mut dp_altmode: *mut dp_altmode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_altmode);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(cb).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid cb data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid cb data\n\0".as_ptr()) as *const u8), ((b"dp_altmode_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dp_hpd);
        }
        altmode = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((120u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((120u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dp_altmode_private);
        if (!(!(altmode).is_null())) {
            return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dp_hpd);
        }
        (*(altmode)).dev = dev;
        (*(altmode)).dp_cb = cb;
        dp_altmode = (((&raw mut (*(altmode)).dp_altmode)) as *mut dp_altmode);
        ((*(dp_altmode)).base).register_hpd = (Option::<unsafe extern "C" fn(*mut dp_hpd) -> i32>::None);
        ((*(dp_altmode)).base).simulate_connect = Some(dp_altmode_simulate_connect);
        ((*(dp_altmode)).base).simulate_attention = Some(dp_altmode_simulate_attention);
        rc = altmode_register_notifier(dev, Some(dp_altmode_register), ((altmode) as *mut core::ffi::c_void));
        if ((rc) < ((0 as i32))) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]altmode probe notifier registration failed: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]altmode probe notifier registration failed: %d\n\0".as_ptr()) as *const u8), ((b"dp_altmode_get\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            break '__lbl_error;
        }
        {
            {
                ipc_logging_context__2 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]success\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]success\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        return (((&raw mut (*(dp_altmode)).base)) as *mut dp_hpd);
    } // label: error
    kfree(((altmode) as *const core::ffi::c_void));
    return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut dp_hpd);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_hpd)
}

// source line 352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_altmode_put(mut dp_hpd: *mut dp_hpd) {
    let mut dp_altmode: *mut dp_altmode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_altmode);
    let mut altmode: *mut dp_altmode_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_altmode_private);
    dp_altmode = { {
}
(((((((dp_hpd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_altmode) };
    if (!(!(dp_altmode).is_null())) {
        return;
    }
    altmode = { {
}
(((((((dp_altmode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_altmode_private) };
    altmode_deregister_client((*(altmode)).amclient);
    altmode_deregister_notifier((*(altmode)).dev, ((altmode) as *mut core::ffi::c_void));
    kfree(((altmode) as *const core::ffi::c_void));
}

