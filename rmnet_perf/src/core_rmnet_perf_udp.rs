// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_perf_udp
// Source: qcom/opensource/datarmnet-ext/perf/rmnet_perf_udp.c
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
    pub static mut DATARMNETa125272ee8: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
    pub static mut DATARMNET187c01aba9: [hlist_head; 16] = unsafe { { let mut __init: [hlist_head; 16] = core::mem::zeroed();
{ let mut __ri_1: usize = 0; while __ri_1 <= 15 {
__init[__ri_1].first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
__ri_1 += 1; } }
__init } };
    pub static mut DATARMNETe0c4a54a69: u32 = 0 as u32;
    pub static mut DATARMNET3ed0b852e9: DATARMNET451f84b309 = unsafe { core::mem::zeroed() };
    pub static mut DATARMNETf41987fea1: [u64; 4] = [0 as u64; 4];
    pub static __param_arr_rmnet_perf_udp_stat: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((4 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ullong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNETf41987fea1))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_rmnet_perf_udp_stat: [u8; 20] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 112u8, 101u8, 114u8, 102u8, 95u8, 117u8, 100u8, 112u8, 95u8, 115u8, 116u8, 97u8, 116u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_rmnet_perf_udp_stat: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_rmnet_perf_udp_stat))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_rmnet_perf_udp_stat))) as *const kparam_array);
__init } };
}
use __globals::DATARMNETa125272ee8;
use __globals::DATARMNET187c01aba9;
use __globals::DATARMNETe0c4a54a69;
use __globals::DATARMNET3ed0b852e9;
use __globals::DATARMNETf41987fea1;
use __globals::__param_arr_rmnet_perf_udp_stat;
use __globals::__param_str_rmnet_perf_udp_stat;
use __globals::__param_rmnet_perf_udp_stat;

// source line 44
unsafe extern "C" fn DATARMNET19b3edd6de(mut DATARMNET248f120dd5: u32) {
    if ((DATARMNET248f120dd5) < ((((4 as i32)) as u32))) {
        { let __lp = ((((((&raw mut (DATARMNETf41987fea1))) as *mut u64)).wrapping_offset((DATARMNET248f120dd5) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
    }
}

// source line 46
unsafe extern "C" fn DATARMNETa8d347a4e6(mut DATARMNET63b1a086d5: *mut DATARMNETac2887e8c4, mut DATARMNET763f2e5fac: u64) -> bool {
    let mut DATARMNETc2d5c71ce1: u64 = msecs_to_jiffies((((2000 as i32)) as u32));
    if ((((DATARMNET763f2e5fac).wrapping_sub((*(DATARMNET63b1a086d5)).DATARMNET763f2e5fac))) > (DATARMNETc2d5c71ce1)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 50
unsafe extern "C" fn DATARMNETfcb3ce7715(mut DATARMNET5d432e897f: *mut callback_head) {
    let mut DATARMNET63b1a086d5: *mut DATARMNETac2887e8c4 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETac2887e8c4);
    DATARMNET63b1a086d5 = { {
}
(((((((DATARMNET5d432e897f) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETac2887e8c4) };
    if (!(IS_ERR_OR_NULL((((*(DATARMNET63b1a086d5)).DATARMNETa3e9a18f1b) as *const core::ffi::c_void)))) {
        sock_put((*(DATARMNET63b1a086d5)).DATARMNETa3e9a18f1b);
    }
    kfree(((DATARMNET63b1a086d5) as *const core::ffi::c_void));
}

// source line 55
unsafe extern "C" fn DATARMNET18d263f0ec(mut DATARMNETe78ad140cc: bool) -> bool {
    let mut DATARMNET63b1a086d5: *mut DATARMNETac2887e8c4 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETac2887e8c4);
    let mut DATARMNET0386f6f82a: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut DATARMNET763f2e5fac: u64 = 0 as u64;
    let mut DATARMNET5c2fd31d7b: i32 = 0 as i32;
    DATARMNET763f2e5fac = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
    {
        { { let __v: i32 = (0 as i32); DATARMNET5c2fd31d7b = __v; __v }; { let __v: *mut DATARMNETac2887e8c4 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETac2887e8c4); DATARMNET63b1a086d5 = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET5c2fd31d7b; let __nv = (__old).wrapping_add(1); DATARMNET5c2fd31d7b = __nv; __old }; }
            if !(((((DATARMNET63b1a086d5) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETac2887e8c4)))) && (((((DATARMNET5c2fd31d7b) as u64)) < ((16 as u64)))))) { break '__kf_loop_1; }
            {
                DATARMNET63b1a086d5 = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNET187c01aba9))) as *mut hlist_head)).wrapping_offset((DATARMNET5c2fd31d7b) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETac2887e8c4) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETac2887e8c4) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut DATARMNETac2887e8c4 = { let mut ____ptr: *mut hlist_node = DATARMNET0386f6f82a;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETac2887e8c4) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETac2887e8c4) }) }; DATARMNET63b1a086d5 = __v; __v }; }
                    if !(((!(DATARMNET63b1a086d5).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    if ((*(DATARMNET63b1a086d5)).DATARMNET1717afebc7) != 0 {
                        continue '__kf_loop_2;
                    }
                    if (((((DATARMNETe78ad140cc) as i32)) != 0) || ((((DATARMNETa8d347a4e6(DATARMNET63b1a086d5, DATARMNET763f2e5fac)) as i32)) != 0)) {
                        (*(DATARMNET63b1a086d5)).DATARMNET1717afebc7 = (((1 as i32)) as u8);
                        hash_del_rcu((((&raw mut (*(DATARMNET63b1a086d5)).hash)) as *mut hlist_node));
                        call_rcu((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET28bfe9e6ad)) as *mut callback_head), Some(DATARMNETfcb3ce7715));
                        DATARMNET19b3edd6de((((2 as i32)) as u32));
                        { let __old = DATARMNETe0c4a54a69; let __nv = (__old).wrapping_sub(1); DATARMNETe0c4a54a69 = __nv; __old };
                    }
                }
            }
        }
    }
    return (!((!((DATARMNETe0c4a54a69) != 0))));
}

// source line 65
unsafe extern "C" fn DATARMNET47ed281d61(mut DATARMNET190b4452e8: *mut work_struct) {
    let mut DATARMNET3a3a7762bb: *mut DATARMNET451f84b309 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET451f84b309);
    let mut DATARMNETfb0677cc3c: u64 = 0 as u64;
    let mut DATARMNET6e1c466378: bool = false;
    DATARMNET3a3a7762bb = { {
}
(((((((to_delayed_work(DATARMNET190b4452e8)) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET451f84b309) };
    {
        {
            (1 as i32);
            DATARMNETfb0677cc3c = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (DATARMNETa125272ee8))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    DATARMNET6e1c466378 = DATARMNET18d263f0ec((*(DATARMNET3a3a7762bb)).DATARMNETcd94e0d3c7);
    if DATARMNET6e1c466378 {
        let mut DATARMNETf71ef1b8da: u64 = msecs_to_jiffies((((500 as i32)) as u32));
        schedule_delayed_work((((&raw mut (*(DATARMNET3a3a7762bb)).DATARMNET190b4452e8)) as *mut delayed_work), DATARMNETf71ef1b8da);
    }
    spin_unlock_irqrestore((((&raw mut (DATARMNETa125272ee8))) as *mut spinlock), DATARMNETfb0677cc3c);
}

// source line 74
unsafe extern "C" fn DATARMNET47899a016a(mut DATARMNETae0905b0b3: *mut DATARMNETee0c11924c, mut DATARMNETdb49f21565: *mut DATARMNETee0c11924c) -> bool {
    if (((((((((*(DATARMNETae0905b0b3)).DATARMNET0d956cc77a) as i32)) != ((((*(DATARMNETdb49f21565)).DATARMNET0d956cc77a) as i32)))) || ((((((*(DATARMNETae0905b0b3)).DATARMNET08e913477e) as i32)) != ((((*(DATARMNETdb49f21565)).DATARMNET08e913477e) as i32)))))) || ((((((*(DATARMNETae0905b0b3)).DATARMNETda7f7fa492) as i32)) != ((((*(DATARMNETdb49f21565)).DATARMNETda7f7fa492) as i32))))) {
        return ((0 as i32)) != 0;
    }
    if (((((*(DATARMNETae0905b0b3)).DATARMNET0d956cc77a) as i32)) == ((4 as i32))) {
        return (((((*(DATARMNETae0905b0b3)).DATARMNETdfe430c2d6) == ((*(DATARMNETdb49f21565)).DATARMNETdfe430c2d6))) && ((((*(DATARMNETae0905b0b3)).DATARMNET2cb607d686) == ((*(DATARMNETdb49f21565)).DATARMNET2cb607d686))));
    }
    return (((!((ipv6_addr_cmp(((((DATARMNETee0c11924c::__fld_ptr_DATARMNET815cbb4bf5(((DATARMNETae0905b0b3) as *mut DATARMNETee0c11924c))) as *mut in6_addr)) as *const in6_addr), ((((DATARMNETee0c11924c::__fld_ptr_DATARMNET815cbb4bf5(((DATARMNETdb49f21565) as *mut DATARMNETee0c11924c))) as *mut in6_addr)) as *const in6_addr))) != 0))) && ((!((ipv6_addr_cmp(((((DATARMNETee0c11924c::__fld_ptr_DATARMNETc3f31215b7(((DATARMNETae0905b0b3) as *mut DATARMNETee0c11924c))) as *mut in6_addr)) as *const in6_addr), ((((DATARMNETee0c11924c::__fld_ptr_DATARMNETc3f31215b7(((DATARMNETdb49f21565) as *mut DATARMNETee0c11924c))) as *mut in6_addr)) as *const in6_addr))) != 0))));
}

// source line 87
unsafe extern "C" fn DATARMNET7b1084dc09(mut DATARMNET3396919a68: *mut DATARMNETee0c11924c) -> *mut DATARMNETac2887e8c4 {
    let mut DATARMNET63b1a086d5: *mut DATARMNETac2887e8c4 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETac2887e8c4);
    DATARMNET63b1a086d5 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((96u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((96u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNETac2887e8c4);
    if (!(!(DATARMNET63b1a086d5).is_null())) {
        DATARMNET19b3edd6de((((1 as i32)) as u32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETac2887e8c4);
    }
    INIT_HLIST_NODE((((&raw mut (*(DATARMNET63b1a086d5)).hash)) as *mut hlist_node));
    memcpy((((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET54338da2ff)) as *mut DATARMNETee0c11924c)) as *mut core::ffi::c_void), ((DATARMNET3396919a68) as *const core::ffi::c_void), (40u64));
    (*(DATARMNET63b1a086d5)).DATARMNET763f2e5fac = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
    hlist_add_head_rcu((((&raw mut (*(DATARMNET63b1a086d5)).hash)) as *mut hlist_node), (((((((&raw mut (DATARMNET187c01aba9))) as *mut hlist_head)).wrapping_offset((hash_32(DATARMNETee0c11924c::__fld_get_DATARMNET556bcfcf8f(((DATARMNET3396919a68) as *const DATARMNETee0c11924c)), (((4 as i32)) as u32))) as isize))) as *mut hlist_head));
    DATARMNET19b3edd6de((0 as u32));
    if (!((DATARMNETe0c4a54a69) != 0)) {
        let mut DATARMNETf71ef1b8da: u64 = msecs_to_jiffies((((500 as i32)) as u32));
        schedule_delayed_work((((&raw mut (DATARMNET3ed0b852e9).DATARMNET190b4452e8)) as *mut delayed_work), DATARMNETf71ef1b8da);
    }
    { let __old = DATARMNETe0c4a54a69; let __nv = (__old).wrapping_add(1); DATARMNETe0c4a54a69 = __nv; __old };
    return DATARMNET63b1a086d5;
}

// source line 99
unsafe extern "C" fn DATARMNET270a2369fc(mut DATARMNET3396919a68: *mut DATARMNETee0c11924c) -> *mut DATARMNETac2887e8c4 {
    let mut DATARMNET63b1a086d5: *mut DATARMNETac2887e8c4 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETac2887e8c4);
    let mut DATARMNETfb0677cc3c: u64 = 0 as u64;
    let mut ____ptr: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut __UNIQUE_ID_rcu_970: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut ____ptr__1: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut __UNIQUE_ID_rcu_972: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    '__lbl_DATARMNETbf4095f79e: {
        {
            {
                (1 as i32);
                DATARMNETfb0677cc3c = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (DATARMNETa125272ee8))) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        {
            { {  }; { let __v: *mut DATARMNETac2887e8c4 = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_970: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((((((&raw mut (DATARMNET187c01aba9))) as *mut hlist_head)).wrapping_offset((hash_32(DATARMNETee0c11924c::__fld_get_DATARMNET556bcfcf8f(((DATARMNET3396919a68) as *const DATARMNETee0c11924c)), (((4 as i32)) as u32))) as isize))) as *mut hlist_head))).first)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_970 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETac2887e8c4) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETac2887e8c4) }) }; DATARMNET63b1a086d5 = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNETac2887e8c4 = { let mut ____ptr__1: *mut hlist_node = { let mut __UNIQUE_ID_rcu_972: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((&raw mut (*(DATARMNET63b1a086d5)).hash)) as *mut hlist_node))).next)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_972 };
(if !(____ptr__1).is_null() { { {
}
(((((((____ptr__1) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETac2887e8c4) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETac2887e8c4) }) }; DATARMNET63b1a086d5 = __v; __v }; }
                if !(!(DATARMNET63b1a086d5).is_null()) { break '__kf_loop_1; }
                if ((*(DATARMNET63b1a086d5)).DATARMNET1717afebc7) != 0 {
                    continue '__kf_loop_1;
                }
                if DATARMNET47899a016a((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET54338da2ff)) as *mut DATARMNETee0c11924c), DATARMNET3396919a68) {
                    break '__lbl_DATARMNETbf4095f79e;
                }
            }
        }
        DATARMNET63b1a086d5 = DATARMNET7b1084dc09(DATARMNET3396919a68);
    } // label: DATARMNETbf4095f79e
    spin_unlock_irqrestore((((&raw mut (DATARMNETa125272ee8))) as *mut spinlock), DATARMNETfb0677cc3c);
    return DATARMNET63b1a086d5;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETac2887e8c4)
}

// source line 109
unsafe extern "C" fn DATARMNETa9a99daddb(mut DATARMNET3396919a68: *mut DATARMNETee0c11924c, mut DATARMNET543491eb0f: *mut sk_buff) -> *mut sock {
    let mut DATARMNET370b0f4269: *mut sock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sock);
    if (((((*(DATARMNET3396919a68)).DATARMNET0d956cc77a) as i32)) == ((4 as i32))) {
        DATARMNET370b0f4269 = __udp4_lib_lookup(((dev_net((((*(DATARMNET543491eb0f)).dev) as *const net_device))) as *const net), (*(DATARMNET3396919a68)).DATARMNETdfe430c2d6, (*(DATARMNET3396919a68)).DATARMNET08e913477e, (*(DATARMNET3396919a68)).DATARMNET2cb607d686, (*(DATARMNET3396919a68)).DATARMNETda7f7fa492, inet_iif(((DATARMNET543491eb0f) as *const sk_buff)), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
    } else {
        DATARMNET370b0f4269 = __udp6_lib_lookup(((dev_net((((*(DATARMNET543491eb0f)).dev) as *const net_device))) as *const net), ((((DATARMNETee0c11924c::__fld_ptr_DATARMNET815cbb4bf5(((DATARMNET3396919a68) as *mut DATARMNETee0c11924c))) as *mut in6_addr)) as *const in6_addr), (*(DATARMNET3396919a68)).DATARMNET08e913477e, ((((DATARMNETee0c11924c::__fld_ptr_DATARMNETc3f31215b7(((DATARMNET3396919a68) as *mut DATARMNETee0c11924c))) as *mut in6_addr)) as *const in6_addr), (*(DATARMNET3396919a68)).DATARMNETda7f7fa492, inet6_iif(((DATARMNET543491eb0f) as *const sk_buff)), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
    }
    if ((!(DATARMNET370b0f4269).is_null()) && ((!(refcount_inc_not_zero((((&raw mut ((*(DATARMNET370b0f4269)).__sk_common).skc_refcnt)) as *mut refcount_struct)))))) {
        DATARMNET370b0f4269 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sock);
    }
    return DATARMNET370b0f4269;
}

// source line 123
unsafe extern "C" fn DATARMNET991df48508(mut DATARMNET63b1a086d5: *mut DATARMNETac2887e8c4, mut DATARMNET543491eb0f: *mut sk_buff) {
    let mut DATARMNET1ec4882bf7: *mut rmnet_skb_cb = (((((&raw mut (*(DATARMNET543491eb0f)).cb)) as *mut u8)) as *mut rmnet_skb_cb);
    (*(DATARMNET63b1a086d5)).DATARMNET763f2e5fac = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
    if __kforge_is_err((((*(DATARMNET63b1a086d5)).DATARMNETa3e9a18f1b) as *const core::ffi::c_void)) {
        (*(DATARMNET1ec4882bf7)).tethered = ((1 as i32)) != 0;
        return;
    }
    if (!(!((*(DATARMNET63b1a086d5)).DATARMNETa3e9a18f1b).is_null())) {
        (*(DATARMNET63b1a086d5)).DATARMNETa3e9a18f1b = DATARMNETa9a99daddb((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET54338da2ff)) as *mut DATARMNETee0c11924c), DATARMNET543491eb0f);
        if (!(!((*(DATARMNET63b1a086d5)).DATARMNETa3e9a18f1b).is_null())) {
            DATARMNET19b3edd6de((((3 as i32)) as u32));
            (*(DATARMNET63b1a086d5)).DATARMNETa3e9a18f1b = ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sock);
            (*(DATARMNET1ec4882bf7)).tethered = ((1 as i32)) != 0;
            return;
        }
    }
}

// source line 133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET2a6d02a6a5(mut DATARMNET543491eb0f: *mut sk_buff) {
    let mut DATARMNET3396919a68: DATARMNETee0c11924c = core::mem::zeroed::<DATARMNETee0c11924c>();
    let mut DATARMNET63b1a086d5: *mut DATARMNETac2887e8c4 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETac2887e8c4);
    let mut DATARMNETa1abb4897c: *mut udphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut udphdr);
    if (((!(skb_transport_header_was_set(((DATARMNET543491eb0f) as *const sk_buff))))) || (((((sk_buff::__bf_get_ip_summed(((DATARMNET543491eb0f) as *const sk_buff))) as i32)) == ((0 as i32))))) {
        return;
    }
    DATARMNETa1abb4897c = udp_hdr(((DATARMNET543491eb0f) as *const sk_buff));
    (DATARMNET3396919a68).DATARMNET08e913477e = (*(DATARMNETa1abb4897c)).source;
    (DATARMNET3396919a68).DATARMNETda7f7fa492 = (*(DATARMNETa1abb4897c)).dest;
    if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
        let mut DATARMNET86f1f2cdc9: *mut iphdr = ip_hdr(((DATARMNET543491eb0f) as *const sk_buff));
        (DATARMNET3396919a68).DATARMNETdfe430c2d6 = (*(DATARMNET86f1f2cdc9)).saddr;
        (DATARMNET3396919a68).DATARMNET2cb607d686 = (*(DATARMNET86f1f2cdc9)).daddr;
        (DATARMNET3396919a68).DATARMNET0d956cc77a = (((4 as i32)) as u8);
    } else {
        let mut DATARMNETbf55123e5b: *mut ipv6hdr = ipv6_hdr(((DATARMNET543491eb0f) as *const sk_buff));
        memcpy(((((DATARMNETee0c11924c::__fld_ptr_DATARMNET815cbb4bf5((((&raw mut (DATARMNET3396919a68))) as *mut DATARMNETee0c11924c))) as *mut in6_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNETbf55123e5b)).saddr)) as *mut in6_addr)) as *const core::ffi::c_void), (16u64));
        memcpy(((((DATARMNETee0c11924c::__fld_ptr_DATARMNETc3f31215b7((((&raw mut (DATARMNET3396919a68))) as *mut DATARMNETee0c11924c))) as *mut in6_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNETbf55123e5b)).daddr)) as *mut in6_addr)) as *const core::ffi::c_void), (16u64));
        (DATARMNET3396919a68).DATARMNET0d956cc77a = (((6 as i32)) as u8);
    }
    rcu_read_lock();
    DATARMNET63b1a086d5 = DATARMNET270a2369fc((((&raw mut (DATARMNET3396919a68))) as *mut DATARMNETee0c11924c));
    if !(DATARMNET63b1a086d5).is_null() {
        if core::hint::likely((!(DATARMNETa8d347a4e6(DATARMNET63b1a086d5, core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64))))) {
            DATARMNET991df48508(DATARMNET63b1a086d5, DATARMNET543491eb0f);
        }
    }
    rcu_read_unlock();
}

// source line 152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET5ecc30669c(mut DATARMNET543491eb0f: *mut sk_buff) {
    let mut DATARMNET3396919a68: DATARMNETee0c11924c = core::mem::zeroed::<DATARMNETee0c11924c>();
    let mut DATARMNET63b1a086d5: *mut DATARMNETac2887e8c4 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETac2887e8c4);
    let mut DATARMNETa1abb4897c: *mut udphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut udphdr);
    if (!(skb_transport_header_was_set(((DATARMNET543491eb0f) as *const sk_buff)))) {
        return;
    }
    DATARMNETa1abb4897c = udp_hdr(((DATARMNET543491eb0f) as *const sk_buff));
    (DATARMNET3396919a68).DATARMNET08e913477e = (*(DATARMNETa1abb4897c)).dest;
    (DATARMNET3396919a68).DATARMNETda7f7fa492 = (*(DATARMNETa1abb4897c)).source;
    if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
        let mut DATARMNET86f1f2cdc9: *mut iphdr = ip_hdr(((DATARMNET543491eb0f) as *const sk_buff));
        (DATARMNET3396919a68).DATARMNETdfe430c2d6 = (*(DATARMNET86f1f2cdc9)).daddr;
        (DATARMNET3396919a68).DATARMNET2cb607d686 = (*(DATARMNET86f1f2cdc9)).saddr;
        (DATARMNET3396919a68).DATARMNET0d956cc77a = (((4 as i32)) as u8);
    } else {
        let mut DATARMNETbf55123e5b: *mut ipv6hdr = ipv6_hdr(((DATARMNET543491eb0f) as *const sk_buff));
        memcpy(((((DATARMNETee0c11924c::__fld_ptr_DATARMNET815cbb4bf5((((&raw mut (DATARMNET3396919a68))) as *mut DATARMNETee0c11924c))) as *mut in6_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNETbf55123e5b)).daddr)) as *mut in6_addr)) as *const core::ffi::c_void), (16u64));
        memcpy(((((DATARMNETee0c11924c::__fld_ptr_DATARMNETc3f31215b7((((&raw mut (DATARMNET3396919a68))) as *mut DATARMNETee0c11924c))) as *mut in6_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNETbf55123e5b)).saddr)) as *mut in6_addr)) as *const core::ffi::c_void), (16u64));
        (DATARMNET3396919a68).DATARMNET0d956cc77a = (((6 as i32)) as u8);
    }
    rcu_read_lock();
    DATARMNET63b1a086d5 = DATARMNET270a2369fc((((&raw mut (DATARMNET3396919a68))) as *mut DATARMNETee0c11924c));
    if !(DATARMNET63b1a086d5).is_null() {
        if core::hint::likely((!(DATARMNETa8d347a4e6(DATARMNET63b1a086d5, core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64))))) {
            DATARMNET991df48508(DATARMNET63b1a086d5, DATARMNET543491eb0f);
        }
    }
    rcu_read_unlock();
}

// source line 170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETe80a33d544() -> i32 {
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut (DATARMNET3ed0b852e9).DATARMNET190b4452e8)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut (DATARMNET3ed0b852e9).DATARMNET190b4452e8)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (DATARMNET3ed0b852e9).DATARMNET190b4452e8)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (DATARMNET3ed0b852e9).DATARMNET190b4452e8)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(DATARMNET47ed281d61);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut (DATARMNET3ed0b852e9).DATARMNET190b4452e8)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    return (0 as i32);
}

// source line 172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET4b5170a1ef() {
    cancel_delayed_work_sync((((&raw mut (DATARMNET3ed0b852e9).DATARMNET190b4452e8)) as *mut delayed_work));
    (DATARMNET3ed0b852e9).DATARMNETcd94e0d3c7 = ((1 as i32)) != 0;
    schedule_delayed_work((((&raw mut (DATARMNET3ed0b852e9).DATARMNET190b4452e8)) as *mut delayed_work), (0 as u64));
    cancel_delayed_work_sync((((&raw mut (DATARMNET3ed0b852e9).DATARMNET190b4452e8)) as *mut delayed_work));
}

