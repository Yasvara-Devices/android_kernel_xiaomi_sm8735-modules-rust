// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_wlan_fragment
// Source: qcom/opensource/datarmnet-ext/wlan/rmnet_wlan_fragment.c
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
    pub static mut DATARMNET531b038fcd: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
    pub static mut DATARMNET6e79f38051: [hlist_head; 16] = unsafe { { let mut __init: [hlist_head; 16] = core::mem::zeroed();
{ let mut __ri_1: usize = 0; while __ri_1 <= 15 {
__init[__ri_1].first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
__ri_1 += 1; } }
__init } };
    pub static mut DATARMNETdef6cfba1c: u64 = 0 as u64;
    pub static mut DATARMNETa41953a37b: DATARMNET2f26f1d597 = unsafe { core::mem::zeroed() };
}
use __globals::DATARMNET531b038fcd;
use __globals::DATARMNET6e79f38051;
use __globals::DATARMNETdef6cfba1c;
use __globals::DATARMNETa41953a37b;

// source line 37
unsafe extern "C" fn DATARMNET24669a931d(mut DATARMNET543491eb0f: *const sk_buff, mut DATARMNETb65c469a15: *mut u32, mut DATARMNETbfd7eb99fe: i32, mut DATARMNET0823b5e89c: *mut u16, mut DATARMNETfb0677cc3c: *mut i32) -> i32 {
    let mut DATARMNETab6f68a65c: u32 = ((((((skb_network_offset(DATARMNET543491eb0f)) as u64)).wrapping_add((40u64)))) as u32);
    let mut nexthdr: u8 = (*(ipv6_hdr(DATARMNET543491eb0f))).nexthdr;
    let mut DATARMNET1034358542: bool = false;
    if !(DATARMNET0823b5e89c).is_null() {
        (*(DATARMNET0823b5e89c)) = (0 as u16);
    }
    if ((*(DATARMNETb65c469a15))) != 0 {
        let mut DATARMNET982faca395: ipv6hdr = core::mem::zeroed::<ipv6hdr>();
        let mut DATARMNETc46d75f0b8: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
        DATARMNETc46d75f0b8 = ((skb_header_pointer(DATARMNET543491eb0f, (((*(DATARMNETb65c469a15))) as i32), (((40u64)) as i32), (((((&raw mut (DATARMNET982faca395))) as *mut ipv6hdr)) as *mut core::ffi::c_void))) as *mut ipv6hdr);
        if (((!(!(DATARMNETc46d75f0b8).is_null()))) || (((((ipv6hdr::__bf_get_version(((DATARMNETc46d75f0b8) as *const ipv6hdr))) as i32)) != ((6 as i32))))) {
            return ((74 as i32)).wrapping_neg();
        }
        DATARMNETab6f68a65c = (((((((*(DATARMNETb65c469a15))) as u64)).wrapping_add((40u64)))) as u32);
        nexthdr = (*(DATARMNETc46d75f0b8)).nexthdr;
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            let mut DATARMNETb18a0d17a5: ipv6_opt_hdr = core::mem::zeroed::<ipv6_opt_hdr>();
            let mut DATARMNET7c56b76ea0: *mut ipv6_opt_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6_opt_hdr);
            let mut DATARMNET4593c3f2c2: u32 = 0 as u32;
            DATARMNET1034358542 = ((((nexthdr) as i32)) == (DATARMNETbfd7eb99fe));
            if (((!(ipv6_ext_hdr(nexthdr)))) || (((((nexthdr) as i32)) == ((59 as i32))))) {
                if ((((DATARMNETbfd7eb99fe) < ((0 as i32)))) || ((((DATARMNET1034358542) as i32)) != 0)) {
                    break '__kf_loop_1;
                }
                return ((2 as i32)).wrapping_neg();
            }
            DATARMNET7c56b76ea0 = ((skb_header_pointer(DATARMNET543491eb0f, ((DATARMNETab6f68a65c) as i32), (((2u64)) as i32), (((((&raw mut (DATARMNETb18a0d17a5))) as *mut ipv6_opt_hdr)) as *mut core::ffi::c_void))) as *mut ipv6_opt_hdr);
            if (!(!(DATARMNET7c56b76ea0).is_null())) {
                return ((74 as i32)).wrapping_neg();
            }
            if ((((nexthdr) as i32)) == ((43 as i32))) {
                let mut DATARMNET942c8f7153: ipv6_rt_hdr = core::mem::zeroed::<ipv6_rt_hdr>();
                let mut DATARMNETb2650cb3cb: *mut ipv6_rt_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6_rt_hdr);
                DATARMNETb2650cb3cb = ((skb_header_pointer(DATARMNET543491eb0f, ((DATARMNETab6f68a65c) as i32), (((4u64)) as i32), (((((&raw mut (DATARMNET942c8f7153))) as *mut ipv6_rt_hdr)) as *mut core::ffi::c_void))) as *mut ipv6_rt_hdr);
                if (!(!(DATARMNETb2650cb3cb).is_null())) {
                    return ((74 as i32)).wrapping_neg();
                }
                if ((((!(DATARMNETfb0677cc3c).is_null()) && (((((*(DATARMNETfb0677cc3c))) & ((4 as i32)))) != 0))) && ((((((*(DATARMNETb2650cb3cb)).segments_left) as i32)) == ((0 as i32))))) {
                    DATARMNET1034358542 = ((0 as i32)) != 0;
                }
            }
            if ((((nexthdr) as i32)) == ((44 as i32))) {
                let mut DATARMNET3ed4d6b164: u16 = 0 as u16;
                let mut DATARMNET748d4c9015: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
                if !(DATARMNETfb0677cc3c).is_null() {
                    { let __lp = (DATARMNETfb0677cc3c) as *mut i32; let __old = *__lp; let __nv = (__old | ((1 as i32))); *__lp = __nv; __nv };
                }
                DATARMNET748d4c9015 = ((skb_header_pointer(DATARMNET543491eb0f, ((((((DATARMNETab6f68a65c) as u64)).wrapping_add((2 as u64)))) as i32), (((2u64)) as i32), (((((&raw mut (DATARMNET3ed4d6b164))) as *mut u16)) as *mut core::ffi::c_void))) as *mut u16);
                if (!(!(DATARMNET748d4c9015).is_null())) {
                    return ((74 as i32)).wrapping_neg();
                }
                DATARMNET3ed4d6b164 = ((((((((((__fswab16((*(DATARMNET748d4c9015)))) as i32)) as u16)) as i32)) & ((!((7 as i32)))))) as u16);
                if (DATARMNET3ed4d6b164) != 0 {
                    if ((((DATARMNETbfd7eb99fe) < ((0 as i32)))) && ((((!(ipv6_ext_hdr(core::ptr::read_unaligned(((&raw mut (*(DATARMNET7c56b76ea0)).nexthdr)) as *const u8))))) || (((((core::ptr::read_unaligned(((&raw mut (*(DATARMNET7c56b76ea0)).nexthdr)) as *const u8)) as i32)) == ((59 as i32))))))) {
                        if !(DATARMNET0823b5e89c).is_null() {
                            (*(DATARMNET0823b5e89c)) = DATARMNET3ed4d6b164;
                        }
                        return ((core::ptr::read_unaligned(((&raw mut (*(DATARMNET7c56b76ea0)).nexthdr)) as *const u8)) as i32);
                    }
                    if (!(DATARMNET1034358542)) {
                        return ((2 as i32)).wrapping_neg();
                    }
                    if !(DATARMNET0823b5e89c).is_null() {
                        (*(DATARMNET0823b5e89c)) = DATARMNET3ed4d6b164;
                    }
                    break '__kf_loop_1;
                }
                DATARMNET4593c3f2c2 = (((8 as i32)) as u32);
            } else {
                if ((((nexthdr) as i32)) == ((51 as i32))) {
                    if ((((!(DATARMNETfb0677cc3c).is_null()) && (((((*(DATARMNETfb0677cc3c))) & ((2 as i32)))) != 0))) && (((DATARMNETbfd7eb99fe) < ((0 as i32))))) {
                        break '__kf_loop_1;
                    }
                    DATARMNET4593c3f2c2 = ((((((((core::ptr::read_unaligned(((&raw mut (*(DATARMNET7c56b76ea0)).hdrlen)) as *const u8)) as i32)).wrapping_add((2 as i32)))) << (((2 as i32)) as u32))) as u32);
                } else {
                    DATARMNET4593c3f2c2 = ((((((((core::ptr::read_unaligned(((&raw mut (*(DATARMNET7c56b76ea0)).hdrlen)) as *const u8)) as i32)).wrapping_add((1 as i32)))) << (((3 as i32)) as u32))) as u32);
                }
            }
            if (!(DATARMNET1034358542)) {
                nexthdr = core::ptr::read_unaligned(((&raw mut (*(DATARMNET7c56b76ea0)).nexthdr)) as *const u8);
                { let __old = DATARMNETab6f68a65c; let __nv = __old.wrapping_add(DATARMNET4593c3f2c2); DATARMNETab6f68a65c = __nv; __nv };
            }
        }
        if !((!(DATARMNET1034358542))) { break '__kf_loop_1; }
    }
    (*(DATARMNETb65c469a15)) = DATARMNETab6f68a65c;
    return ((nexthdr) as i32);
}

// source line 76
unsafe extern "C" fn DATARMNET1bb071d045(mut DATARMNET63b1a086d5: *mut DATARMNET6f3b954709, mut DATARMNET763f2e5fac: u64) -> bool {
    let mut DATARMNETc2d5c71ce1: u64 = msecs_to_jiffies((((100 as i32)) as u32));
    if ((((DATARMNET763f2e5fac).wrapping_sub((*(DATARMNET63b1a086d5)).DATARMNET763f2e5fac))) > (DATARMNETc2d5c71ce1)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 81
unsafe extern "C" fn DATARMNETc7c83f614f(mut DATARMNET63b1a086d5: *mut DATARMNET6f3b954709, mut DATARMNET7a9bcaf1a3: bool) {
    let mut DATARMNET54338da2ff: *mut DATARMNET8d3c2559ca = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET8d3c2559ca);
    let mut DATARMNET456ac0e8eb: Option<unsafe extern "C" fn(*mut sk_buff) -> i32> = (Option::<unsafe extern "C" fn(*mut sk_buff) -> i32>::None);
    let mut DATARMNET543491eb0f: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNET0386f6f82a: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNETfb0677cc3c: u64 = 0 as u64;
    DATARMNET456ac0e8eb = (if (((DATARMNET7a9bcaf1a3) as i32)) != 0 { Some(netif_receive_skb) } else { Some(__netif_rx) });
    DATARMNET54338da2ff = (*(DATARMNET63b1a086d5)).DATARMNET7ed5754a5c;
    {
        {
            (1 as i32);
            DATARMNETfb0677cc3c = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET94b1f9ee09)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        { { let __v: *mut sk_buff = { {
}
((((((((*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET0f34bf3ea9)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sk_buff) }; DATARMNET543491eb0f = __v; __v }; { let __v: *mut sk_buff = { {
}
(((((((core::ptr::read_unaligned(((&raw mut (*((sk_buff::__fld_ptr_list(((DATARMNET543491eb0f) as *mut sk_buff))) as *mut list_head)).next)) as *const *mut list_head)) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sk_buff) }; DATARMNET0386f6f82a = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sk_buff = DATARMNET0386f6f82a; DATARMNET543491eb0f = __v; __v }; { let __v: *mut sk_buff = { {
}
(((((((core::ptr::read_unaligned(((&raw mut (*((sk_buff::__fld_ptr_list(((DATARMNET0386f6f82a) as *mut sk_buff))) as *mut list_head)).next)) as *const *mut list_head)) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sk_buff) }; DATARMNET0386f6f82a = __v; __v } }; }
            if !((!((list_is_head(((((sk_buff::__fld_ptr_list(((DATARMNET543491eb0f) as *mut sk_buff))) as *mut list_head)) as *const list_head), (((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET0f34bf3ea9)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut DATARMNET248f120dd5: u32 = 0 as u32;
            list_del(((sk_buff::__fld_ptr_list(((DATARMNET543491eb0f) as *mut sk_buff))) as *mut list_head));
            (*(DATARMNET543491eb0f)).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            (*(DATARMNET543491eb0f)).prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            if IS_ERR_OR_NULL(((DATARMNET54338da2ff) as *const core::ffi::c_void)) {
                ((DATARMNET456ac0e8eb).unwrap_unchecked())(DATARMNET543491eb0f);
                continue '__kf_loop_1;
            }
            if (DATARMNET4899053671(DATARMNET543491eb0f, DATARMNET54338da2ff)) != 0 {
                DATARMNET248f120dd5 = (((7 as i32)) as u32);
                ((DATARMNET456ac0e8eb).unwrap_unchecked())(DATARMNET543491eb0f);
            } else {
                DATARMNET248f120dd5 = (((6 as i32)) as u32);
            }
            DATARMNET5ca94dbc3c(DATARMNET248f120dd5);
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET94b1f9ee09)) as *mut spinlock), DATARMNETfb0677cc3c);
}

// source line 97
unsafe extern "C" fn DATARMNETb636687df3(mut DATARMNETe78ad140cc: bool) -> bool {
    let mut DATARMNET63b1a086d5: *mut DATARMNET6f3b954709 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6f3b954709);
    let mut DATARMNET0386f6f82a: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut DATARMNET763f2e5fac: u64 = 0 as u64;
    let mut DATARMNET5c2fd31d7b: i32 = 0 as i32;
    DATARMNET763f2e5fac = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
    {
        { { let __v: i32 = (0 as i32); DATARMNET5c2fd31d7b = __v; __v }; { let __v: *mut DATARMNET6f3b954709 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6f3b954709); DATARMNET63b1a086d5 = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET5c2fd31d7b; let __nv = (__old).wrapping_add(1); DATARMNET5c2fd31d7b = __nv; __old }; }
            if !(((((DATARMNET63b1a086d5) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6f3b954709)))) && (((((DATARMNET5c2fd31d7b) as u64)) < ((16 as u64)))))) { break '__kf_loop_1; }
            {
                DATARMNET63b1a086d5 = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNET6e79f38051))) as *mut hlist_head)).wrapping_offset((DATARMNET5c2fd31d7b) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6f3b954709) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6f3b954709) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut DATARMNET6f3b954709 = { let mut ____ptr: *mut hlist_node = DATARMNET0386f6f82a;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6f3b954709) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6f3b954709) }) }; DATARMNET63b1a086d5 = __v; __v }; }
                    if !(((!(DATARMNET63b1a086d5).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    if (*(DATARMNET63b1a086d5)).DATARMNET1717afebc7 {
                        continue '__kf_loop_2;
                    }
                    if (((((DATARMNETe78ad140cc) as i32)) != 0) || ((((DATARMNET1bb071d045(DATARMNET63b1a086d5, DATARMNET763f2e5fac)) as i32)) != 0)) {
                        (*(DATARMNET63b1a086d5)).DATARMNET1717afebc7 = ((1 as i32)) != 0;
                        hash_del_rcu((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node));
                        DATARMNETc7c83f614f(DATARMNET63b1a086d5, ((0 as i32)) != 0);
                        {
                            let mut ___p: *mut DATARMNET6f3b954709 = DATARMNET63b1a086d5;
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
                        DATARMNET5ca94dbc3c((((9 as i32)) as u32));
                        { let __old = DATARMNETdef6cfba1c; let __nv = (__old).wrapping_sub(1); DATARMNETdef6cfba1c = __nv; __old };
                    }
                }
            }
        }
    }
    return (!((!((DATARMNETdef6cfba1c) != 0))));
}

// source line 108
unsafe extern "C" fn DATARMNETad2b7fd8f5(mut DATARMNET190b4452e8: *mut work_struct) {
    let mut DATARMNET7500205a68: *mut DATARMNET2f26f1d597 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET2f26f1d597);
    let mut DATARMNETfb0677cc3c: u64 = 0 as u64;
    let mut DATARMNET6e1c466378: bool = false;
    DATARMNET7500205a68 = { {
}
(((((((to_delayed_work(DATARMNET190b4452e8)) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET2f26f1d597) };
    {
        {
            (1 as i32);
            DATARMNETfb0677cc3c = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (DATARMNET531b038fcd))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    DATARMNET6e1c466378 = DATARMNETb636687df3((*(DATARMNET7500205a68)).DATARMNETcd94e0d3c7);
    if DATARMNET6e1c466378 {
        let mut DATARMNETf71ef1b8da: u64 = msecs_to_jiffies((((50 as i32)) as u32));
        schedule_delayed_work((((&raw mut (*(DATARMNET7500205a68)).DATARMNET190b4452e8)) as *mut delayed_work), DATARMNETf71ef1b8da);
    }
    spin_unlock_irqrestore((((&raw mut (DATARMNET531b038fcd))) as *mut spinlock), DATARMNETfb0677cc3c);
}

// source line 117
unsafe extern "C" fn DATARMNETc529ac78b2(mut DATARMNET75decd6f60: *mut DATARMNETdadb4e2c65, mut DATARMNET6745cad668: *mut DATARMNETdadb4e2c65) -> bool {
    if (((((((*(DATARMNET75decd6f60)).DATARMNET0d956cc77a) as i32)) != ((((*(DATARMNET6745cad668)).DATARMNET0d956cc77a) as i32)))) || ((((*(DATARMNET75decd6f60)).id) != ((*(DATARMNET6745cad668)).id)))) {
        return ((0 as i32)) != 0;
    }
    if (((((*(DATARMNET75decd6f60)).DATARMNET0d956cc77a) as i32)) == ((4 as i32))) {
        return (((((*(DATARMNET75decd6f60)).DATARMNETdfe430c2d6) == ((*(DATARMNET6745cad668)).DATARMNETdfe430c2d6))) && ((((*(DATARMNET75decd6f60)).DATARMNET2cb607d686) == ((*(DATARMNET6745cad668)).DATARMNET2cb607d686))));
    }
    return (((!((ipv6_addr_cmp(((((DATARMNETdadb4e2c65::__fld_ptr_DATARMNET815cbb4bf5(((DATARMNET75decd6f60) as *mut DATARMNETdadb4e2c65))) as *mut in6_addr)) as *const in6_addr), ((((DATARMNETdadb4e2c65::__fld_ptr_DATARMNET815cbb4bf5(((DATARMNET6745cad668) as *mut DATARMNETdadb4e2c65))) as *mut in6_addr)) as *const in6_addr))) != 0))) && ((!((ipv6_addr_cmp(((((DATARMNETdadb4e2c65::__fld_ptr_DATARMNETc3f31215b7(((DATARMNET75decd6f60) as *mut DATARMNETdadb4e2c65))) as *mut in6_addr)) as *const in6_addr), ((((DATARMNETdadb4e2c65::__fld_ptr_DATARMNETc3f31215b7(((DATARMNET6745cad668) as *mut DATARMNETdadb4e2c65))) as *mut in6_addr)) as *const in6_addr))) != 0))));
}

// source line 128
unsafe extern "C" fn DATARMNET52b387f6cd(mut DATARMNET54338da2ff: *mut DATARMNETdadb4e2c65) -> *mut DATARMNET6f3b954709 {
    let mut DATARMNET63b1a086d5: *mut DATARMNET6f3b954709 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6f3b954709);
    let mut DATARMNETfb0677cc3c: u64 = 0 as u64;
    let mut ____ptr: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut __UNIQUE_ID_rcu_969: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut ____ptr__1: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut __UNIQUE_ID_rcu_971: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut DATARMNETf71ef1b8da: u64 = 0 as u64;
    '__lbl_DATARMNETbf4095f79e: {
        {
            {
                (1 as i32);
                DATARMNETfb0677cc3c = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (DATARMNET531b038fcd))) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        {
            { {  }; { let __v: *mut DATARMNET6f3b954709 = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_969: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((((((&raw mut (DATARMNET6e79f38051))) as *mut hlist_head)).wrapping_offset((hash_32((*(DATARMNET54338da2ff)).id, (((4 as i32)) as u32))) as isize))) as *mut hlist_head))).first)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_969 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6f3b954709) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6f3b954709) }) }; DATARMNET63b1a086d5 = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET6f3b954709 = { let mut ____ptr__1: *mut hlist_node = { let mut __UNIQUE_ID_rcu_971: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node))).next)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_971 };
(if !(____ptr__1).is_null() { { {
}
(((((((____ptr__1) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6f3b954709) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6f3b954709) }) }; DATARMNET63b1a086d5 = __v; __v }; }
                if !(!(DATARMNET63b1a086d5).is_null()) { break '__kf_loop_1; }
                if (*(DATARMNET63b1a086d5)).DATARMNET1717afebc7 {
                    continue '__kf_loop_1;
                }
                if DATARMNETc529ac78b2(DATARMNET54338da2ff, (((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET54338da2ff)) as *mut DATARMNETdadb4e2c65)) {
                    break '__lbl_DATARMNETbf4095f79e;
                }
            }
        }
        DATARMNET63b1a086d5 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((128u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((128u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNET6f3b954709);
        if (!(!(DATARMNET63b1a086d5).is_null())) {
            break '__lbl_DATARMNETbf4095f79e;
        }
        {
            spinlock_check((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET94b1f9ee09)) as *mut spinlock));
            (*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET94b1f9ee09)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
        }
        INIT_LIST_HEAD((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET0f34bf3ea9)) as *mut list_head));
        memcpy((((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET54338da2ff)) as *mut DATARMNETdadb4e2c65)) as *mut core::ffi::c_void), ((DATARMNET54338da2ff) as *const core::ffi::c_void), (44u64));
        INIT_HLIST_NODE((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node));
        hlist_add_head_rcu((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node), (((((((&raw mut (DATARMNET6e79f38051))) as *mut hlist_head)).wrapping_offset((hash_32((*(DATARMNET54338da2ff)).id, (((4 as i32)) as u32))) as isize))) as *mut hlist_head));
        if (!((DATARMNETdef6cfba1c) != 0)) {
            DATARMNETf71ef1b8da = msecs_to_jiffies((((50 as i32)) as u32));
            schedule_delayed_work((((&raw mut (DATARMNETa41953a37b).DATARMNET190b4452e8)) as *mut delayed_work), DATARMNETf71ef1b8da);
        }
        { let __old = DATARMNETdef6cfba1c; let __nv = (__old).wrapping_add(1); DATARMNETdef6cfba1c = __nv; __old };
    } // label: DATARMNETbf4095f79e
    spin_unlock_irqrestore((((&raw mut (DATARMNET531b038fcd))) as *mut spinlock), DATARMNETfb0677cc3c);
    return DATARMNET63b1a086d5;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6f3b954709)
}

// source line 146
unsafe extern "C" fn DATARMNET9d6ad3b16f(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET3396919a68: *mut DATARMNETb89ecedefc, mut DATARMNET54338da2ff: *mut DATARMNETdadb4e2c65, mut DATARMNET2d4b4cfc9e: *mut DATARMNET8d3c2559ca) -> i32 {
    let mut DATARMNETa9599f487c: *mut skb_shared_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut skb_shared_info);
    let mut DATARMNET63b1a086d5: *mut DATARMNET6f3b954709 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6f3b954709);
    let mut DATARMNET61c2303133: i32 = 0 as i32;
    let mut DATARMNETfb0677cc3c: u64 = 0 as u64;
    let mut DATARMNETd115b38943: *mut udphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut udphdr);
    let mut DATARMNETbd022e3f5b: udphdr = core::mem::zeroed::<udphdr>();
    let mut DATARMNET568b3d4b19: *mut ip_esp_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ip_esp_hdr);
    let mut DATARMNET3f4e206745: ip_esp_hdr = core::mem::zeroed::<ip_esp_hdr>();
    let mut DATARMNET248f120dd5: u32 = 0 as u32;
    '__lbl_DATARMNETbf4095f79e: {
        '__lbl_DATARMNET07fc49caf2: {
            DATARMNETa9599f487c = ((skb_end_pointer(((DATARMNET543491eb0f) as *const sk_buff))) as *mut skb_shared_info);
            DATARMNET61c2303133 = (1 as i32);
            if ((*(DATARMNETa9599f487c)).tskey) != 0 {
                (*(DATARMNETa9599f487c)).tskey = (0 as u32);
                break '__lbl_DATARMNETbf4095f79e;
            }
            DATARMNET5ca94dbc3c((((5 as i32)) as u32));
            (*(DATARMNETa9599f487c)).tskey = (((1 as i32)) as u32);
            DATARMNET63b1a086d5 = DATARMNET52b387f6cd(DATARMNET54338da2ff);
            if (!(!(DATARMNET63b1a086d5).is_null())) {
                DATARMNET61c2303133 = ((1 as i32)).wrapping_neg();
                break '__lbl_DATARMNETbf4095f79e;
            }
            (*(DATARMNET63b1a086d5)).DATARMNET763f2e5fac = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
            if !((*(DATARMNET63b1a086d5)).DATARMNET7ed5754a5c).is_null() {
                if __kforge_is_err((((*(DATARMNET63b1a086d5)).DATARMNET7ed5754a5c) as *const core::ffi::c_void)) {
                    break '__lbl_DATARMNETbf4095f79e;
                }
                if (!((DATARMNET4899053671(DATARMNET543491eb0f, (*(DATARMNET63b1a086d5)).DATARMNET7ed5754a5c)) != 0)) {
                    DATARMNET5ca94dbc3c((((6 as i32)) as u32));
                    DATARMNET61c2303133 = (0 as i32);
                    break '__lbl_DATARMNETbf4095f79e;
                }
                DATARMNET5ca94dbc3c((((7 as i32)) as u32));
                break '__lbl_DATARMNETbf4095f79e;
            }
            if ((*(DATARMNET54338da2ff)).DATARMNETb65c469a15) != 0 {
                {
                    {
                        (1 as i32);
                        DATARMNETfb0677cc3c = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET94b1f9ee09)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                list_add_tail(((sk_buff::__fld_ptr_list(((DATARMNET543491eb0f) as *mut sk_buff))) as *mut list_head), (((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET0f34bf3ea9)) as *mut list_head));
                spin_unlock_irqrestore((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET94b1f9ee09)) as *mut spinlock), DATARMNETfb0677cc3c);
                DATARMNET61c2303133 = (0 as i32);
                DATARMNET5ca94dbc3c((((8 as i32)) as u32));
                break '__lbl_DATARMNETbf4095f79e;
            }
            if (((((((*(DATARMNET3396919a68)).DATARMNET4924e79411) as i32)) == ((6 as i32)))) || ((((((*(DATARMNET3396919a68)).DATARMNET4924e79411) as i32)) == ((17 as i32))))) {
                DATARMNETd115b38943 = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), (((*(DATARMNET54338da2ff)).DATARMNET611d08d671) as i32), (((8u64)) as i32), (((((&raw mut (DATARMNETbd022e3f5b))) as *mut udphdr)) as *mut core::ffi::c_void))) as *mut udphdr);
                if (!(!(DATARMNETd115b38943).is_null())) {
                    DATARMNET5ca94dbc3c((((20 as i32)) as u32));
                    break '__lbl_DATARMNETbf4095f79e;
                }
                DATARMNETb89ecedefc::__fld_set_DATARMNETf0d9de7e2f(((DATARMNET3396919a68) as *mut DATARMNETb89ecedefc), (*(DATARMNETd115b38943)).dest);
                if DATARMNETa8b2566e6a(DATARMNET543491eb0f, DATARMNET3396919a68, (((*(DATARMNET54338da2ff)).DATARMNET611d08d671) as i32)) {
                    if DATARMNET0a4704e5e0(DATARMNET3396919a68) {
                        kfree_skb(DATARMNET543491eb0f);
                        DATARMNET61c2303133 = (0 as i32);
                        DATARMNET5ca94dbc3c((((18 as i32)) as u32));
                        break '__lbl_DATARMNETbf4095f79e;
                    }
                    DATARMNET5ca94dbc3c((((10 as i32)) as u32));
                    break '__lbl_DATARMNET07fc49caf2;
                }
            } else {
                if (((((*(DATARMNET3396919a68)).DATARMNET4924e79411) as i32)) == ((50 as i32))) {
                    DATARMNET568b3d4b19 = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), (((*(DATARMNET54338da2ff)).DATARMNET611d08d671) as i32), (((8u64)) as i32), (((((&raw mut (DATARMNET3f4e206745))) as *mut ip_esp_hdr)) as *mut core::ffi::c_void))) as *mut ip_esp_hdr);
                    if (!(!(DATARMNET568b3d4b19).is_null())) {
                        DATARMNET5ca94dbc3c((((20 as i32)) as u32));
                        break '__lbl_DATARMNETbf4095f79e;
                    }
                    (*(DATARMNET3396919a68)).DATARMNET906b2ee561 = (*(DATARMNET568b3d4b19)).spi;
                }
            }
            if DATARMNET4eafcdee07(DATARMNET3396919a68) {
                (*(DATARMNET63b1a086d5)).DATARMNET7ed5754a5c = DATARMNET2d4b4cfc9e;
                if (!((DATARMNET4899053671(DATARMNET543491eb0f, DATARMNET2d4b4cfc9e)) != 0)) {
                    DATARMNET248f120dd5 = (((6 as i32)) as u32);
                    DATARMNET61c2303133 = (0 as i32);
                } else {
                    DATARMNET248f120dd5 = (((7 as i32)) as u32);
                }
                DATARMNET5ca94dbc3c(DATARMNET248f120dd5);
                DATARMNETc7c83f614f(DATARMNET63b1a086d5, ((1 as i32)) != 0);
                break '__lbl_DATARMNETbf4095f79e;
            }
        } // label: DATARMNET07fc49caf2
        (*(DATARMNET63b1a086d5)).DATARMNET7ed5754a5c = ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut DATARMNET8d3c2559ca);
        DATARMNETc7c83f614f(DATARMNET63b1a086d5, ((1 as i32)) != 0);
    } // label: DATARMNETbf4095f79e
    if (DATARMNET61c2303133) != 0 {
        (*(DATARMNETa9599f487c)).tskey = (0 as u32);
    }
    return DATARMNET61c2303133;
    0 as i32
}

// source line 195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET579f75aa50(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET611d08d671: i32, mut DATARMNET3396919a68: *mut DATARMNETb89ecedefc, mut DATARMNET2d4b4cfc9e: *mut DATARMNET8d3c2559ca) -> i32 {
    let mut DATARMNET54338da2ff: DATARMNETdadb4e2c65 = core::mem::zeroed::<DATARMNETdadb4e2c65>();
    let mut DATARMNET86f1f2cdc9: *mut iphdr = ip_hdr(((DATARMNET543491eb0f) as *const sk_buff));
    if (((((((((*(DATARMNET3396919a68)).DATARMNET4924e79411) as i32)) != ((6 as i32)))) && ((((((*(DATARMNET3396919a68)).DATARMNET4924e79411) as i32)) != ((17 as i32)))))) && ((((((*(DATARMNET3396919a68)).DATARMNET4924e79411) as i32)) != ((50 as i32))))) {
        return ((1 as i32)).wrapping_neg();
    }
    (DATARMNET54338da2ff).DATARMNET0d956cc77a = (((4 as i32)) as u8);
    (DATARMNET54338da2ff).DATARMNETdfe430c2d6 = (*(DATARMNET86f1f2cdc9)).saddr;
    (DATARMNET54338da2ff).DATARMNET2cb607d686 = (*(DATARMNET86f1f2cdc9)).daddr;
    (DATARMNET54338da2ff).id = __fswab32(((((((__fswab16((*(DATARMNET86f1f2cdc9)).id)) as i32)) as u16)) as u32));
    (DATARMNET54338da2ff).DATARMNETb65c469a15 = ((((((((((__fswab16((*(DATARMNET86f1f2cdc9)).frag_off)) as i32)) as u16)) as i32)) & ((8191 as i32)))) as u16);
    (DATARMNET54338da2ff).DATARMNET611d08d671 = ((DATARMNET611d08d671) as u16);
    return DATARMNET9d6ad3b16f(DATARMNET543491eb0f, DATARMNET3396919a68, (((&raw mut (DATARMNET54338da2ff))) as *mut DATARMNETdadb4e2c65), DATARMNET2d4b4cfc9e);
}

// source line 209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETaca8ca54ed(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET611d08d671: i32, mut DATARMNET3396919a68: *mut DATARMNETb89ecedefc, mut DATARMNET2d4b4cfc9e: *mut DATARMNET8d3c2559ca) -> i32 {
    let mut DATARMNET54338da2ff: DATARMNETdadb4e2c65 = core::mem::zeroed::<DATARMNETdadb4e2c65>();
    let mut DATARMNETbf55123e5b: *mut ipv6hdr = ipv6_hdr(((DATARMNET543491eb0f) as *const sk_buff));
    let mut DATARMNET2d5a34898d: *mut frag_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut frag_hdr);
    let mut DATARMNET1879b194d6: frag_hdr = core::mem::zeroed::<frag_hdr>();
    let mut DATARMNET7b34b7b5be: u32 = 0 as u32;
    if (((((((((((*(DATARMNET3396919a68)).DATARMNET4924e79411) as i32)) != ((6 as i32)))) && ((((((*(DATARMNET3396919a68)).DATARMNET4924e79411) as i32)) != ((17 as i32)))))) && ((((((*(DATARMNET3396919a68)).DATARMNET4924e79411) as i32)) != ((50 as i32)))))) && ((((((*(DATARMNET3396919a68)).DATARMNET4924e79411) as i32)) != ((44 as i32))))) {
        return ((1 as i32)).wrapping_neg();
    }
    if ((DATARMNET24669a931d(((DATARMNET543491eb0f) as *const sk_buff), (((&raw mut (DATARMNET7b34b7b5be))) as *mut u32), (44 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) < ((0 as i32))) {
        return ((1 as i32)).wrapping_neg();
    }
    DATARMNET2d5a34898d = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), ((DATARMNET7b34b7b5be) as i32), (((8u64)) as i32), (((((&raw mut (DATARMNET1879b194d6))) as *mut frag_hdr)) as *mut core::ffi::c_void))) as *mut frag_hdr);
    if (!(!(DATARMNET2d5a34898d).is_null())) {
        DATARMNET5ca94dbc3c((((20 as i32)) as u32));
        return ((1 as i32)).wrapping_neg();
    }
    (DATARMNET54338da2ff).DATARMNET0d956cc77a = (((6 as i32)) as u8);
    memcpy(((((DATARMNETdadb4e2c65::__fld_ptr_DATARMNET815cbb4bf5((((&raw mut (DATARMNET54338da2ff))) as *mut DATARMNETdadb4e2c65))) as *mut in6_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNETbf55123e5b)).saddr)) as *mut in6_addr)) as *const core::ffi::c_void), (16u64));
    memcpy(((((DATARMNETdadb4e2c65::__fld_ptr_DATARMNETc3f31215b7((((&raw mut (DATARMNET54338da2ff))) as *mut DATARMNETdadb4e2c65))) as *mut in6_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNETbf55123e5b)).daddr)) as *mut in6_addr)) as *const core::ffi::c_void), (16u64));
    (DATARMNET54338da2ff).id = (*(DATARMNET2d5a34898d)).identification;
    (DATARMNET54338da2ff).DATARMNETb65c469a15 = ((((((((((__fswab16((*(DATARMNET2d5a34898d)).frag_off)) as i32)) as u16)) as i32)) & ((65528 as i32)))) as u16);
    (DATARMNET54338da2ff).DATARMNET611d08d671 = ((DATARMNET611d08d671) as u16);
    if (((((*(DATARMNET3396919a68)).DATARMNET4924e79411) as i32)) == ((44 as i32))) {
        { let __lp = ((&raw mut (DATARMNET54338da2ff).DATARMNET611d08d671)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add((((8u64)) as u16)); *__lp = __nv; __nv };
    }
    return DATARMNET9d6ad3b16f(DATARMNET543491eb0f, DATARMNET3396919a68, (((&raw mut (DATARMNET54338da2ff))) as *mut DATARMNETdadb4e2c65), DATARMNET2d4b4cfc9e);
}

// source line 233
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET49c2c17e77() -> i32 {
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut (DATARMNETa41953a37b).DATARMNET190b4452e8)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut (DATARMNETa41953a37b).DATARMNET190b4452e8)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (DATARMNETa41953a37b).DATARMNET190b4452e8)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (DATARMNETa41953a37b).DATARMNET190b4452e8)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(DATARMNETad2b7fd8f5);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut (DATARMNETa41953a37b).DATARMNET190b4452e8)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    return (0 as i32);
}

// source line 235
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET8c0e010dfb() {
    cancel_delayed_work_sync((((&raw mut (DATARMNETa41953a37b).DATARMNET190b4452e8)) as *mut delayed_work));
    (DATARMNETa41953a37b).DATARMNETcd94e0d3c7 = ((1 as i32)) != 0;
    schedule_delayed_work((((&raw mut (DATARMNETa41953a37b).DATARMNET190b4452e8)) as *mut delayed_work), (0 as u64));
    cancel_delayed_work_sync((((&raw mut (DATARMNETa41953a37b).DATARMNET190b4452e8)) as *mut delayed_work));
}

// source line 239
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETedae8262e1(mut DATARMNET54338da2ff: *mut DATARMNET8d3c2559ca) {
    let mut DATARMNET63b1a086d5: *mut DATARMNET6f3b954709 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6f3b954709);
    let mut DATARMNET5c2fd31d7b: i32 = 0 as i32;
    rcu_read_lock();
    {
        { { let __v: i32 = (0 as i32); DATARMNET5c2fd31d7b = __v; __v }; { let __v: *mut DATARMNET6f3b954709 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6f3b954709); DATARMNET63b1a086d5 = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET5c2fd31d7b; let __nv = (__old).wrapping_add(1); DATARMNET5c2fd31d7b = __nv; __old }; }
            if !(((((DATARMNET63b1a086d5) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6f3b954709)))) && (((((DATARMNET5c2fd31d7b) as u64)) < ((16 as u64)))))) { break '__kf_loop_1; }
            {
                { {  }; { let __v: *mut DATARMNET6f3b954709 = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_973: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((((((&raw mut (DATARMNET6e79f38051))) as *mut hlist_head)).wrapping_offset((DATARMNET5c2fd31d7b) as isize))) as *mut hlist_head))).first)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_973 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6f3b954709) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6f3b954709) }) }; DATARMNET63b1a086d5 = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut DATARMNET6f3b954709 = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_975: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node))).next)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_975 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6f3b954709) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6f3b954709) }) }; DATARMNET63b1a086d5 = __v; __v }; }
                    if !(!(DATARMNET63b1a086d5).is_null()) { break '__kf_loop_2; }
                    if (((*(DATARMNET63b1a086d5)).DATARMNET7ed5754a5c) == (DATARMNET54338da2ff)) {
                        (*(DATARMNET63b1a086d5)).DATARMNET7ed5754a5c = ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut DATARMNET8d3c2559ca);
                    }
                }
            }
        }
    }
    rcu_read_unlock();
}

