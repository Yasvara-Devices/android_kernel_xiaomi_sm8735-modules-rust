// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_offload_state
// Source: qcom/opensource/datarmnet-ext/offload/rmnet_offload_state.c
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
    pub static mut rmnet_offload: *mut rmnet_offload_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_state);
    pub static mut rmnet_offload_state_notifier_block: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.notifier_call = Some(rmnet_offload_state_notifier);
__init.priority = (1 as i32);
__init } };
}
use __globals::rmnet_offload;
use __globals::rmnet_offload_state_notifier_block;

core::arch::global_asm!(".globl init_module\n.set init_module, rmnet_offload_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, rmnet_offload_exit");

// source line 25
unsafe extern "C" fn rmnet_offload_state_deregister_cb() {
    let mut port: *mut rmnet_port = (*(rmnet_offload)).core_port;
    let mut dl_state: *mut rmnet_offload_dl_marker_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_dl_marker_state);
    qmi_rmnet_ps_ind_deregister(((port) as *mut core::ffi::c_void), (((&raw mut (*(rmnet_offload)).powersave_ind)) as *mut qmi_rmnet_ps_ind));
    dl_state = (((&raw mut (*(rmnet_offload)).dl_marker_state)) as *mut rmnet_offload_dl_marker_state);
    if (*(dl_state)).dl_marker_cb_registered {
        rmnet_map_dl_ind_deregister(port, (((&raw mut (*(dl_state)).dl_ind)) as *mut rmnet_map_dl_ind));
    }
}

// source line 36
unsafe extern "C" fn rmnet_offload_state_free() {
    let mut flush_list: list_head = core::mem::zeroed::<list_head>();
    flush_list = { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (flush_list))) as *mut list_head);
__init.prev = (((&raw mut (flush_list))) as *mut list_head);
__init };
    if (!(!(rmnet_offload).is_null())) {
        return;
    }
    rmnet_offload_state_deregister_cb();
    rmnet_offload_unset_hooks();
    rmnet_offload_engine_disable_chain_flush();
    synchronize_rcu();
    rmnet_offload_engine_flush_all_flows((((&raw mut (flush_list))) as *mut list_head));
    rmnet_offload_engine_exit();
    kfree(((rmnet_offload) as *const core::ffi::c_void));
    rmnet_offload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_state);
}

// source line 59
unsafe extern "C" fn rmnet_offload_state_register_cb() -> i32 {
    let mut port: *mut rmnet_port = (*(rmnet_offload)).core_port;
    let mut ps_ind: *mut qmi_rmnet_ps_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_rmnet_ps_ind);
    let mut dl_state: *mut rmnet_offload_dl_marker_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_dl_marker_state);
    let mut dl_ind: *mut rmnet_map_dl_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_dl_ind);
    let mut rc: i32 = (0 as i32);
    ps_ind = (((&raw mut (*(rmnet_offload)).powersave_ind)) as *mut qmi_rmnet_ps_ind);
    (*(ps_ind)).ps_on_handler = Some(rmnet_offload_handle_powersave_on);
    (*(ps_ind)).ps_off_handler = Some(rmnet_offload_handle_powersave_off);
    if (qmi_rmnet_ps_ind_register(((port) as *mut core::ffi::c_void), ps_ind)) != 0 {
        rc = (1 as i32);
        { {
}
_printk(((b"\x014%s(): PS CB registration failed\n\0".as_ptr()) as *const u8), ((b"rmnet_offload_state_register_cb\0".as_ptr()) as *const u8)) };
    }
    dl_state = (((&raw mut (*(rmnet_offload)).dl_marker_state)) as *mut rmnet_offload_dl_marker_state);
    dl_ind = (((&raw mut (*(dl_state)).dl_ind)) as *mut rmnet_map_dl_ind);
    (*(dl_ind)).priority = (0 as u8);
    (*(dl_ind)).dl_hdr_handler_v2 = Some(rmnet_offload_handle_dl_header);
    (*(dl_ind)).dl_trl_handler_v2 = Some(rmnet_offload_handle_dl_trailer);
    if (rmnet_map_dl_ind_register(port, dl_ind)) != 0 {
        rc = (1 as i32);
        { {
}
_printk(((b"\x014%s(): DL CB registratation failed\n\0".as_ptr()) as *const u8), ((b"rmnet_offload_state_register_cb\0".as_ptr()) as *const u8)) };
    } else {
        (*(dl_state)).dl_marker_cb_registered = ((1 as i32)) != 0;
    }
    rmnet_offload_engine_enable_chain_flush();
    return rc;
}

// source line 100
unsafe extern "C" fn rmnet_offload_state_init(mut port: *mut rmnet_port) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail: {
        rmnet_offload = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((5312u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((5312u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut rmnet_offload_state);
        if (!(!(rmnet_offload).is_null())) {
            { {
}
_printk(((b"\x013%s(): Resource allocation failed\n\0".as_ptr()) as *const u8), ((b"rmnet_offload_state_init\0".as_ptr()) as *const u8)) };
            return (2 as i32);
        }
        (*(rmnet_offload)).core_port = port;
        rc = rmnet_offload_engine_init();
        if ((rc) < ((0 as i32))) {
            break '__lbl_fail;
        }
        rc = rmnet_offload_state_register_cb();
        if ((rc) != ((0 as i32))) {
            { {
}
_printk(((b"\x014%s(): Callback registration failed\n\0".as_ptr()) as *const u8), ((b"rmnet_offload_state_init\0".as_ptr()) as *const u8)) };
        }
        (*(rmnet_offload)).rmnet_offload_vnd_count = (((1 as i32)) as u8);
        rmnet_offload_set_hooks();
        return rc;
    } // label: fail
    kfree(((rmnet_offload) as *const core::ffi::c_void));
    rmnet_offload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_state);
    return rc;
    0 as i32
}

// source line 139
unsafe extern "C" fn rmnet_offload_state_notifier(mut nb: *mut notifier_block, mut notify_event: u64, mut notify_data: *mut core::ffi::c_void) -> i32 {
    let mut device: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut port: *mut rmnet_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_port);
    let mut r#priv: *mut rmnet_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_priv);
    let mut rc: i32 = 0 as i32;
    '__lbl_done: {
        device = netdev_notifier_info_to_dev(((notify_data) as *const netdev_notifier_info));
        nb;
        if (((!(!(device).is_null()))) || ((strncmp((((((&raw mut (*(device)).name)) as *mut u8)) as *const u8), ((b"rmnet_data\0".as_ptr()) as *const u8), (((10 as i32)) as u64))) != 0)) {
            break '__lbl_done;
        }
        match ((notify_event) as i128) {
            5 => '__kf_sw_1: {
                if !(rmnet_offload).is_null() {
                    { let __lp = ((&raw mut (*(rmnet_offload)).rmnet_offload_vnd_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    break '__lbl_done;
                }
                r#priv = ((netdev_priv(((device) as *const net_device))) as *mut rmnet_priv);
                port = rmnet_get_port((*(r#priv)).real_dev);
                if (!(!(port).is_null())) {
                    { {
}
_printk(((b"\x013%s(): Invalid rmnet configuration on %s\n\0".as_ptr()) as *const u8), ((b"rmnet_offload_state_notifier\0".as_ptr()) as *const u8), (((&raw mut (*(device)).name)) as *mut u8)) };
                    break '__lbl_done;
                }
                { {
}
_printk(((b"\x016%s(): Initializing on device %s\n\0".as_ptr()) as *const u8), ((b"rmnet_offload_state_notifier\0".as_ptr()) as *const u8), (((&raw mut (*(device)).name)) as *mut u8)) };
                rc = rmnet_offload_state_init(port);
                if ((rc) == ((2 as i32))) {
                    { {
}
_printk(((b"\x013%s(): Initialization failed\n\0".as_ptr()) as *const u8), ((b"rmnet_offload_state_notifier\0".as_ptr()) as *const u8)) };
                    break '__lbl_done;
                }
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                if (!(!(rmnet_offload).is_null())) {
                    break '__lbl_done;
                }
                if ({ let __lp = ((&raw mut (*(rmnet_offload)).rmnet_offload_vnd_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) != 0 {
                    break '__lbl_done;
                }
                { {
}
_printk(((b"\x016%s(): Uninitializing on device %s\n\0".as_ptr()) as *const u8), ((b"rmnet_offload_state_notifier\0".as_ptr()) as *const u8), (((&raw mut (*(device)).name)) as *mut u8)) };
                rmnet_offload_state_free();
                break '__kf_sw_1;
            },
            _ => {}
        }
    } // label: done
    return (0 as i32);
    0 as i32
}

// source line 203
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn rmnet_offload_init() -> i32 {
    { {
}
_printk(((b"\x016%s(): rmnet_offload initializing\n\0".as_ptr()) as *const u8), ((b"rmnet_offload_init\0".as_ptr()) as *const u8)) };
    return register_netdevice_notifier((((&raw mut (rmnet_offload_state_notifier_block))) as *mut notifier_block));
}

// source line 209
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn rmnet_offload_exit() {
    { {
}
_printk(((b"\x016%s(): rmnet_offload exiting\n\0".as_ptr()) as *const u8), ((b"rmnet_offload_exit\0".as_ptr()) as *const u8)) };
    unregister_netdevice_notifier((((&raw mut (rmnet_offload_state_notifier_block))) as *mut notifier_block));
}

// source line 216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_state_get() -> *mut rmnet_offload_state {
    return rmnet_offload;
}

