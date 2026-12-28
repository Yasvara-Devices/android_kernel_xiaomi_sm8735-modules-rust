// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_perf_tether_main
// Source: qcom/opensource/datarmnet-ext/perf_tether/rmnet_perf_tether_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut verinfo: [*mut u8; 5] = unsafe { { let mut __init: [*mut u8; 5] = core::mem::zeroed();
__init[0] = ((b"58aa9bee\0".as_ptr()) as *mut u8);
__init[1] = ((b"e218f451\0".as_ptr()) as *mut u8);
__init[2] = ((b"648b7095\0".as_ptr()) as *mut u8);
__init[3] = ((b"7415921c\0".as_ptr()) as *mut u8);
__init[4] = ((b"49af9bd4\0".as_ptr()) as *mut u8);
__init } };
    pub static __param_arr_verinfo: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((5 as u64)) as u32);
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
    pub static mut DATARMNET8a1e9920bf: *mut DATARMNETf9eee4068d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETf9eee4068d);
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut configure_knob1: u32 = (0 as u32);
    pub static __param_str_configure_knob1: [u8; 16] = [99u8, 111u8, 110u8, 102u8, 105u8, 103u8, 117u8, 114u8, 101u8, 95u8, 107u8, 110u8, 111u8, 98u8, 49u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_configure_knob1: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_configure_knob1))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (configure_knob1))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut knob1: u32 = (0 as u32);
    pub static __param_str_knob1: [u8; 6] = [107u8, 110u8, 111u8, 98u8, 49u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_knob1: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_knob1))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (knob1))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut configure_knob2: u32 = (0 as u32);
    pub static __param_str_configure_knob2: [u8; 16] = [99u8, 111u8, 110u8, 102u8, 105u8, 103u8, 117u8, 114u8, 101u8, 95u8, 107u8, 110u8, 111u8, 98u8, 50u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_configure_knob2: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_configure_knob2))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (configure_knob2))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut knob2: u32 = (0 as u32);
    pub static __param_str_knob2: [u8; 6] = [107u8, 110u8, 111u8, 98u8, 50u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_knob2: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_knob2))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (knob2))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    pub static mut DATARMNETcf56327171: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
    pub static mut DATARMNET031f18e039: [hlist_head; 32] = unsafe { { let mut __init: [hlist_head; 32] = core::mem::zeroed();
{ let mut __ri_1: usize = 0; while __ri_1 <= 31 {
__init[__ri_1].first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
__ri_1 += 1; } }
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNETc588a190d4: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (DATARMNETc588a190d4))) as *mut list_head);
__init.prev = (((&raw mut (DATARMNETc588a190d4))) as *mut list_head);
__init } };
    pub static DATARMNET0762b4f121: [rmnet_module_hook_register_info; 3] = unsafe { { let mut __init: [rmnet_module_hook_register_info; 3] = core::mem::zeroed();
__init[0].hooknum = (5 as i32);
__init[0].func = ((DATARMNETe70d5ec61a as *const ()) as *mut core::ffi::c_void);
__init[1].hooknum = (6 as i32);
__init[1].func = ((DATARMNET6ab362e985 as *const ()) as *mut core::ffi::c_void);
__init[2].hooknum = (7 as i32);
__init[2].func = ((DATARMNET136e008d70 as *const ()) as *mut core::ffi::c_void);
__init } };
    pub static mut DATARMNETd9d8382fca: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.notifier_call = Some(DATARMNET6e31e62d2e);
__init.priority = (3 as i32);
__init } };
}
use __globals::verinfo;
use __globals::__param_arr_verinfo;
use __globals::__param_str_verinfo;
use __globals::__param_verinfo;
use __globals::DATARMNET8a1e9920bf;
pub use __globals::configure_knob1;
use __globals::__param_str_configure_knob1;
use __globals::__param_configure_knob1;
pub use __globals::knob1;
use __globals::__param_str_knob1;
use __globals::__param_knob1;
pub use __globals::configure_knob2;
use __globals::__param_str_configure_knob2;
use __globals::__param_configure_knob2;
pub use __globals::knob2;
use __globals::__param_str_knob2;
use __globals::__param_knob2;
use __globals::DATARMNETcf56327171;
use __globals::DATARMNET031f18e039;
pub use __globals::DATARMNETc588a190d4;
use __globals::DATARMNET0762b4f121;
use __globals::DATARMNETd9d8382fca;

core::arch::global_asm!(".globl init_module\n.set init_module, DATARMNET5e4be08a32");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, DATARMNET50e3d76d94");

// source line 42
unsafe extern "C" fn DATARMNET233bccd449(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET76bafbc6ce: *mut i32, mut DATARMNET32b08042b9: i32, mut DATARMNET3a925295d9: i32) -> u32 {
    let mut DATARMNETdfd47b00ff: [u32; 11] = core::mem::zeroed::<[u32; 11]>();
    let mut DATARMNET5ebf661879: u32 = 0 as u32;
    '__lbl_DATARMNET1d7e728ddf: {
        if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
            if (!((tcphdr::__bf_get_syn(((tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff))) as *const tcphdr))) != 0)) {
                break '__lbl_DATARMNET1d7e728ddf;
            }
            if (DATARMNET32b08042b9) != 0 {
                if (!((tcphdr::__bf_get_ack(((tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff))) as *const tcphdr))) != 0)) {
                    break '__lbl_DATARMNET1d7e728ddf;
                }
            } else {
                if (tcphdr::__bf_get_ack(((tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff))) as *const tcphdr))) != 0 {
                    break '__lbl_DATARMNET1d7e728ddf;
                }
            }
            (*((((&raw mut (DATARMNETdfd47b00ff))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (if (DATARMNET3a925295d9) != 0 { (*(ip_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).daddr } else { (*(ip_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).saddr });
            (*((((&raw mut (DATARMNETdfd47b00ff))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (if (DATARMNET3a925295d9) != 0 { (*(ip_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).saddr } else { (*(ip_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).daddr });
            (*((((&raw mut (DATARMNETdfd47b00ff))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((*(ip_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).protocol) as u32);
            (*((((&raw mut (DATARMNETdfd47b00ff))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (((if (DATARMNET3a925295d9) != 0 { (((*(tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).dest) as i32) } else { (((*(tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).source) as i32) })) as u32);
            (*((((&raw mut (DATARMNETdfd47b00ff))) as *mut u32)).wrapping_offset(((4 as i32)) as isize)) = (((if (DATARMNET3a925295d9) != 0 { (((*(tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).source) as i32) } else { (((*(tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).dest) as i32) })) as u32);
            DATARMNET5ebf661879 = (((5 as i32)) as u32);
        } else {
            if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
                if (!((tcphdr::__bf_get_syn(((tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff))) as *const tcphdr))) != 0)) {
                    break '__lbl_DATARMNET1d7e728ddf;
                }
                if (DATARMNET32b08042b9) != 0 {
                    if (!((tcphdr::__bf_get_ack(((tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff))) as *const tcphdr))) != 0)) {
                        break '__lbl_DATARMNET1d7e728ddf;
                    }
                } else {
                    if (tcphdr::__bf_get_ack(((tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff))) as *const tcphdr))) != 0 {
                        break '__lbl_DATARMNET1d7e728ddf;
                    }
                }
                memcpy((((((((((&raw mut (DATARMNETdfd47b00ff))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), (((if (DATARMNET3a925295d9) != 0 { (((&raw mut (((*(ipv6_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).daddr).in6_u).u6_addr8)) as *mut u8) } else { (((&raw mut (((*(ipv6_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).saddr).in6_u).u6_addr8)) as *mut u8) })) as *const core::ffi::c_void), (16u64));
                memcpy((((((((((&raw mut (DATARMNETdfd47b00ff))) as *mut u32)).wrapping_offset(((5 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), (((if (DATARMNET3a925295d9) != 0 { (((&raw mut (((*(ipv6_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).saddr).in6_u).u6_addr8)) as *mut u8) } else { (((&raw mut (((*(ipv6_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).daddr).in6_u).u6_addr8)) as *mut u8) })) as *const core::ffi::c_void), (16u64));
                (*((((&raw mut (DATARMNETdfd47b00ff))) as *mut u32)).wrapping_offset(((8 as i32)) as isize)) = (((*(ipv6_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).nexthdr) as u32);
                (*((((&raw mut (DATARMNETdfd47b00ff))) as *mut u32)).wrapping_offset(((9 as i32)) as isize)) = (((*(tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).dest) as u32);
                (*((((&raw mut (DATARMNETdfd47b00ff))) as *mut u32)).wrapping_offset(((10 as i32)) as isize)) = (((*(tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).source) as u32);
                DATARMNET5ebf661879 = (((11 as i32)) as u32);
            } else {
                break '__lbl_DATARMNET1d7e728ddf;
            }
        }
        (*(DATARMNET76bafbc6ce)) = (1 as i32);
        return jhash2((((((&raw mut (DATARMNETdfd47b00ff))) as *mut u32)) as *const u32), DATARMNET5ebf661879, (0 as u32));
    } // label: DATARMNET1d7e728ddf
    (*(DATARMNET76bafbc6ce)) = (0 as i32);
    return (0 as u32);
    0 as u32
}

// source line 73
unsafe extern "C" fn DATARMNET9d42c8a184(mut DATARMNET2e7cc88971: *mut tcphdr) {
    if (((((tcphdr::__bf_get_syn(((DATARMNET2e7cc88971) as *const tcphdr))) as i32)) != 0) && ((((tcphdr::__bf_get_ack(((DATARMNET2e7cc88971) as *const tcphdr))) as i32)) != 0)) {
        if (configure_knob1) != 0 {
            if ((knob1) > ((((65535 as i32)) as u32))) {
                knob1 = (((65535 as i32)) as u32);
            }
            (*(DATARMNET2e7cc88971)).window = ((((__fswab16(((knob1) as u16))) as i32)) as u16);
        }
        if (configure_knob2) != 0 {
            let mut DATARMNET7b34b7b5be: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            let mut DATARMNET539d2ad3f2: u32 = 0 as u32;
            if ((knob2) > ((14 as u32))) {
                knob2 = (14 as u32);
            }
            DATARMNET539d2ad3f2 = ((((((((((tcphdr::__bf_get_doff(((DATARMNET2e7cc88971) as *const tcphdr))) as i32)).wrapping_mul((4 as i32)))) as u64)).wrapping_sub((20u64)))) as u32);
            DATARMNET7b34b7b5be = (((DATARMNET2e7cc88971).wrapping_offset(((1 as i32)) as isize)) as *mut u8);
            '__kf_loop_1: while ((DATARMNET539d2ad3f2) > ((0 as u32))) {
                let mut DATARMNET969cfb9094: i32 = (((*({ let __old = DATARMNET7b34b7b5be; let __nv = (__old).wrapping_offset(1); DATARMNET7b34b7b5be = __nv; __old }))) as i32);
                let mut DATARMNET68a21637e9: i32 = 0 as i32;
                match ((DATARMNET969cfb9094) as i128) {
                    0 => '__kf_sw_2: {
                        return;
                    },
                    1 => '__kf_sw_2: {
                        { let __old = DATARMNET539d2ad3f2; let __nv = (__old).wrapping_sub(1); DATARMNET539d2ad3f2 = __nv; __old };
                        continue '__kf_loop_1;
                    },
                    _ => '__kf_sw_2: {
                        if ((DATARMNET539d2ad3f2) < ((((2 as i32)) as u32))) {
                            return;
                        }
                        DATARMNET68a21637e9 = (((*({ let __old = DATARMNET7b34b7b5be; let __nv = (__old).wrapping_offset(1); DATARMNET7b34b7b5be = __nv; __old }))) as i32);
                        if ((DATARMNET68a21637e9) < ((2 as i32))) {
                            return;
                        }
                        if ((((DATARMNET68a21637e9) as u32)) > (DATARMNET539d2ad3f2)) {
                            return;
                        }
                        if ((DATARMNET969cfb9094) == ((3 as i32))) {
                            (*(DATARMNET7b34b7b5be)) = ((knob2) as u8);
                        }
                        { let __old = DATARMNET7b34b7b5be; let __nv = __old.wrapping_offset((((DATARMNET68a21637e9).wrapping_sub((2 as i32)))) as isize); DATARMNET7b34b7b5be = __nv; __nv };
                        { let __old = DATARMNET539d2ad3f2; let __nv = __old.wrapping_sub(((DATARMNET68a21637e9) as u32)); DATARMNET539d2ad3f2 = __nv; __nv };
                    },
                }
            }
        }
    }
}

// source line 88
unsafe extern "C" fn DATARMNET94d0b7e790(mut DATARMNET63b1a086d5: *mut DATARMNETb477d446e7, mut DATARMNET543491eb0f: *mut sk_buff) -> i32 {
    if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
        if (((((((((((((*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETdfd47b00ff)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) == ((*(ip_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).saddr))) && ((((*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETdfd47b00ff)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) == ((*(ip_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).daddr))))) && ((((*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETdfd47b00ff)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) == ((((*(ip_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).protocol) as u32)))))) && ((((*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETdfd47b00ff)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) == ((((*(tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).source) as u32)))))) && ((((*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETdfd47b00ff)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) == ((((*(tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).dest) as u32)))))) && ((((*(DATARMNET63b1a086d5)).DATARMNET4b119c4ff3) == ((((5 as i32)) as u32))))) {
            return (0 as i32);
        }
    } else {
        if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
            if (((((((((((!((memcmp((((((((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETdfd47b00ff)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *const core::ffi::c_void), (((((&raw mut (((*(ipv6_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).saddr).in6_u).u6_addr8)) as *mut u8)) as *const core::ffi::c_void), (16u64))) != 0))) && ((!((memcmp((((((((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETdfd47b00ff)) as *mut u32)).wrapping_offset(((5 as i32)) as isize))) as *mut u32)) as *const core::ffi::c_void), (((((&raw mut (((*(ipv6_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).daddr).in6_u).u6_addr8)) as *mut u8)) as *const core::ffi::c_void), (16u64))) != 0))))) && ((((*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETdfd47b00ff)) as *mut u32)).wrapping_offset(((8 as i32)) as isize))) == ((((*(ipv6_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).nexthdr) as u32)))))) && ((((*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETdfd47b00ff)) as *mut u32)).wrapping_offset(((9 as i32)) as isize))) == ((((*(tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).source) as u32)))))) && ((((*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETdfd47b00ff)) as *mut u32)).wrapping_offset(((10 as i32)) as isize))) == ((((*(tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).dest) as u32)))))) && ((((*(DATARMNET63b1a086d5)).DATARMNET4b119c4ff3) == ((((11 as i32)) as u32))))) {
                return (0 as i32);
            }
        }
    }
    return (1 as i32);
}

// source line 109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETe70d5ec61a(mut DATARMNET2e7cc88971: *mut tcphdr, mut DATARMNET543491eb0f: *mut sk_buff) {
    let mut DATARMNET76bafbc6ce: i32 = (0 as i32);
    let mut hash: u32 = 0 as u32;
    let mut DATARMNETfb0677cc3c: u64 = 0 as u64;
    let mut DATARMNET63b1a086d5: *mut DATARMNETb477d446e7 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb477d446e7);
    let mut DATARMNET0386f6f82a: *mut DATARMNETb477d446e7 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb477d446e7);
    if (((!((configure_knob1) != 0))) && ((!((configure_knob2) != 0)))) {
        return;
    }
    hash = DATARMNET233bccd449(DATARMNET543491eb0f, (((&raw mut (DATARMNET76bafbc6ce))) as *mut i32), (1 as i32), (0 as i32));
    if (!((DATARMNET76bafbc6ce) != 0)) {
        return;
    }
    {
        {
            (1 as i32);
            DATARMNETfb0677cc3c = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (DATARMNETcf56327171))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        DATARMNET63b1a086d5 = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNET031f18e039))) as *mut hlist_head)).wrapping_offset((hash_32(hash, (((5 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETb477d446e7) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb477d446e7) }) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNETb477d446e7 = { let mut ____ptr: *mut hlist_node = ((*(DATARMNET63b1a086d5)).hlist).next;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETb477d446e7) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb477d446e7) }) }; DATARMNET63b1a086d5 = __v; __v }; }
            if !(!(DATARMNET63b1a086d5).is_null()) { break '__kf_loop_1; }
            if (!((DATARMNET94d0b7e790(DATARMNET63b1a086d5, DATARMNET543491eb0f)) != 0)) {
                DATARMNET0386f6f82a = DATARMNET63b1a086d5;
                break '__kf_loop_1;
            }
            DATARMNET0386f6f82a = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb477d446e7);
        }
    }
    if (!(!(DATARMNET0386f6f82a).is_null())) {
        spin_unlock_irqrestore((((&raw mut (DATARMNETcf56327171))) as *mut spinlock), DATARMNETfb0677cc3c);
        return;
    }
    if !(DATARMNET63b1a086d5).is_null() {
        hash_del((((&raw mut (*(DATARMNET63b1a086d5)).hlist)) as *mut hlist_node));
        list_add_tail((((&raw mut (*(DATARMNET63b1a086d5)).list)) as *mut list_head), (((&raw mut (DATARMNETc588a190d4))) as *mut list_head));
    }
    spin_unlock_irqrestore((((&raw mut (DATARMNETcf56327171))) as *mut spinlock), DATARMNETfb0677cc3c);
    DATARMNET9d42c8a184(DATARMNET2e7cc88971);
}

// source line 123
unsafe extern "C" fn DATARMNET9eb31df630(mut DATARMNET63b1a086d5: *mut DATARMNETb477d446e7, mut DATARMNET543491eb0f: *mut sk_buff) {
    if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
        (*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETdfd47b00ff)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(ip_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).daddr;
        (*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETdfd47b00ff)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*(ip_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).saddr;
        (*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETdfd47b00ff)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((*(ip_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).protocol) as u32);
        (*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETdfd47b00ff)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (((*(tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).dest) as u32);
        (*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETdfd47b00ff)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)) = (((*(tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).source) as u32);
        (*(DATARMNET63b1a086d5)).DATARMNET4b119c4ff3 = (((5 as i32)) as u32);
    } else {
        if (((((*(DATARMNET543491eb0f)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
            memcpy((((((((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETdfd47b00ff)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (((*(ipv6_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).daddr).in6_u).u6_addr8)) as *mut u8)) as *const core::ffi::c_void), (16u64));
            memcpy((((((((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETdfd47b00ff)) as *mut u32)).wrapping_offset(((5 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (((*(ipv6_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).saddr).in6_u).u6_addr8)) as *mut u8)) as *const core::ffi::c_void), (16u64));
            (*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETdfd47b00ff)) as *mut u32)).wrapping_offset(((8 as i32)) as isize)) = (((*(ipv6_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).nexthdr) as u32);
            (*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETdfd47b00ff)) as *mut u32)).wrapping_offset(((9 as i32)) as isize)) = (((*(tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).dest) as u32);
            (*((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETdfd47b00ff)) as *mut u32)).wrapping_offset(((10 as i32)) as isize)) = (((*(tcp_hdr(((DATARMNET543491eb0f) as *const sk_buff)))).source) as u32);
            (*(DATARMNET63b1a086d5)).DATARMNET4b119c4ff3 = (((11 as i32)) as u32);
        }
    }
}

// source line 142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET6ab362e985(mut DATARMNET543491eb0f: *mut sk_buff) {
    let mut DATARMNET76bafbc6ce: i32 = (0 as i32);
    let mut hash: u32 = 0 as u32;
    let mut DATARMNETfb0677cc3c: u64 = 0 as u64;
    let mut DATARMNET63b1a086d5: *mut DATARMNETb477d446e7 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb477d446e7);
    let mut DATARMNET0386f6f82a: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut DATARMNETae0201901a: i32 = 0 as i32;
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    if (((!((configure_knob1) != 0))) && ((!((configure_knob2) != 0)))) {
        return;
    }
    if (!(((*(DATARMNET543491eb0f)).skb_iif) != 0)) {
        return;
    }
    dev = __dev_get_by_index((((&raw mut (init_net))) as *mut net), (*(DATARMNET543491eb0f)).skb_iif);
    if (!(!(dev).is_null())) {
        return;
    }
    hash = DATARMNET233bccd449(DATARMNET543491eb0f, (((&raw mut (DATARMNET76bafbc6ce))) as *mut i32), (0 as i32), (1 as i32));
    if (!((DATARMNET76bafbc6ce) != 0)) {
        return;
    }
    {
        {
            (1 as i32);
            DATARMNETfb0677cc3c = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (DATARMNETcf56327171))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    DATARMNET63b1a086d5 = { let mut head__: *mut list_head = (((&raw mut (DATARMNETc588a190d4))) as *mut list_head);
let mut pos__: *mut list_head = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(head__)).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) };
(if ((pos__) != (head__)) { { {
}
(((((((pos__) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETb477d446e7) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb477d446e7) }) };
    if !(DATARMNET63b1a086d5).is_null() {
        list_del((((&raw mut (*(DATARMNET63b1a086d5)).list)) as *mut list_head));
        (*(DATARMNET63b1a086d5)).hash = hash;
        DATARMNET9eb31df630(DATARMNET63b1a086d5, DATARMNET543491eb0f);
        hlist_add_head((((&raw mut (*(DATARMNET63b1a086d5)).hlist)) as *mut hlist_node), (((((((&raw mut (DATARMNET031f18e039))) as *mut hlist_head)).wrapping_offset((hash_32((*(DATARMNET63b1a086d5)).hash, (((5 as i32)) as u32))) as isize))) as *mut hlist_head));
    } else {
        {
            { { let __v: i32 = (0 as i32); DATARMNETae0201901a = __v; __v }; { let __v: *mut DATARMNETb477d446e7 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb477d446e7); DATARMNET63b1a086d5 = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNETae0201901a; let __nv = (__old).wrapping_add(1); DATARMNETae0201901a = __nv; __old }; }
                if !(((((DATARMNET63b1a086d5) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb477d446e7)))) && (((((DATARMNETae0201901a) as u64)) < ((32 as u64)))))) { break '__kf_loop_1; }
                {
                    DATARMNET63b1a086d5 = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNET031f18e039))) as *mut hlist_head)).wrapping_offset((DATARMNETae0201901a) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETb477d446e7) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb477d446e7) }) };
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut DATARMNETb477d446e7 = { let mut ____ptr: *mut hlist_node = DATARMNET0386f6f82a;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETb477d446e7) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb477d446e7) }) }; DATARMNET63b1a086d5 = __v; __v }; }
                        if !(((!(DATARMNET63b1a086d5).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                        hash_del((((&raw mut (*(DATARMNET63b1a086d5)).hlist)) as *mut hlist_node));
                        (*(DATARMNET63b1a086d5)).hash = hash;
                        DATARMNET9eb31df630(DATARMNET63b1a086d5, DATARMNET543491eb0f);
                        hlist_add_head((((&raw mut (*(DATARMNET63b1a086d5)).hlist)) as *mut hlist_node), (((((((&raw mut (DATARMNET031f18e039))) as *mut hlist_head)).wrapping_offset((hash_32((*(DATARMNET63b1a086d5)).hash, (((5 as i32)) as u32))) as isize))) as *mut hlist_head));
                        break '__kf_loop_2;
                    }
                }
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (DATARMNETcf56327171))) as *mut spinlock), DATARMNETfb0677cc3c);
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET136e008d70(mut DATARMNET07b1a05079: u8, mut DATARMNETcc6099cb14: u64) {
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut DATARMNET543491eb0f: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNETb87c07b92a: *mut rmnet_map_control_command_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_control_command_header);
    let mut DATARMNETcd32395e82: *mut DATARMNETb0eda9d28e = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb0eda9d28e);
    let mut DATARMNETf937c77d8f: *mut rmnet_map_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_map_header);
    '__lbl_DATARMNETaabe3a05f8: {
        dev = dev_get_by_name((((&raw mut (init_net))) as *mut net), ((b"rmnet_ipa0\0".as_ptr()) as *const u8));
        if (!(!(dev).is_null())) {
            return;
        }
        if ((((DATARMNET07b1a05079) as i32)) == ((1 as i32))) {
            DATARMNET543491eb0f = alloc_skb((((16 as i32)) as u32), (2080 as u32));
            if (!(!(DATARMNET543491eb0f).is_null())) {
                break '__lbl_DATARMNETaabe3a05f8;
            }
            skb_put(DATARMNET543491eb0f, (((16 as i32)) as u32));
            memset((((*(DATARMNET543491eb0f)).data) as *mut core::ffi::c_void), (0 as i32), (((16 as i32)) as u64));
            DATARMNETf937c77d8f = (((*(DATARMNET543491eb0f)).data) as *mut rmnet_map_header);
            rmnet_map_header::__bf_set_cd_bit(((DATARMNETf937c77d8f) as *mut rmnet_map_header), (((1 as i32)) as u8));
            (*(DATARMNETf937c77d8f)).pkt_len = (((((((3072 as i32)) as u16)) as i32)) as u16);
            DATARMNETb87c07b92a = ((((*(DATARMNET543491eb0f)).data).wrapping_offset(((4u64)) as isize)) as *mut rmnet_map_control_command_header);
            (*(DATARMNETb87c07b92a)).command_name = (((27 as i32)) as u8);
            DATARMNETcd32395e82 = (((((*(DATARMNET543491eb0f)).data).wrapping_offset(((4u64)) as isize)).wrapping_offset(((8u64)) as isize)) as *mut DATARMNETb0eda9d28e);
            (*(DATARMNETcd32395e82)).DATARMNETba8c503d04 = (((1 as i32)) as u8);
            (*(DATARMNETcd32395e82)).DATARMNETc59f891d69 = (((!((DATARMNETcc6099cb14) != 0))) as u8);
            (*(DATARMNET543491eb0f)).dev = dev;
            (*(DATARMNET543491eb0f)).protocol = (((((((63744 as i32)) as u16)) as i32)) as u16);
            rmnet_qmap_send(DATARMNET543491eb0f, (((255 as i32)) as u8), ((0 as i32)) != 0);
        }
    } // label: DATARMNETaabe3a05f8
    dev_put(dev);
}

// source line 184
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET5fe3ffe2ab() {
    rmnet_module_hook_register((((&raw const (DATARMNET0762b4f121))) as *const rmnet_module_hook_register_info), (((3 as u64)) as i32));
}

// source line 185
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET229327cbd2() {
    rmnet_module_hook_unregister((((&raw const (DATARMNET0762b4f121))) as *const rmnet_module_hook_register_info), (((3 as u64)) as i32));
}

// source line 187
unsafe extern "C" fn DATARMNETaa549ce89a() -> i32 {
    let mut DATARMNETefc9df3df2: i32 = 0 as i32;
    DATARMNET8a1e9920bf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNETf9eee4068d);
    if (!(!(DATARMNET8a1e9920bf).is_null())) {
        { {
}
_printk(((b"\x013%s(): Resource allocation failed\n\0".as_ptr()) as *const u8), ((b"DATARMNETaa549ce89a\0".as_ptr()) as *const u8)) };
        return ((1 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(DATARMNET8a1e9920bf)).DATARMNETd0ef85194f)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    {
        DATARMNETefc9df3df2 = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNETefc9df3df2; let __nv = (__old).wrapping_add(1); DATARMNETefc9df3df2 = __nv; __old }; }
            if !(((DATARMNETefc9df3df2) < ((50 as i32)))) { break '__kf_loop_1; }
            let mut DATARMNET63b1a086d5: *mut DATARMNETb477d446e7 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb477d446e7);
            DATARMNET63b1a086d5 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((88u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((88u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNETb477d446e7);
            if (!(!(DATARMNET63b1a086d5).is_null())) {
                continue '__kf_loop_1;
            }
            INIT_LIST_HEAD((((&raw mut (*(DATARMNET63b1a086d5)).list)) as *mut list_head));
            INIT_HLIST_NODE((((&raw mut (*(DATARMNET63b1a086d5)).hlist)) as *mut hlist_node));
            list_add_tail((((&raw mut (*(DATARMNET63b1a086d5)).list)) as *mut list_head), (((&raw mut (DATARMNETc588a190d4))) as *mut list_head));
        }
    }
    DATARMNET5fe3ffe2ab();
    return (0 as i32);
}

// source line 198
unsafe extern "C" fn DATARMNET2b8220b2f3() {
    let mut DATARMNET63b1a086d5: *mut DATARMNETb477d446e7 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb477d446e7);
    let mut DATARMNET0386f6f82a: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut DATARMNETae0201901a: i32 = 0 as i32;
    {
        { { let __v: i32 = (0 as i32); DATARMNETae0201901a = __v; __v }; { let __v: *mut DATARMNETb477d446e7 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb477d446e7); DATARMNET63b1a086d5 = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNETae0201901a; let __nv = (__old).wrapping_add(1); DATARMNETae0201901a = __nv; __old }; }
            if !(((((DATARMNET63b1a086d5) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb477d446e7)))) && (((((DATARMNETae0201901a) as u64)) < ((32 as u64)))))) { break '__kf_loop_1; }
            {
                DATARMNET63b1a086d5 = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNET031f18e039))) as *mut hlist_head)).wrapping_offset((DATARMNETae0201901a) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETb477d446e7) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb477d446e7) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut DATARMNETb477d446e7 = { let mut ____ptr: *mut hlist_node = DATARMNET0386f6f82a;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETb477d446e7) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb477d446e7) }) }; DATARMNET63b1a086d5 = __v; __v }; }
                    if !(((!(DATARMNET63b1a086d5).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    hash_del((((&raw mut (*(DATARMNET63b1a086d5)).hlist)) as *mut hlist_node));
                    kfree(((DATARMNET63b1a086d5) as *const core::ffi::c_void));
                }
            }
        }
    }
}

// source line 203
unsafe extern "C" fn DATARMNET66219231cc() {
    let mut DATARMNET63b1a086d5: *mut DATARMNETb477d446e7 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb477d446e7);
    let mut DATARMNET2133db01db: *mut DATARMNETb477d446e7 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb477d446e7);
    {
        { { let __v: *mut DATARMNETb477d446e7 = { {
}
((((((((*((((&raw mut (DATARMNETc588a190d4))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETb477d446e7) }; DATARMNET63b1a086d5 = __v; __v }; { let __v: *mut DATARMNETb477d446e7 = { {
}
(((((((((*(DATARMNET63b1a086d5)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETb477d446e7) }; DATARMNET2133db01db = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut DATARMNETb477d446e7 = DATARMNET2133db01db; DATARMNET63b1a086d5 = __v; __v }; { let __v: *mut DATARMNETb477d446e7 = { {
}
(((((((((*(DATARMNET2133db01db)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETb477d446e7) }; DATARMNET2133db01db = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(DATARMNET63b1a086d5)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (DATARMNETc588a190d4))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(DATARMNET63b1a086d5)).list)) as *mut list_head));
            kfree(((DATARMNET63b1a086d5) as *const core::ffi::c_void));
        }
    }
}

// source line 206
unsafe extern "C" fn DATARMNET3ece352201() {
    DATARMNET229327cbd2();
    DATARMNET66219231cc();
    DATARMNET2b8220b2f3();
    kfree(((DATARMNET8a1e9920bf) as *const core::ffi::c_void));
    DATARMNET8a1e9920bf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETf9eee4068d);
}

// source line 208
unsafe extern "C" fn DATARMNET6e31e62d2e(mut DATARMNET272c159b3c: *mut notifier_block, mut DATARMNET4abd997295: u64, mut DATARMNET3f254bae11: *mut core::ffi::c_void) -> i32 {
    let mut DATARMNET00dcb79bc4: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut DATARMNETb14e52a504: i32 = 0 as i32;
    '__lbl_DATARMNETaabe3a05f8: {
        DATARMNET00dcb79bc4 = netdev_notifier_info_to_dev(((DATARMNET3f254bae11) as *const netdev_notifier_info));
        DATARMNET272c159b3c;
        if (((!(!(DATARMNET00dcb79bc4).is_null()))) || ((strncmp((((((&raw mut (*(DATARMNET00dcb79bc4)).name)) as *mut u8)) as *const u8), ((b"rmnet_data\0".as_ptr()) as *const u8), (((10 as i32)) as u64))) != 0)) {
            break '__lbl_DATARMNETaabe3a05f8;
        }
        match ((DATARMNET4abd997295) as i128) {
            5 => '__kf_sw_1: {
                if !(DATARMNET8a1e9920bf).is_null() {
                    { let __lp = ((&raw mut (*(DATARMNET8a1e9920bf)).DATARMNETd0ef85194f)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    break '__lbl_DATARMNETaabe3a05f8;
                }
                { {
}
_printk(((b"\x016%s(): Initializing on device %s\n\0".as_ptr()) as *const u8), ((b"DATARMNET6e31e62d2e\0".as_ptr()) as *const u8), (((&raw mut (*(DATARMNET00dcb79bc4)).name)) as *mut u8)) };
                DATARMNETb14e52a504 = DATARMNETaa549ce89a();
                if (DATARMNETb14e52a504) != 0 {
                    { {
}
_printk(((b"\x013%s(): Initialization failed\n\0".as_ptr()) as *const u8), ((b"DATARMNET6e31e62d2e\0".as_ptr()) as *const u8)) };
                    break '__lbl_DATARMNETaabe3a05f8;
                }
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                if (!(!(DATARMNET8a1e9920bf).is_null())) {
                    break '__lbl_DATARMNETaabe3a05f8;
                }
                if ({ let __lp = ((&raw mut (*(DATARMNET8a1e9920bf)).DATARMNETd0ef85194f)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) != 0 {
                    break '__lbl_DATARMNETaabe3a05f8;
                }
                { {
}
_printk(((b"\x016%s(): Uninitializing on device %s\n\0".as_ptr()) as *const u8), ((b"DATARMNET6e31e62d2e\0".as_ptr()) as *const u8), (((&raw mut (*(DATARMNET00dcb79bc4)).name)) as *mut u8)) };
                DATARMNET3ece352201();
                break '__kf_sw_1;
            },
            _ => {}
        }
    } // label: DATARMNETaabe3a05f8
    return (0 as i32);
    0 as i32
}

// source line 228
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn DATARMNET5e4be08a32() -> i32 {
    { {
}
_printk(((b"\x016%s(): Loading\n\0".as_ptr()) as *const u8), ((b"DATARMNET5e4be08a32\0".as_ptr()) as *const u8)) };
    return register_netdevice_notifier((((&raw mut (DATARMNETd9d8382fca))) as *mut notifier_block));
}

// source line 231
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn DATARMNET50e3d76d94() {
    { {
}
_printk(((b"\x016%s(): exiting\n\0".as_ptr()) as *const u8), ((b"DATARMNET50e3d76d94\0".as_ptr()) as *const u8)) };
    unregister_netdevice_notifier((((&raw mut (DATARMNETd9d8382fca))) as *mut notifier_block));
}

