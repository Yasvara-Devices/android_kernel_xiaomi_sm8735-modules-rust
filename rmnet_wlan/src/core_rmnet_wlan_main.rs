// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_wlan_main
// Source: qcom/opensource/datarmnet-ext/wlan/rmnet_wlan_main.c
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
    pub static mut verinfo: [*mut u8; 11] = unsafe { { let mut __init: [*mut u8; 11] = core::mem::zeroed();
__init[0] = ((b"07c9a447\0".as_ptr()) as *mut u8);
__init[1] = ((b"20b1aeb1\0".as_ptr()) as *mut u8);
__init[2] = ((b"4c12af9c\0".as_ptr()) as *mut u8);
__init[3] = ((b"a586fa1f\0".as_ptr()) as *mut u8);
__init[4] = ((b"66dfa294\0".as_ptr()) as *mut u8);
__init[5] = ((b"c203e699\0".as_ptr()) as *mut u8);
__init[6] = ((b"b30ce266\0".as_ptr()) as *mut u8);
__init[7] = ((b"58aa9bee\0".as_ptr()) as *mut u8);
__init[8] = ((b"729ca737\0".as_ptr()) as *mut u8);
__init[9] = ((b"f45422bd\0".as_ptr()) as *mut u8);
__init[10] = ((b"02931fbf\0".as_ptr()) as *mut u8);
__init } };
    pub static __param_arr_verinfo: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((11 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_charp))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (verinfo))) as *mut *mut u8)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_verinfo: [u8; 8] = [118u8, 101u8, 114u8, 105u8, 110u8, 102u8, 111u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_verinfo: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_verinfo))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_verinfo))) as *const kparam_array);
__init } };
    pub static mut DATARMNET63a2b7773e: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut DATARMNET1903907456: [hlist_head; 16] = unsafe { { let mut __init: [hlist_head; 16] = core::mem::zeroed();
{ let mut __ri_1: usize = 0; while __ri_1 <= 15 {
__init[__ri_1].first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
__ri_1 += 1; } }
__init } };
    pub static mut DATARMNETf46fb02ac6: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut DATARMNET78ed39f13b: [hlist_head; 16] = unsafe { { let mut __init: [hlist_head; 16] = core::mem::zeroed();
{ let mut __ri_1: usize = 0; while __ri_1 <= 15 {
__init[__ri_1].first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
__ri_1 += 1; } }
__init } };
    pub static mut DATARMNET954bef55d0: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut DATARMNET133502ca0e: [hlist_head; 16] = unsafe { { let mut __init: [hlist_head; 16] = core::mem::zeroed();
{ let mut __ri_1: usize = 0; while __ri_1 <= 15 {
__init[__ri_1].first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
__ri_1 += 1; } }
__init } };
    pub static mut DATARMNET665d2f133f: [hlist_head; 16] = unsafe { { let mut __init: [hlist_head; 16] = core::mem::zeroed();
{ let mut __ri_1: usize = 0; while __ri_1 <= 15 {
__init[__ri_1].first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
__ri_1 += 1; } }
__init } };
    pub static mut DATARMNET38726379d1: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut DATARMNETe6ee7c273e: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
    pub static mut DATARMNET30500ba48c: [u8; 16] = [0 as u8; 16];
    pub static mut DATARMNET755f0f0df8: [u8; 16] = [0 as u8; 16];
    pub static mut DATARMNET7c77d83017: u32 = 0 as u32;
    #[unsafe(no_mangle)]
    pub static mut DATARMNETcde6e442f5: *mut DATARMNETe117226f58 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETe117226f58);
    pub static mut DATARMNETa1726000d8: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.notifier_call = Some(DATARMNET0ed065ddb7);
__init } };
}
use __globals::verinfo;
use __globals::__param_arr_verinfo;
use __globals::__param_str_verinfo;
use __globals::__param_verinfo;
use __globals::DATARMNET63a2b7773e;
use __globals::DATARMNET1903907456;
use __globals::DATARMNETf46fb02ac6;
use __globals::DATARMNET78ed39f13b;
use __globals::DATARMNET954bef55d0;
use __globals::DATARMNET133502ca0e;
use __globals::DATARMNET665d2f133f;
use __globals::DATARMNET38726379d1;
use __globals::DATARMNETe6ee7c273e;
use __globals::DATARMNET30500ba48c;
use __globals::DATARMNET755f0f0df8;
use __globals::DATARMNET7c77d83017;
pub use __globals::DATARMNETcde6e442f5;
use __globals::DATARMNETa1726000d8;

// source line 52
unsafe extern "C" fn DATARMNET1e31b22eff(mut DATARMNETae0905b0b3: *mut DATARMNETb89ecedefc, mut DATARMNETdb49f21565: *mut DATARMNETb89ecedefc) -> bool {
    if (((((((*(DATARMNETae0905b0b3)).DATARMNET0d956cc77a) as i32)) != ((((*(DATARMNETdb49f21565)).DATARMNET0d956cc77a) as i32)))) || ((((((*(DATARMNETae0905b0b3)).DATARMNET4924e79411) as i32)) != ((((*(DATARMNETdb49f21565)).DATARMNET4924e79411) as i32))))) {
        return ((0 as i32)) != 0;
    }
    if (((((*(DATARMNETae0905b0b3)).DATARMNET0d956cc77a) as i32)) == ((50 as i32))) {
        return (((*(DATARMNETae0905b0b3)).DATARMNET906b2ee561) == ((*(DATARMNETdb49f21565)).DATARMNET906b2ee561));
    }
    return ((((DATARMNETb89ecedefc::__fld_get_DATARMNETf0d9de7e2f(((DATARMNETae0905b0b3) as *const DATARMNETb89ecedefc))) as i32)) == (((DATARMNETb89ecedefc::__fld_get_DATARMNETf0d9de7e2f(((DATARMNETdb49f21565) as *const DATARMNETb89ecedefc))) as i32)));
}

// source line 60
unsafe extern "C" fn DATARMNET0b72d312f9(mut DATARMNET3396919a68: *mut DATARMNETb89ecedefc, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET63b1a086d5: *mut DATARMNET745f724205 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET745f724205);
    rcu_read_lock();
    if DATARMNET4eafcdee07(DATARMNET3396919a68) {
        rcu_read_unlock();
        {
            static __msg: [u8; 22] = [84u8, 117u8, 112u8, 108u8, 101u8, 32u8, 97u8, 108u8, 114u8, 101u8, 97u8, 100u8, 121u8, 32u8, 112u8, 114u8, 101u8, 115u8, 101u8, 110u8, 116u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return ((17 as i32)).wrapping_neg();
    }
    rcu_read_unlock();
    DATARMNET63b1a086d5 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNET745f724205);
    if (!(!(DATARMNET63b1a086d5).is_null())) {
        {
            static __msg: [u8; 29] = [67u8, 97u8, 110u8, 110u8, 111u8, 116u8, 32u8, 97u8, 108u8, 108u8, 111u8, 99u8, 97u8, 116u8, 101u8, 32u8, 116u8, 117u8, 112u8, 108u8, 101u8, 32u8, 109u8, 101u8, 109u8, 111u8, 114u8, 121u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    memcpy((((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET54338da2ff)) as *mut DATARMNETb89ecedefc)) as *mut core::ffi::c_void), ((DATARMNET3396919a68) as *const core::ffi::c_void), (8u64));
    INIT_HLIST_NODE((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node));
    hlist_add_head_rcu((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node), (((((((&raw mut (DATARMNET1903907456))) as *mut hlist_head)).wrapping_offset((hash_32(((DATARMNETb89ecedefc::__fld_get_DATARMNETf0d9de7e2f(((DATARMNET3396919a68) as *const DATARMNETb89ecedefc))) as u32), (((4 as i32)) as u32))) as isize))) as *mut hlist_head));
    DATARMNET5ca94dbc3c((0 as u32));
    return (0 as i32);
}

// source line 75
unsafe extern "C" fn DATARMNET79343e3135(mut DATARMNET3396919a68: *mut DATARMNETb89ecedefc, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET63b1a086d5: *mut DATARMNET745f724205 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET745f724205);
    let mut DATARMNET0386f6f82a: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    {
        DATARMNET63b1a086d5 = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNET1903907456))) as *mut hlist_head)).wrapping_offset((hash_32(((DATARMNETb89ecedefc::__fld_get_DATARMNETf0d9de7e2f(((DATARMNET3396919a68) as *const DATARMNETb89ecedefc))) as u32), (((4 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET745f724205) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET745f724205) }) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET745f724205 = { let mut ____ptr: *mut hlist_node = DATARMNET0386f6f82a;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET745f724205) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET745f724205) }) }; DATARMNET63b1a086d5 = __v; __v }; }
            if !(((!(DATARMNET63b1a086d5).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_1; }
            if DATARMNET1e31b22eff((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET54338da2ff)) as *mut DATARMNETb89ecedefc), DATARMNET3396919a68) {
                hash_del_rcu((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node));
                {
                    let mut ___p: *mut DATARMNET745f724205 = DATARMNET63b1a086d5;
                    let mut ___head: *mut kvfree_rcu_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kvfree_rcu_head);
                    if !(___p).is_null() {
                        {
                            {
                            }
                        }
                        ___head = (((((&raw mut (*(___p)).DATARMNET28bfe9e6ad)) as *mut callback_head)) as *mut kvfree_rcu_head);
                        kvfree_call_rcu(___head, ((___p) as *mut core::ffi::c_void));
                    }
                }
                DATARMNET5ca94dbc3c((((1 as i32)) as u32));
                return (0 as i32);
            }
        }
    }
    {
        static __msg: [u8; 14] = [78u8, 111u8, 32u8, 115u8, 117u8, 99u8, 104u8, 32u8, 116u8, 117u8, 112u8, 108u8, 101u8, 0u8];
        let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
        do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
        if !(__extack).is_null() {
            (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
        }
    }
    return ((3 as i32)).wrapping_neg();
}

// source line 86
unsafe extern "C" fn DATARMNETad43e44c7e() {
    let mut DATARMNET63b1a086d5: *mut DATARMNET745f724205 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET745f724205);
    let mut DATARMNET0386f6f82a: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut DATARMNET5c2fd31d7b: i32 = 0 as i32;
    mutex_lock((((&raw mut (DATARMNET63a2b7773e))) as *mut mutex));
    DATARMNET7c77d83017 = (0 as u32);
    {
        { { let __v: i32 = (0 as i32); DATARMNET5c2fd31d7b = __v; __v }; { let __v: *mut DATARMNET745f724205 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET745f724205); DATARMNET63b1a086d5 = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET5c2fd31d7b; let __nv = (__old).wrapping_add(1); DATARMNET5c2fd31d7b = __nv; __old }; }
            if !(((((DATARMNET63b1a086d5) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET745f724205)))) && (((((DATARMNET5c2fd31d7b) as u64)) < ((16 as u64)))))) { break '__kf_loop_1; }
            {
                DATARMNET63b1a086d5 = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNET1903907456))) as *mut hlist_head)).wrapping_offset((DATARMNET5c2fd31d7b) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET745f724205) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET745f724205) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut DATARMNET745f724205 = { let mut ____ptr: *mut hlist_node = DATARMNET0386f6f82a;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET745f724205) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET745f724205) }) }; DATARMNET63b1a086d5 = __v; __v }; }
                    if !(((!(DATARMNET63b1a086d5).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    hash_del_rcu((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node));
                    {
                        let mut ___p: *mut DATARMNET745f724205 = DATARMNET63b1a086d5;
                        let mut ___head: *mut kvfree_rcu_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kvfree_rcu_head);
                        if !(___p).is_null() {
                            {
                                {
                                }
                            }
                            ___head = (((((&raw mut (*(___p)).DATARMNET28bfe9e6ad)) as *mut callback_head)) as *mut kvfree_rcu_head);
                            kvfree_call_rcu(___head, ((___p) as *mut core::ffi::c_void));
                        }
                    }
                }
            }
        }
    }
    mutex_unlock((((&raw mut (DATARMNET63a2b7773e))) as *mut mutex));
}

// source line 92
unsafe extern "C" fn DATARMNET55aac1386b(mut DATARMNET1476c48228: *mut DATARMNET8d3c2559ca, mut DATARMNET57a0f36a25: *mut DATARMNET8d3c2559ca) -> bool {
    let mut DATARMNET4c8c2ca74e: in6_addr = { let mut __init: in6_addr = core::mem::zeroed();
__init.in6_u.u6_addr32[0] = (((4294967295 as i64)) as u32);
__init.in6_u.u6_addr32[1] = (((4294967295 as i64)) as u32);
__init.in6_u.u6_addr32[2] = (0 as u32);
__init.in6_u.u6_addr32[3] = (0 as u32);
__init };
    if (((((*(DATARMNET1476c48228)).DATARMNET0d956cc77a) as i32)) != ((((*(DATARMNET57a0f36a25)).DATARMNET0d956cc77a) as i32))) {
        return ((0 as i32)) != 0;
    }
    if (((((*(DATARMNET1476c48228)).DATARMNET0d956cc77a) as i32)) == ((4 as i32))) {
        return (((*(DATARMNET1476c48228)).DATARMNET0dc14167a1) == ((*(DATARMNET57a0f36a25)).DATARMNET0dc14167a1));
    }
    return (!(ipv6_masked_addr_cmp(((((DATARMNET8d3c2559ca::__fld_ptr_DATARMNET5700daac01(((DATARMNET1476c48228) as *mut DATARMNET8d3c2559ca))) as *mut in6_addr)) as *const in6_addr), (((((&raw mut (DATARMNET4c8c2ca74e))) as *mut in6_addr)) as *const in6_addr), ((((DATARMNET8d3c2559ca::__fld_ptr_DATARMNET5700daac01(((DATARMNET57a0f36a25) as *mut DATARMNET8d3c2559ca))) as *mut in6_addr)) as *const in6_addr))));
}

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETcc0a01df2a(mut DATARMNET54338da2ff: *mut DATARMNET8d3c2559ca) -> *mut DATARMNET41b426061d {
    let mut DATARMNET63b1a086d5: *mut DATARMNET41b426061d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET41b426061d);
    {
        { {  }; { let __v: *mut DATARMNET41b426061d = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1151: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((((((&raw mut (DATARMNET78ed39f13b))) as *mut hlist_head)).wrapping_offset((hash_32((*(DATARMNET54338da2ff)).DATARMNET0dc14167a1, (((4 as i32)) as u32))) as isize))) as *mut hlist_head))).first)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1151 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET41b426061d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET41b426061d) }) }; DATARMNET63b1a086d5 = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET41b426061d = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1153: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node))).next)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1153 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET41b426061d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET41b426061d) }) }; DATARMNET63b1a086d5 = __v; __v }; }
            if !(!(DATARMNET63b1a086d5).is_null()) { break '__kf_loop_1; }
            if DATARMNET55aac1386b((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET7ed5754a5c)) as *mut DATARMNET8d3c2559ca), DATARMNET54338da2ff) {
                return DATARMNET63b1a086d5;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET41b426061d);
}

// source line 107
unsafe extern "C" fn DATARMNETe98553a8fc(mut DATARMNET272c159b3c: *mut notifier_block, mut DATARMNET7f045a1e6e: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut DATARMNET00dcb79bc4: *mut net_device = netdev_notifier_info_to_dev(((data) as *const netdev_notifier_info));
    let mut DATARMNET2d4b4cfc9e: *mut DATARMNET41b426061d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET41b426061d);
    DATARMNET2d4b4cfc9e = { {
}
(((((((DATARMNET272c159b3c) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET41b426061d) };
    if (((!(!(DATARMNET00dcb79bc4).is_null()))) || ((DATARMNETaba2beb199((((((&raw mut (*(DATARMNET00dcb79bc4)).name)) as *mut u8)) as *const u8), (((((&raw mut (*(DATARMNET2d4b4cfc9e)).DATARMNET852d4d00e2)) as *mut u8)) as *const u8), (((16 as i32)) as u64))) != 0)) {
        return (0 as i32);
    }
    match ((DATARMNET7f045a1e6e) as i128) {
        10 => '__kf_sw_1: {
            if !(((*(DATARMNET2d4b4cfc9e)).DATARMNET7ed5754a5c).DATARMNET57656f6f2f).is_null() {
                dev_put(((*(DATARMNET2d4b4cfc9e)).DATARMNET7ed5754a5c).DATARMNET57656f6f2f);
                {
                    {
                        {
                        }
                    }
                    {
                        core::ptr::write_volatile(((((((&raw mut ((*(DATARMNET2d4b4cfc9e)).DATARMNET7ed5754a5c).DATARMNET57656f6f2f)) as *mut *mut net_device)) as *mut *mut net_device)) as *mut *mut net_device, (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device));
                    }
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (!(!(((*(DATARMNET2d4b4cfc9e)).DATARMNET7ed5754a5c).DATARMNET57656f6f2f).is_null())) {
                dev_hold(DATARMNET00dcb79bc4);
                {
                    {
                        {
                        }
                    }
                    {
                        core::ptr::write_volatile(((((((&raw mut ((*(DATARMNET2d4b4cfc9e)).DATARMNET7ed5754a5c).DATARMNET57656f6f2f)) as *mut *mut net_device)) as *mut *mut net_device)) as *mut *mut net_device, DATARMNET00dcb79bc4);
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 121
unsafe extern "C" fn DATARMNET1ac13d5a2a(mut DATARMNET7ed5754a5c: *mut DATARMNET8d3c2559ca, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET2d4b4cfc9e: *mut DATARMNET41b426061d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET41b426061d);
    let mut DATARMNET268a8314cf: i32 = 0 as i32;
    rcu_read_lock();
    DATARMNET2d4b4cfc9e = DATARMNETcc0a01df2a(DATARMNET7ed5754a5c);
    if !(DATARMNET2d4b4cfc9e).is_null() {
        {
            static __msg: [u8; 32] = [70u8, 87u8, 68u8, 32u8, 105u8, 110u8, 102u8, 111u8, 114u8, 109u8, 97u8, 116u8, 105u8, 111u8, 110u8, 32u8, 97u8, 108u8, 114u8, 101u8, 97u8, 100u8, 121u8, 32u8, 112u8, 114u8, 101u8, 115u8, 101u8, 110u8, 116u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        rcu_read_unlock();
        return ((17 as i32)).wrapping_neg();
    }
    rcu_read_unlock();
    DATARMNET2d4b4cfc9e = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNET41b426061d);
    if (!(!(DATARMNET2d4b4cfc9e).is_null())) {
        {
            static __msg: [u8; 28] = [67u8, 97u8, 110u8, 110u8, 111u8, 116u8, 32u8, 97u8, 108u8, 108u8, 111u8, 99u8, 97u8, 116u8, 101u8, 32u8, 70u8, 87u8, 68u8, 32u8, 99u8, 111u8, 110u8, 116u8, 101u8, 120u8, 116u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    memcpy((((((&raw mut (*(DATARMNET2d4b4cfc9e)).DATARMNET7ed5754a5c)) as *mut DATARMNET8d3c2559ca)) as *mut core::ffi::c_void), ((DATARMNET7ed5754a5c) as *const core::ffi::c_void), (32u64));
    ((*(DATARMNET2d4b4cfc9e)).DATARMNET7ed5754a5c).DATARMNET57656f6f2f = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    sized_strscpy((((&raw mut (*(DATARMNET2d4b4cfc9e)).DATARMNET852d4d00e2)) as *mut u8), (((((&raw mut (*((*(DATARMNET7ed5754a5c)).DATARMNET57656f6f2f)).name)) as *mut u8)) as *const u8), (((16 as i32)) as u64));
    ((*(DATARMNET2d4b4cfc9e)).DATARMNET272c159b3c).notifier_call = Some(DATARMNETe98553a8fc);
    DATARMNET268a8314cf = register_netdevice_notifier((((&raw mut (*(DATARMNET2d4b4cfc9e)).DATARMNET272c159b3c)) as *mut notifier_block));
    if (DATARMNET268a8314cf) != 0 {
        {
            static __msg: [u8; 32] = [82u8, 101u8, 103u8, 105u8, 115u8, 116u8, 101u8, 114u8, 105u8, 110u8, 103u8, 32u8, 70u8, 87u8, 68u8, 32u8, 110u8, 111u8, 116u8, 105u8, 102u8, 105u8, 101u8, 114u8, 32u8, 102u8, 97u8, 105u8, 108u8, 101u8, 100u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        kfree(((DATARMNET2d4b4cfc9e) as *const core::ffi::c_void));
        return DATARMNET268a8314cf;
    }
    INIT_HLIST_NODE((((&raw mut (*(DATARMNET2d4b4cfc9e)).DATARMNETe8608dd267)) as *mut hlist_node));
    hlist_add_head_rcu((((&raw mut (*(DATARMNET2d4b4cfc9e)).DATARMNETe8608dd267)) as *mut hlist_node), (((((((&raw mut (DATARMNET78ed39f13b))) as *mut hlist_head)).wrapping_offset((hash_32((*(DATARMNET7ed5754a5c)).DATARMNET0dc14167a1, (((4 as i32)) as u32))) as isize))) as *mut hlist_head));
    return (0 as i32);
}

// source line 143
unsafe extern "C" fn DATARMNET6518a28641(mut DATARMNET2d4b4cfc9e: *mut DATARMNET41b426061d) -> i32 {
    let mut DATARMNET268a8314cf: i32 = unregister_netdevice_notifier((((&raw mut (*(DATARMNET2d4b4cfc9e)).DATARMNET272c159b3c)) as *mut notifier_block));
    if (DATARMNET268a8314cf) != 0 {
        return DATARMNET268a8314cf;
    }
    hash_del_rcu((((&raw mut (*(DATARMNET2d4b4cfc9e)).DATARMNETe8608dd267)) as *mut hlist_node));
    DATARMNETedae8262e1((((&raw mut (*(DATARMNET2d4b4cfc9e)).DATARMNET7ed5754a5c)) as *mut DATARMNET8d3c2559ca));
    {
        let mut ___p: *mut DATARMNET41b426061d = DATARMNET2d4b4cfc9e;
        let mut ___head: *mut kvfree_rcu_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kvfree_rcu_head);
        if !(___p).is_null() {
            {
                {
                }
            }
            ___head = (((((&raw mut (*(___p)).DATARMNET28bfe9e6ad)) as *mut callback_head)) as *mut kvfree_rcu_head);
            kvfree_call_rcu(___head, ((___p) as *mut core::ffi::c_void));
        }
    }
    return DATARMNET268a8314cf;
}

// source line 150
unsafe extern "C" fn DATARMNET6b6be8e27f(mut DATARMNET7ed5754a5c: *mut DATARMNET8d3c2559ca, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET2d4b4cfc9e: *mut DATARMNET41b426061d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET41b426061d);
    let mut DATARMNET268a8314cf: i32 = 0 as i32;
    rcu_read_lock();
    DATARMNET2d4b4cfc9e = DATARMNETcc0a01df2a(DATARMNET7ed5754a5c);
    rcu_read_unlock();
    if (!(!(DATARMNET2d4b4cfc9e).is_null())) {
        {
            static __msg: [u8; 24] = [78u8, 111u8, 32u8, 115u8, 117u8, 99u8, 104u8, 32u8, 70u8, 87u8, 68u8, 32u8, 105u8, 110u8, 102u8, 111u8, 114u8, 109u8, 97u8, 116u8, 105u8, 111u8, 110u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return ((3 as i32)).wrapping_neg();
    }
    if (DATARMNETaba2beb199((((((&raw mut (*(DATARMNET2d4b4cfc9e)).DATARMNET852d4d00e2)) as *mut u8)) as *const u8), (((((&raw mut (*((*(DATARMNET7ed5754a5c)).DATARMNET57656f6f2f)).name)) as *mut u8)) as *const u8), (((16 as i32)) as u64))) != 0 {
        {
            static __msg: [u8; 21] = [73u8, 110u8, 99u8, 111u8, 114u8, 114u8, 101u8, 99u8, 116u8, 32u8, 70u8, 87u8, 68u8, 32u8, 100u8, 101u8, 118u8, 105u8, 99u8, 101u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return ((19 as i32)).wrapping_neg();
    }
    DATARMNET268a8314cf = DATARMNET6518a28641(DATARMNET2d4b4cfc9e);
    if (DATARMNET268a8314cf) != 0 {
        {
            static __msg: [u8; 30] = [85u8, 110u8, 114u8, 101u8, 103u8, 105u8, 115u8, 116u8, 101u8, 114u8, 105u8, 110u8, 103u8, 32u8, 110u8, 111u8, 116u8, 105u8, 102u8, 105u8, 101u8, 114u8, 32u8, 102u8, 97u8, 105u8, 108u8, 101u8, 100u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return DATARMNET268a8314cf;
    }
    return DATARMNET268a8314cf;
}

// source line 164
unsafe extern "C" fn DATARMNETe5b03fe375() {
    let mut DATARMNET54338da2ff: *mut DATARMNET41b426061d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET41b426061d);
    let mut DATARMNET0386f6f82a: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut DATARMNET5c2fd31d7b: i32 = 0 as i32;
    mutex_lock((((&raw mut (DATARMNETf46fb02ac6))) as *mut mutex));
    {
        { { let __v: i32 = (0 as i32); DATARMNET5c2fd31d7b = __v; __v }; { let __v: *mut DATARMNET41b426061d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET41b426061d); DATARMNET54338da2ff = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET5c2fd31d7b; let __nv = (__old).wrapping_add(1); DATARMNET5c2fd31d7b = __nv; __old }; }
            if !(((((DATARMNET54338da2ff) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET41b426061d)))) && (((((DATARMNET5c2fd31d7b) as u64)) < ((16 as u64)))))) { break '__kf_loop_1; }
            {
                DATARMNET54338da2ff = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNET78ed39f13b))) as *mut hlist_head)).wrapping_offset((DATARMNET5c2fd31d7b) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET41b426061d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET41b426061d) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut DATARMNET41b426061d = { let mut ____ptr: *mut hlist_node = DATARMNET0386f6f82a;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET41b426061d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET41b426061d) }) }; DATARMNET54338da2ff = __v; __v }; }
                    if !(((!(DATARMNET54338da2ff).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    DATARMNET6518a28641(DATARMNET54338da2ff);
                }
            }
        }
    }
    mutex_unlock((((&raw mut (DATARMNETf46fb02ac6))) as *mut mutex));
}

// source line 169
unsafe extern "C" fn DATARMNET7490934ea9(mut DATARMNETf0d9de7e2f: u16) -> bool {
    let mut DATARMNET63b1a086d5: *mut DATARMNETda06413d0d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETda06413d0d);
    {
        { {  }; { let __v: *mut DATARMNETda06413d0d = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1158: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((((((&raw mut (DATARMNET133502ca0e))) as *mut hlist_head)).wrapping_offset((hash_32(((DATARMNETf0d9de7e2f) as u32), (((4 as i32)) as u32))) as isize))) as *mut hlist_head))).first)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1158 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETda06413d0d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETda06413d0d) }) }; DATARMNET63b1a086d5 = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNETda06413d0d = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1160: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node))).next)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1160 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETda06413d0d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETda06413d0d) }) }; DATARMNET63b1a086d5 = __v; __v }; }
            if !(!(DATARMNET63b1a086d5).is_null()) { break '__kf_loop_1; }
            if (((((*(DATARMNET63b1a086d5)).DATARMNETf0d9de7e2f) as i32)) == (((DATARMNETf0d9de7e2f) as i32))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 173
unsafe extern "C" fn DATARMNET3b10d1c14b(mut DATARMNETf0d9de7e2f: u16, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET63b1a086d5: *mut DATARMNETda06413d0d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETda06413d0d);
    rcu_read_lock();
    if DATARMNET7490934ea9(DATARMNETf0d9de7e2f) {
        rcu_read_unlock();
        {
            static __msg: [u8; 27] = [69u8, 110u8, 99u8, 97u8, 112u8, 32u8, 112u8, 111u8, 114u8, 116u8, 32u8, 97u8, 108u8, 114u8, 101u8, 97u8, 100u8, 121u8, 32u8, 112u8, 114u8, 101u8, 115u8, 101u8, 110u8, 116u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return ((17 as i32)).wrapping_neg();
    }
    rcu_read_unlock();
    DATARMNET63b1a086d5 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNETda06413d0d);
    if (!(!(DATARMNET63b1a086d5).is_null())) {
        {
            static __msg: [u8; 34] = [67u8, 97u8, 110u8, 110u8, 111u8, 116u8, 32u8, 97u8, 108u8, 108u8, 111u8, 99u8, 97u8, 116u8, 101u8, 32u8, 101u8, 110u8, 99u8, 97u8, 112u8, 32u8, 112u8, 111u8, 114u8, 116u8, 32u8, 109u8, 101u8, 109u8, 111u8, 114u8, 121u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    (*(DATARMNET63b1a086d5)).DATARMNETf0d9de7e2f = DATARMNETf0d9de7e2f;
    INIT_HLIST_NODE((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node));
    hlist_add_head_rcu((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node), (((((((&raw mut (DATARMNET133502ca0e))) as *mut hlist_head)).wrapping_offset((hash_32(((DATARMNETf0d9de7e2f) as u32), (((4 as i32)) as u32))) as isize))) as *mut hlist_head));
    DATARMNET5ca94dbc3c((((14 as i32)) as u32));
    return (0 as i32);
}

// source line 186
unsafe extern "C" fn DATARMNETc023021120(mut DATARMNETf0d9de7e2f: u16, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET63b1a086d5: *mut DATARMNETda06413d0d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETda06413d0d);
    let mut DATARMNET0386f6f82a: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    {
        DATARMNET63b1a086d5 = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNET133502ca0e))) as *mut hlist_head)).wrapping_offset((hash_32(((DATARMNETf0d9de7e2f) as u32), (((4 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETda06413d0d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETda06413d0d) }) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNETda06413d0d = { let mut ____ptr: *mut hlist_node = DATARMNET0386f6f82a;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETda06413d0d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETda06413d0d) }) }; DATARMNET63b1a086d5 = __v; __v }; }
            if !(((!(DATARMNET63b1a086d5).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_1; }
            if (((((*(DATARMNET63b1a086d5)).DATARMNETf0d9de7e2f) as i32)) == (((DATARMNETf0d9de7e2f) as i32))) {
                hash_del_rcu((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node));
                {
                    let mut ___p: *mut DATARMNETda06413d0d = DATARMNET63b1a086d5;
                    let mut ___head: *mut kvfree_rcu_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kvfree_rcu_head);
                    if !(___p).is_null() {
                        {
                            {
                            }
                        }
                        ___head = (((((&raw mut (*(___p)).DATARMNET28bfe9e6ad)) as *mut callback_head)) as *mut kvfree_rcu_head);
                        kvfree_call_rcu(___head, ((___p) as *mut core::ffi::c_void));
                    }
                }
                DATARMNET5ca94dbc3c((((15 as i32)) as u32));
                return (0 as i32);
            }
        }
    }
    {
        static __msg: [u8; 19] = [78u8, 111u8, 32u8, 115u8, 117u8, 99u8, 104u8, 32u8, 112u8, 111u8, 114u8, 116u8, 32u8, 118u8, 97u8, 108u8, 117u8, 101u8, 0u8];
        let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
        do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
        if !(__extack).is_null() {
            (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
        }
    }
    return ((3 as i32)).wrapping_neg();
}

// source line 196
unsafe extern "C" fn DATARMNETa96214b53c(mut DATARMNETf0d9de7e2f: u16) -> bool {
    let mut DATARMNET63b1a086d5: *mut DATARMNETda06413d0d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETda06413d0d);
    {
        { {  }; { let __v: *mut DATARMNETda06413d0d = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1163: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((((((&raw mut (DATARMNET665d2f133f))) as *mut hlist_head)).wrapping_offset((hash_32(((DATARMNETf0d9de7e2f) as u32), (((4 as i32)) as u32))) as isize))) as *mut hlist_head))).first)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1163 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETda06413d0d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETda06413d0d) }) }; DATARMNET63b1a086d5 = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNETda06413d0d = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1165: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node))).next)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1165 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETda06413d0d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETda06413d0d) }) }; DATARMNET63b1a086d5 = __v; __v }; }
            if !(!(DATARMNET63b1a086d5).is_null()) { break '__kf_loop_1; }
            if (((((*(DATARMNET63b1a086d5)).DATARMNETf0d9de7e2f) as i32)) == (((DATARMNETf0d9de7e2f) as i32))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 201
unsafe extern "C" fn DATARMNET51f60f2fd3(mut DATARMNET3396919a68: *mut DATARMNETe117226f58) -> i32 {
    let mut DATARMNET28d35f5346: *mut DATARMNETe117226f58 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETe117226f58);
    let mut DATARMNETe302a1b49b: *mut DATARMNETe117226f58 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETe117226f58);
    let mut DATARMNET0861dd728f: u64 = 0 as u64;
    DATARMNET28d35f5346 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNETe117226f58);
    if (!(!(DATARMNET28d35f5346).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    memcpy(((DATARMNET28d35f5346) as *mut core::ffi::c_void), ((DATARMNET3396919a68) as *const core::ffi::c_void), (40u64));
    {
        {
            (1 as i32);
            DATARMNET0861dd728f = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (DATARMNETe6ee7c273e))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    DATARMNETe302a1b49b = { {
}
DATARMNETcde6e442f5 };
    { let mut _r_a_p__v: u64 = ((DATARMNET28d35f5346) as u64);
{
    {
    }
    {
        let mut __p: *mut *mut DATARMNETe117226f58 = (((&raw mut (DATARMNETcde6e442f5))) as *mut *mut DATARMNETe117226f58);
        let mut __u: __anon_rec_1099f27379d8 = { let mut __init: __anon_rec_1099f27379d8 = core::mem::zeroed();
__init.__val = ((_r_a_p__v) as *mut DATARMNETe117226f58);
__init };
        {
            {
            }
        }
        kasan_check_write(((__p) as *const core::ffi::c_void), (((8u64)) as u32));
        {
            __kabi_asm_rmnet_wlan_rmnet_wlan_main_1(((__p) as *mut (*mut core::ffi::c_void)), (*((((((&raw mut (__u).__c)) as *mut u8)) as *mut u64))));
        }
    }
}
 };
    spin_unlock_irqrestore((((&raw mut (DATARMNETe6ee7c273e))) as *mut spinlock), DATARMNET0861dd728f);
    synchronize_rcu();
    if !(DATARMNETe302a1b49b).is_null() {
        kfree(((DATARMNETe302a1b49b) as *const core::ffi::c_void));
    }
    return (0 as i32);
}

// source line 212
unsafe extern "C" fn DATARMNETb9c7621157() -> i32 {
    let mut DATARMNETe302a1b49b: *mut DATARMNETe117226f58 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETe117226f58);
    let mut DATARMNET0861dd728f: u64 = 0 as u64;
    {
        {
            (1 as i32);
            DATARMNET0861dd728f = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (DATARMNETe6ee7c273e))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    DATARMNETe302a1b49b = { {
}
DATARMNETcde6e442f5 };
    { let mut _r_a_p__v: u64 = (0 as u64);
if ((((1 as i32)) != 0) && (((_r_a_p__v) == ((0 as u64))))) {
    {
        {
        }
    }
    {
        core::ptr::write_volatile(((((((&raw mut (DATARMNETcde6e442f5))) as *mut *mut DATARMNETe117226f58)) as *mut *mut DATARMNETe117226f58)) as *mut *mut DATARMNETe117226f58, ((_r_a_p__v) as *mut DATARMNETe117226f58));
    }
} else {
    {
    }
    {
        let mut __p: *mut *mut DATARMNETe117226f58 = (((&raw mut (DATARMNETcde6e442f5))) as *mut *mut DATARMNETe117226f58);
        let mut __u: __anon_rec_3999f78c6574 = { let mut __init: __anon_rec_3999f78c6574 = core::mem::zeroed();
__init.__val = ((_r_a_p__v) as *mut DATARMNETe117226f58);
__init };
        {
            {
            }
        }
        kasan_check_write(((__p) as *const core::ffi::c_void), (((8u64)) as u32));
        {
            __kabi_asm_rmnet_wlan_rmnet_wlan_main_2(((__p) as *mut (*mut core::ffi::c_void)), (*((((((&raw mut (__u).__c)) as *mut u8)) as *mut u64))));
        }
    }
}
 };
    spin_unlock_irqrestore((((&raw mut (DATARMNETe6ee7c273e))) as *mut spinlock), DATARMNET0861dd728f);
    synchronize_rcu();
    if !(DATARMNETe302a1b49b).is_null() {
        kfree(((DATARMNETe302a1b49b) as *const core::ffi::c_void));
    }
    return (0 as i32);
}

// source line 219
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET59b8376224(mut DATARMNETf0d9de7e2f: u16, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET63b1a086d5: *mut DATARMNETda06413d0d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETda06413d0d);
    let mut DATARMNET0386f6f82a: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    {
        DATARMNET63b1a086d5 = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNET665d2f133f))) as *mut hlist_head)).wrapping_offset((hash_32(((DATARMNETf0d9de7e2f) as u32), (((4 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETda06413d0d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETda06413d0d) }) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNETda06413d0d = { let mut ____ptr: *mut hlist_node = DATARMNET0386f6f82a;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETda06413d0d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETda06413d0d) }) }; DATARMNET63b1a086d5 = __v; __v }; }
            if !(((!(DATARMNET63b1a086d5).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_1; }
            if (((((*(DATARMNET63b1a086d5)).DATARMNETf0d9de7e2f) as i32)) == (((DATARMNETf0d9de7e2f) as i32))) {
                hash_del_rcu((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node));
                {
                    let mut ___p: *mut DATARMNETda06413d0d = DATARMNET63b1a086d5;
                    let mut ___head: *mut kvfree_rcu_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kvfree_rcu_head);
                    if !(___p).is_null() {
                        {
                            {
                            }
                        }
                        ___head = (((((&raw mut (*(___p)).DATARMNET28bfe9e6ad)) as *mut callback_head)) as *mut kvfree_rcu_head);
                        kvfree_call_rcu(___head, ((___p) as *mut core::ffi::c_void));
                    }
                }
                DATARMNET5ca94dbc3c((((17 as i32)) as u32));
                return (0 as i32);
            }
        }
    }
    return (0 as i32);
}

// source line 227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET0b12e969c5(mut DATARMNETf0d9de7e2f: u16, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET63b1a086d5: *mut DATARMNETda06413d0d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETda06413d0d);
    rcu_read_lock();
    if DATARMNETa96214b53c(DATARMNETf0d9de7e2f) {
        rcu_read_unlock();
        {
            static __msg: [u8; 27] = [69u8, 110u8, 99u8, 97u8, 112u8, 32u8, 112u8, 111u8, 114u8, 116u8, 32u8, 97u8, 108u8, 114u8, 101u8, 97u8, 100u8, 121u8, 32u8, 112u8, 114u8, 101u8, 115u8, 101u8, 110u8, 116u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return ((17 as i32)).wrapping_neg();
    }
    rcu_read_unlock();
    DATARMNET63b1a086d5 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNETda06413d0d);
    if (!(!(DATARMNET63b1a086d5).is_null())) {
        {
            static __msg: [u8; 34] = [67u8, 97u8, 110u8, 110u8, 111u8, 116u8, 32u8, 97u8, 108u8, 108u8, 111u8, 99u8, 97u8, 116u8, 101u8, 32u8, 101u8, 110u8, 99u8, 97u8, 112u8, 32u8, 112u8, 111u8, 114u8, 116u8, 32u8, 109u8, 101u8, 109u8, 111u8, 114u8, 121u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    (*(DATARMNET63b1a086d5)).DATARMNETf0d9de7e2f = DATARMNETf0d9de7e2f;
    INIT_HLIST_NODE((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node));
    hlist_add_head_rcu((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node), (((((((&raw mut (DATARMNET665d2f133f))) as *mut hlist_head)).wrapping_offset((hash_32(((DATARMNETf0d9de7e2f) as u32), (((4 as i32)) as u32))) as isize))) as *mut hlist_head));
    DATARMNET5ca94dbc3c((((16 as i32)) as u32));
    return (0 as i32);
}

// source line 241
unsafe extern "C" fn DATARMNET1f36d4813c() {
    let mut DATARMNET63b1a086d5: *mut DATARMNETda06413d0d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETda06413d0d);
    let mut DATARMNET0386f6f82a: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut DATARMNET5c2fd31d7b: i32 = 0 as i32;
    mutex_lock((((&raw mut (DATARMNET954bef55d0))) as *mut mutex));
    {
        { { let __v: i32 = (0 as i32); DATARMNET5c2fd31d7b = __v; __v }; { let __v: *mut DATARMNETda06413d0d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETda06413d0d); DATARMNET63b1a086d5 = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET5c2fd31d7b; let __nv = (__old).wrapping_add(1); DATARMNET5c2fd31d7b = __nv; __old }; }
            if !(((((DATARMNET63b1a086d5) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETda06413d0d)))) && (((((DATARMNET5c2fd31d7b) as u64)) < ((16 as u64)))))) { break '__kf_loop_1; }
            {
                DATARMNET63b1a086d5 = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNET133502ca0e))) as *mut hlist_head)).wrapping_offset((DATARMNET5c2fd31d7b) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETda06413d0d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETda06413d0d) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut DATARMNETda06413d0d = { let mut ____ptr: *mut hlist_node = DATARMNET0386f6f82a;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETda06413d0d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETda06413d0d) }) }; DATARMNET63b1a086d5 = __v; __v }; }
                    if !(((!(DATARMNET63b1a086d5).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    hash_del_rcu((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node));
                    {
                        let mut ___p: *mut DATARMNETda06413d0d = DATARMNET63b1a086d5;
                        let mut ___head: *mut kvfree_rcu_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kvfree_rcu_head);
                        if !(___p).is_null() {
                            {
                                {
                                }
                            }
                            ___head = (((((&raw mut (*(___p)).DATARMNET28bfe9e6ad)) as *mut callback_head)) as *mut kvfree_rcu_head);
                            kvfree_call_rcu(___head, ((___p) as *mut core::ffi::c_void));
                        }
                    }
                }
            }
        }
    }
    mutex_unlock((((&raw mut (DATARMNET954bef55d0))) as *mut mutex));
}

// source line 247
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET37a92021f9(mut DATARMNET89946cec52: *mut *mut sk_buff) -> u32 {
    let mut DATARMNETa76763310b: DATARMNET0ca9d8ead7 = core::mem::zeroed::<DATARMNET0ca9d8ead7>();
    let mut DATARMNET3396919a68: DATARMNETb89ecedefc = core::mem::zeroed::<DATARMNETb89ecedefc>();
    let mut DATARMNET72f0eefdce: *mut DATARMNET41b426061d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET41b426061d);
    let mut DATARMNET2d4b4cfc9e: *mut DATARMNET8d3c2559ca = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET8d3c2559ca);
    let mut DATARMNET54338da2ff: DATARMNET8d3c2559ca = core::mem::zeroed::<DATARMNET8d3c2559ca>();
    let mut DATARMNET543491eb0f: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNET1dec89a127: u32 = 0 as u32;
    let mut DATARMNET611d08d671: i32 = 0 as i32;
    let mut DATARMNET86f1f2cdc9: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    let mut DATARMNETbf55123e5b: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
    let mut frag_off: u16 = 0 as u16;
    let mut DATARMNET65293f17c4: u8 = 0 as u8;
    let mut DATARMNET75be5f3406: *mut udphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut udphdr);
    let mut DATARMNET568b3d4b19: *mut ip_esp_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ip_esp_hdr);
    let mut DATARMNET3f4e206745: ip_esp_hdr = core::mem::zeroed::<ip_esp_hdr>();
    let mut DATARMNET39542b437e: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    '__lbl_DATARMNETbf4095f79e: {
        '__lbl_DATARMNET1e5291b369: {
            DATARMNETa76763310b = core::mem::zeroed::<DATARMNET0ca9d8ead7>();
            DATARMNET3396919a68 = core::mem::zeroed::<DATARMNETb89ecedefc>();
            DATARMNET543491eb0f = (*(DATARMNET89946cec52));
            DATARMNET1dec89a127 = (((3 as i32)) as u32);
            if (((!(!(DATARMNET543491eb0f).is_null()))) || (((((sk_buff::__bf_get_pkt_type(((DATARMNET543491eb0f) as *const sk_buff))) as i32)) == ((5 as i32))))) {
                return DATARMNET1dec89a127;
            }
            rcu_read_lock();
            DATARMNET5ca94dbc3c((((2 as i32)) as u32));
            if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
                DATARMNET86f1f2cdc9 = ip_hdr(((DATARMNET543491eb0f) as *const sk_buff));
                if (((((*(DATARMNET86f1f2cdc9)).protocol) as i32)) == ((1 as i32))) {
                    (DATARMNETa76763310b).DATARMNETdfe430c2d6 = (*(DATARMNET86f1f2cdc9)).daddr;
                    (DATARMNETa76763310b).DATARMNET2cb607d686 = (*(DATARMNET86f1f2cdc9)).saddr;
                    (DATARMNETa76763310b).DATARMNET0d956cc77a = (((4 as i32)) as u8);
                    DATARMNET2d4b4cfc9e = DATARMNET07f0e0f286((((&raw mut (DATARMNETa76763310b))) as *mut DATARMNET0ca9d8ead7));
                    if !(DATARMNET2d4b4cfc9e).is_null() {
                        break '__lbl_DATARMNET1e5291b369;
                    }
                }
                (DATARMNET54338da2ff).DATARMNET0dc14167a1 = (*(DATARMNET86f1f2cdc9)).daddr;
                (DATARMNET54338da2ff).DATARMNET0d956cc77a = (((4 as i32)) as u8);
                DATARMNET72f0eefdce = DATARMNETcc0a01df2a((((&raw mut (DATARMNET54338da2ff))) as *mut DATARMNET8d3c2559ca));
                if (!(!(DATARMNET72f0eefdce).is_null())) {
                    break '__lbl_DATARMNETbf4095f79e;
                }
                DATARMNET2d4b4cfc9e = (((&raw mut (*(DATARMNET72f0eefdce)).DATARMNET7ed5754a5c)) as *mut DATARMNET8d3c2559ca);
                (DATARMNET3396919a68).DATARMNET0d956cc77a = (((4 as i32)) as u8);
                (DATARMNET3396919a68).DATARMNET4924e79411 = (*(DATARMNET86f1f2cdc9)).protocol;
                DATARMNET611d08d671 = ((((iphdr::__bf_get_ihl(((DATARMNET86f1f2cdc9) as *const iphdr))) as i32)).wrapping_mul((4 as i32)));
                if ip_is_fragment(((DATARMNET86f1f2cdc9) as *const iphdr)) {
                    if (!((DATARMNET579f75aa50(DATARMNET543491eb0f, DATARMNET611d08d671, (((&raw mut (DATARMNET3396919a68))) as *mut DATARMNETb89ecedefc), DATARMNET2d4b4cfc9e)) != 0)) {
                        DATARMNET1dec89a127 = (0 as u32);
                    }
                    break '__lbl_DATARMNETbf4095f79e;
                }
            } else {
                if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
                    DATARMNETbf55123e5b = ipv6_hdr(((DATARMNET543491eb0f) as *const sk_buff));
                    DATARMNET65293f17c4 = (*(DATARMNETbf55123e5b)).nexthdr;
                    DATARMNET611d08d671 = ipv6_skip_exthdr(((DATARMNET543491eb0f) as *const sk_buff), (((40u64)) as i32), (((&raw mut (DATARMNET65293f17c4))) as *mut u8), (((&raw mut (frag_off))) as *mut u16));
                    if ((DATARMNET611d08d671) < ((0 as i32))) {
                        break '__lbl_DATARMNETbf4095f79e;
                    }
                    if ((((DATARMNET65293f17c4) as i32)) == ((58 as i32))) {
                        memcpy(((((DATARMNET0ca9d8ead7::__fld_ptr_DATARMNET815cbb4bf5((((&raw mut (DATARMNETa76763310b))) as *mut DATARMNET0ca9d8ead7))) as *mut in6_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNETbf55123e5b)).daddr)) as *mut in6_addr)) as *const core::ffi::c_void), (16u64));
                        memcpy(((((DATARMNET0ca9d8ead7::__fld_ptr_DATARMNETc3f31215b7((((&raw mut (DATARMNETa76763310b))) as *mut DATARMNET0ca9d8ead7))) as *mut in6_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNETbf55123e5b)).saddr)) as *mut in6_addr)) as *const core::ffi::c_void), (16u64));
                        (DATARMNETa76763310b).DATARMNET0d956cc77a = (((6 as i32)) as u8);
                        DATARMNET2d4b4cfc9e = DATARMNET07f0e0f286((((&raw mut (DATARMNETa76763310b))) as *mut DATARMNET0ca9d8ead7));
                        if !(DATARMNET2d4b4cfc9e).is_null() {
                            break '__lbl_DATARMNET1e5291b369;
                        }
                    }
                    memcpy(((((DATARMNET8d3c2559ca::__fld_ptr_DATARMNET5700daac01((((&raw mut (DATARMNET54338da2ff))) as *mut DATARMNET8d3c2559ca))) as *mut in6_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNETbf55123e5b)).daddr)) as *mut in6_addr)) as *const core::ffi::c_void), (16u64));
                    (DATARMNET54338da2ff).DATARMNET0d956cc77a = (((6 as i32)) as u8);
                    DATARMNET72f0eefdce = DATARMNETcc0a01df2a((((&raw mut (DATARMNET54338da2ff))) as *mut DATARMNET8d3c2559ca));
                    if (!(!(DATARMNET72f0eefdce).is_null())) {
                        break '__lbl_DATARMNETbf4095f79e;
                    }
                    DATARMNET2d4b4cfc9e = (((&raw mut (*(DATARMNET72f0eefdce)).DATARMNET7ed5754a5c)) as *mut DATARMNET8d3c2559ca);
                    (DATARMNET3396919a68).DATARMNET0d956cc77a = (((6 as i32)) as u8);
                    (DATARMNET3396919a68).DATARMNET4924e79411 = DATARMNET65293f17c4;
                    if (frag_off) != 0 {
                        if (!((DATARMNETaca8ca54ed(DATARMNET543491eb0f, DATARMNET611d08d671, (((&raw mut (DATARMNET3396919a68))) as *mut DATARMNETb89ecedefc), DATARMNET2d4b4cfc9e)) != 0)) {
                            DATARMNET1dec89a127 = (0 as u32);
                        }
                        break '__lbl_DATARMNETbf4095f79e;
                    }
                } else {
                    break '__lbl_DATARMNETbf4095f79e;
                }
            }
            if (((((((DATARMNET3396919a68).DATARMNET4924e79411) as i32)) == ((6 as i32)))) || ((((((DATARMNET3396919a68).DATARMNET4924e79411) as i32)) == ((17 as i32))))) {
                DATARMNET75be5f3406 = ((((*(DATARMNET543491eb0f)).data).wrapping_offset((DATARMNET611d08d671) as isize)) as *mut udphdr);
                DATARMNETb89ecedefc::__fld_set_DATARMNETf0d9de7e2f((((&raw mut (DATARMNET3396919a68))) as *mut DATARMNETb89ecedefc), (*(DATARMNET75be5f3406)).dest);
                if DATARMNETa8b2566e6a(DATARMNET543491eb0f, (((&raw mut (DATARMNET3396919a68))) as *mut DATARMNETb89ecedefc), DATARMNET611d08d671) {
                    if DATARMNET0a4704e5e0((((&raw mut (DATARMNET3396919a68))) as *mut DATARMNETb89ecedefc)) {
                        kfree_skb(DATARMNET543491eb0f);
                        DATARMNET1dec89a127 = (0 as u32);
                        DATARMNET5ca94dbc3c((((18 as i32)) as u32));
                        break '__lbl_DATARMNETbf4095f79e;
                    }
                    DATARMNET5ca94dbc3c((((10 as i32)) as u32));
                    break '__lbl_DATARMNETbf4095f79e;
                }
            } else {
                if (((((DATARMNET3396919a68).DATARMNET4924e79411) as i32)) == ((50 as i32))) {
                    DATARMNET568b3d4b19 = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), DATARMNET611d08d671, (((8u64)) as i32), (((((&raw mut (DATARMNET3f4e206745))) as *mut ip_esp_hdr)) as *mut core::ffi::c_void))) as *mut ip_esp_hdr);
                    if (!(!(DATARMNET568b3d4b19).is_null())) {
                        DATARMNET5ca94dbc3c((((20 as i32)) as u32));
                        break '__lbl_DATARMNETbf4095f79e;
                    }
                    (DATARMNET3396919a68).DATARMNET906b2ee561 = (*(DATARMNET568b3d4b19)).spi;
                } else {
                    break '__lbl_DATARMNETbf4095f79e;
                }
            }
            if DATARMNET4eafcdee07((((&raw mut (DATARMNET3396919a68))) as *mut DATARMNETb89ecedefc)) {
                break '__lbl_DATARMNET1e5291b369;
            }
            if (((*(DATARMNET543491eb0f)).mark) == ((((131074 as i32)) as u32))) {
                DATARMNET39542b437e = dev_get_by_name_rcu((((&raw mut (init_net))) as *mut net), ((b"dummy0\0".as_ptr()) as *const u8));
                if !(DATARMNET39542b437e).is_null() {
                    (*(DATARMNET543491eb0f)).dev = DATARMNET39542b437e;
                    (*(DATARMNET543491eb0f)).mark = (0 as u32);
                } else {
                    DATARMNET5ca94dbc3c((((22 as i32)) as u32));
                }
            }
            break '__lbl_DATARMNETbf4095f79e;
        } // label: DATARMNET1e5291b369
        if (!((DATARMNET4899053671(DATARMNET543491eb0f, DATARMNET2d4b4cfc9e)) != 0)) {
            DATARMNET1dec89a127 = (0 as u32);
        }
    } // label: DATARMNETbf4095f79e
    rcu_read_unlock();
    return DATARMNET1dec89a127;
    0 as u32
}

// source line 314
unsafe extern "C" fn DATARMNET0ed065ddb7(mut DATARMNET272c159b3c: *mut notifier_block, mut DATARMNET7f045a1e6e: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut DATARMNET00dcb79bc4: *mut net_device = netdev_notifier_info_to_dev(((data) as *const netdev_notifier_info));
    if (((!(!(DATARMNET00dcb79bc4).is_null()))) || ((DATARMNETaba2beb199((((((&raw mut (*(DATARMNET00dcb79bc4)).name)) as *mut u8)) as *const u8), (((((&raw mut (DATARMNET30500ba48c))) as *mut u8)) as *const u8), (((16 as i32)) as u64))) != 0)) {
        return (0 as i32);
    }
    if (!((DATARMNETaba2beb199((((((&raw mut (*(DATARMNET00dcb79bc4)).name)) as *mut u8)) as *const u8), ((b"rmnet_data\0".as_ptr()) as *const u8), (((10 as i32)) as u64))) != 0)) {
        { {
}
_printk(((b"\x016%s(): the goofs! the gaffs! someone has quite the naming scheme!!\n\0".as_ptr()) as *const u8), ((b"DATARMNET0ed065ddb7\0".as_ptr()) as *const u8)) };
        return (0 as i32);
    }
    match ((DATARMNET7f045a1e6e) as i128) {
        6 => '__kf_sw_1: {
            netdev_rx_handler_unregister(DATARMNET00dcb79bc4);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if (netdev_rx_handler_register(DATARMNET00dcb79bc4, Some(DATARMNET37a92021f9), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != 0 {
                { {
}
_printk(((b"\x013%s(): Registering handler failed\n\0".as_ptr()) as *const u8), ((b"DATARMNET0ed065ddb7\0".as_ptr()) as *const u8)) };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 329
unsafe extern "C" fn DATARMNET116f9a46aa() -> i32 {
    let mut DATARMNET268a8314cf: i32 = 0 as i32;
    if (!(((*((((&raw mut (DATARMNET30500ba48c))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) != 0)) {
        return (0 as i32);
    }
    DATARMNET268a8314cf = unregister_netdevice_notifier((((&raw mut (DATARMNETa1726000d8))) as *mut notifier_block));
    if (!((DATARMNET268a8314cf) != 0)) {
        (*((((&raw mut (DATARMNET30500ba48c))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
    }
    return DATARMNET268a8314cf;
}

// source line 333
unsafe extern "C" fn DATARMNET56777c5470() -> i32 {
    (*((((&raw mut (DATARMNET755f0f0df8))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
    return (0 as i32);
}

// source line 335
unsafe extern "C" fn DATARMNETbb4efa5b3d() {
    DATARMNET116f9a46aa();
    DATARMNET56777c5470();
    DATARMNET1f36d4813c();
    DATARMNET8c0e010dfb();
    DATARMNETe5b03fe375();
    DATARMNETad43e44c7e();
    DATARMNET56fde5181e();
}

// source line 337
unsafe extern "C" fn DATARMNET38ebe8f319(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET1faf88208b: i32) -> i32 {
    if (!(pskb_may_pull(DATARMNET543491eb0f, ((DATARMNET1faf88208b) as u32)))) {
        return ((12 as i32)).wrapping_neg();
    }
    if (((!((skb_cloned(((DATARMNET543491eb0f) as *const sk_buff))) != 0))) || ((skb_clone_writable(((DATARMNET543491eb0f) as *const sk_buff), ((DATARMNET1faf88208b) as u32))) != 0)) {
        return (0 as i32);
    }
    return pskb_expand_head(DATARMNET543491eb0f, (0 as i32), (0 as i32), (2080 as u32));
}

// source line 342
unsafe extern "C" fn DATARMNET9a8d756527(mut DATARMNETc2284e5688: *mut u16, mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET9080427d4e: u32, mut DATARMNETc0e620c987: u32, mut DATARMNETcb0345b337: bool) {
    if ((((sk_buff::__bf_get_ip_summed(((DATARMNET543491eb0f) as *const sk_buff))) as i32)) != ((3 as i32))) {
        csum_replace4(DATARMNETc2284e5688, DATARMNET9080427d4e, DATARMNETc0e620c987);
        if ((((((sk_buff::__bf_get_ip_summed(((DATARMNET543491eb0f) as *const sk_buff))) as i32)) == ((2 as i32)))) && ((((DATARMNETcb0345b337) as i32)) != 0)) {
            (*(DATARMNET543491eb0f)).csum = csum_sub((!((*(DATARMNET543491eb0f)).csum)), DATARMNET9080427d4e);
            (*(DATARMNET543491eb0f)).csum = (!(csum_add((*(DATARMNET543491eb0f)).csum, DATARMNETc0e620c987)));
        }
    } else {
        if DATARMNETcb0345b337 {
            let mut DATARMNET0386f6f82a: u32 = csum_unfold((*(DATARMNETc2284e5688)));
            DATARMNET0386f6f82a = csum_sub(DATARMNET0386f6f82a, DATARMNET9080427d4e);
            DATARMNET0386f6f82a = csum_add(DATARMNET0386f6f82a, DATARMNETc0e620c987);
            (*(DATARMNETc2284e5688)) = (((!(((csum_fold(DATARMNET0386f6f82a)) as i32)))) as u16);
        }
    }
}

// source line 354
unsafe extern "C" fn DATARMNETc03853e26d(mut DATARMNETc2284e5688: *mut u16, mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET9080427d4e: u16, mut DATARMNETc0e620c987: u16, mut DATARMNETcb0345b337: bool) {
    DATARMNET9a8d756527(DATARMNETc2284e5688, DATARMNET543491eb0f, ((DATARMNET9080427d4e) as u32), ((DATARMNETc0e620c987) as u32), DATARMNETcb0345b337);
}

// source line 359
unsafe extern "C" fn DATARMNET7060ca9a47(mut DATARMNET54fdee4fda: *mut u8, mut DATARMNET6396f657b3: u32) -> u32 {
    if (((((((((*(DATARMNET54fdee4fda).wrapping_offset((DATARMNET6396f657b3) as isize))) as i32)) == ((0 as i32)))) || ((((((*(DATARMNET54fdee4fda).wrapping_offset((DATARMNET6396f657b3) as isize))) as i32)) == ((1 as i32)))))) || ((!(((*(DATARMNET54fdee4fda).wrapping_offset((((DATARMNET6396f657b3).wrapping_add((((1 as i32)) as u32)))) as isize))) != 0)))) {
        return (((1 as i32)) as u32);
    }
    return (((*(DATARMNET54fdee4fda).wrapping_offset((((DATARMNET6396f657b3).wrapping_add((((1 as i32)) as u32)))) as isize))) as u32);
}

// source line 364
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET7ca470d54b(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET1464100e7a: u32) {
    let mut DATARMNET668416551c: *mut tcphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tcphdr);
    let mut DATARMNET630b15102e: [u8; 60] = core::mem::zeroed::<[u8; 60]>();
    let mut DATARMNET54fdee4fda: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut DATARMNETdda9f3dd51: u16 = 0 as u16;
    let mut DATARMNET611d08d671: i32 = 0 as i32;
    let mut DATARMNET7fa3427233: u16 = 0 as u16;
    let mut DATARMNETefc9df3df2: u32 = 0 as u32;
    let mut DATARMNET572f0d1999: u32 = 0 as u32;
    let mut DATARMNET0d956cc77a: u8 = 0 as u8;
    let mut DATARMNET86f1f2cdc9: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    let mut DATARMNETbf6548198e: iphdr = core::mem::zeroed::<iphdr>();
    let mut DATARMNETbf55123e5b: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
    let mut DATARMNETcf1d9e2c1e: ipv6hdr = core::mem::zeroed::<ipv6hdr>();
    let mut frag_off: u16 = 0 as u16;
    let mut DATARMNETa8d8445982: u8 = 0 as u8;
    let mut DATARMNETb3032fac16: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut __UNIQUE_ID_x__1173: u16 = 0 as u16;
    let mut __UNIQUE_ID_y__1174: u16 = 0 as u16;
    let mut __UNIQUE_ID_x__1175: u16 = 0 as u16;
    let mut __UNIQUE_ID_y__1176: u16 = 0 as u16;
    let mut DATARMNET86f1f2cdc9__1: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    let mut DATARMNETbf55123e5b__2: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
    '__lbl_DATARMNET268a8314cf: {
        '__lbl_DATARMNETed6aa0a77f: {
            DATARMNETdda9f3dd51 = (((((((29700 as i32)) as u16)) as i32)) as u16);
            if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
                DATARMNET0d956cc77a = (((4 as i32)) as u8);
                DATARMNET86f1f2cdc9 = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), (0 as i32), (((20u64)) as i32), (((((&raw mut (DATARMNETbf6548198e))) as *mut iphdr)) as *mut core::ffi::c_void))) as *mut iphdr);
                if (!(!(DATARMNET86f1f2cdc9).is_null())) {
                    break '__lbl_DATARMNET268a8314cf;
                }
                if (((((*(DATARMNET86f1f2cdc9)).protocol) as i32)) != ((6 as i32))) {
                    break '__lbl_DATARMNETed6aa0a77f;
                }
                DATARMNET611d08d671 = ((((iphdr::__bf_get_ihl(((DATARMNET86f1f2cdc9) as *const iphdr))) as i32)).wrapping_mul((4 as i32)));
            } else {
                if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
                    DATARMNET0d956cc77a = (((6 as i32)) as u8);
                    DATARMNETbf55123e5b = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), (0 as i32), (((40u64)) as i32), (((((&raw mut (DATARMNETcf1d9e2c1e))) as *mut ipv6hdr)) as *mut core::ffi::c_void))) as *mut ipv6hdr);
                    if (!(!(DATARMNETbf55123e5b).is_null())) {
                        break '__lbl_DATARMNET268a8314cf;
                    }
                    DATARMNETa8d8445982 = (*(DATARMNETbf55123e5b)).nexthdr;
                    DATARMNET611d08d671 = ipv6_skip_exthdr(((DATARMNET543491eb0f) as *const sk_buff), (((40u64)) as i32), (((&raw mut (DATARMNETa8d8445982))) as *mut u8), (((&raw mut (frag_off))) as *mut u16));
                    if ((DATARMNET611d08d671) < ((0 as i32))) {
                        break '__lbl_DATARMNET268a8314cf;
                    }
                    if ((((DATARMNETa8d8445982) as i32)) != ((6 as i32))) {
                        break '__lbl_DATARMNETed6aa0a77f;
                    }
                } else {
                    break '__lbl_DATARMNET268a8314cf;
                }
            }
            DATARMNET668416551c = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), DATARMNET611d08d671, (((20u64)) as i32), (((((&raw mut (DATARMNET630b15102e))) as *mut [u8; 60])) as *mut core::ffi::c_void))) as *mut tcphdr);
            if (!(!(DATARMNET668416551c).is_null())) {
                break '__lbl_DATARMNET268a8314cf;
            }
            if (!(((((*((((&raw mut (*(((DATARMNET668416551c) as *mut tcp_word_hdr))).words)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) & (DATARMNET1464100e7a))) != 0)) {
                break '__lbl_DATARMNETed6aa0a77f;
            }
            DATARMNET7fa3427233 = ((((((tcphdr::__bf_get_doff(((DATARMNET668416551c) as *const tcphdr))) as i32)).wrapping_mul((4 as i32)))) as u16);
            if (DATARMNET38ebe8f319(DATARMNET543491eb0f, ((DATARMNET611d08d671).wrapping_add(((DATARMNET7fa3427233) as i32))))) != 0 {
                break '__lbl_DATARMNET268a8314cf;
            }
            DATARMNET668416551c = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), DATARMNET611d08d671, ((DATARMNET7fa3427233) as i32), (((((&raw mut (DATARMNET630b15102e))) as *mut [u8; 60])) as *mut core::ffi::c_void))) as *mut tcphdr);
            if (!(!(DATARMNET668416551c).is_null())) {
                break '__lbl_DATARMNET268a8314cf;
            }
            DATARMNET54fdee4fda = ((DATARMNET668416551c) as *mut u8);
            {
                DATARMNETefc9df3df2 = (((20u64)) as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNETefc9df3df2; let __nv = __old.wrapping_add(DATARMNET7060ca9a47(DATARMNET54fdee4fda, DATARMNETefc9df3df2)); DATARMNETefc9df3df2 = __nv; __nv }; }
                    if !(((DATARMNETefc9df3df2) < (((DATARMNET7fa3427233) as u32)))) { break '__kf_loop_1; }
                    if (((((((*(DATARMNET54fdee4fda).wrapping_offset((DATARMNETefc9df3df2) as isize))) as i32)) != ((2 as i32)))) || ((((((*(DATARMNET54fdee4fda).wrapping_offset((((DATARMNETefc9df3df2).wrapping_add((((1 as i32)) as u32)))) as isize))) as i32)) != ((4 as i32))))) {
                        continue '__kf_loop_1;
                    }
                    DATARMNETb3032fac16 = ((((((DATARMNET54fdee4fda).wrapping_offset((((DATARMNETefc9df3df2).wrapping_add((((2 as i32)) as u32)))) as isize))) as *mut u8)) as *mut u16);
                    if (((((*(DATARMNETb3032fac16))) as i32)) <= (((DATARMNETdda9f3dd51) as i32))) {
                        break '__lbl_DATARMNETed6aa0a77f;
                    }
                    DATARMNETc03853e26d((((&raw mut (*(DATARMNET668416551c)).check)) as *mut u16), DATARMNET543491eb0f, (*(DATARMNETb3032fac16)), DATARMNETdda9f3dd51, ((0 as i32)) != 0);
                    (*(DATARMNETb3032fac16)) = DATARMNETdda9f3dd51;
                    DATARMNET5ca94dbc3c((((11 as i32)) as u32));
                    return;
                }
            }
            if (((((*(DATARMNET543491eb0f)).len) > (((((DATARMNET611d08d671).wrapping_add(((DATARMNET7fa3427233) as i32)))) as u32)))) || (((((DATARMNET7fa3427233) as i32)) >= ((60 as i32))))) {
                break '__lbl_DATARMNETed6aa0a77f;
            }
            if ((skb_tailroom(((DATARMNET543491eb0f) as *const sk_buff))) < ((4 as i32))) {
                if (pskb_expand_head(DATARMNET543491eb0f, (0 as i32), (((4 as i32)).wrapping_sub(skb_tailroom(((DATARMNET543491eb0f) as *const sk_buff)))), (2080 as u32))) != 0 {
                    break '__lbl_DATARMNET268a8314cf;
                }
                DATARMNET668416551c = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), DATARMNET611d08d671, ((DATARMNET7fa3427233) as i32), (((((&raw mut (DATARMNET630b15102e))) as *mut [u8; 60])) as *mut core::ffi::c_void))) as *mut tcphdr);
                if (!(!(DATARMNET668416551c).is_null())) {
                    break '__lbl_DATARMNET268a8314cf;
                }
            }
            DATARMNETc03853e26d((((&raw mut (*(DATARMNET668416551c)).check)) as *mut u16), DATARMNET543491eb0f, ((((__fswab16((((((*(DATARMNET543491eb0f)).len).wrapping_sub(((DATARMNET611d08d671) as u32)))) as u16))) as i32)) as u16), ((((__fswab16((((((((*(DATARMNET543491eb0f)).len).wrapping_sub(((DATARMNET611d08d671) as u32)))).wrapping_add((((4 as i32)) as u32)))) as u16))) as i32)) as u16), ((1 as i32)) != 0);
            DATARMNET54fdee4fda = ((skb_put(DATARMNET543491eb0f, (((4 as i32)) as u32))) as *mut u8);
            if ((((DATARMNET0d956cc77a) as i32)) == ((4 as i32))) {
                DATARMNETdda9f3dd51 = ((((__fswab16((({ let mut __UNIQUE_ID_x__1173: u16 = ((((__fswab16(DATARMNETdda9f3dd51)) as i32)) as u16);
let mut __UNIQUE_ID_y__1174: u16 = (((536 as i32)) as u16);
(if ((((__UNIQUE_ID_x__1173) as i32)) < (((__UNIQUE_ID_y__1174) as i32))) { ((__UNIQUE_ID_x__1173) as i32) } else { ((__UNIQUE_ID_y__1174) as i32) }) }) as u16))) as i32)) as u16);
            } else {
                DATARMNETdda9f3dd51 = ((((__fswab16((({ let mut __UNIQUE_ID_x__1175: u16 = ((((__fswab16(DATARMNETdda9f3dd51)) as i32)) as u16);
let mut __UNIQUE_ID_y__1176: u16 = (((1220 as i32)) as u16);
(if ((((__UNIQUE_ID_x__1175) as i32)) < (((__UNIQUE_ID_y__1176) as i32))) { ((__UNIQUE_ID_x__1175) as i32) } else { ((__UNIQUE_ID_y__1176) as i32) }) }) as u16))) as i32)) as u16);
            }
            (*(DATARMNET54fdee4fda).wrapping_offset(((0 as i32)) as isize)) = (((2 as i32)) as u8);
            (*(DATARMNET54fdee4fda).wrapping_offset(((1 as i32)) as isize)) = (((4 as i32)) as u8);
            (*((((DATARMNET54fdee4fda).wrapping_offset(((2 as i32)) as isize)) as *mut u16))) = DATARMNETdda9f3dd51;
            DATARMNET9a8d756527((((&raw mut (*(DATARMNET668416551c)).check)) as *mut u16), DATARMNET543491eb0f, (0 as u32), (*(((DATARMNET54fdee4fda) as *mut u32))), ((0 as i32)) != 0);
            DATARMNET572f0d1999 = (*((((&raw mut (*(((DATARMNET668416551c) as *mut tcp_word_hdr))).words)) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
            { let __bp = ((DATARMNET668416551c) as *mut tcphdr); let __old = tcphdr::__bf_get_doff(__bp as *const tcphdr); let __nv = (__old).wrapping_add(1); tcphdr::__bf_set_doff(__bp, __nv); __old };
            DATARMNET9a8d756527((((&raw mut (*(DATARMNET668416551c)).check)) as *mut u16), DATARMNET543491eb0f, DATARMNET572f0d1999, (*((((&raw mut (*(((DATARMNET668416551c) as *mut tcp_word_hdr))).words)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), ((0 as i32)) != 0);
            if ((((DATARMNET0d956cc77a) as i32)) == ((4 as i32))) {
                DATARMNET86f1f2cdc9__1 = ip_hdr(((DATARMNET543491eb0f) as *const sk_buff));
                csum_replace2((((&raw mut (*(DATARMNET86f1f2cdc9__1)).check)) as *mut u16), (*(DATARMNET86f1f2cdc9__1)).tot_len, ((((__fswab16((((*(DATARMNET543491eb0f)).len) as u16))) as i32)) as u16));
                (*(DATARMNET86f1f2cdc9__1)).tot_len = ((((__fswab16((((*(DATARMNET543491eb0f)).len) as u16))) as i32)) as u16);
            } else {
                DATARMNETbf55123e5b__2 = ipv6_hdr(((DATARMNET543491eb0f) as *const sk_buff));
                (*(DATARMNETbf55123e5b__2)).payload_len = ((((__fswab16(((((((((((__fswab16((*(DATARMNETbf55123e5b__2)).payload_len)) as i32)) as u16)) as i32)).wrapping_add((4 as i32)))) as u16))) as i32)) as u16);
            }
            DATARMNET5ca94dbc3c((((11 as i32)) as u32));
            return;
        } // label: DATARMNETed6aa0a77f
        DATARMNET5ca94dbc3c((((12 as i32)) as u32));
        return;
    } // label: DATARMNET268a8314cf
    DATARMNET5ca94dbc3c((((13 as i32)) as u32));
    return;
}

// source line 432
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET4899053671(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET54338da2ff: *mut DATARMNET8d3c2559ca) -> i32 {
    let mut DATARMNET00dcb79bc4: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    DATARMNET00dcb79bc4 = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(DATARMNET54338da2ff)).DATARMNET57656f6f2f)) as *mut *mut net_device)) as *const *mut net_device)) as *const *mut net_device) };
    if (!(!(DATARMNET00dcb79bc4).is_null())) {
        DATARMNET5ca94dbc3c((((4 as i32)) as u32));
        return ((19 as i32)).wrapping_neg();
    }
    DATARMNET7ca470d54b(DATARMNET543491eb0f, (((4608 as i32)) as u32));
    (*(DATARMNET543491eb0f)).dev = DATARMNET00dcb79bc4;
    dev_queue_xmit(DATARMNET543491eb0f);
    DATARMNET5ca94dbc3c((((3 as i32)) as u32));
    return (0 as i32);
}

// source line 439
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET4eafcdee07(mut DATARMNET3396919a68: *mut DATARMNETb89ecedefc) -> bool {
    let mut DATARMNET63b1a086d5: *mut DATARMNET745f724205 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET745f724205);
    {
        { {  }; { let __v: *mut DATARMNET745f724205 = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1178: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((((((&raw mut (DATARMNET1903907456))) as *mut hlist_head)).wrapping_offset((hash_32(((DATARMNETb89ecedefc::__fld_get_DATARMNETf0d9de7e2f(((DATARMNET3396919a68) as *const DATARMNETb89ecedefc))) as u32), (((4 as i32)) as u32))) as isize))) as *mut hlist_head))).first)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1178 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET745f724205) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET745f724205) }) }; DATARMNET63b1a086d5 = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET745f724205 = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1180: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node))).next)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1180 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET745f724205) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET745f724205) }) }; DATARMNET63b1a086d5 = __v; __v }; }
            if !(!(DATARMNET63b1a086d5).is_null()) { break '__kf_loop_1; }
            if DATARMNET1e31b22eff((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET54338da2ff)) as *mut DATARMNETb89ecedefc), DATARMNET3396919a68) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 444
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET53f12a0f7d(mut DATARMNETcadc2ef9aa: *mut DATARMNETb89ecedefc, mut DATARMNETef77661260: u32, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET268a8314cf: i32 = (0 as i32);
    let mut DATARMNETefc9df3df2: u32 = 0 as u32;
    mutex_lock((((&raw mut (DATARMNET63a2b7773e))) as *mut mutex));
    {
        DATARMNETefc9df3df2 = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNETefc9df3df2; let __nv = (__old).wrapping_add(1); DATARMNETefc9df3df2 = __nv; __old }; }
            if !(((DATARMNETefc9df3df2) < (DATARMNETef77661260))) { break '__kf_loop_1; }
            DATARMNET268a8314cf = DATARMNET0b72d312f9(((((DATARMNETcadc2ef9aa).wrapping_offset((DATARMNETefc9df3df2) as isize))) as *mut DATARMNETb89ecedefc), DATARMNET54338da2ff);
            if (DATARMNET268a8314cf) != 0 {
                if ((DATARMNET268a8314cf) == (((17 as i32)).wrapping_neg())) {
                    DATARMNET268a8314cf = (0 as i32);
                } else {
                    break '__kf_loop_1;
                }
            } else {
                { let __old = DATARMNET7c77d83017; let __nv = (__old).wrapping_add(1); DATARMNET7c77d83017 = __nv; __old };
            }
        }
    }
    mutex_unlock((((&raw mut (DATARMNET63a2b7773e))) as *mut mutex));
    return DATARMNET268a8314cf;
}

// source line 453
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET07f6485c9b(mut DATARMNETcadc2ef9aa: *mut DATARMNETb89ecedefc, mut DATARMNETef77661260: u32, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET268a8314cf: i32 = (0 as i32);
    let mut DATARMNETefc9df3df2: u32 = 0 as u32;
    mutex_lock((((&raw mut (DATARMNET63a2b7773e))) as *mut mutex));
    {
        DATARMNETefc9df3df2 = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNETefc9df3df2; let __nv = (__old).wrapping_add(1); DATARMNETefc9df3df2 = __nv; __old }; }
            if !(((DATARMNETefc9df3df2) < (DATARMNETef77661260))) { break '__kf_loop_1; }
            DATARMNET268a8314cf = DATARMNET79343e3135(((((DATARMNETcadc2ef9aa).wrapping_offset((DATARMNETefc9df3df2) as isize))) as *mut DATARMNETb89ecedefc), DATARMNET54338da2ff);
            if (DATARMNET268a8314cf) != 0 {
                if ((DATARMNET268a8314cf) == (((3 as i32)).wrapping_neg())) {
                    DATARMNET268a8314cf = (0 as i32);
                } else {
                    break '__kf_loop_1;
                }
            } else {
                { let __old = DATARMNET7c77d83017; let __nv = (__old).wrapping_sub(1); DATARMNET7c77d83017 = __nv; __old };
            }
        }
    }
    mutex_unlock((((&raw mut (DATARMNET63a2b7773e))) as *mut mutex));
    return DATARMNET268a8314cf;
}

// source line 462
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET97b2388e63(mut DATARMNET852d4d00e2: *mut u8, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET268a8314cf: i32 = 0 as i32;
    if (!((DATARMNETaba2beb199((((((&raw mut (DATARMNET30500ba48c))) as *mut u8)) as *const u8), ((DATARMNET852d4d00e2) as *const u8), (((16 as i32)) as u64))) != 0)) {
        {
            static __msg: [u8; 22] = [68u8, 101u8, 118u8, 105u8, 99u8, 101u8, 32u8, 105u8, 115u8, 32u8, 97u8, 108u8, 114u8, 101u8, 97u8, 100u8, 121u8, 32u8, 115u8, 101u8, 116u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return (0 as i32);
    }
    DATARMNET268a8314cf = DATARMNET116f9a46aa();
    if (DATARMNET268a8314cf) != 0 {
        {
            static __msg: [u8; 41] = [75u8, 101u8, 114u8, 110u8, 101u8, 108u8, 32u8, 101u8, 114u8, 114u8, 111u8, 114u8, 44u8, 32u8, 110u8, 111u8, 116u8, 105u8, 102u8, 105u8, 101u8, 114u8, 32u8, 117u8, 110u8, 114u8, 101u8, 103u8, 105u8, 115u8, 116u8, 101u8, 114u8, 32u8, 102u8, 97u8, 105u8, 108u8, 101u8, 100u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return DATARMNET268a8314cf;
    }
    sized_strscpy((((&raw mut (DATARMNET30500ba48c))) as *mut u8), ((DATARMNET852d4d00e2) as *const u8), (((16 as i32)) as u64));
    DATARMNET268a8314cf = register_netdevice_notifier((((&raw mut (DATARMNETa1726000d8))) as *mut notifier_block));
    if (DATARMNET268a8314cf) != 0 {
        {
            static __msg: [u8; 30] = [75u8, 101u8, 114u8, 110u8, 101u8, 108u8, 32u8, 101u8, 114u8, 114u8, 111u8, 114u8, 44u8, 32u8, 110u8, 111u8, 116u8, 105u8, 102u8, 105u8, 101u8, 114u8, 32u8, 102u8, 97u8, 105u8, 108u8, 101u8, 100u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        (*((((&raw mut (DATARMNET30500ba48c))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
    }
    return DATARMNET268a8314cf;
}

// source line 475
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET92e5468fc5(mut DATARMNET852d4d00e2: *mut u8, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET268a8314cf: i32 = 0 as i32;
    if (!((DATARMNETaba2beb199((((((&raw mut (DATARMNET755f0f0df8))) as *mut u8)) as *const u8), ((DATARMNET852d4d00e2) as *const u8), (((16 as i32)) as u64))) != 0)) {
        {
            static __msg: [u8; 22] = [68u8, 101u8, 118u8, 105u8, 99u8, 101u8, 32u8, 105u8, 115u8, 32u8, 97u8, 108u8, 114u8, 101u8, 97u8, 100u8, 121u8, 32u8, 115u8, 101u8, 116u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return (0 as i32);
    }
    DATARMNET268a8314cf = DATARMNET56777c5470();
    if (DATARMNET268a8314cf) != 0 {
        {
            static __msg: [u8; 41] = [75u8, 101u8, 114u8, 110u8, 101u8, 108u8, 32u8, 101u8, 114u8, 114u8, 111u8, 114u8, 44u8, 32u8, 110u8, 111u8, 116u8, 105u8, 102u8, 105u8, 101u8, 114u8, 32u8, 117u8, 110u8, 114u8, 101u8, 103u8, 105u8, 115u8, 116u8, 101u8, 114u8, 32u8, 102u8, 97u8, 105u8, 108u8, 101u8, 100u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return DATARMNET268a8314cf;
    }
    sized_strscpy((((&raw mut (DATARMNET755f0f0df8))) as *mut u8), ((DATARMNET852d4d00e2) as *const u8), (((16 as i32)) as u64));
    return DATARMNET268a8314cf;
}

// source line 484
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETa903cd5994(mut DATARMNET852d4d00e2: *mut u8, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    return DATARMNET116f9a46aa();
}

// source line 486
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET9d7bb9a63d(mut DATARMNET852d4d00e2: *mut u8, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    return DATARMNET56777c5470();
}

// source line 488
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET947eb110d2(mut DATARMNET2d4b4cfc9e: *mut DATARMNET8d3c2559ca, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET268a8314cf: i32 = 0 as i32;
    mutex_lock((((&raw mut (DATARMNETf46fb02ac6))) as *mut mutex));
    DATARMNET268a8314cf = DATARMNET1ac13d5a2a(DATARMNET2d4b4cfc9e, DATARMNET54338da2ff);
    mutex_unlock((((&raw mut (DATARMNETf46fb02ac6))) as *mut mutex));
    return DATARMNET268a8314cf;
}

// source line 492
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETb8b35fdc18(mut DATARMNET2d4b4cfc9e: *mut DATARMNET8d3c2559ca, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET268a8314cf: i32 = 0 as i32;
    mutex_lock((((&raw mut (DATARMNETf46fb02ac6))) as *mut mutex));
    DATARMNET268a8314cf = DATARMNET6b6be8e27f(DATARMNET2d4b4cfc9e, DATARMNET54338da2ff);
    mutex_unlock((((&raw mut (DATARMNETf46fb02ac6))) as *mut mutex));
    return DATARMNET268a8314cf;
}

// source line 496
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET8d5a5a7047(mut DATARMNETf0d9de7e2f: u16, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET268a8314cf: i32 = 0 as i32;
    mutex_lock((((&raw mut (DATARMNET954bef55d0))) as *mut mutex));
    DATARMNET268a8314cf = DATARMNET3b10d1c14b(DATARMNETf0d9de7e2f, DATARMNET54338da2ff);
    mutex_unlock((((&raw mut (DATARMNET954bef55d0))) as *mut mutex));
    return DATARMNET268a8314cf;
}

// source line 500
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETc97c6a4265(mut DATARMNETf0d9de7e2f: u16, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET268a8314cf: i32 = 0 as i32;
    mutex_lock((((&raw mut (DATARMNET954bef55d0))) as *mut mutex));
    DATARMNET268a8314cf = DATARMNETc023021120(DATARMNETf0d9de7e2f, DATARMNET54338da2ff);
    mutex_unlock((((&raw mut (DATARMNET954bef55d0))) as *mut mutex));
    return DATARMNET268a8314cf;
}

// source line 504
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETa8b2566e6a(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET3396919a68: *mut DATARMNETb89ecedefc, mut DATARMNET611d08d671: i32) -> bool {
    let mut DATARMNET75be5f3406: *mut udphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut udphdr);
    let mut DATARMNETc82d2f4e16: udphdr = core::mem::zeroed::<udphdr>();
    let mut DATARMNETdf2dbc641f: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut DATARMNET6c56902362: u32 = 0 as u32;
    if (((((((*(DATARMNET3396919a68)).DATARMNET4924e79411) as i32)) != ((17 as i32)))) || ((!(DATARMNET7490934ea9(DATARMNETb89ecedefc::__fld_get_DATARMNETf0d9de7e2f(((DATARMNET3396919a68) as *const DATARMNETb89ecedefc))))))) {
        return ((0 as i32)) != 0;
    }
    DATARMNET75be5f3406 = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), DATARMNET611d08d671, (((8u64)) as i32), (((((&raw mut (DATARMNETc82d2f4e16))) as *mut udphdr)) as *mut core::ffi::c_void))) as *mut udphdr);
    if (!(!(DATARMNET75be5f3406).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (((((*(DATARMNET75be5f3406)).source) as i32)) == ((((((((((62465 as i32)) as u16)) as i32)) as u16)) as i32))) {
        return ((0 as i32)) != 0;
    }
    DATARMNETdf2dbc641f = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), ((((((DATARMNET611d08d671) as u64)).wrapping_add((8u64)))) as i32), (((4u64)) as i32), (((((&raw mut (DATARMNET6c56902362))) as *mut u32)) as *mut core::ffi::c_void))) as *mut u32);
    if (!(!(DATARMNETdf2dbc641f).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (!((!(((*(DATARMNETdf2dbc641f))) != 0))));
}

// source line 516
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET0a4704e5e0(mut DATARMNET3396919a68: *mut DATARMNETb89ecedefc) -> bool {
    return DATARMNETa96214b53c(DATARMNETb89ecedefc::__fld_get_DATARMNETf0d9de7e2f(((DATARMNET3396919a68) as *const DATARMNETb89ecedefc)));
}

// source line 518
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET4c1c11d8a5(mut DATARMNET3396919a68: *mut DATARMNETe117226f58) -> i32 {
    let mut DATARMNET268a8314cf: i32 = 0 as i32;
    mutex_lock((((&raw mut (DATARMNET38726379d1))) as *mut mutex));
    DATARMNET268a8314cf = DATARMNET51f60f2fd3(DATARMNET3396919a68);
    mutex_unlock((((&raw mut (DATARMNET38726379d1))) as *mut mutex));
    return DATARMNET268a8314cf;
}

// source line 521
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET56fde5181e() -> i32 {
    let mut DATARMNET268a8314cf: i32 = 0 as i32;
    mutex_lock((((&raw mut (DATARMNET38726379d1))) as *mut mutex));
    DATARMNET268a8314cf = DATARMNETb9c7621157();
    mutex_unlock((((&raw mut (DATARMNET38726379d1))) as *mut mutex));
    return DATARMNET268a8314cf;
}

// source line 524
unsafe extern "C" fn DATARMNETed41dd2d3f(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET3396919a68: *mut DATARMNETb89ecedefc) -> i32 {
    let mut DATARMNET4186ba2d8f: *mut nlattr = nla_nest_start(DATARMNET543491eb0f, (1 as i32));
    if (!(!(DATARMNET4186ba2d8f).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (nla_put(DATARMNET543491eb0f, (1 as i32), (((8u64)) as i32), ((DATARMNET3396919a68) as *const core::ffi::c_void))) != 0 {
        nla_nest_cancel(DATARMNET543491eb0f, DATARMNET4186ba2d8f);
        return ((22 as i32)).wrapping_neg();
    }
    nla_nest_end(DATARMNET543491eb0f, DATARMNET4186ba2d8f);
    return (0 as i32);
}

// source line 531
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETe14c875532(mut DATARMNET89946cec52: *mut *mut sk_buff, mut DATARMNET4a4aca7220: *mut genl_family, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET63b1a086d5: *mut DATARMNET745f724205 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET745f724205);
    let mut DATARMNET49b2094b56: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNETa5d4001a4a: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut DATARMNETd6c25fe6b5: i32 = 0 as i32;
    let mut DATARMNET268a8314cf: i32 = 0 as i32;
    let mut DATARMNET9eab1e957c: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut DATARMNET5c2fd31d7b: i32 = 0 as i32;
    let mut ____ptr: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut ____ptr__1: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    '__lbl_DATARMNET27d4697979: {
        '__lbl_DATARMNETb042feb7e2: {
            DATARMNET49b2094b56 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            DATARMNET268a8314cf = (0 as i32);
            mutex_lock((((&raw mut (DATARMNET63a2b7773e))) as *mut mutex));
            DATARMNETd6c25fe6b5 = nla_total_size(((((((nla_total_size((((8u64)) as i32))) as u32)).wrapping_mul(DATARMNET7c77d83017))) as i32));
            DATARMNET49b2094b56 = genlmsg_new(((DATARMNETd6c25fe6b5) as u64), (3264 as u32));
            if (!(!(DATARMNET49b2094b56).is_null())) {
                DATARMNET268a8314cf = ((12 as i32)).wrapping_neg();
                break '__lbl_DATARMNET27d4697979;
            }
            DATARMNET9eab1e957c = genlmsg_put_reply(DATARMNET49b2094b56, DATARMNET54338da2ff, ((DATARMNET4a4aca7220) as *const genl_family), (0 as i32), (((14 as i32)) as u8));
            if (!(!(DATARMNET9eab1e957c).is_null())) {
                DATARMNET268a8314cf = ((22 as i32)).wrapping_neg();
                break '__lbl_DATARMNETb042feb7e2;
            }
            DATARMNETa5d4001a4a = nla_nest_start(DATARMNET49b2094b56, (1 as i32));
            if (!(!(DATARMNETa5d4001a4a).is_null())) {
                DATARMNET268a8314cf = ((22 as i32)).wrapping_neg();
                break '__lbl_DATARMNETb042feb7e2;
            }
            {
                { { let __v: i32 = (0 as i32); DATARMNET5c2fd31d7b = __v; __v }; { let __v: *mut DATARMNET745f724205 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET745f724205); DATARMNET63b1a086d5 = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET5c2fd31d7b; let __nv = (__old).wrapping_add(1); DATARMNET5c2fd31d7b = __nv; __old }; }
                    if !(((((DATARMNET63b1a086d5) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET745f724205)))) && (((((DATARMNET5c2fd31d7b) as u64)) < ((16 as u64)))))) { break '__kf_loop_1; }
                    {
                        DATARMNET63b1a086d5 = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNET1903907456))) as *mut hlist_head)).wrapping_offset((DATARMNET5c2fd31d7b) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET745f724205) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET745f724205) }) };
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut DATARMNET745f724205 = { let mut ____ptr__1: *mut hlist_node = ((*(DATARMNET63b1a086d5)).DATARMNETe8608dd267).next;
(if !(____ptr__1).is_null() { { {
}
(((((((____ptr__1) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET745f724205) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET745f724205) }) }; DATARMNET63b1a086d5 = __v; __v }; }
                            if !(!(DATARMNET63b1a086d5).is_null()) { break '__kf_loop_2; }
                            DATARMNETed41dd2d3f(DATARMNET49b2094b56, (((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET54338da2ff)) as *mut DATARMNETb89ecedefc));
                        }
                    }
                }
            }
            nla_nest_end(DATARMNET49b2094b56, DATARMNETa5d4001a4a);
            genlmsg_end(DATARMNET49b2094b56, DATARMNET9eab1e957c);
            (*(DATARMNET89946cec52)) = DATARMNET49b2094b56;
            break '__lbl_DATARMNET27d4697979;
        } // label: DATARMNETb042feb7e2
        kfree(((DATARMNET49b2094b56) as *const core::ffi::c_void));
    } // label: DATARMNET27d4697979
    mutex_unlock((((&raw mut (DATARMNET63a2b7773e))) as *mut mutex));
    return DATARMNET268a8314cf;
    0 as i32
}

// source line 551
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET078f6bd384() -> i32 {
    DATARMNETbb4efa5b3d();
    return (0 as i32);
}

// source line 552
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETfae36afa03() {
    DATARMNETbb4efa5b3d();
}

// source line 553
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET934406764d() -> *mut u8 {
    return (((&raw mut (DATARMNET30500ba48c))) as *mut u8);
}

// source line 554
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETe447822105() -> *mut u8 {
    return (((&raw mut (DATARMNET755f0f0df8))) as *mut u8);
}

// source line 555
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETaba2beb199(mut DATARMNETf6f1ac8bbf: *const u8, mut DATARMNET8faed3a82a: *const u8, mut DATARMNET1dfbbc30a5: u64) -> i32 {
    '__kf_loop_1: while ({ let __old = DATARMNET1dfbbc30a5; let __nv = (__old).wrapping_sub(1); DATARMNET1dfbbc30a5 = __nv; __old }) != 0 {
        if (((((*(DATARMNETf6f1ac8bbf))) as i32)) != ((((*(DATARMNET8faed3a82a))) as i32))) {
            return (((((*(DATARMNETf6f1ac8bbf))) as i32)).wrapping_sub((((*(DATARMNET8faed3a82a))) as i32)));
        }
        { let __old = DATARMNETf6f1ac8bbf; let __nv = (__old).wrapping_offset(1); DATARMNETf6f1ac8bbf = __nv; __old };
        { let __old = DATARMNET8faed3a82a; let __nv = (__old).wrapping_offset(1); DATARMNET8faed3a82a = __nv; __old };
        if (!(((*(DATARMNETf6f1ac8bbf))) != 0)) {
            break '__kf_loop_1;
        }
    }
    return (0 as i32);
}

