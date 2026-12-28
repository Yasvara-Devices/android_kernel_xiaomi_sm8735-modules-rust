// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_sch_main
// Source: qcom/opensource/datarmnet-ext/sch/rmnet_sch_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut verinfo: [*mut u8; 4] = unsafe { { let mut __init: [*mut u8; 4] = core::mem::zeroed();
__init[0] = ((b"b10f2ea2\0".as_ptr()) as *mut u8);
__init[1] = ((b"e6371d40\0".as_ptr()) as *mut u8);
__init[2] = ((b"7415921c\0".as_ptr()) as *mut u8);
__init[3] = ((b"ae244a9d\0".as_ptr()) as *mut u8);
__init } };
    pub static __param_arr_verinfo: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((4 as u64)) as u32);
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
    pub static mut DATARMNETf1bb41174a: *const u8 = ((b"1.2\0".as_ptr()) as *const u8);
    pub static DATARMNET93bdeed8cb: [u8; 16] = unsafe { { let mut __init: [u8; 16] = core::mem::zeroed();
__init[0] = (((3 as i32)) as u8);
__init[1] = (((3 as i32)) as u8);
__init[2] = (((3 as i32)) as u8);
__init[3] = (((3 as i32)) as u8);
__init[4] = (((3 as i32)) as u8);
__init[5] = (((3 as i32)) as u8);
__init[6] = (0 as u8);
__init[7] = (((1 as i32)) as u8);
__init[8] = (((2 as i32)) as u8);
__init[9] = (((3 as i32)) as u8);
__init[10] = (((3 as i32)) as u8);
__init[11] = (((3 as i32)) as u8);
__init[12] = (((3 as i32)) as u8);
__init[13] = (((3 as i32)) as u8);
__init[14] = (((3 as i32)) as u8);
__init[15] = (((3 as i32)) as u8);
__init } };
    pub static DATARMNET91bbdde74c: [i32; 4] = unsafe { { let mut __init: [i32; 4] = core::mem::zeroed();
__init[0] = (262144 as i32);
__init[1] = (131072 as i32);
__init[2] = (65536 as i32);
__init[3] = (32768 as i32);
__init } };
    pub static DATARMNET9dd1382d86: [i32; 4] = unsafe { { let mut __init: [i32; 4] = core::mem::zeroed();
__init[0] = (8 as i32);
__init[1] = (6 as i32);
__init[2] = (4 as i32);
__init[3] = (2 as i32);
__init } };
    pub static DATARMNET14ed95ab67: [i32; 4] = unsafe { { let mut __init: [i32; 4] = core::mem::zeroed();
__init[0] = (4 as i32);
__init[1] = (3 as i32);
__init[2] = (2 as i32);
__init[3] = (1 as i32);
__init } };
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNET9afaec21de: Qdisc_ops = unsafe { { let mut __init: Qdisc_ops = core::mem::zeroed();
__init.id[0] = 114u8;
__init.id[1] = 109u8;
__init.id[2] = 110u8;
__init.id[3] = 101u8;
__init.id[4] = 116u8;
__init.id[5] = 95u8;
__init.id[6] = 115u8;
__init.id[7] = 99u8;
__init.id[8] = 104u8;
__init.priv_size = (((160u64)) as i32);
__init.enqueue = Some(DATARMNET3a797cc4e9);
__init.dequeue = Some(DATARMNET11bbc6360d);
__init.peek = Some(DATARMNET5842e6aac7);
__init.init = Some(DATARMNET757a7de682);
__init.reset = Some(DATARMNET9593ab9587);
__init.change_tx_queue_len = Some(DATARMNET6647342968);
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init } };
}
use __globals::verinfo;
use __globals::__param_arr_verinfo;
use __globals::__param_str_verinfo;
use __globals::__param_verinfo;
use __globals::DATARMNETf1bb41174a;
use __globals::DATARMNET93bdeed8cb;
use __globals::DATARMNET91bbdde74c;
use __globals::DATARMNET9dd1382d86;
use __globals::DATARMNET14ed95ab67;
use __globals::DATARMNET9afaec21de;

core::arch::global_asm!(".globl init_module\n.set init_module, DATARMNETe97da0a844");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, DATARMNET1dc9099e88");

// source line 43
unsafe extern "C" fn DATARMNETdaae0b9ea8(mut DATARMNETe823dcf978: *mut DATARMNET74e95d25df) -> i32 {
    let mut DATARMNET70fa801d65: i32 = (4 as i32);
    let mut DATARMNET3c5d4329d8: i32 = (4 as i32);
    let mut DATARMNET2372d14a3d: i32 = 0 as i32;
    let mut DATARMNET713b43476b: i32 = 0 as i32;
    let mut DATARMNETdc41089b89: i32 = ((1 as i32)).wrapping_neg();
    {
        DATARMNET2372d14a3d = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET2372d14a3d; let __nv = (__old).wrapping_add(1); DATARMNET2372d14a3d = __nv; __old }; }
            if !(((DATARMNET2372d14a3d) < ((4 as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (*(DATARMNETe823dcf978)).DATARMNETb4180393e4)) as *mut DATARMNET93da852cc2)).wrapping_offset((DATARMNET2372d14a3d) as isize))).q).qlen) > (((*((((&raw mut (*(DATARMNETe823dcf978)).DATARMNETb4180393e4)) as *mut DATARMNET93da852cc2)).wrapping_offset((DATARMNET2372d14a3d) as isize))).DATARMNET04fa439380)) {
                DATARMNET713b43476b = (((((((*((((&raw mut (*(DATARMNETe823dcf978)).DATARMNETb4180393e4)) as *mut DATARMNET93da852cc2)).wrapping_offset((DATARMNET2372d14a3d) as isize))).q).qlen).wrapping_sub(((*((((&raw mut (*(DATARMNETe823dcf978)).DATARMNETb4180393e4)) as *mut DATARMNET93da852cc2)).wrapping_offset((DATARMNET2372d14a3d) as isize))).DATARMNET04fa439380))) as i32);
                if ((DATARMNET713b43476b) >= (DATARMNETdc41089b89)) {
                    DATARMNETdc41089b89 = DATARMNET713b43476b;
                    DATARMNET70fa801d65 = DATARMNET2372d14a3d;
                }
            }
            if (((((*((((&raw mut (*(DATARMNETe823dcf978)).DATARMNETb4180393e4)) as *mut DATARMNET93da852cc2)).wrapping_offset((DATARMNET2372d14a3d) as isize))).q).qlen) > (((*((((&raw mut (*(DATARMNETe823dcf978)).DATARMNETb4180393e4)) as *mut DATARMNET93da852cc2)).wrapping_offset((DATARMNET2372d14a3d) as isize))).DATARMNETb93c9b44d9)) {
                DATARMNET3c5d4329d8 = DATARMNET2372d14a3d;
            }
        }
    }
    if ((DATARMNET70fa801d65) < ((4 as i32))) {
        return DATARMNET70fa801d65;
    }
    return DATARMNET3c5d4329d8;
}

// source line 59
#[inline(always)]
unsafe extern "C" fn DATARMNET8c1d8c9f65(mut DATARMNETe823dcf978: *mut DATARMNET74e95d25df, mut DATARMNET2372d14a3d: i32) {
    ((*((((&raw mut (*(DATARMNETe823dcf978)).DATARMNETb4180393e4)) as *mut DATARMNET93da852cc2)).wrapping_offset((DATARMNET2372d14a3d) as isize))).DATARMNET1de7b3d891 = (*((((&raw const (DATARMNET9dd1382d86))) as *const i32)).wrapping_offset((DATARMNET2372d14a3d) as isize));
    ((*((((&raw mut (*(DATARMNETe823dcf978)).DATARMNETb4180393e4)) as *mut DATARMNET93da852cc2)).wrapping_offset((DATARMNET2372d14a3d) as isize))).DATARMNETf9afebb887 = (*((((&raw const (DATARMNET91bbdde74c))) as *const i32)).wrapping_offset((DATARMNET2372d14a3d) as isize));
}

// source line 64
#[inline(always)]
unsafe extern "C" fn DATARMNET60cff0042c(mut DATARMNETe823dcf978: *mut DATARMNET74e95d25df, mut DATARMNET2372d14a3d: i32, mut DATARMNETf9d25d31ff: u32) {
    ((*((((&raw mut (*(DATARMNETe823dcf978)).DATARMNETb4180393e4)) as *mut DATARMNET93da852cc2)).wrapping_offset((DATARMNET2372d14a3d) as isize))).DATARMNETb93c9b44d9 = (({ let __a: u32 = DATARMNETf9d25d31ff; let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((*((((&raw const (DATARMNET14ed95ab67))) as *const i32)).wrapping_offset((DATARMNET2372d14a3d) as isize))) as u32)));
    ((*((((&raw mut (*(DATARMNETe823dcf978)).DATARMNETb4180393e4)) as *mut DATARMNET93da852cc2)).wrapping_offset((DATARMNET2372d14a3d) as isize))).DATARMNET04fa439380 = ((((*((((&raw mut (*(DATARMNETe823dcf978)).DATARMNETb4180393e4)) as *mut DATARMNET93da852cc2)).wrapping_offset((DATARMNET2372d14a3d) as isize))).DATARMNETb93c9b44d9) << (((1 as i32)) as u32));
}

// source line 71
unsafe extern "C" fn DATARMNET3a797cc4e9(mut DATARMNET543491eb0f: *mut sk_buff, mut DATARMNET9b0193c8c4: *mut Qdisc, mut DATARMNET6af05df5b3: *mut *mut sk_buff) -> i32 {
    let mut DATARMNETe823dcf978: *mut DATARMNET74e95d25df = (((((((&raw mut (*(DATARMNET9b0193c8c4)).privdata)) as *mut [i64; 0])) as *mut core::ffi::c_void)) as *mut DATARMNET74e95d25df);
    let mut DATARMNET5affe290b8: u32 = qdisc_pkt_len(((DATARMNET543491eb0f) as *const sk_buff));
    let mut DATARMNETba251b7c9f: i32 = 0 as i32;
    let mut DATARMNETa9b7aedc43: i32 = 0 as i32;
    let mut DATARMNET7495e55ca2: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    DATARMNETba251b7c9f = (((*((((&raw const (DATARMNET93bdeed8cb))) as *const u8)).wrapping_offset(((((*(DATARMNET543491eb0f)).priority) & ((((15 as i32)) as u32)))) as isize))) as i32);
    if core::hint::unlikely(((((*(DATARMNET9b0193c8c4)).q).qlen) >= ((*(qdisc_dev(((DATARMNET9b0193c8c4) as *const Qdisc)))).tx_queue_len))) {
        DATARMNETa9b7aedc43 = DATARMNETdaae0b9ea8(DATARMNETe823dcf978);
        if ((((DATARMNETa9b7aedc43) < ((4 as i32)))) && (((DATARMNETa9b7aedc43) != (DATARMNETba251b7c9f)))) {
            DATARMNET7495e55ca2 = __qdisc_dequeue_head((((&raw mut ((*((((&raw mut (*(DATARMNETe823dcf978)).DATARMNETb4180393e4)) as *mut DATARMNET93da852cc2)).wrapping_offset((DATARMNETa9b7aedc43) as isize))).q)) as *mut qdisc_skb_head));
            if core::hint::likely(!(DATARMNET7495e55ca2).is_null()) {
                { let __lp = ((&raw mut ((*(DATARMNET9b0193c8c4)).qstats).backlog)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(qdisc_pkt_len(((DATARMNET7495e55ca2) as *const sk_buff))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*(DATARMNET9b0193c8c4)).q).qlen)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                qdisc_drop(DATARMNET7495e55ca2, DATARMNET9b0193c8c4, DATARMNET6af05df5b3);
            }
        } else {
            return qdisc_drop(DATARMNET543491eb0f, DATARMNET9b0193c8c4, DATARMNET6af05df5b3);
        }
    }
    __qdisc_enqueue_tail(DATARMNET543491eb0f, (((&raw mut ((*((((&raw mut (*(DATARMNETe823dcf978)).DATARMNETb4180393e4)) as *mut DATARMNET93da852cc2)).wrapping_offset((DATARMNETba251b7c9f) as isize))).q)) as *mut qdisc_skb_head));
    qdisc_update_stats_at_enqueue(DATARMNET9b0193c8c4, DATARMNET5affe290b8);
    return (0 as i32);
}

// source line 89
unsafe extern "C" fn DATARMNETf9ac3daa83(mut DATARMNETe823dcf978: *mut DATARMNET74e95d25df) -> u8 {
    let mut DATARMNET2372d14a3d: i32 = 0 as i32;
    let mut DATARMNET70fa801d65: i32 = (4 as i32);
    {
        DATARMNET2372d14a3d = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET2372d14a3d; let __nv = (__old).wrapping_add(1); DATARMNET2372d14a3d = __nv; __old }; }
            if !(((DATARMNET2372d14a3d) < ((4 as i32)))) { break '__kf_loop_1; }
            if (!(((((*((((&raw mut (*(DATARMNETe823dcf978)).DATARMNETb4180393e4)) as *mut DATARMNET93da852cc2)).wrapping_offset((DATARMNET2372d14a3d) as isize))).q).qlen) != 0)) {
                continue '__kf_loop_1;
            }
            if ((((((*((((&raw mut (*(DATARMNETe823dcf978)).DATARMNETb4180393e4)) as *mut DATARMNET93da852cc2)).wrapping_offset((DATARMNET2372d14a3d) as isize))).DATARMNET1de7b3d891) <= ((0 as i32)))) || (((((*((((&raw mut (*(DATARMNETe823dcf978)).DATARMNETb4180393e4)) as *mut DATARMNET93da852cc2)).wrapping_offset((DATARMNET2372d14a3d) as isize))).DATARMNETf9afebb887) <= ((0 as i32))))) {
                if ((DATARMNET2372d14a3d) < (DATARMNET70fa801d65)) {
                    DATARMNET70fa801d65 = DATARMNET2372d14a3d;
                }
                continue '__kf_loop_1;
            }
            return ((DATARMNET2372d14a3d) as u8);
        }
    }
    {
        DATARMNET2372d14a3d = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = DATARMNET2372d14a3d; let __nv = (__old).wrapping_add(1); DATARMNET2372d14a3d = __nv; __old }; }
            if !(((DATARMNET2372d14a3d) < ((4 as i32)))) { break '__kf_loop_2; }
            DATARMNET8c1d8c9f65(DATARMNETe823dcf978, DATARMNET2372d14a3d);
        }
    }
    return ((DATARMNET70fa801d65) as u8);
}

// source line 101
unsafe extern "C" fn DATARMNET11bbc6360d(mut DATARMNET9b0193c8c4: *mut Qdisc) -> *mut sk_buff {
    let mut DATARMNETe823dcf978: *mut DATARMNET74e95d25df = (((((((&raw mut (*(DATARMNET9b0193c8c4)).privdata)) as *mut [i64; 0])) as *mut core::ffi::c_void)) as *mut DATARMNET74e95d25df);
    let mut DATARMNET543491eb0f: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNET2372d14a3d: u8 = DATARMNETf9ac3daa83(DATARMNETe823dcf978);
    if ((((DATARMNET2372d14a3d) as i32)) < ((4 as i32))) {
        DATARMNET543491eb0f = __qdisc_dequeue_head((((&raw mut ((*((((&raw mut (*(DATARMNETe823dcf978)).DATARMNETb4180393e4)) as *mut DATARMNET93da852cc2)).wrapping_offset((DATARMNET2372d14a3d) as isize))).q)) as *mut qdisc_skb_head));
        if core::hint::likely(!(DATARMNET543491eb0f).is_null()) {
            { let __lp = ((&raw mut ((*((((&raw mut (*(DATARMNETe823dcf978)).DATARMNETb4180393e4)) as *mut DATARMNET93da852cc2)).wrapping_offset((DATARMNET2372d14a3d) as isize))).DATARMNET1de7b3d891)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            { let __lp = ((&raw mut ((*((((&raw mut (*(DATARMNETe823dcf978)).DATARMNETb4180393e4)) as *mut DATARMNET93da852cc2)).wrapping_offset((DATARMNET2372d14a3d) as isize))).DATARMNETf9afebb887)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_sub(((qdisc_pkt_len(((DATARMNET543491eb0f) as *const sk_buff))) as i32)); *__lp = __nv; __nv };
            qdisc_update_stats_at_dequeue(DATARMNET9b0193c8c4, DATARMNET543491eb0f);
        }
    }
    return DATARMNET543491eb0f;
}

// source line 112
unsafe extern "C" fn DATARMNET5842e6aac7(mut DATARMNET9b0193c8c4: *mut Qdisc) -> *mut sk_buff {
    let mut DATARMNETe823dcf978: *mut DATARMNET74e95d25df = (((((((&raw mut (*(DATARMNET9b0193c8c4)).privdata)) as *mut [i64; 0])) as *mut core::ffi::c_void)) as *mut DATARMNET74e95d25df);
    let mut DATARMNET543491eb0f: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNET2372d14a3d: u8 = DATARMNETf9ac3daa83(DATARMNETe823dcf978);
    if ((((DATARMNET2372d14a3d) as i32)) < ((4 as i32))) {
        DATARMNET543491eb0f = (((*((((&raw mut (*(DATARMNETe823dcf978)).DATARMNETb4180393e4)) as *mut DATARMNET93da852cc2)).wrapping_offset((DATARMNET2372d14a3d) as isize))).q).head;
    }
    return DATARMNET543491eb0f;
}

// source line 118
unsafe extern "C" fn DATARMNET757a7de682(mut DATARMNET9b0193c8c4: *mut Qdisc, mut DATARMNET8bdeb8bf5c: *mut nlattr, mut DATARMNET79a1f177ed: *mut netlink_ext_ack) -> i32 {
    let mut DATARMNETe823dcf978: *mut DATARMNET74e95d25df = (((((((&raw mut (*(DATARMNET9b0193c8c4)).privdata)) as *mut [i64; 0])) as *mut core::ffi::c_void)) as *mut DATARMNET74e95d25df);
    let mut DATARMNET2372d14a3d: i32 = 0 as i32;
    {
        DATARMNET2372d14a3d = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET2372d14a3d; let __nv = (__old).wrapping_add(1); DATARMNET2372d14a3d = __nv; __old }; }
            if !(((DATARMNET2372d14a3d) < ((4 as i32)))) { break '__kf_loop_1; }
            DATARMNET8c1d8c9f65(DATARMNETe823dcf978, DATARMNET2372d14a3d);
            DATARMNET60cff0042c(DATARMNETe823dcf978, DATARMNET2372d14a3d, (*(qdisc_dev(((DATARMNET9b0193c8c4) as *const Qdisc)))).tx_queue_len);
        }
    }
    { let __lp = ((&raw mut (*(DATARMNET9b0193c8c4)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 126
unsafe extern "C" fn DATARMNET9593ab9587(mut DATARMNET9b0193c8c4: *mut Qdisc) {
    let mut DATARMNETe823dcf978: *mut DATARMNET74e95d25df = (((((((&raw mut (*(DATARMNET9b0193c8c4)).privdata)) as *mut [i64; 0])) as *mut core::ffi::c_void)) as *mut DATARMNET74e95d25df);
    let mut DATARMNET2372d14a3d: i32 = 0 as i32;
    {
        DATARMNET2372d14a3d = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET2372d14a3d; let __nv = (__old).wrapping_add(1); DATARMNET2372d14a3d = __nv; __old }; }
            if !(((DATARMNET2372d14a3d) < ((4 as i32)))) { break '__kf_loop_1; }
            kfree_skb_list((((*((((&raw mut (*(DATARMNETe823dcf978)).DATARMNETb4180393e4)) as *mut DATARMNET93da852cc2)).wrapping_offset((DATARMNET2372d14a3d) as isize))).q).head);
            (((*((((&raw mut (*(DATARMNETe823dcf978)).DATARMNETb4180393e4)) as *mut DATARMNET93da852cc2)).wrapping_offset((DATARMNET2372d14a3d) as isize))).q).head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            (((*((((&raw mut (*(DATARMNETe823dcf978)).DATARMNETb4180393e4)) as *mut DATARMNET93da852cc2)).wrapping_offset((DATARMNET2372d14a3d) as isize))).q).tail = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            (((*((((&raw mut (*(DATARMNETe823dcf978)).DATARMNETb4180393e4)) as *mut DATARMNET93da852cc2)).wrapping_offset((DATARMNET2372d14a3d) as isize))).q).qlen = (0 as u32);
            DATARMNET8c1d8c9f65(DATARMNETe823dcf978, DATARMNET2372d14a3d);
            DATARMNET60cff0042c(DATARMNETe823dcf978, DATARMNET2372d14a3d, (*(qdisc_dev(((DATARMNET9b0193c8c4) as *const Qdisc)))).tx_queue_len);
        }
    }
}

// source line 136
unsafe extern "C" fn DATARMNET6647342968(mut DATARMNET9b0193c8c4: *mut Qdisc, mut qlen: u32) -> i32 {
    let mut DATARMNETe823dcf978: *mut DATARMNET74e95d25df = (((((((&raw mut (*(DATARMNET9b0193c8c4)).privdata)) as *mut [i64; 0])) as *mut core::ffi::c_void)) as *mut DATARMNET74e95d25df);
    let mut DATARMNET2372d14a3d: i32 = 0 as i32;
    {
        DATARMNET2372d14a3d = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET2372d14a3d; let __nv = (__old).wrapping_add(1); DATARMNET2372d14a3d = __nv; __old }; }
            if !(((DATARMNET2372d14a3d) < ((4 as i32)))) { break '__kf_loop_1; }
            DATARMNET60cff0042c(DATARMNETe823dcf978, DATARMNET2372d14a3d, qlen);
        }
    }
    return (0 as i32);
}

// source line 146
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn DATARMNETe97da0a844() -> i32 {
    { {
}
_printk(((b"\x016sch: init (%s)\n\0".as_ptr()) as *const u8), DATARMNETf1bb41174a) };
    return register_qdisc((((&raw mut (DATARMNET9afaec21de))) as *mut Qdisc_ops));
}

// source line 149
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn DATARMNET1dc9099e88() {
    unregister_qdisc((((&raw mut (DATARMNET9afaec21de))) as *mut Qdisc_ops));
}

