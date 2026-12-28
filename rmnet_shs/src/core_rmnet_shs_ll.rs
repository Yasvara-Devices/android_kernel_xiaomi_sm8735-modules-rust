// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_shs_ll
// Source: qcom/opensource/datarmnet-ext/shs/rmnet_shs_ll.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_rmnet_shs_t1_trace_print_icmp_rx"]
    fn trace_print_icmp_rx(skb: *mut sk_buff, ip_proto: u16, r#type: u8, sequence: u16, saddr: *const u8, daddr: *const u8);
    #[link_name = "__kabi_wrap_rmnet_shs_t1_trace_print_icmp_rx_enabled"]
    fn trace_print_icmp_rx_enabled() -> bool;
    #[link_name = "__kabi_wrap_rmnet_shs_t1_trace_rmnet_shs_low"]
    fn trace_rmnet_shs_low(func: u8, evt: u8, uint1: u32, uint2: u32, ulong1: u64, ulong2: u64, ptr1: *mut core::ffi::c_void, ptr2: *mut core::ffi::c_void);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut DATARMNET58fe8ac797: [hlist_head; 512] = unsafe { { let mut __init: [hlist_head; 512] = core::mem::zeroed();
{ let mut __ri_1: usize = 0; while __ri_1 <= 511 {
__init[__ri_1].first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
__ri_1 += 1; } }
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET5750992efb: [hlist_head; 512] = unsafe { { let mut __init: [hlist_head; 512] = core::mem::zeroed();
{ let mut __ri_1: usize = 0; while __ri_1 <= 511 {
__init[__ri_1].first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
__ri_1 += 1; } }
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNETd83ee17944: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET148e775ece: [DATARMNETe600c5b727; 8] = [unsafe { core::mem::zeroed() }; 8];
    #[unsafe(no_mangle)]
    pub static mut DATARMNETefe3dcad0a: u32 = (0 as u32);
    pub static __param_str_DATARMNETefe3dcad0a: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 101u8, 102u8, 101u8, 51u8, 100u8, 99u8, 97u8, 100u8, 48u8, 97u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNETefe3dcad0a: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNETefe3dcad0a))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNETefe3dcad0a))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET75ae82094a: u32 = (0 as u32);
    pub static __param_str_DATARMNET75ae82094a: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 55u8, 53u8, 97u8, 101u8, 56u8, 50u8, 48u8, 57u8, 52u8, 97u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET75ae82094a: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNET75ae82094a))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNET75ae82094a))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
}
pub use __globals::DATARMNET58fe8ac797;
pub use __globals::DATARMNET5750992efb;
pub use __globals::DATARMNETd83ee17944;
pub use __globals::DATARMNET148e775ece;
pub use __globals::DATARMNETefe3dcad0a;
use __globals::__param_str_DATARMNETefe3dcad0a;
use __globals::__param_DATARMNETefe3dcad0a;
pub use __globals::DATARMNET75ae82094a;
use __globals::__param_str_DATARMNET75ae82094a;
use __globals::__param_DATARMNET75ae82094a;

// source line 58
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETf4aefff4c2(mut skb: *mut sk_buff) -> i32 {
    let mut DATARMNETbd864aa442: i32 = 0 as i32;
    let mut ip4h: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    let mut DATARMNETc00baf31c3: iphdr = core::mem::zeroed::<iphdr>();
    let mut ip6h: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
    let mut DATARMNETcf1d9e2c1e: ipv6hdr = core::mem::zeroed::<ipv6hdr>();
    let mut DATARMNET7b34b7b5be: *const ipv6_opt_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *const ipv6_opt_hdr);
    let mut DATARMNET1688a97aa4: ipv6_opt_hdr = core::mem::zeroed::<ipv6_opt_hdr>();
    let mut saddr: [u8; 48] = core::mem::zeroed::<[u8; 48]>();
    let mut daddr: [u8; 48] = core::mem::zeroed::<[u8; 48]>();
    let mut ip_proto: u16 = 0 as u16;
    let mut sequence: u16 = 0 as u16;
    let mut r#type: u8 = 0 as u8;
    let mut icmphdr: *mut icmphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icmphdr);
    let mut DATARMNET5aa29a2264: icmphdr = core::mem::zeroed::<icmphdr>();
    let mut saddr__1: [u8; 48] = core::mem::zeroed::<[u8; 48]>();
    let mut daddr__2: [u8; 48] = core::mem::zeroed::<[u8; 48]>();
    let mut ip_proto__3: u16 = 0 as u16;
    let mut sequence__4: u16 = 0 as u16;
    let mut r#type__5: u8 = 0 as u8;
    let mut icmp6hdr: *mut icmp6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icmp6hdr);
    let mut DATARMNETaa41336581: icmp6hdr = core::mem::zeroed::<icmp6hdr>();
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                DATARMNETbd864aa442 = (0 as i32);
                match (((((*(skb)).protocol) as i32)) as i128) {
                    8 => '__kf_sw_1: {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    },
                    56710 => '__kf_sw_1: {
                        __kforge_lbl = 3; continue '__kforge_sm;
                    },
                    _ => '__kf_sw_1: {
                        __kforge_lbl = 5; continue '__kforge_sm;
                    },
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_0
            1 => {
                ip4h = ((DATARMNETefcaf5fbe9(skb, (0 as u32), (((20u64)) as u32), (((((&raw mut (DATARMNETc00baf31c3))) as *mut iphdr)) as *mut core::ffi::c_void))) as *mut iphdr);
                if (!(!(ip4h).is_null())) {
                    __kforge_lbl = 6; continue '__kforge_sm;
                }
                if (((!(ip_is_fragment(((ip4h) as *const iphdr))))) && ((((((((*(ip4h)).protocol) as i32)) == ((6 as i32)))) || ((((((*(ip4h)).protocol) as i32)) == ((17 as i32))))))) {
                    DATARMNETbd864aa442 = (1 as i32);
                    __kforge_lbl = 6; continue '__kforge_sm;
                }
                if (((((*(ip4h)).protocol) as i32)) == ((1 as i32))) {
                    (*(skb)).hash = (0 as u32);
                    sk_buff::__bf_set_sw_hash(((skb) as *mut sk_buff), (((1 as i32)) as u8));
                    if trace_print_icmp_rx_enabled() {
                        ip_proto = (0 as u16);
                        sequence = (0 as u16);
                        r#type = (0 as u8);
                        memset((((((&raw mut (saddr))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((48 as i32)) as u64));
                        memset((((((&raw mut (daddr))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((48 as i32)) as u64));
                        icmphdr = ((DATARMNETefcaf5fbe9(skb, ((((((iphdr::__bf_get_ihl(((ip4h) as *const iphdr))) as i32)).wrapping_mul((4 as i32)))) as u32), (((8u64)) as u32), (((((&raw mut (DATARMNET5aa29a2264))) as *mut icmphdr)) as *mut core::ffi::c_void))) as *mut icmphdr);
                        if (!(!(icmphdr).is_null())) {
                            __kforge_lbl = 2; continue '__kforge_sm;
                        }
                        if (((((((*(icmphdr)).r#type) as i32)) != ((0 as i32)))) && ((((((*(icmphdr)).r#type) as i32)) != ((8 as i32))))) {
                            __kforge_lbl = 2; continue '__kforge_sm;
                        }
                        ip_proto = (((((((8 as i32)) as u16)) as i32)) as u16);
                        r#type = (*(icmphdr)).r#type;
                        sequence = (((*(icmphdr)).un).echo).sequence;
                        snprintf((((&raw mut (saddr))) as *mut u8), (((48 as i32)) as u64), ((b"%pI4\0".as_ptr()) as *const u8), (((&raw mut (*(ip4h)).saddr)) as *mut u32));
                        snprintf((((&raw mut (daddr))) as *mut u8), (((48 as i32)) as u64), ((b"%pI4\0".as_ptr()) as *const u8), (((&raw mut (*(ip4h)).daddr)) as *mut u32));
                        trace_print_icmp_rx(skb, ip_proto, r#type, sequence, (((((&raw mut (saddr))) as *mut u8)) as *const u8), (((((&raw mut (daddr))) as *mut u8)) as *const u8));
                    }
                } else {
                    if (((((*(ip4h)).protocol) as i32)) == ((50 as i32))) {
                        (*(skb)).hash = (((11184810 as i32)) as u32);
                        sk_buff::__bf_set_sw_hash(((skb) as *mut sk_buff), (((1 as i32)) as u8));
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: DATARMNET03fd0cd6e6
            2 => {
                __kforge_lbl = 6; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_1
            3 => {
                ip6h = ((DATARMNETefcaf5fbe9(skb, (0 as u32), (((40u64)) as u32), (((((&raw mut (DATARMNETcf1d9e2c1e))) as *mut ipv6hdr)) as *mut core::ffi::c_void))) as *mut ipv6hdr);
                if (!(!(ip6h).is_null())) {
                    __kforge_lbl = 6; continue '__kforge_sm;
                }
                if (((!((((((*(ip6h)).nexthdr) as i32)) == ((44 as i32)))))) && ((((((((*(ip6h)).nexthdr) as i32)) == ((6 as i32)))) || ((((((*(ip6h)).nexthdr) as i32)) == ((17 as i32))))))) {
                    DATARMNETbd864aa442 = (1 as i32);
                    __kforge_lbl = 6; continue '__kforge_sm;
                }
                if (((((*(ip6h)).nexthdr) as i32)) == ((58 as i32))) {
                    (*(skb)).hash = (0 as u32);
                    sk_buff::__bf_set_sw_hash(((skb) as *mut sk_buff), (((1 as i32)) as u8));
                    if trace_print_icmp_rx_enabled() {
                        ip_proto__3 = (0 as u16);
                        sequence__4 = (0 as u16);
                        r#type__5 = (0 as u8);
                        memset((((((&raw mut (saddr__1))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((48 as i32)) as u64));
                        memset((((((&raw mut (daddr__2))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((48 as i32)) as u64));
                        icmp6hdr = ((DATARMNETefcaf5fbe9(skb, (((40u64)) as u32), (((8u64)) as u32), (((((&raw mut (DATARMNETaa41336581))) as *mut icmp6hdr)) as *mut core::ffi::c_void))) as *mut icmp6hdr);
                        if (!(!(icmp6hdr).is_null())) {
                            __kforge_lbl = 4; continue '__kforge_sm;
                        }
                        if (((((((*(icmp6hdr)).icmp6_type) as i32)) != ((128 as i32)))) && ((((((*(icmp6hdr)).icmp6_type) as i32)) != ((129 as i32))))) {
                            __kforge_lbl = 4; continue '__kforge_sm;
                        }
                        ip_proto__3 = (((((((56710 as i32)) as u16)) as i32)) as u16);
                        r#type__5 = (*(icmp6hdr)).icmp6_type;
                        sequence__4 = (((*(icmp6hdr)).icmp6_dataun).u_echo).sequence;
                        snprintf((((&raw mut (saddr__1))) as *mut u8), (((48 as i32)) as u64), ((b"%pI6\0".as_ptr()) as *const u8), (((&raw mut (*(ip6h)).saddr)) as *mut in6_addr));
                        snprintf((((&raw mut (daddr__2))) as *mut u8), (((48 as i32)) as u64), ((b"%pI6\0".as_ptr()) as *const u8), (((&raw mut (*(ip6h)).daddr)) as *mut in6_addr));
                        trace_print_icmp_rx(skb, ip_proto__3, r#type__5, sequence__4, (((((&raw mut (saddr__1))) as *mut u8)) as *const u8), (((((&raw mut (daddr__2))) as *mut u8)) as *const u8));
                    }
                } else {
                    if (((((*(ip6h)).nexthdr) as i32)) == ((50 as i32))) {
                        (*(skb)).hash = (((11184810 as i32)) as u32);
                        sk_buff::__bf_set_sw_hash(((skb) as *mut sk_buff), (((1 as i32)) as u8));
                    } else {
                        if (((((*(ip6h)).nexthdr) as i32)) == ((44 as i32))) {
                            if (((((((*(skb)).len) as u64)).wrapping_sub((40u64)))) < ((((((2u64)) as i32)) as u64))) {
                                __kforge_lbl = 6; continue '__kforge_sm;
                            }
                            DATARMNET7b34b7b5be = ((skb_header_pointer(((skb) as *const sk_buff), (((40u64)) as i32), (((2u64)) as i32), (((((&raw mut (DATARMNET1688a97aa4))) as *mut ipv6_opt_hdr)) as *mut core::ffi::c_void))) as *const ipv6_opt_hdr);
                            if ((!(DATARMNET7b34b7b5be).is_null()) && (((((core::ptr::read_unaligned(((&raw const (*(DATARMNET7b34b7b5be)).nexthdr)) as *const u8)) as i32)) == ((50 as i32))))) {
                                (*(skb)).hash = (((11184810 as i32)) as u32);
                                sk_buff::__bf_set_sw_hash(((skb) as *mut sk_buff), (((1 as i32)) as u8));
                            }
                        }
                    }
                }
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: DATARMNETf623862dd4
            4 => {
                __kforge_lbl = 6; continue '__kforge_sm;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_2
            5 => {
                __kforge_lbl = 6; continue '__kforge_sm;
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: __kf_swend_0
            6 => {
                {
                    if (DATARMNET756bdd424a) != 0 {
                        trace_rmnet_shs_low((((2 as i32)) as u8), (((10 as i32)) as u8), ((DATARMNETbd864aa442) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((skb) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    }
                }
                return DATARMNETbd864aa442;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET71b0abb49e(mut skb: *mut sk_buff, mut DATARMNET5d09fca14e: *mut ipv6hdr, mut DATARMNET54338da2ff: *mut DATARMNETbf4d34b241) -> i32 {
    let mut tp: *mut tcphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tcphdr);
    let mut DATARMNETd1ff6cd568: tcphdr = core::mem::zeroed::<tcphdr>();
    let mut up: *mut udphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut udphdr);
    let mut DATARMNETc82d2f4e16: udphdr = core::mem::zeroed::<udphdr>();
    let mut DATARMNETb3ce3d0107: i32 = 0 as i32;
    let mut DATARMNETb16a9be210: i32 = 0 as i32;
    let mut DATARMNET5a94751027: i32 = 0 as i32;
    let mut DATARMNETad7ab41bc8: i32 = 0 as i32;
    let mut DATARMNETf13f5dee10: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut DATARMNETd6e492a659: i32 = (0 as i32);
    let mut protocol: u8 = 0 as u8;
    let mut frag_off: u16 = 0 as u16;
    DATARMNETb3ce3d0107 = (((((!(((*(DATARMNET54338da2ff)).DATARMNET1819cae4a3) != 0))) || ((((ipv6_addr_equal((((((&raw mut (*(DATARMNET5d09fca14e)).saddr)) as *mut in6_addr)) as *const in6_addr), (((((&raw mut ((*(DATARMNET54338da2ff)).DATARMNET53d5f671f0).v6_saddr)) as *mut in6_addr)) as *const in6_addr))) as i32)) != 0))) as i32);
    DATARMNETb16a9be210 = (((((!(((*(DATARMNET54338da2ff)).DATARMNETb035edcfb9) != 0))) || ((((ipv6_addr_equal((((((&raw mut (*(DATARMNET5d09fca14e)).daddr)) as *mut in6_addr)) as *const in6_addr), (((((&raw mut ((*(DATARMNET54338da2ff)).DATARMNETea422561ef).v6_daddr)) as *mut in6_addr)) as *const in6_addr))) as i32)) != 0))) as i32);
    DATARMNET5a94751027 = (((((!(((*(DATARMNET54338da2ff)).DATARMNET8b5ace4a98) != 0))) || ((((((*(DATARMNET54338da2ff)).proto) as i32)) == ((((*(DATARMNET5d09fca14e)).nexthdr) as i32)))))) as i32);
    DATARMNETad7ab41bc8 = (((!(((*(DATARMNET54338da2ff)).DATARMNET5a5907dd87) != 0))) as i32);
    DATARMNETf13f5dee10 = (((!(((*(DATARMNET54338da2ff)).DATARMNET1c959e10ca) != 0))) as i32);
    protocol = (*(DATARMNET5d09fca14e)).nexthdr;
    if ((((((*(DATARMNET54338da2ff)).DATARMNET5a5907dd87) as i32)) != 0) || (((((*(DATARMNET54338da2ff)).DATARMNET1c959e10ca) as i32)) != 0)) {
        DATARMNETd6e492a659 = ipv6_skip_exthdr(((skb) as *const sk_buff), (((40u64)) as i32), (((&raw mut (protocol))) as *mut u8), (((&raw mut (frag_off))) as *mut u16));
        if ((DATARMNETd6e492a659) < ((0 as i32))) {
            return (0 as i32);
        }
        if (((((*(DATARMNET5d09fca14e)).nexthdr) as i32)) == ((6 as i32))) {
            tp = ((DATARMNETefcaf5fbe9(skb, ((DATARMNETd6e492a659) as u32), (((20u64)) as u32), (((((&raw mut (DATARMNETd1ff6cd568))) as *mut tcphdr)) as *mut core::ffi::c_void))) as *mut tcphdr);
            if (!(!(tp).is_null())) {
                DATARMNETad7ab41bc8 = (0 as i32);
                DATARMNETf13f5dee10 = (0 as i32);
            } else {
                DATARMNETad7ab41bc8 = (((((!(((*(DATARMNET54338da2ff)).DATARMNET5a5907dd87) != 0))) || ((((((*(tp)).source) as i32)) == ((((*(DATARMNET54338da2ff)).src_port) as i32)))))) as i32);
                DATARMNETf13f5dee10 = (((((!(((*(DATARMNET54338da2ff)).DATARMNET1c959e10ca) != 0))) || ((((((*(tp)).dest) as i32)) == ((((*(DATARMNET54338da2ff)).DATARMNET1e49bc75c8) as i32)))))) as i32);
            }
        } else {
            if (((((*(DATARMNET5d09fca14e)).nexthdr) as i32)) == ((17 as i32))) {
                up = ((DATARMNETefcaf5fbe9(skb, ((DATARMNETd6e492a659) as u32), (((8u64)) as u32), (((((&raw mut (DATARMNETc82d2f4e16))) as *mut udphdr)) as *mut core::ffi::c_void))) as *mut udphdr);
                if (!(!(up).is_null())) {
                    DATARMNETad7ab41bc8 = (0 as i32);
                    DATARMNETf13f5dee10 = (0 as i32);
                } else {
                    DATARMNETad7ab41bc8 = (((((!(((*(DATARMNET54338da2ff)).DATARMNET5a5907dd87) != 0))) || ((((((*(up)).source) as i32)) == ((((*(DATARMNET54338da2ff)).src_port) as i32)))))) as i32);
                    DATARMNETf13f5dee10 = (((((!(((*(DATARMNET54338da2ff)).DATARMNET1c959e10ca) != 0))) || ((((((*(up)).dest) as i32)) == ((((*(DATARMNET54338da2ff)).DATARMNET1e49bc75c8) as i32)))))) as i32);
                }
            }
        }
    }
    if (((((((((DATARMNETb3ce3d0107) != 0) && ((DATARMNETb16a9be210) != 0))) && ((DATARMNET5a94751027) != 0))) && ((DATARMNETad7ab41bc8) != 0))) && ((DATARMNETf13f5dee10) != 0)) {
        ret = (1 as i32);
    }
    return ret;
}

// source line 133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETb9e0ebf153(mut skb: *mut sk_buff, mut skb_ip4h: *mut iphdr, mut DATARMNET54338da2ff: *mut DATARMNETbf4d34b241) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut tp: *mut tcphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tcphdr);
    let mut DATARMNETd1ff6cd568: tcphdr = core::mem::zeroed::<tcphdr>();
    let mut up: *mut udphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut udphdr);
    let mut DATARMNETc82d2f4e16: udphdr = core::mem::zeroed::<udphdr>();
    let mut DATARMNET43b01ff41b: u16 = ((((((iphdr::__bf_get_ihl(((skb_ip4h) as *const iphdr))) as i32)).wrapping_mul((4 as i32)))) as u16);
    let mut DATARMNETb3ce3d0107: i32 = (((((!(((*(DATARMNET54338da2ff)).DATARMNET1819cae4a3) != 0))) || ((((*(skb_ip4h)).saddr) == (((*(DATARMNET54338da2ff)).DATARMNET53d5f671f0).saddr))))) as i32);
    let mut DATARMNETb16a9be210: i32 = (((((!(((*(DATARMNET54338da2ff)).DATARMNETb035edcfb9) != 0))) || ((((*(skb_ip4h)).daddr) == (((*(DATARMNET54338da2ff)).DATARMNETea422561ef).daddr))))) as i32);
    let mut DATARMNET5a94751027: i32 = (((((!(((*(DATARMNET54338da2ff)).DATARMNET8b5ace4a98) != 0))) || ((((((*(skb_ip4h)).protocol) as i32)) == ((((*(DATARMNET54338da2ff)).proto) as i32)))))) as i32);
    let mut DATARMNETad7ab41bc8: i32 = (((!(((*(DATARMNET54338da2ff)).DATARMNET5a5907dd87) != 0))) as i32);
    let mut DATARMNETf13f5dee10: i32 = (((!(((*(DATARMNET54338da2ff)).DATARMNET1c959e10ca) != 0))) as i32);
    if ((((((*(DATARMNET54338da2ff)).DATARMNET5a5907dd87) as i32)) != 0) || (((((*(DATARMNET54338da2ff)).DATARMNET1c959e10ca) as i32)) != 0)) {
        if (((((*(skb_ip4h)).protocol) as i32)) == ((6 as i32))) {
            tp = ((DATARMNETefcaf5fbe9(skb, ((DATARMNET43b01ff41b) as u32), (((20u64)) as u32), (((((&raw mut (DATARMNETd1ff6cd568))) as *mut tcphdr)) as *mut core::ffi::c_void))) as *mut tcphdr);
            if (!(!(tp).is_null())) {
                DATARMNETad7ab41bc8 = (0 as i32);
                DATARMNETf13f5dee10 = (0 as i32);
            } else {
                DATARMNETad7ab41bc8 = (((((!(((*(DATARMNET54338da2ff)).DATARMNET5a5907dd87) != 0))) || ((((((*(tp)).source) as i32)) == ((((*(DATARMNET54338da2ff)).src_port) as i32)))))) as i32);
                DATARMNETf13f5dee10 = (((((!(((*(DATARMNET54338da2ff)).DATARMNET1c959e10ca) != 0))) || ((((((*(tp)).dest) as i32)) == ((((*(DATARMNET54338da2ff)).DATARMNET1e49bc75c8) as i32)))))) as i32);
            }
        } else {
            if (((((*(skb_ip4h)).protocol) as i32)) == ((17 as i32))) {
                up = ((DATARMNETefcaf5fbe9(skb, ((DATARMNET43b01ff41b) as u32), (((8u64)) as u32), (((((&raw mut (DATARMNETc82d2f4e16))) as *mut udphdr)) as *mut core::ffi::c_void))) as *mut udphdr);
                if (!(!(up).is_null())) {
                    DATARMNETad7ab41bc8 = (0 as i32);
                    DATARMNETf13f5dee10 = (0 as i32);
                } else {
                    DATARMNETad7ab41bc8 = (((((!(((*(DATARMNET54338da2ff)).DATARMNET5a5907dd87) != 0))) || ((((((*(up)).source) as i32)) == ((((*(DATARMNET54338da2ff)).src_port) as i32)))))) as i32);
                    DATARMNETf13f5dee10 = (((((!(((*(DATARMNET54338da2ff)).DATARMNET1c959e10ca) != 0))) || ((((((*(up)).dest) as i32)) == ((((*(DATARMNET54338da2ff)).DATARMNET1e49bc75c8) as i32)))))) as i32);
                }
            }
        }
    }
    if (((((((((DATARMNETb3ce3d0107) != 0) && ((DATARMNETb16a9be210) != 0))) && ((DATARMNET5a94751027) != 0))) && ((DATARMNETad7ab41bc8) != 0))) && ((DATARMNETf13f5dee10) != 0)) {
        ret = (1 as i32);
    }
    {
    }
    return ret;
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET8fc45abdc4(mut DATARMNET63b1a086d5: *mut DATARMNET0331d6732d, mut DATARMNET82190d5ee0: *mut DATARMNET0331d6732d) -> i32 {
    let mut DATARMNET54338da2ff: *mut DATARMNETbf4d34b241 = (((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET54338da2ff)) as *mut DATARMNETbf4d34b241);
    let mut DATARMNET099bdc749a: *mut DATARMNETbf4d34b241 = (((&raw mut (*(DATARMNET82190d5ee0)).DATARMNET54338da2ff)) as *mut DATARMNETbf4d34b241);
    let mut DATARMNET10f1c9f8db: i32 = (((((((*(DATARMNET54338da2ff)).DATARMNET602389fe52) as i32)) == ((((*(DATARMNET099bdc749a)).DATARMNET602389fe52) as i32)))) as i32);
    let mut DATARMNETb3ce3d0107: i32 = 0 as i32;
    let mut DATARMNETb16a9be210: i32 = 0 as i32;
    let mut DATARMNET5a94751027: i32 = 0 as i32;
    let mut DATARMNETad7ab41bc8: i32 = 0 as i32;
    let mut DATARMNETf13f5dee10: i32 = (0 as i32);
    if ((((((((*(DATARMNET54338da2ff)).seq) as i32)) != 0) && (((((*(DATARMNET099bdc749a)).seq) as i32)) != 0))) && ((((((*(DATARMNET54338da2ff)).seq) as i32)) == ((((*(DATARMNET099bdc749a)).seq) as i32))))) {
        return (1 as i32);
    }
    DATARMNETb3ce3d0107 = (((((((!(((*(DATARMNET54338da2ff)).DATARMNET1819cae4a3) != 0))) && ((!(((*(DATARMNET099bdc749a)).DATARMNET1819cae4a3) != 0))))) || (((if ((((((((*(DATARMNET54338da2ff)).DATARMNET1819cae4a3) as i32)) != 0) && (((((*(DATARMNET099bdc749a)).DATARMNET1819cae4a3) as i32)) != 0))) && ((((((*(DATARMNET54338da2ff)).DATARMNET602389fe52) as i32)) == ((4 as i32))))) { ((((((*(DATARMNET54338da2ff)).DATARMNET53d5f671f0).saddr) == (((*(DATARMNET099bdc749a)).DATARMNET53d5f671f0).saddr))) as i32) } else { ((ipv6_addr_equal((((((&raw mut ((*(DATARMNET099bdc749a)).DATARMNET53d5f671f0).v6_saddr)) as *mut in6_addr)) as *const in6_addr), (((((&raw mut ((*(DATARMNET54338da2ff)).DATARMNET53d5f671f0).v6_saddr)) as *mut in6_addr)) as *const in6_addr))) as i32) })) != 0))) as i32);
    DATARMNETb16a9be210 = (((((((!(((*(DATARMNET54338da2ff)).DATARMNETb035edcfb9) != 0))) && ((!(((*(DATARMNET099bdc749a)).DATARMNETb035edcfb9) != 0))))) || (((if ((((((((*(DATARMNET54338da2ff)).DATARMNETb035edcfb9) as i32)) != 0) && (((((*(DATARMNET099bdc749a)).DATARMNETb035edcfb9) as i32)) != 0))) && ((((((*(DATARMNET54338da2ff)).DATARMNET602389fe52) as i32)) == ((4 as i32))))) { ((((((*(DATARMNET54338da2ff)).DATARMNETea422561ef).daddr) == (((*(DATARMNET099bdc749a)).DATARMNETea422561ef).daddr))) as i32) } else { ((ipv6_addr_equal((((((&raw mut ((*(DATARMNET099bdc749a)).DATARMNETea422561ef).v6_daddr)) as *mut in6_addr)) as *const in6_addr), (((((&raw mut ((*(DATARMNET54338da2ff)).DATARMNETea422561ef).v6_daddr)) as *mut in6_addr)) as *const in6_addr))) as i32) })) != 0))) as i32);
    DATARMNET5a94751027 = (((((((!(((*(DATARMNET54338da2ff)).DATARMNET8b5ace4a98) != 0))) && ((!(((*(DATARMNET099bdc749a)).DATARMNET8b5ace4a98) != 0))))) || (((((((((*(DATARMNET54338da2ff)).DATARMNET8b5ace4a98) as i32)) != 0) && (((((*(DATARMNET099bdc749a)).DATARMNET8b5ace4a98) as i32)) != 0))) && ((((((*(DATARMNET54338da2ff)).proto) as i32)) == ((((*(DATARMNET099bdc749a)).proto) as i32)))))))) as i32);
    DATARMNETad7ab41bc8 = (((((((!(((*(DATARMNET54338da2ff)).DATARMNET5a5907dd87) != 0))) && ((!(((*(DATARMNET099bdc749a)).DATARMNET5a5907dd87) != 0))))) || (((((((((*(DATARMNET54338da2ff)).DATARMNET5a5907dd87) as i32)) != 0) && (((((*(DATARMNET099bdc749a)).DATARMNET5a5907dd87) as i32)) != 0))) && ((((((*(DATARMNET54338da2ff)).src_port) as i32)) == ((((*(DATARMNET099bdc749a)).src_port) as i32)))))))) as i32);
    DATARMNETf13f5dee10 = (((((((!(((*(DATARMNET54338da2ff)).DATARMNET1c959e10ca) != 0))) && ((!(((*(DATARMNET099bdc749a)).DATARMNET1c959e10ca) != 0))))) || (((((((((*(DATARMNET54338da2ff)).DATARMNET1c959e10ca) as i32)) != 0) && (((((*(DATARMNET099bdc749a)).DATARMNET1c959e10ca) as i32)) != 0))) && ((((((*(DATARMNET54338da2ff)).DATARMNET1e49bc75c8) as i32)) == ((((*(DATARMNET099bdc749a)).DATARMNET1e49bc75c8) as i32)))))))) as i32);
    {
    }
    return (((((((((((((DATARMNET10f1c9f8db) != 0) && ((DATARMNETb3ce3d0107) != 0))) && ((DATARMNETb16a9be210) != 0))) && ((DATARMNET5a94751027) != 0))) && ((DATARMNETad7ab41bc8) != 0))) && ((DATARMNETf13f5dee10) != 0))) as i32);
}

// source line 200
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETe24386452c(mut skb: *mut sk_buff) -> i32 {
    let mut ip4h: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    let mut DATARMNETc00baf31c3: iphdr = core::mem::zeroed::<iphdr>();
    let mut ip6h: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
    let mut DATARMNETcf1d9e2c1e: ipv6hdr = core::mem::zeroed::<ipv6hdr>();
    let mut node_p: *mut DATARMNET0331d6732d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d);
    let mut tmp: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut ret: i32 = (0 as i32);
    spin_lock_bh((((&raw mut (DATARMNETd83ee17944))) as *mut spinlock));
    match (((((*(skb)).protocol) as i32)) as i128) {
        8 => '__kf_sw_1: {
            ip4h = ((DATARMNETefcaf5fbe9(skb, (0 as u32), (((20u64)) as u32), (((((&raw mut (DATARMNETc00baf31c3))) as *mut iphdr)) as *mut core::ffi::c_void))) as *mut iphdr);
            if (!(!(ip4h).is_null())) {
                break '__kf_sw_1;
            }
            {
                node_p = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNET5750992efb))) as *mut hlist_head)).wrapping_offset((hash_32((*(ip4h)).saddr, (((9 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET0331d6732d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut DATARMNET0331d6732d = { let mut ____ptr: *mut hlist_node = tmp;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET0331d6732d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d) }) }; node_p = __v; __v }; }
                    if !(((!(node_p).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    if (DATARMNETb9e0ebf153(skb, ip4h, (((&raw mut (*(node_p)).DATARMNET54338da2ff)) as *mut DATARMNETbf4d34b241))) != 0 {
                        ret = (1 as i32);
                        break '__kf_loop_2;
                    }
                }
            }
            break '__kf_sw_1;
        },
        56710 => '__kf_sw_1: {
            ip6h = ((DATARMNETefcaf5fbe9(skb, (0 as u32), (((40u64)) as u32), (((((&raw mut (DATARMNETcf1d9e2c1e))) as *mut ipv6hdr)) as *mut core::ffi::c_void))) as *mut ipv6hdr);
            if (!(!(ip6h).is_null())) {
                break '__kf_sw_1;
            }
            {
                node_p = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNET5750992efb))) as *mut hlist_head)).wrapping_offset((hash_32((*((((&raw mut (((*(ip6h)).saddr).in6_u).u6_addr32)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (((9 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET0331d6732d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d) }) };
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut DATARMNET0331d6732d = { let mut ____ptr: *mut hlist_node = tmp;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET0331d6732d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d) }) }; node_p = __v; __v }; }
                    if !(((!(node_p).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_3; }
                    if (DATARMNET71b0abb49e(skb, ip6h, (((&raw mut (*(node_p)).DATARMNET54338da2ff)) as *mut DATARMNETbf4d34b241))) != 0 {
                        ret = (1 as i32);
                        break '__kf_loop_3;
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    spin_unlock_bh((((&raw mut (DATARMNETd83ee17944))) as *mut spinlock));
    {
    }
    return ret;
}

// source line 215
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETd52d50282d(mut DATARMNET63b1a086d5: *mut DATARMNET0331d6732d) {
    let mut DATARMNET9a739c7d8b: *mut DATARMNET0331d6732d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d);
    let mut tmp: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut DATARMNETd2a694d52a: *mut DATARMNET6c78e47d24 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6c78e47d24);
    let mut bkt: u64 = 0 as u64;
    let mut i: i32 = (0 as i32);
    spin_lock_bh((((&raw mut (DATARMNETd83ee17944))) as *mut spinlock));
    {
        { { let __v: u64 = (0 as u64); bkt = __v; __v }; { let __v: *mut DATARMNET0331d6732d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d); DATARMNET9a739c7d8b = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = bkt; let __nv = (__old).wrapping_add(1); bkt = __nv; __old }; }
            if !(((((DATARMNET9a739c7d8b) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d)))) && (((bkt) < ((512 as u64)))))) { break '__kf_loop_1; }
            {
                DATARMNET9a739c7d8b = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNET5750992efb))) as *mut hlist_head)).wrapping_offset((bkt) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET0331d6732d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut DATARMNET0331d6732d = { let mut ____ptr: *mut hlist_node = tmp;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET0331d6732d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d) }) }; DATARMNET9a739c7d8b = __v; __v }; }
                    if !(((!(DATARMNET9a739c7d8b).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                    if (DATARMNET8fc45abdc4(DATARMNET9a739c7d8b, DATARMNET63b1a086d5)) != 0 {
                        {
                        }
                        hash_del_rcu((((&raw mut (*(DATARMNET9a739c7d8b)).list)) as *mut hlist_node));
                        kfree(((DATARMNET9a739c7d8b) as *const core::ffi::c_void));
                        break '__kf_loop_2;
                    }
                }
            }
        }
    }
    spin_unlock_bh((((&raw mut (DATARMNETd83ee17944))) as *mut spinlock));
    spin_lock_bh((((&raw mut (DATARMNETfbdbab2ef6))) as *mut spinlock));
    {
        DATARMNETd2a694d52a = { {
}
((((((((*((((&raw mut (DATARMNET9825511866))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6c78e47d24) };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut DATARMNET6c78e47d24 = { {
}
(((((((((*(DATARMNETd2a694d52a)).DATARMNET6de26f0feb).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6c78e47d24) }; DATARMNETd2a694d52a = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(DATARMNETd2a694d52a)).DATARMNET6de26f0feb)) as *mut list_head)) as *const list_head), (((((&raw mut (DATARMNET9825511866))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
            if ((!((*(DATARMNETd2a694d52a)).DATARMNET63b1a086d5).is_null()) && ((!(((*((*(DATARMNETd2a694d52a)).DATARMNET63b1a086d5)).DATARMNET80eb31d7b8) != 0)))) {
                (*((*(DATARMNETd2a694d52a)).DATARMNET63b1a086d5)).DATARMNET80eb31d7b8 = (((2 as i32)) as u8);
            }
        }
    }
    spin_unlock_bh((((&raw mut (DATARMNETfbdbab2ef6))) as *mut spinlock));
    kfree(((DATARMNET63b1a086d5) as *const core::ffi::c_void));
    { let __lp = ((&raw mut (DATARMNETecc0627c70).DATARMNET110549da6f)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    { let __old = DATARMNET75ae82094a; let __nv = (__old).wrapping_sub(1); DATARMNET75ae82094a = __nv; __old };
    {
    }
}

// source line 233
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET1e918c8e0d(mut DATARMNET63b1a086d5: *mut DATARMNET0331d6732d) {
    let mut DATARMNET54338da2ff: *mut DATARMNETbf4d34b241 = (((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET54338da2ff)) as *mut DATARMNETbf4d34b241);
    { {
}
_printk(((b"\x016SHS_LL: proto valid %u src addr valid %u, dest addr valid %u, dest port valid %u, srcport valid %u, ip version %u seq %u\n\0".as_ptr()) as *const u8), (((*(DATARMNET54338da2ff)).DATARMNET8b5ace4a98) as i32), (((*(DATARMNET54338da2ff)).DATARMNET1819cae4a3) as i32), (((*(DATARMNET54338da2ff)).DATARMNETb035edcfb9) as i32), (((*(DATARMNET54338da2ff)).DATARMNET1c959e10ca) as i32), (((*(DATARMNET54338da2ff)).DATARMNET5a5907dd87) as i32), (((*(DATARMNET54338da2ff)).DATARMNET602389fe52) as i32), (((*(DATARMNET54338da2ff)).seq) as i32)) };
    { {
}
_printk(((b"\x016SHS_LL: info->ip_version %u\n\0".as_ptr()) as *const u8), (((*(DATARMNET54338da2ff)).DATARMNET602389fe52) as i32)) };
    { {
}
_printk(((b"\x016SHS_LL: info->proto %u\n\0".as_ptr()) as *const u8), (((*(DATARMNET54338da2ff)).proto) as i32)) };
    { {
}
_printk(((b"\x016SHS_LL: info->dest_port %u\n\0".as_ptr()) as *const u8), (((*(DATARMNET54338da2ff)).DATARMNET1e49bc75c8) as i32)) };
    { {
}
_printk(((b"\x016SHS_LL: info->src_port %u\n\0".as_ptr()) as *const u8), (((*(DATARMNET54338da2ff)).src_port) as i32)) };
    { {
}
_printk(((b"\x016SHS_LL: info->dest_addr_valid %u\n\0".as_ptr()) as *const u8), (((*(DATARMNET54338da2ff)).DATARMNETb035edcfb9) as i32)) };
    { {
}
_printk(((b"\x016SHS_LL: info->src_addr_valid %u\n\0".as_ptr()) as *const u8), (((*(DATARMNET54338da2ff)).DATARMNET1819cae4a3) as i32)) };
    { {
}
_printk(((b"\x016SHS_LL: info->seq %u\n\0".as_ptr()) as *const u8), (((*(DATARMNET54338da2ff)).seq) as i32)) };
    if (((((((((*(DATARMNET54338da2ff)).DATARMNET602389fe52) as i32)) == ((4 as i32)))) && (((((*(DATARMNET54338da2ff)).DATARMNETb035edcfb9) as i32)) != 0))) && (((((*(DATARMNET54338da2ff)).DATARMNET1819cae4a3) as i32)) != 0)) {
        { {
}
_printk(((b"\x016New flow info->dest_addr_valid %u\n\0".as_ptr()) as *const u8), ((*(DATARMNET54338da2ff)).DATARMNETea422561ef).daddr) };
        { {
}
_printk(((b"\x016New flow info->src_addr_valid %u\n\0".as_ptr()) as *const u8), ((*(DATARMNET54338da2ff)).DATARMNET53d5f671f0).saddr) };
    }
    if (((((((((*(DATARMNET54338da2ff)).DATARMNET602389fe52) as i32)) == ((6 as i32)))) && (((((*(DATARMNET54338da2ff)).DATARMNETb035edcfb9) as i32)) != 0))) && (((((*(DATARMNET54338da2ff)).DATARMNET1819cae4a3) as i32)) != 0)) {
        { {
}
_printk(((b"\x016New flow info->dest_addr_valid %u %u %u %u\n\0".as_ptr()) as *const u8), (*((((&raw mut (((((*(DATARMNET63b1a086d5)).DATARMNET54338da2ff).DATARMNETea422561ef).v6_daddr).in6_u).u6_addr32)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (((((*(DATARMNET63b1a086d5)).DATARMNET54338da2ff).DATARMNETea422561ef).v6_daddr).in6_u).u6_addr32)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (((((*(DATARMNET63b1a086d5)).DATARMNET54338da2ff).DATARMNETea422561ef).v6_daddr).in6_u).u6_addr32)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (((((*(DATARMNET63b1a086d5)).DATARMNET54338da2ff).DATARMNETea422561ef).v6_daddr).in6_u).u6_addr32)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) };
        { {
}
_printk(((b"\x016New flow info->src_addr_valid  %u %u %u %u\n\0".as_ptr()) as *const u8), (*((((&raw mut (((((*(DATARMNET63b1a086d5)).DATARMNET54338da2ff).DATARMNET53d5f671f0).v6_saddr).in6_u).u6_addr32)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (((((*(DATARMNET63b1a086d5)).DATARMNET54338da2ff).DATARMNET53d5f671f0).v6_saddr).in6_u).u6_addr32)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (((((*(DATARMNET63b1a086d5)).DATARMNET54338da2ff).DATARMNET53d5f671f0).v6_saddr).in6_u).u6_addr32)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (((((*(DATARMNET63b1a086d5)).DATARMNET54338da2ff).DATARMNET53d5f671f0).v6_saddr).in6_u).u6_addr32)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) };
    }
}

// source line 277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET2ac305d296(mut DATARMNET63b1a086d5: *mut DATARMNET0331d6732d) {
    let mut DATARMNET9a739c7d8b: *mut DATARMNET0331d6732d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d);
    let mut DATARMNETd2a694d52a: *mut DATARMNET6c78e47d24 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6c78e47d24);
    let mut bkt: u64 = 0 as u64;
    let mut i: i32 = (0 as i32);
    spin_lock_bh((((&raw mut (DATARMNETd83ee17944))) as *mut spinlock));
    {
        { { let __v: u64 = (0 as u64); bkt = __v; __v }; { let __v: *mut DATARMNET0331d6732d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d); DATARMNET9a739c7d8b = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = bkt; let __nv = (__old).wrapping_add(1); bkt = __nv; __old }; }
            if !(((((DATARMNET9a739c7d8b) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d)))) && (((bkt) < ((512 as u64)))))) { break '__kf_loop_1; }
            {
                DATARMNET9a739c7d8b = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNET5750992efb))) as *mut hlist_head)).wrapping_offset((bkt) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET0331d6732d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut DATARMNET0331d6732d = { let mut ____ptr: *mut hlist_node = ((*(DATARMNET9a739c7d8b)).list).next;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET0331d6732d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d) }) }; DATARMNET9a739c7d8b = __v; __v }; }
                    if !(!(DATARMNET9a739c7d8b).is_null()) { break '__kf_loop_2; }
                    { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                    if (DATARMNET8fc45abdc4(DATARMNET9a739c7d8b, DATARMNET63b1a086d5)) != 0 {
                        kfree(((DATARMNET63b1a086d5) as *const core::ffi::c_void));
                        spin_unlock_bh((((&raw mut (DATARMNETd83ee17944))) as *mut spinlock));
                        {
                        }
                        return;
                    }
                }
            }
        }
    }
    if (((((DATARMNETecc0627c70).DATARMNET110549da6f) as i32)) >= ((100 as i32))) {
        kfree(((DATARMNET63b1a086d5) as *const core::ffi::c_void));
        spin_unlock_bh((((&raw mut (DATARMNETd83ee17944))) as *mut spinlock));
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((32 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        {
        }
        return;
    }
    { let __lp = ((&raw mut (DATARMNETecc0627c70).DATARMNET110549da6f)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    { let __old = DATARMNET75ae82094a; let __nv = (__old).wrapping_add(1); DATARMNET75ae82094a = __nv; __old };
    if (DATARMNET756bdd424a) != 0 {
        DATARMNET1e918c8e0d(DATARMNET63b1a086d5);
    }
    hlist_add_head((((&raw mut (*(DATARMNET63b1a086d5)).list)) as *mut hlist_node), (((((((&raw mut (DATARMNET5750992efb))) as *mut hlist_head)).wrapping_offset((hash_32((((*(DATARMNET63b1a086d5)).DATARMNET54338da2ff).DATARMNET53d5f671f0).saddr, (((9 as i32)) as u32))) as isize))) as *mut hlist_head));
    spin_unlock_bh((((&raw mut (DATARMNETd83ee17944))) as *mut spinlock));
    {
    }
    spin_lock_bh((((&raw mut (DATARMNETfbdbab2ef6))) as *mut spinlock));
    {
        DATARMNETd2a694d52a = { {
}
((((((((*((((&raw mut (DATARMNET9825511866))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6c78e47d24) };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut DATARMNET6c78e47d24 = { {
}
(((((((((*(DATARMNETd2a694d52a)).DATARMNET6de26f0feb).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6c78e47d24) }; DATARMNETd2a694d52a = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(DATARMNETd2a694d52a)).DATARMNET6de26f0feb)) as *mut list_head)) as *const list_head), (((((&raw mut (DATARMNET9825511866))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
            if ((!((*(DATARMNETd2a694d52a)).DATARMNET63b1a086d5).is_null()) && ((!(((*((*(DATARMNETd2a694d52a)).DATARMNET63b1a086d5)).DATARMNET80eb31d7b8) != 0)))) {
                (*((*(DATARMNETd2a694d52a)).DATARMNET63b1a086d5)).DATARMNET80eb31d7b8 = (((2 as i32)) as u8);
            }
        }
    }
    spin_unlock_bh((((&raw mut (DATARMNETfbdbab2ef6))) as *mut spinlock));
    {
    }
}

// source line 303
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET337eca0417(mut skb: *mut sk_buff, mut DATARMNET63b1a086d5: *mut DATARMNET63d7680df2) {
    let mut DATARMNET1fcbf046ec: u32 = (0 as u32);
    let mut map: u8 = (0 as u8);
    let mut DATARMNET0258668025: u8 = (0 as u8);
    let mut index: u16 = 0 as u16;
    if (!(((*(DATARMNET63b1a086d5)).DATARMNETfbbec4c537) != 0)) {
        map = (DATARMNETecc0627c70).map_mask;
        DATARMNET0258668025 = (DATARMNETecc0627c70).map_len;
        index = (*(DATARMNET63b1a086d5)).map_index;
    } else {
        map = (((*(DATARMNET63b1a086d5)).DATARMNETfbbec4c537) as u8);
        DATARMNET0258668025 = (((*(DATARMNET63b1a086d5)).DATARMNETa59ce1fd2d) as u8);
        index = (*(DATARMNET63b1a086d5)).map_index;
    }
    if (map) != 0 {
        DATARMNET1fcbf046ec = DATARMNET8532ab3089(((index) as u32), ((DATARMNET0258668025) as u32), (*(DATARMNET63b1a086d5)).hash, (0 as u8));
        (*(skb)).hash = DATARMNET1fcbf046ec;
    }
}

// source line 312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETf5821256ad(mut skb: *mut sk_buff, mut DATARMNET0bf01e7c6f: *mut rmnet_shs_clnt_s) -> i32 {
    let mut node_p: *mut DATARMNET63d7680df2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2);
    let mut tmp: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut map: i32 = (((DATARMNETecc0627c70).map_mask) as i32);
    let mut DATARMNETb925972e2a: i32 = ((DATARMNET3874292c18) as i32);
    let mut map_cpu: i32 = 0 as i32;
    let mut hash: u32 = 0 as u32;
    let mut is_match_found: u8 = (0 as u8);
    let mut DATARMNETa4055affd5: *mut DATARMNETe600c5b727 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETe600c5b727);
    let mut r#priv: *mut rmnet_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_priv);
    { let __old = DATARMNETefe3dcad0a; let __nv = (__old).wrapping_add(1); DATARMNETefe3dcad0a = __nv; __old };
    hash = skb_get_hash(skb);
    if (((!(((((((*(DATARMNET0bf01e7c6f)).config) as u64)) & ((1 as u64)))) != 0))) && ((!((DATARMNETf4aefff4c2(skb)) != 0)))) {
        DATARMNETe767554e6e(skb);
        return (0 as i32);
    }
    spin_lock_bh((((&raw mut (DATARMNETd83ee17944))) as *mut spinlock));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            {
                node_p = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNET58fe8ac797))) as *mut hlist_head)).wrapping_offset((hash_32(hash, (((9 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((128 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET63d7680df2) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut DATARMNET63d7680df2 = { let mut ____ptr: *mut hlist_node = tmp;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((128 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET63d7680df2) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2) }) }; node_p = __v; __v }; }
                    if !(((!(node_p).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    if ((hash) != ((*(node_p)).hash)) {
                        continue '__kf_loop_2;
                    }
                    is_match_found = (((1 as i32)) as u8);
                    (*(node_p)).map_cpu = ((DATARMNET3874292c18) as u16);
                    (*(node_p)).map_index = ((DATARMNET04e8d1b862((((*(node_p)).map_cpu) as u8), ((map) as u8))) as u16);
                    break '__kf_loop_2;
                }
            }
            if (is_match_found) != 0 {
                break '__kf_loop_1;
            }
            if ((DATARMNETb925972e2a) < ((0 as i32))) {
                { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((16 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_loop_1;
            }
            if ((atomic_long_read((((((&raw mut (DATARMNETecc0627c70).DATARMNET64bb8a8f57)) as *mut atomic64_t)) as *const atomic64_t))) > ((((700 as i32)) as i64))) {
                { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((6 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_loop_1;
            }
            node_p = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((224u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((224u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNET63d7680df2);
            if (!(!(node_p).is_null())) {
                { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((4 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_loop_1;
            }
            atomic_long_inc((((&raw mut (DATARMNETecc0627c70).DATARMNET64bb8a8f57)) as *mut atomic64_t));
            (*(node_p)).DATARMNETfbbec4c537 = (*(DATARMNET0bf01e7c6f)).map_mask;
            (*(node_p)).DATARMNETa59ce1fd2d = (((DATARMNETecc0627c70).map_mask) as u16);
            (*(node_p)).dev = (*(skb)).dev;
            (*(node_p)).hash = (*(skb)).hash;
            (*(node_p)).map_cpu = ((DATARMNETb925972e2a) as u16);
            (*(node_p)).DATARMNET80eb31d7b8 = (((1 as i32)) as u8);
            (*(node_p)).map_index = ((DATARMNET04e8d1b862((((*(node_p)).map_cpu) as u8), ((map) as u8))) as u16);
            (*(node_p)).map_cpu = (((*(((get_current()) as *mut thread_info))).cpu) as u16);
            (*(node_p)).map_index = ((DATARMNET04e8d1b862((((*(node_p)).map_cpu) as u8), ((map) as u8))) as u16);
            INIT_LIST_HEAD((((&raw mut (*(node_p)).DATARMNET04c88b8191)) as *mut list_head));
            DATARMNET44459105b4(skb, node_p);
            DATARMNET350f55bfca(node_p);
            map_cpu = (((*(node_p)).map_cpu) as i32);
            DATARMNETa4055affd5 = (((((((&raw mut (DATARMNET148e775ece))) as *mut DATARMNETe600c5b727)).wrapping_offset((map_cpu) as isize))) as *mut DATARMNETe600c5b727);
            r#priv = ((netdev_priv((((*(node_p)).dev) as *const net_device))) as *mut rmnet_priv);
            if (!(!(r#priv).is_null())) {
                {
                }
                { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } else {
                (*((*(node_p)).DATARMNET341ea38662)).mux_id = (*(r#priv)).mux_id;
                {
                }
            }
            DATARMNET3e37ad2816(node_p, (((&raw mut (*(DATARMNETa4055affd5)).DATARMNET3dc4262f53)) as *mut list_head));
            hlist_add_head_rcu((((&raw mut (*(node_p)).list)) as *mut hlist_node), (((((((&raw mut (DATARMNET58fe8ac797))) as *mut hlist_head)).wrapping_offset((hash_32((*(skb)).hash, (((9 as i32)) as u32))) as isize))) as *mut hlist_head));
            is_match_found = (((1 as i32)) as u8);
            break '__kf_loop_1;
        }
        if !(((0 as i32)) != 0) { break '__kf_loop_1; }
    }
    spin_unlock_bh((((&raw mut (DATARMNETd83ee17944))) as *mut spinlock));
    if (is_match_found) != 0 {
        DATARMNET337eca0417(skb, node_p);
        if (((!(((*(node_p)).DATARMNETd986107d55) != 0))) && ((DATARMNET362b15f941((((*(((get_current()) as *mut thread_info))).cpu) as u16))) != 0)) {
            if (((((((((*({ {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut softnet_data)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((((&raw mut (softnet_data))) as *mut softnet_data)) as u64)) as *mut softnet_data)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset(((*(((get_current()) as *mut thread_info))).cpu) as isize))))) as *mut softnet_data) }))).input_pkt_queue).qlen).wrapping_add((((*({ {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut softnet_data)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((((&raw mut (softnet_data))) as *mut softnet_data)) as u64)) as *mut softnet_data)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset(((*(((get_current()) as *mut thread_info))).cpu) as isize))))) as *mut softnet_data) }))).process_queue).qlen))) < ((((20 as i32)) as u32)))) && ((DATARMNETdc7bead533((*(((get_current()) as *mut thread_info))).cpu, (((4000 as i32)) as u32))) != 0)) {
                (*(skb)).hash = (0 as u32);
                sk_buff::__bf_set_sw_hash(((skb) as *mut sk_buff), (((1 as i32)) as u8));
            } else {
                if (!(((*(node_p)).DATARMNETd986107d55) != 0)) {
                    (*(node_p)).DATARMNETd986107d55 = (((1 as i32)) as u8);
                    (*(node_p)).map_cpu = ((DATARMNETb925972e2a) as u16);
                    (*(node_p)).map_index = ((DATARMNET04e8d1b862((((*(node_p)).map_cpu) as u8), ((map) as u8))) as u16);
                }
            }
        } else {
            if (((((*(node_p)).DATARMNETd986107d55) as i32)) != ((2 as i32))) {
                if (!((DATARMNET362b15f941((((*(((get_current()) as *mut thread_info))).cpu) as u16))) != 0)) {
                    if (((((((((*({ {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut softnet_data)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((((&raw mut (softnet_data))) as *mut softnet_data)) as u64)) as *mut softnet_data)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset(((*(((get_current()) as *mut thread_info))).cpu) as isize))))) as *mut softnet_data) }))).input_pkt_queue).qlen).wrapping_add((((*({ {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut softnet_data)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((((&raw mut (softnet_data))) as *mut softnet_data)) as u64)) as *mut softnet_data)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset(((*(((get_current()) as *mut thread_info))).cpu) as isize))))) as *mut softnet_data) }))).process_queue).qlen))) < ((((20 as i32)) as u32)))) && ((DATARMNETdc7bead533((*(((get_current()) as *mut thread_info))).cpu, (((12000 as i32)) as u32))) != 0)) {
                        (*(skb)).hash = (0 as u32);
                        sk_buff::__bf_set_sw_hash(((skb) as *mut sk_buff), (((1 as i32)) as u8));
                    } else {
                        (*(node_p)).DATARMNETd986107d55 = (((2 as i32)) as u8);
                        (*(node_p)).map_cpu = ((DATARMNETb925972e2a) as u16);
                        (*(node_p)).map_index = ((DATARMNET04e8d1b862((((*(node_p)).map_cpu) as u8), ((map) as u8))) as u16);
                    }
                }
            }
        }
        if ((*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).gso_segs) != 0 {
            { let __lp = ((&raw mut (*(node_p)).DATARMNET11930c5df8)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).gso_segs) as u64)); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset(((*(node_p)).map_cpu) as isize))).DATARMNET4133fc9428)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __lp = ((&raw mut ((*(node_p)).DATARMNETae4b27456e).DATARMNET35234676d4)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).gso_segs) as u32)); *__lp = __nv; __nv };
        } else {
            { let __lp = ((&raw mut (*(node_p)).DATARMNET11930c5df8)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset(((*(node_p)).map_cpu) as isize))).DATARMNET4133fc9428)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __lp = ((&raw mut ((*(node_p)).DATARMNETae4b27456e).DATARMNET35234676d4)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        { let __lp = ((&raw mut (*(node_p)).DATARMNETa8940e4a7b)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(node_p)).DATARMNET3ecedac168)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut rmnet_skb_cb))).coal_bytes) as u64)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(node_p)).DATARMNETce5f56eab9)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut rmnet_skb_cb))).coal_bufsize) as u64)); *__lp = __nv; __nv };
        if (((*(skb)).priority) == ((((55834 as i32)) as u32))) {
            { let __lp = ((&raw mut (*(node_p)).DATARMNET1743c92e66)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        { let __lp = ((&raw mut (*(node_p)).DATARMNET2594c418db)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(skb)).len) as u64)); *__lp = __nv; __nv };
    }
    DATARMNETe767554e6e(skb);
    return (0 as i32);
}

// source line 367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET44499733f2() {
    let mut DATARMNET0e4304d903: u8 = 0 as u8;
    {
        DATARMNET0e4304d903 = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET0e4304d903; let __nv = (__old).wrapping_add(1); DATARMNET0e4304d903 = __nv; __old }; }
            if !(((((DATARMNET0e4304d903) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (DATARMNET148e775ece))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET0e4304d903) as isize))).DATARMNET3dc4262f53)) as *mut list_head));
        }
    }
}

// source line 370
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET90fe3a4b56() {
    let mut DATARMNET63b1a086d5: *mut DATARMNET0331d6732d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d);
    let mut tmp: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut bkt: u64 = 0 as u64;
    {
    }
    spin_lock_bh((((&raw mut (DATARMNETd83ee17944))) as *mut spinlock));
    {
        { { let __v: u64 = (0 as u64); bkt = __v; __v }; { let __v: *mut DATARMNET0331d6732d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d); DATARMNET63b1a086d5 = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = bkt; let __nv = (__old).wrapping_add(1); bkt = __nv; __old }; }
            if !(((((DATARMNET63b1a086d5) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d)))) && (((bkt) < ((512 as u64)))))) { break '__kf_loop_1; }
            {
                DATARMNET63b1a086d5 = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNET58fe8ac797))) as *mut hlist_head)).wrapping_offset((bkt) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET0331d6732d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut DATARMNET0331d6732d = { let mut ____ptr: *mut hlist_node = tmp;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET0331d6732d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d) }) }; DATARMNET63b1a086d5 = __v; __v }; }
                    if !(((!(DATARMNET63b1a086d5).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    hash_del_rcu((((&raw mut (*(DATARMNET63b1a086d5)).list)) as *mut hlist_node));
                }
            }
        }
    }
    {
        { { let __v: u64 = (0 as u64); bkt = __v; __v }; { let __v: *mut DATARMNET0331d6732d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d); DATARMNET63b1a086d5 = __v; __v } };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = bkt; let __nv = (__old).wrapping_add(1); bkt = __nv; __old }; }
            if !(((((DATARMNET63b1a086d5) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d)))) && (((bkt) < ((512 as u64)))))) { break '__kf_loop_3; }
            {
                DATARMNET63b1a086d5 = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNET5750992efb))) as *mut hlist_head)).wrapping_offset((bkt) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET0331d6732d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d) }) };
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __v: *mut DATARMNET0331d6732d = { let mut ____ptr: *mut hlist_node = tmp;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET0331d6732d) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d) }) }; DATARMNET63b1a086d5 = __v; __v }; }
                    if !(((!(DATARMNET63b1a086d5).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_4; }
                    hash_del_rcu((((&raw mut (*(DATARMNET63b1a086d5)).list)) as *mut hlist_node));
                    kfree(((DATARMNET63b1a086d5) as *const core::ffi::c_void));
                    { let __lp = ((&raw mut (DATARMNETecc0627c70).DATARMNET110549da6f)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    { let __old = DATARMNET75ae82094a; let __nv = (__old).wrapping_sub(1); DATARMNET75ae82094a = __nv; __old };
                }
            }
        }
    }
    spin_unlock_bh((((&raw mut (DATARMNETd83ee17944))) as *mut spinlock));
    {
    }
}

