// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_wlan_genl
// Source: qcom/opensource/datarmnet-ext/wlan/rmnet_wlan_genl.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_rmnet_wlan_t1_nla_parse_nested"]
    fn nla_parse_nested(tb: *mut *mut nlattr, maxtype: i32, nla: *const nlattr, policy: *const nla_policy, extack: *mut netlink_ext_ack) -> i32;
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut DATARMNET19c5fce390: [nla_policy; 2] = unsafe { { let mut __init: [nla_policy; 2] = core::mem::zeroed();
__init[1].r#type = (((11 as i32)) as u8);
__init[1].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[1], (((8u64)) as i16));
nla_policy::__fld_set_max(&raw mut __init[1], (((8u64)) as i16));
__init } };
    pub static mut DATARMNET0381a65e93: [nla_policy; 11] = unsafe { { let mut __init: [nla_policy; 11] = core::mem::zeroed();
__init[1].r#type = (((9 as i32)) as u8);
__init[1].nested_policy = (((((&raw mut (DATARMNET19c5fce390))) as *mut nla_policy)) as *const nla_policy);
__init[1].len = (((1 as u64)) as u16);
__init[2].r#type = (((10 as i32)) as u8);
__init[2].len = (((15 as i32)) as u16);
__init[3].r#type = (((10 as i32)) as u8);
__init[3].len = (((48 as i32)) as u16);
__init[4].r#type = (((10 as i32)) as u8);
__init[4].len = (((15 as i32)) as u16);
__init[5].r#type = (((2 as i32)) as u8);
__init[6].r#type = (((1 as i32)) as u8);
__init[7].r#type = (((10 as i32)) as u8);
__init[7].len = (((48 as i32)) as u16);
__init[8].r#type = (((10 as i32)) as u8);
__init[8].len = (((48 as i32)) as u16);
__init[9].r#type = (((2 as i32)) as u8);
__init[10].r#type = (((2 as i32)) as u8);
__init } };
    pub static mut DATARMNET61e8f41aae: genl_family = unsafe { { let mut __init: genl_family = core::mem::zeroed();
__init.name[0] = 82u8;
__init.name[1] = 77u8;
__init.name[2] = 78u8;
__init.name[3] = 69u8;
__init.name[4] = 84u8;
__init.name[5] = 95u8;
__init.name[6] = 87u8;
__init.name[7] = 76u8;
__init.name[8] = 65u8;
__init.name[9] = 78u8;
__init.version = (((1 as i32)) as u32);
__init.maxattr = (((10 as i32)) as u32);
__init.policy = (((((&raw mut (DATARMNET0381a65e93))) as *mut nla_policy)) as *const nla_policy);
__init.ops = (((&raw const (DATARMNETf9df19988d))) as *const genl_ops);
__init.n_ops = (((14 as u64)) as u8);
__init } };
    pub static DATARMNETf9df19988d: [genl_ops; 14] = unsafe { { let mut __init: [genl_ops; 14] = core::mem::zeroed();
__init[0].cmd = (((1 as i32)) as u8);
__init[0].doit = Some(DATARMNET72501635c8);
__init[1].cmd = (((2 as i32)) as u8);
__init[1].doit = Some(DATARMNET41dd9b14ab);
__init[2].cmd = (((3 as i32)) as u8);
__init[2].doit = Some(DATARMNETf1fa473089);
__init[3].cmd = (((4 as i32)) as u8);
__init[3].doit = Some(DATARMNETcd9478470c);
__init[4].cmd = (((5 as i32)) as u8);
__init[4].doit = Some(DATARMNETb86993aefb);
__init[5].cmd = (((6 as i32)) as u8);
__init[5].doit = Some(DATARMNETc175a08219);
__init[6].cmd = (((7 as i32)) as u8);
__init[6].doit = Some(DATARMNETc5f6c112ec);
__init[7].cmd = (((8 as i32)) as u8);
__init[7].doit = Some(DATARMNETa6aec23397);
__init[8].cmd = (((9 as i32)) as u8);
__init[8].doit = Some(DATARMNETa4773cb837);
__init[9].cmd = (((10 as i32)) as u8);
__init[9].doit = Some(DATARMNET16add73734);
__init[10].cmd = (((11 as i32)) as u8);
__init[10].doit = Some(DATARMNETb318ed4796);
__init[11].cmd = (((12 as i32)) as u8);
__init[11].doit = Some(DATARMNET6a53c4576d);
__init[12].cmd = (((13 as i32)) as u8);
__init[12].doit = Some(DATARMNET425149b729);
__init[13].cmd = (((14 as i32)) as u8);
__init[13].doit = Some(DATARMNETc0cc5d08ba);
__init } };
}
use __globals::DATARMNET19c5fce390;
use __globals::DATARMNET0381a65e93;
use __globals::DATARMNET61e8f41aae;
use __globals::DATARMNETf9df19988d;

core::arch::global_asm!(".globl init_module\n.set init_module, DATARMNET7eb0fa5c8f");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, DATARMNET7a381832d5");

// source line 37
unsafe extern "C" fn DATARMNET72501635c8(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET759bcdbf61: [*mut nlattr; 2] = core::mem::zeroed::<[*mut nlattr; 2]>();
    let mut DATARMNETcadc2ef9aa: *mut DATARMNETb89ecedefc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb89ecedefc);
    let mut DATARMNETef7cdd7b6b: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut DATARMNETef77661260: u32 = 0 as u32;
    let mut DATARMNET4b119c4ff3: i32 = 0 as i32;
    let mut DATARMNETb14e52a504: i32 = 0 as i32;
    let mut __extack: *mut netlink_ext_ack = (core::ptr::null_mut::<core::ffi::c_void>() as *mut netlink_ext_ack);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __extack__2: *mut netlink_ext_ack = (core::ptr::null_mut::<core::ffi::c_void>() as *mut netlink_ext_ack);
    let mut DATARMNET3396919a68: *mut DATARMNETb89ecedefc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb89ecedefc);
    let mut __extack__4: *mut netlink_ext_ack = (core::ptr::null_mut::<core::ffi::c_void>() as *mut netlink_ext_ack);
    let mut __extack__6: *mut netlink_ext_ack = (core::ptr::null_mut::<core::ffi::c_void>() as *mut netlink_ext_ack);
    let mut __extack__8: *mut netlink_ext_ack = (core::ptr::null_mut::<core::ffi::c_void>() as *mut netlink_ext_ack);
    static __msg: [u8; 23] = [77u8, 117u8, 115u8, 116u8, 32u8, 115u8, 117u8, 112u8, 112u8, 108u8, 121u8, 32u8, 116u8, 117u8, 112u8, 108u8, 101u8, 32u8, 105u8, 110u8, 102u8, 111u8, 0u8];
    static __msg__1: [u8; 11] = [75u8, 101u8, 114u8, 110u8, 101u8, 108u8, 32u8, 79u8, 79u8, 77u8, 0u8];
    static __msg__3: [u8; 25] = [77u8, 117u8, 115u8, 116u8, 32u8, 115u8, 112u8, 101u8, 99u8, 105u8, 102u8, 121u8, 32u8, 116u8, 117u8, 112u8, 108u8, 101u8, 32u8, 101u8, 110u8, 116u8, 114u8, 121u8, 0u8];
    static __msg__5: [u8; 20] = [73u8, 110u8, 118u8, 97u8, 108u8, 105u8, 100u8, 32u8, 73u8, 80u8, 32u8, 112u8, 114u8, 111u8, 116u8, 111u8, 99u8, 111u8, 108u8, 0u8];
    static __msg__7: [u8; 27] = [73u8, 110u8, 118u8, 97u8, 108u8, 105u8, 100u8, 32u8, 116u8, 114u8, 97u8, 110u8, 115u8, 112u8, 111u8, 114u8, 116u8, 32u8, 112u8, 114u8, 111u8, 116u8, 111u8, 99u8, 111u8, 108u8, 0u8];
    '__lbl_DATARMNETbf4095f79e: {
        DATARMNETef77661260 = (0 as u32);
        DATARMNETb14e52a504 = (0 as i32);
        if (!(!((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((1 as i32)) as isize))).is_null())) {
            {
                __extack = (*(DATARMNET54338da2ff)).extack;
                do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
                if !(__extack).is_null() {
                    (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        {
            { { let __v: *mut nlattr = ((nla_data((((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as *mut nlattr); DATARMNETef7cdd7b6b = __v; __v }; { let __v: i32 = ((nla_len((((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as i32); DATARMNET4b119c4ff3 = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut nlattr = nla_next(((DATARMNETef7cdd7b6b) as *const nlattr), (((&raw mut (DATARMNET4b119c4ff3))) as *mut i32)); DATARMNETef7cdd7b6b = __v; __v }; }
                if !((nla_ok(((DATARMNETef7cdd7b6b) as *const nlattr), DATARMNET4b119c4ff3)) != 0) { break '__kf_loop_1; }
                { let __old = DATARMNETef77661260; let __nv = (__old).wrapping_add(1); DATARMNETef77661260 = __nv; __old };
            }
        }
        DATARMNETcadc2ef9aa = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((DATARMNETef77661260) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((DATARMNETef77661260) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNETb89ecedefc);
        if (!(!(DATARMNETcadc2ef9aa).is_null())) {
            {
                __extack__2 = (*(DATARMNET54338da2ff)).extack;
                do_trace_netlink_extack((((&raw const (__msg__1))) as *const u8));
                if !(__extack__2).is_null() {
                    (*(__extack__2))._msg = (((&raw const (__msg__1))) as *const u8);
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        DATARMNETef77661260 = (0 as u32);
        {
            { { let __v: *mut nlattr = ((nla_data((((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as *mut nlattr); DATARMNETef7cdd7b6b = __v; __v }; { let __v: i32 = ((nla_len((((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as i32); DATARMNET4b119c4ff3 = __v; __v } };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut nlattr = nla_next(((DATARMNETef7cdd7b6b) as *const nlattr), (((&raw mut (DATARMNET4b119c4ff3))) as *mut i32)); DATARMNETef7cdd7b6b = __v; __v }; }
                if !((nla_ok(((DATARMNETef7cdd7b6b) as *const nlattr), DATARMNET4b119c4ff3)) != 0) { break '__kf_loop_2; }
                DATARMNETb14e52a504 = nla_parse_nested((((&raw mut (DATARMNET759bcdbf61))) as *mut *mut nlattr), (1 as i32), ((DATARMNETef7cdd7b6b) as *const nlattr), (((((&raw mut (DATARMNET19c5fce390))) as *mut nla_policy)) as *const nla_policy), (*(DATARMNET54338da2ff)).extack);
                if (DATARMNETb14e52a504) != 0 {
                    break '__lbl_DATARMNETbf4095f79e;
                }
                if (!(!((*((((&raw mut (DATARMNET759bcdbf61))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
                    {
                        __extack__4 = (*(DATARMNET54338da2ff)).extack;
                        do_trace_netlink_extack((((&raw const (__msg__3))) as *const u8));
                        if !(__extack__4).is_null() {
                            (*(__extack__4))._msg = (((&raw const (__msg__3))) as *const u8);
                        }
                    }
                    break '__lbl_DATARMNETbf4095f79e;
                }
                DATARMNET3396919a68 = ((nla_data((((*((((&raw mut (DATARMNET759bcdbf61))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as *mut DATARMNETb89ecedefc);
                if (((((((*(DATARMNET3396919a68)).DATARMNET0d956cc77a) as i32)) != ((4 as i32)))) && ((((((*(DATARMNET3396919a68)).DATARMNET0d956cc77a) as i32)) != ((6 as i32))))) {
                    {
                        __extack__6 = (*(DATARMNET54338da2ff)).extack;
                        do_trace_netlink_extack((((&raw const (__msg__5))) as *const u8));
                        if !(__extack__6).is_null() {
                            (*(__extack__6))._msg = (((&raw const (__msg__5))) as *const u8);
                        }
                    }
                    break '__lbl_DATARMNETbf4095f79e;
                }
                if (((((((((*(DATARMNET3396919a68)).DATARMNET4924e79411) as i32)) != ((6 as i32)))) && ((((((*(DATARMNET3396919a68)).DATARMNET4924e79411) as i32)) != ((17 as i32)))))) && ((((((*(DATARMNET3396919a68)).DATARMNET4924e79411) as i32)) != ((50 as i32))))) {
                    {
                        __extack__8 = (*(DATARMNET54338da2ff)).extack;
                        do_trace_netlink_extack((((&raw const (__msg__7))) as *const u8));
                        if !(__extack__8).is_null() {
                            (*(__extack__8))._msg = (((&raw const (__msg__7))) as *const u8);
                        }
                    }
                    break '__lbl_DATARMNETbf4095f79e;
                }
                memcpy(((((((DATARMNETcadc2ef9aa).wrapping_offset((DATARMNETef77661260) as isize))) as *mut DATARMNETb89ecedefc)) as *mut core::ffi::c_void), ((DATARMNET3396919a68) as *const core::ffi::c_void), (8u64));
                { let __old = DATARMNETef77661260; let __nv = (__old).wrapping_add(1); DATARMNETef77661260 = __nv; __old };
            }
        }
        DATARMNETb14e52a504 = DATARMNET53f12a0f7d(DATARMNETcadc2ef9aa, DATARMNETef77661260, DATARMNET54338da2ff);
    } // label: DATARMNETbf4095f79e
    kfree(((DATARMNETcadc2ef9aa) as *const core::ffi::c_void));
    return DATARMNETb14e52a504;
    0 as i32
}

// source line 71
unsafe extern "C" fn DATARMNET41dd9b14ab(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET759bcdbf61: [*mut nlattr; 2] = core::mem::zeroed::<[*mut nlattr; 2]>();
    let mut DATARMNETcadc2ef9aa: *mut DATARMNETb89ecedefc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb89ecedefc);
    let mut DATARMNETef7cdd7b6b: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut DATARMNETef77661260: u32 = 0 as u32;
    let mut DATARMNET4b119c4ff3: i32 = 0 as i32;
    let mut DATARMNETb14e52a504: i32 = 0 as i32;
    let mut __extack: *mut netlink_ext_ack = (core::ptr::null_mut::<core::ffi::c_void>() as *mut netlink_ext_ack);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __extack__2: *mut netlink_ext_ack = (core::ptr::null_mut::<core::ffi::c_void>() as *mut netlink_ext_ack);
    let mut DATARMNET3396919a68: *mut DATARMNETb89ecedefc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETb89ecedefc);
    let mut __extack__4: *mut netlink_ext_ack = (core::ptr::null_mut::<core::ffi::c_void>() as *mut netlink_ext_ack);
    static __msg: [u8; 23] = [77u8, 117u8, 115u8, 116u8, 32u8, 115u8, 117u8, 112u8, 112u8, 108u8, 121u8, 32u8, 116u8, 117u8, 112u8, 108u8, 101u8, 32u8, 105u8, 110u8, 102u8, 111u8, 0u8];
    static __msg__1: [u8; 11] = [75u8, 101u8, 114u8, 110u8, 101u8, 108u8, 32u8, 79u8, 79u8, 77u8, 0u8];
    static __msg__3: [u8; 25] = [77u8, 117u8, 115u8, 116u8, 32u8, 115u8, 112u8, 101u8, 99u8, 105u8, 102u8, 121u8, 32u8, 116u8, 117u8, 112u8, 108u8, 101u8, 32u8, 101u8, 110u8, 116u8, 114u8, 121u8, 0u8];
    '__lbl_DATARMNETbf4095f79e: {
        DATARMNETef77661260 = (0 as u32);
        if (!(!((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((1 as i32)) as isize))).is_null())) {
            {
                __extack = (*(DATARMNET54338da2ff)).extack;
                do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
                if !(__extack).is_null() {
                    (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        {
            { { let __v: *mut nlattr = ((nla_data((((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as *mut nlattr); DATARMNETef7cdd7b6b = __v; __v }; { let __v: i32 = ((nla_len((((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as i32); DATARMNET4b119c4ff3 = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut nlattr = nla_next(((DATARMNETef7cdd7b6b) as *const nlattr), (((&raw mut (DATARMNET4b119c4ff3))) as *mut i32)); DATARMNETef7cdd7b6b = __v; __v }; }
                if !((nla_ok(((DATARMNETef7cdd7b6b) as *const nlattr), DATARMNET4b119c4ff3)) != 0) { break '__kf_loop_1; }
                { let __old = DATARMNETef77661260; let __nv = (__old).wrapping_add(1); DATARMNETef77661260 = __nv; __old };
            }
        }
        DATARMNETcadc2ef9aa = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((DATARMNETef77661260) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((DATARMNETef77661260) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNETb89ecedefc);
        if (!(!(DATARMNETcadc2ef9aa).is_null())) {
            {
                __extack__2 = (*(DATARMNET54338da2ff)).extack;
                do_trace_netlink_extack((((&raw const (__msg__1))) as *const u8));
                if !(__extack__2).is_null() {
                    (*(__extack__2))._msg = (((&raw const (__msg__1))) as *const u8);
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        DATARMNETef77661260 = (0 as u32);
        {
            { { let __v: *mut nlattr = ((nla_data((((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as *mut nlattr); DATARMNETef7cdd7b6b = __v; __v }; { let __v: i32 = ((nla_len((((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as i32); DATARMNET4b119c4ff3 = __v; __v } };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut nlattr = nla_next(((DATARMNETef7cdd7b6b) as *const nlattr), (((&raw mut (DATARMNET4b119c4ff3))) as *mut i32)); DATARMNETef7cdd7b6b = __v; __v }; }
                if !((nla_ok(((DATARMNETef7cdd7b6b) as *const nlattr), DATARMNET4b119c4ff3)) != 0) { break '__kf_loop_2; }
                DATARMNETb14e52a504 = nla_parse_nested((((&raw mut (DATARMNET759bcdbf61))) as *mut *mut nlattr), (1 as i32), ((DATARMNETef7cdd7b6b) as *const nlattr), (((((&raw mut (DATARMNET19c5fce390))) as *mut nla_policy)) as *const nla_policy), (*(DATARMNET54338da2ff)).extack);
                if (DATARMNETb14e52a504) != 0 {
                    break '__lbl_DATARMNETbf4095f79e;
                }
                if (!(!((*((((&raw mut (DATARMNET759bcdbf61))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
                    {
                        __extack__4 = (*(DATARMNET54338da2ff)).extack;
                        do_trace_netlink_extack((((&raw const (__msg__3))) as *const u8));
                        if !(__extack__4).is_null() {
                            (*(__extack__4))._msg = (((&raw const (__msg__3))) as *const u8);
                        }
                    }
                    DATARMNETb14e52a504 = ((22 as i32)).wrapping_neg();
                    break '__lbl_DATARMNETbf4095f79e;
                }
                DATARMNET3396919a68 = ((nla_data((((*((((&raw mut (DATARMNET759bcdbf61))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as *mut DATARMNETb89ecedefc);
                memcpy(((((((DATARMNETcadc2ef9aa).wrapping_offset((DATARMNETef77661260) as isize))) as *mut DATARMNETb89ecedefc)) as *mut core::ffi::c_void), ((DATARMNET3396919a68) as *const core::ffi::c_void), (8u64));
                { let __old = DATARMNETef77661260; let __nv = (__old).wrapping_add(1); DATARMNETef77661260 = __nv; __old };
            }
        }
        DATARMNETb14e52a504 = DATARMNET07f6485c9b(DATARMNETcadc2ef9aa, DATARMNETef77661260, DATARMNET54338da2ff);
    } // label: DATARMNETbf4095f79e
    kfree(((DATARMNETcadc2ef9aa) as *const core::ffi::c_void));
    return DATARMNETb14e52a504;
    0 as i32
}

// source line 97
unsafe extern "C" fn DATARMNETf1fa473089(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNETef7cdd7b6b: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut DATARMNET9954a624ac: i32 = 0 as i32;
    let mut DATARMNET268a8314cf: i32 = 0 as i32;
    if (((!(!((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((2 as i32)) as isize))).is_null()))) || ((!(!((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((6 as i32)) as isize))).is_null())))) {
        {
            static __msg: [u8; 37] = [77u8, 117u8, 115u8, 116u8, 32u8, 115u8, 112u8, 101u8, 99u8, 105u8, 102u8, 121u8, 32u8, 100u8, 101u8, 118u8, 105u8, 99u8, 101u8, 32u8, 97u8, 110u8, 100u8, 32u8, 110u8, 101u8, 116u8, 119u8, 111u8, 114u8, 107u8, 32u8, 105u8, 110u8, 102u8, 111u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    DATARMNETef7cdd7b6b = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((2 as i32)) as isize));
    DATARMNET9954a624ac = ((nla_get_u8((((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((6 as i32)) as isize))) as *const nlattr))) as i32);
    if ((((((DATARMNET9954a624ac) != ((0 as i32)))) && (((DATARMNET9954a624ac) != ((1 as i32)))))) && (((DATARMNET9954a624ac) != ((2 as i32))))) {
        {
            static __msg: [u8; 28] = [78u8, 101u8, 116u8, 119u8, 111u8, 114u8, 107u8, 32u8, 116u8, 121u8, 112u8, 101u8, 32u8, 110u8, 111u8, 116u8, 32u8, 115u8, 117u8, 112u8, 112u8, 111u8, 114u8, 116u8, 101u8, 100u8, 33u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((DATARMNET9954a624ac) == ((1 as i32))) {
        DATARMNET268a8314cf = DATARMNET92e5468fc5(((nla_data(((DATARMNETef7cdd7b6b) as *const nlattr))) as *mut u8), DATARMNET54338da2ff);
    } else {
        DATARMNET268a8314cf = DATARMNET97b2388e63(((nla_data(((DATARMNETef7cdd7b6b) as *const nlattr))) as *mut u8), DATARMNET54338da2ff);
    }
    return DATARMNET268a8314cf;
}

// source line 113
unsafe extern "C" fn DATARMNETcd9478470c(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNETef7cdd7b6b: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut DATARMNET9954a624ac: i32 = 0 as i32;
    let mut DATARMNET268a8314cf: i32 = 0 as i32;
    if (((!(!((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((2 as i32)) as isize))).is_null()))) || ((!(!((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((6 as i32)) as isize))).is_null())))) {
        {
            static __msg: [u8; 44] = [75u8, 101u8, 114u8, 110u8, 101u8, 108u8, 32u8, 101u8, 114u8, 114u8, 111u8, 114u8, 44u8, 32u8, 117u8, 110u8, 114u8, 101u8, 103u8, 105u8, 115u8, 116u8, 101u8, 114u8, 105u8, 110u8, 103u8, 32u8, 110u8, 111u8, 116u8, 105u8, 102u8, 105u8, 101u8, 114u8, 32u8, 102u8, 97u8, 105u8, 108u8, 101u8, 100u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    DATARMNET9954a624ac = ((nla_get_u8((((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((6 as i32)) as isize))) as *const nlattr))) as i32);
    DATARMNETef7cdd7b6b = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((2 as i32)) as isize));
    if ((((((DATARMNET9954a624ac) != ((0 as i32)))) && (((DATARMNET9954a624ac) != ((1 as i32)))))) && (((DATARMNET9954a624ac) != ((2 as i32))))) {
        {
            static __msg: [u8; 28] = [78u8, 101u8, 116u8, 119u8, 111u8, 114u8, 107u8, 32u8, 116u8, 121u8, 112u8, 101u8, 32u8, 110u8, 111u8, 116u8, 32u8, 115u8, 117u8, 112u8, 112u8, 111u8, 114u8, 116u8, 101u8, 100u8, 33u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((DATARMNET9954a624ac) == ((1 as i32))) {
        DATARMNET268a8314cf = DATARMNET9d7bb9a63d(((nla_data(((DATARMNETef7cdd7b6b) as *const nlattr))) as *mut u8), DATARMNET54338da2ff);
    } else {
        DATARMNET268a8314cf = DATARMNETa903cd5994(((nla_data(((DATARMNETef7cdd7b6b) as *const nlattr))) as *mut u8), DATARMNET54338da2ff);
    }
    if (DATARMNET268a8314cf) != 0 {
        static __msg: [u8; 44] = [75u8, 101u8, 114u8, 110u8, 101u8, 108u8, 32u8, 101u8, 114u8, 114u8, 111u8, 114u8, 44u8, 32u8, 117u8, 110u8, 114u8, 101u8, 103u8, 105u8, 115u8, 116u8, 101u8, 114u8, 105u8, 110u8, 103u8, 32u8, 110u8, 111u8, 116u8, 105u8, 102u8, 105u8, 101u8, 114u8, 32u8, 102u8, 97u8, 105u8, 108u8, 101u8, 100u8, 0u8];
        let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
        do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
        if !(__extack).is_null() {
            (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
        }
    }
    return DATARMNET268a8314cf;
}

// source line 131
unsafe extern "C" fn DATARMNETb86993aefb(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET2d4b4cfc9e: DATARMNET8d3c2559ca = core::mem::zeroed::<DATARMNET8d3c2559ca>();
    let mut DATARMNETef7cdd7b6b: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut DATARMNETd7f4d7c495: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut DATARMNET268a8314cf: i32 = 0 as i32;
    if (((((!(!((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((3 as i32)) as isize))).is_null()))) || ((!(!((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((4 as i32)) as isize))).is_null()))))) || ((!(!((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((6 as i32)) as isize))).is_null())))) {
        {
            static __msg: [u8; 46] = [77u8, 117u8, 115u8, 116u8, 32u8, 115u8, 112u8, 101u8, 99u8, 105u8, 102u8, 121u8, 32u8, 70u8, 87u8, 68u8, 32u8, 100u8, 101u8, 118u8, 105u8, 99u8, 101u8, 44u8, 32u8, 97u8, 100u8, 100u8, 114u8, 101u8, 115u8, 115u8, 44u8, 32u8, 97u8, 110u8, 100u8, 32u8, 110u8, 101u8, 116u8, 119u8, 111u8, 114u8, 107u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (DATARMNET2d4b4cfc9e).DATARMNET9954a624ac = nla_get_u8((((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((6 as i32)) as isize))) as *const nlattr));
    DATARMNETef7cdd7b6b = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((3 as i32)) as isize));
    DATARMNETd7f4d7c495 = ((nla_data(((DATARMNETef7cdd7b6b) as *const nlattr))) as *mut u8);
    if !(strnchr(((DATARMNETd7f4d7c495) as *const u8), ((nla_len(((DATARMNETef7cdd7b6b) as *const nlattr))) as u64), (58 as i32))).is_null() {
        if ((in6_pton(((DATARMNETd7f4d7c495) as *const u8), ((nla_len(((DATARMNETef7cdd7b6b) as *const nlattr))) as i32), (((&raw mut (*(((&raw mut (*((DATARMNET8d3c2559ca::__fld_ptr_DATARMNET5700daac01((((&raw mut (DATARMNET2d4b4cfc9e))) as *mut DATARMNET8d3c2559ca))) as *mut in6_addr)).in6_u)) as *mut __anon_rec_caa1bdb3535e)).u6_addr8)) as *mut u8), ((1 as i32)).wrapping_neg(), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8))) != ((1 as i32))) {
            {
                static __msg: [u8; 31] = [70u8, 87u8, 68u8, 32u8, 97u8, 100u8, 100u8, 114u8, 101u8, 115u8, 115u8, 32u8, 105u8, 115u8, 32u8, 105u8, 110u8, 118u8, 97u8, 108u8, 105u8, 100u8, 32u8, 105u8, 110u8, 32u8, 73u8, 80u8, 118u8, 54u8, 0u8];
                let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
                do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
                if !(__extack).is_null() {
                    (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        (DATARMNET2d4b4cfc9e).DATARMNET0d956cc77a = (((6 as i32)) as u8);
    } else {
        if ((in4_pton(((DATARMNETd7f4d7c495) as *const u8), ((nla_len(((DATARMNETef7cdd7b6b) as *const nlattr))) as i32), (((((&raw mut (DATARMNET2d4b4cfc9e).DATARMNET0dc14167a1)) as *mut u32)) as *mut u8), ((1 as i32)).wrapping_neg(), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8))) != ((1 as i32))) {
            {
                static __msg: [u8; 31] = [70u8, 87u8, 68u8, 32u8, 97u8, 100u8, 100u8, 114u8, 101u8, 115u8, 115u8, 32u8, 105u8, 115u8, 32u8, 105u8, 110u8, 118u8, 97u8, 108u8, 105u8, 100u8, 32u8, 105u8, 110u8, 32u8, 73u8, 80u8, 118u8, 52u8, 0u8];
                let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
                do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
                if !(__extack).is_null() {
                    (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        (DATARMNET2d4b4cfc9e).DATARMNET0d956cc77a = (((4 as i32)) as u8);
    }
    DATARMNETef7cdd7b6b = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((4 as i32)) as isize));
    (DATARMNET2d4b4cfc9e).DATARMNET57656f6f2f = dev_get_by_name(genl_info_net(((DATARMNET54338da2ff) as *const genl_info)), ((nla_data(((DATARMNETef7cdd7b6b) as *const nlattr))) as *const u8));
    if (!(!((DATARMNET2d4b4cfc9e).DATARMNET57656f6f2f).is_null())) {
        {
            static __msg: [u8; 24] = [73u8, 110u8, 118u8, 97u8, 108u8, 105u8, 100u8, 32u8, 70u8, 87u8, 68u8, 32u8, 100u8, 101u8, 118u8, 105u8, 99u8, 101u8, 32u8, 110u8, 97u8, 109u8, 101u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    DATARMNET268a8314cf = DATARMNET947eb110d2((((&raw mut (DATARMNET2d4b4cfc9e))) as *mut DATARMNET8d3c2559ca), DATARMNET54338da2ff);
    dev_put((DATARMNET2d4b4cfc9e).DATARMNET57656f6f2f);
    return DATARMNET268a8314cf;
}

// source line 161
unsafe extern "C" fn DATARMNETc175a08219(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET2d4b4cfc9e: DATARMNET8d3c2559ca = core::mem::zeroed::<DATARMNET8d3c2559ca>();
    let mut DATARMNETef7cdd7b6b: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut DATARMNETd7f4d7c495: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut DATARMNET268a8314cf: i32 = 0 as i32;
    if (((((!(!((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((3 as i32)) as isize))).is_null()))) || ((!(!((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((4 as i32)) as isize))).is_null()))))) || ((!(!((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((6 as i32)) as isize))).is_null())))) {
        {
            static __msg: [u8; 36] = [77u8, 117u8, 115u8, 116u8, 32u8, 115u8, 112u8, 101u8, 99u8, 105u8, 102u8, 121u8, 32u8, 70u8, 87u8, 68u8, 32u8, 100u8, 101u8, 118u8, 105u8, 99u8, 101u8, 32u8, 97u8, 110u8, 100u8, 32u8, 97u8, 100u8, 100u8, 114u8, 101u8, 115u8, 115u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (DATARMNET2d4b4cfc9e).DATARMNET9954a624ac = nla_get_u8((((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((6 as i32)) as isize))) as *const nlattr));
    DATARMNETef7cdd7b6b = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((3 as i32)) as isize));
    DATARMNETd7f4d7c495 = ((nla_data(((DATARMNETef7cdd7b6b) as *const nlattr))) as *mut u8);
    if !(strnchr(((DATARMNETd7f4d7c495) as *const u8), ((nla_len(((DATARMNETef7cdd7b6b) as *const nlattr))) as u64), (58 as i32))).is_null() {
        if ((in6_pton(((DATARMNETd7f4d7c495) as *const u8), ((nla_len(((DATARMNETef7cdd7b6b) as *const nlattr))) as i32), (((&raw mut (*(((&raw mut (*((DATARMNET8d3c2559ca::__fld_ptr_DATARMNET5700daac01((((&raw mut (DATARMNET2d4b4cfc9e))) as *mut DATARMNET8d3c2559ca))) as *mut in6_addr)).in6_u)) as *mut __anon_rec_caa1bdb3535e)).u6_addr8)) as *mut u8), ((1 as i32)).wrapping_neg(), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8))) != ((1 as i32))) {
            {
                static __msg: [u8; 31] = [70u8, 87u8, 68u8, 32u8, 97u8, 100u8, 100u8, 114u8, 101u8, 115u8, 115u8, 32u8, 105u8, 115u8, 32u8, 105u8, 110u8, 118u8, 97u8, 108u8, 105u8, 100u8, 32u8, 105u8, 110u8, 32u8, 73u8, 80u8, 118u8, 54u8, 0u8];
                let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
                do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
                if !(__extack).is_null() {
                    (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        (DATARMNET2d4b4cfc9e).DATARMNET0d956cc77a = (((6 as i32)) as u8);
    } else {
        if ((in4_pton(((DATARMNETd7f4d7c495) as *const u8), ((nla_len(((DATARMNETef7cdd7b6b) as *const nlattr))) as i32), (((((&raw mut (DATARMNET2d4b4cfc9e).DATARMNET0dc14167a1)) as *mut u32)) as *mut u8), ((1 as i32)).wrapping_neg(), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8))) != ((1 as i32))) {
            {
                static __msg: [u8; 31] = [70u8, 87u8, 68u8, 32u8, 97u8, 100u8, 100u8, 114u8, 101u8, 115u8, 115u8, 32u8, 105u8, 115u8, 32u8, 105u8, 110u8, 118u8, 97u8, 108u8, 105u8, 100u8, 32u8, 105u8, 110u8, 32u8, 73u8, 80u8, 118u8, 52u8, 0u8];
                let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
                do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
                if !(__extack).is_null() {
                    (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        (DATARMNET2d4b4cfc9e).DATARMNET0d956cc77a = (((4 as i32)) as u8);
    }
    DATARMNETef7cdd7b6b = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((4 as i32)) as isize));
    (DATARMNET2d4b4cfc9e).DATARMNET57656f6f2f = dev_get_by_name(genl_info_net(((DATARMNET54338da2ff) as *const genl_info)), ((nla_data(((DATARMNETef7cdd7b6b) as *const nlattr))) as *const u8));
    if (!(!((DATARMNET2d4b4cfc9e).DATARMNET57656f6f2f).is_null())) {
        {
            static __msg: [u8; 24] = [73u8, 110u8, 118u8, 97u8, 108u8, 105u8, 100u8, 32u8, 70u8, 87u8, 68u8, 32u8, 100u8, 101u8, 118u8, 105u8, 99u8, 101u8, 32u8, 110u8, 97u8, 109u8, 101u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    DATARMNET268a8314cf = DATARMNETb8b35fdc18((((&raw mut (DATARMNET2d4b4cfc9e))) as *mut DATARMNET8d3c2559ca), DATARMNET54338da2ff);
    dev_put((DATARMNET2d4b4cfc9e).DATARMNET57656f6f2f);
    return DATARMNET268a8314cf;
}

// source line 191
unsafe extern "C" fn DATARMNETc5f6c112ec(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNETef7cdd7b6b: *mut nlattr = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((5 as i32)) as isize));
    if (!(!(DATARMNETef7cdd7b6b).is_null())) {
        {
            static __msg: [u8; 24] = [77u8, 117u8, 115u8, 116u8, 32u8, 115u8, 112u8, 101u8, 99u8, 105u8, 102u8, 121u8, 32u8, 101u8, 110u8, 99u8, 97u8, 112u8, 32u8, 112u8, 111u8, 114u8, 116u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return DATARMNET8d5a5a7047(nla_get_be16(((DATARMNETef7cdd7b6b) as *const nlattr)), DATARMNET54338da2ff);
}

// source line 198
unsafe extern "C" fn DATARMNETa6aec23397(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNETef7cdd7b6b: *mut nlattr = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((5 as i32)) as isize));
    if (!(!(DATARMNETef7cdd7b6b).is_null())) {
        {
            static __msg: [u8; 24] = [77u8, 117u8, 115u8, 116u8, 32u8, 115u8, 112u8, 101u8, 99u8, 105u8, 102u8, 121u8, 32u8, 101u8, 110u8, 99u8, 97u8, 112u8, 32u8, 112u8, 111u8, 114u8, 116u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return DATARMNETc97c6a4265(nla_get_be16(((DATARMNETef7cdd7b6b) as *const nlattr)), DATARMNET54338da2ff);
}

// source line 205
unsafe extern "C" fn DATARMNET16add73734(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNETef7cdd7b6b: *mut nlattr = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((5 as i32)) as isize));
    if (!(!(DATARMNETef7cdd7b6b).is_null())) {
        {
            static __msg: [u8; 24] = [77u8, 117u8, 115u8, 116u8, 32u8, 115u8, 112u8, 101u8, 99u8, 105u8, 102u8, 121u8, 32u8, 101u8, 110u8, 99u8, 97u8, 112u8, 32u8, 112u8, 111u8, 114u8, 116u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return DATARMNET59b8376224(nla_get_be16(((DATARMNETef7cdd7b6b) as *const nlattr)), DATARMNET54338da2ff);
}

// source line 212
unsafe extern "C" fn DATARMNETb318ed4796(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNETef7cdd7b6b: *mut nlattr = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((5 as i32)) as isize));
    if (!(!(DATARMNETef7cdd7b6b).is_null())) {
        {
            static __msg: [u8; 24] = [77u8, 117u8, 115u8, 116u8, 32u8, 115u8, 112u8, 101u8, 99u8, 105u8, 102u8, 121u8, 32u8, 101u8, 110u8, 99u8, 97u8, 112u8, 32u8, 112u8, 111u8, 114u8, 116u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return DATARMNET0b12e969c5(nla_get_be16(((DATARMNETef7cdd7b6b) as *const nlattr)), DATARMNET54338da2ff);
}

// source line 219
unsafe extern "C" fn DATARMNETa4773cb837(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    DATARMNET543491eb0f;
    DATARMNET54338da2ff;
    DATARMNET078f6bd384();
    return (0 as i32);
}

// source line 222
unsafe extern "C" fn DATARMNET6a53c4576d(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET3396919a68: DATARMNETe117226f58 = core::mem::zeroed::<DATARMNETe117226f58>();
    let mut DATARMNETef7cdd7b6b: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut DATARMNETd7f4d7c495: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (((((((!(!((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((7 as i32)) as isize))).is_null()))) || ((!(!((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((8 as i32)) as isize))).is_null()))))) || ((!(!((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((9 as i32)) as isize))).is_null()))))) || ((!(!((*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((10 as i32)) as isize))).is_null())))) {
        {
            static __msg: [u8; 36] = [77u8, 117u8, 115u8, 116u8, 32u8, 115u8, 112u8, 101u8, 99u8, 105u8, 102u8, 121u8, 32u8, 70u8, 87u8, 68u8, 32u8, 100u8, 101u8, 118u8, 105u8, 99u8, 101u8, 32u8, 97u8, 110u8, 100u8, 32u8, 97u8, 100u8, 100u8, 114u8, 101u8, 115u8, 115u8, 0u8];
            let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
            do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
            if !(__extack).is_null() {
                (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    DATARMNETef7cdd7b6b = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((7 as i32)) as isize));
    DATARMNETd7f4d7c495 = ((nla_data(((DATARMNETef7cdd7b6b) as *const nlattr))) as *mut u8);
    if !(strnchr(((DATARMNETd7f4d7c495) as *const u8), ((nla_len(((DATARMNETef7cdd7b6b) as *const nlattr))) as u64), (58 as i32))).is_null() {
        if ((in6_pton(((DATARMNETd7f4d7c495) as *const u8), ((nla_len(((DATARMNETef7cdd7b6b) as *const nlattr))) as i32), (((&raw mut (((DATARMNET3396919a68).DATARMNET815cbb4bf5).in6_u).u6_addr8)) as *mut u8), ((1 as i32)).wrapping_neg(), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8))) != ((1 as i32))) {
            {
                static __msg: [u8; 31] = [83u8, 82u8, 67u8, 32u8, 97u8, 100u8, 100u8, 114u8, 101u8, 115u8, 115u8, 32u8, 105u8, 115u8, 32u8, 105u8, 110u8, 118u8, 97u8, 108u8, 105u8, 100u8, 32u8, 105u8, 110u8, 32u8, 73u8, 80u8, 118u8, 54u8, 0u8];
                let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
                do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
                if !(__extack).is_null() {
                    (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        (DATARMNET3396919a68).DATARMNET0d956cc77a = (((6 as i32)) as u8);
    } else {
        if ((in4_pton(((DATARMNETd7f4d7c495) as *const u8), ((nla_len(((DATARMNETef7cdd7b6b) as *const nlattr))) as i32), ((((DATARMNETe117226f58::__fld_ptr_DATARMNETdfe430c2d6((((&raw mut (DATARMNET3396919a68))) as *mut DATARMNETe117226f58))) as *mut u32)) as *mut u8), ((1 as i32)).wrapping_neg(), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8))) != ((1 as i32))) {
            {
                static __msg: [u8; 31] = [83u8, 82u8, 67u8, 32u8, 97u8, 100u8, 100u8, 114u8, 101u8, 115u8, 115u8, 32u8, 105u8, 115u8, 32u8, 105u8, 110u8, 118u8, 97u8, 108u8, 105u8, 100u8, 32u8, 105u8, 110u8, 32u8, 73u8, 80u8, 118u8, 52u8, 0u8];
                let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
                do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
                if !(__extack).is_null() {
                    (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        (DATARMNET3396919a68).DATARMNET0d956cc77a = (((4 as i32)) as u8);
    }
    DATARMNETef7cdd7b6b = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((8 as i32)) as isize));
    DATARMNETd7f4d7c495 = ((nla_data(((DATARMNETef7cdd7b6b) as *const nlattr))) as *mut u8);
    if !(strnchr(((DATARMNETd7f4d7c495) as *const u8), ((nla_len(((DATARMNETef7cdd7b6b) as *const nlattr))) as u64), (58 as i32))).is_null() {
        if ((in6_pton(((DATARMNETd7f4d7c495) as *const u8), ((nla_len(((DATARMNETef7cdd7b6b) as *const nlattr))) as i32), (((&raw mut (((DATARMNET3396919a68).DATARMNETc3f31215b7).in6_u).u6_addr8)) as *mut u8), ((1 as i32)).wrapping_neg(), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8))) != ((1 as i32))) {
            {
                static __msg: [u8; 31] = [68u8, 83u8, 84u8, 32u8, 97u8, 100u8, 100u8, 114u8, 101u8, 115u8, 115u8, 32u8, 105u8, 115u8, 32u8, 105u8, 110u8, 118u8, 97u8, 108u8, 105u8, 100u8, 32u8, 105u8, 110u8, 32u8, 73u8, 80u8, 118u8, 54u8, 0u8];
                let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
                do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
                if !(__extack).is_null() {
                    (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        if ((in4_pton(((DATARMNETd7f4d7c495) as *const u8), ((nla_len(((DATARMNETef7cdd7b6b) as *const nlattr))) as i32), ((((DATARMNETe117226f58::__fld_ptr_DATARMNET2cb607d686((((&raw mut (DATARMNET3396919a68))) as *mut DATARMNETe117226f58))) as *mut u32)) as *mut u8), ((1 as i32)).wrapping_neg(), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8))) != ((1 as i32))) {
            {
                static __msg: [u8; 31] = [68u8, 83u8, 84u8, 32u8, 97u8, 100u8, 100u8, 114u8, 101u8, 115u8, 115u8, 32u8, 105u8, 115u8, 32u8, 105u8, 110u8, 118u8, 97u8, 108u8, 105u8, 100u8, 32u8, 105u8, 110u8, 32u8, 73u8, 80u8, 118u8, 52u8, 0u8];
                let mut __extack: *mut netlink_ext_ack = (*(DATARMNET54338da2ff)).extack;
                do_trace_netlink_extack((((&raw const (__msg))) as *const u8));
                if !(__extack).is_null() {
                    (*(__extack))._msg = (((&raw const (__msg))) as *const u8);
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    DATARMNETef7cdd7b6b = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((9 as i32)) as isize));
    (DATARMNET3396919a68).DATARMNET08e913477e = nla_get_be16(((DATARMNETef7cdd7b6b) as *const nlattr));
    DATARMNETef7cdd7b6b = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((10 as i32)) as isize));
    (DATARMNET3396919a68).DATARMNETda7f7fa492 = nla_get_be16(((DATARMNETef7cdd7b6b) as *const nlattr));
    DATARMNET4c1c11d8a5((((&raw mut (DATARMNET3396919a68))) as *mut DATARMNETe117226f58));
    return (0 as i32);
}

// source line 260
unsafe extern "C" fn DATARMNET425149b729(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    DATARMNET543491eb0f;
    DATARMNET54338da2ff;
    DATARMNET56fde5181e();
    return (0 as i32);
}

// source line 263
unsafe extern "C" fn DATARMNETc0cc5d08ba(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut DATARMNET49b2094b56: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNET268a8314cf: i32 = 0 as i32;
    '__lbl_DATARMNETbf4095f79e: {
        DATARMNET49b2094b56 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        DATARMNET268a8314cf = (0 as i32);
        DATARMNET268a8314cf = DATARMNETe14c875532((((&raw mut (DATARMNET49b2094b56))) as *mut *mut sk_buff), (((&raw mut (DATARMNET61e8f41aae))) as *mut genl_family), DATARMNET54338da2ff);
        if (DATARMNET268a8314cf) != 0 {
            break '__lbl_DATARMNETbf4095f79e;
        }
        if (!(!(DATARMNET49b2094b56).is_null())) {
            DATARMNET268a8314cf = ((22 as i32)).wrapping_neg();
            break '__lbl_DATARMNETbf4095f79e;
        }
        genlmsg_reply(DATARMNET49b2094b56, DATARMNET54338da2ff);
    } // label: DATARMNETbf4095f79e
    return DATARMNET268a8314cf;
    0 as i32
}

// source line 286
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn DATARMNET7eb0fa5c8f() -> i32 {
    let mut DATARMNET61c2303133: i32 = 0 as i32;
    '__lbl_DATARMNET27d4697979: {
        '__lbl_DATARMNETb042feb7e2: {
            '__lbl_DATARMNET321a78afb9: {
                DATARMNET61c2303133 = (0 as i32);
                { {
}
_printk(((b"\x016%s(): rmnet_wlan initializing\n\0".as_ptr()) as *const u8), ((b"DATARMNET7eb0fa5c8f\0".as_ptr()) as *const u8)) };
                DATARMNET61c2303133 = genl_register_family((((&raw mut (DATARMNET61e8f41aae))) as *mut genl_family));
                if (DATARMNET61c2303133) != 0 {
                    { {
}
_printk(((b"\x013%s(): registering family failed: %i\n\0".as_ptr()) as *const u8), ((b"DATARMNET7eb0fa5c8f\0".as_ptr()) as *const u8), DATARMNET61c2303133) };
                    break '__lbl_DATARMNET27d4697979;
                }
                DATARMNET61c2303133 = DATARMNET9f106ed933();
                if (DATARMNET61c2303133) != 0 {
                    { {
}
_printk(((b"\x013%s(): connection management init failed: %i\n\0".as_ptr()) as *const u8), ((b"DATARMNET7eb0fa5c8f\0".as_ptr()) as *const u8), DATARMNET61c2303133) };
                    break '__lbl_DATARMNETb042feb7e2;
                }
                DATARMNET61c2303133 = DATARMNET49c2c17e77();
                if (DATARMNET61c2303133) != 0 {
                    { {
}
_printk(((b"\x013%s(): fragment management init failed: %i\n\0".as_ptr()) as *const u8), ((b"DATARMNET7eb0fa5c8f\0".as_ptr()) as *const u8), DATARMNET61c2303133) };
                    break '__lbl_DATARMNET321a78afb9;
                }
                DATARMNET333c107558();
                { {
}
_printk(((b"\x016%s(): rmnet_wlan_set_hooks set\n\0".as_ptr()) as *const u8), ((b"DATARMNET7eb0fa5c8f\0".as_ptr()) as *const u8)) };
                return (0 as i32);
            } // label: DATARMNET321a78afb9
            DATARMNETf56cbaa2b1();
        } // label: DATARMNETb042feb7e2
        genl_unregister_family((((((&raw mut (DATARMNET61e8f41aae))) as *mut genl_family)) as *const genl_family));
    } // label: DATARMNET27d4697979
    return DATARMNET61c2303133;
    0 as i32
}

// source line 304
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn DATARMNET7a381832d5() {
    let mut DATARMNET61c2303133: i32 = 0 as i32;
    { {
}
_printk(((b"\x016%s(): rmnet_wlan exiting\n\0".as_ptr()) as *const u8), ((b"DATARMNET7a381832d5\0".as_ptr()) as *const u8)) };
    DATARMNET61c2303133 = DATARMNETf56cbaa2b1();
    if (DATARMNET61c2303133) != 0 {
        { {
}
_printk(((b"\x013%s(): connection management de-init failed: %i\n\0".as_ptr()) as *const u8), ((b"DATARMNET7a381832d5\0".as_ptr()) as *const u8), DATARMNET61c2303133) };
    }
    DATARMNETfae36afa03();
    DATARMNET61c2303133 = genl_unregister_family((((((&raw mut (DATARMNET61e8f41aae))) as *mut genl_family)) as *const genl_family));
    if (DATARMNET61c2303133) != 0 {
        { {
}
_printk(((b"\x013%s(): unregister family failed: %i\n\0".as_ptr()) as *const u8), ((b"DATARMNET7a381832d5\0".as_ptr()) as *const u8), DATARMNET61c2303133) };
    }
    DATARMNET4c08c7210c();
    { {
}
_printk(((b"\x016%s(): rmnet_wlan_unset_hooks unset\n\0".as_ptr()) as *const u8), ((b"DATARMNET7a381832d5\0".as_ptr()) as *const u8)) };
}

