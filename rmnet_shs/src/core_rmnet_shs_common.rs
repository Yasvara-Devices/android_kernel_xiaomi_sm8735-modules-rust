// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_shs_common
// Source: qcom/opensource/datarmnet-ext/shs/rmnet_shs_common.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_rmnet_shs_t3_trace_rmnet_shs_high"]
    fn trace_rmnet_shs_high(func: u8, evt: u8, uint1: u32, uint2: u32, ulong1: u64, ulong2: u64, ptr1: *mut core::ffi::c_void, ptr2: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_rmnet_shs_t3_trace_rmnet_shs_low"]
    fn trace_rmnet_shs_low(func: u8, evt: u8, uint1: u32, uint2: u32, ulong1: u64, ulong2: u64, ptr1: *mut core::ffi::c_void, ptr2: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_rmnet_shs_t3_trace_rmnet_shs_wq_low"]
    fn trace_rmnet_shs_wq_low(func: u8, evt: u8, uint1: u32, uint2: u32, ulong1: u64, ulong2: u64, ptr1: *mut core::ffi::c_void, ptr2: *mut core::ffi::c_void);
}

// source line 28
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET4095253347(mut ep: *mut DATARMNET9b44b71ee9) {
    trace_rmnet_shs_wq_low((((3 as i32)) as u8), (((1 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((ep) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    list_add((((&raw mut (*(ep)).DATARMNET0763436b8d)) as *mut list_head), (((&raw mut (DATARMNET30a3e83974))) as *mut list_head));
}

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETf7d317ed55(mut ep: *mut DATARMNET9b44b71ee9) {
    trace_rmnet_shs_wq_low((((3 as i32)) as u8), (((2 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((ep) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    list_del_init((((&raw mut (*(ep)).DATARMNET0763436b8d)) as *mut list_head));
}

// source line 34
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET36e5e526fa(mut DATARMNETd2a694d52a: *mut DATARMNET6c78e47d24) {
    trace_rmnet_shs_wq_low((((4 as i32)) as u8), (((7 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((DATARMNETd2a694d52a) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    spin_lock_bh((((&raw mut (DATARMNETfbdbab2ef6))) as *mut spinlock));
    list_add_rcu((((&raw mut (*(DATARMNETd2a694d52a)).DATARMNET6de26f0feb)) as *mut list_head), (((&raw mut (DATARMNET9825511866))) as *mut list_head));
    spin_unlock_bh((((&raw mut (DATARMNETfbdbab2ef6))) as *mut spinlock));
}

// source line 40
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET2fe780019f(mut DATARMNETd2a694d52a: *mut DATARMNET6c78e47d24) {
    trace_rmnet_shs_wq_low((((4 as i32)) as u8), (((8 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((DATARMNETd2a694d52a) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    spin_lock_bh((((&raw mut (DATARMNETfbdbab2ef6))) as *mut spinlock));
    list_del_rcu((((&raw mut (*(DATARMNETd2a694d52a)).DATARMNET6de26f0feb)) as *mut list_head));
    spin_unlock_bh((((&raw mut (DATARMNETfbdbab2ef6))) as *mut spinlock));
}

// source line 45
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETb4a6870b3b(mut DATARMNETd2a694d52a: *mut DATARMNET6c78e47d24) {
    trace_rmnet_shs_wq_low((((5 as i32)) as u8), (((18 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((DATARMNETd2a694d52a) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    spin_lock_bh((((&raw mut (DATARMNETfbdbab2ef6))) as *mut spinlock));
    list_del_init((((&raw mut (*(DATARMNETd2a694d52a)).DATARMNET742867e97a)) as *mut list_head));
    spin_unlock_bh((((&raw mut (DATARMNETfbdbab2ef6))) as *mut spinlock));
}

// source line 50
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETd8a6375e9c(mut DATARMNETd2a694d52a: *mut DATARMNET6c78e47d24, mut head: *mut list_head) {
    trace_rmnet_shs_wq_low((((5 as i32)) as u8), (((16 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((DATARMNETd2a694d52a) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    spin_lock_bh((((&raw mut (DATARMNETfbdbab2ef6))) as *mut spinlock));
    list_add((((&raw mut (*(DATARMNETd2a694d52a)).DATARMNET742867e97a)) as *mut list_head), head);
    spin_unlock_bh((((&raw mut (DATARMNETfbdbab2ef6))) as *mut spinlock));
}

// source line 55
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET9914e9761e(mut DATARMNETd2a694d52a: *mut DATARMNET6c78e47d24, mut head: *mut list_head) {
    trace_rmnet_shs_wq_low((((5 as i32)) as u8), (((17 as i32)) as u8), (((*(DATARMNETd2a694d52a)).DATARMNET7c894c2f8f) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((DATARMNETd2a694d52a) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    spin_lock_bh((((&raw mut (DATARMNETfbdbab2ef6))) as *mut spinlock));
    list_move((((&raw mut (*(DATARMNETd2a694d52a)).DATARMNET742867e97a)) as *mut list_head), head);
    spin_unlock_bh((((&raw mut (DATARMNETfbdbab2ef6))) as *mut spinlock));
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET6bf538fa23() {
    spin_lock_bh((((&raw mut (DATARMNETec2a4f5211))) as *mut spinlock));
}

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETaea4c85748() {
    spin_unlock_bh((((&raw mut (DATARMNETec2a4f5211))) as *mut spinlock));
}

// source line 63
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETe46c480d71() {
    let mut mask: u8 = (((255 as i32)) as u8);
    let mut DATARMNET998de79791: u8 = (0 as u8);
    let mut ep: *mut DATARMNET9b44b71ee9 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET9b44b71ee9);
    {
        ep = { {
}
((((((((*((((&raw mut (DATARMNET30a3e83974))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET9b44b71ee9) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET9b44b71ee9 = { {
}
(((((((((*(ep)).DATARMNET0763436b8d).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET9b44b71ee9) }; ep = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ep)).DATARMNET0763436b8d)) as *mut list_head)) as *const list_head), (((((&raw mut (DATARMNET30a3e83974))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((*(ep)).DATARMNET4a4e6f66b5) != 0)) {
                continue '__kf_loop_1;
            }
            if ((*(ep)).DATARMNET9fb369ce5f) != 0 {
                { let __old = mask; let __nv = (__old & ((((((*(ep)).DATARMNET9fb369ce5f) as i32)) as u8))); mask = __nv; __nv };
                DATARMNET998de79791 = (((1 as i32)) as u8);
            }
        }
    }
    if (!((DATARMNET998de79791) != 0)) {
        (DATARMNETecc0627c70).map_mask = (0 as u8);
        (DATARMNETecc0627c70).map_len = (0 as u8);
        return;
    } else {
        if (((((DATARMNETecc0627c70).map_mask) as i32)) != (((mask) as i32))) {
            (DATARMNETecc0627c70).map_mask = mask;
            (DATARMNETecc0627c70).map_len = ((DATARMNET310c3eb16e(mask)) as u8);
            { {
}
_printk(((b"\x016rmnet_shs:  mask: 0x%x maplen: %d\n\0".as_ptr()) as *const u8), (((DATARMNETecc0627c70).map_mask) as i32), (((DATARMNETecc0627c70).map_len) as i32)) };
        }
    }
}

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETde8ee16f92(mut DATARMNET63b1a086d5: *mut DATARMNET63d7680df2) {
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_low((((1 as i32)) as u8), (((7 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    list_del_init((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET04c88b8191)) as *mut list_head));
    DATARMNET349c3a0cab((*(DATARMNET63b1a086d5)).map_cpu, ((0 as i32)) != 0);
}

// source line 77
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET3e37ad2816(mut DATARMNET63b1a086d5: *mut DATARMNET63d7680df2, mut DATARMNET4d030eb9b5: *mut list_head) {
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_low((((1 as i32)) as u8), (((5 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    list_add((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET04c88b8191)) as *mut list_head), DATARMNET4d030eb9b5);
    DATARMNET349c3a0cab((*(DATARMNET63b1a086d5)).map_cpu, ((1 as i32)) != 0);
}

// source line 83
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETe102b3a798(mut DATARMNET63b1a086d5: *mut DATARMNET63d7680df2, mut DATARMNET4d030eb9b5: *mut list_head, mut DATARMNETa7a5705ab0: i32) {
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_low((((1 as i32)) as u8), (((6 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    list_move((((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET04c88b8191)) as *mut list_head), DATARMNET4d030eb9b5);
    DATARMNET349c3a0cab((*(DATARMNET63b1a086d5)).map_cpu, ((1 as i32)) != 0);
    DATARMNET349c3a0cab(((DATARMNETa7a5705ab0) as u16), ((0 as i32)) != 0);
}

// source line 90
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET4bde88919f(mut cpu: u8, mut count: i32) {
    if ((((cpu) as i32)) < ((8 as i32))) {
        { let __lp = ((((((&raw mut (DATARMNET443cf5aaaf))) as *mut u32)).wrapping_offset((cpu) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((count) as u32)); *__lp = __nv; __nv };
    }
}

// source line 91
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETfc888b4d3e(mut cpu: u16) -> u64 {
    if ((((cpu) as i32)) >= ((8 as i32))) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((17 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as u64);
    }
    return (*((((&raw mut (DATARMNET713717107f))) as *mut u64)).wrapping_offset((cpu) as isize));
}

// source line 94
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET362b15f941(mut cpu: u16) -> i32 {
    return (((!(((((((1 as i32)) << ((((cpu) as i32)) as u32))) & ((((DATARMNETecc0627c70).DATARMNETf510b48c29) as i32)))) != 0))) as i32);
}

// source line 95
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETadb0248bd4(mut DATARMNET42a992465f: u8) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((((DATARMNET42a992465f) as i32)) < ((8 as i32))) {
        ret = ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNETae196235f2;
    }
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_low((((5 as i32)) as u8), (((20 as i32)) as u8), ((DATARMNET42a992465f) as u32), ret, (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    return ret;
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETeb3978575d(mut DATARMNET42a992465f: u8) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((((DATARMNET42a992465f) as i32)) < ((8 as i32))) {
        ret = ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).qtail;
    }
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_low((((5 as i32)) as u8), (((21 as i32)) as u8), ((DATARMNET42a992465f) as u32), ret, (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    return ret;
}

// source line 104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETeea3cef5b6(mut DATARMNET42a992465f: u8) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((((DATARMNET42a992465f) as i32)) < ((8 as i32))) {
        ret = ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNET96571b28de;
    }
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_low((((5 as i32)) as u8), (((21 as i32)) as u8), ((DATARMNET42a992465f) as u32), ret, (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    return ret;
}

// source line 109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET4e292977da(mut r#priv: *mut core::ffi::c_void, mut DATARMNET9cf7d31274: *const list_head, mut DATARMNET5444bd3b6f: *const list_head) -> i32 {
    let mut DATARMNET40e125212a: *mut DATARMNETe176be7f7c = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETe176be7f7c);
    let mut DATARMNETdcaff77beb: *mut DATARMNETe176be7f7c = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETe176be7f7c);
    if (((!(!(DATARMNET9cf7d31274).is_null()))) || ((!(!(DATARMNET5444bd3b6f).is_null())))) {
        return (0 as i32);
    }
    DATARMNET40e125212a = { {
}
(((((((DATARMNET9cf7d31274) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETe176be7f7c) };
    DATARMNETdcaff77beb = { {
}
(((((((DATARMNET5444bd3b6f) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETe176be7f7c) };
    if (((*(DATARMNET40e125212a)).DATARMNET253a9fc708) > ((*(DATARMNETdcaff77beb)).DATARMNET253a9fc708)) {
        return ((1 as i32)).wrapping_neg();
    } else {
        if (((*(DATARMNET40e125212a)).DATARMNET253a9fc708) < ((*(DATARMNETdcaff77beb)).DATARMNET253a9fc708)) {
            return (1 as i32);
        }
    }
    return (0 as i32);
}

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET3c489db64a(mut r#priv: *mut core::ffi::c_void, mut DATARMNET9cf7d31274: *const list_head, mut DATARMNET5444bd3b6f: *const list_head) -> i32 {
    let mut DATARMNET40e125212a: *mut DATARMNET13c47d154e = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET13c47d154e);
    let mut DATARMNETdcaff77beb: *mut DATARMNET13c47d154e = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET13c47d154e);
    if (((!(!(DATARMNET9cf7d31274).is_null()))) || ((!(!(DATARMNET5444bd3b6f).is_null())))) {
        return (0 as i32);
    }
    DATARMNET40e125212a = { {
}
(((((((DATARMNET9cf7d31274) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET13c47d154e) };
    DATARMNETdcaff77beb = { {
}
(((((((DATARMNET5444bd3b6f) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET13c47d154e) };
    if (((*(DATARMNET40e125212a)).DATARMNET253a9fc708) > ((*(DATARMNETdcaff77beb)).DATARMNET253a9fc708)) {
        return ((1 as i32)).wrapping_neg();
    } else {
        if (((*(DATARMNET40e125212a)).DATARMNET253a9fc708) < ((*(DATARMNETdcaff77beb)).DATARMNET253a9fc708)) {
            return (1 as i32);
        }
    }
    return (0 as i32);
}

// source line 130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETd5c15f1ff3(mut r#priv: *mut core::ffi::c_void, mut DATARMNET9cf7d31274: *const list_head, mut DATARMNET5444bd3b6f: *const list_head) -> i32 {
    let mut DATARMNET40e125212a: *mut DATARMNET09a412b1c6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET09a412b1c6);
    let mut DATARMNETdcaff77beb: *mut DATARMNET09a412b1c6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET09a412b1c6);
    if (((!(!(DATARMNET9cf7d31274).is_null()))) || ((!(!(DATARMNET5444bd3b6f).is_null())))) {
        return (0 as i32);
    }
    DATARMNET40e125212a = { {
}
(((((((DATARMNET9cf7d31274) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET09a412b1c6) };
    DATARMNETdcaff77beb = { {
}
(((((((DATARMNET5444bd3b6f) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET09a412b1c6) };
    if (((*(DATARMNET40e125212a)).DATARMNET253a9fc708) > ((*(DATARMNETdcaff77beb)).DATARMNET253a9fc708)) {
        return ((1 as i32)).wrapping_neg();
    } else {
        if (((*(DATARMNET40e125212a)).DATARMNET253a9fc708) < ((*(DATARMNETdcaff77beb)).DATARMNET253a9fc708)) {
            return (1 as i32);
        }
    }
    return (0 as i32);
}

// source line 140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET85af86a36d(mut r#priv: *mut core::ffi::c_void, mut DATARMNET9cf7d31274: *const list_head, mut DATARMNET5444bd3b6f: *const list_head) -> i32 {
    let mut DATARMNETdad817a72a: *mut DATARMNET47a6995138 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET47a6995138);
    let mut DATARMNET11d167e92b: *mut DATARMNET47a6995138 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET47a6995138);
    if (((!(!(DATARMNET9cf7d31274).is_null()))) || ((!(!(DATARMNET5444bd3b6f).is_null())))) {
        return (0 as i32);
    }
    DATARMNETdad817a72a = { {
}
(((((((DATARMNET9cf7d31274) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET47a6995138) };
    DATARMNET11d167e92b = { {
}
(((((((DATARMNET5444bd3b6f) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET47a6995138) };
    if (((*(DATARMNETdad817a72a)).DATARMNET4da6031170) > ((*(DATARMNET11d167e92b)).DATARMNET4da6031170)) {
        return ((1 as i32)).wrapping_neg();
    } else {
        if (((*(DATARMNETdad817a72a)).DATARMNET4da6031170) < ((*(DATARMNET11d167e92b)).DATARMNET4da6031170)) {
            return (1 as i32);
        }
    }
    return (0 as i32);
}

// source line 150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETf181a18009(mut dev: *mut net_device) -> i32 {
    let mut DATARMNETde5894dad9: u8 = 0 as u8;
    let mut DATARMNETd9e9d4ff7e: u8 = 0 as u8;
    let mut DATARMNET895df156d7: i32 = ((1 as i32)).wrapping_neg();
    let mut is_match_found: u8 = (0 as u8);
    let mut ep: *mut DATARMNET9b44b71ee9 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET9b44b71ee9);
    if (!(!(dev).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return DATARMNET895df156d7;
    }
    spin_lock_bh((((&raw mut (DATARMNETec2a4f5211))) as *mut spinlock));
    {
        ep = { {
}
((((((((*((((&raw mut (DATARMNET30a3e83974))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET9b44b71ee9) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET9b44b71ee9 = { {
}
(((((((((*(ep)).DATARMNET0763436b8d).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET9b44b71ee9) }; ep = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ep)).DATARMNET0763436b8d)) as *mut list_head)) as *const list_head), (((((&raw mut (DATARMNET30a3e83974))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((*(ep)).DATARMNET4a4e6f66b5) != 0)) {
                continue '__kf_loop_1;
            }
            if (((*(ep)).ep) == (dev)) {
                is_match_found = (((1 as i32)) as u8);
                break '__kf_loop_1;
            }
        }
    }
    if (!((is_match_found) != 0)) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((12 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        spin_unlock_bh((((&raw mut (DATARMNETec2a4f5211))) as *mut spinlock));
        return DATARMNET895df156d7;
    }
    DATARMNETde5894dad9 = (((*(ep)).DATARMNET6bda8fe27e) as u8);
    DATARMNETd9e9d4ff7e = (((*(ep)).DATARMNETd7a83774f8) as u8);
    '__kf_loop_2: while ((((DATARMNETde5894dad9) as i32)) < (((DATARMNETd9e9d4ff7e) as i32))) {
        if (((*((((&raw mut (*(ep)).DATARMNET5af04d0405)) as *mut i32)).wrapping_offset((DATARMNETde5894dad9) as isize))) >= ((0 as i32))) {
            DATARMNET895df156d7 = (*((((&raw mut (*(ep)).DATARMNET5af04d0405)) as *mut i32)).wrapping_offset((DATARMNETde5894dad9) as isize));
            break '__kf_loop_2;
        }
        { let __old = DATARMNETde5894dad9; let __nv = (__old).wrapping_add(1); DATARMNETde5894dad9 = __nv; __old };
    }
    if ((((DATARMNET895df156d7) >= ((0 as i32)))) || ((((((*(ep)).DATARMNET6bda8fe27e).wrapping_add((1 as i32)))) >= ((*(ep)).DATARMNETd7a83774f8)))) {
        (*(ep)).DATARMNET6bda8fe27e = { let __a: i32 = (((*(ep)).DATARMNET6bda8fe27e).wrapping_add((1 as i32))); let __b: i32 = (*(ep)).DATARMNETd7a83774f8; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
    }
    spin_unlock_bh((((&raw mut (DATARMNETec2a4f5211))) as *mut spinlock));
    return DATARMNET895df156d7;
}

// source line 167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET98b2a0ce62(mut dev: *mut net_device) -> i32 {
    let mut ep: *mut DATARMNET9b44b71ee9 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET9b44b71ee9);
    let mut DATARMNET895df156d7: i32 = ((1 as i32)).wrapping_neg();
    let mut DATARMNETcc5b7cd962: u8 = 0 as u8;
    let mut DATARMNET15bde5cb53: u8 = 0 as u8;
    let mut is_match_found: u8 = (0 as u8);
    if (!(!(dev).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return DATARMNET895df156d7;
    }
    spin_lock_bh((((&raw mut (DATARMNETec2a4f5211))) as *mut spinlock));
    {
        ep = { {
}
((((((((*((((&raw mut (DATARMNET30a3e83974))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET9b44b71ee9) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET9b44b71ee9 = { {
}
(((((((((*(ep)).DATARMNET0763436b8d).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET9b44b71ee9) }; ep = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ep)).DATARMNET0763436b8d)) as *mut list_head)) as *const list_head), (((((&raw mut (DATARMNET30a3e83974))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((*(ep)).DATARMNET4a4e6f66b5) != 0)) {
                continue '__kf_loop_1;
            }
            if (((*(ep)).ep) == (dev)) {
                is_match_found = (((1 as i32)) as u8);
                break '__kf_loop_1;
            }
        }
    }
    if (!((is_match_found) != 0)) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((12 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        spin_unlock_bh((((&raw mut (DATARMNETec2a4f5211))) as *mut spinlock));
        return DATARMNET895df156d7;
    }
    DATARMNETcc5b7cd962 = (((*(ep)).DATARMNET121a654efd) as u8);
    DATARMNET15bde5cb53 = (((*(ep)).DATARMNET847276e5af) as u8);
    '__kf_loop_2: while ((((DATARMNETcc5b7cd962) as i32)) < (((DATARMNET15bde5cb53) as i32))) {
        if (((*((((&raw mut (*(ep)).DATARMNET7167e10d99)) as *mut i32)).wrapping_offset((DATARMNETcc5b7cd962) as isize))) >= ((0 as i32))) {
            DATARMNET895df156d7 = (*((((&raw mut (*(ep)).DATARMNET7167e10d99)) as *mut i32)).wrapping_offset((DATARMNETcc5b7cd962) as isize));
            break '__kf_loop_2;
        }
        { let __old = DATARMNETcc5b7cd962; let __nv = (__old).wrapping_add(1); DATARMNETcc5b7cd962 = __nv; __old };
    }
    if ((DATARMNET895df156d7) >= ((0 as i32))) {
        (*(ep)).DATARMNET121a654efd = { let __a: i32 = ((((DATARMNETcc5b7cd962) as i32)).wrapping_add((1 as i32))); let __b: i32 = ((DATARMNET15bde5cb53) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
    }
    spin_unlock_bh((((&raw mut (DATARMNETec2a4f5211))) as *mut spinlock));
    return DATARMNET895df156d7;
}

// source line 182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET7f1d9480cb(mut port: *mut core::ffi::c_void) {
    DATARMNET4063c95208();
}

// source line 183
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETa4bd2ef52c(mut port: *mut core::ffi::c_void) {
    DATARMNET7b6c061b06();
}

// source line 184
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET928c931df9(mut map: *mut rps_map) -> u8 {
    let mut mask: u8 = (0 as u8);
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(map)).len))) { break '__kf_loop_1; }
            { let __old = mask; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (*(map)).cpus)) as *mut u16)).wrapping_offset((i) as isize))) as i32)) as u32))) as u8))); mask = __nv; __nv };
        }
    }
    return mask;
}

// source line 186
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET310c3eb16e(mut mask: u8) -> i32 {
    let mut i: u8 = 0 as u8;
    let mut DATARMNETc2284e5688: u8 = (0 as u8);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            if (((((mask) as i32)) & ((((1 as i32)) << ((((i) as i32)) as u32))))) != 0 {
                { let __old = DATARMNETc2284e5688; let __nv = (__old).wrapping_add(1); DATARMNETc2284e5688 = __nv; __old };
            }
        }
    }
    return ((DATARMNETc2284e5688) as i32);
}

// source line 189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET04e8d1b862(mut cpu: u8, mut mask: u8) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut idx: u8 = (0 as u8);
    let mut i: u8 = 0 as u8;
    if (!((((((mask) as i32)) & ((((1 as i32)) << ((((cpu) as i32)) as u32))))) != 0)) {
        return ret;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            if ((((((i) as i32)) == (((cpu) as i32)))) && ((((((mask) as i32)) & ((((1 as i32)) << ((((i) as i32)) as u32))))) != 0)) {
                ret = ((idx) as i32);
                break '__kf_loop_1;
            }
            if (((((mask) as i32)) & ((((1 as i32)) << ((((i) as i32)) as u32))))) != 0 {
                { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
            }
        }
    }
    return ret;
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET217fe38119(mut DATARMNETab155dfd5d: u64, mut dev: *mut net_device) -> i32 {
    let mut DATARMNETf54fdb137b: i32 = ((1 as i32)).wrapping_neg();
    if ((DATARMNETab155dfd5d) < ((((204800 as i32)) as u64))) {
        DATARMNETf54fdb137b = DATARMNETf181a18009(dev);
    }
    if ((((DATARMNETf54fdb137b) == (((1 as i32)).wrapping_neg()))) || (((DATARMNETab155dfd5d) >= ((((204800 as i32)) as u64))))) {
        DATARMNETf54fdb137b = DATARMNET98b2a0ce62(dev);
    }
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_high((((7 as i32)) as u8), (((29 as i32)) as u8), ((DATARMNETf54fdb137b) as u32), ((DATARMNETab155dfd5d) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    return DATARMNETf54fdb137b;
}

// source line 200
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETefcaf5fbe9(mut skb: *mut sk_buff, mut offset: u32, mut DATARMNET567bdc7221: u32, mut buf: *mut core::ffi::c_void) -> *mut core::ffi::c_void {
    let mut shinfo: *mut skb_shared_info = ((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info);
    let mut frag: *mut skb_frag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut skb_frag);
    let mut DATARMNETedc267a909: u32 = offset;
    let mut i: i32 = 0 as i32;
    if ((((((offset) > ((*(skb)).len))) || (((DATARMNET567bdc7221) > ((*(skb)).len))))) || (((((offset).wrapping_add(DATARMNET567bdc7221))) > ((*(skb)).len)))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if ((skb_headlen(((skb) as *const sk_buff))) >= (((offset).wrapping_add(DATARMNET567bdc7221)))) {
        return ((((*(skb)).data).wrapping_offset((offset) as isize)) as *mut core::ffi::c_void);
    }
    { let __old = offset; let __nv = __old.wrapping_sub(skb_headlen(((skb) as *const sk_buff))); offset = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(shinfo)).nr_frags) as i32)))) { break '__kf_loop_1; }
            let mut frag_size: u32 = 0 as u32;
            frag = (((((((&raw mut (*(shinfo)).frags)) as *mut skb_frag)).wrapping_offset((i) as isize))) as *mut skb_frag);
            frag_size = skb_frag_size(((frag) as *const skb_frag));
            if ((offset) >= (frag_size)) {
                { let __old = offset; let __nv = __old.wrapping_sub(frag_size); offset = __nv; __nv };
                continue '__kf_loop_1;
            }
            if ((frag_size) >= (((offset).wrapping_add(DATARMNET567bdc7221)))) {
                return (((skb_frag_address(((frag) as *const skb_frag))) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void);
            }
        }
    }
    if (skb_copy_bits(((skb) as *const sk_buff), ((DATARMNETedc267a909) as i32), buf, ((DATARMNET567bdc7221) as i32))) != 0 {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    return buf;
}

// source line 209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET44459105b4(mut skb: *mut sk_buff, mut node_p: *mut DATARMNET63d7680df2) {
    let mut ip4h: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    let mut DATARMNETc00baf31c3: iphdr = core::mem::zeroed::<iphdr>();
    let mut ip6h: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
    let mut DATARMNETcf1d9e2c1e: ipv6hdr = core::mem::zeroed::<ipv6hdr>();
    let mut tp: *mut tcphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tcphdr);
    let mut DATARMNETd1ff6cd568: tcphdr = core::mem::zeroed::<tcphdr>();
    let mut up: *mut udphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut udphdr);
    let mut DATARMNETc82d2f4e16: udphdr = core::mem::zeroed::<udphdr>();
    let mut len: i32 = (0 as i32);
    let mut ip_len: u16 = (0 as u16);
    let mut frag_off: u16 = 0 as u16;
    let mut protocol: u8 = 0 as u8;
    match (((((*(skb)).protocol) as i32)) as i128) {
        8 => '__kf_sw_1: {
            ip4h = ((DATARMNETefcaf5fbe9(skb, (0 as u32), (((20u64)) as u32), (((((&raw mut (DATARMNETc00baf31c3))) as *mut iphdr)) as *mut core::ffi::c_void))) as *mut iphdr);
            if (!(!(ip4h).is_null())) {
                return;
            }
            (*(node_p)).DATARMNET1e9d25d9ff = (((*(ip4h)).protocol) as u16);
            memcpy((((((&raw mut ((*(node_p)).ip_hdr).DATARMNETac9bbaad7c)) as *mut iphdr)) as *mut core::ffi::c_void), ((ip4h) as *const core::ffi::c_void), (20u64));
            ip_len = ((((((iphdr::__bf_get_ihl(((ip4h) as *const iphdr))) as i32)).wrapping_mul((4 as i32)))) as u16);
            break '__kf_sw_1;
        },
        56710 => '__kf_sw_1: {
            ip6h = ((DATARMNETefcaf5fbe9(skb, (0 as u32), (((40u64)) as u32), (((((&raw mut (DATARMNETcf1d9e2c1e))) as *mut ipv6hdr)) as *mut core::ffi::c_void))) as *mut ipv6hdr);
            if (!(!(ip6h).is_null())) {
                return;
            }
            (*(node_p)).DATARMNET1e9d25d9ff = (((*(ip6h)).nexthdr) as u16);
            memcpy((((((&raw mut ((*(node_p)).ip_hdr).DATARMNET1688a97aa4)) as *mut ipv6hdr)) as *mut core::ffi::c_void), ((ip6h) as *const core::ffi::c_void), (40u64));
            protocol = (*(ip6h)).nexthdr;
            len = ipv6_skip_exthdr(((skb) as *const sk_buff), (((40u64)) as i32), (((&raw mut (protocol))) as *mut u8), (((&raw mut (frag_off))) as *mut u16));
            if ((len) < ((0 as i32))) {
                return;
            }
            ip_len = ((len) as u16);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    if (((((*(node_p)).DATARMNET1e9d25d9ff) as i32)) == ((6 as i32))) {
        tp = ((DATARMNETefcaf5fbe9(skb, ((ip_len) as u32), (((20u64)) as u32), (((((&raw mut (DATARMNETd1ff6cd568))) as *mut tcphdr)) as *mut core::ffi::c_void))) as *mut tcphdr);
        if (!(!(tp).is_null())) {
            return;
        }
        memcpy((((((&raw mut ((*(node_p)).DATARMNETe33b41dad9).tp)) as *mut tcphdr)) as *mut core::ffi::c_void), ((tp) as *const core::ffi::c_void), (20u64));
    } else {
        if (((((*(node_p)).DATARMNET1e9d25d9ff) as i32)) == ((17 as i32))) {
            up = ((DATARMNETefcaf5fbe9(skb, ((ip_len) as u32), (((8u64)) as u32), (((((&raw mut (DATARMNETc82d2f4e16))) as *mut udphdr)) as *mut core::ffi::c_void))) as *mut udphdr);
            if (!(!(up).is_null())) {
                return;
            }
            memcpy((((((&raw mut ((*(node_p)).DATARMNETe33b41dad9).up)) as *mut udphdr)) as *mut core::ffi::c_void), ((up) as *const core::ffi::c_void), (8u64));
        } else {
        }
    }
}

// source line 228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET8532ab3089(mut index: u32, mut DATARMNET0258668025: u32, mut hash: u32, mut DATARMNET72067bf727: u8) -> u32 {
    let mut DATARMNETebbd4cd1d9: [i32; 4] = { let mut __init: [i32; 4] = core::mem::zeroed();
__init[0] = (8 as i32);
__init[1] = (4 as i32);
__init[2] = (3 as i32);
__init[3] = (2 as i32);
__init };
    let mut ret: u32 = (0 as u32);
    if (!((DATARMNET0258668025) != 0)) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((5 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return ret;
    }
    if ((DATARMNET0258668025) < ((((8 as i32)) as u32))) {
        ret = ((((((((index).wrapping_add((((if ({ let __a: u32 = DATARMNET0258668025; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 { (1 as i32) } else { (0 as i32) })) as u32)))) << (((28 as i32)) as u32))).wrapping_mul((((*((((&raw mut (DATARMNETebbd4cd1d9))) as *mut i32)).wrapping_offset((((((DATARMNET0258668025).wrapping_sub((((1 as i32)) as u32)))) >> (((1 as i32)) as u32))) as isize))) as u32)))) | (((hash) & ((((16777215 as i32)) as u32)))));
    }
    if (DATARMNET72067bf727) != 0 {
        ret = ((((ret) & ((((!((1048575 as i32)))) as u32)))) | ((((489335 as i32)) as u32)));
    }
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_low((((6 as i32)) as u8), (((26 as i32)) as u8), ret, hash, ((index) as u64), ((DATARMNET0258668025) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    return ret;
}

