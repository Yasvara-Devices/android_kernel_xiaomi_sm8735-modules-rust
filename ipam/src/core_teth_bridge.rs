// ===========================================================================
// LAYER 1: Module Core Logic — teth_bridge
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/teth_bridge.c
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
    pub static mut ipa3_teth_ctx: *mut ipa3_teth_bridge_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_teth_bridge_ctx);
    pub static ipa3_teth_bridge_drv_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.unlocked_ioctl = Some(ipa3_teth_bridge_ioctl);
__init } };
}
use __globals::ipa3_teth_ctx;
use __globals::ipa3_teth_bridge_drv_fops;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_teth_bridge_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_teth_bridge_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_teth_bridge_disconnect: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_teth_bridge_disconnect ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_teth_bridge_connect: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_teth_bridge_connect ; .previous");

// source line 69
unsafe extern "C" fn teth_bridge_ipa_cb(mut r#priv: *mut core::ffi::c_void, mut evt: u32, mut data: u64) {
    let mut skb: *mut sk_buff = ((data) as *mut sk_buff);
    (0 as i32);
    if ((evt) != ((0 as u32))) {
        { {
}
_printk(((b"\x013ipa_tethering_bridge %s:%d unexpected event %d\n\0".as_ptr()) as *const u8), ((b"teth_bridge_ipa_cb\0".as_ptr()) as *const u8), (76 as i32), evt) };
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_teth_bridge_73();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"teth_bridge_ipa_cb\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa_tethering_bridge %s:%d Unexpected exception packet from USB, dropping packet\n\0".as_ptr()) as *const u8), ((b"teth_bridge_ipa_cb\0".as_ptr()) as *const u8), (81 as i32)) };
}
 };
    dev_kfree_skb_any(skb);
    (0 as i32);
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_teth_bridge_init(mut params: *mut teth_bridge_init_params) -> i32 {
    (0 as i32);
    if (!(!(params).is_null())) {
        { {
}
_printk(((b"\x013ipa_tethering_bridge %s:%d Bad parameter\n\0".as_ptr()) as *const u8), ((b"ipa3_teth_bridge_init\0".as_ptr()) as *const u8), (105 as i32)) };
        (0 as i32);
        return ((22 as i32)).wrapping_neg();
    }
    (*(params)).usb_notify_cb = Some(teth_bridge_ipa_cb);
    (*(params)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(params)).skip_ep_cfg = ((1 as i32)) != 0;
    (0 as i32);
    return (0 as i32);
}

// source line 126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_teth_bridge_get_pm_hdl(mut client: u32) -> i32 {
    let mut pm_hdl: u32 = 0 as u32;
    (0 as i32);
    if ((client) == ((((20 as i32)) as u32))) {
        pm_hdl = (*((((&raw mut (*(ipa3_teth_ctx)).modem_pm_hdl)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    } else {
        pm_hdl = (*((((&raw mut (*(ipa3_teth_ctx)).modem_pm_hdl)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    }
    if ((pm_hdl) == ((((!((0 as i32)))) as u32))) {
        { {
}
_printk(((b"\x013ipa_tethering_bridge %s:%d Bad parameter\n\0".as_ptr()) as *const u8), ((b"ipa3_teth_bridge_get_pm_hdl\0".as_ptr()) as *const u8), (137 as i32)) };
        (0 as i32);
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    (0 as i32);
    return ((pm_hdl) as i32);
}

// source line 150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_teth_bridge_disconnect(mut client: u32) -> i32 {
    let mut res: i32 = (0 as i32);
    let mut pm_hdl: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    (0 as i32);
    if ((client) == ((((20 as i32)) as u32))) {
        pm_hdl = (((((((((&raw mut (*(ipa3_teth_ctx)).modem_pm_hdl)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32)) as *mut i32);
    } else {
        pm_hdl = (((((((((&raw mut (*(ipa3_teth_ctx)).modem_pm_hdl)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut i32);
    }
    res = ipa_pm_deactivate_sync((((*(pm_hdl))) as u32));
    if (res) != 0 {
        { {
}
_printk(((b"\x013ipa_tethering_bridge %s:%d fail to deactivate modem %d\n\0".as_ptr()) as *const u8), ((b"ipa3_teth_bridge_disconnect\0".as_ptr()) as *const u8), (164 as i32), res) };
        return res;
    }
    res = ipa_pm_deregister((((*(pm_hdl))) as u32));
    (*(pm_hdl)) = (!((0 as i32)));
    (0 as i32);
    return res;
}

// source line 185
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_teth_bridge_connect(mut connect_params: *mut teth_bridge_connect_params) -> i32 {
    let mut res: i32 = (0 as i32);
    let mut reg_params: ipa_pm_register_params = core::mem::zeroed::<ipa_pm_register_params>();
    let mut pm: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    memset((((((&raw mut (reg_params))) as *mut ipa_pm_register_params)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    (0 as i32);
    if (((*(connect_params)).tethering_mode) == ((((2 as i32)) as u32))) {
        (reg_params).name = ((b"MODEM (USB RMNET_CV2X)\0".as_ptr()) as *const u8);
        pm = (((((((&raw mut (*(ipa3_teth_ctx)).modem_pm_hdl)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32);
    } else {
        (reg_params).name = ((b"MODEM (USB RMNET)\0".as_ptr()) as *const u8);
        pm = (((((((&raw mut (*(ipa3_teth_ctx)).modem_pm_hdl)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
    }
    (reg_params).group = (((2 as i32)) as u32);
    (reg_params).skip_clk_vote = ((1 as i32)) != 0;
    res = ipa_pm_register((((&raw mut (reg_params))) as *mut ipa_pm_register_params), pm);
    if (res) != 0 {
        { {
}
_printk(((b"\x013ipa_tethering_bridge %s:%d fail to register with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa3_teth_bridge_connect\0".as_ptr()) as *const u8), (208 as i32), res) };
        return res;
    }
    res = ipa_pm_activate_sync((*(pm)));
    (0 as i32);
    return res;
}

// source line 218
unsafe extern "C" fn ipa3_teth_bridge_ioctl(mut filp: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    {
        { {
}
_printk(((b"\x013ipa %s:%d No ioctls are supported!\n\0".as_ptr()) as *const u8), ((b"ipa3_teth_bridge_ioctl\0".as_ptr()) as *const u8), (222 as i32)) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d No ioctls are supported!\n\0".as_ptr()) as *const u8), ((b"ipa3_teth_bridge_ioctl\0".as_ptr()) as *const u8), (222 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d No ioctls are supported!\n\0".as_ptr()) as *const u8), ((b"ipa3_teth_bridge_ioctl\0".as_ptr()) as *const u8), (222 as i32));
                }
            }
        }
    }
    return ((((515 as i32)).wrapping_neg()) as i64);
}

// source line 235
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_teth_bridge_driver_init() -> i32 {
    let mut res: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_alloc_chrdev_region: {
        '__lbl_fail_device_create: {
            '__lbl_fail_cdev_add: {
                if !(ipa3_teth_ctx).is_null() {
                    (0 as i32);
                    return (0 as i32);
                }
                (0 as i32);
                ipa3_teth_ctx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((136u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((136u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa3_teth_bridge_ctx);
                if (!(!(ipa3_teth_ctx).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                (*(ipa3_teth_ctx)).class = class_create(((b"ipa_tethering_bridge\0".as_ptr()) as *const u8));
                res = alloc_chrdev_region((((&raw mut (*(ipa3_teth_ctx)).dev_num)) as *mut u32), (0 as u32), (((1 as i32)) as u32), ((b"ipa_tethering_bridge\0".as_ptr()) as *const u8));
                if (res) != 0 {
                    { {
}
_printk(((b"\x013ipa_tethering_bridge %s:%d alloc_chrdev_region err.\n\0".as_ptr()) as *const u8), ((b"ipa3_teth_bridge_driver_init\0".as_ptr()) as *const u8), (254 as i32)) };
                    res = ((19 as i32)).wrapping_neg();
                    break '__lbl_fail_alloc_chrdev_region;
                }
                (*(ipa3_teth_ctx)).dev = device_create((((*(ipa3_teth_ctx)).class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), (*(ipa3_teth_ctx)).dev_num, ((ipa3_teth_ctx) as *mut core::ffi::c_void), ((b"ipa_tethering_bridge\0".as_ptr()) as *const u8));
                if __kforge_is_err((((*(ipa3_teth_ctx)).dev) as *const core::ffi::c_void)) {
                    { {
}
_printk(((b"\x013ipa_tethering_bridge %s:%d :device_create err.\n\0".as_ptr()) as *const u8), ((b"ipa3_teth_bridge_driver_init\0".as_ptr()) as *const u8), (265 as i32)) };
                    res = ((19 as i32)).wrapping_neg();
                    break '__lbl_fail_device_create;
                }
                cdev_init((((&raw mut (*(ipa3_teth_ctx)).cdev)) as *mut cdev), (((&raw const (ipa3_teth_bridge_drv_fops))) as *const file_operations));
                ((*(ipa3_teth_ctx)).cdev).owner = (((&raw mut (__this_module))) as *mut module);
                ((*(ipa3_teth_ctx)).cdev).ops = (((&raw const (ipa3_teth_bridge_drv_fops))) as *const file_operations);
                res = cdev_add((((&raw mut (*(ipa3_teth_ctx)).cdev)) as *mut cdev), (*(ipa3_teth_ctx)).dev_num, (((1 as i32)) as u32));
                if (res) != 0 {
                    { {
}
_printk(((b"\x013ipa_tethering_bridge %s:%d :cdev_add err=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_teth_bridge_driver_init\0".as_ptr()) as *const u8), (276 as i32), (res).wrapping_neg()) };
                    res = ((19 as i32)).wrapping_neg();
                    break '__lbl_fail_cdev_add;
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
                        (*((((&raw mut (*(ipa3_teth_ctx)).modem_pm_hdl)) as *mut u32)).wrapping_offset((i) as isize)) = (((!((0 as i32)))) as u32);
                    }
                }
                (0 as i32);
                return (0 as i32);
            } // label: fail_cdev_add
            device_destroy((((*(ipa3_teth_ctx)).class) as *const class), (*(ipa3_teth_ctx)).dev_num);
        } // label: fail_device_create
        unregister_chrdev_region((*(ipa3_teth_ctx)).dev_num, (((1 as i32)) as u32));
    } // label: fail_alloc_chrdev_region
    kfree(((ipa3_teth_ctx) as *const core::ffi::c_void));
    ipa3_teth_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_teth_bridge_ctx);
    return res;
    0 as i32
}

