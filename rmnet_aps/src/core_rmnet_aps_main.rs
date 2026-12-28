// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_aps_main
// Source: qcom/opensource/datarmnet-ext/aps/rmnet_aps_main.c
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
    pub static mut verinfo: [*mut u8; 9] = unsafe { { let mut __init: [*mut u8; 9] = core::mem::zeroed();
__init[0] = ((b"58aa9bee\0".as_ptr()) as *mut u8);
__init[1] = ((b"b079eb7a\0".as_ptr()) as *mut u8);
__init[2] = ((b"8dedc718\0".as_ptr()) as *mut u8);
__init[3] = ((b"65539b84\0".as_ptr()) as *mut u8);
__init[4] = ((b"e218f451\0".as_ptr()) as *mut u8);
__init[5] = ((b"32a6eba9\0".as_ptr()) as *mut u8);
__init[6] = ((b"6905568e\0".as_ptr()) as *mut u8);
__init[7] = ((b"7415921c\0".as_ptr()) as *mut u8);
__init[8] = ((b"9f6681b4\0".as_ptr()) as *mut u8);
__init } };
    pub static __param_arr_verinfo: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((9 as u64)) as u32);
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
    pub static mut DATARMNETe5ef0e617c: *const u8 = ((b"1.4\0".as_ptr()) as *const u8);
    pub static mut DATARMNET2fe4661b82: u16 = 0 as u16;
    pub static mut DATARMNET7d98961cbe: genl_info = unsafe { core::mem::zeroed() };
    pub static mut DATARMNET54b95e4416: bool = false;
    pub static mut DATARMNETfef55eaf9a: u32 = 0 as u32;
    pub static mut DATARMNET9628311a6b: [u8; 5] = unsafe { { let mut __init: [u8; 5] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((6 as i32)) as u8);
__init[2] = (((7 as i32)) as u8);
__init[3] = (((8 as i32)) as u8);
__init[4] = (((9 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNETd7b5a80f84: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut DATARMNET33bd4139f4: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
    pub static mut DATARMNET7520901fb5: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (DATARMNET7520901fb5))) as *mut list_head);
__init.prev = (((&raw mut (DATARMNET7520901fb5))) as *mut list_head);
__init } };
    pub static mut DATARMNETd21629e047: timer_list = unsafe { { let mut __init: timer_list = core::mem::zeroed();
__init.entry.next = (((((16045481047390946048 as u64)) as *mut core::ffi::c_void)) as *mut hlist_node);
__init.function = Some(DATARMNETf844db79d9);
__init.flags = (0 as u32);
__init } };
    pub static mut DATARMNET8e3aef0760: work_struct = unsafe { { let mut __init: work_struct = core::mem::zeroed();
__init.data.counter = (((4503599625273344 as u64)) as i64);
__init.entry.next = (((&raw mut (DATARMNET8e3aef0760).entry)) as *mut list_head);
__init.entry.prev = (((&raw mut (DATARMNET8e3aef0760).entry)) as *mut list_head);
__init.func = Some(DATARMNETd1a02b8188);
__init } };
    pub static mut DATARMNET3481998252: delayed_work = unsafe { { let mut __init: delayed_work = core::mem::zeroed();
__init.work.data.counter = (((4503599625273344 as u64)) as i64);
__init.work.entry.next = (((&raw mut ((DATARMNET3481998252).work).entry)) as *mut list_head);
__init.work.entry.prev = (((&raw mut ((DATARMNET3481998252).work).entry)) as *mut list_head);
__init.work.func = Some(DATARMNET5979020f87);
__init.timer.entry.next = (((((16045481047390946048 as u64)) as *mut core::ffi::c_void)) as *mut hlist_node);
__init.timer.function = Some(delayed_work_timer_fn);
__init.timer.flags = (((2097152 as i32)) as u32);
__init } };
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNETc580548769: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.notifier_call = Some(DATARMNET998f6cbce7);
__init.priority = (2 as i32);
__init } };
    pub static mut DATARMNETe7a1ab1dab: i64 = 0 as i64;
    pub static DATARMNET509284caa6: [rmnet_module_hook_register_info; 2] = unsafe { { let mut __init: [rmnet_module_hook_register_info; 2] = core::mem::zeroed();
__init[0].hooknum = (11 as i32);
__init[0].func = ((DATARMNETe0c7b9d5a4 as *const ()) as *mut core::ffi::c_void);
__init[1].hooknum = (12 as i32);
__init[1].func = ((DATARMNET6ab4bbdaf4 as *const ()) as *mut core::ffi::c_void);
__init } };
    pub static mut DATARMNET147f9b9f22: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut DATARMNETf9422af3b0: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut DATARMNET86e81617f0: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
    pub static mut DATARMNET04583f0705: i32 = 0 as i32;
    pub static mut DATARMNETeb47903253: [DATARMNET837f670f1d; 10] = [unsafe { core::mem::zeroed() }; 10];
    pub static mut inactive_time: u32 = 0 as u32;
    pub static mut DATARMNET6736d5e29d: i64 = 0 as i64;
    pub static mut DATARMNETd4b2cd928c: i64 = 0 as i64;
    pub static DATARMNETbdf157f06a: [rmnet_module_hook_register_info; 2] = unsafe { { let mut __init: [rmnet_module_hook_register_info; 2] = core::mem::zeroed();
__init[0].hooknum = (14 as i32);
__init[0].func = ((DATARMNET71e03e7287 as *const ()) as *mut core::ffi::c_void);
__init[1].hooknum = (15 as i32);
__init[1].func = ((DATARMNETfb7a2ce025 as *const ()) as *mut core::ffi::c_void);
__init } };
    pub static DATARMNETd34b496ea4: kernel_param_ops = unsafe { { let mut __init: kernel_param_ops = core::mem::zeroed();
__init.set = Some(DATARMNET8871996254);
__init.get = Some(param_get_uint);
__init } };
    pub static __param_str_inactive_time: [u8; 14] = [105u8, 110u8, 97u8, 99u8, 116u8, 105u8, 118u8, 101u8, 95u8, 116u8, 105u8, 109u8, 101u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_inactive_time: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_inactive_time))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (DATARMNETd34b496ea4))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (inactive_time))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    pub static mut DATARMNET5500f4ed98: bool = ((1 as i32)) != 0;
    pub static mut DATARMNETb666ba3e85: u32 = 0 as u32;
    pub static mut DATARMNETc3c07e6644: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
    pub static mut DATARMNET5e3c62e3a4: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (DATARMNET5e3c62e3a4))) as *mut list_head);
__init.prev = (((&raw mut (DATARMNET5e3c62e3a4))) as *mut list_head);
__init } };
    pub static mut DATARMNET2d8efce4f0: timer_list = unsafe { { let mut __init: timer_list = core::mem::zeroed();
__init.entry.next = (((((16045481047390946048 as u64)) as *mut core::ffi::c_void)) as *mut hlist_node);
__init.function = Some(DATARMNET2cc15953ac);
__init.flags = (0 as u32);
__init } };
    pub static DATARMNET644887c40e: [rmnet_module_hook_register_info; 1] = unsafe { { let mut __init: [rmnet_module_hook_register_info; 1] = core::mem::zeroed();
__init[0].hooknum = (16 as i32);
__init[0].func = ((DATARMNET5ff569bc33 as *const ()) as *mut core::ffi::c_void);
__init } };
}
use __globals::verinfo;
use __globals::__param_arr_verinfo;
use __globals::__param_str_verinfo;
use __globals::__param_verinfo;
use __globals::DATARMNETe5ef0e617c;
use __globals::DATARMNET2fe4661b82;
use __globals::DATARMNET7d98961cbe;
use __globals::DATARMNET54b95e4416;
use __globals::DATARMNETfef55eaf9a;
use __globals::DATARMNET9628311a6b;
pub use __globals::DATARMNETd7b5a80f84;
use __globals::DATARMNET33bd4139f4;
use __globals::DATARMNET7520901fb5;
use __globals::DATARMNETd21629e047;
use __globals::DATARMNET8e3aef0760;
use __globals::DATARMNET3481998252;
use __globals::DATARMNETc580548769;
use __globals::DATARMNETe7a1ab1dab;
use __globals::DATARMNET509284caa6;
use __globals::DATARMNET147f9b9f22;
use __globals::DATARMNETf9422af3b0;
use __globals::DATARMNET86e81617f0;
use __globals::DATARMNET04583f0705;
use __globals::DATARMNETeb47903253;
use __globals::inactive_time;
use __globals::DATARMNET6736d5e29d;
use __globals::DATARMNETd4b2cd928c;
use __globals::DATARMNETbdf157f06a;
use __globals::DATARMNETd34b496ea4;
use __globals::__param_str_inactive_time;
use __globals::__param_inactive_time;
use __globals::DATARMNET5500f4ed98;
use __globals::DATARMNETb666ba3e85;
use __globals::DATARMNETc3c07e6644;
use __globals::DATARMNET5e3c62e3a4;
use __globals::DATARMNET2d8efce4f0;
use __globals::DATARMNET644887c40e;

core::arch::global_asm!(".globl init_module\n.set init_module, DATARMNET0718a3fa4c");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, DATARMNETff67054ba9");

// source line 91
unsafe extern "C" fn DATARMNET481989429b(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET203a7a0136: *mut DATARMNETf21ed5deb4) -> i32 {
    {
    }
    let mut DATARMNETb65c469a15: i32 = 0 as i32;
    if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
        let mut DATARMNET86f1f2cdc9: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
        let mut DATARMNET8dc568fa4c: iphdr = core::mem::zeroed::<iphdr>();
        DATARMNET86f1f2cdc9 = ((__skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), (0 as i32), (((20u64)) as i32), (((*(DATARMNET543491eb0f)).data) as *const core::ffi::c_void), ((skb_headlen(((DATARMNET543491eb0f) as *const sk_buff))) as i32), (((((&raw mut (DATARMNET8dc568fa4c))) as *mut iphdr)) as *mut core::ffi::c_void))) as *mut iphdr);
        if core::hint::unlikely((((!(!(DATARMNET86f1f2cdc9).is_null()))) || (((((iphdr::__bf_get_ihl(((DATARMNET86f1f2cdc9) as *const iphdr))) as i32)) < ((5 as i32)))))) {
            return ((22 as i32)).wrapping_neg();
        }
        if core::hint::unlikely(ip_is_fragment(((DATARMNET86f1f2cdc9) as *const iphdr))) {
            (*(DATARMNET203a7a0136)).DATARMNETe419bc836d = (((1 as i32)) as u8);
            (*(DATARMNET203a7a0136)).DATARMNETd43be7664c = (((!(((((((*(DATARMNET86f1f2cdc9)).frag_off) as i32)) & ((((((((((65311 as i32)) as u16)) as i32)) as u16)) as i32)))) != 0))) as u8);
        }
        DATARMNETb65c469a15 = ((((iphdr::__bf_get_ihl(((DATARMNET86f1f2cdc9) as *const iphdr))) as i32)) << (((2 as i32)) as u32));
        (*(DATARMNET203a7a0136)).DATARMNET9d758b8e5b = (((4 as i32)) as u8);
        (*(DATARMNET203a7a0136)).DATARMNET06d2413ad2 = (*(DATARMNET86f1f2cdc9)).protocol;
        (*((((&raw mut (*(DATARMNET203a7a0136)).saddr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(DATARMNET86f1f2cdc9)).saddr;
        (*((((&raw mut (*(DATARMNET203a7a0136)).daddr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(DATARMNET86f1f2cdc9)).daddr;
        (*(DATARMNET203a7a0136)).tos = (*(DATARMNET86f1f2cdc9)).tos;
    } else {
        if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
            let mut DATARMNETbf55123e5b: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
            let mut DATARMNET9df40d3f99: ipv6hdr = core::mem::zeroed::<ipv6hdr>();
            let mut frag_off: u16 = (0 as u16);
            let mut nexthdr: u8 = 0 as u8;
            DATARMNETbf55123e5b = ((__skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), (0 as i32), (((40u64)) as i32), (((*(DATARMNET543491eb0f)).data) as *const core::ffi::c_void), ((skb_headlen(((DATARMNET543491eb0f) as *const sk_buff))) as i32), (((((&raw mut (DATARMNET9df40d3f99))) as *mut ipv6hdr)) as *mut core::ffi::c_void))) as *mut ipv6hdr);
            if core::hint::unlikely((!(!(DATARMNETbf55123e5b).is_null()))) {
                return ((22 as i32)).wrapping_neg();
            }
            nexthdr = (*(DATARMNETbf55123e5b)).nexthdr;
            DATARMNETb65c469a15 = ipv6_skip_exthdr(((DATARMNET543491eb0f) as *const sk_buff), (((40u64)) as i32), (((&raw mut (nexthdr))) as *mut u8), (((&raw mut (frag_off))) as *mut u16));
            if core::hint::unlikely(((DATARMNETb65c469a15) < ((0 as i32)))) {
                return ((14 as i32)).wrapping_neg();
            }
            if core::hint::unlikely((frag_off) != 0) {
                (*(DATARMNET203a7a0136)).DATARMNETe419bc836d = (((1 as i32)) as u8);
                (*(DATARMNET203a7a0136)).DATARMNETd43be7664c = (((!((((((frag_off) as i32)) & ((((((((((63743 as i32)) as u16)) as i32)) as u16)) as i32)))) != 0))) as u8);
            }
            (*(DATARMNET203a7a0136)).DATARMNET9d758b8e5b = (((6 as i32)) as u8);
            (*(DATARMNET203a7a0136)).DATARMNET06d2413ad2 = nexthdr;
            memcpy((((((&raw mut (*(DATARMNET203a7a0136)).saddr)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (((*(DATARMNETbf55123e5b)).saddr).in6_u).u6_addr8)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u64));
            memcpy((((((&raw mut (*(DATARMNET203a7a0136)).daddr)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (((*(DATARMNETbf55123e5b)).daddr).in6_u).u6_addr8)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u64));
            (*(DATARMNET203a7a0136)).tos = ip6_tclass(ip6_flowinfo(((DATARMNETbf55123e5b) as *const ipv6hdr)));
            (*(DATARMNET203a7a0136)).DATARMNETe9aad463ce = __fswab32(ip6_flowlabel(((DATARMNETbf55123e5b) as *const ipv6hdr)));
        } else {
            return ((22 as i32)).wrapping_neg();
        }
    }
    if ((((((*(DATARMNET203a7a0136)).DATARMNETe419bc836d) as i32)) != 0) && ((!(((*(DATARMNET203a7a0136)).DATARMNETd43be7664c) != 0)))) {
        return (0 as i32);
    }
    if (((((((*(DATARMNET203a7a0136)).DATARMNET06d2413ad2) as i32)) == ((6 as i32)))) || ((((((*(DATARMNET203a7a0136)).DATARMNET06d2413ad2) as i32)) == ((17 as i32))))) {
        let mut DATARMNET975b252236: *mut DATARMNET6d4c22c781 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6d4c22c781);
        let mut DATARMNET7121c974d6: DATARMNET6d4c22c781 = core::mem::zeroed::<DATARMNET6d4c22c781>();
        DATARMNET975b252236 = ((__skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), DATARMNETb65c469a15, (((4u64)) as i32), (((*(DATARMNET543491eb0f)).data) as *const core::ffi::c_void), ((skb_headlen(((DATARMNET543491eb0f) as *const sk_buff))) as i32), (((((&raw mut (DATARMNET7121c974d6))) as *mut DATARMNET6d4c22c781)) as *mut core::ffi::c_void))) as *mut DATARMNET6d4c22c781);
        if core::hint::unlikely((!(!(DATARMNET975b252236).is_null()))) {
            return ((22 as i32)).wrapping_neg();
        }
        (*(DATARMNET203a7a0136)).sport = ((((__fswab16((*(DATARMNET975b252236)).sport)) as i32)) as u16);
        (*(DATARMNET203a7a0136)).dport = ((((__fswab16((*(DATARMNET975b252236)).dport)) as i32)) as u16);
    }
    return (0 as i32);
}

// source line 133
unsafe extern "C" fn DATARMNET9e7ac83deb(mut DATARMNET9d1b321642: *mut rmnet_frag_descriptor, mut DATARMNET203a7a0136: *mut DATARMNETf21ed5deb4) -> i32 {
    {
    }
    let mut DATARMNETb65c469a15: i32 = 0 as i32;
    let mut data: *mut u8 = ((rmnet_frag_data_ptr(DATARMNET9d1b321642)) as *mut u8);
    if core::hint::unlikely((!(!(data).is_null()))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(data).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((240 as i32)))) == ((64 as i32))) {
        let mut DATARMNET86f1f2cdc9: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
        let mut DATARMNET8dc568fa4c: iphdr = core::mem::zeroed::<iphdr>();
        DATARMNET86f1f2cdc9 = ((rmnet_frag_header_ptr(DATARMNET9d1b321642, (0 as u32), (((20u64)) as u32), (((((&raw mut (DATARMNET8dc568fa4c))) as *mut iphdr)) as *mut core::ffi::c_void))) as *mut iphdr);
        if core::hint::unlikely((((!(!(DATARMNET86f1f2cdc9).is_null()))) || (((((iphdr::__bf_get_ihl(((DATARMNET86f1f2cdc9) as *const iphdr))) as i32)) < ((5 as i32)))))) {
            return ((22 as i32)).wrapping_neg();
        }
        if core::hint::unlikely(ip_is_fragment(((DATARMNET86f1f2cdc9) as *const iphdr))) {
            (*(DATARMNET203a7a0136)).DATARMNETe419bc836d = (((1 as i32)) as u8);
            (*(DATARMNET203a7a0136)).DATARMNETd43be7664c = (((!(((((((*(DATARMNET86f1f2cdc9)).frag_off) as i32)) & ((((((((((65311 as i32)) as u16)) as i32)) as u16)) as i32)))) != 0))) as u8);
        }
        DATARMNETb65c469a15 = ((((iphdr::__bf_get_ihl(((DATARMNET86f1f2cdc9) as *const iphdr))) as i32)) << (((2 as i32)) as u32));
        (*(DATARMNET203a7a0136)).DATARMNET9d758b8e5b = (((4 as i32)) as u8);
        (*(DATARMNET203a7a0136)).DATARMNET06d2413ad2 = (*(DATARMNET86f1f2cdc9)).protocol;
        (*((((&raw mut (*(DATARMNET203a7a0136)).saddr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(DATARMNET86f1f2cdc9)).saddr;
        (*((((&raw mut (*(DATARMNET203a7a0136)).daddr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(DATARMNET86f1f2cdc9)).daddr;
        (*(DATARMNET203a7a0136)).tos = (*(DATARMNET86f1f2cdc9)).tos;
    } else {
        if (((((((*(data).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((240 as i32)))) == ((96 as i32))) {
            let mut DATARMNETbf55123e5b: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
            let mut DATARMNET9df40d3f99: ipv6hdr = core::mem::zeroed::<ipv6hdr>();
            let mut frag_off: u16 = 0 as u16;
            let mut nexthdr: u8 = 0 as u8;
            let mut DATARMNET4ea088426f: bool = false;
            DATARMNETbf55123e5b = ((rmnet_frag_header_ptr(DATARMNET9d1b321642, (0 as u32), (((40u64)) as u32), (((((&raw mut (DATARMNET9df40d3f99))) as *mut ipv6hdr)) as *mut core::ffi::c_void))) as *mut ipv6hdr);
            if core::hint::unlikely((!(!(DATARMNETbf55123e5b).is_null()))) {
                return ((22 as i32)).wrapping_neg();
            }
            nexthdr = (*(DATARMNETbf55123e5b)).nexthdr;
            DATARMNETb65c469a15 = rmnet_frag_ipv6_skip_exthdr(DATARMNET9d1b321642, (((40u64)) as i32), (((&raw mut (nexthdr))) as *mut u8), (((&raw mut (frag_off))) as *mut u16), (((&raw mut (DATARMNET4ea088426f))) as *mut bool));
            if core::hint::unlikely(((DATARMNETb65c469a15) < ((0 as i32)))) {
                return ((14 as i32)).wrapping_neg();
            }
            if core::hint::unlikely((((((frag_off) as i32)) != 0) || ((((DATARMNET4ea088426f) as i32)) != 0))) {
                (*(DATARMNET203a7a0136)).DATARMNETe419bc836d = (((1 as i32)) as u8);
                (*(DATARMNET203a7a0136)).DATARMNETd43be7664c = (((!((((((frag_off) as i32)) & ((((((((((63743 as i32)) as u16)) as i32)) as u16)) as i32)))) != 0))) as u8);
            }
            (*(DATARMNET203a7a0136)).DATARMNET9d758b8e5b = (((6 as i32)) as u8);
            (*(DATARMNET203a7a0136)).DATARMNET06d2413ad2 = nexthdr;
            memcpy((((((&raw mut (*(DATARMNET203a7a0136)).saddr)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (((*(DATARMNETbf55123e5b)).saddr).in6_u).u6_addr8)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u64));
            memcpy((((((&raw mut (*(DATARMNET203a7a0136)).daddr)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (((*(DATARMNETbf55123e5b)).daddr).in6_u).u6_addr8)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u64));
            (*(DATARMNET203a7a0136)).tos = ip6_tclass(ip6_flowinfo(((DATARMNETbf55123e5b) as *const ipv6hdr)));
            (*(DATARMNET203a7a0136)).DATARMNETe9aad463ce = __fswab32(ip6_flowlabel(((DATARMNETbf55123e5b) as *const ipv6hdr)));
        } else {
            return ((22 as i32)).wrapping_neg();
        }
    }
    if ((((((*(DATARMNET203a7a0136)).DATARMNETe419bc836d) as i32)) != 0) && ((!(((*(DATARMNET203a7a0136)).DATARMNETd43be7664c) != 0)))) {
        return (0 as i32);
    }
    if (((((((*(DATARMNET203a7a0136)).DATARMNET06d2413ad2) as i32)) == ((6 as i32)))) || ((((((*(DATARMNET203a7a0136)).DATARMNET06d2413ad2) as i32)) == ((17 as i32))))) {
        let mut DATARMNET975b252236: *mut DATARMNET6d4c22c781 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6d4c22c781);
        let mut DATARMNET7121c974d6: DATARMNET6d4c22c781 = core::mem::zeroed::<DATARMNET6d4c22c781>();
        DATARMNET975b252236 = ((rmnet_frag_header_ptr(DATARMNET9d1b321642, ((DATARMNETb65c469a15) as u32), (((4u64)) as u32), (((((&raw mut (DATARMNET7121c974d6))) as *mut DATARMNET6d4c22c781)) as *mut core::ffi::c_void))) as *mut DATARMNET6d4c22c781);
        if core::hint::unlikely((!(!(DATARMNET975b252236).is_null()))) {
            return ((22 as i32)).wrapping_neg();
        }
        (*(DATARMNET203a7a0136)).sport = ((((__fswab16((*(DATARMNET975b252236)).sport)) as i32)) as u16);
        (*(DATARMNET203a7a0136)).dport = ((((__fswab16((*(DATARMNET975b252236)).dport)) as i32)) as u16);
    }
    return (0 as i32);
}

// source line 175
unsafe extern "C" fn DATARMNETdf0ec0363b(mut DATARMNET8f197b20f6: *mut DATARMNETd51e57e3f4, mut DATARMNET203a7a0136: *mut DATARMNETf21ed5deb4) -> bool {
    if ((*(DATARMNET8f197b20f6)).DATARMNET06d2413ad2) != 0 {
        if (((((*(DATARMNET8f197b20f6)).DATARMNET06d2413ad2) as i32)) == ((253 as i32))) {
            if (((((((*(DATARMNET203a7a0136)).DATARMNET06d2413ad2) as i32)) != ((6 as i32)))) && ((((((*(DATARMNET203a7a0136)).DATARMNET06d2413ad2) as i32)) != ((17 as i32))))) {
                return ((0 as i32)) != 0;
            }
        } else {
            if (((((*(DATARMNET8f197b20f6)).DATARMNET06d2413ad2) as i32)) != ((((*(DATARMNET203a7a0136)).DATARMNET06d2413ad2) as i32))) {
                return ((0 as i32)) != 0;
            }
        }
    }
    if (((((((*(DATARMNET203a7a0136)).DATARMNET06d2413ad2) as i32)) == ((6 as i32)))) || ((((((*(DATARMNET203a7a0136)).DATARMNET06d2413ad2) as i32)) == ((17 as i32))))) {
        if ((((((((*(DATARMNET8f197b20f6)).dport) as i32)) != 0) && ((((((*(DATARMNET8f197b20f6)).dport) as i32)) != ((((*(DATARMNET203a7a0136)).dport) as i32)))))) || (((((((*(DATARMNET8f197b20f6)).sport) as i32)) != 0) && ((((((*(DATARMNET8f197b20f6)).sport) as i32)) != ((((*(DATARMNET203a7a0136)).sport) as i32))))))) {
            return ((0 as i32)) != 0;
        }
    }
    if (((*(DATARMNET8f197b20f6)).DATARMNET61b4abcc9b) == ((2 as i32))) {
        if ((((((((((*(DATARMNET8f197b20f6)).DATARMNET0711bbda6c) as i32)) & ((2 as i32)))) != 0) && ((((*((((&raw mut (*(DATARMNET8f197b20f6)).daddr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != ((*((((&raw mut (*(DATARMNET203a7a0136)).daddr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))))))) || (((((((((*(DATARMNET8f197b20f6)).DATARMNET0711bbda6c) as i32)) & ((1 as i32)))) != 0) && ((((*((((&raw mut (*(DATARMNET8f197b20f6)).saddr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != ((*((((&raw mut (*(DATARMNET203a7a0136)).saddr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))))))) {
            return ((0 as i32)) != 0;
        }
        if ((((((*(DATARMNET8f197b20f6)).tos) as i32)) != 0) && ((((((*(DATARMNET8f197b20f6)).tos) as i32)) != ((((((*(DATARMNET203a7a0136)).tos) as i32)) & ((((*(DATARMNET8f197b20f6)).DATARMNETa400ad4f72) as i32))))))) {
            return ((0 as i32)) != 0;
        }
    } else {
        if (((*(DATARMNET8f197b20f6)).DATARMNET61b4abcc9b) == ((10 as i32))) {
            if ((((((((((*(DATARMNET8f197b20f6)).DATARMNET0711bbda6c) as i32)) & ((2 as i32)))) != 0) && ((memcmp((((((&raw mut (*(DATARMNET8f197b20f6)).daddr)) as *mut u32)) as *const core::ffi::c_void), (((((&raw mut (*(DATARMNET203a7a0136)).daddr)) as *mut u32)) as *const core::ffi::c_void), (((16 as i32)) as u64))) != 0))) || (((((((((*(DATARMNET8f197b20f6)).DATARMNET0711bbda6c) as i32)) & ((1 as i32)))) != 0) && ((memcmp((((((&raw mut (*(DATARMNET8f197b20f6)).saddr)) as *mut u32)) as *const core::ffi::c_void), (((((&raw mut (*(DATARMNET203a7a0136)).saddr)) as *mut u32)) as *const core::ffi::c_void), (((16 as i32)) as u64))) != 0)))) {
                return ((0 as i32)) != 0;
            }
            if ((((((*(DATARMNET8f197b20f6)).tos) as i32)) != 0) && ((((((*(DATARMNET8f197b20f6)).tos) as i32)) != ((((((*(DATARMNET203a7a0136)).tos) as i32)) & ((((*(DATARMNET8f197b20f6)).DATARMNETa400ad4f72) as i32))))))) {
                return ((0 as i32)) != 0;
            }
            if ((((*(DATARMNET8f197b20f6)).DATARMNETe9aad463ce) != 0) && ((((*(DATARMNET8f197b20f6)).DATARMNETe9aad463ce) != ((*(DATARMNET203a7a0136)).DATARMNETe9aad463ce)))) {
                return ((0 as i32)) != 0;
            }
        } else {
            return ((0 as i32)) != 0;
        }
    }
    return ((1 as i32)) != 0;
}

// source line 202
unsafe extern "C" fn DATARMNETfb13c018fc(mut DATARMNET817a8d238c: *mut list_head, mut DATARMNET543491eb0f: *mut sk_buff) -> *mut DATARMNET6fd48c33f6 {
    let mut DATARMNET203a7a0136: DATARMNETf21ed5deb4 = { let mut __init: DATARMNETf21ed5deb4 = core::mem::zeroed();
__init.DATARMNET9d758b8e5b = (0 as u8);
__init };
    let mut DATARMNETaa568481cf: *mut DATARMNET6fd48c33f6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6fd48c33f6);
    let mut DATARMNET8f197b20f6: *mut DATARMNETb356c61ad6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb356c61ad6);
    let mut DATARMNETc9657a740d: bool = ((0 as i32)) != 0;
    {
        { {  }; { let __v: *mut DATARMNET6fd48c33f6 = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(DATARMNET817a8d238c)).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6fd48c33f6) }; DATARMNETaa568481cf = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET6fd48c33f6 = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut ((*(DATARMNETaa568481cf)).DATARMNET14c01d3877).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6fd48c33f6) }; DATARMNETaa568481cf = __v; __v }; }
            if !((((((&raw mut (*(DATARMNETaa568481cf)).DATARMNET14c01d3877)) as *mut list_head)) != (DATARMNET817a8d238c))) { break '__kf_loop_1; }
            DATARMNET8f197b20f6 = { let mut __UNIQUE_ID_rcu_973: *mut DATARMNETb356c61ad6 = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(DATARMNETaa568481cf)).DATARMNET8f197b20f6)) as *mut *mut DATARMNETb356c61ad6)) as *const *mut DATARMNETb356c61ad6)) as *const *mut DATARMNETb356c61ad6) };
{
}
__UNIQUE_ID_rcu_973 };
            if core::hint::unlikely((!(!(DATARMNET8f197b20f6).is_null()))) {
                continue '__kf_loop_1;
            }
            if ((((((((*(DATARMNET8f197b20f6)).DATARMNET54338da2ff).DATARMNET61b4abcc9b) == ((2 as i32)))) && ((((((*(DATARMNET543491eb0f)).protocol) as i32)) != ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32)))))) || (((((((*(DATARMNET8f197b20f6)).DATARMNET54338da2ff).DATARMNET61b4abcc9b) == ((10 as i32)))) && ((((((*(DATARMNET543491eb0f)).protocol) as i32)) != ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))))))) {
                continue '__kf_loop_1;
            }
            if (!(DATARMNETc9657a740d)) {
                if (((DATARMNET481989429b(DATARMNET543491eb0f, (((&raw mut (DATARMNET203a7a0136))) as *mut DATARMNETf21ed5deb4))) != 0) || (((((DATARMNET203a7a0136).DATARMNETe419bc836d) as i32)) != 0)) {
                    break '__kf_loop_1;
                }
                DATARMNETc9657a740d = ((1 as i32)) != 0;
            }
            if DATARMNETdf0ec0363b((((&raw mut (*(DATARMNET8f197b20f6)).DATARMNET54338da2ff)) as *mut DATARMNETd51e57e3f4), (((&raw mut (DATARMNET203a7a0136))) as *mut DATARMNETf21ed5deb4)) {
                return DATARMNETaa568481cf;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6fd48c33f6);
}

// source line 217
unsafe extern "C" fn DATARMNET3ed11fdc8d(mut DATARMNET817a8d238c: *mut list_head, mut DATARMNETbb588401ec: u32) -> *mut DATARMNET6fd48c33f6 {
    let mut DATARMNETaa568481cf: *mut DATARMNET6fd48c33f6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6fd48c33f6);
    {
        { {  }; { let __v: *mut DATARMNET6fd48c33f6 = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(DATARMNET817a8d238c)).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6fd48c33f6) }; DATARMNETaa568481cf = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET6fd48c33f6 = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut ((*(DATARMNETaa568481cf)).DATARMNET14c01d3877).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6fd48c33f6) }; DATARMNETaa568481cf = __v; __v }; }
            if !((((((&raw mut (*(DATARMNETaa568481cf)).DATARMNET14c01d3877)) as *mut list_head)) != (DATARMNET817a8d238c))) { break '__kf_loop_1; }
            if ((((*(DATARMNETaa568481cf)).DATARMNET54338da2ff).DATARMNETbb588401ec) == (DATARMNETbb588401ec)) {
                return DATARMNETaa568481cf;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6fd48c33f6);
}

// source line 222
unsafe extern "C" fn DATARMNET1e616c2160(mut DATARMNET817a8d238c: *mut list_head, mut DATARMNETaa568481cf: *mut DATARMNET6fd48c33f6) {
    list_add_rcu((((&raw mut (*(DATARMNETaa568481cf)).DATARMNET14c01d3877)) as *mut list_head), DATARMNET817a8d238c);
    list_add((((&raw mut (*(DATARMNETaa568481cf)).DATARMNETed4d7b4a3c)) as *mut list_head), (((&raw mut (DATARMNET7520901fb5))) as *mut list_head));
    { let __old = DATARMNETfef55eaf9a; let __nv = (__old).wrapping_add(1); DATARMNETfef55eaf9a = __nv; __old };
    if ((*(DATARMNETaa568481cf)).expires) != 0 {
        if (((!((timer_pending((((((&raw mut (DATARMNETd21629e047))) as *mut timer_list)) as *const timer_list))) != 0))) || (((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && ((((((((*(DATARMNETaa568481cf)).expires).wrapping_sub((DATARMNETd21629e047).expires))) as i64)) < ((0 as i64))))))) {
            mod_timer((((&raw mut (DATARMNETd21629e047))) as *mut timer_list), (*(DATARMNETaa568481cf)).expires);
        }
    }
}

// source line 231
unsafe extern "C" fn DATARMNET7fa3dd63cb(mut DATARMNETaa568481cf: *mut DATARMNET6fd48c33f6) {
    let mut DATARMNET8f197b20f6: *mut DATARMNETb356c61ad6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb356c61ad6);
    list_del_rcu((((&raw mut (*(DATARMNETaa568481cf)).DATARMNET14c01d3877)) as *mut list_head));
    list_del((((&raw mut (*(DATARMNETaa568481cf)).DATARMNETed4d7b4a3c)) as *mut list_head));
    if core::hint::likely((DATARMNETfef55eaf9a) != 0) {
        { let __old = DATARMNETfef55eaf9a; let __nv = (__old).wrapping_sub(1); DATARMNETfef55eaf9a = __nv; __old };
    }
    if (!((DATARMNETfef55eaf9a) != 0)) {
        timer_delete((((&raw mut (DATARMNETd21629e047))) as *mut timer_list));
    }
    DATARMNET8f197b20f6 = { let mut __UNIQUE_ID_rcu_977: *mut DATARMNETb356c61ad6 = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(DATARMNETaa568481cf)).DATARMNET8f197b20f6)) as *mut *mut DATARMNETb356c61ad6)) as *const *mut DATARMNETb356c61ad6)) as *const *mut DATARMNETb356c61ad6) };
{
}
__UNIQUE_ID_rcu_977 };
    if !(DATARMNET8f197b20f6).is_null() {
        { let mut _r_a_p__v: u64 = (0 as u64);
if ((((1 as i32)) != 0) && (((_r_a_p__v) == ((0 as u64))))) {
    {
        {
        }
    }
    {
        core::ptr::write_volatile(((((((&raw mut (*(DATARMNETaa568481cf)).DATARMNET8f197b20f6)) as *mut *mut DATARMNETb356c61ad6)) as *mut *mut DATARMNETb356c61ad6)) as *mut *mut DATARMNETb356c61ad6, ((_r_a_p__v) as *mut DATARMNETb356c61ad6));
    }
} else {
    {
    }
    {
        let mut __p: *mut *mut DATARMNETb356c61ad6 = (((&raw mut (*(DATARMNETaa568481cf)).DATARMNET8f197b20f6)) as *mut *mut DATARMNETb356c61ad6);
        let mut __u: __anon_rec_dd4ed5a69711 = { let mut __init: __anon_rec_dd4ed5a69711 = core::mem::zeroed();
__init.__val = ((_r_a_p__v) as *mut DATARMNETb356c61ad6);
__init };
        {
            {
            }
        }
        kasan_check_write(((__p) as *const core::ffi::c_void), (((8u64)) as u32));
        {
            __kabi_asm_rmnet_aps_rmnet_aps_main_1(((__p) as *mut (*mut core::ffi::c_void)), (*((((((&raw mut (__u).__c)) as *mut u8)) as *mut u64))));
        }
    }
}
 };
        {
            let mut ___p: *mut DATARMNETb356c61ad6 = (*(DATARMNETaa568481cf)).DATARMNET8f197b20f6;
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
    {
        let mut ___p: *mut DATARMNET6fd48c33f6 = DATARMNETaa568481cf;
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

// source line 242
unsafe extern "C" fn DATARMNET9ac8a34003() {
    let mut DATARMNETaa568481cf: *mut DATARMNET6fd48c33f6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6fd48c33f6);
    let mut DATARMNET0386f6f82a: *mut DATARMNET6fd48c33f6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6fd48c33f6);
    {
        { { let __v: *mut DATARMNET6fd48c33f6 = { {
}
((((((((*((((&raw mut (DATARMNET7520901fb5))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6fd48c33f6) }; DATARMNETaa568481cf = __v; __v }; { let __v: *mut DATARMNET6fd48c33f6 = { {
}
(((((((((*(DATARMNETaa568481cf)).DATARMNETed4d7b4a3c).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6fd48c33f6) }; DATARMNET0386f6f82a = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut DATARMNET6fd48c33f6 = DATARMNET0386f6f82a; DATARMNETaa568481cf = __v; __v }; { let __v: *mut DATARMNET6fd48c33f6 = { {
}
(((((((((*(DATARMNET0386f6f82a)).DATARMNETed4d7b4a3c).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6fd48c33f6) }; DATARMNET0386f6f82a = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(DATARMNETaa568481cf)).DATARMNETed4d7b4a3c)) as *mut list_head)) as *const list_head), (((((&raw mut (DATARMNET7520901fb5))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            DATARMNET7fa3dd63cb(DATARMNETaa568481cf);
        }
    }
}

// source line 248
unsafe extern "C" fn DATARMNET250448eb06(mut ifindex: i32) {
    let mut DATARMNETaa568481cf: *mut DATARMNET6fd48c33f6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6fd48c33f6);
    let mut DATARMNET0386f6f82a: *mut DATARMNET6fd48c33f6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6fd48c33f6);
    {
        { { let __v: *mut DATARMNET6fd48c33f6 = { {
}
((((((((*((((&raw mut (DATARMNET7520901fb5))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6fd48c33f6) }; DATARMNETaa568481cf = __v; __v }; { let __v: *mut DATARMNET6fd48c33f6 = { {
}
(((((((((*(DATARMNETaa568481cf)).DATARMNETed4d7b4a3c).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6fd48c33f6) }; DATARMNET0386f6f82a = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut DATARMNET6fd48c33f6 = DATARMNET0386f6f82a; DATARMNETaa568481cf = __v; __v }; { let __v: *mut DATARMNET6fd48c33f6 = { {
}
(((((((((*(DATARMNET0386f6f82a)).DATARMNETed4d7b4a3c).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6fd48c33f6) }; DATARMNET0386f6f82a = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(DATARMNETaa568481cf)).DATARMNETed4d7b4a3c)) as *mut list_head)) as *const list_head), (((((&raw mut (DATARMNET7520901fb5))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((*(DATARMNETaa568481cf)).DATARMNET54338da2ff).ifindex) == (((ifindex) as u32))) {
                DATARMNET446f780f19(((*(DATARMNETaa568481cf)).DATARMNET54338da2ff).DATARMNETbb588401ec, (((2 as i32)) as u8));
                DATARMNET7fa3dd63cb(DATARMNETaa568481cf);
            }
        }
    }
}

// source line 257
unsafe extern "C" fn DATARMNETd1a02b8188(mut DATARMNET33110a3ff5: *mut work_struct) {
    let mut DATARMNETaa568481cf: *mut DATARMNET6fd48c33f6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6fd48c33f6);
    let mut DATARMNET0386f6f82a: *mut DATARMNET6fd48c33f6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6fd48c33f6);
    let mut DATARMNET02dfdbc38d: u64 = 0 as u64;
    let mut DATARMNET2cf3deab22: u64 = 0 as u64;
    let mut DATARMNETbb588401ec: u32 = 0 as u32;
    '__lbl_DATARMNETbf4095f79e: {
        DATARMNET02dfdbc38d = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
        DATARMNET2cf3deab22 = DATARMNET02dfdbc38d;
        mutex_lock((((&raw mut (DATARMNETd7b5a80f84))) as *mut mutex));
        if (!(DATARMNET54b95e4416)) {
            break '__lbl_DATARMNETbf4095f79e;
        }
        spin_lock_bh((((&raw mut (DATARMNET33bd4139f4))) as *mut spinlock));
        {
            { { let __v: *mut DATARMNET6fd48c33f6 = { {
}
((((((((*((((&raw mut (DATARMNET7520901fb5))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6fd48c33f6) }; DATARMNETaa568481cf = __v; __v }; { let __v: *mut DATARMNET6fd48c33f6 = { {
}
(((((((((*(DATARMNETaa568481cf)).DATARMNETed4d7b4a3c).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6fd48c33f6) }; DATARMNET0386f6f82a = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut DATARMNET6fd48c33f6 = DATARMNET0386f6f82a; DATARMNETaa568481cf = __v; __v }; { let __v: *mut DATARMNET6fd48c33f6 = { {
}
(((((((((*(DATARMNET0386f6f82a)).DATARMNETed4d7b4a3c).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6fd48c33f6) }; DATARMNET0386f6f82a = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(DATARMNETaa568481cf)).DATARMNETed4d7b4a3c)) as *mut list_head)) as *const list_head), (((((&raw mut (DATARMNET7520901fb5))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (!(((*(DATARMNETaa568481cf)).expires) != 0)) {
                    continue '__kf_loop_1;
                }
                if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((DATARMNET02dfdbc38d).wrapping_sub((*(DATARMNETaa568481cf)).expires))) as i64)) >= ((0 as i64))))) {
                    DATARMNETbb588401ec = ((*(DATARMNETaa568481cf)).DATARMNET54338da2ff).DATARMNETbb588401ec;
                    DATARMNET7fa3dd63cb(DATARMNETaa568481cf);
                    DATARMNET446f780f19(DATARMNETbb588401ec, (((1 as i32)) as u8));
                } else {
                    if ((((DATARMNET2cf3deab22) == (DATARMNET02dfdbc38d))) || (((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && ((((((((*(DATARMNETaa568481cf)).expires).wrapping_sub(DATARMNET2cf3deab22))) as i64)) < ((0 as i64))))))) {
                        DATARMNET2cf3deab22 = (*(DATARMNETaa568481cf)).expires;
                    }
                }
            }
        }
        if ((DATARMNET2cf3deab22) != (DATARMNET02dfdbc38d)) {
            mod_timer((((&raw mut (DATARMNETd21629e047))) as *mut timer_list), DATARMNET2cf3deab22);
        }
        spin_unlock_bh((((&raw mut (DATARMNET33bd4139f4))) as *mut spinlock));
    } // label: DATARMNETbf4095f79e
    mutex_unlock((((&raw mut (DATARMNETd7b5a80f84))) as *mut mutex));
}

// source line 274
unsafe extern "C" fn DATARMNETf844db79d9(mut DATARMNET6e4292679f: *mut timer_list) {
    schedule_work((((&raw mut (DATARMNET8e3aef0760))) as *mut work_struct));
}

// source line 276
unsafe extern "C" fn DATARMNET3281082da4(mut DATARMNETaa568481cf: *mut DATARMNET6fd48c33f6) {
    let mut DATARMNET556cdfb5eb: u32 = ((((-1687355392i128) as i32)) as u32);
    if ((((((*(DATARMNETaa568481cf)).DATARMNET54338da2ff).DATARMNET6c2cba039d) as i32)) >= ((5 as i32))) {
        { let __old = DATARMNET556cdfb5eb; let __nv = (__old | ((((*((((&raw mut (DATARMNET9628311a6b))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32))); DATARMNET556cdfb5eb = __nv; __nv };
    } else {
        { let __old = DATARMNET556cdfb5eb; let __nv = (__old | ((((*((((&raw mut (DATARMNET9628311a6b))) as *mut u8)).wrapping_offset((((*(DATARMNETaa568481cf)).DATARMNET54338da2ff).DATARMNET6c2cba039d) as isize))) as u32))); DATARMNET556cdfb5eb = __nv; __nv };
    }
    if (*(DATARMNETaa568481cf)).DATARMNET626c626b74 {
        { let __old = DATARMNET556cdfb5eb; let __nv = (__old | ((((256 as i32)) as u32))); DATARMNET556cdfb5eb = __nv; __nv };
    }
    if (*(DATARMNETaa568481cf)).DATARMNET40bb1d945b {
        { let __old = DATARMNET556cdfb5eb; let __nv = (__old | ((((512 as i32)) as u32))); DATARMNET556cdfb5eb = __nv; __nv };
    }
    (*(DATARMNETaa568481cf)).DATARMNET556cdfb5eb = DATARMNET556cdfb5eb;
}

// source line 285
unsafe extern "C" fn DATARMNET772c0b87c5(mut DATARMNETe823dcf978: *mut core::ffi::c_void, mut DATARMNET9cf7d31274: *const list_head, mut DATARMNET5444bd3b6f: *const list_head) -> i32 {
    let mut DATARMNET40e125212a: *mut DATARMNET6fd48c33f6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6fd48c33f6);
    let mut DATARMNETdcaff77beb: *mut DATARMNET6fd48c33f6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6fd48c33f6);
    DATARMNET40e125212a = { {
}
(((((((DATARMNET9cf7d31274) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6fd48c33f6) };
    DATARMNETdcaff77beb = { {
}
(((((((DATARMNET5444bd3b6f) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6fd48c33f6) };
    return (((((*(DATARMNET40e125212a)).DATARMNETa27e524d8a) > ((*(DATARMNETdcaff77beb)).DATARMNETa27e524d8a))) as i32);
}

// source line 292
unsafe extern "C" fn DATARMNET5979020f87(mut DATARMNET33110a3ff5: *mut work_struct) {
    let mut DATARMNETaa568481cf: *mut DATARMNET6fd48c33f6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6fd48c33f6);
    let mut DATARMNETf78537d374: u64 = 0 as u64;
    let mut DATARMNETd39b09fa66: u64 = 0 as u64;
    let mut DATARMNETedd419d6e2: u64 = 0 as u64;
    let mut DATARMNETd3eb49eab3: bool = false;
    '__lbl_DATARMNETbf4095f79e: {
        DATARMNETf78537d374 = (0 as u64);
        DATARMNETd39b09fa66 = (0 as u64);
        DATARMNETd3eb49eab3 = ((0 as i32)) != 0;
        mutex_lock((((&raw mut (DATARMNETd7b5a80f84))) as *mut mutex));
        if (!(DATARMNET54b95e4416)) {
            break '__lbl_DATARMNETbf4095f79e;
        }
        spin_lock_bh((((&raw mut (DATARMNET33bd4139f4))) as *mut spinlock));
        list_sort((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (DATARMNET7520901fb5))) as *mut list_head), Some(DATARMNET772c0b87c5));
        {
            DATARMNETaa568481cf = { {
}
((((((((*((((&raw mut (DATARMNET7520901fb5))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6fd48c33f6) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET6fd48c33f6 = { {
}
(((((((((*(DATARMNETaa568481cf)).DATARMNETed4d7b4a3c).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6fd48c33f6) }; DATARMNETaa568481cf = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(DATARMNETaa568481cf)).DATARMNETed4d7b4a3c)) as *mut list_head)) as *const list_head), (((((&raw mut (DATARMNET7520901fb5))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((*(DATARMNETaa568481cf)).DATARMNET54338da2ff).DATARMNET626c626b74) != 0 {
                    DATARMNETedd419d6e2 = ((DATARMNETf78537d374).wrapping_add((*(DATARMNETaa568481cf)).DATARMNETa27e524d8a));
                    if ((DATARMNETedd419d6e2) < ((((196608000 as i32)) as u64))) {
                        (*(DATARMNETaa568481cf)).DATARMNET626c626b74 = ((1 as i32)) != 0;
                        { let __lp = ((&raw mut (*(DATARMNETaa568481cf)).DATARMNET556cdfb5eb)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u32))); *__lp = __nv; __nv };
                        DATARMNETf78537d374 = DATARMNETedd419d6e2;
                    } else {
                        (*(DATARMNETaa568481cf)).DATARMNET626c626b74 = ((0 as i32)) != 0;
                        { let __lp = ((&raw mut (*(DATARMNETaa568481cf)).DATARMNET556cdfb5eb)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((256 as i32)))) as u32))); *__lp = __nv; __nv };
                    }
                }
                if (((*(DATARMNETaa568481cf)).DATARMNET54338da2ff).DATARMNET40bb1d945b) != 0 {
                    DATARMNETedd419d6e2 = ((DATARMNETd39b09fa66).wrapping_add((*(DATARMNETaa568481cf)).DATARMNETa27e524d8a));
                    if ((DATARMNETedd419d6e2) < ((((78643200 as i32)) as u64))) {
                        (*(DATARMNETaa568481cf)).DATARMNET40bb1d945b = ((1 as i32)) != 0;
                        { let __lp = ((&raw mut (*(DATARMNETaa568481cf)).DATARMNET556cdfb5eb)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((512 as i32)) as u32))); *__lp = __nv; __nv };
                        DATARMNETd39b09fa66 = DATARMNETedd419d6e2;
                    } else {
                        (*(DATARMNETaa568481cf)).DATARMNET40bb1d945b = ((0 as i32)) != 0;
                        { let __lp = ((&raw mut (*(DATARMNETaa568481cf)).DATARMNET556cdfb5eb)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((512 as i32)))) as u32))); *__lp = __nv; __nv };
                    }
                }
                if ((*(DATARMNETaa568481cf)).DATARMNETa27e524d8a) != 0 {
                    DATARMNETd3eb49eab3 = ((1 as i32)) != 0;
                    (*(DATARMNETaa568481cf)).DATARMNETa27e524d8a = (0 as u64);
                }
            }
        }
        spin_unlock_bh((((&raw mut (DATARMNET33bd4139f4))) as *mut spinlock));
    } // label: DATARMNETbf4095f79e
    mutex_unlock((((&raw mut (DATARMNETd7b5a80f84))) as *mut mutex));
    if DATARMNETd3eb49eab3 {
        schedule_delayed_work((((&raw mut (DATARMNET3481998252))) as *mut delayed_work), (((900 as i32)) as u64));
    }
}

// source line 326
unsafe extern "C" fn DATARMNET82d65f9ca6(mut DATARMNET817a8d238c: *mut list_head, mut DATARMNETddcafd8b91: *mut DATARMNET5d4139d9d7) -> i32 {
    let mut DATARMNETaa568481cf: *mut DATARMNET6fd48c33f6 = DATARMNET3ed11fdc8d(DATARMNET817a8d238c, (*(DATARMNETddcafd8b91)).DATARMNETbb588401ec);
    if (((*(DATARMNETddcafd8b91)).cmd) == ((((3 as i32)) as u32))) {
        if !(DATARMNETaa568481cf).is_null() {
            DATARMNET7fa3dd63cb(DATARMNETaa568481cf);
        }
        return (0 as i32);
    }
    if (((((*(DATARMNETddcafd8b91)).cmd) == ((((2 as i32)) as u32)))) && (!(DATARMNETaa568481cf).is_null())) {
        DATARMNET7fa3dd63cb(DATARMNETaa568481cf);
        DATARMNETaa568481cf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6fd48c33f6);
    }
    if (!(!(DATARMNETaa568481cf).is_null())) {
        if ((DATARMNETfef55eaf9a) >= ((((255 as i32)) as u32))) {
            return ((22 as i32)).wrapping_neg();
        }
        DATARMNETaa568481cf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((112u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((112u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNET6fd48c33f6);
        if (!(!(DATARMNETaa568481cf).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        memcpy((((((&raw mut (*(DATARMNETaa568481cf)).DATARMNET54338da2ff)) as *mut DATARMNET5d4139d9d7)) as *mut core::ffi::c_void), ((DATARMNETddcafd8b91) as *const core::ffi::c_void), (20u64));
        (*(DATARMNETaa568481cf)).DATARMNET626c626b74 = (((*(DATARMNETaa568481cf)).DATARMNET54338da2ff).DATARMNET626c626b74) != 0;
        (*(DATARMNETaa568481cf)).DATARMNET40bb1d945b = (((*(DATARMNETaa568481cf)).DATARMNET54338da2ff).DATARMNET40bb1d945b) != 0;
        DATARMNET3281082da4(DATARMNETaa568481cf);
        if ((*(DATARMNETddcafd8b91)).DATARMNET655f822a62) != 0 {
            (*(DATARMNETaa568481cf)).DATARMNETee01ad514b = (((*(DATARMNETddcafd8b91)).DATARMNET655f822a62).wrapping_mul((((300 as i32)) as u32)));
            (*(DATARMNETaa568481cf)).expires = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add((((*(DATARMNETaa568481cf)).DATARMNETee01ad514b) as u64)));
        }
        DATARMNET1e616c2160(DATARMNET817a8d238c, DATARMNETaa568481cf);
    } else {
        spin_lock_bh((((&raw mut (DATARMNET33bd4139f4))) as *mut spinlock));
        memcpy((((((&raw mut (*(DATARMNETaa568481cf)).DATARMNET54338da2ff)) as *mut DATARMNET5d4139d9d7)) as *mut core::ffi::c_void), ((DATARMNETddcafd8b91) as *const core::ffi::c_void), (20u64));
        (*(DATARMNETaa568481cf)).DATARMNET626c626b74 = (((*(DATARMNETaa568481cf)).DATARMNET54338da2ff).DATARMNET626c626b74) != 0;
        (*(DATARMNETaa568481cf)).DATARMNET40bb1d945b = (((*(DATARMNETaa568481cf)).DATARMNET54338da2ff).DATARMNET40bb1d945b) != 0;
        DATARMNET3281082da4(DATARMNETaa568481cf);
        spin_unlock_bh((((&raw mut (DATARMNET33bd4139f4))) as *mut spinlock));
    }
    return (0 as i32);
}

// source line 357
unsafe extern "C" fn DATARMNETbd1d5c8f28(mut DATARMNET54338da2ff: *mut genl_info, mut cmd: u8, mut DATARMNETbc8c3c13e8: i32, mut DATARMNET5d9df1c423: i32, mut DATARMNET8dad72c67a: *mut core::ffi::c_void, mut flags: u32) -> i32 {
    let mut DATARMNET543491eb0f: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNETd7f97e2e5a: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut DATARMNETb14e52a504: i32 = 0 as i32;
    '__lbl_DATARMNETbf4095f79e: {
        DATARMNET543491eb0f = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        if core::hint::unlikely((!(!(DATARMNET54338da2ff).is_null()))) {
            return ((22 as i32)).wrapping_neg();
        }
        DATARMNET543491eb0f = genlmsg_new(((nla_total_size(DATARMNET5d9df1c423)) as u64), flags);
        if (!(!(DATARMNET543491eb0f).is_null())) {
            break '__lbl_DATARMNETbf4095f79e;
        }
        DATARMNETd7f97e2e5a = genlmsg_put(DATARMNET543491eb0f, (0 as u32), (((*(DATARMNET54338da2ff)).snd_seq).wrapping_add((((1 as i32)) as u32))), (((((&raw mut (DATARMNETcdba30eca9))) as *mut genl_family)) as *const genl_family), (0 as i32), cmd);
        if (!(!(DATARMNETd7f97e2e5a).is_null())) {
            break '__lbl_DATARMNETbf4095f79e;
        }
        DATARMNETb14e52a504 = nla_put(DATARMNET543491eb0f, DATARMNETbc8c3c13e8, DATARMNET5d9df1c423, ((DATARMNET8dad72c67a) as *const core::ffi::c_void));
        if (DATARMNETb14e52a504) != 0 {
            break '__lbl_DATARMNETbf4095f79e;
        }
        genlmsg_end(DATARMNET543491eb0f, DATARMNETd7f97e2e5a);
        DATARMNETb14e52a504 = genlmsg_unicast(genl_info_net(((DATARMNET54338da2ff) as *const genl_info)), DATARMNET543491eb0f, (*(DATARMNET54338da2ff)).snd_portid);
        if (DATARMNETb14e52a504) != 0 {
            DATARMNET543491eb0f = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            break '__lbl_DATARMNETbf4095f79e;
        }
        return (0 as i32);
    } // label: DATARMNETbf4095f79e
    if !(DATARMNET543491eb0f).is_null() {
        kfree_skb(DATARMNET543491eb0f);
    }
    return ((14 as i32)).wrapping_neg();
    0 as i32
}

// source line 374
unsafe extern "C" fn DATARMNET446f780f19(mut DATARMNETbb588401ec: u32, mut DATARMNETf8bbe3b0fb: u8) {
    let mut DATARMNETa13fcf9070: DATARMNETca79857d4a = core::mem::zeroed::<DATARMNETca79857d4a>();
    if (!(((DATARMNET7d98961cbe).snd_portid) != 0)) {
        return;
    }
    (DATARMNETa13fcf9070).cmd = (((5 as i32)) as u32);
    (DATARMNETa13fcf9070).DATARMNETe65883bfce = ((DATARMNETf8bbe3b0fb) as u32);
    (DATARMNETa13fcf9070).DATARMNETbb588401ec = DATARMNETbb588401ec;
    if (DATARMNETbd1d5c8f28((((&raw mut (DATARMNET7d98961cbe))) as *mut genl_info), (((1 as i32)) as u8), (2 as i32), (((12u64)) as i32), (((((&raw mut (DATARMNETa13fcf9070))) as *mut DATARMNETca79857d4a)) as *mut core::ffi::c_void), (2080 as u32))) != 0 {
        (DATARMNET7d98961cbe).snd_portid = (0 as u32);
    }
}

// source line 385
unsafe extern "C" fn DATARMNET30dd480cad(mut DATARMNET413e8dcf7b: *mut net_device, mut DATARMNET543491eb0f: *mut sk_buff) {
    let mut DATARMNETaa568481cf: *mut DATARMNET6fd48c33f6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6fd48c33f6);
    let mut aps_cb: *mut DATARMNET758277d429 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET758277d429);
    let mut DATARMNET81b03d6be4: *mut DATARMNETc4743b996e = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETc4743b996e);
    if (((((DATARMNET2fe4661b82) as i32)) != 0) && ((((((*(DATARMNET543491eb0f)).priority) >> (((16 as i32)) as u32))) != (((DATARMNET2fe4661b82) as u32))))) {
        return;
    }
    aps_cb = (((((&raw mut (*(((netdev_priv(((DATARMNET413e8dcf7b) as *const net_device))) as *mut rmnet_priv))).aps_cb)) as *mut u8)) as *mut DATARMNET758277d429);
    DATARMNET81b03d6be4 = { let mut __UNIQUE_ID_rcu_983: *mut DATARMNETc4743b996e = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(aps_cb)).DATARMNETac8d594fb6)) as *mut *mut DATARMNETc4743b996e)) as *const *mut DATARMNETc4743b996e)) as *const *mut DATARMNETc4743b996e) };
{
}
__UNIQUE_ID_rcu_983 };
    if (!(!(DATARMNET81b03d6be4).is_null())) {
        return;
    }
    if (DATARMNET2fe4661b82) != 0 {
        DATARMNETaa568481cf = DATARMNET3ed11fdc8d((((&raw mut (*(DATARMNET81b03d6be4)).DATARMNET46c1c4375f)) as *mut list_head), (*(DATARMNET543491eb0f)).priority);
    } else {
        DATARMNETaa568481cf = DATARMNETfb13c018fc((((&raw mut (*(DATARMNET81b03d6be4)).DATARMNET46c1c4375f)) as *mut list_head), DATARMNET543491eb0f);
    }
    if !(DATARMNETaa568481cf).is_null() {
        spin_lock_bh((((&raw mut (DATARMNET33bd4139f4))) as *mut spinlock));
        (*(DATARMNET543491eb0f)).priority = (*(DATARMNETaa568481cf)).DATARMNET556cdfb5eb;
        (*(DATARMNETaa568481cf)).expires = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add((((*(DATARMNETaa568481cf)).DATARMNETee01ad514b) as u64)));
        { let __lp = ((&raw mut (*(DATARMNETaa568481cf)).DATARMNETa27e524d8a)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(DATARMNET543491eb0f)).len) as u64)); *__lp = __nv; __nv };
        spin_unlock_bh((((&raw mut (DATARMNET33bd4139f4))) as *mut spinlock));
        schedule_delayed_work((((&raw mut (DATARMNET3481998252))) as *mut delayed_work), (((900 as i32)) as u64));
    }
}

// source line 400
unsafe extern "C" fn DATARMNET998f6cbce7(mut DATARMNET272c159b3c: *mut notifier_block, mut DATARMNET9a4761f31c: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut DATARMNET413e8dcf7b: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut aps_cb: *mut DATARMNET758277d429 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET758277d429);
    let mut DATARMNET81b03d6be4: *mut DATARMNETc4743b996e = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETc4743b996e);
    DATARMNET413e8dcf7b = netdev_notifier_info_to_dev(((data) as *const netdev_notifier_info));
    if core::hint::unlikely((!(!(DATARMNET413e8dcf7b).is_null()))) {
        return (0 as i32);
    }
    if (!((!((strncmp((((((&raw mut (*(DATARMNET413e8dcf7b)).name)) as *mut u8)) as *const u8), ((b"rmnet_data\0".as_ptr()) as *const u8), (((10 as i32)) as u64))) != 0)))) {
        return (0 as i32);
    }
    aps_cb = (((((&raw mut (*(((netdev_priv(((DATARMNET413e8dcf7b) as *const net_device))) as *mut rmnet_priv))).aps_cb)) as *mut u8)) as *mut DATARMNET758277d429);
    {
        {
        }
    }
    match ((DATARMNET9a4761f31c) as i128) {
        2 => '__kf_sw_1: {
            (*(aps_cb)).DATARMNET91119c34ed = (0 as u8);
            mutex_lock((((&raw mut (DATARMNETd7b5a80f84))) as *mut mutex));
            DATARMNET250448eb06((*(DATARMNET413e8dcf7b)).ifindex);
            mutex_unlock((((&raw mut (DATARMNETd7b5a80f84))) as *mut mutex));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            mutex_lock((((&raw mut (DATARMNETd7b5a80f84))) as *mut mutex));
            DATARMNET250448eb06((*(DATARMNET413e8dcf7b)).ifindex);
            DATARMNET81b03d6be4 = { let mut __UNIQUE_ID_rcu_986: *mut DATARMNETc4743b996e = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(aps_cb)).DATARMNETac8d594fb6)) as *mut *mut DATARMNETc4743b996e)) as *const *mut DATARMNETc4743b996e)) as *const *mut DATARMNETc4743b996e) };
{
}
__UNIQUE_ID_rcu_986 };
            if !(DATARMNET81b03d6be4).is_null() {
                { let mut __ret_warn_on: i32 = (((!((!((!((list_empty((((((&raw mut (*(DATARMNET81b03d6be4)).DATARMNET46c1c4375f)) as *mut list_head)) as *const list_head))) != 0))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_rmnet_aps_rmnet_aps_main_2();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                { let mut _r_a_p__v: u64 = (0 as u64);
if ((((1 as i32)) != 0) && (((_r_a_p__v) == ((0 as u64))))) {
    {
        {
        }
    }
    {
        core::ptr::write_volatile(((((((&raw mut (*(aps_cb)).DATARMNETac8d594fb6)) as *mut *mut DATARMNETc4743b996e)) as *mut *mut DATARMNETc4743b996e)) as *mut *mut DATARMNETc4743b996e, ((_r_a_p__v) as *mut DATARMNETc4743b996e));
    }
} else {
    {
    }
    {
        let mut __p: *mut *mut DATARMNETc4743b996e = (((&raw mut (*(aps_cb)).DATARMNETac8d594fb6)) as *mut *mut DATARMNETc4743b996e);
        let mut __u: __anon_rec_3f3ff70469ec = { let mut __init: __anon_rec_3f3ff70469ec = core::mem::zeroed();
__init.__val = ((_r_a_p__v) as *mut DATARMNETc4743b996e);
__init };
        {
            {
            }
        }
        kasan_check_write(((__p) as *const core::ffi::c_void), (((8u64)) as u32));
        {
            __kabi_asm_rmnet_aps_rmnet_aps_main_3(((__p) as *mut (*mut core::ffi::c_void)), (*((((((&raw mut (__u).__c)) as *mut u8)) as *mut u64))));
        }
    }
}
 };
                {
                    let mut ___p: *mut DATARMNETc4743b996e = DATARMNET81b03d6be4;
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
            mutex_unlock((((&raw mut (DATARMNETd7b5a80f84))) as *mut mutex));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 417
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET37a9efbbcb(mut DATARMNETaafc1d9519: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET9c5e00ef03: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut DATARMNETddcafd8b91: DATARMNET5d4139d9d7 = core::mem::zeroed::<DATARMNET5d4139d9d7>();
    let mut DATARMNETa13fcf9070: DATARMNETca79857d4a = core::mem::zeroed::<DATARMNETca79857d4a>();
    let mut DATARMNET413e8dcf7b: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut aps_cb: *mut DATARMNET758277d429 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET758277d429);
    let mut DATARMNET81b03d6be4: *mut DATARMNETc4743b996e = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETc4743b996e);
    let mut DATARMNETb14e52a504: i32 = 0 as i32;
    let mut __UNIQUE_ID_rcu_991: *mut DATARMNETc4743b996e = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETc4743b996e);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _r_a_p__v: u64 = 0 as u64;
    let mut __p: *mut *mut DATARMNETc4743b996e = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut DATARMNETc4743b996e);
    let mut __u: __anon_rec_723fde775795 = core::mem::zeroed::<__anon_rec_723fde775795>();
    '__lbl_DATARMNETbf4095f79e: {
        DATARMNET413e8dcf7b = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
        DATARMNETb14e52a504 = ((22 as i32)).wrapping_neg();
        if (!(!(DATARMNET54338da2ff).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        DATARMNET9c5e00ef03 = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((1 as i32)) as isize));
        if (!(!(DATARMNET9c5e00ef03).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        if ((nla_memcpy((((((&raw mut (DATARMNETddcafd8b91))) as *mut DATARMNET5d4139d9d7)) as *mut core::ffi::c_void), ((DATARMNET9c5e00ef03) as *const nlattr), (((20u64)) as i32))) <= ((0 as i32))) {
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (DATARMNETd7b5a80f84))) as *mut mutex));
        if (!(DATARMNET54b95e4416)) {
            break '__lbl_DATARMNETbf4095f79e;
        }
        match (((DATARMNETddcafd8b91).cmd) as i128) {
            1 => '__kf_sw_1: {
                DATARMNET7d98961cbe = (*(DATARMNET54338da2ff));
                DATARMNET9ac8a34003();
                DATARMNET2fe4661b82 = (((DATARMNETddcafd8b91).DATARMNETbb588401ec) as u16);
                DATARMNETb14e52a504 = (0 as i32);
                break '__kf_sw_1;
            },
            2 | 3 | 4 => '__kf_sw_1: {
                if ((DATARMNETddcafd8b91).ifindex) != 0 {
                    DATARMNET413e8dcf7b = dev_get_by_index((((&raw mut (init_net))) as *mut net), (((DATARMNETddcafd8b91).ifindex) as i32));
                }
                if (!(!(DATARMNET413e8dcf7b).is_null())) {
                    break '__kf_sw_1;
                }
                if (!((strncmp((((((&raw mut (*(DATARMNET413e8dcf7b)).name)) as *mut u8)) as *const u8), ((b"rmnet_data\0".as_ptr()) as *const u8), (((10 as i32)) as u64))) != 0)) {
                    aps_cb = (((((&raw mut (*(((netdev_priv(((DATARMNET413e8dcf7b) as *const net_device))) as *mut rmnet_priv))).aps_cb)) as *mut u8)) as *mut DATARMNET758277d429);
                    DATARMNET81b03d6be4 = { let mut __UNIQUE_ID_rcu_991: *mut DATARMNETc4743b996e = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(aps_cb)).DATARMNETac8d594fb6)) as *mut *mut DATARMNETc4743b996e)) as *const *mut DATARMNETc4743b996e)) as *const *mut DATARMNETc4743b996e) };
{
}
__UNIQUE_ID_rcu_991 };
                    if (((!(!(DATARMNET81b03d6be4).is_null()))) && ((((DATARMNETddcafd8b91).cmd) == ((((2 as i32)) as u32))))) {
                        DATARMNET81b03d6be4 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNETc4743b996e);
                        if !(DATARMNET81b03d6be4).is_null() {
                            INIT_LIST_HEAD((((&raw mut (*(DATARMNET81b03d6be4)).DATARMNET46c1c4375f)) as *mut list_head));
                            { let mut _r_a_p__v: u64 = ((DATARMNET81b03d6be4) as u64);
{
    {
    }
    {
        let mut __p: *mut *mut DATARMNETc4743b996e = (((&raw mut (*(aps_cb)).DATARMNETac8d594fb6)) as *mut *mut DATARMNETc4743b996e);
        let mut __u: __anon_rec_723fde775795 = { let mut __init: __anon_rec_723fde775795 = core::mem::zeroed();
__init.__val = ((_r_a_p__v) as *mut DATARMNETc4743b996e);
__init };
        {
            {
            }
        }
        kasan_check_write(((__p) as *const core::ffi::c_void), (((8u64)) as u32));
        {
            __kabi_asm_rmnet_aps_rmnet_aps_main_4(((__p) as *mut (*mut core::ffi::c_void)), (*((((((&raw mut (__u).__c)) as *mut u8)) as *mut u64))));
        }
    }
}
 };
                        } else {
                        }
                    }
                    if !(DATARMNET81b03d6be4).is_null() {
                        DATARMNETb14e52a504 = DATARMNET82d65f9ca6((((&raw mut (*(DATARMNET81b03d6be4)).DATARMNET46c1c4375f)) as *mut list_head), (((&raw mut (DATARMNETddcafd8b91))) as *mut DATARMNET5d4139d9d7));
                    } else {
                    }
                }
                dev_put(DATARMNET413e8dcf7b);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
    } // label: DATARMNETbf4095f79e
    mutex_unlock((((&raw mut (DATARMNETd7b5a80f84))) as *mut mutex));
    (DATARMNETa13fcf9070).cmd = (DATARMNETddcafd8b91).cmd;
    (DATARMNETa13fcf9070).DATARMNETe65883bfce = ((DATARMNETb14e52a504) as u32);
    (DATARMNETa13fcf9070).DATARMNETbb588401ec = (DATARMNETddcafd8b91).DATARMNETbb588401ec;
    DATARMNETb14e52a504 = DATARMNETbd1d5c8f28(DATARMNET54338da2ff, (((1 as i32)) as u8), (2 as i32), (((12u64)) as i32), (((((&raw mut (DATARMNETa13fcf9070))) as *mut DATARMNETca79857d4a)) as *mut core::ffi::c_void), (3264 as u32));
    return DATARMNETb14e52a504;
    0 as i32
}

// source line 458
unsafe extern "C" fn DATARMNET9e18f3d501(mut DATARMNET817a8d238c: *mut list_head, mut DATARMNETddcafd8b91: *mut DATARMNETd51e57e3f4) -> i32 {
    let mut DATARMNETaa568481cf: *mut DATARMNET6fd48c33f6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6fd48c33f6);
    let mut DATARMNET8f197b20f6: *mut DATARMNETb356c61ad6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb356c61ad6);
    DATARMNETaa568481cf = DATARMNET3ed11fdc8d(DATARMNET817a8d238c, (*(DATARMNETddcafd8b91)).DATARMNETbb588401ec);
    if (!(!(DATARMNETaa568481cf).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(DATARMNETddcafd8b91)).cmd) as i128) {
        6 => '__kf_sw_1: {
            DATARMNET8f197b20f6 = { let mut __UNIQUE_ID_rcu_995: *mut DATARMNETb356c61ad6 = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(DATARMNETaa568481cf)).DATARMNET8f197b20f6)) as *mut *mut DATARMNETb356c61ad6)) as *const *mut DATARMNETb356c61ad6)) as *const *mut DATARMNETb356c61ad6) };
{
}
__UNIQUE_ID_rcu_995 };
            if !(DATARMNET8f197b20f6).is_null() {
                return ((22 as i32)).wrapping_neg();
            }
            DATARMNET8f197b20f6 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((144u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((144u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNETb356c61ad6);
            if (!(!(DATARMNET8f197b20f6).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            memcpy((((((&raw mut (*(DATARMNET8f197b20f6)).DATARMNET54338da2ff)) as *mut DATARMNETd51e57e3f4)) as *mut core::ffi::c_void), ((DATARMNETddcafd8b91) as *const core::ffi::c_void), (128u64));
            if (((*(DATARMNET8f197b20f6)).DATARMNET54338da2ff).tos) != 0 {
                if (!((((*(DATARMNET8f197b20f6)).DATARMNET54338da2ff).DATARMNETa400ad4f72) != 0)) {
                    ((*(DATARMNET8f197b20f6)).DATARMNET54338da2ff).DATARMNETa400ad4f72 = (((255 as i32)) as u8);
                }
                { let __lp = ((&raw mut ((*(DATARMNET8f197b20f6)).DATARMNET54338da2ff).tos)) as *mut u8; let __old = *__lp; let __nv = (__old & (((((((*(DATARMNET8f197b20f6)).DATARMNET54338da2ff).DATARMNETa400ad4f72) as i32)) as u8))); *__lp = __nv; __nv };
            }
            { let mut _r_a_p__v: u64 = ((DATARMNET8f197b20f6) as u64);
{
    {
    }
    {
        let mut __p: *mut *mut DATARMNETb356c61ad6 = (((&raw mut (*(DATARMNETaa568481cf)).DATARMNET8f197b20f6)) as *mut *mut DATARMNETb356c61ad6);
        let mut __u: __anon_rec_493fd9290adb = { let mut __init: __anon_rec_493fd9290adb = core::mem::zeroed();
__init.__val = ((_r_a_p__v) as *mut DATARMNETb356c61ad6);
__init };
        {
            {
            }
        }
        kasan_check_write(((__p) as *const core::ffi::c_void), (((8u64)) as u32));
        {
            __kabi_asm_rmnet_aps_rmnet_aps_main_5(((__p) as *mut (*mut core::ffi::c_void)), (*((((((&raw mut (__u).__c)) as *mut u8)) as *mut u64))));
        }
    }
}
 };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 481
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETae6b282c61(mut DATARMNETaafc1d9519: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET9c5e00ef03: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut DATARMNETddcafd8b91: DATARMNETd51e57e3f4 = core::mem::zeroed::<DATARMNETd51e57e3f4>();
    let mut DATARMNETa13fcf9070: DATARMNET15bcb4844b = core::mem::zeroed::<DATARMNET15bcb4844b>();
    let mut DATARMNET413e8dcf7b: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut aps_cb: *mut DATARMNET758277d429 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET758277d429);
    let mut DATARMNET81b03d6be4: *mut DATARMNETc4743b996e = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETc4743b996e);
    let mut DATARMNETb14e52a504: i32 = 0 as i32;
    let mut __UNIQUE_ID_rcu_999: *mut DATARMNETc4743b996e = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETc4743b996e);
    '__lbl_DATARMNETbf4095f79e: {
        DATARMNET413e8dcf7b = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
        DATARMNETb14e52a504 = ((22 as i32)).wrapping_neg();
        if (!(!(DATARMNET54338da2ff).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        DATARMNET9c5e00ef03 = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((5 as i32)) as isize));
        if (!(!(DATARMNET9c5e00ef03).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        if ((nla_memcpy((((((&raw mut (DATARMNETddcafd8b91))) as *mut DATARMNETd51e57e3f4)) as *mut core::ffi::c_void), ((DATARMNET9c5e00ef03) as *const nlattr), (((128u64)) as i32))) <= ((0 as i32))) {
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (DATARMNETd7b5a80f84))) as *mut mutex));
        if (!(DATARMNET54b95e4416)) {
            break '__lbl_DATARMNETbf4095f79e;
        }
        if ((DATARMNETddcafd8b91).ifindex) != 0 {
            DATARMNET413e8dcf7b = dev_get_by_index((((&raw mut (init_net))) as *mut net), (((DATARMNETddcafd8b91).ifindex) as i32));
        }
        if (!(!(DATARMNET413e8dcf7b).is_null())) {
            break '__lbl_DATARMNETbf4095f79e;
        }
        if (!((!((strncmp((((((&raw mut (*(DATARMNET413e8dcf7b)).name)) as *mut u8)) as *const u8), ((b"rmnet_data\0".as_ptr()) as *const u8), (((10 as i32)) as u64))) != 0)))) {
            dev_put(DATARMNET413e8dcf7b);
            break '__lbl_DATARMNETbf4095f79e;
        }
        match (((DATARMNETddcafd8b91).cmd) as i128) {
            6 => '__kf_sw_1: {
                aps_cb = (((((&raw mut (*(((netdev_priv(((DATARMNET413e8dcf7b) as *const net_device))) as *mut rmnet_priv))).aps_cb)) as *mut u8)) as *mut DATARMNET758277d429);
                DATARMNET81b03d6be4 = { let mut __UNIQUE_ID_rcu_999: *mut DATARMNETc4743b996e = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(aps_cb)).DATARMNETac8d594fb6)) as *mut *mut DATARMNETc4743b996e)) as *const *mut DATARMNETc4743b996e)) as *const *mut DATARMNETc4743b996e) };
{
}
__UNIQUE_ID_rcu_999 };
                if !(DATARMNET81b03d6be4).is_null() {
                    DATARMNETb14e52a504 = DATARMNET9e18f3d501((((&raw mut (*(DATARMNET81b03d6be4)).DATARMNET46c1c4375f)) as *mut list_head), (((&raw mut (DATARMNETddcafd8b91))) as *mut DATARMNETd51e57e3f4));
                } else {
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
        dev_put(DATARMNET413e8dcf7b);
    } // label: DATARMNETbf4095f79e
    mutex_unlock((((&raw mut (DATARMNETd7b5a80f84))) as *mut mutex));
    (DATARMNETa13fcf9070).cmd = (DATARMNETddcafd8b91).cmd;
    (DATARMNETa13fcf9070).DATARMNETe65883bfce = ((DATARMNETb14e52a504) as u32);
    (DATARMNETa13fcf9070).DATARMNETbb588401ec = (DATARMNETddcafd8b91).DATARMNETbb588401ec;
    DATARMNETb14e52a504 = DATARMNETbd1d5c8f28(DATARMNET54338da2ff, (((3 as i32)) as u8), (6 as i32), (((12u64)) as i32), (((((&raw mut (DATARMNETa13fcf9070))) as *mut DATARMNET15bcb4844b)) as *mut core::ffi::c_void), (3264 as u32));
    return DATARMNETb14e52a504;
    0 as i32
}

// source line 514
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET1998d09852(mut DATARMNETaafc1d9519: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET9c5e00ef03: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut DATARMNETddcafd8b91: DATARMNET797a5b1493 = core::mem::zeroed::<DATARMNET797a5b1493>();
    let mut DATARMNETa13fcf9070: DATARMNET9a727f81bc = core::mem::zeroed::<DATARMNET9a727f81bc>();
    let mut DATARMNET413e8dcf7b: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut aps_cb: *mut DATARMNET758277d429 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET758277d429);
    let mut DATARMNETb14e52a504: i32 = 0 as i32;
    if (!(!(DATARMNET54338da2ff).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    DATARMNET9c5e00ef03 = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((3 as i32)) as isize));
    if (!(!(DATARMNET9c5e00ef03).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((nla_memcpy((((((&raw mut (DATARMNETddcafd8b91))) as *mut DATARMNET797a5b1493)) as *mut core::ffi::c_void), ((DATARMNET9c5e00ef03) as *const nlattr), (((56u64)) as i32))) <= ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((DATARMNETddcafd8b91).DATARMNETc277c62678) != 0 {
        let mut DATARMNET35f4c14174: i64 = ms_to_ktime((((DATARMNETddcafd8b91).DATARMNETc277c62678) as u64));
        if ((DATARMNETe7a1ab1dab) != (DATARMNET35f4c14174)) {
            DATARMNETe7a1ab1dab = DATARMNET35f4c14174;
        }
    }
    DATARMNET413e8dcf7b = dev_get_by_index((((&raw mut (init_net))) as *mut net), (((DATARMNETddcafd8b91).ifindex) as i32));
    if !(DATARMNET413e8dcf7b).is_null() {
        if (!((strncmp((((((&raw mut (*(DATARMNET413e8dcf7b)).name)) as *mut u8)) as *const u8), ((b"rmnet_data\0".as_ptr()) as *const u8), (((10 as i32)) as u64))) != 0)) {
            aps_cb = (((((&raw mut (*(((netdev_priv(((DATARMNET413e8dcf7b) as *const net_device))) as *mut rmnet_priv))).aps_cb)) as *mut u8)) as *mut DATARMNET758277d429);
            (*(aps_cb)).DATARMNET91119c34ed = (((if ((DATARMNETddcafd8b91).DATARMNETc277c62678) != 0 { (1 as i32) } else { (0 as i32) })) as u8);
        }
        dev_put(DATARMNET413e8dcf7b);
    }
    memset((((((&raw mut (DATARMNETa13fcf9070))) as *mut DATARMNET9a727f81bc)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    (DATARMNETa13fcf9070).ifindex = (DATARMNETddcafd8b91).ifindex;
    DATARMNETb14e52a504 = DATARMNETbd1d5c8f28(DATARMNET54338da2ff, (((2 as i32)) as u8), (4 as i32), (((32u64)) as i32), (((((&raw mut (DATARMNETa13fcf9070))) as *mut DATARMNET9a727f81bc)) as *mut core::ffi::c_void), (3264 as u32));
    return DATARMNETb14e52a504;
}

// source line 540
unsafe extern "C" fn DATARMNETe0c7b9d5a4(mut DATARMNET413e8dcf7b: *mut net_device, mut DATARMNET543491eb0f: *mut sk_buff) {
    let mut aps_cb: *mut DATARMNET758277d429 = (((((&raw mut (*(((netdev_priv(((DATARMNET413e8dcf7b) as *const net_device))) as *mut rmnet_priv))).aps_cb)) as *mut u8)) as *mut DATARMNET758277d429);
    if ((*(aps_cb)).DATARMNET91119c34ed) != 0 {
        (*(skb_hwtstamps(DATARMNET543491eb0f))).hwtstamp = ktime_get_boottime();
    } else {
        (*(skb_hwtstamps(DATARMNET543491eb0f))).hwtstamp = (0 as i64);
    }
    if ({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (DATARMNETfef55eaf9a))) as *mut u32)) as *const u32)) as *const u32) }) != 0 {
        DATARMNET30dd480cad(DATARMNET413e8dcf7b, DATARMNET543491eb0f);
    }
}

// source line 546
unsafe extern "C" fn DATARMNET6ab4bbdaf4(mut DATARMNET413e8dcf7b: *mut net_device, mut DATARMNET543491eb0f: *mut sk_buff) -> i32 {
    let mut aps_cb: *mut DATARMNET758277d429 = (((((&raw mut (*(((netdev_priv(((DATARMNET413e8dcf7b) as *const net_device))) as *mut rmnet_priv))).aps_cb)) as *mut u8)) as *mut DATARMNET758277d429);
    let mut DATARMNET912d2a7edd: i64 = 0 as i64;
    if ((((((((*(aps_cb)).DATARMNET91119c34ed) as i32)) != 0) && (((*(skb_hwtstamps(DATARMNET543491eb0f))).hwtstamp) != 0))) && ((DATARMNETe7a1ab1dab) != 0)) {
        DATARMNET912d2a7edd = ktime_get_boottime();
        if ((((DATARMNET912d2a7edd).wrapping_sub((*(skb_hwtstamps(DATARMNET543491eb0f))).hwtstamp))) > (DATARMNETe7a1ab1dab)) {
            return ((110 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 564
unsafe extern "C" fn DATARMNETd7fae4b1c9(mut DATARMNET80f4138358: *mut seq_file, mut DATARMNETc3d0f72ff1: *mut core::ffi::c_void) -> i32 {
    let mut DATARMNET590c4d44f6: *mut DATARMNET837f670f1d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET837f670f1d);
    let mut DATARMNET3c8f5f41f1: i64 = 0 as i64;
    let mut DATARMNET7d003c10d9: i64 = 0 as i64;
    let mut DATARMNET5c33dbe77d: u8 = 0 as u8;
    let mut DATARMNETa845529338: u8 = 0 as u8;
    let mut DATARMNET35784a722f: u8 = 0 as u8;
    let mut DATARMNETefc9df3df2: i32 = 0 as i32;
    spin_lock_bh((((&raw mut (DATARMNET86e81617f0))) as *mut spinlock));
    if (!((((*((((&raw mut (DATARMNETeb47903253))) as *mut DATARMNET837f670f1d)).wrapping_offset((DATARMNET04583f0705) as isize))).DATARMNET763f2e5fac) != 0)) {
        DATARMNETefc9df3df2 = (0 as i32);
    } else {
        DATARMNETefc9df3df2 = DATARMNET04583f0705;
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            DATARMNET590c4d44f6 = (((((((&raw mut (DATARMNETeb47903253))) as *mut DATARMNET837f670f1d)).wrapping_offset((DATARMNETefc9df3df2) as isize))) as *mut DATARMNET837f670f1d);
            if (!(((*(DATARMNET590c4d44f6)).DATARMNET763f2e5fac) != 0)) {
                break '__kf_loop_1;
            }
            DATARMNET3c8f5f41f1 = ktime_divns((*(DATARMNET590c4d44f6)).DATARMNET763f2e5fac, (1000000000 as i64));
            DATARMNET7d003c10d9 = { let __a: i64 = DATARMNET3c8f5f41f1; let __b: i64 = (((86400 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
            DATARMNET5c33dbe77d = (({ let __a: i64 = { let __a: i64 = DATARMNET3c8f5f41f1; let __b: i64 = (((86400 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }; let __b: i64 = (((3600 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8);
            DATARMNETa845529338 = (({ let __a: i64 = { let __a: i64 = DATARMNET3c8f5f41f1; let __b: i64 = (((3600 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }; let __b: i64 = (((60 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8);
            DATARMNET35784a722f = (({ let __a: i64 = DATARMNET3c8f5f41f1; let __b: i64 = (((60 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
            if ((((((((*(DATARMNET590c4d44f6)).DATARMNET5fe4c722a8).DATARMNET06d2413ad2) as i32)) == ((6 as i32)))) || (((((((*(DATARMNET590c4d44f6)).DATARMNET5fe4c722a8).DATARMNET06d2413ad2) as i32)) == ((17 as i32))))) {
                if ((((((*(DATARMNET590c4d44f6)).DATARMNET5fe4c722a8).DATARMNET9d758b8e5b) as i32)) == ((4 as i32))) {
                    seq_printf(DATARMNET80f4138358, ((b"[%6lld %02d:%02d:%02d] %2u %pI4/%u %pI4/%u\n\0".as_ptr()) as *const u8), DATARMNET7d003c10d9, ((DATARMNET5c33dbe77d) as i32), ((DATARMNETa845529338) as i32), ((DATARMNET35784a722f) as i32), ((((*(DATARMNET590c4d44f6)).DATARMNET5fe4c722a8).DATARMNET06d2413ad2) as i32), (((&raw mut ((*(DATARMNET590c4d44f6)).DATARMNET5fe4c722a8).saddr)) as *mut u32), ((((*(DATARMNET590c4d44f6)).DATARMNET5fe4c722a8).sport) as i32), (((&raw mut ((*(DATARMNET590c4d44f6)).DATARMNET5fe4c722a8).daddr)) as *mut u32), ((((*(DATARMNET590c4d44f6)).DATARMNET5fe4c722a8).dport) as i32));
                } else {
                    seq_printf(DATARMNET80f4138358, ((b"[%6lld %02d:%02d:%02d] %2u %pI6/%u %pI6/%u\n\0".as_ptr()) as *const u8), DATARMNET7d003c10d9, ((DATARMNET5c33dbe77d) as i32), ((DATARMNETa845529338) as i32), ((DATARMNET35784a722f) as i32), ((((*(DATARMNET590c4d44f6)).DATARMNET5fe4c722a8).DATARMNET06d2413ad2) as i32), (((&raw mut ((*(DATARMNET590c4d44f6)).DATARMNET5fe4c722a8).saddr)) as *mut u32), ((((*(DATARMNET590c4d44f6)).DATARMNET5fe4c722a8).sport) as i32), (((&raw mut ((*(DATARMNET590c4d44f6)).DATARMNET5fe4c722a8).daddr)) as *mut u32), ((((*(DATARMNET590c4d44f6)).DATARMNET5fe4c722a8).dport) as i32));
                }
            } else {
                if ((((((*(DATARMNET590c4d44f6)).DATARMNET5fe4c722a8).DATARMNET9d758b8e5b) as i32)) == ((4 as i32))) {
                    seq_printf(DATARMNET80f4138358, ((b"[%6lld %02d:%02d:%02d] %2u %pI4 %pI4\n\0".as_ptr()) as *const u8), DATARMNET7d003c10d9, ((DATARMNET5c33dbe77d) as i32), ((DATARMNETa845529338) as i32), ((DATARMNET35784a722f) as i32), ((((*(DATARMNET590c4d44f6)).DATARMNET5fe4c722a8).DATARMNET06d2413ad2) as i32), (((&raw mut ((*(DATARMNET590c4d44f6)).DATARMNET5fe4c722a8).saddr)) as *mut u32), (((&raw mut ((*(DATARMNET590c4d44f6)).DATARMNET5fe4c722a8).daddr)) as *mut u32));
                } else {
                    seq_printf(DATARMNET80f4138358, ((b"[%6lld %02d:%02d:%02d] %2u %pI6 %pI6\n\0".as_ptr()) as *const u8), DATARMNET7d003c10d9, ((DATARMNET5c33dbe77d) as i32), ((DATARMNETa845529338) as i32), ((DATARMNET35784a722f) as i32), ((((*(DATARMNET590c4d44f6)).DATARMNET5fe4c722a8).DATARMNET06d2413ad2) as i32), (((&raw mut ((*(DATARMNET590c4d44f6)).DATARMNET5fe4c722a8).saddr)) as *mut u32), (((&raw mut ((*(DATARMNET590c4d44f6)).DATARMNET5fe4c722a8).daddr)) as *mut u32));
                }
            }
            if (({ let __old = DATARMNETefc9df3df2; let __nv = (__old).wrapping_add(1); DATARMNETefc9df3df2 = __nv; __nv }) >= ((10 as i32))) {
                DATARMNETefc9df3df2 = (0 as i32);
            }
        }
        if !(((DATARMNETefc9df3df2) != (DATARMNET04583f0705))) { break '__kf_loop_1; }
    }
    spin_unlock_bh((((&raw mut (DATARMNET86e81617f0))) as *mut spinlock));
    return (0 as i32);
}

// source line 609
unsafe extern "C" fn DATARMNET71e03e7287() {
    spin_lock_bh((((&raw mut (DATARMNET86e81617f0))) as *mut spinlock));
    DATARMNETd4b2cd928c = ktime_get_coarse_boottime();
    spin_unlock_bh((((&raw mut (DATARMNET86e81617f0))) as *mut spinlock));
}

// source line 611
unsafe extern "C" fn DATARMNETfb7a2ce025(mut DATARMNET9d1b321642: *mut rmnet_frag_descriptor, mut DATARMNET543491eb0f: *mut sk_buff) {
    let mut DATARMNET203a7a0136: DATARMNETf21ed5deb4 = core::mem::zeroed::<DATARMNETf21ed5deb4>();
    let mut DATARMNET590c4d44f6: *mut DATARMNET837f670f1d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET837f670f1d);
    let mut DATARMNET5711967d6f: i64 = 0 as i64;
    let mut DATARMNET61c2303133: i32 = 0 as i32;
    '__lbl_DATARMNETbf4095f79e: {
        DATARMNET203a7a0136 = { let mut __init: DATARMNETf21ed5deb4 = core::mem::zeroed();
__init.DATARMNET9d758b8e5b = (0 as u8);
__init };
        if (((!(!(DATARMNET9d1b321642).is_null()))) && ((!(!(DATARMNET543491eb0f).is_null())))) {
            return;
        }
        spin_lock_bh((((&raw mut (DATARMNET86e81617f0))) as *mut spinlock));
        if (!((DATARMNET6736d5e29d) != 0)) {
            break '__lbl_DATARMNETbf4095f79e;
        }
        DATARMNET5711967d6f = ktime_get_coarse_boottime();
        if ((((DATARMNET5711967d6f).wrapping_sub(DATARMNETd4b2cd928c))) > (DATARMNET6736d5e29d)) {
            if !(DATARMNET9d1b321642).is_null() {
                DATARMNET61c2303133 = DATARMNET9e7ac83deb(DATARMNET9d1b321642, (((&raw mut (DATARMNET203a7a0136))) as *mut DATARMNETf21ed5deb4));
            } else {
                if !(DATARMNET543491eb0f).is_null() {
                    DATARMNET61c2303133 = DATARMNET481989429b(DATARMNET543491eb0f, (((&raw mut (DATARMNET203a7a0136))) as *mut DATARMNETf21ed5deb4));
                } else {
                    DATARMNET61c2303133 = ((22 as i32)).wrapping_neg();
                }
            }
            if (((DATARMNET61c2303133) != 0) || (((((((DATARMNET203a7a0136).DATARMNETe419bc836d) as i32)) != 0) && ((!(((DATARMNET203a7a0136).DATARMNETd43be7664c) != 0)))))) {
                break '__lbl_DATARMNETbf4095f79e;
            }
            DATARMNET590c4d44f6 = (((((((&raw mut (DATARMNETeb47903253))) as *mut DATARMNET837f670f1d)).wrapping_offset((DATARMNET04583f0705) as isize))) as *mut DATARMNET837f670f1d);
            (*(DATARMNET590c4d44f6)).DATARMNET763f2e5fac = DATARMNET5711967d6f;
            (*(DATARMNET590c4d44f6)).DATARMNET5fe4c722a8 = DATARMNET203a7a0136;
            if (({ let __old = DATARMNET04583f0705; let __nv = (__old).wrapping_add(1); DATARMNET04583f0705 = __nv; __nv }) >= ((10 as i32))) {
                DATARMNET04583f0705 = (0 as i32);
            }
        }
    } // label: DATARMNETbf4095f79e
    spin_unlock_bh((((&raw mut (DATARMNET86e81617f0))) as *mut spinlock));
}

// source line 632
unsafe extern "C" fn DATARMNET8871996254(mut DATARMNETcc6099cb14: *const u8, mut DATARMNETb3ce0fdc63: *const kernel_param) -> i32 {
    let mut DATARMNET3f85732c70: u32 = 0 as u32;
    if (kstrtouint(DATARMNETcc6099cb14, (((10 as i32)) as u32), (((&raw mut (DATARMNET3f85732c70))) as *mut u32))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    spin_lock_bh((((&raw mut (DATARMNET86e81617f0))) as *mut spinlock));
    if (DATARMNET3f85732c70) != 0 {
        DATARMNET6736d5e29d = ms_to_ktime(((((DATARMNET3f85732c70).wrapping_mul((((1000 as i32)) as u32)))) as u64));
        DATARMNETd4b2cd928c = ktime_get_coarse_boottime();
        rmnet_module_hook_register((((&raw const (DATARMNETbdf157f06a))) as *const rmnet_module_hook_register_info), (((2 as u64)) as i32));
    } else {
        DATARMNET6736d5e29d = (0 as i64);
        rmnet_module_hook_unregister_no_sync((((&raw const (DATARMNETbdf157f06a))) as *const rmnet_module_hook_register_info), (((2 as u64)) as i32));
    }
    spin_unlock_bh((((&raw mut (DATARMNET86e81617f0))) as *mut spinlock));
    return param_set_uint(DATARMNETcc6099cb14, DATARMNETb3ce0fdc63);
}

// source line 646
unsafe extern "C" fn DATARMNET519162865c() {
    DATARMNET147f9b9f22 = proc_mkdir(((b"aps\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
    if (!(!(DATARMNET147f9b9f22).is_null())) {
        { {
}
_printk(((b"\x013aps: failed to create proc dir\n\0".as_ptr()) as *const u8)) };
        return;
    }
    DATARMNETf9422af3b0 = proc_create_single_data(((b"dl_activity\0".as_ptr()) as *const u8), (((292 as i32)) as u16), DATARMNET147f9b9f22, Some(DATARMNETd7fae4b1c9), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (!(!(DATARMNETf9422af3b0).is_null())) {
        { {
}
_printk(((b"\x013aps: failed to create dl_activity entry\n\0".as_ptr()) as *const u8)) };
    }
}

// source line 653
unsafe extern "C" fn DATARMNETb4a75cfdea() {
    proc_remove(DATARMNETf9422af3b0);
    proc_remove(DATARMNET147f9b9f22);
}

// source line 663
unsafe extern "C" fn DATARMNET3eadc89edf(mut DATARMNET6f031e7934: u8, mut mux_id: u8, mut DATARMNETc2284e5688: u8, mut DATARMNET40f827eabe: *mut u32) -> i32 {
    let mut DATARMNET543491eb0f: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNET791beb2b4a: *mut DATARMNET548caa01db = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET548caa01db);
    let mut len: u32 = (((48u64)) as u32);
    DATARMNET543491eb0f = alloc_skb(len, (2080 as u32));
    if (!(!(DATARMNET543491eb0f).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(DATARMNET543491eb0f)).protocol = (((((((63744 as i32)) as u16)) as i32)) as u16);
    DATARMNET791beb2b4a = ((skb_put(DATARMNET543491eb0f, len)) as *mut DATARMNET548caa01db);
    memset(((DATARMNET791beb2b4a) as *mut core::ffi::c_void), (0 as i32), ((len) as u64));
    qmap_cmd_hdr::__bf_set_cd_bit((((&raw mut (*(DATARMNET791beb2b4a)).DATARMNET9eab1e957c)) as *mut qmap_cmd_hdr), (((1 as i32)) as u8));
    ((*(DATARMNET791beb2b4a)).DATARMNET9eab1e957c).mux_id = (((if (((DATARMNETc2284e5688) as i32)) != 0 { (255 as i32) } else { ((mux_id) as i32) })) as u8);
    ((*(DATARMNET791beb2b4a)).DATARMNET9eab1e957c).pkt_len = ((((__fswab16(((((((len) as u64)).wrapping_sub((4u64)))) as u16))) as i32)) as u16);
    ((*(DATARMNET791beb2b4a)).DATARMNET9eab1e957c).cmd_name = (((34 as i32)) as u8);
    qmap_cmd_hdr::__bf_set_cmd_type((((&raw mut (*(DATARMNET791beb2b4a)).DATARMNET9eab1e957c)) as *mut qmap_cmd_hdr), (0 as u8));
    ((*(DATARMNET791beb2b4a)).DATARMNET9eab1e957c).tx_id = __fswab32(((rmnet_qmap_next_txid()) as u32));
    (*(DATARMNET791beb2b4a)).DATARMNETde8ef6e56a = (((1 as i32)) as u8);
    (*(DATARMNET791beb2b4a)).DATARMNET6f031e7934 = DATARMNET6f031e7934;
    (*(DATARMNET791beb2b4a)).DATARMNET08e1628d23 = (((if (((DATARMNETc2284e5688) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u8);
    if !(DATARMNET40f827eabe).is_null() {
        (*(DATARMNET40f827eabe)) = ((*(DATARMNET791beb2b4a)).DATARMNET9eab1e957c).tx_id;
    }
    return rmnet_qmap_send(DATARMNET543491eb0f, (((255 as i32)) as u8), ((0 as i32)) != 0);
}

// source line 681
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET5ff569bc33(mut DATARMNET543491eb0f: *mut sk_buff) {
    let mut DATARMNET791beb2b4a: *mut DATARMNET548caa01db = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET548caa01db);
    let mut DATARMNET66942f9c00: *mut DATARMNET321b555862 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET321b555862);
    let mut DATARMNETf7b3d2c1a0: *mut DATARMNET321b555862 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET321b555862);
    let mut DATARMNETa13fcf9070: DATARMNET7fb3ee4333 = core::mem::zeroed::<DATARMNET7fb3ee4333>();
    let mut DATARMNETefc9df3df2: i32 = 0 as i32;
    if (((((*(DATARMNET543491eb0f)).len) as u64)) < ((48u64))) {
        return;
    }
    DATARMNET791beb2b4a = (((*(DATARMNET543491eb0f)).data) as *mut DATARMNET548caa01db);
    if (((((!(!(DATARMNET791beb2b4a).is_null()))) || (((((((*(DATARMNET791beb2b4a)).DATARMNET9eab1e957c).cmd_name) as i32)) != ((34 as i32)))))) || (((((qmap_cmd_hdr::__bf_get_cmd_type((((&raw mut (*(DATARMNET791beb2b4a)).DATARMNET9eab1e957c)) as *const qmap_cmd_hdr))) as i32)) != ((1 as i32))))) {
        return;
    }
    if (((((*(DATARMNET791beb2b4a)).len) as u64)) > ((8 as u64))) {
        return;
    }
    spin_lock_bh((((&raw mut (DATARMNETc3c07e6644))) as *mut spinlock));
    {
        DATARMNETf7b3d2c1a0 = { {
}
((((((((*((((&raw mut (DATARMNET5e3c62e3a4))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET321b555862) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET321b555862 = { {
}
(((((((((*(DATARMNETf7b3d2c1a0)).DATARMNET46c1c4375f).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET321b555862) }; DATARMNETf7b3d2c1a0 = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(DATARMNETf7b3d2c1a0)).DATARMNET46c1c4375f)) as *mut list_head)) as *const list_head), (((((&raw mut (DATARMNET5e3c62e3a4))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(DATARMNETf7b3d2c1a0)).tx_id) == (((*(DATARMNET791beb2b4a)).DATARMNET9eab1e957c).tx_id)) {
                DATARMNET66942f9c00 = DATARMNETf7b3d2c1a0;
                list_del((((&raw mut (*(DATARMNET66942f9c00)).DATARMNET46c1c4375f)) as *mut list_head));
                { let __old = DATARMNETb666ba3e85; let __nv = (__old).wrapping_sub(1); DATARMNETb666ba3e85 = __nv; __old };
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_bh((((&raw mut (DATARMNETc3c07e6644))) as *mut spinlock));
    if !(DATARMNET66942f9c00).is_null() {
        (DATARMNETa13fcf9070).mux_id = ((*(DATARMNET791beb2b4a)).DATARMNET9eab1e957c).mux_id;
        (DATARMNETa13fcf9070).DATARMNET6f031e7934 = (*(DATARMNET791beb2b4a)).DATARMNET6f031e7934;
        (DATARMNETa13fcf9070).DATARMNET08e1628d23 = (*(DATARMNET791beb2b4a)).DATARMNET08e1628d23;
        (DATARMNETa13fcf9070).len = (*(DATARMNET791beb2b4a)).len;
        {
            DATARMNETefc9df3df2 = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = DATARMNETefc9df3df2; let __nv = (__old).wrapping_add(1); DATARMNETefc9df3df2 = __nv; __old }; }
                if !(((DATARMNETefc9df3df2) < ((((DATARMNETa13fcf9070).len) as i32)))) { break '__kf_loop_2; }
                (*((((&raw mut (DATARMNETa13fcf9070).DATARMNETa960d37cad)) as *mut u32)).wrapping_offset((DATARMNETefc9df3df2) as isize)) = __fswab32((*((((&raw mut (*(DATARMNET791beb2b4a)).DATARMNETa960d37cad)) as *mut u32)).wrapping_offset((DATARMNETefc9df3df2) as isize)));
            }
        }
        DATARMNETbd1d5c8f28((((&raw mut (*(DATARMNET66942f9c00)).DATARMNET54338da2ff)) as *mut genl_info), (((4 as i32)) as u8), (7 as i32), (((36u64)) as i32), (((((&raw mut (DATARMNETa13fcf9070))) as *mut DATARMNET7fb3ee4333)) as *mut core::ffi::c_void), (2080 as u32));
        kfree(((DATARMNET66942f9c00) as *const core::ffi::c_void));
    }
}

// source line 707
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET568dffe281(mut DATARMNETaafc1d9519: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET9c5e00ef03: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut DATARMNETddcafd8b91: DATARMNET7fb3ee4333 = core::mem::zeroed::<DATARMNET7fb3ee4333>();
    let mut DATARMNET40f827eabe: u32 = 0 as u32;
    let mut DATARMNET66942f9c00: *mut DATARMNET321b555862 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET321b555862);
    let mut DATARMNETfb1521ef26: u64 = 0 as u64;
    let mut DATARMNETb14e52a504: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_DATARMNETbf2e68b8a3: {
        DATARMNETfb1521ef26 = (0 as u64);
        if (!(!(DATARMNET54338da2ff).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        DATARMNET9c5e00ef03 = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((7 as i32)) as isize));
        if (!(!(DATARMNET9c5e00ef03).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        if ((nla_memcpy((((((&raw mut (DATARMNETddcafd8b91))) as *mut DATARMNET7fb3ee4333)) as *mut core::ffi::c_void), ((DATARMNET9c5e00ef03) as *const nlattr), (((36u64)) as i32))) <= ((0 as i32))) {
            return ((22 as i32)).wrapping_neg();
        }
        spin_lock_bh((((&raw mut (DATARMNETc3c07e6644))) as *mut spinlock));
        if (!(DATARMNET5500f4ed98)) {
            break '__lbl_DATARMNETbf2e68b8a3;
        }
        if ((DATARMNETb666ba3e85) >= ((((5 as i32)) as u32))) {
            break '__lbl_DATARMNETbf2e68b8a3;
        }
        if (DATARMNET3eadc89edf((DATARMNETddcafd8b91).DATARMNET6f031e7934, (DATARMNETddcafd8b91).mux_id, (DATARMNETddcafd8b91).DATARMNET08e1628d23, (((&raw mut (DATARMNET40f827eabe))) as *mut u32))) != 0 {
            break '__lbl_DATARMNETbf2e68b8a3;
        }
        DATARMNET66942f9c00 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((136u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((136u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNET321b555862);
        if (!(!(DATARMNET66942f9c00).is_null())) {
            break '__lbl_DATARMNETbf2e68b8a3;
        }
        (*(DATARMNET66942f9c00)).DATARMNET54338da2ff = (*(DATARMNET54338da2ff));
        (*(DATARMNET66942f9c00)).tx_id = DATARMNET40f827eabe;
        (*(DATARMNET66942f9c00)).expires = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add((((300 as i32)) as u64)));
        if (list_empty((((((&raw mut (DATARMNET5e3c62e3a4))) as *mut list_head)) as *const list_head))) != 0 {
            DATARMNETfb1521ef26 = (*(DATARMNET66942f9c00)).expires;
        }
        list_add((((&raw mut (*(DATARMNET66942f9c00)).DATARMNET46c1c4375f)) as *mut list_head), (((&raw mut (DATARMNET5e3c62e3a4))) as *mut list_head));
        { let __old = DATARMNETb666ba3e85; let __nv = (__old).wrapping_add(1); DATARMNETb666ba3e85 = __nv; __old };
        spin_unlock_bh((((&raw mut (DATARMNETc3c07e6644))) as *mut spinlock));
        if (DATARMNETfb1521ef26) != 0 {
            mod_timer((((&raw mut (DATARMNET2d8efce4f0))) as *mut timer_list), DATARMNETfb1521ef26);
        }
        return (0 as i32);
    } // label: DATARMNETbf2e68b8a3
    spin_unlock_bh((((&raw mut (DATARMNETc3c07e6644))) as *mut spinlock));
    (DATARMNETddcafd8b91).len = (0 as u8);
    DATARMNETb14e52a504 = DATARMNETbd1d5c8f28(DATARMNET54338da2ff, (((4 as i32)) as u8), (7 as i32), (((36u64)) as i32), (((((&raw mut (DATARMNETddcafd8b91))) as *mut DATARMNET7fb3ee4333)) as *mut core::ffi::c_void), (3264 as u32));
    return DATARMNETb14e52a504;
    0 as i32
}

// source line 743
unsafe extern "C" fn DATARMNET2cc15953ac(mut DATARMNET6e4292679f: *mut timer_list) {
    let mut DATARMNET66942f9c00: *mut DATARMNET321b555862 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET321b555862);
    let mut DATARMNETf7b3d2c1a0: *mut DATARMNET321b555862 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET321b555862);
    let mut DATARMNET02dfdbc38d: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
    let mut DATARMNETb7430302d6: bool = ((0 as i32)) != 0;
    spin_lock_bh((((&raw mut (DATARMNETc3c07e6644))) as *mut spinlock));
    {
        { { let __v: *mut DATARMNET321b555862 = { {
}
((((((((*((((&raw mut (DATARMNET5e3c62e3a4))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET321b555862) }; DATARMNET66942f9c00 = __v; __v }; { let __v: *mut DATARMNET321b555862 = { {
}
(((((((((*(DATARMNET66942f9c00)).DATARMNET46c1c4375f).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET321b555862) }; DATARMNETf7b3d2c1a0 = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut DATARMNET321b555862 = DATARMNETf7b3d2c1a0; DATARMNET66942f9c00 = __v; __v }; { let __v: *mut DATARMNET321b555862 = { {
}
(((((((((*(DATARMNETf7b3d2c1a0)).DATARMNET46c1c4375f).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET321b555862) }; DATARMNETf7b3d2c1a0 = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(DATARMNET66942f9c00)).DATARMNET46c1c4375f)) as *mut list_head)) as *const list_head), (((((&raw mut (DATARMNET5e3c62e3a4))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((DATARMNET02dfdbc38d).wrapping_sub((*(DATARMNET66942f9c00)).expires))) as i64)) >= ((0 as i64))))) {
                list_del((((&raw mut (*(DATARMNET66942f9c00)).DATARMNET46c1c4375f)) as *mut list_head));
                kfree(((DATARMNET66942f9c00) as *const core::ffi::c_void));
                { let __old = DATARMNETb666ba3e85; let __nv = (__old).wrapping_sub(1); DATARMNETb666ba3e85 = __nv; __old };
            }
        }
    }
    if (!((list_empty((((((&raw mut (DATARMNET5e3c62e3a4))) as *mut list_head)) as *const list_head))) != 0)) {
        DATARMNETb7430302d6 = ((1 as i32)) != 0;
    }
    spin_unlock_bh((((&raw mut (DATARMNETc3c07e6644))) as *mut spinlock));
    if DATARMNETb7430302d6 {
        mod_timer((((&raw mut (DATARMNET2d8efce4f0))) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add((((300 as i32)) as u64))));
    }
}

// source line 757
unsafe extern "C" fn DATARMNETb3f219d872() {
    let mut DATARMNET66942f9c00: *mut DATARMNET321b555862 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET321b555862);
    let mut DATARMNETf7b3d2c1a0: *mut DATARMNET321b555862 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET321b555862);
    spin_lock_bh((((&raw mut (DATARMNETc3c07e6644))) as *mut spinlock));
    {
        { { let __v: *mut DATARMNET321b555862 = { {
}
((((((((*((((&raw mut (DATARMNET5e3c62e3a4))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET321b555862) }; DATARMNET66942f9c00 = __v; __v }; { let __v: *mut DATARMNET321b555862 = { {
}
(((((((((*(DATARMNET66942f9c00)).DATARMNET46c1c4375f).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET321b555862) }; DATARMNETf7b3d2c1a0 = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut DATARMNET321b555862 = DATARMNETf7b3d2c1a0; DATARMNET66942f9c00 = __v; __v }; { let __v: *mut DATARMNET321b555862 = { {
}
(((((((((*(DATARMNETf7b3d2c1a0)).DATARMNET46c1c4375f).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET321b555862) }; DATARMNETf7b3d2c1a0 = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(DATARMNET66942f9c00)).DATARMNET46c1c4375f)) as *mut list_head)) as *const list_head), (((((&raw mut (DATARMNET5e3c62e3a4))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(DATARMNET66942f9c00)).DATARMNET46c1c4375f)) as *mut list_head));
            kfree(((DATARMNET66942f9c00) as *const core::ffi::c_void));
        }
    }
    DATARMNET5500f4ed98 = ((0 as i32)) != 0;
    DATARMNETb666ba3e85 = (0 as u32);
    spin_unlock_bh((((&raw mut (DATARMNETc3c07e6644))) as *mut spinlock));
}

// source line 765
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn DATARMNET0718a3fa4c() -> i32 {
    let mut DATARMNETb14e52a504: i32 = 0 as i32;
    { {
}
_printk(((b"\x016aps: init (%s)\n\0".as_ptr()) as *const u8), DATARMNETe5ef0e617c) };
    DATARMNETb14e52a504 = DATARMNETcfa8d492f8();
    if (DATARMNETb14e52a504) != 0 {
        { {
}
_printk(((b"\x013aps: failed to register genl family\n\0".as_ptr()) as *const u8)) };
        return DATARMNETb14e52a504;
    }
    register_netdevice_notifier((((&raw mut (DATARMNETc580548769))) as *mut notifier_block));
    rmnet_module_hook_register((((&raw const (DATARMNET509284caa6))) as *const rmnet_module_hook_register_info), (((2 as u64)) as i32));
    rmnet_module_hook_register((((&raw const (DATARMNET644887c40e))) as *const rmnet_module_hook_register_info), (((1 as u64)) as i32));
    mutex_lock((((&raw mut (DATARMNETd7b5a80f84))) as *mut mutex));
    DATARMNET54b95e4416 = ((1 as i32)) != 0;
    mutex_unlock((((&raw mut (DATARMNETd7b5a80f84))) as *mut mutex));
    DATARMNET519162865c();
    return (0 as i32);
}

// source line 776
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn DATARMNETff67054ba9() {
    DATARMNETb4a75cfdea();
    rmnet_module_hook_unregister_no_sync((((&raw const (DATARMNETbdf157f06a))) as *const rmnet_module_hook_register_info), (((2 as u64)) as i32));
    rmnet_module_hook_unregister_no_sync((((&raw const (DATARMNET644887c40e))) as *const rmnet_module_hook_register_info), (((1 as u64)) as i32));
    rmnet_module_hook_unregister((((&raw const (DATARMNET509284caa6))) as *const rmnet_module_hook_register_info), (((2 as u64)) as i32));
    mutex_lock((((&raw mut (DATARMNETd7b5a80f84))) as *mut mutex));
    DATARMNET54b95e4416 = ((0 as i32)) != 0;
    DATARMNET9ac8a34003();
    mutex_unlock((((&raw mut (DATARMNETd7b5a80f84))) as *mut mutex));
    DATARMNET446f780f19((0 as u32), (((3 as i32)) as u8));
    cancel_delayed_work_sync((((&raw mut (DATARMNET3481998252))) as *mut delayed_work));
    timer_delete_sync((((&raw mut (DATARMNETd21629e047))) as *mut timer_list));
    cancel_work_sync((((&raw mut (DATARMNET8e3aef0760))) as *mut work_struct));
    DATARMNETb3f219d872();
    timer_delete_sync((((&raw mut (DATARMNET2d8efce4f0))) as *mut timer_list));
    unregister_netdevice_notifier((((&raw mut (DATARMNETc580548769))) as *mut notifier_block));
    DATARMNETca7606cfd1();
}

