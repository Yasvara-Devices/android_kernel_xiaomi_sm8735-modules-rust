// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_ctl_client
// Source: qcom/opensource/datarmnet/core/rmnet_ctl_client.c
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
    pub static mut ipc_log_lvl: u8 = (((1 as i32)) as u8);
    pub static mut client_lock: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
    pub static mut ctl_ep: rmnet_ctl_endpoint = unsafe { core::mem::zeroed() };
    pub static mut client_if: rmnet_ctl_client_if = unsafe { { let mut __init: rmnet_ctl_client_if = core::mem::zeroed();
__init.reg = Some(rmnet_ctl_register_client);
__init.dereg = Some(rmnet_ctl_unregister_client);
__init.send = Some(rmnet_ctl_send_client);
__init.log = Some(rmnet_ctl_log);
__init } };
}
use __globals::ipc_log_lvl;
use __globals::client_lock;
use __globals::ctl_ep;
use __globals::client_if;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_ctl_register_client: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_ctl_register_client ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_ctl_unregister_client: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_ctl_unregister_client ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_ctl_send_client: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_ctl_send_client ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_ctl_log: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_ctl_log ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_ctl_if: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_ctl_if ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_ctl_get_stats: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_ctl_get_stats ; .previous");

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ctl_set_dbgfs(mut enable: bool) {
    if enable {
        if IS_ERR_OR_NULL((((ctl_ep).dbgfs_dir) as *const core::ffi::c_void)) {
            (ctl_ep).dbgfs_dir = debugfs_create_dir(((b"rmnet_ctl\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
        }
        if (!(IS_ERR_OR_NULL((((ctl_ep).dbgfs_dir) as *const core::ffi::c_void)))) {
            debugfs_create_u8(((b"ipc_log_lvl\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (ctl_ep).dbgfs_dir, (((&raw mut (ipc_log_lvl))) as *mut u8));
        }
        if (!(!((ctl_ep).ipc_log).is_null())) {
            (ctl_ep).ipc_log = ipc_log_context_create((10 as i32), ((b"rmnet_ctl\0".as_ptr()) as *const u8), (0 as u32));
        }
    } else {
        debugfs_remove((ctl_ep).dbgfs_dir);
        ipc_log_context_destroy((ctl_ep).ipc_log);
        (ctl_ep).dbgfs_dir = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        (ctl_ep).dbgfs_loglvl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        (ctl_ep).ipc_log = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
}

// source line 69
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ctl_endpoint_setdev(mut dev: *const rmnet_ctl_dev) {
    { let mut _r_a_p__v: u64 = ((dev) as u64);
{
    {
    }
    {
        let mut __p: *mut *mut rmnet_ctl_dev = (((&raw mut (ctl_ep).dev)) as *mut *mut rmnet_ctl_dev);
        let mut __u: __anon_rec_cf91bb2a3df7 = { let mut __init: __anon_rec_cf91bb2a3df7 = core::mem::zeroed();
__init.__val = ((_r_a_p__v) as *mut rmnet_ctl_dev);
__init };
        {
            {
            }
        }
        kasan_check_write(((__p) as *const core::ffi::c_void), (((8u64)) as u32));
        {
            __kabi_asm_rmnet_ctl_rmnet_ctl_client_1(((__p) as *mut (*mut core::ffi::c_void)), (*((((((&raw mut (__u).__c)) as *mut u8)) as *mut u64))));
        }
    }
}
 };
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ctl_endpoint_post(mut data: *const core::ffi::c_void, mut len: u64) {
    let mut client: *mut rmnet_ctl_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ctl_client);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    if core::hint::unlikely((((!(!(data).is_null()))) || ((!((len) != 0))))) {
        return;
    }
    if ((len) == ((((4294967295 as u32)) as u64))) {
        skb = ((data) as *mut sk_buff);
        rmnet_ctl_log((((2 as i32)) as u32), ((b"RX\0".as_ptr()) as *const u8), (0 as i32), (((*(skb)).data) as *const core::ffi::c_void), (*(skb)).len);
        rcu_read_lock();
        client = { let mut __UNIQUE_ID_rcu_596: *mut rmnet_ctl_client = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (ctl_ep).client)) as *mut *mut rmnet_ctl_client)) as *const *mut rmnet_ctl_client)) as *const *mut rmnet_ctl_client) };
{
}
__UNIQUE_ID_rcu_596 };
        if ((!(client).is_null()) && ((((*(client)).hooks).ctl_dl_client_hook).is_some())) {
            (*(skb)).protocol = (((((((63744 as i32)) as u16)) as i32)) as u16);
            ((((*(client)).hooks).ctl_dl_client_hook).unwrap_unchecked())(skb);
        } else {
            kfree(((skb) as *const core::ffi::c_void));
        }
        rcu_read_unlock();
    } else {
        rmnet_ctl_log((((2 as i32)) as u32), ((b"RX\0".as_ptr()) as *const u8), (0 as i32), data, ((len) as u32));
        rcu_read_lock();
        client = { let mut __UNIQUE_ID_rcu_598: *mut rmnet_ctl_client = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (ctl_ep).client)) as *mut *mut rmnet_ctl_client)) as *const *mut rmnet_ctl_client)) as *const *mut rmnet_ctl_client) };
{
}
__UNIQUE_ID_rcu_598 };
        if ((!(client).is_null()) && ((((*(client)).hooks).ctl_dl_client_hook).is_some())) {
            skb = alloc_skb(((len) as u32), (2080 as u32));
            if !(skb).is_null() {
                skb_put_data(skb, data, ((len) as u32));
                (*(skb)).protocol = (((((((63744 as i32)) as u16)) as i32)) as u16);
                ((((*(client)).hooks).ctl_dl_client_hook).unwrap_unchecked())(skb);
            }
        }
        rcu_read_unlock();
    }
}

// source line 116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ctl_register_client(mut hook: *mut rmnet_ctl_client_hooks) -> *mut core::ffi::c_void {
    let mut client: *mut rmnet_ctl_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ctl_client);
    if (!(!(hook).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    client = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut rmnet_ctl_client);
    if (!(!(client).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    (*(client)).hooks = (*(hook));
    spin_lock((((&raw mut (client_lock))) as *mut spinlock));
    if !({ let mut __UNIQUE_ID_rcu_600: *mut rmnet_ctl_client = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (ctl_ep).client)) as *mut *mut rmnet_ctl_client)) as *const *mut rmnet_ctl_client)) as *const *mut rmnet_ctl_client) };
{
}
__UNIQUE_ID_rcu_600 }).is_null() {
        spin_unlock((((&raw mut (client_lock))) as *mut spinlock));
        kfree(((client) as *const core::ffi::c_void));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    { let mut _r_a_p__v: u64 = ((client) as u64);
{
    {
    }
    {
        let mut __p: *mut *mut rmnet_ctl_client = (((&raw mut (ctl_ep).client)) as *mut *mut rmnet_ctl_client);
        let mut __u: __anon_rec_228f2ae92314 = { let mut __init: __anon_rec_228f2ae92314 = core::mem::zeroed();
__init.__val = ((_r_a_p__v) as *mut rmnet_ctl_client);
__init };
        {
            {
            }
        }
        kasan_check_write(((__p) as *const core::ffi::c_void), (((8u64)) as u32));
        {
            __kabi_asm_rmnet_ctl_rmnet_ctl_client_2(((__p) as *mut (*mut core::ffi::c_void)), (*((((((&raw mut (__u).__c)) as *mut u8)) as *mut u64))));
        }
    }
}
 };
    spin_unlock((((&raw mut (client_lock))) as *mut spinlock));
    rmnet_ctl_set_dbgfs(((1 as i32)) != 0);
    return ((client) as *mut core::ffi::c_void);
}

// source line 147
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ctl_unregister_client(mut handle: *mut core::ffi::c_void) -> i32 {
    let mut client: *mut rmnet_ctl_client = ((handle) as *mut rmnet_ctl_client);
    spin_lock((((&raw mut (client_lock))) as *mut spinlock));
    if (({ let mut __UNIQUE_ID_rcu_605: *mut rmnet_ctl_client = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (ctl_ep).client)) as *mut *mut rmnet_ctl_client)) as *const *mut rmnet_ctl_client)) as *const *mut rmnet_ctl_client) };
{
}
__UNIQUE_ID_rcu_605 }) != (client)) {
        spin_unlock((((&raw mut (client_lock))) as *mut spinlock));
        return ((22 as i32)).wrapping_neg();
    }
    { {
    {
        {
        }
    }
    {
        core::ptr::write_volatile(((((((&raw mut (ctl_ep).client)) as *mut *mut rmnet_ctl_client)) as *mut *mut rmnet_ctl_client)) as *mut *mut rmnet_ctl_client, (((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *mut rmnet_ctl_client));
    }
}
 };
    spin_unlock((((&raw mut (client_lock))) as *mut spinlock));
    synchronize_rcu();
    kfree(((client) as *const core::ffi::c_void));
    rmnet_ctl_set_dbgfs(((0 as i32)) != 0);
    return (0 as i32);
}

// source line 171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ctl_send_client(mut handle: *mut core::ffi::c_void, mut skb: *mut sk_buff) -> i32 {
    let mut client: *mut rmnet_ctl_client = ((handle) as *mut rmnet_ctl_client);
    let mut dev: *mut rmnet_ctl_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ctl_dev);
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if ((client) != ({ let mut __UNIQUE_ID_rcu_609: *mut rmnet_ctl_client = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (ctl_ep).client)) as *mut *mut rmnet_ctl_client)) as *const *mut rmnet_ctl_client)) as *const *mut rmnet_ctl_client) };
{
}
__UNIQUE_ID_rcu_609 })) {
        kfree_skb(skb);
        return rc;
    }
    rmnet_ctl_log((((2 as i32)) as u32), ((b"TX\0".as_ptr()) as *const u8), (0 as i32), (((*(skb)).data) as *const core::ffi::c_void), (*(skb)).len);
    rcu_read_lock();
    dev = { let mut __UNIQUE_ID_rcu_611: *mut rmnet_ctl_dev = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (ctl_ep).dev)) as *mut *mut rmnet_ctl_dev)) as *const *mut rmnet_ctl_dev)) as *const *mut rmnet_ctl_dev) };
{
}
__UNIQUE_ID_rcu_611 };
    if ((!(dev).is_null()) && (((*(dev)).xmit).is_some())) {
        rc = (((*(dev)).xmit).unwrap_unchecked())(dev, skb);
    } else {
        kfree_skb(skb);
    }
    rcu_read_unlock();
    if (rc) != 0 {
        rmnet_ctl_log((((1 as i32)) as u32), ((b"TXE\0".as_ptr()) as *const u8), rc, (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (0 as u32));
    }
    return rc;
}

// source line 201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ctl_log(mut lvl: u32, mut msg: *const u8, mut rc: i32, mut data: *const core::ffi::c_void, mut len: u32) {
    if ((((lvl) <= (((ipc_log_lvl) as u32)))) && (!((ctl_ep).ipc_log).is_null())) {
        if ((((data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void)))) || (((len) == ((0 as u32))))) {
            ipc_log_string((ctl_ep).ipc_log, ((b"%3s(%d): (null)\n\0".as_ptr()) as *const u8), msg, rc);
        } else {
            ipc_log_string((ctl_ep).ipc_log, ((b"%3s(%d): %*ph\n\0".as_ptr()) as *const u8), msg, rc, (if ((len) > ((((32 as i32)) as u32))) { (((32 as i32)) as u32) } else { len }), data);
        }
    }
}

// source line 222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ctl_if() -> *mut rmnet_ctl_client_if {
    return (((&raw mut (client_if))) as *mut rmnet_ctl_client_if);
}

// source line 228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ctl_get_stats(mut s: *mut u64, mut n: i32) -> i32 {
    let mut dev: *mut rmnet_ctl_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ctl_dev);
    rcu_read_lock();
    dev = { let mut __UNIQUE_ID_rcu_616: *mut rmnet_ctl_dev = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (ctl_ep).dev)) as *mut *mut rmnet_ctl_dev)) as *const *mut rmnet_ctl_dev)) as *const *mut rmnet_ctl_dev) };
{
}
__UNIQUE_ID_rcu_616 };
    if ((!(dev).is_null()) && (((n) > ((0 as i32))))) {
        n = { let mut __UNIQUE_ID_x__618: i32 = n;
let mut __UNIQUE_ID_y__619: i32 = (((5 as u64)) as i32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__618) < (__UNIQUE_ID_y__619)) { __UNIQUE_ID_x__618 } else { __UNIQUE_ID_y__619 }) };
        memcpy(((s) as *mut core::ffi::c_void), (((((&raw mut (*(dev)).stats)) as *mut rmnet_ctl_stats)) as *const core::ffi::c_void), ((((n) as u64)).wrapping_mul((8u64))));
    }
    rcu_read_unlock();
    return n;
}

