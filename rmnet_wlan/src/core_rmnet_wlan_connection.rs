// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_wlan_connection
// Source: qcom/opensource/datarmnet-ext/wlan/rmnet_wlan_connection.c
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
    pub static mut DATARMNET820642743b: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
    pub static mut DATARMNET5413d6f8ec: [hlist_head; 16] = unsafe { { let mut __init: [hlist_head; 16] = core::mem::zeroed();
{ let mut __ri_1: usize = 0; while __ri_1 <= 15 {
__init[__ri_1].first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
__ri_1 += 1; } }
__init } };
    pub static mut DATARMNETf658004dbc: u32 = 0 as u32;
    pub static mut DATARMNET0b04fde883: DATARMNETeb4a7e58d8 = unsafe { core::mem::zeroed() };
    pub static DATARMNET1928843de7: [rmnet_module_hook_register_info; 2] = unsafe { { let mut __init: [rmnet_module_hook_register_info; 2] = core::mem::zeroed();
__init[0].hooknum = (13 as i32);
__init[0].func = ((DATARMNET6f73df41cd as *const ()) as *mut core::ffi::c_void);
__init[1].hooknum = (18 as i32);
__init[1].func = ((DATARMNETd2f80b03ce as *const ()) as *mut core::ffi::c_void);
__init } };
}
use __globals::DATARMNET820642743b;
use __globals::DATARMNET5413d6f8ec;
use __globals::DATARMNETf658004dbc;
use __globals::DATARMNET0b04fde883;
use __globals::DATARMNET1928843de7;

// source line 37
unsafe extern "C" fn DATARMNET5f3c9ed4da(mut DATARMNET75decd6f60: *mut DATARMNET0ca9d8ead7, mut DATARMNET6745cad668: *mut DATARMNET0ca9d8ead7) -> bool {
    if (((((*(DATARMNET75decd6f60)).DATARMNET0d956cc77a) as i32)) != ((((*(DATARMNET6745cad668)).DATARMNET0d956cc77a) as i32))) {
        return ((0 as i32)) != 0;
    }
    if (((((*(DATARMNET75decd6f60)).DATARMNET0d956cc77a) as i32)) == ((4 as i32))) {
        return (((((*(DATARMNET75decd6f60)).DATARMNETdfe430c2d6) == ((*(DATARMNET6745cad668)).DATARMNETdfe430c2d6))) && ((((*(DATARMNET75decd6f60)).DATARMNET2cb607d686) == ((*(DATARMNET6745cad668)).DATARMNET2cb607d686))));
    }
    return (((!((ipv6_addr_cmp(((((DATARMNET0ca9d8ead7::__fld_ptr_DATARMNET815cbb4bf5(((DATARMNET75decd6f60) as *mut DATARMNET0ca9d8ead7))) as *mut in6_addr)) as *const in6_addr), ((((DATARMNET0ca9d8ead7::__fld_ptr_DATARMNET815cbb4bf5(((DATARMNET6745cad668) as *mut DATARMNET0ca9d8ead7))) as *mut in6_addr)) as *const in6_addr))) != 0))) && ((!((ipv6_addr_cmp(((((DATARMNET0ca9d8ead7::__fld_ptr_DATARMNETc3f31215b7(((DATARMNET75decd6f60) as *mut DATARMNET0ca9d8ead7))) as *mut in6_addr)) as *const in6_addr), ((((DATARMNET0ca9d8ead7::__fld_ptr_DATARMNETc3f31215b7(((DATARMNET6745cad668) as *mut DATARMNET0ca9d8ead7))) as *mut in6_addr)) as *const in6_addr))) != 0))));
}

// source line 47
unsafe extern "C" fn DATARMNET64cb643bf6(mut DATARMNET63b1a086d5: *mut DATARMNET4f49486833, mut DATARMNET763f2e5fac: u64) -> bool {
    let mut DATARMNETc2d5c71ce1: u64 = msecs_to_jiffies((((2000 as i32)) as u32));
    if ((((DATARMNET763f2e5fac).wrapping_sub((*(DATARMNET63b1a086d5)).DATARMNET763f2e5fac))) > (DATARMNETc2d5c71ce1)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 51
unsafe extern "C" fn DATARMNETd0a7ffc2d1(mut DATARMNETe78ad140cc: bool) -> bool {
    let mut DATARMNET63b1a086d5: *mut DATARMNET4f49486833 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET4f49486833);
    let mut DATARMNET0386f6f82a: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut DATARMNET763f2e5fac: u64 = 0 as u64;
    let mut DATARMNET5c2fd31d7b: i32 = 0 as i32;
    DATARMNET763f2e5fac = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
    {
        { { let __v: i32 = (0 as i32); DATARMNET5c2fd31d7b = __v; __v }; { let __v: *mut DATARMNET4f49486833 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET4f49486833); DATARMNET63b1a086d5 = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET5c2fd31d7b; let __nv = (__old).wrapping_add(1); DATARMNET5c2fd31d7b = __nv; __old }; }
            if !(((((DATARMNET63b1a086d5) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET4f49486833)))) && (((((DATARMNET5c2fd31d7b) as u64)) < ((16 as u64)))))) { break '__kf_loop_1; }
            {
                DATARMNET63b1a086d5 = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNET5413d6f8ec))) as *mut hlist_head)).wrapping_offset((DATARMNET5c2fd31d7b) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET4f49486833) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET4f49486833) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut DATARMNET4f49486833 = { let mut ____ptr: *mut hlist_node = DATARMNET0386f6f82a;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET4f49486833) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET4f49486833) }) }; DATARMNET63b1a086d5 = __v; __v }; }
                    if !(((!(DATARMNET63b1a086d5).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    if (*(DATARMNET63b1a086d5)).DATARMNET1717afebc7 {
                        continue '__kf_loop_2;
                    }
                    if (((((DATARMNETe78ad140cc) as i32)) != 0) || ((((DATARMNET64cb643bf6(DATARMNET63b1a086d5, DATARMNET763f2e5fac)) as i32)) != 0)) {
                        (*(DATARMNET63b1a086d5)).DATARMNET1717afebc7 = ((1 as i32)) != 0;
                        hash_del_rcu((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node));
                        {
                            let mut ___p: *mut DATARMNET4f49486833 = DATARMNET63b1a086d5;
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
                        { let __old = DATARMNETf658004dbc; let __nv = (__old).wrapping_sub(1); DATARMNETf658004dbc = __nv; __old };
                    }
                }
            }
        }
    }
    return (!((!((DATARMNETf658004dbc) != 0))));
}

// source line 61
unsafe extern "C" fn DATARMNET8211acc766(mut DATARMNET190b4452e8: *mut work_struct) {
    let mut DATARMNET563f32ea64: *mut DATARMNETeb4a7e58d8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETeb4a7e58d8);
    let mut DATARMNETfb0677cc3c: u64 = 0 as u64;
    let mut DATARMNET6e1c466378: bool = false;
    DATARMNET563f32ea64 = { {
}
(((((((to_delayed_work(DATARMNET190b4452e8)) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETeb4a7e58d8) };
    {
        {
            (1 as i32);
            DATARMNETfb0677cc3c = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (DATARMNET820642743b))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    DATARMNET6e1c466378 = DATARMNETd0a7ffc2d1((*(DATARMNET563f32ea64)).DATARMNETcd94e0d3c7);
    if DATARMNET6e1c466378 {
        let mut DATARMNETf71ef1b8da: u64 = msecs_to_jiffies((((500 as i32)) as u32));
        schedule_delayed_work((((&raw mut (*(DATARMNET563f32ea64)).DATARMNET190b4452e8)) as *mut delayed_work), DATARMNETf71ef1b8da);
    }
    spin_unlock_irqrestore((((&raw mut (DATARMNET820642743b))) as *mut spinlock), DATARMNETfb0677cc3c);
}

// source line 71
unsafe extern "C" fn DATARMNETc9ed97754a(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET1a901c3d09: u8) -> u32 {
    let mut DATARMNETcab577d6ad: i32 = 0 as i32;
    let mut DATARMNET86f1f2cdc9: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    let mut DATARMNETbf6548198e: iphdr = core::mem::zeroed::<iphdr>();
    let mut DATARMNET813ca18d06: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut DATARMNET099aa93adc: flowi4 = core::mem::zeroed::<flowi4>();
    let mut DATARMNET066b8bd537: *mut rtable = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rtable);
    let mut DATARMNET3f85732c70: *mut neighbour = (core::ptr::null_mut::<core::ffi::c_void>() as *mut neighbour);
    let mut DATARMNET268a8314cf: i32 = 0 as i32;
    let mut DATARMNETbf55123e5b: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
    let mut DATARMNETcf1d9e2c1e: ipv6hdr = core::mem::zeroed::<ipv6hdr>();
    let mut DATARMNET813ca18d06__1: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut DATARMNET8fbe36a2fa: flowi6 = core::mem::zeroed::<flowi6>();
    let mut DATARMNET3f85732c70__2: *mut neighbour = (core::ptr::null_mut::<core::ffi::c_void>() as *mut neighbour);
    let mut dst: *mut dst_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dst_entry);
    let mut DATARMNET268a8314cf__3: i32 = 0 as i32;
    let mut DATARMNET86f1f2cdc9__4: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    let mut DATARMNETbf6548198e__5: iphdr = core::mem::zeroed::<iphdr>();
    let mut DATARMNET813ca18d06__6: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut DATARMNET099aa93adc__7: flowi4 = core::mem::zeroed::<flowi4>();
    let mut DATARMNETb5af46179c: *mut dst_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dst_entry);
    let mut DATARMNET066b8bd537__8: *mut rtable = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rtable);
    let mut DATARMNET39542b437e: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut DATARMNETbf55123e5b__9: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
    let mut DATARMNETcf1d9e2c1e__10: ipv6hdr = core::mem::zeroed::<ipv6hdr>();
    let mut DATARMNET8fbe36a2fa__11: flowi6 = core::mem::zeroed::<flowi6>();
    let mut dst__12: *mut dst_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dst_entry);
    let mut DATARMNETb5af46179c__13: *mut dst_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dst_entry);
    let mut DATARMNET066b8bd537__14: *mut rtable = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rtable);
    let mut DATARMNET39542b437e__15: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut DATARMNET86f1f2cdc9__16: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    let mut DATARMNETbf6548198e__17: iphdr = core::mem::zeroed::<iphdr>();
    let mut DATARMNET099aa93adc__18: flowi4 = core::mem::zeroed::<flowi4>();
    let mut DATARMNET813ca18d06__19: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut DATARMNETb5af46179c__20: *mut dst_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dst_entry);
    let mut DATARMNET39542b437e__21: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut DATARMNET066b8bd537__22: *mut rtable = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rtable);
    let mut DATARMNETbf55123e5b__23: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
    let mut DATARMNETcf1d9e2c1e__24: ipv6hdr = core::mem::zeroed::<ipv6hdr>();
    let mut DATARMNET8fbe36a2fa__25: flowi6 = core::mem::zeroed::<flowi6>();
    let mut dst__26: *mut dst_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dst_entry);
    let mut DATARMNETb5af46179c__27: *mut dst_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dst_entry);
    let mut DATARMNET066b8bd537__28: *mut rtable = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rtable);
    let mut DATARMNET39542b437e__29: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    '__lbl_DATARMNETc1174a0f45: {
        if (((((skb_is_nonlinear(((DATARMNET543491eb0f) as *const sk_buff))) as i32)) != 0) && ((!((skb_headlen(((DATARMNET543491eb0f) as *const sk_buff))) != 0)))) {
            DATARMNETcab577d6ad = (0 as i32);
            if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
                DATARMNETcab577d6ad = (((20u64)) as i32);
            } else {
                if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
                    DATARMNETcab577d6ad = (((40u64)) as i32);
                } else {
                    DATARMNET17f6bc1be5((((43 as i32)) as u32));
                    break '__lbl_DATARMNETc1174a0f45;
                }
            }
            if (!(!(__pskb_pull_tail(DATARMNET543491eb0f, DATARMNETcab577d6ad)).is_null())) {
                DATARMNET17f6bc1be5((((45 as i32)) as u32));
                break '__lbl_DATARMNETc1174a0f45;
            } else {
                skb_reset_network_header(DATARMNET543491eb0f);
                DATARMNET17f6bc1be5((((44 as i32)) as u32));
            }
        }
        if ((((!((*(DATARMNET543491eb0f)).dev).is_null()) && ((((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32)))))) && (((((DATARMNET1a901c3d09) as i32)) == ((2 as i32))))) {
            DATARMNET813ca18d06 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
            DATARMNET099aa93adc = core::mem::zeroed::<flowi4>();
            DATARMNET268a8314cf = (0 as i32);
            DATARMNET86f1f2cdc9 = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), (0 as i32), (((20u64)) as i32), (((((&raw mut (DATARMNETbf6548198e))) as *mut iphdr)) as *mut core::ffi::c_void))) as *mut iphdr);
            if (!(!(DATARMNET86f1f2cdc9).is_null())) {
                DATARMNET17f6bc1be5((((18 as i32)) as u32));
                break '__lbl_DATARMNETc1174a0f45;
            }
            DATARMNET813ca18d06 = dev_get_by_name_rcu((((&raw mut (init_net))) as *mut net), ((DATARMNET934406764d()) as *const u8));
            if (!(!(DATARMNET813ca18d06).is_null())) {
                DATARMNET17f6bc1be5((((5 as i32)) as u32));
                break '__lbl_DATARMNETc1174a0f45;
            }
            (*(DATARMNET543491eb0f)).dev = DATARMNET813ca18d06;
            memcpy((((((&raw mut (DATARMNET099aa93adc).saddr)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNET86f1f2cdc9)).saddr)) as *mut u32)) as *const core::ffi::c_void), (4u64));
            memcpy((((((&raw mut (DATARMNET099aa93adc).daddr)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNET86f1f2cdc9)).daddr)) as *mut u32)) as *const core::ffi::c_void), (4u64));
            ((DATARMNET099aa93adc).__fl_common).flowic_oif = (*(DATARMNET813ca18d06)).ifindex;
            ((DATARMNET099aa93adc).__fl_common).flowic_flags = (((2 as i32)) as u8);
            DATARMNET066b8bd537 = ip_route_output_key((((&raw mut (init_net))) as *mut net), (((&raw mut (DATARMNET099aa93adc))) as *mut flowi4));
            if __kforge_is_err(((DATARMNET066b8bd537) as *const core::ffi::c_void)) {
                DATARMNET17f6bc1be5((((6 as i32)) as u32));
                break '__lbl_DATARMNETc1174a0f45;
            }
            DATARMNET3f85732c70 = dst_neigh_lookup((((((&raw mut (*(DATARMNET066b8bd537)).dst)) as *mut dst_entry)) as *const dst_entry), (((((&raw mut (DATARMNET099aa93adc).daddr)) as *mut u32)) as *const core::ffi::c_void));
            ip_rt_put(DATARMNET066b8bd537);
            if (!(!(DATARMNET3f85732c70).is_null())) {
                DATARMNET17f6bc1be5((((7 as i32)) as u32));
                break '__lbl_DATARMNETc1174a0f45;
            }
            if (((((*(DATARMNET3f85732c70)).dev) != ((*(DATARMNET543491eb0f)).dev))) || ((!(!((*((*(DATARMNET3f85732c70)).dev)).header_ops).is_null())))) {
                DATARMNET17f6bc1be5((((8 as i32)) as u32));
                neigh_release(DATARMNET3f85732c70);
                break '__lbl_DATARMNETc1174a0f45;
            }
            DATARMNET268a8314cf = neigh_resolve_output(DATARMNET3f85732c70, DATARMNET543491eb0f);
            neigh_release(DATARMNET3f85732c70);
            if core::hint::likely(((((DATARMNET268a8314cf) == ((0 as i32)))) || (((DATARMNET268a8314cf) == ((2 as i32)))))) {
                DATARMNET17f6bc1be5((0 as u32));
            } else {
                DATARMNET17f6bc1be5((((2 as i32)) as u32));
            }
            return (0 as u32);
        } else {
            if ((((!((*(DATARMNET543491eb0f)).dev).is_null()) && ((((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32)))))) && (((((DATARMNET1a901c3d09) as i32)) == ((2 as i32))))) {
                DATARMNET813ca18d06__1 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
                DATARMNET8fbe36a2fa = core::mem::zeroed::<flowi6>();
                DATARMNET268a8314cf__3 = (0 as i32);
                DATARMNETbf55123e5b = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), (0 as i32), (((40u64)) as i32), (((((&raw mut (DATARMNETcf1d9e2c1e))) as *mut ipv6hdr)) as *mut core::ffi::c_void))) as *mut ipv6hdr);
                if (!(!(DATARMNETbf55123e5b).is_null())) {
                    DATARMNET17f6bc1be5((((9 as i32)) as u32));
                    break '__lbl_DATARMNETc1174a0f45;
                }
                DATARMNET813ca18d06__1 = dev_get_by_name_rcu((((&raw mut (init_net))) as *mut net), ((DATARMNET934406764d()) as *const u8));
                if (!(!(DATARMNET813ca18d06__1).is_null())) {
                    DATARMNET17f6bc1be5((((10 as i32)) as u32));
                    break '__lbl_DATARMNETc1174a0f45;
                }
                (*(DATARMNET543491eb0f)).dev = DATARMNET813ca18d06__1;
                memcpy((((((&raw mut (DATARMNET8fbe36a2fa).saddr)) as *mut in6_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNETbf55123e5b)).saddr)) as *mut in6_addr)) as *const core::ffi::c_void), (16u64));
                memcpy((((((&raw mut (DATARMNET8fbe36a2fa).daddr)) as *mut in6_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNETbf55123e5b)).daddr)) as *mut in6_addr)) as *const core::ffi::c_void), (16u64));
                ((DATARMNET8fbe36a2fa).__fl_common).flowic_oif = (*(DATARMNET813ca18d06__1)).ifindex;
                ((DATARMNET8fbe36a2fa).__fl_common).flowic_flags = (((2 as i32)) as u8);
                dst = ip6_dst_lookup_flow((((&raw mut (init_net))) as *mut net), (core::ptr::null_mut::<core::ffi::c_void>() as *const sock), (((&raw mut (DATARMNET8fbe36a2fa))) as *mut flowi6), (core::ptr::null_mut::<core::ffi::c_void>() as *const in6_addr));
                if __kforge_is_err(((dst) as *const core::ffi::c_void)) {
                    DATARMNET17f6bc1be5((((11 as i32)) as u32));
                    break '__lbl_DATARMNETc1174a0f45;
                }
                DATARMNET3f85732c70__2 = dst_neigh_lookup(((dst) as *const dst_entry), (((((&raw mut (DATARMNET8fbe36a2fa).daddr)) as *mut in6_addr)) as *const core::ffi::c_void));
                dst_release(dst);
                if (!(!(DATARMNET3f85732c70__2).is_null())) {
                    DATARMNET17f6bc1be5((((12 as i32)) as u32));
                    break '__lbl_DATARMNETc1174a0f45;
                }
                if (((((*(DATARMNET3f85732c70__2)).dev) != ((*(DATARMNET543491eb0f)).dev))) || ((!(!((*((*(DATARMNET3f85732c70__2)).dev)).header_ops).is_null())))) {
                    DATARMNET17f6bc1be5((((13 as i32)) as u32));
                    neigh_release(DATARMNET3f85732c70__2);
                    break '__lbl_DATARMNETc1174a0f45;
                }
                DATARMNET268a8314cf__3 = neigh_resolve_output(DATARMNET3f85732c70__2, DATARMNET543491eb0f);
                neigh_release(DATARMNET3f85732c70__2);
                if core::hint::likely(((((DATARMNET268a8314cf__3) == ((0 as i32)))) || (((DATARMNET268a8314cf__3) == ((2 as i32)))))) {
                    DATARMNET17f6bc1be5((((1 as i32)) as u32));
                } else {
                    DATARMNET17f6bc1be5((((3 as i32)) as u32));
                }
                return (0 as u32);
            } else {
                if ((((!((*(DATARMNET543491eb0f)).dev).is_null()) && ((((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32)))))) && (((((DATARMNET1a901c3d09) as i32)) == ((1 as i32))))) {
                    DATARMNET813ca18d06__6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
                    DATARMNET099aa93adc__7 = core::mem::zeroed::<flowi4>();
                    DATARMNET39542b437e = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
                    DATARMNET86f1f2cdc9__4 = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), (0 as i32), (((20u64)) as i32), (((((&raw mut (DATARMNETbf6548198e__5))) as *mut iphdr)) as *mut core::ffi::c_void))) as *mut iphdr);
                    if (!(!(DATARMNET86f1f2cdc9__4).is_null())) {
                        DATARMNET17f6bc1be5((((41 as i32)) as u32));
                        break '__lbl_DATARMNETc1174a0f45;
                    }
                    DATARMNET813ca18d06__6 = dev_get_by_name_rcu((((&raw mut (init_net))) as *mut net), ((DATARMNETe447822105()) as *const u8));
                    if (!(!(DATARMNET813ca18d06__6).is_null())) {
                        DATARMNET17f6bc1be5((((38 as i32)) as u32));
                        break '__lbl_DATARMNETc1174a0f45;
                    }
                    memcpy((((((&raw mut (DATARMNET099aa93adc__7).daddr)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNET86f1f2cdc9__4)).daddr)) as *mut u32)) as *const core::ffi::c_void), (4u64));
                    ((DATARMNET099aa93adc__7).__fl_common).flowic_oif = (*(DATARMNET813ca18d06__6)).ifindex;
                    ((DATARMNET099aa93adc__7).__fl_common).flowic_flags = (((2 as i32)) as u8);
                    DATARMNET066b8bd537__8 = ip_route_output_key((((&raw mut (init_net))) as *mut net), (((&raw mut (DATARMNET099aa93adc__7))) as *mut flowi4));
                    if __kforge_is_err(((DATARMNET066b8bd537__8) as *const core::ffi::c_void)) {
                        DATARMNET17f6bc1be5((((40 as i32)) as u32));
                        DATARMNET39542b437e = dev_get_by_name_rcu((((&raw mut (init_net))) as *mut net), ((b"dummy0\0".as_ptr()) as *const u8));
                        if (!(!(DATARMNET39542b437e).is_null())) {
                            DATARMNET17f6bc1be5((((36 as i32)) as u32));
                            break '__lbl_DATARMNETc1174a0f45;
                        }
                        ((DATARMNET099aa93adc__7).__fl_common).flowic_oif = (*(DATARMNET39542b437e)).ifindex;
                        ((DATARMNET099aa93adc__7).__fl_common).flowic_flags = (((2 as i32)) as u8);
                        DATARMNET066b8bd537__8 = ip_route_output_key((((&raw mut (init_net))) as *mut net), (((&raw mut (DATARMNET099aa93adc__7))) as *mut flowi4));
                        if __kforge_is_err(((DATARMNET066b8bd537__8) as *const core::ffi::c_void)) {
                            DATARMNET17f6bc1be5((((37 as i32)) as u32));
                            break '__lbl_DATARMNETc1174a0f45;
                        }
                    }
                    memcpy((((((&raw mut (DATARMNET099aa93adc__7).saddr)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNET86f1f2cdc9__4)).saddr)) as *mut u32)) as *const core::ffi::c_void), (4u64));
                    DATARMNETb5af46179c = xfrm_lookup((((&raw mut (init_net))) as *mut net), (((&raw mut (*(DATARMNET066b8bd537__8)).dst)) as *mut dst_entry), ((flowi4_to_flowi((((&raw mut (DATARMNET099aa93adc__7))) as *mut flowi4))) as *const flowi), (core::ptr::null_mut::<core::ffi::c_void>() as *const sock), (0 as i32));
                    DATARMNET066b8bd537__8 = ((DATARMNETb5af46179c) as *mut rtable);
                    if __kforge_is_err(((DATARMNET066b8bd537__8) as *const core::ffi::c_void)) {
                        DATARMNET17f6bc1be5((((34 as i32)) as u32));
                        break '__lbl_DATARMNETc1174a0f45;
                    }
                    skb_dst_set(DATARMNET543491eb0f, DATARMNETb5af46179c);
                    dst_output((((&raw mut (init_net))) as *mut net), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sock), DATARMNET543491eb0f);
                    DATARMNET17f6bc1be5((((35 as i32)) as u32));
                    return (0 as u32);
                } else {
                    if ((((!((*(DATARMNET543491eb0f)).dev).is_null()) && ((((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32)))))) && (((((DATARMNET1a901c3d09) as i32)) == ((1 as i32))))) {
                        DATARMNET8fbe36a2fa__11 = core::mem::zeroed::<flowi6>();
                        dst__12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dst_entry);
                        DATARMNET39542b437e__15 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
                        DATARMNETbf55123e5b__9 = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), (0 as i32), (((40u64)) as i32), (((((&raw mut (DATARMNETcf1d9e2c1e__10))) as *mut ipv6hdr)) as *mut core::ffi::c_void))) as *mut ipv6hdr);
                        if (!(!(DATARMNETbf55123e5b__9).is_null())) {
                            DATARMNET17f6bc1be5((((26 as i32)) as u32));
                            break '__lbl_DATARMNETc1174a0f45;
                        }
                        memcpy((((((&raw mut (DATARMNET8fbe36a2fa__11).saddr)) as *mut in6_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNETbf55123e5b__9)).saddr)) as *mut in6_addr)) as *const core::ffi::c_void), (16u64));
                        memcpy((((((&raw mut (DATARMNET8fbe36a2fa__11).daddr)) as *mut in6_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNETbf55123e5b__9)).daddr)) as *mut in6_addr)) as *const core::ffi::c_void), (16u64));
                        dst__12 = ip6_dst_lookup_flow((((&raw mut (init_net))) as *mut net), (core::ptr::null_mut::<core::ffi::c_void>() as *const sock), (((&raw mut (DATARMNET8fbe36a2fa__11))) as *mut flowi6), (core::ptr::null_mut::<core::ffi::c_void>() as *const in6_addr));
                        if __kforge_is_err(((dst__12) as *const core::ffi::c_void)) {
                            DATARMNET17f6bc1be5((((27 as i32)) as u32));
                            DATARMNET39542b437e__15 = dev_get_by_name_rcu((((&raw mut (init_net))) as *mut net), ((b"dummy0\0".as_ptr()) as *const u8));
                            if (!(!(DATARMNET39542b437e__15).is_null())) {
                                DATARMNET17f6bc1be5((((30 as i32)) as u32));
                                break '__lbl_DATARMNETc1174a0f45;
                            }
                            ((DATARMNET8fbe36a2fa__11).__fl_common).flowic_oif = (*(DATARMNET39542b437e__15)).ifindex;
                            ((DATARMNET8fbe36a2fa__11).__fl_common).flowic_flags = (((2 as i32)) as u8);
                            dst__12 = ip6_dst_lookup_flow((((&raw mut (init_net))) as *mut net), (core::ptr::null_mut::<core::ffi::c_void>() as *const sock), (((&raw mut (DATARMNET8fbe36a2fa__11))) as *mut flowi6), (core::ptr::null_mut::<core::ffi::c_void>() as *const in6_addr));
                            if __kforge_is_err(((dst__12) as *const core::ffi::c_void)) {
                                DATARMNET17f6bc1be5((((31 as i32)) as u32));
                                break '__lbl_DATARMNETc1174a0f45;
                            }
                        }
                        DATARMNETb5af46179c__13 = xfrm_lookup((((&raw mut (init_net))) as *mut net), dst__12, ((flowi6_to_flowi((((&raw mut (DATARMNET8fbe36a2fa__11))) as *mut flowi6))) as *const flowi), (core::ptr::null_mut::<core::ffi::c_void>() as *const sock), (0 as i32));
                        DATARMNET066b8bd537__14 = ((DATARMNETb5af46179c__13) as *mut rtable);
                        if __kforge_is_err(((DATARMNET066b8bd537__14) as *const core::ffi::c_void)) {
                            DATARMNET17f6bc1be5((((28 as i32)) as u32));
                            break '__lbl_DATARMNETc1174a0f45;
                        }
                        skb_dst_set(DATARMNET543491eb0f, DATARMNETb5af46179c__13);
                        dst_output((((&raw mut (init_net))) as *mut net), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sock), DATARMNET543491eb0f);
                        DATARMNET17f6bc1be5((((29 as i32)) as u32));
                        return (0 as u32);
                    } else {
                        if ((((!((*(DATARMNET543491eb0f)).dev).is_null()) && ((((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32)))))) && (((((DATARMNET1a901c3d09) as i32)) == ((0 as i32))))) {
                            DATARMNET099aa93adc__18 = core::mem::zeroed::<flowi4>();
                            DATARMNET813ca18d06__19 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
                            DATARMNET39542b437e__21 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
                            DATARMNET86f1f2cdc9__16 = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), (0 as i32), (((20u64)) as i32), (((((&raw mut (DATARMNETbf6548198e__17))) as *mut iphdr)) as *mut core::ffi::c_void))) as *mut iphdr);
                            if (!(!(DATARMNET86f1f2cdc9__16).is_null())) {
                                DATARMNET17f6bc1be5((((18 as i32)) as u32));
                                break '__lbl_DATARMNETc1174a0f45;
                            }
                            DATARMNET813ca18d06__19 = dev_get_by_name_rcu((((&raw mut (init_net))) as *mut net), ((DATARMNET934406764d()) as *const u8));
                            if (!(!(DATARMNET813ca18d06__19).is_null())) {
                                DATARMNET17f6bc1be5((((42 as i32)) as u32));
                                break '__lbl_DATARMNETc1174a0f45;
                            }
                            memcpy((((((&raw mut (DATARMNET099aa93adc__18).daddr)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNET86f1f2cdc9__16)).daddr)) as *mut u32)) as *const core::ffi::c_void), (4u64));
                            ((DATARMNET099aa93adc__18).__fl_common).flowic_oif = (*(DATARMNET813ca18d06__19)).ifindex;
                            ((DATARMNET099aa93adc__18).__fl_common).flowic_flags = (((2 as i32)) as u8);
                            DATARMNET066b8bd537__22 = ip_route_output_key((((&raw mut (init_net))) as *mut net), (((&raw mut (DATARMNET099aa93adc__18))) as *mut flowi4));
                            if __kforge_is_err(((DATARMNET066b8bd537__22) as *const core::ffi::c_void)) {
                                DATARMNET17f6bc1be5((((19 as i32)) as u32));
                                DATARMNET39542b437e__21 = dev_get_by_name_rcu((((&raw mut (init_net))) as *mut net), ((b"dummy0\0".as_ptr()) as *const u8));
                                if (!(!(DATARMNET39542b437e__21).is_null())) {
                                    DATARMNET17f6bc1be5((((24 as i32)) as u32));
                                    break '__lbl_DATARMNETc1174a0f45;
                                }
                                ((DATARMNET099aa93adc__18).__fl_common).flowic_oif = (*(DATARMNET39542b437e__21)).ifindex;
                                ((DATARMNET099aa93adc__18).__fl_common).flowic_flags = (((2 as i32)) as u8);
                                DATARMNET066b8bd537__22 = ip_route_output_key((((&raw mut (init_net))) as *mut net), (((&raw mut (DATARMNET099aa93adc__18))) as *mut flowi4));
                                if __kforge_is_err(((DATARMNET066b8bd537__22) as *const core::ffi::c_void)) {
                                    DATARMNET17f6bc1be5((((25 as i32)) as u32));
                                    break '__lbl_DATARMNETc1174a0f45;
                                }
                            }
                            memcpy((((((&raw mut (DATARMNET099aa93adc__18).saddr)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNET86f1f2cdc9__16)).saddr)) as *mut u32)) as *const core::ffi::c_void), (4u64));
                            DATARMNETb5af46179c__20 = xfrm_lookup((((&raw mut (init_net))) as *mut net), (((&raw mut (*(DATARMNET066b8bd537__22)).dst)) as *mut dst_entry), ((flowi4_to_flowi((((&raw mut (DATARMNET099aa93adc__18))) as *mut flowi4))) as *const flowi), (core::ptr::null_mut::<core::ffi::c_void>() as *const sock), (0 as i32));
                            DATARMNET066b8bd537__22 = ((DATARMNETb5af46179c__20) as *mut rtable);
                            if __kforge_is_err(((DATARMNET066b8bd537__22) as *const core::ffi::c_void)) {
                                DATARMNET17f6bc1be5((((20 as i32)) as u32));
                                break '__lbl_DATARMNETc1174a0f45;
                            }
                            skb_dst_set(DATARMNET543491eb0f, DATARMNETb5af46179c__20);
                            dst_output((((&raw mut (init_net))) as *mut net), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sock), DATARMNET543491eb0f);
                            DATARMNET17f6bc1be5((((21 as i32)) as u32));
                            return (0 as u32);
                        } else {
                            if ((((!((*(DATARMNET543491eb0f)).dev).is_null()) && ((((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32)))))) && (((((DATARMNET1a901c3d09) as i32)) == ((0 as i32))))) {
                                DATARMNET8fbe36a2fa__25 = core::mem::zeroed::<flowi6>();
                                dst__26 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dst_entry);
                                DATARMNET39542b437e__29 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
                                DATARMNETbf55123e5b__23 = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), (0 as i32), (((40u64)) as i32), (((((&raw mut (DATARMNETcf1d9e2c1e__24))) as *mut ipv6hdr)) as *mut core::ffi::c_void))) as *mut ipv6hdr);
                                if (!(!(DATARMNETbf55123e5b__23).is_null())) {
                                    DATARMNET17f6bc1be5((((14 as i32)) as u32));
                                    break '__lbl_DATARMNETc1174a0f45;
                                }
                                memcpy((((((&raw mut (DATARMNET8fbe36a2fa__25).saddr)) as *mut in6_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNETbf55123e5b__23)).saddr)) as *mut in6_addr)) as *const core::ffi::c_void), (16u64));
                                memcpy((((((&raw mut (DATARMNET8fbe36a2fa__25).daddr)) as *mut in6_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNETbf55123e5b__23)).daddr)) as *mut in6_addr)) as *const core::ffi::c_void), (16u64));
                                dst__26 = ip6_dst_lookup_flow((((&raw mut (init_net))) as *mut net), (core::ptr::null_mut::<core::ffi::c_void>() as *const sock), (((&raw mut (DATARMNET8fbe36a2fa__25))) as *mut flowi6), (core::ptr::null_mut::<core::ffi::c_void>() as *const in6_addr));
                                if __kforge_is_err(((dst__26) as *const core::ffi::c_void)) {
                                    DATARMNET17f6bc1be5((((15 as i32)) as u32));
                                    DATARMNET39542b437e__29 = dev_get_by_name_rcu((((&raw mut (init_net))) as *mut net), ((b"dummy0\0".as_ptr()) as *const u8));
                                    if (!(!(DATARMNET39542b437e__29).is_null())) {
                                        DATARMNET17f6bc1be5((((22 as i32)) as u32));
                                        break '__lbl_DATARMNETc1174a0f45;
                                    }
                                    ((DATARMNET8fbe36a2fa__25).__fl_common).flowic_oif = (*(DATARMNET39542b437e__29)).ifindex;
                                    ((DATARMNET8fbe36a2fa__25).__fl_common).flowic_flags = (((2 as i32)) as u8);
                                    dst__26 = ip6_dst_lookup_flow((((&raw mut (init_net))) as *mut net), (core::ptr::null_mut::<core::ffi::c_void>() as *const sock), (((&raw mut (DATARMNET8fbe36a2fa__25))) as *mut flowi6), (core::ptr::null_mut::<core::ffi::c_void>() as *const in6_addr));
                                    if __kforge_is_err(((dst__26) as *const core::ffi::c_void)) {
                                        DATARMNET17f6bc1be5((((23 as i32)) as u32));
                                        break '__lbl_DATARMNETc1174a0f45;
                                    }
                                }
                                DATARMNETb5af46179c__27 = xfrm_lookup((((&raw mut (init_net))) as *mut net), dst__26, ((flowi6_to_flowi((((&raw mut (DATARMNET8fbe36a2fa__25))) as *mut flowi6))) as *const flowi), (core::ptr::null_mut::<core::ffi::c_void>() as *const sock), (0 as i32));
                                DATARMNET066b8bd537__28 = ((DATARMNETb5af46179c__27) as *mut rtable);
                                if __kforge_is_err(((DATARMNET066b8bd537__28) as *const core::ffi::c_void)) {
                                    DATARMNET17f6bc1be5((((16 as i32)) as u32));
                                    break '__lbl_DATARMNETc1174a0f45;
                                }
                                skb_dst_set(DATARMNET543491eb0f, DATARMNETb5af46179c__27);
                                dst_output((((&raw mut (init_net))) as *mut net), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sock), DATARMNET543491eb0f);
                                DATARMNET17f6bc1be5((((17 as i32)) as u32));
                                return (0 as u32);
                            }
                        }
                    }
                }
            }
        }
    } // label: DATARMNETc1174a0f45
    kfree_skb(DATARMNET543491eb0f);
    return (0 as u32);
    0 as u32
}

// source line 238
unsafe extern "C" fn DATARMNET68fe094884(mut DATARMNET89946cec52: *mut *mut sk_buff) -> u32 {
    let mut DATARMNETa76763310b: DATARMNET0ca9d8ead7 = core::mem::zeroed::<DATARMNET0ca9d8ead7>();
    let mut DATARMNET63b1a086d5: *mut DATARMNET4f49486833 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET4f49486833);
    let mut DATARMNET543491eb0f: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNETfb0677cc3c: u64 = 0 as u64;
    let mut DATARMNET2d4b4cfc9e: DATARMNET8d3c2559ca = core::mem::zeroed::<DATARMNET8d3c2559ca>();
    let mut DATARMNET8184934307: *mut DATARMNET41b426061d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET41b426061d);
    let mut DATARMNET1a901c3d09: u8 = 0 as u8;
    let mut DATARMNET86f1f2cdc9: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    let mut DATARMNETbf6548198e: iphdr = core::mem::zeroed::<iphdr>();
    let mut DATARMNETbf55123e5b: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
    let mut DATARMNETcf1d9e2c1e: ipv6hdr = core::mem::zeroed::<ipv6hdr>();
    let mut DATARMNET86f1f2cdc9__1: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    let mut DATARMNETbf6548198e__2: iphdr = core::mem::zeroed::<iphdr>();
    let mut DATARMNETbf55123e5b__3: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
    let mut DATARMNETcf1d9e2c1e__4: ipv6hdr = core::mem::zeroed::<ipv6hdr>();
    let mut frag_off: u16 = 0 as u16;
    let mut DATARMNET65293f17c4: u8 = 0 as u8;
    let mut ____ptr: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut __UNIQUE_ID_rcu_990: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut ____ptr__5: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut __UNIQUE_ID_rcu_992: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut DATARMNETf71ef1b8da: u64 = 0 as u64;
    '__lbl_DATARMNET9b3d23a43b: {
        '__lbl_DATARMNETbf4095f79e: {
            DATARMNETa76763310b = core::mem::zeroed::<DATARMNET0ca9d8ead7>();
            DATARMNET543491eb0f = (*(DATARMNET89946cec52));
            DATARMNET1a901c3d09 = (((3 as i32)) as u8);
            if (((!(!(DATARMNET543491eb0f).is_null()))) || (((((sk_buff::__bf_get_pkt_type(((DATARMNET543491eb0f) as *const sk_buff))) as i32)) == ((5 as i32))))) {
                return (((3 as i32)) as u32);
            }
            if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
                DATARMNET86f1f2cdc9 = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), (0 as i32), (((20u64)) as i32), (((((&raw mut (DATARMNETbf6548198e))) as *mut iphdr)) as *mut core::ffi::c_void))) as *mut iphdr);
                if (!(!(DATARMNET86f1f2cdc9).is_null())) {
                    break '__lbl_DATARMNETbf4095f79e;
                }
                (DATARMNET2d4b4cfc9e).DATARMNET0dc14167a1 = (*(DATARMNET86f1f2cdc9)).saddr;
                (DATARMNET2d4b4cfc9e).DATARMNET0d956cc77a = (((4 as i32)) as u8);
            } else {
                if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
                    DATARMNETbf55123e5b = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), (0 as i32), (((40u64)) as i32), (((((&raw mut (DATARMNETcf1d9e2c1e))) as *mut ipv6hdr)) as *mut core::ffi::c_void))) as *mut ipv6hdr);
                    if (!(!(DATARMNETbf55123e5b).is_null())) {
                        break '__lbl_DATARMNETbf4095f79e;
                    }
                    memcpy(((((DATARMNET8d3c2559ca::__fld_ptr_DATARMNET5700daac01((((&raw mut (DATARMNET2d4b4cfc9e))) as *mut DATARMNET8d3c2559ca))) as *mut in6_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNETbf55123e5b)).saddr)) as *mut in6_addr)) as *const core::ffi::c_void), (16u64));
                    (DATARMNET2d4b4cfc9e).DATARMNET0d956cc77a = (((6 as i32)) as u8);
                } else {
                    break '__lbl_DATARMNETbf4095f79e;
                }
            }
            rcu_read_lock();
            DATARMNET8184934307 = DATARMNETcc0a01df2a((((&raw mut (DATARMNET2d4b4cfc9e))) as *mut DATARMNET8d3c2559ca));
            rcu_read_unlock();
            if (!(!(DATARMNET8184934307).is_null())) {
                break '__lbl_DATARMNETbf4095f79e;
            }
            DATARMNET1a901c3d09 = ((*(DATARMNET8184934307)).DATARMNET7ed5754a5c).DATARMNET9954a624ac;
            if ((((DATARMNET1a901c3d09) as i32)) == ((3 as i32))) {
                break '__lbl_DATARMNETbf4095f79e;
            }
            if !((*(DATARMNET543491eb0f)).dev).is_null() {
                nf_ct_set(DATARMNET543491eb0f, (core::ptr::null_mut::<core::ffi::c_void>() as *mut nf_conn), (((7 as i32)) as u32));
            }
            if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
                DATARMNET86f1f2cdc9__1 = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), (0 as i32), (((20u64)) as i32), (((((&raw mut (DATARMNETbf6548198e__2))) as *mut iphdr)) as *mut core::ffi::c_void))) as *mut iphdr);
                if (!(!(DATARMNET86f1f2cdc9__1).is_null())) {
                    break '__lbl_DATARMNETbf4095f79e;
                }
                if (((((*(DATARMNET86f1f2cdc9__1)).protocol) as i32)) == ((6 as i32))) {
                    break '__lbl_DATARMNET9b3d23a43b;
                }
                if (((((*(DATARMNET86f1f2cdc9__1)).protocol) as i32)) != ((1 as i32))) {
                    break '__lbl_DATARMNETbf4095f79e;
                }
                (DATARMNETa76763310b).DATARMNETdfe430c2d6 = (*(DATARMNET86f1f2cdc9__1)).saddr;
                (DATARMNETa76763310b).DATARMNET2cb607d686 = (*(DATARMNET86f1f2cdc9__1)).daddr;
                (DATARMNETa76763310b).DATARMNET0d956cc77a = (((4 as i32)) as u8);
            } else {
                if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
                    DATARMNETbf55123e5b__3 = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), (0 as i32), (((40u64)) as i32), (((((&raw mut (DATARMNETcf1d9e2c1e__4))) as *mut ipv6hdr)) as *mut core::ffi::c_void))) as *mut ipv6hdr);
                    if (!(!(DATARMNETbf55123e5b__3).is_null())) {
                        break '__lbl_DATARMNETbf4095f79e;
                    }
                    DATARMNET65293f17c4 = (*(DATARMNETbf55123e5b__3)).nexthdr;
                    if ((ipv6_skip_exthdr(((DATARMNET543491eb0f) as *const sk_buff), (((40u64)) as i32), (((&raw mut (DATARMNET65293f17c4))) as *mut u8), (((&raw mut (frag_off))) as *mut u16))) < ((0 as i32))) {
                        break '__lbl_DATARMNETbf4095f79e;
                    }
                    if (((((frag_off) as i32)) != 0) && (((((DATARMNET65293f17c4) as i32)) == ((44 as i32))))) {
                        break '__lbl_DATARMNETbf4095f79e;
                    }
                    if ((((DATARMNET65293f17c4) as i32)) == ((6 as i32))) {
                        break '__lbl_DATARMNET9b3d23a43b;
                    }
                    if ((((DATARMNET65293f17c4) as i32)) != ((58 as i32))) {
                        break '__lbl_DATARMNETbf4095f79e;
                    }
                    memcpy(((((DATARMNET0ca9d8ead7::__fld_ptr_DATARMNET815cbb4bf5((((&raw mut (DATARMNETa76763310b))) as *mut DATARMNET0ca9d8ead7))) as *mut in6_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNETbf55123e5b__3)).saddr)) as *mut in6_addr)) as *const core::ffi::c_void), (16u64));
                    memcpy(((((DATARMNET0ca9d8ead7::__fld_ptr_DATARMNETc3f31215b7((((&raw mut (DATARMNETa76763310b))) as *mut DATARMNET0ca9d8ead7))) as *mut in6_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNETbf55123e5b__3)).daddr)) as *mut in6_addr)) as *const core::ffi::c_void), (16u64));
                    (DATARMNETa76763310b).DATARMNET0d956cc77a = (((6 as i32)) as u8);
                } else {
                    break '__lbl_DATARMNETbf4095f79e;
                }
            }
            rcu_read_lock();
            {
                { {  }; { let __v: *mut DATARMNET4f49486833 = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_990: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((((((&raw mut (DATARMNET5413d6f8ec))) as *mut hlist_head)).wrapping_offset((hash_32((DATARMNETa76763310b).DATARMNET2cb607d686, (((4 as i32)) as u32))) as isize))) as *mut hlist_head))).first)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_990 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET4f49486833) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET4f49486833) }) }; DATARMNET63b1a086d5 = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET4f49486833 = { let mut ____ptr__5: *mut hlist_node = { let mut __UNIQUE_ID_rcu_992: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node))).next)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_992 };
(if !(____ptr__5).is_null() { { {
}
(((((((____ptr__5) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET4f49486833) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET4f49486833) }) }; DATARMNET63b1a086d5 = __v; __v }; }
                    if !(!(DATARMNET63b1a086d5).is_null()) { break '__kf_loop_1; }
                    if (*(DATARMNET63b1a086d5)).DATARMNET1717afebc7 {
                        continue '__kf_loop_1;
                    }
                    if (!(DATARMNET5f3c9ed4da((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET54338da2ff)) as *mut DATARMNET0ca9d8ead7), (((&raw mut (DATARMNETa76763310b))) as *mut DATARMNET0ca9d8ead7)))) {
                        continue '__kf_loop_1;
                    }
                    (*(DATARMNET63b1a086d5)).DATARMNET763f2e5fac = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
                    rcu_read_unlock();
                    break '__lbl_DATARMNETbf4095f79e;
                }
            }
            rcu_read_unlock();
            {
                {
                    (1 as i32);
                    DATARMNETfb0677cc3c = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (DATARMNET820642743b))) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            DATARMNET63b1a086d5 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((96u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((96u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNET4f49486833);
            if (!(!(DATARMNET63b1a086d5).is_null())) {
                spin_unlock_irqrestore((((&raw mut (DATARMNET820642743b))) as *mut spinlock), DATARMNETfb0677cc3c);
                break '__lbl_DATARMNETbf4095f79e;
            }
            INIT_HLIST_NODE((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node));
            memcpy((((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET54338da2ff)) as *mut DATARMNET0ca9d8ead7)) as *mut core::ffi::c_void), (((((&raw mut (DATARMNETa76763310b))) as *mut DATARMNET0ca9d8ead7)) as *const core::ffi::c_void), (36u64));
            (*(DATARMNET63b1a086d5)).DATARMNET7ed5754a5c = (((&raw mut (*(DATARMNET8184934307)).DATARMNET7ed5754a5c)) as *mut DATARMNET8d3c2559ca);
            hlist_add_head_rcu((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node), (((((((&raw mut (DATARMNET5413d6f8ec))) as *mut hlist_head)).wrapping_offset((hash_32((DATARMNETa76763310b).DATARMNET2cb607d686, (((4 as i32)) as u32))) as isize))) as *mut hlist_head));
            if (!((DATARMNETf658004dbc) != 0)) {
                DATARMNETf71ef1b8da = msecs_to_jiffies((((500 as i32)) as u32));
                schedule_delayed_work((((&raw mut (DATARMNET0b04fde883).DATARMNET190b4452e8)) as *mut delayed_work), DATARMNETf71ef1b8da);
            }
            { let __old = DATARMNETf658004dbc; let __nv = (__old).wrapping_add(1); DATARMNETf658004dbc = __nv; __old };
            spin_unlock_irqrestore((((&raw mut (DATARMNET820642743b))) as *mut spinlock), DATARMNETfb0677cc3c);
        } // label: DATARMNETbf4095f79e
        return DATARMNETc9ed97754a(DATARMNET543491eb0f, DATARMNET1a901c3d09);
    } // label: DATARMNET9b3d23a43b
    DATARMNET7ca470d54b(DATARMNET543491eb0f, (((512 as i32)) as u32));
    return DATARMNETc9ed97754a(DATARMNET543491eb0f, DATARMNET1a901c3d09);
    0 as u32
}

// source line 307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET07f0e0f286(mut DATARMNET54338da2ff: *mut DATARMNET0ca9d8ead7) -> *mut DATARMNET8d3c2559ca {
    let mut DATARMNET63b1a086d5: *mut DATARMNET4f49486833 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET4f49486833);
    {
        { {  }; { let __v: *mut DATARMNET4f49486833 = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_994: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((((((&raw mut (DATARMNET5413d6f8ec))) as *mut hlist_head)).wrapping_offset((hash_32((*(DATARMNET54338da2ff)).DATARMNET2cb607d686, (((4 as i32)) as u32))) as isize))) as *mut hlist_head))).first)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_994 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET4f49486833) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET4f49486833) }) }; DATARMNET63b1a086d5 = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET4f49486833 = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_996: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETe8608dd267)) as *mut hlist_node))).next)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_996 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET4f49486833) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET4f49486833) }) }; DATARMNET63b1a086d5 = __v; __v }; }
            if !(!(DATARMNET63b1a086d5).is_null()) { break '__kf_loop_1; }
            if (*(DATARMNET63b1a086d5)).DATARMNET1717afebc7 {
                continue '__kf_loop_1;
            }
            if (!(DATARMNET5f3c9ed4da((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET54338da2ff)) as *mut DATARMNET0ca9d8ead7), DATARMNET54338da2ff))) {
                continue '__kf_loop_1;
            }
            return (*(DATARMNET63b1a086d5)).DATARMNET7ed5754a5c;
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET8d3c2559ca);
}

// source line 313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETf4e1a29dbc() {
    cancel_delayed_work_sync((((&raw mut (DATARMNET0b04fde883).DATARMNET190b4452e8)) as *mut delayed_work));
    (DATARMNET0b04fde883).DATARMNETcd94e0d3c7 = ((1 as i32)) != 0;
    schedule_delayed_work((((&raw mut (DATARMNET0b04fde883).DATARMNET190b4452e8)) as *mut delayed_work), (0 as u64));
    cancel_delayed_work_sync((((&raw mut (DATARMNET0b04fde883).DATARMNET190b4452e8)) as *mut delayed_work));
}

// source line 317
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET6f73df41cd(mut DATARMNET543491eb0f: *mut sk_buff) {
    let mut protocol: i32 = 0 as i32;
    let mut DATARMNET3396919a68: *mut DATARMNETe117226f58 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETe117226f58);
    let mut __UNIQUE_ID_rcu_998: *mut DATARMNETe117226f58 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETe117226f58);
    let mut DATARMNET86f1f2cdc9: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    let mut DATARMNETbf6548198e: iphdr = core::mem::zeroed::<iphdr>();
    let mut DATARMNETbf55123e5b: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
    let mut DATARMNETcf1d9e2c1e: ipv6hdr = core::mem::zeroed::<ipv6hdr>();
    '__lbl_DATARMNET9573fcc9c6: {
        protocol = ((1 as i32)).wrapping_neg();
        DATARMNET3396919a68 = { let mut __UNIQUE_ID_rcu_998: *mut DATARMNETe117226f58 = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (DATARMNETcde6e442f5))) as *mut *mut DATARMNETe117226f58)) as *const *mut DATARMNETe117226f58)) as *const *mut DATARMNETe117226f58) };
{
}
__UNIQUE_ID_rcu_998 };
        if (!(!(DATARMNET3396919a68).is_null())) {
            return;
        }
        if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
            DATARMNET86f1f2cdc9 = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), (0 as i32), (((20u64)) as i32), (((((&raw mut (DATARMNETbf6548198e))) as *mut iphdr)) as *mut core::ffi::c_void))) as *mut iphdr);
            if (!(!(DATARMNET86f1f2cdc9).is_null())) {
                return;
            }
            if ((((((((iphdr::__bf_get_version(((DATARMNET86f1f2cdc9) as *const iphdr))) as i32)) != ((((*(DATARMNET3396919a68)).DATARMNET0d956cc77a) as i32)))) && ((((*(DATARMNET86f1f2cdc9)).saddr) != (DATARMNETe117226f58::__fld_get_DATARMNETdfe430c2d6(((DATARMNET3396919a68) as *const DATARMNETe117226f58))))))) && ((((*(DATARMNET86f1f2cdc9)).daddr) != (DATARMNETe117226f58::__fld_get_DATARMNET2cb607d686(((DATARMNET3396919a68) as *const DATARMNETe117226f58)))))) {
                return;
            }
            protocol = (((*(DATARMNET86f1f2cdc9)).protocol) as i32);
        } else {
            if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
                DATARMNETbf55123e5b = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), (0 as i32), (((40u64)) as i32), (((((&raw mut (DATARMNETcf1d9e2c1e))) as *mut ipv6hdr)) as *mut core::ffi::c_void))) as *mut ipv6hdr);
                if (!(!(DATARMNETbf55123e5b).is_null())) {
                    return;
                }
                if ((((((((ipv6hdr::__bf_get_version(((DATARMNETbf55123e5b) as *const ipv6hdr))) as i32)) != ((((*(DATARMNET3396919a68)).DATARMNET0d956cc77a) as i32)))) && ((ipv6_addr_cmp((((((&raw mut (*(DATARMNETbf55123e5b)).saddr)) as *mut in6_addr)) as *const in6_addr), (((((&raw mut (*(DATARMNET3396919a68)).DATARMNET815cbb4bf5)) as *mut in6_addr)) as *const in6_addr))) != 0))) && ((ipv6_addr_cmp((((((&raw mut (*(DATARMNETbf55123e5b)).daddr)) as *mut in6_addr)) as *const in6_addr), (((((&raw mut (*(DATARMNET3396919a68)).DATARMNETc3f31215b7)) as *mut in6_addr)) as *const in6_addr))) != 0)) {
                    return;
                }
                protocol = (((*(DATARMNETbf55123e5b)).nexthdr) as i32);
            }
        }
        if ((protocol) == ((17 as i32))) {
            if (((((((*(udp_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).source) as i32)) == ((((*(DATARMNET3396919a68)).DATARMNET08e913477e) as i32)))) && ((((((*(udp_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).dest) as i32)) == ((((*(DATARMNET3396919a68)).DATARMNETda7f7fa492) as i32))))) {
                break '__lbl_DATARMNET9573fcc9c6;
            }
        }
        return;
    } // label: DATARMNET9573fcc9c6
    (*(DATARMNET543491eb0f)).priority = (((2607612160 as i64)) as u32);
    DATARMNET5ca94dbc3c((((21 as i32)) as u32));
}

// source line 339
unsafe extern "C" fn DATARMNETd2f80b03ce(mut DATARMNET89946cec52: *mut *mut sk_buff) -> u32 {
    let mut DATARMNET00dcb79bc4: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    if (((((!(!(DATARMNET89946cec52).is_null()))) || ((!(!((*(DATARMNET89946cec52))).is_null()))))) || ((!(!((*((*(DATARMNET89946cec52)))).dev).is_null())))) {
        return (((3 as i32)) as u32);
    }
    DATARMNET00dcb79bc4 = (*((*(DATARMNET89946cec52)))).dev;
    if (!((DATARMNETaba2beb199((((((&raw mut (*(DATARMNET00dcb79bc4)).name)) as *mut u8)) as *const u8), ((b"r_rmnet_data\0".as_ptr()) as *const u8), (((12 as i32)) as u64))) != 0)) {
        return DATARMNET68fe094884(DATARMNET89946cec52);
    }
    if (!((DATARMNETaba2beb199((((((&raw mut (*(DATARMNET00dcb79bc4)).name)) as *mut u8)) as *const u8), ((DATARMNETe447822105()) as *const u8), (((16 as i32)) as u64))) != 0)) {
        return DATARMNET37a92021f9(DATARMNET89946cec52);
    }
    if (!((DATARMNETaba2beb199((((((&raw mut (*(DATARMNET00dcb79bc4)).name)) as *mut u8)) as *const u8), ((DATARMNET934406764d()) as *const u8), (((16 as i32)) as u64))) != 0)) {
        return DATARMNET37a92021f9(DATARMNET89946cec52);
    }
    return (((3 as i32)) as u32);
}

// source line 353
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET333c107558() {
    rmnet_module_hook_register((((&raw const (DATARMNET1928843de7))) as *const rmnet_module_hook_register_info), (((2 as u64)) as i32));
}

// source line 354
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET4c08c7210c() {
    rmnet_module_hook_unregister((((&raw const (DATARMNET1928843de7))) as *const rmnet_module_hook_register_info), (((2 as u64)) as i32));
}

// source line 356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET9f106ed933() -> i32 {
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut (DATARMNET0b04fde883).DATARMNET190b4452e8)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut (DATARMNET0b04fde883).DATARMNET190b4452e8)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (DATARMNET0b04fde883).DATARMNET190b4452e8)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (DATARMNET0b04fde883).DATARMNET190b4452e8)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(DATARMNET8211acc766);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut (DATARMNET0b04fde883).DATARMNET190b4452e8)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    return (0 as i32);
}

// source line 358
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETf56cbaa2b1() -> i32 {
    DATARMNETf4e1a29dbc();
    return (0 as i32);
}

