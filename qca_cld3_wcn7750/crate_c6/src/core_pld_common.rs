// ===========================================================================
// LAYER 1: Module Core Logic — pld_common
// Source: qcom/opensource/wlan/qcacld-3.0/core/pld/src/pld_common.c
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
    pub static mut pld_ctx: *mut pld_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pld_context);
}
use __globals::pld_ctx;

// source line 93
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_init() -> i32 {
    let mut pld_context: *mut pld_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pld_context);
    pld_context = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut pld_context);
    if (!(!(pld_context).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        spinlock_check((((&raw mut (*(pld_context)).pld_lock)) as *mut spinlock));
        (*((((&raw mut (*(pld_context)).pld_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    INIT_LIST_HEAD((((&raw mut (*(pld_context)).dev_list)) as *mut list_head));
    pld_ctx = pld_context;
    return (0 as i32);
}

// source line 110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_deinit() {
    let mut dev_node: *mut dev_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dev_node);
    let mut pld_context: *mut pld_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pld_context);
    let mut flags: u64 = 0 as u64;
    pld_context = pld_ctx;
    if (!(!(pld_context).is_null())) {
        pld_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pld_context);
        return;
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(pld_context)).pld_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    '__kf_loop_1: while (!((list_empty((((((&raw mut (*(pld_context)).dev_list)) as *mut list_head)) as *const list_head))) != 0)) {
        dev_node = { {
}
((((((((*((((&raw mut (*(pld_context)).dev_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dev_node) };
        list_del((((&raw mut (*(dev_node)).list)) as *mut list_head));
        kfree(((dev_node) as *const core::ffi::c_void));
    }
    spin_unlock_irqrestore((((&raw mut (*(pld_context)).pld_lock)) as *mut spinlock), flags);
    kfree(((pld_context) as *const core::ffi::c_void));
    pld_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pld_context);
}

// source line 136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_set_mode(mut mode: u8) -> i32 {
    if (!(!(pld_ctx).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(pld_ctx)).mode = mode;
    return (0 as i32);
}

// source line 145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_get_global_context() -> *mut pld_context {
    return pld_ctx;
}

// source line 150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_add_dev(mut pld_context: *mut pld_context, mut dev: *mut device, mut ifdev: *mut device, mut r#type: i32) -> i32 {
    let mut flags: u64 = 0 as u64;
    let mut dev_node: *mut dev_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dev_node);
    dev_node = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dev_node);
    if (!(!(dev_node).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(dev_node)).dev = dev;
    (*(dev_node)).ifdev = ifdev;
    (*(dev_node)).bus_type = r#type;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(pld_context)).pld_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    list_add_tail((((&raw mut (*(dev_node)).list)) as *mut list_head), (((&raw mut (*(pld_context)).dev_list)) as *mut list_head));
    spin_unlock_irqrestore((((&raw mut (*(pld_context)).pld_lock)) as *mut spinlock), flags);
    return (0 as i32);
}

// source line 172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_del_dev(mut pld_context: *mut pld_context, mut dev: *mut device) {
    let mut flags: u64 = 0 as u64;
    let mut dev_node: *mut dev_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dev_node);
    let mut tmp: *mut dev_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dev_node);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(pld_context)).pld_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        { { let __v: *mut dev_node = { {
}
((((((((*((((&raw mut (*(pld_context)).dev_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dev_node) }; dev_node = __v; __v }; { let __v: *mut dev_node = { {
}
(((((((((*(dev_node)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dev_node) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut dev_node = tmp; dev_node = __v; __v }; { let __v: *mut dev_node = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dev_node) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(dev_node)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(pld_context)).dev_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(dev_node)).dev) == (dev)) {
                list_del((((&raw mut (*(dev_node)).list)) as *mut list_head));
                kfree(((dev_node) as *const core::ffi::c_void));
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(pld_context)).pld_lock)) as *mut spinlock), flags);
}

// source line 188
unsafe extern "C" fn pld_get_dev_node(mut dev: *mut device) -> *mut dev_node {
    let mut pld_context: *mut pld_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pld_context);
    let mut dev_node: *mut dev_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dev_node);
    let mut flags: u64 = 0 as u64;
    pld_context = pld_get_global_context();
    if (((!(!(dev).is_null()))) || ((!(!(pld_context).is_null())))) {
        { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid info: dev %pK, context %pK\n\0".as_ptr()) as *const u8), ((b"pld_get_dev_node\0".as_ptr()) as *const u8), (198 as i32), dev, pld_context) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dev_node);
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(pld_context)).pld_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        dev_node = { {
}
((((((((*((((&raw mut (*(pld_context)).dev_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dev_node) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dev_node = { {
}
(((((((((*(dev_node)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dev_node) }; dev_node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(dev_node)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(pld_context)).dev_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(dev_node)).dev) == (dev)) {
                spin_unlock_irqrestore((((&raw mut (*(pld_context)).pld_lock)) as *mut spinlock), flags);
                return dev_node;
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(pld_context)).pld_lock)) as *mut spinlock), flags);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dev_node);
}

// source line 214
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_get_bus_type(mut dev: *mut device) -> i32 {
    let mut dev_node: *mut dev_node = pld_get_dev_node(dev);
    if !(dev_node).is_null() {
        return (*(dev_node)).bus_type;
    } else {
        return ((-1i128) as i32);
    }
    0 as i32
}

// source line 230
unsafe extern "C" fn pld_get_if_dev(mut dev: *mut device) -> *mut device {
    let mut dev_node: *mut dev_node = pld_get_dev_node(dev);
    if !(dev_node).is_null() {
        return (*(dev_node)).ifdev;
    } else {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut device)
}

// source line 240
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_register_driver(mut ops: *mut pld_driver_ops) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut pld_context: *mut pld_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pld_context);
    let mut __ticks: u64 = 0 as u64;
    let mut __ticks__2: u64 = 0 as u64;
    let mut __ticks__4: u64 = 0 as u64;
    static mut __last_ticks: u64 = 0 as u64;
    static mut __last_ticks__1: u64 = 0 as u64;
    static mut __last_ticks__3: u64 = 0 as u64;
    '__lbl_out: {
        '__lbl_fail_pcie: {
            '__lbl_fail_snoc: {
                '__lbl_fail_sdio: {
                    '__lbl_fail_snoc_fw_sim: {
                        '__lbl_fail_pcie_fw_sim: {
                            '__lbl_fail_usb: {
                                '__lbl_fail_ipci: {
                                    ret = (0 as i32);
                                    pld_context = pld_get_global_context();
                                    if (!(!(pld_context).is_null())) {
                                        { {
}
_printk(((b"\x013wlan_pld:%s:%d:: global context is NULL\n\0".as_ptr()) as *const u8), ((b"pld_register_driver\0".as_ptr()) as *const u8), (248 as i32)) };
                                        ret = ((19 as i32)).wrapping_neg();
                                        break '__lbl_out;
                                    }
                                    if !((*(pld_context)).ops).is_null() {
                                        { {
}
_printk(((b"\x013wlan_pld:%s:%d:: driver already registered\n\0".as_ptr()) as *const u8), ((b"pld_register_driver\0".as_ptr()) as *const u8), (254 as i32)) };
                                        ret = ((17 as i32)).wrapping_neg();
                                        break '__lbl_out;
                                    }
                                    if (((((((((!(!(ops).is_null()))) || ((!(((*(ops)).probe).is_some()))))) || ((!(((*(ops)).remove).is_some()))))) || ((!(((*(ops)).suspend).is_some()))))) || ((!(((*(ops)).resume).is_some())))) {
                                        { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Required callback functions are missing\n\0".as_ptr()) as *const u8), ((b"pld_register_driver\0".as_ptr()) as *const u8), (261 as i32)) };
                                        ret = ((22 as i32)).wrapping_neg();
                                        break '__lbl_out;
                                    }
                                    (*(pld_context)).ops = ops;
                                    (*(pld_context)).pld_driver_state = (0 as u32);
                                    ret = pld_pcie_register_driver();
                                    if (ret) != 0 {
                                        {
                                            __ticks = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
                                            if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((1800 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
                                                { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Fail to register pcie driver\n\0".as_ptr()) as *const u8), ((b"pld_register_driver\0".as_ptr()) as *const u8), (271 as i32)) };
                                                __last_ticks = __ticks;
                                            }
                                        }
                                        break '__lbl_fail_pcie;
                                    }
                                    { let __lp = ((&raw mut (*(pld_context)).pld_driver_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
                                    ret = pld_snoc_register_driver();
                                    if (ret) != 0 {
                                        {
                                            __ticks__2 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
                                            if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((1800 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
                                                { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Fail to register snoc driver\n\0".as_ptr()) as *const u8), ((b"pld_register_driver\0".as_ptr()) as *const u8), (278 as i32)) };
                                                __last_ticks__1 = __ticks__2;
                                            }
                                        }
                                        break '__lbl_fail_snoc;
                                    }
                                    { let __lp = ((&raw mut (*(pld_context)).pld_driver_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
                                    ret = pld_sdio_register_driver();
                                    if (ret) != 0 {
                                        { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Fail to register sdio driver\n\0".as_ptr()) as *const u8), ((b"pld_register_driver\0".as_ptr()) as *const u8), (285 as i32)) };
                                        break '__lbl_fail_sdio;
                                    }
                                    { let __lp = ((&raw mut (*(pld_context)).pld_driver_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as u64)) as u32))); *__lp = __nv; __nv };
                                    ret = pld_snoc_fw_sim_register_driver();
                                    if (ret) != 0 {
                                        { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Fail to register snoc fw sim driver\n\0".as_ptr()) as *const u8), ((b"pld_register_driver\0".as_ptr()) as *const u8), (292 as i32)) };
                                        break '__lbl_fail_snoc_fw_sim;
                                    }
                                    { let __lp = ((&raw mut (*(pld_context)).pld_driver_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as u64)) as u32))); *__lp = __nv; __nv };
                                    ret = pld_pcie_fw_sim_register_driver();
                                    if (ret) != 0 {
                                        { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Fail to register pcie fw sim driver\n\0".as_ptr()) as *const u8), ((b"pld_register_driver\0".as_ptr()) as *const u8), (299 as i32)) };
                                        break '__lbl_fail_pcie_fw_sim;
                                    }
                                    { let __lp = ((&raw mut (*(pld_context)).pld_driver_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32 as u64)) as u32))); *__lp = __nv; __nv };
                                    ret = pld_usb_register_driver();
                                    if (ret) != 0 {
                                        { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Fail to register usb driver\n\0".as_ptr()) as *const u8), ((b"pld_register_driver\0".as_ptr()) as *const u8), (306 as i32)) };
                                        break '__lbl_fail_usb;
                                    }
                                    { let __lp = ((&raw mut (*(pld_context)).pld_driver_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as u64)) as u32))); *__lp = __nv; __nv };
                                    ret = pld_ipci_register_driver();
                                    if (ret) != 0 {
                                        {
                                            __ticks__4 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
                                            if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__3).wrapping_add((((1800 as i32)) as u64)))).wrapping_sub(__ticks__4))) as i64)) < ((0 as i64))))) {
                                                { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Fail to register ipci driver\n\0".as_ptr()) as *const u8), ((b"pld_register_driver\0".as_ptr()) as *const u8), (313 as i32)) };
                                                __last_ticks__3 = __ticks__4;
                                            }
                                        }
                                        break '__lbl_fail_ipci;
                                    }
                                    { let __lp = ((&raw mut (*(pld_context)).pld_driver_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as u64)) as u32))); *__lp = __nv; __nv };
                                    return ret;
                                } // label: fail_ipci
                                pld_usb_unregister_driver();
                            } // label: fail_usb
                            pld_pcie_fw_sim_unregister_driver();
                        } // label: fail_pcie_fw_sim
                        pld_snoc_fw_sim_unregister_driver();
                    } // label: fail_snoc_fw_sim
                    pld_sdio_unregister_driver();
                } // label: fail_sdio
                pld_snoc_unregister_driver();
            } // label: fail_snoc
            pld_pcie_unregister_driver();
        } // label: fail_pcie
        (*(pld_context)).pld_driver_state = (0 as u32);
        (*(pld_context)).ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pld_driver_ops);
    } // label: out
    return ret;
    0 as i32
}

// source line 339
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_unregister_driver() {
    let mut pld_context: *mut pld_context = pld_get_global_context();
    if (!(!(pld_context).is_null())) {
        { {
}
_printk(((b"\x013wlan_pld:%s:%d:: global context is NULL\n\0".as_ptr()) as *const u8), ((b"pld_unregister_driver\0".as_ptr()) as *const u8), (346 as i32)) };
        return;
    }
    if (!(!((*(pld_context)).ops).is_null())) {
        { {
}
_printk(((b"\x013wlan_pld:%s:%d:: driver not registered\n\0".as_ptr()) as *const u8), ((b"pld_unregister_driver\0".as_ptr()) as *const u8), (351 as i32)) };
        return;
    }
    pld_pcie_unregister_driver();
    pld_snoc_fw_sim_unregister_driver();
    pld_pcie_fw_sim_unregister_driver();
    pld_snoc_unregister_driver();
    pld_sdio_unregister_driver();
    pld_usb_unregister_driver();
    pld_ipci_unregister_driver();
    (*(pld_context)).pld_driver_state = (0 as u32);
    (*(pld_context)).ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pld_driver_ops);
}

// source line 368
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_wlan_enable(mut dev: *mut device, mut config: *mut pld_wlan_enable_cfg, mut mode: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut ifdev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_wlan_enable(dev, config, mode, ((b"5.2.1.127I\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ret = pld_snoc_wlan_enable(dev, config, mode, ((b"5.2.1.127I\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ret = pld_snoc_fw_sim_wlan_enable(dev, config, mode, ((b"5.2.1.127I\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        5 | 7 => '__kf_sw_1: {
            ret = pld_pcie_fw_sim_wlan_enable(dev, config, mode, ((b"5.2.1.127I\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ret = pld_sdio_wlan_enable(dev, config, mode, ((b"5.2.1.127I\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ifdev = pld_get_if_dev(dev);
            ret = pld_usb_wlan_enable(ifdev, config, mode, ((b"5.2.1.127I\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_wlan_enable(dev, config, mode, ((b"5.2.1.127I\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 409
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_wlan_disable(mut dev: *mut device, mut mode: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_wlan_disable(dev, mode);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ret = pld_snoc_wlan_disable(dev, mode);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ret = pld_snoc_fw_sim_wlan_disable(dev, mode);
            break '__kf_sw_1;
        },
        5 | 7 => '__kf_sw_1: {
            ret = pld_pcie_fw_sim_wlan_disable(dev, mode);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_wlan_disable(dev, mode);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 440
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_wlan_hw_enable() -> i32 {
    return pld_pcie_wlan_hw_enable();
}

// source line 445
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_set_fw_log_mode(mut dev: *mut device, mut fw_log_mode: u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_set_fw_log_mode(dev, fw_log_mode);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ret = pld_snoc_set_fw_log_mode(dev, fw_log_mode);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_set_fw_log_mode(dev, fw_log_mode);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_get_default_fw_files(mut pfw_files: *mut pld_fw_files) {
    memset(((pfw_files) as *mut core::ffi::c_void), (0 as i32), (2295u64));
    sized_strscpy((((&raw mut (*(pfw_files)).image_file)) as *mut u8), ((b"wcn7750/athwlan.bin\0".as_ptr()) as *const u8), (((255 as i32)) as u64));
    sized_strscpy((((&raw mut (*(pfw_files)).board_data)) as *mut u8), ((b"wcn7750/fakeboar.bin\0".as_ptr()) as *const u8), (((255 as i32)) as u64));
    sized_strscpy((((&raw mut (*(pfw_files)).otp_data)) as *mut u8), ((b"wcn7750/otp.bin\0".as_ptr()) as *const u8), (((255 as i32)) as u64));
    sized_strscpy((((&raw mut (*(pfw_files)).utf_file)) as *mut u8), ((b"wcn7750/utf.bin\0".as_ptr()) as *const u8), (((255 as i32)) as u64));
    sized_strscpy((((&raw mut (*(pfw_files)).utf_board_data)) as *mut u8), ((b"wcn7750/fakeboar.bin\0".as_ptr()) as *const u8), (((255 as i32)) as u64));
    sized_strscpy((((&raw mut (*(pfw_files)).epping_file)) as *mut u8), ((b"wcn7750/epping.bin\0".as_ptr()) as *const u8), (((255 as i32)) as u64));
    sized_strscpy((((&raw mut (*(pfw_files)).setup_file)) as *mut u8), ((b"wcn7750/athsetup.bin\0".as_ptr()) as *const u8), (((255 as i32)) as u64));
}

// source line 492
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_get_fw_files_for_target(mut dev: *mut device, mut pfw_files: *mut pld_fw_files, mut target_type: u32, mut target_version: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_get_fw_files_for_target(dev, pfw_files, target_type, target_version);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 | 6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ret = pld_sdio_get_fw_files_for_target(pfw_files, target_type, target_version);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ret = pld_usb_get_fw_files_for_target(pfw_files, target_type, target_version);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 528
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_prevent_l1(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_prevent_l1(dev);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 | 2 | 3 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_prevent_l1(dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_prevent_l1\0".as_ptr()) as *const u8), (548 as i32)) };
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 555
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_allow_l1(mut dev: *mut device) {
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            pld_pcie_allow_l1(dev);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 | 2 | 3 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            pld_ipci_allow_l1(dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_allow_l1\0".as_ptr()) as *const u8), (572 as i32)) };
            break '__kf_sw_1;
        },
    }
}

// source line 577
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_get_mhi_state(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((pld_get_bus_type(dev)) as i128) {
        0 | 5 | 7 | 4 | 1 | 2 | 3 => '__kf_sw_1: {
            ret = (1 as i32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_mhi_state(dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_get_mhi_state\0".as_ptr()) as *const u8), (595 as i32)) };
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 601
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_set_pcie_gen_speed(mut dev: *mut device, mut pcie_gen_speed: u8) -> i32 {
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_set_gen_speed(dev, pcie_gen_speed);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_set_pcie_gen_speed\0".as_ptr()) as *const u8), (610 as i32)) };
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 616
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_is_pci_link_down(mut dev: *mut device) {
    match ((pld_get_bus_type(dev)) as i128) {
        5 | 7 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            pld_pcie_link_down(dev);
            break '__kf_sw_1;
        },
        4 | 1 | 6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_is_pci_link_down\0".as_ptr()) as *const u8), (630 as i32)) };
            break '__kf_sw_1;
        },
    }
}

// source line 635
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_get_bus_reg_dump(mut dev: *mut device, mut buf: *mut u8, mut len: u32) {
    match ((pld_get_bus_type(dev)) as i128) {
        5 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            pld_pcie_get_reg_dump(dev, buf, len);
            break '__kf_sw_1;
        },
        4 | 1 | 6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_get_bus_reg_dump\0".as_ptr()) as *const u8), (648 as i32)) };
            break '__kf_sw_1;
        },
    }
}

// source line 653
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_schedule_recovery_work(mut dev: *mut device, mut reason: u32) {
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            pld_pcie_schedule_recovery_work(dev, reason);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 | 6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_schedule_recovery_work\0".as_ptr()) as *const u8), (667 as i32)) };
            break '__kf_sw_1;
        },
    }
}

// source line 672
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_wlan_pm_control(mut dev: *mut device, mut vote: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_wlan_pm_control(dev, vote);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 697
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_get_virt_ramdump_mem(mut dev: *mut device, mut size: *mut u64) -> *mut core::ffi::c_void {
    let mut mem: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            mem = pld_pcie_get_virt_ramdump_mem(dev, size);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 | 6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            mem = pld_sdio_get_virt_ramdump_mem(dev, size);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_get_virt_ramdump_mem\0".as_ptr()) as *const u8), (715 as i32)) };
            break '__kf_sw_1;
        },
    }
    return mem;
}

// source line 722
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_release_virt_ramdump_mem(mut dev: *mut device, mut address: *mut core::ffi::c_void) {
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            pld_pcie_release_virt_ramdump_mem(address);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 | 6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            pld_sdio_release_virt_ramdump_mem(address);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_release_virt_ramdump_mem\0".as_ptr()) as *const u8), (738 as i32)) };
            break '__kf_sw_1;
        },
    }
}

// source line 743
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_device_crashed(mut dev: *mut device) {
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            pld_pcie_device_crashed(dev);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            pld_sdio_device_crashed(dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_device_crashed\0".as_ptr()) as *const u8), (760 as i32)) };
            break '__kf_sw_1;
        },
    }
}

// source line 765
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_device_self_recovery(mut dev: *mut device, mut reason: u32) {
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            pld_pcie_device_self_recovery(dev, reason);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            pld_sdio_device_self_recovery(dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_device_self_recovery\0".as_ptr()) as *const u8), (783 as i32)) };
            break '__kf_sw_1;
        },
    }
}

// source line 788
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_intr_notify_q6(mut dev: *mut device) {
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            pld_pcie_intr_notify_q6(dev);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 | 6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_intr_notify_q6\0".as_ptr()) as *const u8), (801 as i32)) };
            break '__kf_sw_1;
        },
    }
}

// source line 806
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_request_pm_qos(mut dev: *mut device, mut qos_val: u32) {
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            pld_pcie_request_pm_qos(dev, qos_val);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_request_pm_qos\0".as_ptr()) as *const u8), (825 as i32)) };
            break '__kf_sw_1;
        },
    }
}

// source line 830
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_remove_pm_qos(mut dev: *mut device) {
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            pld_pcie_remove_pm_qos(dev);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_remove_pm_qos\0".as_ptr()) as *const u8), (847 as i32)) };
            break '__kf_sw_1;
        },
    }
}

// source line 852
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_request_bus_bandwidth(mut dev: *mut device, mut bandwidth: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_request_bus_bandwidth(dev, bandwidth);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_request_bus_bandwidth(dev, bandwidth);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 879
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_is_direct_link_supported(mut dev: *mut device) -> bool {
    let mut ret: bool = ((0 as i32)) != 0;
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_is_direct_link_supported(dev);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 | 6 => '__kf_sw_1: {
            ret = pld_ipci_is_direct_link_supported(dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 902
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_audio_is_direct_link_supported(mut dev: *mut device) -> bool {
    let mut ret: bool = ((0 as i32)) != 0;
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_audio_is_direct_link_supported(dev);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 | 6 => '__kf_sw_1: {
            ret = pld_ipci_audio_is_direct_link_supported(dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 925
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_get_direct_link_sid(mut dev: *mut device, mut sid: *mut u16) -> i32 {
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_get_direct_link_sid(dev, sid);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_get_direct_link_sid(dev, sid);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 943
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_is_audio_shared_iommu_group(mut dev: *mut device) -> bool {
    let mut ret: bool = ((0 as i32)) != 0;
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_is_audio_shared_iommu_group(dev);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_is_audio_shared_iommu_group(dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 961
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_is_ipa_shared_smmu_enable(mut dev: *mut device) -> bool {
    let mut ret: bool = ((0 as i32)) != 0;
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_is_ipa_shared_smmu_enable(dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 976
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_get_platform_cap(mut dev: *mut device, mut cap: *mut pld_platform_cap) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_get_platform_cap(dev, cap);
            break '__kf_sw_1;
        },
        5 | 7 => '__kf_sw_1: {
            ret = pld_pcie_fw_sim_get_platform_cap(dev, cap);
            break '__kf_sw_1;
        },
        4 | 1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1003
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_get_sha_hash(mut dev: *mut device, mut data: *const u8, mut data_len: u32, mut hash_idx: *mut u8, mut out: *mut u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_get_sha_hash(dev, data, data_len, hash_idx, out);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1030
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_get_fw_ptr(mut dev: *mut device) -> *mut core::ffi::c_void {
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            ptr = pld_pcie_get_fw_ptr(dev);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 | 6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_get_fw_ptr\0".as_ptr()) as *const u8), (1047 as i32)) };
            break '__kf_sw_1;
        },
    }
    return ptr;
}

// source line 1054
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_auto_suspend(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_auto_suspend(dev);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1079
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_auto_resume(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_auto_resume(dev);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_force_wake_request(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_force_wake_request(dev);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 | 2 | 3 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_force_wake_request(dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_force_wake_request\0".as_ptr()) as *const u8), (1124 as i32), r#type) };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_force_wake_request_sync(mut dev: *mut device, mut timeout_us: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_force_wake_request_sync(dev, timeout_us);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 | 2 | 3 | 6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_force_wake_request_sync\0".as_ptr()) as *const u8), (1150 as i32), r#type) };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_exit_power_save(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        0 | 5 | 4 | 1 | 2 | 3 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            ret = pld_pcie_fw_sim_exit_power_save(dev);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_exit_power_save(dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_exit_power_save\0".as_ptr()) as *const u8), (1178 as i32), r#type) };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1186
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_is_device_awake(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (1 as i32);
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_is_device_awake(dev);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 | 2 | 3 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_is_device_awake(dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_is_device_awake\0".as_ptr()) as *const u8), (1206 as i32), r#type) };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1214
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_is_pci_ep_awake(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (1 as i32);
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        0 | 5 | 7 | 4 | 1 | 2 | 3 => '__kf_sw_1: {
            ret = ((524 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_is_pci_ep_awake(dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_is_pci_ep_awake\0".as_ptr()) as *const u8), (1233 as i32), r#type) };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_force_wake_release(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_force_wake_release(dev);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 | 2 | 3 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_force_wake_release(dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_force_wake_release\0".as_ptr()) as *const u8), (1261 as i32), r#type) };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1269
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_ce_request_irq(mut dev: *mut device, mut ce_id: u32, mut handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, mut flags: u64, mut name: *const u8, mut ctx: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((pld_get_bus_type(dev)) as i128) {
        1 => '__kf_sw_1: {
            ret = pld_snoc_ce_request_irq(dev, ce_id, handler, flags, name, ctx);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ret = pld_snoc_fw_sim_ce_request_irq(dev, ce_id, handler, flags, name, ctx);
            break '__kf_sw_1;
        },
        5 | 7 | 0 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1298
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_ce_free_irq(mut dev: *mut device, mut ce_id: u32, mut ctx: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((pld_get_bus_type(dev)) as i128) {
        1 => '__kf_sw_1: {
            ret = pld_snoc_ce_free_irq(dev, ce_id, ctx);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ret = pld_snoc_fw_sim_ce_free_irq(dev, ce_id, ctx);
            break '__kf_sw_1;
        },
        5 | 7 | 0 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_enable_irq(mut dev: *mut device, mut ce_id: u32) {
    match ((pld_get_bus_type(dev)) as i128) {
        1 => '__kf_sw_1: {
            pld_snoc_enable_irq(dev, ce_id);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            pld_snoc_fw_sim_enable_irq(dev, ce_id);
            break '__kf_sw_1;
        },
        5 | 7 | 0 | 6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_enable_irq\0".as_ptr()) as *const u8), (1340 as i32)) };
            break '__kf_sw_1;
        },
    }
}

// source line 1345
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_disable_irq(mut dev: *mut device, mut ce_id: u32) {
    match ((pld_get_bus_type(dev)) as i128) {
        1 => '__kf_sw_1: {
            pld_snoc_disable_irq(dev, ce_id);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            pld_snoc_fw_sim_disable_irq(dev, ce_id);
            break '__kf_sw_1;
        },
        5 | 7 | 0 | 6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_disable_irq\0".as_ptr()) as *const u8), (1362 as i32)) };
            break '__kf_sw_1;
        },
    }
}

// source line 1367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_get_soc_info(mut dev: *mut device, mut info: *mut pld_soc_info) -> i32 {
    let mut ret: i32 = (0 as i32);
    memset(((info) as *mut core::ffi::c_void), (0 as i32), (296u64));
    match ((pld_get_bus_type(dev)) as i128) {
        1 => '__kf_sw_1: {
            ret = pld_snoc_get_soc_info(dev, info);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ret = pld_snoc_fw_sim_get_soc_info(dev, info);
            break '__kf_sw_1;
        },
        5 | 7 => '__kf_sw_1: {
            ret = pld_pcie_fw_sim_get_soc_info(dev, info);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            ret = pld_pcie_get_soc_info(dev, info);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_get_soc_info(dev, info);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1399
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_get_ce_id(mut dev: *mut device, mut irq: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((pld_get_bus_type(dev)) as i128) {
        1 => '__kf_sw_1: {
            ret = pld_snoc_get_ce_id(dev, irq);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ret = pld_snoc_fw_sim_get_ce_id(dev, irq);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            ret = pld_pcie_get_ce_id(dev, irq);
            break '__kf_sw_1;
        },
        5 | 7 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1426
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_get_irq(mut dev: *mut device, mut ce_id: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((pld_get_bus_type(dev)) as i128) {
        1 => '__kf_sw_1: {
            ret = pld_snoc_get_irq(dev, ce_id);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ret = pld_snoc_fw_sim_get_irq(dev, ce_id);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_get_irq(dev, ce_id);
            break '__kf_sw_1;
        },
        5 | 7 => '__kf_sw_1: {
            ret = pld_pcie_fw_sim_get_irq(dev, ce_id);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1453
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_lock_reg_window(mut dev: *mut device, mut flags: *mut u64) {
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            pld_pcie_lock_reg_window(dev, flags);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 | 6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_lock_reg_window\0".as_ptr()) as *const u8), (1470 as i32)) };
            break '__kf_sw_1;
        },
    }
}

// source line 1475
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_unlock_reg_window(mut dev: *mut device, mut flags: *mut u64) {
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            pld_pcie_unlock_reg_window(dev, flags);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 | 6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_unlock_reg_window\0".as_ptr()) as *const u8), (1492 as i32)) };
            break '__kf_sw_1;
        },
    }
}

// source line 1497
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_get_pci_slot(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_get_pci_slot(dev);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 | 6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_get_pci_slot\0".as_ptr()) as *const u8), (1512 as i32)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1520
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_power_on(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        5 | 7 | 4 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ret = pld_snoc_power_on(dev);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_power_on(dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_power_on\0".as_ptr()) as *const u8), (1542 as i32)) };
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1549
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_power_off(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        5 | 7 | 4 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ret = pld_snoc_power_off(dev);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_power_off(dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_power_off\0".as_ptr()) as *const u8), (1571 as i32)) };
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1578
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_athdiag_read(mut dev: *mut device, mut offset: u32, mut memtype: u32, mut datalen: u32, mut output: *mut u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((pld_get_bus_type(dev)) as i128) {
        1 => '__kf_sw_1: {
            ret = pld_snoc_athdiag_read(dev, offset, memtype, datalen, output);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            ret = pld_pcie_athdiag_read(dev, offset, memtype, datalen, output);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ret = pld_usb_athdiag_read(dev, offset, memtype, datalen, output);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_athdiag_read(dev, offset, memtype, datalen, output);
            break '__kf_sw_1;
        },
        5 | 7 | 4 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1615
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_athdiag_write(mut dev: *mut device, mut offset: u32, mut memtype: u32, mut datalen: u32, mut input: *mut u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((pld_get_bus_type(dev)) as i128) {
        1 => '__kf_sw_1: {
            ret = pld_snoc_athdiag_write(dev, offset, memtype, datalen, input);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            ret = pld_pcie_athdiag_write(dev, offset, memtype, datalen, input);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ret = pld_usb_athdiag_write(dev, offset, memtype, datalen, input);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_athdiag_write(dev, offset, memtype, datalen, input);
            break '__kf_sw_1;
        },
        5 | 7 | 4 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1653
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_smmu_get_domain(mut dev: *mut device) -> *mut core::ffi::c_void {
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        1 => '__kf_sw_1: {
            ptr = pld_snoc_smmu_get_domain(dev);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            ptr = pld_pcie_smmu_get_domain(dev);
            break '__kf_sw_1;
        },
        5 | 7 | 4 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ptr = pld_ipci_smmu_get_domain(dev);
            break '__kf_sw_1;
        },
        2 | 3 => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Not supported on type %d\n\0".as_ptr()) as *const u8), ((b"pld_smmu_get_domain\0".as_ptr()) as *const u8), (1674 as i32), r#type) };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_smmu_get_domain\0".as_ptr()) as *const u8), (1677 as i32), r#type) };
            break '__kf_sw_1;
        },
    }
    return ptr;
}

// source line 1713
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_get_wifi_kobj(mut dev: *mut device) -> *mut kobject {
    let mut wifi_kobj: *mut kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    wifi_kobj = pld_pcie_get_wifi_kobj(dev);
    return wifi_kobj;
}

// source line 1723
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_smmu_map(mut dev: *mut device, mut paddr: u64, mut iova_addr: *mut u32, mut size: u64) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        1 => '__kf_sw_1: {
            ret = pld_snoc_smmu_map(dev, paddr, iova_addr, size);
            break '__kf_sw_1;
        },
        5 | 7 | 4 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_smmu_map(dev, paddr, iova_addr, size);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            ret = pld_pcie_smmu_map(dev, paddr, iova_addr, size);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_smmu_map\0".as_ptr()) as *const u8), (1744 as i32), r#type) };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1753
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_smmu_unmap(mut dev: *mut device, mut iova_addr: u32, mut size: u64) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        1 => '__kf_sw_1: {
            ret = pld_snoc_smmu_unmap(dev, iova_addr, size);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            ret = pld_pcie_smmu_unmap(dev, iova_addr, size);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_smmu_unmap(dev, iova_addr, size);
            break '__kf_sw_1;
        },
        5 | 7 | 4 => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Not supported on type %d\n\0".as_ptr()) as *const u8), ((b"pld_smmu_unmap\0".as_ptr()) as *const u8), (1772 as i32), r#type) };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_smmu_unmap\0".as_ptr()) as *const u8), (1775 as i32), r#type) };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1784
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_get_user_msi_assignment(mut dev: *mut device, mut user_name: *mut u8, mut num_vectors: *mut i32, mut user_base_data: *mut u32, mut base_vector: *mut u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_get_user_msi_assignment(dev, user_name, num_vectors, user_base_data, base_vector);
            break '__kf_sw_1;
        },
        5 | 7 => '__kf_sw_1: {
            ret = pld_pcie_fw_sim_get_user_msi_assignment(dev, user_name, num_vectors, user_base_data, base_vector);
            break '__kf_sw_1;
        },
        1 | 2 | 3 | 4 => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Not supported on type %d\n\0".as_ptr()) as *const u8), ((b"pld_get_user_msi_assignment\0".as_ptr()) as *const u8), (1809 as i32), r#type) };
            ret = ((19 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_get_user_msi_assignment(dev, user_name, num_vectors, user_base_data, base_vector);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_get_user_msi_assignment\0".as_ptr()) as *const u8), (1819 as i32), r#type) };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1827
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_srng_devm_request_irq(mut dev: *mut device, mut irq: i32, mut handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, mut irqflags: u64, mut devname: *const u8, mut dev_data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            ret = devm_request_irq(dev, ((irq) as u32), handler, irqflags, devname, dev_data);
            break '__kf_sw_1;
        },
        5 | 7 => '__kf_sw_1: {
            ret = pld_pcie_fw_sim_request_irq(dev, irq, handler, irqflags, devname, dev_data);
            break '__kf_sw_1;
        },
        1 | 2 | 3 | 4 => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Not supported on type %d\n\0".as_ptr()) as *const u8), ((b"pld_srng_devm_request_irq\0".as_ptr()) as *const u8), (1851 as i32), r#type) };
            ret = ((19 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = devm_request_irq(dev, ((irq) as u32), handler, irqflags, devname, dev_data);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_srng_devm_request_irq\0".as_ptr()) as *const u8), (1859 as i32), r#type) };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1867
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_srng_request_irq(mut dev: *mut device, mut irq: i32, mut handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, mut irqflags: u64, mut devname: *const u8, mut dev_data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            ret = request_irq(((irq) as u32), handler, irqflags, devname, dev_data);
            break '__kf_sw_1;
        },
        5 | 7 => '__kf_sw_1: {
            ret = pld_pcie_fw_sim_request_irq(dev, irq, handler, irqflags, devname, dev_data);
            break '__kf_sw_1;
        },
        1 | 2 | 3 | 4 => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Not supported on type %d\n\0".as_ptr()) as *const u8), ((b"pld_srng_request_irq\0".as_ptr()) as *const u8), (1889 as i32), r#type) };
            ret = ((19 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = request_irq(((irq) as u32), handler, irqflags, devname, dev_data);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_srng_request_irq\0".as_ptr()) as *const u8), (1896 as i32), r#type) };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1904
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_srng_free_irq(mut dev: *mut device, mut irq: i32, mut dev_data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            free_irq(((irq) as u32), dev_data);
            break '__kf_sw_1;
        },
        5 | 7 => '__kf_sw_1: {
            ret = pld_pcie_fw_sim_free_irq(dev, ((irq) as u32), dev_data);
            break '__kf_sw_1;
        },
        1 | 2 | 3 | 4 => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Not supported on type %d\n\0".as_ptr()) as *const u8), ((b"pld_srng_free_irq\0".as_ptr()) as *const u8), (1921 as i32), r#type) };
            ret = ((19 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            free_irq(((irq) as u32), dev_data);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_srng_free_irq\0".as_ptr()) as *const u8), (1928 as i32), r#type) };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1936
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_srng_enable_irq(mut dev: *mut device, mut irq: i32) {
    match ((pld_get_bus_type(dev)) as i128) {
        1 | 4 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        5 | 7 => '__kf_sw_1: {
            pld_pcie_fw_sim_enable_irq(dev, ((irq) as u32));
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            enable_irq(((irq) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            enable_irq(((irq) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_srng_enable_irq\0".as_ptr()) as *const u8), (1955 as i32)) };
            break '__kf_sw_1;
        },
    }
}

// source line 1960
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_srng_disable_irq(mut dev: *mut device, mut irq: i32) {
    match ((pld_get_bus_type(dev)) as i128) {
        1 | 4 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        5 | 7 => '__kf_sw_1: {
            pld_pcie_fw_sim_disable_irq(dev, ((irq) as u32));
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            disable_irq_nosync(((irq) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            disable_irq_nosync(((irq) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_srng_disable_irq\0".as_ptr()) as *const u8), (1979 as i32)) };
            break '__kf_sw_1;
        },
    }
}

// source line 1984
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_srng_disable_irq_sync(mut dev: *mut device, mut irq: i32) {
    match ((pld_get_bus_type(dev)) as i128) {
        1 | 4 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        5 | 7 => '__kf_sw_1: {
            pld_pcie_fw_sim_disable_irq(dev, ((irq) as u32));
            break '__kf_sw_1;
        },
        0 | 6 => '__kf_sw_1: {
            disable_irq(((irq) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_srng_disable_irq_sync\0".as_ptr()) as *const u8), (2001 as i32)) };
            break '__kf_sw_1;
        },
    }
}

// source line 2006
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_pci_read_config_word(mut pdev: *mut pci_dev, mut offset: i32, mut val: *mut u16) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((pld_get_bus_type((((&raw mut (*(pdev)).dev)) as *mut device))) as i128) {
        1 | 4 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        5 | 7 => '__kf_sw_1: {
            ret = pld_pcie_fw_sim_read_config_word((((&raw mut (*(pdev)).dev)) as *mut device), offset, val);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            ret = pci_read_config_word(((pdev) as *const pci_dev), offset, val);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_pci_read_config_word\0".as_ptr()) as *const u8), (2026 as i32)) };
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 2033
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_pci_write_config_word(mut pdev: *mut pci_dev, mut offset: i32, mut val: u16) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((pld_get_bus_type((((&raw mut (*(pdev)).dev)) as *mut device))) as i128) {
        1 | 4 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        5 | 7 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            ret = pci_write_config_word(((pdev) as *const pci_dev), offset, val);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_pci_write_config_word\0".as_ptr()) as *const u8), (2052 as i32)) };
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 2059
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_pci_read_config_dword(mut pdev: *mut pci_dev, mut offset: i32, mut val: *mut u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((pld_get_bus_type((((&raw mut (*(pdev)).dev)) as *mut device))) as i128) {
        1 | 4 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        5 | 7 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            ret = pci_read_config_dword(((pdev) as *const pci_dev), offset, val);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_pci_read_config_dword\0".as_ptr()) as *const u8), (2078 as i32)) };
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 2085
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_pci_write_config_dword(mut pdev: *mut pci_dev, mut offset: i32, mut val: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((pld_get_bus_type((((&raw mut (*(pdev)).dev)) as *mut device))) as i128) {
        1 | 4 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        5 | 7 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            ret = pci_write_config_dword(((pdev) as *const pci_dev), offset, val);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_pci_write_config_dword\0".as_ptr()) as *const u8), (2104 as i32)) };
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 2111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_get_msi_irq(mut dev: *mut device, mut vector: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_get_msi_irq(dev, vector);
            break '__kf_sw_1;
        },
        5 | 7 => '__kf_sw_1: {
            ret = pld_pcie_fw_sim_get_msi_irq(dev, vector);
            break '__kf_sw_1;
        },
        1 | 2 | 3 | 4 => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Not supported on type %d\n\0".as_ptr()) as *const u8), ((b"pld_get_msi_irq\0".as_ptr()) as *const u8), (2128 as i32), r#type) };
            ret = ((19 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_get_msi_irq(dev, vector);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_get_msi_irq\0".as_ptr()) as *const u8), (2135 as i32), r#type) };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 2143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_get_msi_address(mut dev: *mut device, mut msi_addr_low: *mut u32, mut msi_addr_high: *mut u32) {
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            pld_pcie_get_msi_address(dev, msi_addr_low, msi_addr_high);
            break '__kf_sw_1;
        },
        5 | 7 => '__kf_sw_1: {
            pld_pcie_fw_sim_get_msi_address(dev, msi_addr_low, msi_addr_high);
            break '__kf_sw_1;
        },
        1 | 2 | 3 | 4 => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Not supported on type %d\n\0".as_ptr()) as *const u8), ((b"pld_get_msi_address\0".as_ptr()) as *const u8), (2161 as i32), r#type) };
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            pld_ipci_get_msi_address(dev, msi_addr_low, msi_addr_high);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_get_msi_address\0".as_ptr()) as *const u8), (2167 as i32), r#type) };
            break '__kf_sw_1;
        },
    }
}

// source line 2172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_is_drv_connected(mut dev: *mut device) -> i32 {
    let mut r#type: i32 = pld_get_bus_type(dev);
    let mut ret: i32 = (0 as i32);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_is_drv_connected(dev);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 | 2 | 3 | 6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_is_drv_connected\0".as_ptr()) as *const u8), (2190 as i32), r#type) };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 2198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_socinfo_get_serial_number(mut dev: *mut device) -> u32 {
    let mut ret: u32 = (0 as u32);
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        1 => '__kf_sw_1: {
            ret = pld_snoc_socinfo_get_serial_number(dev);
            break '__kf_sw_1;
        },
        5 | 7 | 0 => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Not supported on type %d\n\0".as_ptr()) as *const u8), ((b"pld_socinfo_get_serial_number\0".as_ptr()) as *const u8), (2210 as i32), r#type) };
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_socinfo_get_serial_number\0".as_ptr()) as *const u8), (2217 as i32), r#type) };
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 2224
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_is_qmi_disable(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        1 => '__kf_sw_1: {
            ret = pld_snoc_is_qmi_disable(dev);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        5 | 7 | 0 | 2 => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Not supported on type %d\n\0".as_ptr()) as *const u8), ((b"pld_is_qmi_disable\0".as_ptr()) as *const u8), (2241 as i32), r#type) };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_is_qmi_disable\0".as_ptr()) as *const u8), (2245 as i32), r#type) };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 2253
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_is_fw_down(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut r#type: i32 = pld_get_bus_type(dev);
    let mut ifdev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    match ((r#type) as i128) {
        1 => '__kf_sw_1: {
            ret = pld_snoc_is_fw_down(dev);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ret = pld_snoc_fw_sim_is_fw_down(dev);
            break '__kf_sw_1;
        },
        5 | 7 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            ret = pld_pcie_is_fw_down(dev);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ifdev = pld_get_if_dev(dev);
            ret = pld_usb_is_fw_down(ifdev);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_is_fw_down(dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_is_fw_down\0".as_ptr()) as *const u8), (2282 as i32), r#type) };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 2311
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_force_assert_target(mut dev: *mut device) -> i32 {
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        1 => '__kf_sw_1: {
            return pld_snoc_force_assert_target(dev);
        },
        0 => '__kf_sw_1: {
            return pld_pcie_force_assert_target(dev);
        },
        5 | 7 => '__kf_sw_1: {
            return ((95 as i32)).wrapping_neg();
        },
        4 | 2 => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
        6 => '__kf_sw_1: {
            return pld_ipci_force_assert_target(dev);
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_force_assert_target\0".as_ptr()) as *const u8), (2329 as i32), r#type) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 2334
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_force_collect_target_dump(mut dev: *mut device) -> i32 {
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            return pld_pcie_collect_rddm(dev);
        },
        5 | 7 | 4 | 1 | 2 | 3 | 6 => '__kf_sw_1: {
            return ((95 as i32)).wrapping_neg();
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_force_collect_target_dump\0".as_ptr()) as *const u8), (2350 as i32), r#type) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 2355
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_qmi_send_get(mut dev: *mut device) -> i32 {
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            return pld_pcie_qmi_send_get(dev);
        },
        1 | 2 | 3 | 6 => '__kf_sw_1: {
            return (0 as i32);
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_qmi_send_get\0".as_ptr()) as *const u8), (2368 as i32), r#type) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 2373
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_qmi_send_put(mut dev: *mut device) -> i32 {
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            return pld_pcie_qmi_send_put(dev);
        },
        1 | 2 | 3 | 6 => '__kf_sw_1: {
            return (0 as i32);
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_qmi_send_put\0".as_ptr()) as *const u8), (2386 as i32), r#type) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 2391
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_qmi_send(mut dev: *mut device, mut r#type: i32, mut cmd: *mut core::ffi::c_void, mut cmd_len: i32, mut cb_ctx: *mut core::ffi::c_void, mut cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32) -> i32>) -> i32 {
    let mut bus_type: i32 = pld_get_bus_type(dev);
    match ((bus_type) as i128) {
        0 => '__kf_sw_1: {
            return pld_pcie_qmi_send(dev, r#type, cmd, cmd_len, cb_ctx, cb);
        },
        1 | 2 | 3 => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
        6 => '__kf_sw_1: {
            return pld_ipci_qmi_send(dev, r#type, cmd, cmd_len, cb_ctx, cb);
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_qmi_send\0".as_ptr()) as *const u8), (2407 as i32), bus_type) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 2412
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_qmi_indication(mut dev: *mut device, mut cb_ctx: *mut core::ffi::c_void, mut cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u16, *mut core::ffi::c_void, i32) -> i32>) -> i32 {
    let mut bus_type: i32 = pld_get_bus_type(dev);
    match ((bus_type) as i128) {
        0 => '__kf_sw_1: {
            return pld_pcie_register_qmi_ind(dev, cb_ctx, cb);
        },
        1 | 2 | 3 => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
        6 => '__kf_sw_1: {
            return pld_ipci_register_qmi_ind(dev, cb_ctx, cb);
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_qmi_indication\0".as_ptr()) as *const u8), (2428 as i32), bus_type) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 2433
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_get_dump_inprogress(mut dev: *mut device, mut val: *mut u8) -> i32 {
    let mut bus_type: i32 = pld_get_bus_type(dev);
    match ((bus_type) as i128) {
        0 => '__kf_sw_1: {
            return pld_pcie_get_dump_inprogress(dev, val);
        },
        1 | 2 | 3 => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
        6 => '__kf_sw_1: {
            return pld_ipci_get_dump_inprogress(dev, val);
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_get_dump_inprogress\0".as_ptr()) as *const u8), (2447 as i32), bus_type) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 2452
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_is_fw_dump_skipped(mut dev: *mut device) -> bool {
    let mut ret: bool = ((0 as i32)) != 0;
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        2 => '__kf_sw_1: {
            ret = pld_sdio_is_fw_dump_skipped();
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 2471
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_is_pdr(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        1 => '__kf_sw_1: {
            ret = pld_snoc_is_pdr();
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 2490
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_is_fw_rejuvenate(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        1 => '__kf_sw_1: {
            ret = pld_snoc_is_fw_rejuvenate();
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 2509
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_have_platform_driver_support(mut dev: *mut device) -> bool {
    let mut ret: bool = ((0 as i32)) != 0;
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_platform_driver_support();
            break '__kf_sw_1;
        },
        5 | 7 => '__kf_sw_1: {
            ret = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        4 | 1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ret = pld_sdio_platform_driver_support();
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_have_platform_driver_support\0".as_ptr()) as *const u8), (2531 as i32)) };
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 2538
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_idle_shutdown(mut dev: *mut device, mut shutdown_cb: Option<unsafe extern "C" fn(*mut device) -> i32>) -> i32 {
    let mut errno: i32 = ((22 as i32)).wrapping_neg();
    let mut r#type: i32 = 0 as i32;
    if (!((shutdown_cb).is_some())) {
        return ((22 as i32)).wrapping_neg();
    }
    r#type = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        2 | 3 => '__kf_sw_1: {
            errno = ((shutdown_cb).unwrap_unchecked())(dev);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            errno = pld_snoc_idle_shutdown(dev);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            errno = pld_pcie_idle_shutdown(dev);
            break '__kf_sw_1;
        },
        5 | 7 => '__kf_sw_1: {
            errno = pld_pcie_fw_sim_idle_shutdown(dev);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            errno = pld_snoc_fw_sim_idle_shutdown(dev);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            errno = pld_ipci_idle_shutdown(dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_idle_shutdown\0".as_ptr()) as *const u8), (2570 as i32), r#type) };
            break '__kf_sw_1;
        },
    }
    return errno;
}

// source line 2577
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_idle_restart(mut dev: *mut device, mut restart_cb: Option<unsafe extern "C" fn(*mut device) -> i32>) -> i32 {
    let mut errno: i32 = ((22 as i32)).wrapping_neg();
    let mut r#type: i32 = 0 as i32;
    if (!((restart_cb).is_some())) {
        return ((22 as i32)).wrapping_neg();
    }
    r#type = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        2 | 3 => '__kf_sw_1: {
            errno = ((restart_cb).unwrap_unchecked())(dev);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            errno = pld_snoc_idle_restart(dev);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            errno = pld_pcie_idle_restart(dev);
            break '__kf_sw_1;
        },
        5 | 7 => '__kf_sw_1: {
            errno = pld_pcie_fw_sim_idle_restart(dev);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            errno = pld_snoc_fw_sim_idle_restart(dev);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            errno = pld_ipci_idle_restart(dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_idle_restart\0".as_ptr()) as *const u8), (2609 as i32), r#type) };
            break '__kf_sw_1;
        },
    }
    return errno;
}

// source line 2616
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_thermal_register(mut dev: *mut device, mut max_state: u64, mut mon_id: i32) -> i32 {
    let mut errno: i32 = ((22 as i32)).wrapping_neg();
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        2 | 3 | 1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            errno = pld_pci_thermal_register(dev, max_state, mon_id);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            errno = pld_pcie_fw_sim_thermal_register(dev, max_state, mon_id);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            errno = pld_ipci_thermal_register(dev, max_state, mon_id);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_thermal_register\0".as_ptr()) as *const u8), (2643 as i32), r#type) };
            break '__kf_sw_1;
        },
    }
    return errno;
}

// source line 2650
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_thermal_unregister(mut dev: *mut device, mut mon_id: i32) {
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        2 | 3 | 1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            pld_pci_thermal_unregister(dev, mon_id);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            pld_pcie_fw_sim_thermal_unregister(dev, mon_id);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            pld_ipci_thermal_unregister(dev, mon_id);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_thermal_unregister\0".as_ptr()) as *const u8), (2674 as i32), r#type) };
            break '__kf_sw_1;
        },
    }
}

// source line 2679
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_set_wfc_mode(mut dev: *mut device, mut wfc_mode: u32) -> i32 {
    let mut errno: i32 = ((524 as i32)).wrapping_neg();
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        2 | 3 | 1 | 7 | 4 | 6 | 5 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            errno = pld_pcie_set_wfc_mode(dev, wfc_mode);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_set_wfc_mode\0".as_ptr()) as *const u8), (2698 as i32), r#type) };
            break '__kf_sw_1;
        },
    }
    return errno;
}

// source line 2704
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_bus_width_type_to_str(mut level: u32) -> *const u8 {
    match ((level) as i128) {
        0 => '__kf_sw_1: {
            return ((b"NONE\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"IDLE\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"LOW\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"MEDIUM\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"HIGH\0".as_ptr()) as *const u8);
        },
        9 => '__kf_sw_1: {
            return ((b"MID_HIGH\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"VERY_HIGH\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"ULTRA_HIGH\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"LOW_LAT\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            if ((level) > ((((6 as i32)) as u32))) {
                return ((b"SUPER_HIGH\0".as_ptr()) as *const u8);
            } else {
                return ((b"INVAL\0".as_ptr()) as *const u8);
            }
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 2734
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_get_thermal_state(mut dev: *mut device, mut thermal_state: *mut u64, mut mon_id: i32) -> i32 {
    let mut errno: i32 = ((22 as i32)).wrapping_neg();
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        2 | 3 | 1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            errno = pld_pci_get_thermal_state(dev, thermal_state, mon_id);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            errno = pld_pcie_fw_sim_get_thermal_state(dev, thermal_state, mon_id);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            errno = pld_ipci_get_thermal_state(dev, thermal_state, mon_id);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_get_thermal_state\0".as_ptr()) as *const u8), (2761 as i32), r#type) };
            break '__kf_sw_1;
        },
    }
    return errno;
}

// source line 2800
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_set_tsf_sync_period(mut dev: *mut device, mut val: u32) {
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            pld_pcie_set_tsf_sync_period(dev, val);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 | 6 | 2 | 3 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_set_tsf_sync_period\0".as_ptr()) as *const u8), (2815 as i32)) };
            break '__kf_sw_1;
        },
    }
}

// source line 2820
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_reset_tsf_sync_period(mut dev: *mut device) {
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            pld_pcie_reset_tsf_sync_period(dev);
            break '__kf_sw_1;
        },
        5 | 7 | 4 | 1 | 6 | 2 | 3 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type\n\0".as_ptr()) as *const u8), ((b"pld_reset_tsf_sync_period\0".as_ptr()) as *const u8), (2835 as i32)) };
            break '__kf_sw_1;
        },
    }
}

// source line 2841
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_is_ipa_offload_disabled(mut dev: *mut device) -> i32 {
    let mut dev_cfg: u64 = (0 as u64);
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        1 => '__kf_sw_1: {
            dev_cfg = pld_snoc_get_device_config();
            break '__kf_sw_1;
        },
        6 | 0 | 2 | 3 | 4 | 5 | 7 => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Not supported on type %d\n\0".as_ptr()) as *const u8), ((b"pld_is_ipa_offload_disabled\0".as_ptr()) as *const u8), (2858 as i32), r#type) };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013wlan_pld:%s:%d:: Invalid device type %d\n\0".as_ptr()) as *const u8), ((b"pld_is_ipa_offload_disabled\0".as_ptr()) as *const u8), (2861 as i32), r#type) };
            break '__kf_sw_1;
        },
    }
    return (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (dev_cfg))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (dev_cfg))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (dev_cfg))) as *mut u64)) as *const u64))) as i32) });
}

// source line 2898
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_is_one_msi(mut dev: *mut device) -> bool {
    let mut ret: bool = ((0 as i32)) != 0;
    let mut r#type: i32 = pld_get_bus_type(dev);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_is_one_msi(dev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 2928
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_audio_smmu_map(mut dev: *mut device, mut paddr: u64, mut iova: u64, mut size: u64) -> i32 {
    let mut ret: i32 = 0 as i32;
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_audio_smmu_map(dev, paddr, iova, size);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_audio_smmu_map(dev, paddr, iova, size);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 2948
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_audio_smmu_unmap(mut dev: *mut device, mut iova: u64, mut size: u64) {
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            pld_pcie_audio_smmu_unmap(dev, iova, size);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            pld_ipci_audio_smmu_unmap(dev, iova, size);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 2962
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_get_fw_lpass_shared_mem(mut dev: *mut device, mut iova: *mut u64, mut size: *mut u64) -> i32 {
    let mut ret: i32 = 0 as i32;
    match ((pld_get_bus_type(dev)) as i128) {
        0 => '__kf_sw_1: {
            ret = pld_pcie_get_fw_lpass_shared_mem(dev, iova, size);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = pld_ipci_get_fw_lpass_shared_mem(dev, iova, size);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 2984
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pld_oem_event_smem_write(mut dev: *mut device, mut flags: i32, mut data: *const u8, mut len: u32) -> i32 {
    return cnss_utils_smem_mailbox_write(dev, flags, data, len);
}

