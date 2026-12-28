// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_perf_tcp
// Source: qcom/opensource/datarmnet-ext/perf/rmnet_perf_tcp.c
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
    pub static mut DATARMNET8e3721c47d: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
    pub static mut DATARMNET1fd012f255: [hlist_head; 16] = unsafe { { let mut __init: [hlist_head; 16] = core::mem::zeroed();
{ let mut __ri_1: usize = 0; while __ri_1 <= 15 {
__init[__ri_1].first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
__ri_1 += 1; } }
__init } };
    pub static mut DATARMNET1c62a8e2c9: u32 = 0 as u32;
    pub static mut DATARMNETac6535da80: DATARMNET74cfea3d20 = unsafe { core::mem::zeroed() };
    pub static mut DATARMNET84337b8855: u32 = (((100 as i32)) as u32);
    pub static __param_str_rmnet_perf_tcp_knob0: [u8; 21] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 112u8, 101u8, 114u8, 102u8, 95u8, 116u8, 99u8, 112u8, 95u8, 107u8, 110u8, 111u8, 98u8, 48u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_rmnet_perf_tcp_knob0: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_rmnet_perf_tcp_knob0))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNET84337b8855))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    pub static mut DATARMNETeb09e391b5: [u64; 6] = [0 as u64; 6];
    pub static __param_arr_rmnet_perf_tcp_stat: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((6 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ullong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNETeb09e391b5))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_rmnet_perf_tcp_stat: [u8; 20] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 112u8, 101u8, 114u8, 102u8, 95u8, 116u8, 99u8, 112u8, 95u8, 115u8, 116u8, 97u8, 116u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_rmnet_perf_tcp_stat: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_rmnet_perf_tcp_stat))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_rmnet_perf_tcp_stat))) as *const kparam_array);
__init } };
}
use __globals::DATARMNET8e3721c47d;
use __globals::DATARMNET1fd012f255;
use __globals::DATARMNET1c62a8e2c9;
use __globals::DATARMNETac6535da80;
use __globals::DATARMNET84337b8855;
use __globals::__param_str_rmnet_perf_tcp_knob0;
use __globals::__param_rmnet_perf_tcp_knob0;
use __globals::DATARMNETeb09e391b5;
use __globals::__param_arr_rmnet_perf_tcp_stat;
use __globals::__param_str_rmnet_perf_tcp_stat;
use __globals::__param_rmnet_perf_tcp_stat;

// source line 49
unsafe extern "C" fn DATARMNET32b91c8ae6(mut DATARMNET248f120dd5: u32) {
    if ((DATARMNET248f120dd5) < ((((6 as i32)) as u32))) {
        { let __lp = ((((((&raw mut (DATARMNETeb09e391b5))) as *mut u64)).wrapping_offset((DATARMNET248f120dd5) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
    }
}

// source line 51
unsafe extern "C" fn DATARMNETd92eab34a9(mut DATARMNET63b1a086d5: *mut DATARMNETddbc1e5435, mut DATARMNET763f2e5fac: u64) -> bool {
    let mut DATARMNETc2d5c71ce1: u64 = msecs_to_jiffies((((2000 as i32)) as u32));
    if ((((DATARMNET763f2e5fac).wrapping_sub((*(DATARMNET63b1a086d5)).DATARMNET763f2e5fac))) > (DATARMNETc2d5c71ce1)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 55
unsafe extern "C" fn DATARMNET776e08992c(mut DATARMNET5d432e897f: *mut callback_head) {
    let mut DATARMNET63b1a086d5: *mut DATARMNETddbc1e5435 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETddbc1e5435);
    DATARMNET63b1a086d5 = { {
}
(((((((DATARMNET5d432e897f) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETddbc1e5435) };
    kfree(((DATARMNET63b1a086d5) as *const core::ffi::c_void));
}

// source line 59
unsafe extern "C" fn DATARMNETb8167597bc(mut DATARMNETe78ad140cc: bool) -> bool {
    let mut DATARMNET63b1a086d5: *mut DATARMNETddbc1e5435 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETddbc1e5435);
    let mut DATARMNET0386f6f82a: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut DATARMNET763f2e5fac: u64 = 0 as u64;
    let mut DATARMNET5c2fd31d7b: i32 = 0 as i32;
    DATARMNET763f2e5fac = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
    {
        { { let __v: i32 = (0 as i32); DATARMNET5c2fd31d7b = __v; __v }; { let __v: *mut DATARMNETddbc1e5435 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETddbc1e5435); DATARMNET63b1a086d5 = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET5c2fd31d7b; let __nv = (__old).wrapping_add(1); DATARMNET5c2fd31d7b = __nv; __old }; }
            if !(((((DATARMNET63b1a086d5) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETddbc1e5435)))) && (((((DATARMNET5c2fd31d7b) as u64)) < ((16 as u64)))))) { break '__kf_loop_1; }
            {
                DATARMNET63b1a086d5 = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNET1fd012f255))) as *mut hlist_head)).wrapping_offset((DATARMNET5c2fd31d7b) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETddbc1e5435) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETddbc1e5435) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut DATARMNETddbc1e5435 = { let mut ____ptr: *mut hlist_node = DATARMNET0386f6f82a;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETddbc1e5435) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETddbc1e5435) }) }; DATARMNET63b1a086d5 = __v; __v }; }
                    if !(((!(DATARMNET63b1a086d5).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    if ((*(DATARMNET63b1a086d5)).DATARMNET1717afebc7) != 0 {
                        continue '__kf_loop_2;
                    }
                    if (((((DATARMNETe78ad140cc) as i32)) != 0) || ((((DATARMNETd92eab34a9(DATARMNET63b1a086d5, DATARMNET763f2e5fac)) as i32)) != 0)) {
                        (*(DATARMNET63b1a086d5)).DATARMNET1717afebc7 = (((1 as i32)) as u8);
                        hash_del_rcu((((&raw mut (*(DATARMNET63b1a086d5)).hash)) as *mut hlist_node));
                        call_rcu((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET28bfe9e6ad)) as *mut callback_head), Some(DATARMNET776e08992c));
                        DATARMNET32b91c8ae6((((2 as i32)) as u32));
                        { let __old = DATARMNET1c62a8e2c9; let __nv = (__old).wrapping_sub(1); DATARMNET1c62a8e2c9 = __nv; __old };
                    }
                }
            }
        }
    }
    return (!((!((DATARMNET1c62a8e2c9) != 0))));
}

// source line 69
unsafe extern "C" fn DATARMNETfec9085d8e(mut DATARMNET190b4452e8: *mut work_struct) {
    let mut DATARMNET9dd153bdf2: *mut DATARMNET74cfea3d20 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET74cfea3d20);
    let mut DATARMNETfb0677cc3c: u64 = 0 as u64;
    let mut DATARMNET6e1c466378: bool = false;
    DATARMNET9dd153bdf2 = { {
}
(((((((to_delayed_work(DATARMNET190b4452e8)) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET74cfea3d20) };
    {
        {
            (1 as i32);
            DATARMNETfb0677cc3c = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (DATARMNET8e3721c47d))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    DATARMNET6e1c466378 = DATARMNETb8167597bc((*(DATARMNET9dd153bdf2)).DATARMNETcd94e0d3c7);
    if DATARMNET6e1c466378 {
        let mut DATARMNETf71ef1b8da: u64 = msecs_to_jiffies((((500 as i32)) as u32));
        schedule_delayed_work((((&raw mut (*(DATARMNET9dd153bdf2)).DATARMNET190b4452e8)) as *mut delayed_work), DATARMNETf71ef1b8da);
    }
    spin_unlock_irqrestore((((&raw mut (DATARMNET8e3721c47d))) as *mut spinlock), DATARMNETfb0677cc3c);
}

// source line 78
unsafe extern "C" fn DATARMNET2f1039220d(mut DATARMNETae0905b0b3: *mut DATARMNET4b40fe9cd4, mut DATARMNETdb49f21565: *mut DATARMNET4b40fe9cd4) -> bool {
    if (((((((((*(DATARMNETae0905b0b3)).DATARMNET0d956cc77a) as i32)) != ((((*(DATARMNETdb49f21565)).DATARMNET0d956cc77a) as i32)))) || ((((((*(DATARMNETae0905b0b3)).DATARMNET08e913477e) as i32)) != ((((*(DATARMNETdb49f21565)).DATARMNET08e913477e) as i32)))))) || ((((((*(DATARMNETae0905b0b3)).DATARMNETda7f7fa492) as i32)) != ((((*(DATARMNETdb49f21565)).DATARMNETda7f7fa492) as i32))))) {
        return ((0 as i32)) != 0;
    }
    if (((((*(DATARMNETae0905b0b3)).DATARMNET0d956cc77a) as i32)) == ((4 as i32))) {
        return (((((*(DATARMNETae0905b0b3)).DATARMNETdfe430c2d6) == ((*(DATARMNETdb49f21565)).DATARMNETdfe430c2d6))) && ((((*(DATARMNETae0905b0b3)).DATARMNET2cb607d686) == ((*(DATARMNETdb49f21565)).DATARMNET2cb607d686))));
    }
    return (((!((ipv6_addr_cmp(((((DATARMNET4b40fe9cd4::__fld_ptr_DATARMNET815cbb4bf5(((DATARMNETae0905b0b3) as *mut DATARMNET4b40fe9cd4))) as *mut in6_addr)) as *const in6_addr), ((((DATARMNET4b40fe9cd4::__fld_ptr_DATARMNET815cbb4bf5(((DATARMNETdb49f21565) as *mut DATARMNET4b40fe9cd4))) as *mut in6_addr)) as *const in6_addr))) != 0))) && ((!((ipv6_addr_cmp(((((DATARMNET4b40fe9cd4::__fld_ptr_DATARMNETc3f31215b7(((DATARMNETae0905b0b3) as *mut DATARMNET4b40fe9cd4))) as *mut in6_addr)) as *const in6_addr), ((((DATARMNET4b40fe9cd4::__fld_ptr_DATARMNETc3f31215b7(((DATARMNETdb49f21565) as *mut DATARMNET4b40fe9cd4))) as *mut in6_addr)) as *const in6_addr))) != 0))));
}

// source line 91
unsafe extern "C" fn DATARMNETba919c78e5(mut DATARMNET3396919a68: *mut DATARMNET4b40fe9cd4) -> *mut DATARMNETddbc1e5435 {
    let mut DATARMNET63b1a086d5: *mut DATARMNETddbc1e5435 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETddbc1e5435);
    if ((DATARMNET1c62a8e2c9) >= (DATARMNET84337b8855)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETddbc1e5435);
    }
    DATARMNET63b1a086d5 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((104u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((104u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNETddbc1e5435);
    if (!(!(DATARMNET63b1a086d5).is_null())) {
        DATARMNET32b91c8ae6((((1 as i32)) as u32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETddbc1e5435);
    }
    INIT_HLIST_NODE((((&raw mut (*(DATARMNET63b1a086d5)).hash)) as *mut hlist_node));
    memcpy((((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET54338da2ff)) as *mut DATARMNET4b40fe9cd4)) as *mut core::ffi::c_void), ((DATARMNET3396919a68) as *const core::ffi::c_void), (40u64));
    (*(DATARMNET63b1a086d5)).DATARMNET9a57846b4e = (((192000 as i32)) as u32);
    (*(DATARMNET63b1a086d5)).DATARMNET763f2e5fac = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
    hlist_add_head_rcu((((&raw mut (*(DATARMNET63b1a086d5)).hash)) as *mut hlist_node), (((((((&raw mut (DATARMNET1fd012f255))) as *mut hlist_head)).wrapping_offset((hash_32(DATARMNET4b40fe9cd4::__fld_get_DATARMNET556bcfcf8f(((DATARMNET3396919a68) as *const DATARMNET4b40fe9cd4)), (((4 as i32)) as u32))) as isize))) as *mut hlist_head));
    DATARMNET32b91c8ae6((0 as u32));
    if (!((DATARMNET1c62a8e2c9) != 0)) {
        let mut DATARMNETf71ef1b8da: u64 = msecs_to_jiffies((((500 as i32)) as u32));
        schedule_delayed_work((((&raw mut (DATARMNETac6535da80).DATARMNET190b4452e8)) as *mut delayed_work), DATARMNETf71ef1b8da);
    }
    { let __old = DATARMNET1c62a8e2c9; let __nv = (__old).wrapping_add(1); DATARMNET1c62a8e2c9 = __nv; __old };
    return DATARMNET63b1a086d5;
}

// source line 105
unsafe extern "C" fn DATARMNET11a5f0fd38(mut DATARMNET63b1a086d5: *mut DATARMNETddbc1e5435, mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNETd147c14c0e: bool) {
    let mut DATARMNET668416551c: *mut tcphdr = tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff));
    let mut DATARMNET1ec4882bf7: *mut rmnet_skb_cb = (((((&raw mut (*(DATARMNET543491eb0f)).cb)) as *mut u8)) as *mut rmnet_skb_cb);
    (*(DATARMNET63b1a086d5)).DATARMNET9c389f3b86 = (*(DATARMNET543491eb0f)).hash;
    if DATARMNETd147c14c0e {
        let mut DATARMNET9076d335ab: u32 = __fswab32((*(DATARMNET668416551c)).ack_seq);
        {
            {
                {
                }
            }
            {
                core::ptr::write_volatile(((((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET9076d335ab)) as *mut u32)) as *mut u32)) as *mut u32, DATARMNET9076d335ab);
            }
        }
        {
            {
                {
                }
            }
            {
                core::ptr::write_volatile(((((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETfef3675ce7)) as *mut u32)) as *mut u32)) as *mut u32, DATARMNET9076d335ab);
            }
        }
    } else {
        let mut DATARMNETfef3675ce7: u32 = __fswab32((*(DATARMNET668416551c)).seq);
        {
            {
                {
                }
            }
            {
                core::ptr::write_volatile(((((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETfef3675ce7)) as *mut u32)) as *mut u32)) as *mut u32, DATARMNETfef3675ce7);
            }
        }
        {
            {
                {
                }
            }
            {
                core::ptr::write_volatile(((((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET9076d335ab)) as *mut u32)) as *mut u32)) as *mut u32, ((DATARMNETfef3675ce7).wrapping_sub((((1 as i32)) as u32))));
            }
        }
        (*(DATARMNET1ec4882bf7)).bif = (0 as u32);
        (*(DATARMNET1ec4882bf7)).ack_thresh = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET9a57846b4e)) as *mut u32)) as *const u32)) as *const u32) };
    }
}

// source line 118
unsafe extern "C" fn DATARMNET9f0aaf07cc(mut DATARMNET3396919a68: *mut DATARMNET4b40fe9cd4, mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNETd147c14c0e: bool) -> *mut DATARMNETddbc1e5435 {
    let mut DATARMNET63b1a086d5: *mut DATARMNETddbc1e5435 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETddbc1e5435);
    let mut DATARMNETfb0677cc3c: u64 = 0 as u64;
    {
        {
            (1 as i32);
            DATARMNETfb0677cc3c = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (DATARMNET8e3721c47d))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        { {  }; { let __v: *mut DATARMNETddbc1e5435 = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1156: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((((((&raw mut (DATARMNET1fd012f255))) as *mut hlist_head)).wrapping_offset((hash_32(DATARMNET4b40fe9cd4::__fld_get_DATARMNET556bcfcf8f(((DATARMNET3396919a68) as *const DATARMNET4b40fe9cd4)), (((4 as i32)) as u32))) as isize))) as *mut hlist_head))).first)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1156 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETddbc1e5435) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETddbc1e5435) }) }; DATARMNET63b1a086d5 = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNETddbc1e5435 = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1158: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((&raw mut (*(DATARMNET63b1a086d5)).hash)) as *mut hlist_node))).next)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1158 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETddbc1e5435) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETddbc1e5435) }) }; DATARMNET63b1a086d5 = __v; __v }; }
            if !(!(DATARMNET63b1a086d5).is_null()) { break '__kf_loop_1; }
            if ((*(DATARMNET63b1a086d5)).DATARMNET1717afebc7) != 0 {
                continue '__kf_loop_1;
            }
            if DATARMNET2f1039220d((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET54338da2ff)) as *mut DATARMNET4b40fe9cd4), DATARMNET3396919a68) {
                spin_unlock_irqrestore((((&raw mut (DATARMNET8e3721c47d))) as *mut spinlock), DATARMNETfb0677cc3c);
                return DATARMNET63b1a086d5;
            }
        }
    }
    DATARMNET63b1a086d5 = DATARMNETba919c78e5(DATARMNET3396919a68);
    spin_unlock_irqrestore((((&raw mut (DATARMNET8e3721c47d))) as *mut spinlock), DATARMNETfb0677cc3c);
    if !(DATARMNET63b1a086d5).is_null() {
        DATARMNET11a5f0fd38(DATARMNET63b1a086d5, DATARMNET543491eb0f, DATARMNETd147c14c0e);
    }
    return DATARMNET63b1a086d5;
}

// source line 131
unsafe extern "C" fn DATARMNETc0b5d624ae(mut DATARMNET3396919a68: *mut DATARMNET4b40fe9cd4, mut DATARMNETc96400be1e: *mut net_device) -> *mut sock {
    let mut net: *mut net = dev_net(((DATARMNETc96400be1e) as *const net_device));
    if (((((*(DATARMNET3396919a68)).DATARMNET0d956cc77a) as i32)) == ((4 as i32))) {
        return inet_lookup_established(net, (*(DATARMNET3396919a68)).DATARMNETdfe430c2d6, (*(DATARMNET3396919a68)).DATARMNET08e913477e, (*(DATARMNET3396919a68)).DATARMNET2cb607d686, (*(DATARMNET3396919a68)).DATARMNETda7f7fa492, (*(DATARMNETc96400be1e)).ifindex);
    }
    return __inet6_lookup_established(((net) as *const net), ((((DATARMNET4b40fe9cd4::__fld_ptr_DATARMNET815cbb4bf5(((DATARMNET3396919a68) as *mut DATARMNET4b40fe9cd4))) as *mut in6_addr)) as *const in6_addr), (*(DATARMNET3396919a68)).DATARMNET08e913477e, ((((DATARMNET4b40fe9cd4::__fld_ptr_DATARMNETc3f31215b7(((DATARMNET3396919a68) as *mut DATARMNET4b40fe9cd4))) as *mut in6_addr)) as *const in6_addr), ((((__fswab16((*(DATARMNET3396919a68)).DATARMNETda7f7fa492)) as i32)) as u16), (*(DATARMNETc96400be1e)).ifindex, (0 as i32));
}

// source line 140
unsafe extern "C" fn DATARMNET31a7673e56(mut DATARMNET63b1a086d5: *mut DATARMNETddbc1e5435, mut DATARMNET543491eb0f: *mut sk_buff) {
    let mut sk: *mut sock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sock);
    if !((*(DATARMNET543491eb0f)).sk).is_null() {
        sk = (*(DATARMNET543491eb0f)).sk;
        if sk_fullsock(((sk) as *const sock)) {
            if ((((((((((core::ptr::read_volatile(((&raw mut ((*(sk)).__sk_common).skc_state)) as *const u8)) as i32)) == ((1 as i32)))) && ((!(sock_flag(((sk) as *const sock), (0 as u32))))))) && ((!(sk_unhashed(((sk) as *const sock))))))) && ((((((*(sk)).sk_shutdown) as i32)) != ((3 as i32))))) {
                { let __lp = ((&raw mut ((*({ {
}
(((((((sk) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut inet_connection_sock) })).icsk_ack).pending)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u8))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETb8fc35ed64)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                DATARMNET32b91c8ae6((((5 as i32)) as u32));
            }
        }
        return;
    }
    sk = DATARMNETc0b5d624ae((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET54338da2ff)) as *mut DATARMNET4b40fe9cd4), (*(DATARMNET543491eb0f)).dev);
    if (!(!(sk).is_null())) {
        let mut DATARMNET1ec4882bf7: *mut rmnet_skb_cb = (((((&raw mut (*(DATARMNET543491eb0f)).cb)) as *mut u8)) as *mut rmnet_skb_cb);
        DATARMNET32b91c8ae6((((3 as i32)) as u32));
        (*(DATARMNET63b1a086d5)).DATARMNET55056146f6 = ((1 as i32)) != 0;
        (*(DATARMNET1ec4882bf7)).tethered = ((1 as i32)) != 0;
        return;
    }
    if sk_fullsock(((sk) as *const sock)) {
        spin_lock((((&raw mut ((*(sk)).sk_lock).slock)) as *mut spinlock));
        if ((((((((((core::ptr::read_volatile(((&raw mut ((*(sk)).__sk_common).skc_state)) as *const u8)) as i32)) == ((1 as i32)))) && ((!(sock_flag(((sk) as *const sock), (0 as u32))))))) && ((!(sk_unhashed(((sk) as *const sock))))))) && ((((((*(sk)).sk_shutdown) as i32)) != ((3 as i32))))) {
            { let __lp = ((&raw mut ((*({ {
}
(((((((sk) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut inet_connection_sock) })).icsk_ack).pending)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u8))); *__lp = __nv; __nv };
            inet_csk_schedule_ack(sk);
            { let __lp = ((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETb8fc35ed64)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            DATARMNET32b91c8ae6((((4 as i32)) as u32));
        }
        spin_unlock((((&raw mut ((*(sk)).sk_lock).slock)) as *mut spinlock));
    }
    sock_gen_put(sk);
}

// source line 155
unsafe extern "C" fn DATARMNET62fb576113(mut DATARMNET543491eb0f: *mut sk_buff) -> u32 {
    let mut DATARMNET668416551c: *mut tcphdr = tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff));
    return (((((((((*(DATARMNET543491eb0f)).len) as i64)).wrapping_sub(((((((((DATARMNET668416551c) as *mut u8)) as usize as isize).wrapping_sub(((*(DATARMNET543491eb0f)).data) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)))).wrapping_sub(((((((tcphdr::__bf_get_doff(((DATARMNET668416551c) as *const tcphdr))) as i32)).wrapping_mul((4 as i32)))) as i64)))) as u32);
}

// source line 158
unsafe extern "C" fn DATARMNET55fda9e01e(mut DATARMNET63b1a086d5: *mut DATARMNETddbc1e5435, mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNETd147c14c0e: bool) {
    let mut DATARMNET668416551c: *mut tcphdr = tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff));
    let mut DATARMNET26945497d8: u32 = __fswab32((*(DATARMNET668416551c)).seq);
    let mut DATARMNETb1b0ee1b2d: u32 = __fswab32((*(DATARMNET668416551c)).ack_seq);
    let mut DATARMNETb6ff6d25f8: u32 = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETfef3675ce7)) as *mut u32)) as *const u32)) as *const u32) };
    let mut DATARMNET91c1d5c029: u32 = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET9076d335ab)) as *mut u32)) as *const u32)) as *const u32) };
    let mut DATARMNET9445bc443c: u32 = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET9a57846b4e)) as *mut u32)) as *const u32)) as *const u32) };
    (*(DATARMNET63b1a086d5)).DATARMNET763f2e5fac = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
    if (*(DATARMNET63b1a086d5)).DATARMNET55056146f6 {
        return;
    }
    if DATARMNETd147c14c0e {
        if before(DATARMNET91c1d5c029, DATARMNETb1b0ee1b2d) {
            let mut DATARMNET4e557c82d6: u32 = (0 as u32);
            if ((DATARMNETb1b0ee1b2d) > (DATARMNETb6ff6d25f8)) {
                DATARMNET4e557c82d6 = ((DATARMNETb1b0ee1b2d).wrapping_sub(DATARMNETb6ff6d25f8));
            }
            if ((DATARMNET4e557c82d6) > (DATARMNET9445bc443c)) {
                DATARMNET31a7673e56(DATARMNET63b1a086d5, DATARMNET543491eb0f);
            }
            {
                {
                    {
                    }
                }
                {
                    core::ptr::write_volatile(((((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET9076d335ab)) as *mut u32)) as *mut u32)) as *mut u32, DATARMNETb1b0ee1b2d);
                }
            }
        }
    } else {
        let mut DATARMNET4e557c82d6: u32 = 0 as u32;
        if before(DATARMNETb6ff6d25f8, DATARMNET26945497d8) {
            DATARMNET4e557c82d6 = ((DATARMNET26945497d8).wrapping_sub(DATARMNET91c1d5c029));
            { let __old = DATARMNET4e557c82d6; let __nv = __old.wrapping_add(DATARMNET62fb576113(DATARMNET543491eb0f)); DATARMNET4e557c82d6 = __nv; __nv };
            if ((DATARMNET4e557c82d6) > (DATARMNET9445bc443c)) {
                DATARMNET31a7673e56(DATARMNET63b1a086d5, DATARMNET543491eb0f);
            }
            {
                {
                    {
                    }
                }
                {
                    core::ptr::write_volatile(((((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETfef3675ce7)) as *mut u32)) as *mut u32)) as *mut u32, DATARMNET26945497d8);
                }
            }
        }
    }
}

// source line 177
unsafe extern "C" fn DATARMNET6670717310(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET3396919a68: *mut DATARMNET4b40fe9cd4) -> bool {
    let mut DATARMNET668416551c: *mut tcphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tcphdr);
    let mut DATARMNETd660a1a629: u32 = 0 as u32;
    if (((!(skb_transport_header_was_set(((DATARMNET543491eb0f) as *const sk_buff))))) || (((((sk_buff::__bf_get_ip_summed(((DATARMNET543491eb0f) as *const sk_buff))) as i32)) == ((0 as i32))))) {
        return ((0 as i32)) != 0;
    }
    DATARMNET668416551c = tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff));
    if (tcphdr::__bf_get_syn(((DATARMNET668416551c) as *const tcphdr))) != 0 {
        return ((0 as i32)) != 0;
    }
    DATARMNETd660a1a629 = DATARMNET62fb576113(DATARMNET543491eb0f);
    if (((!((DATARMNETd660a1a629) != 0))) && ((((tcphdr::__bf_get_ack(((DATARMNET668416551c) as *const tcphdr))) as i32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    (*(DATARMNET3396919a68)).DATARMNET08e913477e = (*(DATARMNET668416551c)).source;
    (*(DATARMNET3396919a68)).DATARMNETda7f7fa492 = (*(DATARMNET668416551c)).dest;
    if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
        let mut DATARMNET86f1f2cdc9: *mut iphdr = ip_hdr(((DATARMNET543491eb0f) as *const sk_buff));
        (*(DATARMNET3396919a68)).DATARMNETdfe430c2d6 = (*(DATARMNET86f1f2cdc9)).saddr;
        (*(DATARMNET3396919a68)).DATARMNET2cb607d686 = (*(DATARMNET86f1f2cdc9)).daddr;
        (*(DATARMNET3396919a68)).DATARMNET0d956cc77a = (((4 as i32)) as u8);
    } else {
        let mut DATARMNETbf55123e5b: *mut ipv6hdr = ipv6_hdr(((DATARMNET543491eb0f) as *const sk_buff));
        memcpy(((((DATARMNET4b40fe9cd4::__fld_ptr_DATARMNET815cbb4bf5(((DATARMNET3396919a68) as *mut DATARMNET4b40fe9cd4))) as *mut in6_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNETbf55123e5b)).saddr)) as *mut in6_addr)) as *const core::ffi::c_void), (16u64));
        memcpy(((((DATARMNET4b40fe9cd4::__fld_ptr_DATARMNETc3f31215b7(((DATARMNET3396919a68) as *mut DATARMNET4b40fe9cd4))) as *mut in6_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNETbf55123e5b)).daddr)) as *mut in6_addr)) as *const core::ffi::c_void), (16u64));
        (*(DATARMNET3396919a68)).DATARMNET0d956cc77a = (((6 as i32)) as u8);
    }
    return ((1 as i32)) != 0;
}

// source line 195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET9250714999(mut DATARMNET543491eb0f: *mut sk_buff) {
    let mut DATARMNET1ec4882bf7: *mut rmnet_skb_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_skb_cb);
    let mut DATARMNET3396919a68: DATARMNET4b40fe9cd4 = core::mem::zeroed::<DATARMNET4b40fe9cd4>();
    let mut DATARMNET63b1a086d5: *mut DATARMNETddbc1e5435 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETddbc1e5435);
    let mut DATARMNET4e557c82d6: u32 = 0 as u32;
    '__lbl_DATARMNETbf4095f79e: {
        DATARMNET1ec4882bf7 = (((((&raw mut (*(DATARMNET543491eb0f)).cb)) as *mut u8)) as *mut rmnet_skb_cb);
        DATARMNET3396919a68 = core::mem::zeroed::<DATARMNET4b40fe9cd4>();
        if (!(DATARMNET6670717310(DATARMNET543491eb0f, (((&raw mut (DATARMNET3396919a68))) as *mut DATARMNET4b40fe9cd4)))) {
            return;
        }
        rcu_read_lock();
        DATARMNET63b1a086d5 = DATARMNET9f0aaf07cc((((&raw mut (DATARMNET3396919a68))) as *mut DATARMNET4b40fe9cd4), DATARMNET543491eb0f, ((0 as i32)) != 0);
        if (!(!(DATARMNET63b1a086d5).is_null())) {
            break '__lbl_DATARMNETbf4095f79e;
        }
        if core::hint::unlikely(DATARMNETd92eab34a9(DATARMNET63b1a086d5, core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64))) {
            break '__lbl_DATARMNETbf4095f79e;
        }
        if (*(DATARMNET63b1a086d5)).DATARMNET55056146f6 {
            (*(DATARMNET1ec4882bf7)).tethered = ((1 as i32)) != 0;
        } else {
            DATARMNET4e557c82d6 = (({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETfef3675ce7)) as *mut u32)) as *const u32)) as *const u32) }).wrapping_sub({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET9076d335ab)) as *mut u32)) as *const u32)) as *const u32) }));
            (*(DATARMNET1ec4882bf7)).bif = DATARMNET4e557c82d6;
            (*(DATARMNET1ec4882bf7)).ack_thresh = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET9a57846b4e)) as *mut u32)) as *const u32)) as *const u32) };
            (*(DATARMNET1ec4882bf7)).ack_forced = (*(DATARMNET63b1a086d5)).DATARMNETb8fc35ed64;
        }
    } // label: DATARMNETbf4095f79e
    rcu_read_unlock();
}

// source line 209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETd8fdde8978(mut DATARMNET543491eb0f: *mut sk_buff) {
    let mut DATARMNET3396919a68: DATARMNET4b40fe9cd4 = core::mem::zeroed::<DATARMNET4b40fe9cd4>();
    let mut DATARMNET63b1a086d5: *mut DATARMNETddbc1e5435 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETddbc1e5435);
    if (!(DATARMNET6670717310(DATARMNET543491eb0f, (((&raw mut (DATARMNET3396919a68))) as *mut DATARMNET4b40fe9cd4)))) {
        return;
    }
    rcu_read_lock();
    DATARMNET63b1a086d5 = DATARMNET9f0aaf07cc((((&raw mut (DATARMNET3396919a68))) as *mut DATARMNET4b40fe9cd4), DATARMNET543491eb0f, ((0 as i32)) != 0);
    if !(DATARMNET63b1a086d5).is_null() {
        if core::hint::likely((!(DATARMNETd92eab34a9(DATARMNET63b1a086d5, core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64))))) {
            DATARMNET55fda9e01e(DATARMNET63b1a086d5, DATARMNET543491eb0f, ((0 as i32)) != 0);
        }
    }
    rcu_read_unlock();
}

// source line 216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET9d574e64b1(mut DATARMNET543491eb0f: *mut sk_buff) {
    let mut DATARMNET3396919a68: DATARMNET4b40fe9cd4 = core::mem::zeroed::<DATARMNET4b40fe9cd4>();
    let mut DATARMNET63b1a086d5: *mut DATARMNETddbc1e5435 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETddbc1e5435);
    let mut DATARMNET668416551c: *mut tcphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tcphdr);
    let mut DATARMNETd660a1a629: u32 = 0 as u32;
    if (!(skb_transport_header_was_set(((DATARMNET543491eb0f) as *const sk_buff)))) {
        return;
    }
    DATARMNET668416551c = tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff));
    if (tcphdr::__bf_get_syn(((DATARMNET668416551c) as *const tcphdr))) != 0 {
        return;
    }
    DATARMNETd660a1a629 = DATARMNET62fb576113(DATARMNET543491eb0f);
    if (((DATARMNETd660a1a629) != 0) || ((!((tcphdr::__bf_get_ack(((DATARMNET668416551c) as *const tcphdr))) != 0)))) {
        return;
    }
    (DATARMNET3396919a68).DATARMNET08e913477e = (*(DATARMNET668416551c)).dest;
    (DATARMNET3396919a68).DATARMNETda7f7fa492 = (*(DATARMNET668416551c)).source;
    if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
        let mut DATARMNET86f1f2cdc9: *mut iphdr = ip_hdr(((DATARMNET543491eb0f) as *const sk_buff));
        (DATARMNET3396919a68).DATARMNETdfe430c2d6 = (*(DATARMNET86f1f2cdc9)).daddr;
        (DATARMNET3396919a68).DATARMNET2cb607d686 = (*(DATARMNET86f1f2cdc9)).saddr;
        (DATARMNET3396919a68).DATARMNET0d956cc77a = (((4 as i32)) as u8);
    } else {
        let mut DATARMNETbf55123e5b: *mut ipv6hdr = ipv6_hdr(((DATARMNET543491eb0f) as *const sk_buff));
        memcpy(((((DATARMNET4b40fe9cd4::__fld_ptr_DATARMNET815cbb4bf5((((&raw mut (DATARMNET3396919a68))) as *mut DATARMNET4b40fe9cd4))) as *mut in6_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNETbf55123e5b)).daddr)) as *mut in6_addr)) as *const core::ffi::c_void), (16u64));
        memcpy(((((DATARMNET4b40fe9cd4::__fld_ptr_DATARMNETc3f31215b7((((&raw mut (DATARMNET3396919a68))) as *mut DATARMNET4b40fe9cd4))) as *mut in6_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNETbf55123e5b)).saddr)) as *mut in6_addr)) as *const core::ffi::c_void), (16u64));
        (DATARMNET3396919a68).DATARMNET0d956cc77a = (((6 as i32)) as u8);
    }
    rcu_read_lock();
    DATARMNET63b1a086d5 = DATARMNET9f0aaf07cc((((&raw mut (DATARMNET3396919a68))) as *mut DATARMNET4b40fe9cd4), DATARMNET543491eb0f, ((1 as i32)) != 0);
    if !(DATARMNET63b1a086d5).is_null() {
        if core::hint::likely((!(DATARMNETd92eab34a9(DATARMNET63b1a086d5, core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64))))) {
            DATARMNET55fda9e01e(DATARMNET63b1a086d5, DATARMNET543491eb0f, ((1 as i32)) != 0);
        }
    }
    rcu_read_unlock();
}

// source line 237
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET7fa1835595(mut DATARMNET556bcfcf8f: u32, mut DATARMNET9445bc443c: u32) {
    let mut DATARMNET63b1a086d5: *mut DATARMNETddbc1e5435 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETddbc1e5435);
    let mut DATARMNET5c2fd31d7b: i32 = 0 as i32;
    if ((DATARMNET556bcfcf8f) == ((0 as u32))) {
        if ((DATARMNET9445bc443c) == ((0 as u32))) {
            DATARMNETc03b668e4c = ((0 as i32)) != 0;
        } else {
            if ((DATARMNET9445bc443c) == ((((1 as i32)) as u32))) {
                DATARMNETc03b668e4c = ((1 as i32)) != 0;
            }
        }
        return;
    }
    rcu_read_lock();
    {
        { { let __v: i32 = (0 as i32); DATARMNET5c2fd31d7b = __v; __v }; { let __v: *mut DATARMNETddbc1e5435 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETddbc1e5435); DATARMNET63b1a086d5 = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET5c2fd31d7b; let __nv = (__old).wrapping_add(1); DATARMNET5c2fd31d7b = __nv; __old }; }
            if !(((((DATARMNET63b1a086d5) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETddbc1e5435)))) && (((((DATARMNET5c2fd31d7b) as u64)) < ((16 as u64)))))) { break '__kf_loop_1; }
            {
                { {  }; { let __v: *mut DATARMNETddbc1e5435 = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1168: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((((((&raw mut (DATARMNET1fd012f255))) as *mut hlist_head)).wrapping_offset((DATARMNET5c2fd31d7b) as isize))) as *mut hlist_head))).first)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1168 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETddbc1e5435) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETddbc1e5435) }) }; DATARMNET63b1a086d5 = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut DATARMNETddbc1e5435 = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1170: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((&raw mut (*(DATARMNET63b1a086d5)).hash)) as *mut hlist_node))).next)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1170 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETddbc1e5435) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETddbc1e5435) }) }; DATARMNET63b1a086d5 = __v; __v }; }
                    if !(!(DATARMNET63b1a086d5).is_null()) { break '__kf_loop_2; }
                    if (((*(DATARMNET63b1a086d5)).DATARMNET9c389f3b86) == (DATARMNET556bcfcf8f)) {
                        {
                            {
                            }
                        }
                        {
                            core::ptr::write_volatile(((((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET9a57846b4e)) as *mut u32)) as *mut u32)) as *mut u32, DATARMNET9445bc443c);
                        }
                    }
                }
            }
        }
    }
    rcu_read_unlock();
}

// source line 245
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET7e9995246e() -> i32 {
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut (DATARMNETac6535da80).DATARMNET190b4452e8)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut (DATARMNETac6535da80).DATARMNET190b4452e8)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (DATARMNETac6535da80).DATARMNET190b4452e8)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (DATARMNETac6535da80).DATARMNET190b4452e8)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(DATARMNETfec9085d8e);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut (DATARMNETac6535da80).DATARMNET190b4452e8)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    return (0 as i32);
}

// source line 247
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET38bb6f2b7a() {
    cancel_delayed_work_sync((((&raw mut (DATARMNETac6535da80).DATARMNET190b4452e8)) as *mut delayed_work));
    (DATARMNETac6535da80).DATARMNETcd94e0d3c7 = ((1 as i32)) != 0;
    schedule_delayed_work((((&raw mut (DATARMNETac6535da80).DATARMNET190b4452e8)) as *mut delayed_work), (0 as u64));
    cancel_delayed_work_sync((((&raw mut (DATARMNETac6535da80).DATARMNET190b4452e8)) as *mut delayed_work));
}

