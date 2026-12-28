// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_perf_main
// Source: qcom/opensource/datarmnet-ext/perf/rmnet_perf_main.c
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
__init[0] = ((b"71b2019d\0".as_ptr()) as *mut u8);
__init[1] = ((b"1a5fa493\0".as_ptr()) as *mut u8);
__init[2] = ((b"58aa9bee\0".as_ptr()) as *mut u8);
__init[3] = ((b"8ab0a8ee\0".as_ptr()) as *mut u8);
__init[4] = ((b"f22bace0\0".as_ptr()) as *mut u8);
__init[5] = ((b"cc98f08a\0".as_ptr()) as *mut u8);
__init[6] = ((b"ce79321c\0".as_ptr()) as *mut u8);
__init[7] = ((b"5dcdd4c0\0".as_ptr()) as *mut u8);
__init[8] = ((b"4c9b5337\0".as_ptr()) as *mut u8);
__init[9] = ((b"a3babd40\0".as_ptr()) as *mut u8);
__init[10] = ((b"7f078f96\0".as_ptr()) as *mut u8);
__init } };
    pub static mut DATARMNET9e2a491680: [nla_policy; 6] = unsafe { { let mut __init: [nla_policy; 6] = core::mem::zeroed();
__init[1].r#type = (((11 as i32)) as u8);
__init[1].validation_type = (((1 as i32)) as u8);
__init[1].min = (((1u64)) as i16);
__init[1].max = (((1u64)) as i16);
__init[2].r#type = (((11 as i32)) as u8);
__init[2].validation_type = (((1 as i32)) as u8);
__init[2].min = (((1200u64)) as i16);
__init[2].max = (((1200u64)) as i16);
__init[3].r#type = (((11 as i32)) as u8);
__init[3].validation_type = (((1 as i32)) as u8);
__init[3].min = (((16388u64)) as i16);
__init[3].max = (((16388u64)) as i16);
__init[4].r#type = (((11 as i32)) as u8);
__init[4].validation_type = (((1 as i32)) as u8);
__init[4].min = (((4u64)) as i16);
__init[4].max = (((4u64)) as i16);
__init[5].r#type = (((11 as i32)) as u8);
__init[5].validation_type = (((1 as i32)) as u8);
__init[5].min = (((4100u64)) as i16);
__init[5].max = (((4100u64)) as i16);
__init } };
    pub static DATARMNET4e83edd544: [genl_multicast_group; 4] = unsafe { { let mut __init: [genl_multicast_group; 4] = core::mem::zeroed();
__init[0].name[0] = 82u8;
__init[0].name[1] = 77u8;
__init[0].name[2] = 78u8;
__init[0].name[3] = 69u8;
__init[0].name[4] = 84u8;
__init[0].name[5] = 95u8;
__init[0].name[6] = 80u8;
__init[0].name[7] = 69u8;
__init[0].name[8] = 82u8;
__init[0].name[9] = 70u8;
__init[0].name[10] = 95u8;
__init[0].name[11] = 77u8;
__init[0].name[12] = 67u8;
__init[0].name[13] = 95u8;
__init[0].name[14] = 48u8;
__init[1].name[0] = 82u8;
__init[1].name[1] = 77u8;
__init[1].name[2] = 78u8;
__init[1].name[3] = 69u8;
__init[1].name[4] = 84u8;
__init[1].name[5] = 95u8;
__init[1].name[6] = 80u8;
__init[1].name[7] = 69u8;
__init[1].name[8] = 82u8;
__init[1].name[9] = 70u8;
__init[1].name[10] = 95u8;
__init[1].name[11] = 77u8;
__init[1].name[12] = 67u8;
__init[1].name[13] = 95u8;
__init[1].name[14] = 49u8;
__init[2].name[0] = 82u8;
__init[2].name[1] = 77u8;
__init[2].name[2] = 78u8;
__init[2].name[3] = 69u8;
__init[2].name[4] = 84u8;
__init[2].name[5] = 95u8;
__init[2].name[6] = 80u8;
__init[2].name[7] = 69u8;
__init[2].name[8] = 82u8;
__init[2].name[9] = 70u8;
__init[2].name[10] = 95u8;
__init[2].name[11] = 77u8;
__init[2].name[12] = 67u8;
__init[2].name[13] = 95u8;
__init[2].name[14] = 50u8;
__init[3].name[0] = 82u8;
__init[3].name[1] = 77u8;
__init[3].name[2] = 78u8;
__init[3].name[3] = 69u8;
__init[3].name[4] = 84u8;
__init[3].name[5] = 95u8;
__init[3].name[6] = 80u8;
__init[3].name[7] = 69u8;
__init[3].name[8] = 82u8;
__init[3].name[9] = 70u8;
__init[3].name[10] = 95u8;
__init[3].name[11] = 77u8;
__init[3].name[12] = 67u8;
__init[3].name[13] = 95u8;
__init[3].name[14] = 51u8;
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET376884db81: i32 = (0 as i32);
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
    #[unsafe(no_mangle)]
    pub static mut DATARMNETc03b668e4c: bool = ((1 as i32)) != 0;
    pub static __param_str_rmnet_perf_knob0: [u8; 17] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 112u8, 101u8, 114u8, 102u8, 95u8, 107u8, 110u8, 111u8, 98u8, 48u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_rmnet_perf_knob0: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_rmnet_perf_knob0))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_bool))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNETc03b668e4c))) as *mut bool)) as *mut core::ffi::c_void));
__init } };
    pub static mut DATARMNET21c7a3c377: bool = ((1 as i32)) != 0;
    pub static __param_str_rmnet_perf_knob1: [u8; 17] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 112u8, 101u8, 114u8, 102u8, 95u8, 107u8, 110u8, 111u8, 98u8, 49u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_rmnet_perf_knob1: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_rmnet_perf_knob1))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_bool))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNET21c7a3c377))) as *mut bool)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNETceb52e7075: [DATARMNETce5df1988e; 17] = [unsafe { core::mem::zeroed() }; 17];
    pub static DATARMNET95a71e03c1: [rmnet_module_hook_register_info; 9] = unsafe { { let mut __init: [rmnet_module_hook_register_info; 9] = core::mem::zeroed();
__init[0].hooknum = (8 as i32);
__init[0].func = ((DATARMNETf2958615b1 as *const ()) as *mut core::ffi::c_void);
__init[1].hooknum = (9 as i32);
__init[1].func = ((DATARMNET324fe25dad as *const ()) as *mut core::ffi::c_void);
__init[2].hooknum = (10 as i32);
__init[2].func = ((DATARMNET7fa1835595 as *const ()) as *mut core::ffi::c_void);
__init[3].hooknum = (17 as i32);
__init[3].func = ((DATARMNET7b0253229f as *const ()) as *mut core::ffi::c_void);
__init[4].hooknum = (19 as i32);
__init[4].func = ((DATARMNETa7918f2abb as *const ()) as *mut core::ffi::c_void);
__init[5].hooknum = (20 as i32);
__init[5].func = ((DATARMNET941e2135b0 as *const ()) as *mut core::ffi::c_void);
__init[6].hooknum = (21 as i32);
__init[6].func = ((DATARMNETe6269dcf2c as *const ()) as *mut core::ffi::c_void);
__init[7].hooknum = (22 as i32);
__init[7].func = ((DATARMNETc70b241863 as *const ()) as *mut core::ffi::c_void);
__init[8].hooknum = (23 as i32);
__init[8].func = ((DATARMNETc892e451fe as *const ()) as *mut core::ffi::c_void);
__init } };
    pub static DATARMNET1cf1a695d4: [genl_ops; 2] = unsafe { { let mut __init: [genl_ops; 2] = core::mem::zeroed();
__init[0].cmd = (((1 as i32)) as u8);
__init[0].doit = Some(DATARMNET0b2c5bc768);
__init[1].cmd = (((2 as i32)) as u8);
__init[1].doit = Some(DATARMNET114b9148d9);
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..ro_after_init")]
    #[used(compiler)]
    pub static mut DATARMNETe64f65b66c: genl_family = unsafe { { let mut __init: genl_family = core::mem::zeroed();
__init.hdrsize = (0 as u32);
__init.name[0] = 82u8;
__init.name[1] = 77u8;
__init.name[2] = 78u8;
__init.name[3] = 69u8;
__init.name[4] = 84u8;
__init.name[5] = 95u8;
__init.name[6] = 80u8;
__init.name[7] = 69u8;
__init.name[8] = 82u8;
__init.name[9] = 70u8;
__init.version = (((1 as i32)) as u32);
__init.maxattr = (((5 as i32)) as u32);
__init.policy = (((((&raw mut (DATARMNET9e2a491680))) as *mut nla_policy)) as *const nla_policy);
__init.ops = (((&raw const (DATARMNET1cf1a695d4))) as *const genl_ops);
__init.n_ops = (((2 as u64)) as u8);
__init.mcgrps = (((&raw const (DATARMNET4e83edd544))) as *const genl_multicast_group);
__init.n_mcgrps = (((4 as u64)) as u8);
__init } };
}
use __globals::verinfo;
use __globals::DATARMNET9e2a491680;
use __globals::DATARMNET4e83edd544;
pub use __globals::DATARMNET376884db81;
use __globals::__param_arr_verinfo;
use __globals::__param_str_verinfo;
use __globals::__param_verinfo;
pub use __globals::DATARMNETc03b668e4c;
use __globals::__param_str_rmnet_perf_knob0;
use __globals::__param_rmnet_perf_knob0;
use __globals::DATARMNET21c7a3c377;
use __globals::__param_str_rmnet_perf_knob1;
use __globals::__param_rmnet_perf_knob1;
pub use __globals::DATARMNETceb52e7075;
use __globals::DATARMNET95a71e03c1;
use __globals::DATARMNET1cf1a695d4;
pub use __globals::DATARMNETe64f65b66c;

core::arch::global_asm!(".globl init_module\n.set init_module, DATARMNET63abbdc3d3");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, DATARMNETa343229e33");

// source line 89
#[inline(always)]
unsafe extern "C" fn DATARMNETe1ef3edea2(mut DATARMNETa1abb4897c: *mut udphdr) -> bool {
    return ((((((((((__fswab16((*(DATARMNETa1abb4897c)).source)) as i32)) as u16)) as i32)) == ((443 as i32)))) || (((((((((__fswab16((*(DATARMNETa1abb4897c)).dest)) as i32)) as u16)) as i32)) == ((443 as i32)))));
}

// source line 91
unsafe extern "C" fn DATARMNET77ab42949f(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET611d08d671: i32) -> bool {
    let mut DATARMNET352416e828: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut DATARMNETd9bda61912: u8 = 0 as u8;
    let mut DATARMNETa1abb4897c: *mut udphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut udphdr);
    let mut DATARMNET7b1af10647: udphdr = core::mem::zeroed::<udphdr>();
    DATARMNETa1abb4897c = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), DATARMNET611d08d671, (((8u64)) as i32), (((((&raw mut (DATARMNET7b1af10647))) as *mut udphdr)) as *mut core::ffi::c_void))) as *mut udphdr);
    if (((!(!(DATARMNETa1abb4897c).is_null()))) || ((!(DATARMNETe1ef3edea2(DATARMNETa1abb4897c))))) {
        return ((0 as i32)) != 0;
    }
    if ((((((((__fswab16((*(DATARMNETa1abb4897c)).len)) as i32)) as u16)) as u64)) < ((9 as u64))) {
        return ((0 as i32)) != 0;
    }
    DATARMNET352416e828 = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), ((((((DATARMNET611d08d671) as u64)).wrapping_add((8u64)))) as i32), (1 as i32), (((((&raw mut (DATARMNETd9bda61912))) as *mut u8)) as *mut core::ffi::c_void))) as *mut u8);
    if (!(!(DATARMNET352416e828).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((((((*(DATARMNET352416e828))) as i32)) & ((192 as i32)))) == ((192 as i32)));
}

// source line 101
unsafe extern "C" fn DATARMNETee9214ce9b(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET611d08d671: i32) -> i32 {
    if DATARMNET77ab42949f(DATARMNET543491eb0f, DATARMNET611d08d671) {
        (*(DATARMNET543491eb0f)).hash = (0 as u32);
        sk_buff::__bf_set_sw_hash(((DATARMNET543491eb0f) as *mut sk_buff), (((1 as i32)) as u8));
        return (0 as i32);
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETf2958615b1(mut DATARMNET543491eb0f: *mut sk_buff) -> i32 {
    if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
        let mut DATARMNET86f1f2cdc9: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
        let mut DATARMNETbf6548198e: iphdr = core::mem::zeroed::<iphdr>();
        DATARMNET86f1f2cdc9 = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), (0 as i32), (((20u64)) as i32), (((((&raw mut (DATARMNETbf6548198e))) as *mut iphdr)) as *mut core::ffi::c_void))) as *mut iphdr);
        if (((!(!(DATARMNET86f1f2cdc9).is_null()))) || ((((ip_is_fragment(((DATARMNET86f1f2cdc9) as *const iphdr))) as i32)) != 0)) {
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*(DATARMNET86f1f2cdc9)).protocol) as i32)) == ((17 as i32))) {
            if DATARMNET21c7a3c377 {
                DATARMNET2a6d02a6a5(DATARMNET543491eb0f);
            }
            return DATARMNETee9214ce9b(DATARMNET543491eb0f, ((((iphdr::__bf_get_ihl(((DATARMNET86f1f2cdc9) as *const iphdr))) as i32)).wrapping_mul((4 as i32))));
        }
        if (((((*(DATARMNET86f1f2cdc9)).protocol) as i32)) == ((6 as i32))) {
            if DATARMNETc03b668e4c {
                DATARMNET9250714999(DATARMNET543491eb0f);
            }
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
            let mut DATARMNETbf55123e5b: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
            let mut DATARMNETcf1d9e2c1e: ipv6hdr = core::mem::zeroed::<ipv6hdr>();
            let mut DATARMNET611d08d671: i32 = 0 as i32;
            let mut DATARMNET98fed39916: u16 = 0 as u16;
            let mut DATARMNET65293f17c4: u8 = 0 as u8;
            DATARMNETbf55123e5b = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), (0 as i32), (((40u64)) as i32), (((((&raw mut (DATARMNETcf1d9e2c1e))) as *mut ipv6hdr)) as *mut core::ffi::c_void))) as *mut ipv6hdr);
            if (!(!(DATARMNETbf55123e5b).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            DATARMNET65293f17c4 = (*(DATARMNETbf55123e5b)).nexthdr;
            DATARMNET611d08d671 = ipv6_skip_exthdr(((DATARMNET543491eb0f) as *const sk_buff), (((40u64)) as i32), (((&raw mut (DATARMNET65293f17c4))) as *mut u8), (((&raw mut (DATARMNET98fed39916))) as *mut u16));
            if ((((DATARMNET611d08d671) < ((0 as i32)))) || ((((DATARMNET98fed39916) as i32)) != 0)) {
                return ((22 as i32)).wrapping_neg();
            }
            if ((((DATARMNET65293f17c4) as i32)) == ((17 as i32))) {
                if DATARMNET21c7a3c377 {
                    DATARMNET2a6d02a6a5(DATARMNET543491eb0f);
                }
                return DATARMNETee9214ce9b(DATARMNET543491eb0f, DATARMNET611d08d671);
            }
            if ((((DATARMNET65293f17c4) as i32)) == ((6 as i32))) {
                if DATARMNETc03b668e4c {
                    DATARMNET9250714999(DATARMNET543491eb0f);
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET7b0253229f(mut DATARMNET543491eb0f: *mut sk_buff) {
    if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
        let mut DATARMNET86f1f2cdc9: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
        let mut DATARMNETbf6548198e: iphdr = core::mem::zeroed::<iphdr>();
        DATARMNET86f1f2cdc9 = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), (0 as i32), (((20u64)) as i32), (((((&raw mut (DATARMNETbf6548198e))) as *mut iphdr)) as *mut core::ffi::c_void))) as *mut iphdr);
        if (((!(!(DATARMNET86f1f2cdc9).is_null()))) || ((((ip_is_fragment(((DATARMNET86f1f2cdc9) as *const iphdr))) as i32)) != 0)) {
            return;
        }
        if (((((*(DATARMNET86f1f2cdc9)).protocol) as i32)) == ((6 as i32))) {
            if DATARMNETc03b668e4c {
                DATARMNETd8fdde8978(DATARMNET543491eb0f);
            }
        }
    } else {
        if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
            let mut DATARMNETbf55123e5b: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
            let mut DATARMNETcf1d9e2c1e: ipv6hdr = core::mem::zeroed::<ipv6hdr>();
            let mut DATARMNET611d08d671: i32 = 0 as i32;
            let mut DATARMNET98fed39916: u16 = 0 as u16;
            let mut DATARMNET65293f17c4: u8 = 0 as u8;
            DATARMNETbf55123e5b = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), (0 as i32), (((40u64)) as i32), (((((&raw mut (DATARMNETcf1d9e2c1e))) as *mut ipv6hdr)) as *mut core::ffi::c_void))) as *mut ipv6hdr);
            if (!(!(DATARMNETbf55123e5b).is_null())) {
                return;
            }
            DATARMNET65293f17c4 = (*(DATARMNETbf55123e5b)).nexthdr;
            DATARMNET611d08d671 = ipv6_skip_exthdr(((DATARMNET543491eb0f) as *const sk_buff), (((40u64)) as i32), (((&raw mut (DATARMNET65293f17c4))) as *mut u8), (((&raw mut (DATARMNET98fed39916))) as *mut u16));
            if ((((DATARMNET611d08d671) < ((0 as i32)))) || ((((DATARMNET98fed39916) as i32)) != 0)) {
                return;
            }
            if ((((DATARMNET65293f17c4) as i32)) == ((6 as i32))) {
                if DATARMNETc03b668e4c {
                    DATARMNETd8fdde8978(DATARMNET543491eb0f);
                }
            }
        }
    }
}

// source line 144
unsafe extern "C" fn DATARMNET05c4bf8af9(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET611d08d671: i32) {
    if DATARMNET77ab42949f(DATARMNET543491eb0f, DATARMNET611d08d671) {
        (*(DATARMNET543491eb0f)).priority = (((14286874 as i32)) as u32);
    }
}

// source line 147
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET324fe25dad(mut DATARMNET543491eb0f: *mut sk_buff) {
    if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
        let mut DATARMNET86f1f2cdc9: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
        let mut DATARMNETbf6548198e: iphdr = core::mem::zeroed::<iphdr>();
        DATARMNET86f1f2cdc9 = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), (0 as i32), (((20u64)) as i32), (((((&raw mut (DATARMNETbf6548198e))) as *mut iphdr)) as *mut core::ffi::c_void))) as *mut iphdr);
        if (((!(!(DATARMNET86f1f2cdc9).is_null()))) || ((((ip_is_fragment(((DATARMNET86f1f2cdc9) as *const iphdr))) as i32)) != 0)) {
            return;
        }
        if (((((*(DATARMNET86f1f2cdc9)).protocol) as i32)) == ((17 as i32))) {
            if DATARMNET21c7a3c377 {
                DATARMNET5ecc30669c(DATARMNET543491eb0f);
            }
            DATARMNET05c4bf8af9(DATARMNET543491eb0f, ((((iphdr::__bf_get_ihl(((DATARMNET86f1f2cdc9) as *const iphdr))) as i32)).wrapping_mul((4 as i32))));
            return;
        }
        if (((((*(DATARMNET86f1f2cdc9)).protocol) as i32)) == ((6 as i32))) {
            if DATARMNETc03b668e4c {
                DATARMNET9d574e64b1(DATARMNET543491eb0f);
            }
            return;
        }
    } else {
        if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
            let mut DATARMNETbf55123e5b: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
            let mut DATARMNETcf1d9e2c1e: ipv6hdr = core::mem::zeroed::<ipv6hdr>();
            let mut DATARMNET611d08d671: i32 = 0 as i32;
            let mut DATARMNET98fed39916: u16 = 0 as u16;
            let mut DATARMNET65293f17c4: u8 = 0 as u8;
            DATARMNETbf55123e5b = ((skb_header_pointer(((DATARMNET543491eb0f) as *const sk_buff), (0 as i32), (((40u64)) as i32), (((((&raw mut (DATARMNETcf1d9e2c1e))) as *mut ipv6hdr)) as *mut core::ffi::c_void))) as *mut ipv6hdr);
            if (!(!(DATARMNETbf55123e5b).is_null())) {
                return;
            }
            DATARMNET65293f17c4 = (*(DATARMNETbf55123e5b)).nexthdr;
            DATARMNET611d08d671 = ipv6_skip_exthdr(((DATARMNET543491eb0f) as *const sk_buff), (((40u64)) as i32), (((&raw mut (DATARMNET65293f17c4))) as *mut u8), (((&raw mut (DATARMNET98fed39916))) as *mut u16));
            if ((((DATARMNET611d08d671) < ((0 as i32)))) || ((((DATARMNET98fed39916) as i32)) != 0)) {
                return;
            }
            if ((((DATARMNET65293f17c4) as i32)) == ((17 as i32))) {
                if DATARMNET21c7a3c377 {
                    DATARMNET5ecc30669c(DATARMNET543491eb0f);
                }
                DATARMNET05c4bf8af9(DATARMNET543491eb0f, DATARMNET611d08d671);
                return;
            }
            if ((((DATARMNET65293f17c4) as i32)) == ((6 as i32))) {
                if DATARMNETc03b668e4c {
                    DATARMNET9d574e64b1(DATARMNET543491eb0f);
                }
                return;
            }
        }
    }
}

// source line 169
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETa7918f2abb(mut DATARMNET543491eb0f: *mut sk_buff) {
    if (skb_linearize(DATARMNET543491eb0f)) != 0 {
        { {
}
_printk(((b"\x013%s(): Linearization error\n\0".as_ptr()) as *const u8), ((b"DATARMNETa7918f2abb\0".as_ptr()) as *const u8)) };
        return;
    }
    DATARMNET21f4abc439(DATARMNET543491eb0f);
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET941e2135b0(mut mux_id: u8, mut DATARMNET6f031e7934: u32) {
    '__lbl_DATARMNET27d4697979: {
        if (((!((mux_id) != 0))) || (((((mux_id) as i32)) > ((16 as i32))))) {
            break '__lbl_DATARMNET27d4697979;
        }
        match ((DATARMNET6f031e7934) as i128) {
            0 => '__kf_sw_1: {
                { let __lp = ((&raw mut ((((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNETbe4615133d).DATARMNETcd826f85c1).DATARMNET09a124a6d5)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                { let __lp = ((&raw mut ((((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNETbe4615133d).DATARMNETcd826f85c1).DATARMNET9447586660)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                { let __lp = ((&raw mut ((((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNETbe4615133d).DATARMNETcd826f85c1).DATARMNET3507da0e2a)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                { let __lp = ((&raw mut ((((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNETbe4615133d).DATARMNETcd826f85c1).DATARMNETa510b8513c)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                { let __lp = ((&raw mut ((((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNETbe4615133d).DATARMNETcd826f85c1).DATARMNET34fcb79334)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                { let __lp = ((&raw mut ((((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNETbe4615133d).DATARMNETcd826f85c1).DATARMNETda64236809)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                { let __lp = ((&raw mut ((((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNETbe4615133d).DATARMNETcd826f85c1).DATARMNETe6327165c4)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_sw_1;
            },
            7 => '__kf_sw_1: {
                { let __lp = ((&raw mut ((((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNETbe4615133d).DATARMNETcd826f85c1).DATARMNET9dbda9c770)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_sw_1;
            },
            8 => '__kf_sw_1: {
                { let __lp = ((&raw mut ((((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNETbe4615133d).DATARMNETcd826f85c1).DATARMNETaa87614a96)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_sw_1;
            },
            9 => '__kf_sw_1: {
                { let __lp = ((&raw mut ((((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNETbe4615133d).DATARMNETcd826f85c1).DATARMNET232a43aa2e)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_sw_1;
            },
            10 => '__kf_sw_1: {
                { let __lp = ((&raw mut ((((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNETbe4615133d).DATARMNETcd826f85c1).DATARMNET914ce4d7bc)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
    } // label: DATARMNET27d4697979
    return;
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETe6269dcf2c(mut mux_id: u8, mut DATARMNETb2211e57d2: u8, mut len: u64, mut DATARMNET6f031e7934: u32) {
    '__lbl_DATARMNET27d4697979: {
        if (((!((mux_id) != 0))) || (((((mux_id) as i32)) > ((16 as i32))))) {
            break '__lbl_DATARMNET27d4697979;
        }
        if ((((DATARMNETb2211e57d2) as i32)) >= ((16 as i32))) {
            break '__lbl_DATARMNET27d4697979;
        }
        match ((DATARMNET6f031e7934) as i128) {
            0 => '__kf_sw_1: {
                { let __lp = ((&raw mut ((*((((&raw mut (((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNETbe4615133d).DATARMNETc5ec22d8f4)) as *mut DATARMNET980f4f86dc)).wrapping_offset((DATARMNETb2211e57d2) as isize))).DATARMNET209094b7dd)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __lp = ((&raw mut ((*((((&raw mut (((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNETbe4615133d).DATARMNETc5ec22d8f4)) as *mut DATARMNET980f4f86dc)).wrapping_offset((DATARMNETb2211e57d2) as isize))).DATARMNETfdd32eb79e)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                { let __lp = ((&raw mut ((*((((&raw mut (((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNETbe4615133d).DATARMNETc5ec22d8f4)) as *mut DATARMNET980f4f86dc)).wrapping_offset((DATARMNETb2211e57d2) as isize))).DATARMNET6c81844df0)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __lp = ((&raw mut ((*((((&raw mut (((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNETbe4615133d).DATARMNETc5ec22d8f4)) as *mut DATARMNET980f4f86dc)).wrapping_offset((DATARMNETb2211e57d2) as isize))).DATARMNET462c6e2ad3)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                { let __lp = ((&raw mut ((*((((&raw mut (((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNETbe4615133d).DATARMNETc5ec22d8f4)) as *mut DATARMNET980f4f86dc)).wrapping_offset((DATARMNETb2211e57d2) as isize))).DATARMNET8409399739)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __lp = ((&raw mut ((*((((&raw mut (((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNETbe4615133d).DATARMNETc5ec22d8f4)) as *mut DATARMNET980f4f86dc)).wrapping_offset((DATARMNETb2211e57d2) as isize))).DATARMNETcb286ca3be)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                { let __lp = ((&raw mut ((*((((&raw mut (((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNETbe4615133d).DATARMNETc5ec22d8f4)) as *mut DATARMNET980f4f86dc)).wrapping_offset((DATARMNETb2211e57d2) as isize))).DATARMNET2698e2274b)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __lp = ((&raw mut ((*((((&raw mut (((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNETbe4615133d).DATARMNETc5ec22d8f4)) as *mut DATARMNET980f4f86dc)).wrapping_offset((DATARMNETb2211e57d2) as isize))).DATARMNET29b53445ac)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
                break '__kf_sw_1;
            },
            _ => {}
        }
    } // label: DATARMNET27d4697979
    return;
}

// source line 211
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETc70b241863(mut mux_id: u8, mut DATARMNET543491eb0f: *mut sk_buff) {
    '__lbl_DATARMNET27d4697979: {
        if (((!((mux_id) != 0))) || (((((mux_id) as i32)) > ((16 as i32))))) {
            break '__lbl_DATARMNET27d4697979;
        }
        if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
            if (((((*(ip_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).protocol) as i32)) == ((6 as i32))) {
                { let __lp = ((&raw mut ((((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNET0b3510b126).DATARMNET0e6c4cf04c).DATARMNET209094b7dd)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __lp = ((&raw mut ((((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNET0b3510b126).DATARMNET0e6c4cf04c).DATARMNETfdd32eb79e)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(DATARMNET543491eb0f)).len) as u64)); *__lp = __nv; __nv };
            } else {
                if (((((*(ip_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).protocol) as i32)) == ((17 as i32))) {
                    { let __lp = ((&raw mut ((((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNET0b3510b126).DATARMNET0e6c4cf04c).DATARMNET6c81844df0)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    { let __lp = ((&raw mut ((((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNET0b3510b126).DATARMNET0e6c4cf04c).DATARMNET462c6e2ad3)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(DATARMNET543491eb0f)).len) as u64)); *__lp = __nv; __nv };
                }
            }
        }
        if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
            if (((((*(ipv6_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).nexthdr) as i32)) == ((6 as i32))) {
                { let __lp = ((&raw mut ((((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNET0b3510b126).DATARMNET0e6c4cf04c).DATARMNET8409399739)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __lp = ((&raw mut ((((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNET0b3510b126).DATARMNET0e6c4cf04c).DATARMNETcb286ca3be)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(DATARMNET543491eb0f)).len) as u64)); *__lp = __nv; __nv };
            } else {
                if (((((*(ipv6_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).nexthdr) as i32)) == ((17 as i32))) {
                    { let __lp = ((&raw mut ((((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNET0b3510b126).DATARMNET0e6c4cf04c).DATARMNET2698e2274b)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    { let __lp = ((&raw mut ((((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNET0b3510b126).DATARMNET0e6c4cf04c).DATARMNET29b53445ac)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(DATARMNET543491eb0f)).len) as u64)); *__lp = __nv; __nv };
                }
            }
        }
    } // label: DATARMNET27d4697979
    return;
}

// source line 230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETc892e451fe(mut mux_id: u8, mut len: u64) {
    '__lbl_DATARMNET27d4697979: {
        if (((!((mux_id) != 0))) || (((((mux_id) as i32)) > ((16 as i32))))) {
            break '__lbl_DATARMNET27d4697979;
        }
        { let __lp = ((&raw mut (((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNETbe4615133d).DATARMNET11724e6fbe)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __lp = ((&raw mut (((*((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset((mux_id) as isize))).DATARMNETbe4615133d).DATARMNET3e28742e7a)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
    } // label: DATARMNET27d4697979
    return;
}

// source line 244
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET49c17a32bc() {
    rmnet_module_hook_register((((&raw const (DATARMNET95a71e03c1))) as *const rmnet_module_hook_register_info), (((9 as u64)) as i32));
}

// source line 245
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET41e8cc085c() {
    rmnet_module_hook_unregister((((&raw const (DATARMNET95a71e03c1))) as *const rmnet_module_hook_register_info), (((9 as u64)) as i32));
}

// source line 256
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET0b2c5bc768(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNETa13fcf9070: *mut DATARMNETf723c861fa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETf723c861fa);
    let mut DATARMNETddcafd8b91: DATARMNETf698794b6c = core::mem::zeroed::<DATARMNETf698794b6c>();
    let mut DATARMNET4989d95877: i32 = 0 as i32;
    let mut DATARMNET61c2303133: i32 = 0 as i32;
    let mut DATARMNETfb7a00623a: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNET9c5e00ef03: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut DATARMNET1ed9689f7e: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __x: i32 = 0 as i32;
    '__lbl_DATARMNET27d4697979: {
        '__lbl_DATARMNETb042feb7e2: {
            '__lbl_DATARMNET321a78afb9: {
                DATARMNETa13fcf9070 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETf723c861fa);
                DATARMNET4989d95877 = ((1 as i32)).wrapping_neg();
                DATARMNET61c2303133 = ((12 as i32)).wrapping_neg();
                DATARMNETfb7a00623a = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                DATARMNET9c5e00ef03 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
                DATARMNET1ed9689f7e = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                DATARMNETfb7a00623a = genlmsg_new((3776 as u64), (2080 as u32));
                if (!(!(DATARMNETfb7a00623a).is_null())) {
                    { {
}
_printk(((b"\x013%s(): Failed to allocate response skb\n\0".as_ptr()) as *const u8), ((b"DATARMNET0b2c5bc768\0".as_ptr()) as *const u8)) };
                    break '__lbl_DATARMNET27d4697979;
                }
                DATARMNET1ed9689f7e = genlmsg_put(DATARMNETfb7a00623a, (0 as u32), (({ let __old = DATARMNET376884db81; let __nv = (__old).wrapping_add(1); DATARMNET376884db81 = __nv; __old }) as u32), (((((&raw mut (DATARMNETe64f65b66c))) as *mut genl_family)) as *const genl_family), (0 as i32), (((1 as i32)) as u8));
                if (!(!(DATARMNET1ed9689f7e).is_null())) {
                    { {
}
_printk(((b"\x013%s(): Failed to set header pointer\n\0".as_ptr()) as *const u8), ((b"DATARMNET0b2c5bc768\0".as_ptr()) as *const u8)) };
                    break '__lbl_DATARMNETb042feb7e2;
                }
                DATARMNETa13fcf9070 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1200u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1200u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNETf723c861fa);
                if (!(!(DATARMNETa13fcf9070).is_null())) {
                    { {
}
_printk(((b"\x013%s(): Failed to allocate response cmd\n\0".as_ptr()) as *const u8), ((b"DATARMNET0b2c5bc768\0".as_ptr()) as *const u8)) };
                    break '__lbl_DATARMNETb042feb7e2;
                }
                memset((((((&raw mut (DATARMNETddcafd8b91))) as *mut DATARMNETf698794b6c)) as *mut core::ffi::c_void), (0 as i32), (1u64));
                DATARMNET61c2303133 = ((22 as i32)).wrapping_neg();
                DATARMNET9c5e00ef03 = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((1 as i32)) as isize));
                if (!(!(DATARMNET9c5e00ef03).is_null())) {
                    { {
}
_printk(((b"\x013%s(): Failed to get cmd request attribute\n\0".as_ptr()) as *const u8), ((b"DATARMNET0b2c5bc768\0".as_ptr()) as *const u8)) };
                    break '__lbl_DATARMNET321a78afb9;
                }
                DATARMNET4989d95877 = nla_memcpy((((((&raw mut (DATARMNETddcafd8b91))) as *mut DATARMNETf698794b6c)) as *mut core::ffi::c_void), ((DATARMNET9c5e00ef03) as *const nlattr), (((1u64)) as i32));
                if ((DATARMNET4989d95877) <= ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s(): Failed to copy cmd request attribute\n\0".as_ptr()) as *const u8), ((b"DATARMNET0b2c5bc768\0".as_ptr()) as *const u8)) };
                    break '__lbl_DATARMNET321a78afb9;
                }
                if (((((DATARMNETddcafd8b91).mux_id) as i32)) > ((16 as i32))) {
                    { {
}
_printk(((b"\x013%s(): Unsupported mux id %u\n\0".as_ptr()) as *const u8), ((b"DATARMNET0b2c5bc768\0".as_ptr()) as *const u8), (((DATARMNETddcafd8b91).mux_id) as i32)) };
                    break '__lbl_DATARMNET321a78afb9;
                }
                DATARMNET61c2303133 = (0 as i32);
                memcpy((((((&raw mut (*(DATARMNETa13fcf9070)).DATARMNETa57ae53d4c)) as *mut DATARMNETce5df1988e)) as *mut core::ffi::c_void), (((((((((&raw mut (DATARMNETceb52e7075))) as *mut DATARMNETce5df1988e)).wrapping_offset(((DATARMNETddcafd8b91).mux_id) as isize))) as *mut DATARMNETce5df1988e)) as *const core::ffi::c_void), (1192u64));
            } // label: DATARMNET321a78afb9
            (*(DATARMNETa13fcf9070)).DATARMNETfdf7997f18 = (({ let mut __x: i32 = DATARMNET61c2303133;
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) as u16);
            if (!((nla_put(DATARMNETfb7a00623a, (2 as i32), (((1200u64)) as i32), ((DATARMNETa13fcf9070) as *const core::ffi::c_void))) != 0)) {
                kfree(((DATARMNETa13fcf9070) as *const core::ffi::c_void));
                genlmsg_end(DATARMNETfb7a00623a, DATARMNET1ed9689f7e);
                return genlmsg_reply(DATARMNETfb7a00623a, DATARMNET54338da2ff);
            } else {
                { {
}
_printk(((b"\x013%s(): Failed to copy cmd response attribute\n\0".as_ptr()) as *const u8), ((b"DATARMNET0b2c5bc768\0".as_ptr()) as *const u8)) };
            }
            kfree(((DATARMNETa13fcf9070) as *const core::ffi::c_void));
        } // label: DATARMNETb042feb7e2
        nlmsg_free(DATARMNETfb7a00623a);
    } // label: DATARMNET27d4697979
    return DATARMNET61c2303133;
    0 as i32
}

// source line 295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET21f4abc439(mut DATARMNET543491eb0f: *mut sk_buff) {
    let mut DATARMNETb65c469a15: u8 = 0 as u8;
    let mut DATARMNET3be93329cd: *mut DATARMNET0276dc600a = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0276dc600a);
    let mut DATARMNET8b1565b348: *mut qmap_cmd_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmap_cmd_hdr);
    let mut DATARMNET1bd2c6f90a: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNET1ed9689f7e: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut DATARMNETb14e52a504: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_DATARMNET27d4697979: {
        '__lbl_DATARMNETb042feb7e2: {
            '__lbl_DATARMNET321a78afb9: {
                DATARMNETb65c469a15 = (((12u64)) as u8);
                DATARMNET3be93329cd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0276dc600a);
                DATARMNET8b1565b348 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmap_cmd_hdr);
                DATARMNET1bd2c6f90a = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                DATARMNET1ed9689f7e = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                DATARMNETb14e52a504 = ((22 as i32)).wrapping_neg();
                DATARMNET1bd2c6f90a = genlmsg_new((3776 as u64), (2080 as u32));
                if (!(!(DATARMNET1bd2c6f90a).is_null())) {
                    { {
}
_printk(((b"\x013%s(): Failed to indication skb\n\0".as_ptr()) as *const u8), ((b"DATARMNET21f4abc439\0".as_ptr()) as *const u8)) };
                    break '__lbl_DATARMNET27d4697979;
                }
                DATARMNET1ed9689f7e = genlmsg_put(DATARMNET1bd2c6f90a, (0 as u32), (({ let __old = DATARMNET376884db81; let __nv = (__old).wrapping_add(1); DATARMNET376884db81 = __nv; __old }) as u32), (((((&raw mut (DATARMNETe64f65b66c))) as *mut genl_family)) as *const genl_family), (0 as i32), (((2 as i32)) as u8));
                if (!(!(DATARMNET1ed9689f7e).is_null())) {
                    { {
}
_printk(((b"\x013%s(): Failed to set header pointer\n\0".as_ptr()) as *const u8), ((b"DATARMNET21f4abc439\0".as_ptr()) as *const u8)) };
                    break '__lbl_DATARMNETb042feb7e2;
                }
                DATARMNET3be93329cd = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4100u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4100u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNET0276dc600a);
                if (!(!(DATARMNET3be93329cd).is_null())) {
                    { {
}
_printk(((b"\x013%s(): Failed to allocate indication cmd\n\0".as_ptr()) as *const u8), ((b"DATARMNET21f4abc439\0".as_ptr()) as *const u8)) };
                    break '__lbl_DATARMNETb042feb7e2;
                }
                if (((*(DATARMNET543491eb0f)).len) <= (((DATARMNETb65c469a15) as u32))) {
                    { {
}
_printk(((b"\x013%s(): Incoming cmd size is invalid\n\0".as_ptr()) as *const u8), ((b"DATARMNET21f4abc439\0".as_ptr()) as *const u8)) };
                    break '__lbl_DATARMNET321a78afb9;
                }
                DATARMNET8b1565b348 = (((*(DATARMNET543491eb0f)).data) as *mut qmap_cmd_hdr);
                (*(DATARMNET3be93329cd)).DATARMNETaab62d18d0 = (((((*(DATARMNET543491eb0f)).len).wrapping_sub(((DATARMNETb65c469a15) as u32)))) as u16);
                (*(DATARMNET3be93329cd)).cmd_name = (*(DATARMNET8b1565b348)).cmd_name;
                (*(DATARMNET3be93329cd)).ack = qmap_cmd_hdr::__bf_get_cmd_type(((DATARMNET8b1565b348) as *const qmap_cmd_hdr));
                memcpy((((((&raw mut (*(DATARMNET3be93329cd)).DATARMNET7dcd62530f)) as *mut u8)) as *mut core::ffi::c_void), ((((*(DATARMNET543491eb0f)).data).wrapping_offset((((DATARMNETb65c469a15) as i32)) as isize)) as *const core::ffi::c_void), (((*(DATARMNET3be93329cd)).DATARMNETaab62d18d0) as u64));
                if (nla_put(DATARMNET1bd2c6f90a, (5 as i32), (((4100u64)) as i32), ((DATARMNET3be93329cd) as *const core::ffi::c_void))) != 0 {
                    { {
}
_printk(((b"\x013%s(): Failed to copy cmd indication attribute\n\0".as_ptr()) as *const u8), ((b"DATARMNET21f4abc439\0".as_ptr()) as *const u8)) };
                    break '__lbl_DATARMNET321a78afb9;
                }
                genlmsg_end(DATARMNET1bd2c6f90a, DATARMNET1ed9689f7e);
                kfree(((DATARMNET3be93329cd) as *const core::ffi::c_void));
                DATARMNETb14e52a504 = genlmsg_multicast((((((&raw mut (DATARMNETe64f65b66c))) as *mut genl_family)) as *const genl_family), DATARMNET1bd2c6f90a, (0 as u32), (0 as u32), (2080 as u32));
                if ((DATARMNETb14e52a504) == (((22 as i32)).wrapping_neg())) {
                    { {
}
_printk(((b"\x013%s(): Invalid group for multicast\n\0".as_ptr()) as *const u8), ((b"DATARMNET21f4abc439\0".as_ptr()) as *const u8)) };
                    break '__lbl_DATARMNETb042feb7e2;
                }
                return;
            } // label: DATARMNET321a78afb9
            kfree(((DATARMNET3be93329cd) as *const core::ffi::c_void));
        } // label: DATARMNETb042feb7e2
        nlmsg_free(DATARMNET1bd2c6f90a);
    } // label: DATARMNET27d4697979
    return;
}

// source line 328
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETaee3327083(mut cmd: *mut DATARMNETec7dafaa2f) -> i32 {
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut DATARMNETaab62d18d0: i32 = 0 as i32;
    let mut DATARMNET8b1565b348: *mut qmap_cmd_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmap_cmd_hdr);
    let mut DATARMNET543491eb0f: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNET7dcd62530f: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut DATARMNET61c2303133: i32 = 0 as i32;
    '__lbl_DATARMNET27d4697979: {
        '__lbl_DATARMNETb042feb7e2: {
            dev = dev_get_by_name((((&raw mut (init_net))) as *mut net), ((b"rmnet_ipa0\0".as_ptr()) as *const u8));
            DATARMNETaab62d18d0 = (((((12u64)).wrapping_add((((*(cmd)).DATARMNETaab62d18d0) as u64)))) as i32);
            DATARMNET8b1565b348 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmap_cmd_hdr);
            DATARMNET543491eb0f = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            DATARMNET7dcd62530f = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            DATARMNET61c2303133 = ((19 as i32)).wrapping_neg();
            if (!(!(dev).is_null())) {
                { {
}
_printk(((b"\x013%s(): Unable to get reference to device\n\0".as_ptr()) as *const u8), ((b"DATARMNETaee3327083\0".as_ptr()) as *const u8)) };
                break '__lbl_DATARMNET27d4697979;
            }
            DATARMNET543491eb0f = alloc_skb(((DATARMNETaab62d18d0) as u32), (2080 as u32));
            if (!(!(DATARMNET543491eb0f).is_null())) {
                { {
}
_printk(((b"\x013%s(): Unable to allocate memory for cmd\n\0".as_ptr()) as *const u8), ((b"DATARMNETaee3327083\0".as_ptr()) as *const u8)) };
                DATARMNET61c2303133 = ((12 as i32)).wrapping_neg();
                break '__lbl_DATARMNETb042feb7e2;
            }
            skb_put(DATARMNET543491eb0f, ((DATARMNETaab62d18d0) as u32));
            memset((((*(DATARMNET543491eb0f)).data) as *mut core::ffi::c_void), (0 as i32), ((DATARMNETaab62d18d0) as u64));
            DATARMNET8b1565b348 = (((*(DATARMNET543491eb0f)).data) as *mut qmap_cmd_hdr);
            qmap_cmd_hdr::__bf_set_cd_bit(((DATARMNET8b1565b348) as *mut qmap_cmd_hdr), (((1 as i32)) as u8));
            (*(DATARMNET8b1565b348)).mux_id = (0 as u8);
            (*(DATARMNET8b1565b348)).pkt_len = ((((__fswab16((((((8u64)).wrapping_add((((*(cmd)).DATARMNETaab62d18d0) as u64)))) as u16))) as i32)) as u16);
            (*(DATARMNET8b1565b348)).cmd_name = (*(cmd)).cmd_name;
            qmap_cmd_hdr::__bf_set_cmd_type(((DATARMNET8b1565b348) as *mut qmap_cmd_hdr), (*(cmd)).ack);
            DATARMNET7dcd62530f = ((*(DATARMNET543491eb0f)).data).wrapping_offset(((12u64)) as isize);
            memcpy(((DATARMNET7dcd62530f) as *mut core::ffi::c_void), (((((&raw mut (*(cmd)).DATARMNET7dcd62530f)) as *mut u8)) as *const core::ffi::c_void), (((*(cmd)).DATARMNETaab62d18d0) as u64));
            (*(DATARMNET543491eb0f)).dev = dev;
            (*(DATARMNET543491eb0f)).protocol = (((((((63744 as i32)) as u16)) as i32)) as u16);
            DATARMNET61c2303133 = rmnet_qmap_send(DATARMNET543491eb0f, (((255 as i32)) as u8), ((0 as i32)) != 0);
        } // label: DATARMNETb042feb7e2
        dev_put(dev);
    } // label: DATARMNET27d4697979
    return DATARMNET61c2303133;
    0 as i32
}

// source line 350
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET114b9148d9(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNETddcafd8b91: *mut DATARMNETec7dafaa2f = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETec7dafaa2f);
    let mut DATARMNETa13fcf9070: DATARMNETa312f70a7c = core::mem::zeroed::<DATARMNETa312f70a7c>();
    let mut DATARMNET4989d95877: i32 = 0 as i32;
    let mut DATARMNET61c2303133: i32 = 0 as i32;
    let mut DATARMNETfb7a00623a: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNET9c5e00ef03: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut DATARMNET1ed9689f7e: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __x: i32 = 0 as i32;
    '__lbl_DATARMNET27d4697979: {
        '__lbl_DATARMNETb042feb7e2: {
            '__lbl_DATARMNET321a78afb9: {
                '__lbl_DATARMNET55f99d18f5: {
                    DATARMNETddcafd8b91 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETec7dafaa2f);
                    DATARMNET4989d95877 = ((1 as i32)).wrapping_neg();
                    DATARMNET61c2303133 = ((12 as i32)).wrapping_neg();
                    DATARMNETfb7a00623a = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                    DATARMNET9c5e00ef03 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
                    DATARMNET1ed9689f7e = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                    DATARMNETfb7a00623a = genlmsg_new((3776 as u64), (2080 as u32));
                    if (!(!(DATARMNETfb7a00623a).is_null())) {
                        { {
}
_printk(((b"\x013%s(): Failed to allocate response skb\n\0".as_ptr()) as *const u8), ((b"DATARMNET114b9148d9\0".as_ptr()) as *const u8)) };
                        break '__lbl_DATARMNET27d4697979;
                    }
                    DATARMNET1ed9689f7e = genlmsg_put(DATARMNETfb7a00623a, (0 as u32), (({ let __old = DATARMNET376884db81; let __nv = (__old).wrapping_add(1); DATARMNET376884db81 = __nv; __old }) as u32), (((((&raw mut (DATARMNETe64f65b66c))) as *mut genl_family)) as *const genl_family), (0 as i32), (((2 as i32)) as u8));
                    if (!(!(DATARMNET1ed9689f7e).is_null())) {
                        { {
}
_printk(((b"\x013%s(): Failed to set header pointer\n\0".as_ptr()) as *const u8), ((b"DATARMNET114b9148d9\0".as_ptr()) as *const u8)) };
                        break '__lbl_DATARMNETb042feb7e2;
                    }
                    memset((((((&raw mut (DATARMNETa13fcf9070))) as *mut DATARMNETa312f70a7c)) as *mut core::ffi::c_void), (0 as i32), (4u64));
                    DATARMNETddcafd8b91 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16388u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16388u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNETec7dafaa2f);
                    if (!(!(DATARMNETddcafd8b91).is_null())) {
                        { {
}
_printk(((b"\x013%s(): Failed to allocate request cmd\n\0".as_ptr()) as *const u8), ((b"DATARMNET114b9148d9\0".as_ptr()) as *const u8)) };
                        break '__lbl_DATARMNET321a78afb9;
                    }
                    DATARMNET61c2303133 = ((22 as i32)).wrapping_neg();
                    DATARMNET9c5e00ef03 = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((3 as i32)) as isize));
                    if (!(!(DATARMNET9c5e00ef03).is_null())) {
                        { {
}
_printk(((b"\x013%s(): Failed to get cmd request attribute\n\0".as_ptr()) as *const u8), ((b"DATARMNET114b9148d9\0".as_ptr()) as *const u8)) };
                        break '__lbl_DATARMNET55f99d18f5;
                    }
                    DATARMNET4989d95877 = nla_memcpy(((DATARMNETddcafd8b91) as *mut core::ffi::c_void), ((DATARMNET9c5e00ef03) as *const nlattr), (((16388u64)) as i32));
                    if ((DATARMNET4989d95877) <= ((0 as i32))) {
                        { {
}
_printk(((b"\x013%s(): Failed to copy cmd request attribute\n\0".as_ptr()) as *const u8), ((b"DATARMNET114b9148d9\0".as_ptr()) as *const u8)) };
                        break '__lbl_DATARMNET55f99d18f5;
                    }
                    match (((((*(DATARMNETddcafd8b91)).cmd_name) as i32)) as i128) {
                        31 | 32 | 40 | 42 => '__kf_sw_1: {
                            break '__kf_sw_1;
                        },
                        _ => '__kf_sw_1: {
                            { {
}
_printk(((b"\x013%s(): Unsupported command %u\n\0".as_ptr()) as *const u8), ((b"DATARMNET114b9148d9\0".as_ptr()) as *const u8), (((*(DATARMNETddcafd8b91)).cmd_name) as i32)) };
                            break '__lbl_DATARMNET55f99d18f5;
                        },
                    }
                    if (((!(((*(DATARMNETddcafd8b91)).DATARMNETaab62d18d0) != 0))) || ((((((*(DATARMNETddcafd8b91)).DATARMNETaab62d18d0) as i32)) > ((16000 as i32))))) {
                        { {
}
_printk(((b"\x013%s(): Unsupported length %u\n\0".as_ptr()) as *const u8), ((b"DATARMNET114b9148d9\0".as_ptr()) as *const u8), (((*(DATARMNETddcafd8b91)).DATARMNETaab62d18d0) as i32)) };
                        break '__lbl_DATARMNET55f99d18f5;
                    }
                    (DATARMNETa13fcf9070).cmd_name = (*(DATARMNETddcafd8b91)).cmd_name;
                    DATARMNET61c2303133 = DATARMNETaee3327083(DATARMNETddcafd8b91);
                } // label: DATARMNET55f99d18f5
                kfree(((DATARMNETddcafd8b91) as *const core::ffi::c_void));
            } // label: DATARMNET321a78afb9
            (DATARMNETa13fcf9070).DATARMNETfdf7997f18 = (({ let mut __x: i32 = DATARMNET61c2303133;
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) as u16);
            if (!((nla_put(DATARMNETfb7a00623a, (4 as i32), (((4u64)) as i32), (((((&raw mut (DATARMNETa13fcf9070))) as *mut DATARMNETa312f70a7c)) as *const core::ffi::c_void))) != 0)) {
                genlmsg_end(DATARMNETfb7a00623a, DATARMNET1ed9689f7e);
                return genlmsg_reply(DATARMNETfb7a00623a, DATARMNET54338da2ff);
            } else {
                { {
}
_printk(((b"\x013%s(): Failed to copy cmd response attribute\n\0".as_ptr()) as *const u8), ((b"DATARMNET114b9148d9\0".as_ptr()) as *const u8)) };
            }
        } // label: DATARMNETb042feb7e2
        nlmsg_free(DATARMNETfb7a00623a);
    } // label: DATARMNET27d4697979
    return DATARMNET61c2303133;
    0 as i32
}

// source line 393
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET31ff8cdc40() -> i32 {
    return genl_register_family((((&raw mut (DATARMNETe64f65b66c))) as *mut genl_family));
}

// source line 394
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET8e1548cd2e() {
    genl_unregister_family((((((&raw mut (DATARMNETe64f65b66c))) as *mut genl_family)) as *const genl_family));
}

// source line 396
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn DATARMNET63abbdc3d3() -> i32 {
    let mut DATARMNETb14e52a504: i32 = 0 as i32;
    '__lbl_DATARMNET27d4697979: {
        '__lbl_DATARMNETb042feb7e2: {
            '__lbl_DATARMNET321a78afb9: {
                { {
}
_printk(((b"\x016%s(): Loading\n\0".as_ptr()) as *const u8), ((b"DATARMNET63abbdc3d3\0".as_ptr()) as *const u8)) };
                DATARMNETb14e52a504 = DATARMNET7e9995246e();
                if (DATARMNETb14e52a504) != 0 {
                    break '__lbl_DATARMNET27d4697979;
                }
                DATARMNETb14e52a504 = DATARMNETe80a33d544();
                if (DATARMNETb14e52a504) != 0 {
                    break '__lbl_DATARMNETb042feb7e2;
                }
                DATARMNETb14e52a504 = DATARMNET31ff8cdc40();
                if (DATARMNETb14e52a504) != 0 {
                    { {
}
_printk(((b"\x013%s(): Failed to register generic netlink family\n\0".as_ptr()) as *const u8), ((b"DATARMNET63abbdc3d3\0".as_ptr()) as *const u8)) };
                    break '__lbl_DATARMNET321a78afb9;
                }
                DATARMNET49c17a32bc();
            } // label: DATARMNET321a78afb9
            DATARMNET4b5170a1ef();
        } // label: DATARMNETb042feb7e2
        DATARMNET38bb6f2b7a();
    } // label: DATARMNET27d4697979
    return DATARMNETb14e52a504;
    0 as i32
}

// source line 406
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn DATARMNETa343229e33() {
    DATARMNET41e8cc085c();
    DATARMNET8e1548cd2e();
    DATARMNET4b5170a1ef();
    DATARMNET38bb6f2b7a();
    { {
}
_printk(((b"\x016%s(): exiting\n\0".as_ptr()) as *const u8), ((b"DATARMNETa343229e33\0".as_ptr()) as *const u8)) };
}

