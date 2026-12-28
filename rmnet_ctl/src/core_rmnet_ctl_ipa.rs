// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_ctl_ipa
// Source: qcom/opensource/datarmnet/core/rmnet_ctl_ipa.c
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
    pub static mut ctl_ipa_dev: rmnet_ctl_ipa_dev = unsafe { core::mem::zeroed() };
    pub static mut rmnet_ctl_ipa_registered: bool = false;
}
use __globals::ctl_ipa_dev;
use __globals::rmnet_ctl_ipa_registered;

core::arch::global_asm!(".globl init_module\n.set init_module, rmnet_ctl_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, rmnet_ctl_exit");

// source line 23
unsafe extern "C" fn rmnet_ctl_send_ipa(mut dev: *mut rmnet_ctl_dev, mut skb: *mut sk_buff) -> i32 {
    let mut ctl_dev: *mut rmnet_ctl_ipa_dev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_ctl_ipa_dev) };
    let mut rc: i32 = 0 as i32;
    spin_lock_bh((((&raw mut (*(ctl_dev)).tx_lock)) as *mut spinlock));
    rc = ipa_rmnet_ctl_xmit(skb);
    if (rc) != 0 {
        { let __lp = ((&raw mut ((*(dev)).stats).tx_err)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        { let __lp = ((&raw mut ((*(dev)).stats).tx_pkts)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    spin_unlock_bh((((&raw mut (*(ctl_dev)).tx_lock)) as *mut spinlock));
    return rc;
}

// source line 42
unsafe extern "C" fn rmnet_ctl_dl_callback(mut user_data: *mut core::ffi::c_void, mut rx_data: *mut core::ffi::c_void) {
    let mut ctl_dev: *mut rmnet_ctl_ipa_dev = ((user_data) as *mut rmnet_ctl_ipa_dev);
    { let __lp = ((&raw mut (((*(ctl_dev)).dev).stats).rx_pkts)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    rmnet_ctl_endpoint_post(((rx_data) as *const core::ffi::c_void), (((4294967295 as u32)) as u64));
}

// source line 50
unsafe extern "C" fn rmnet_ctl_probe(mut user_data: *mut core::ffi::c_void) {
    memset((((((&raw mut (ctl_ipa_dev))) as *mut rmnet_ctl_ipa_dev)) as *mut core::ffi::c_void), (0 as i32), (56u64));
    {
        spinlock_check((((&raw mut (ctl_ipa_dev).rx_lock)) as *mut spinlock));
        (*((((&raw mut (ctl_ipa_dev).rx_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    {
        spinlock_check((((&raw mut (ctl_ipa_dev).tx_lock)) as *mut spinlock));
        (*((((&raw mut (ctl_ipa_dev).tx_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    ((ctl_ipa_dev).dev).xmit = Some(rmnet_ctl_send_ipa);
    rmnet_ctl_endpoint_setdev((((((&raw mut (ctl_ipa_dev).dev)) as *mut rmnet_ctl_dev)) as *const rmnet_ctl_dev));
    { {
}
_printk(((b"\x016rmnet_ctl driver probed\n\0".as_ptr()) as *const u8)) };
}

// source line 63
unsafe extern "C" fn rmnet_ctl_remove(mut user_data: *mut core::ffi::c_void) {
    rmnet_ctl_endpoint_setdev((core::ptr::null_mut::<core::ffi::c_void>() as *const rmnet_ctl_dev));
    { {
}
_printk(((b"\x016rmnet_ctl driver removed\n\0".as_ptr()) as *const u8)) };
}

// source line 70
unsafe extern "C" fn rmnet_ctl_ipa_ready(mut user_data: *mut core::ffi::c_void) {
    let mut rc: i32 = ipa_register_rmnet_ctl_cb(Some(rmnet_ctl_probe), (((((&raw mut (ctl_ipa_dev))) as *mut rmnet_ctl_ipa_dev)) as *mut core::ffi::c_void), Some(rmnet_ctl_remove), (((((&raw mut (ctl_ipa_dev))) as *mut rmnet_ctl_ipa_dev)) as *mut core::ffi::c_void), Some(rmnet_ctl_dl_callback), (((((&raw mut (ctl_ipa_dev))) as *mut rmnet_ctl_ipa_dev)) as *mut core::ffi::c_void));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013%s: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ctl_ipa_ready\0".as_ptr()) as *const u8), rc) };
    } else {
        rmnet_ctl_ipa_registered = ((1 as i32)) != 0;
    }
}

// source line 88
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn rmnet_ctl_init() -> i32 {
    let mut rc: i32 = ipa_register_ipa_ready_cb(Some(rmnet_ctl_ipa_ready), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((rc) == (((17 as i32)).wrapping_neg())) {
        rmnet_ctl_ipa_ready((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } else {
        if (rc) != 0 {
            { {
}
_printk(((b"\x013%s: %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ctl_init\0".as_ptr()) as *const u8), rc) };
        }
    }
    return (0 as i32);
}

// source line 101
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn rmnet_ctl_exit() {
    if rmnet_ctl_ipa_registered {
        ipa_unregister_rmnet_ctl_cb();
        rmnet_ctl_ipa_registered = ((0 as i32)) != 0;
    }
}

