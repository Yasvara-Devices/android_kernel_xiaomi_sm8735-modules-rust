// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_shs_wq_genl
// Source: qcom/opensource/datarmnet-ext/shs/rmnet_shs_wq_genl.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_rmnet_shs_t7_trace_rmnet_shs_wq_high"]
    fn trace_rmnet_shs_wq_high(func: u8, evt: u8, uint1: u32, uint2: u32, ulong1: u64, ulong2: u64, ptr1: *mut core::ffi::c_void, ptr2: *mut core::ffi::c_void);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut DATARMNETb01cbc5ec9: *mut net = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net);
    pub static mut DATARMNET373156e169: u32 = 0 as u32;
    pub static mut DATARMNET77097baa98: *mut net = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net);
    pub static mut DATARMNET990a29d492: u32 = 0 as u32;
    #[unsafe(no_mangle)]
    pub static mut DATARMNET7c4038843f: u32 = 0 as u32;
    #[unsafe(no_mangle)]
    pub static mut DATARMNETf1e47cb243: u32 = 0 as u32;
    #[unsafe(no_mangle)]
    pub static mut DATARMNETc252c204a8: i32 = 0 as i32;
    pub static mut DATARMNET23b45455b1: [nla_policy; 8] = unsafe { { let mut __init: [nla_policy; 8] = core::mem::zeroed();
__init[2].r#type = (((14 as i32)) as u8);
__init[3].r#type = (((11 as i32)) as u8);
__init[3].validation_type = (((1 as i32)) as u8);
__init[3].min = (((12u64)) as i16);
__init[3].max = (((12u64)) as i16);
__init[4].r#type = (((11 as i32)) as u8);
__init[4].validation_type = (((1 as i32)) as u8);
__init[4].min = (((8u64)) as i16);
__init[4].max = (((8u64)) as i16);
__init[5].r#type = (((11 as i32)) as u8);
__init[5].validation_type = (((1 as i32)) as u8);
__init[5].min = (((48u64)) as i16);
__init[5].max = (((48u64)) as i16);
__init[6].r#type = (((11 as i32)) as u8);
__init[6].validation_type = (((1 as i32)) as u8);
__init[6].min = (((8u64)) as i16);
__init[6].max = (((8u64)) as i16);
__init[1].r#type = (((10 as i32)) as u8);
__init[1].len = (((255 as i32)) as u16);
__init[7].r#type = (((11 as i32)) as u8);
__init[7].validation_type = (((1 as i32)) as u8);
__init[7].min = (((76u64)) as i16);
__init[7].max = (((76u64)) as i16);
__init } };
    pub static DATARMNETf2d168ff8d: [genl_ops; 7] = unsafe { { let mut __init: [genl_ops; 7] = core::mem::zeroed();
__init[0].cmd = (((1 as i32)) as u8);
__init[0].doit = Some(DATARMNET740f3b34b3);
__init[0].dumpit = (Option::<unsafe extern "C" fn(*mut sk_buff, *mut netlink_callback) -> i32>::None);
__init[0].flags = (0 as u8);
__init[1].cmd = (((2 as i32)) as u8);
__init[1].doit = Some(DATARMNET29175fb5fc);
__init[1].dumpit = (Option::<unsafe extern "C" fn(*mut sk_buff, *mut netlink_callback) -> i32>::None);
__init[1].flags = (0 as u8);
__init[2].cmd = (((3 as i32)) as u8);
__init[2].doit = Some(DATARMNETd81d2866ba);
__init[2].dumpit = (Option::<unsafe extern "C" fn(*mut sk_buff, *mut netlink_callback) -> i32>::None);
__init[2].flags = (0 as u8);
__init[3].cmd = (((4 as i32)) as u8);
__init[3].doit = Some(DATARMNETc850634243);
__init[3].dumpit = (Option::<unsafe extern "C" fn(*mut sk_buff, *mut netlink_callback) -> i32>::None);
__init[3].flags = (0 as u8);
__init[4].cmd = (((5 as i32)) as u8);
__init[4].doit = Some(DATARMNET283f08f439);
__init[4].dumpit = (Option::<unsafe extern "C" fn(*mut sk_buff, *mut netlink_callback) -> i32>::None);
__init[4].flags = (0 as u8);
__init[5].cmd = (((6 as i32)) as u8);
__init[5].doit = Some(DATARMNET9bbfc822c2);
__init[5].dumpit = (Option::<unsafe extern "C" fn(*mut sk_buff, *mut netlink_callback) -> i32>::None);
__init[5].flags = (0 as u8);
__init[6].cmd = (((7 as i32)) as u8);
__init[6].doit = Some(DATARMNET2b7c02fa2c);
__init[6].dumpit = (Option::<unsafe extern "C" fn(*mut sk_buff, *mut netlink_callback) -> i32>::None);
__init[6].flags = (0 as u8);
__init } };
    pub static mut DATARMNETd7cd67c4a9: [nla_policy; 8] = unsafe { { let mut __init: [nla_policy; 8] = core::mem::zeroed();
__init[1].r#type = (((11 as i32)) as u8);
__init[1].validation_type = (((1 as i32)) as u8);
__init[1].min = (((4u64)) as i16);
__init[1].max = (((4u64)) as i16);
__init[2].r#type = (((11 as i32)) as u8);
__init[2].validation_type = (((1 as i32)) as u8);
__init[2].min = (((120u64)) as i16);
__init[2].max = (((120u64)) as i16);
__init } };
    pub static DATARMNETffa9bcf3ed: [genl_ops; 1] = unsafe { { let mut __init: [genl_ops; 1] = core::mem::zeroed();
__init[0].cmd = (((1 as i32)) as u8);
__init[0].doit = Some(DATARMNETd65d1351b9);
__init[0].dumpit = (Option::<unsafe extern "C" fn(*mut sk_buff, *mut netlink_callback) -> i32>::None);
__init[0].flags = (0 as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNETecc643c219: genl_family = unsafe { { let mut __init: genl_family = core::mem::zeroed();
__init.hdrsize = (0 as u32);
__init.name[0] = 82u8;
__init.name[1] = 77u8;
__init.name[2] = 78u8;
__init.name[3] = 69u8;
__init.name[4] = 84u8;
__init.name[5] = 95u8;
__init.name[6] = 83u8;
__init.name[7] = 72u8;
__init.name[8] = 83u8;
__init.version = (((1 as i32)) as u32);
__init.maxattr = (((7 as i32)) as u32);
__init.policy = (((((&raw mut (DATARMNET23b45455b1))) as *mut nla_policy)) as *const nla_policy);
__init.ops = (((&raw const (DATARMNETf2d168ff8d))) as *const genl_ops);
__init.n_ops = (((7 as u64)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut rmnet_shs_genl_msg_family: genl_family = unsafe { { let mut __init: genl_family = core::mem::zeroed();
__init.hdrsize = (0 as u32);
__init.name[0] = 82u8;
__init.name[1] = 77u8;
__init.name[2] = 78u8;
__init.name[3] = 69u8;
__init.name[4] = 84u8;
__init.name[5] = 95u8;
__init.name[6] = 83u8;
__init.name[7] = 72u8;
__init.name[8] = 83u8;
__init.name[9] = 95u8;
__init.name[10] = 77u8;
__init.name[11] = 83u8;
__init.name[12] = 71u8;
__init.version = (((1 as i32)) as u32);
__init.maxattr = (((7 as i32)) as u32);
__init.policy = (((((&raw mut (DATARMNETd7cd67c4a9))) as *mut nla_policy)) as *const nla_policy);
__init.ops = (((&raw const (DATARMNETffa9bcf3ed))) as *const genl_ops);
__init.n_ops = (((1 as u64)) as u8);
__init } };
}
use __globals::DATARMNETb01cbc5ec9;
use __globals::DATARMNET373156e169;
use __globals::DATARMNET77097baa98;
use __globals::DATARMNET990a29d492;
pub use __globals::DATARMNET7c4038843f;
pub use __globals::DATARMNETf1e47cb243;
pub use __globals::DATARMNETc252c204a8;
use __globals::DATARMNET23b45455b1;
use __globals::DATARMNETf2d168ff8d;
use __globals::DATARMNETd7cd67c4a9;
use __globals::DATARMNETffa9bcf3ed;
pub use __globals::DATARMNETecc643c219;
pub use __globals::rmnet_shs_genl_msg_family;

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET5d4ca1da1c(mut DATARMNET54338da2ff: *mut genl_info, mut val: i32) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msg_head: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rc: i32 = 0 as i32;
    '__lbl_DATARMNETbf4095f79e: {
        skb = genlmsg_new((3776 as u64), (2080 as u32));
        if ((skb) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff))) {
            break '__lbl_DATARMNETbf4095f79e;
        }
        msg_head = genlmsg_put(skb, (0 as u32), (((*(DATARMNET54338da2ff)).snd_seq).wrapping_add((((1 as i32)) as u32))), (((((&raw mut (DATARMNETecc643c219))) as *mut genl_family)) as *const genl_family), (0 as i32), (((1 as i32)) as u8));
        if ((msg_head) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            rc = ((12 as i32)).wrapping_neg();
            {
            }
            kfree(((skb) as *const core::ffi::c_void));
            break '__lbl_DATARMNETbf4095f79e;
        }
        rc = nla_put_u32(skb, (2 as i32), ((val) as u32));
        if ((rc) != ((0 as i32))) {
            {
            }
            kfree(((skb) as *const core::ffi::c_void));
            break '__lbl_DATARMNETbf4095f79e;
        }
        genlmsg_end(skb, msg_head);
        rc = genlmsg_unicast(genl_info_net(((DATARMNET54338da2ff) as *const genl_info)), skb, (*(DATARMNET54338da2ff)).snd_portid);
        if ((rc) != ((0 as i32))) {
            break '__lbl_DATARMNETbf4095f79e;
        }
        {
        }
        return (0 as i32);
    } // label: DATARMNETbf4095f79e
    {
    }
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 78
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET5945236cd3(mut val: i32) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msg_head: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rc: i32 = 0 as i32;
    '__lbl_DATARMNETbf4095f79e: {
        if ((DATARMNETb01cbc5ec9) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut net))) {
            {
            }
            return ((1 as i32)).wrapping_neg();
        }
        skb = genlmsg_new((3776 as u64), (2080 as u32));
        if ((skb) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff))) {
            break '__lbl_DATARMNETbf4095f79e;
        }
        msg_head = genlmsg_put(skb, (0 as u32), { let __old = DATARMNET7c4038843f; let __nv = (__old).wrapping_add(1); DATARMNET7c4038843f = __nv; __old }, (((((&raw mut (DATARMNETecc643c219))) as *mut genl_family)) as *const genl_family), (0 as i32), (((1 as i32)) as u8));
        if ((msg_head) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            rc = ((12 as i32)).wrapping_neg();
            {
            }
            kfree(((skb) as *const core::ffi::c_void));
            break '__lbl_DATARMNETbf4095f79e;
        }
        rc = nla_put_u32(skb, (2 as i32), ((val) as u32));
        if ((rc) != ((0 as i32))) {
            {
            }
            kfree(((skb) as *const core::ffi::c_void));
            break '__lbl_DATARMNETbf4095f79e;
        }
        genlmsg_end(skb, msg_head);
        rc = genlmsg_unicast(DATARMNETb01cbc5ec9, skb, DATARMNET373156e169);
        if ((rc) != ((0 as i32))) {
            break '__lbl_DATARMNETbf4095f79e;
        }
        {
        }
        return (0 as i32);
    } // label: DATARMNETbf4095f79e
    {
    }
    DATARMNETc252c204a8 = (0 as i32);
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 96
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETa9a7fa898c() -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msg_head: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rc: i32 = 0 as i32;
    let mut val: i32 = 0 as i32;
    '__lbl_DATARMNETbf4095f79e: {
        val = (({ let __old = DATARMNET7c4038843f; let __nv = (__old).wrapping_add(1); DATARMNET7c4038843f = __nv; __old }) as i32);
        {
        }
        skb = genlmsg_new((3776 as u64), (2080 as u32));
        if ((skb) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff))) {
            break '__lbl_DATARMNETbf4095f79e;
        }
        msg_head = genlmsg_put(skb, (0 as u32), { let __old = DATARMNET7c4038843f; let __nv = (__old).wrapping_add(1); DATARMNET7c4038843f = __nv; __old }, (((((&raw mut (DATARMNETecc643c219))) as *mut genl_family)) as *const genl_family), (0 as i32), (((1 as i32)) as u8));
        if ((msg_head) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            rc = ((12 as i32)).wrapping_neg();
            {
            }
            kfree(((skb) as *const core::ffi::c_void));
            break '__lbl_DATARMNETbf4095f79e;
        }
        rc = nla_put_u32(skb, (2 as i32), ((val) as u32));
        if ((rc) != ((0 as i32))) {
            {
            }
            kfree(((skb) as *const core::ffi::c_void));
            break '__lbl_DATARMNETbf4095f79e;
        }
        genlmsg_end(skb, msg_head);
        genlmsg_multicast((((((&raw mut (DATARMNETecc643c219))) as *mut genl_family)) as *const genl_family), skb, (0 as u32), (0 as u32), (2080 as u32));
        {
        }
        return (0 as i32);
    } // label: DATARMNETbf4095f79e
    {
    }
    DATARMNETc252c204a8 = (0 as i32);
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET740f3b34b3(mut DATARMNETaafc1d9519: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    {
    }
    DATARMNET90fe3a4b56();
    if ((DATARMNET54338da2ff) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut genl_info))) {
        {
        }
        return ((1 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET283f08f439(mut DATARMNETaafc1d9519: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut na: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut DATARMNETc4af21d05e: *mut DATARMNET0331d6732d = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET0331d6732d);
    {
    }
    if ((DATARMNET54338da2ff) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut genl_info))) {
        {
        }
        return ((1 as i32)).wrapping_neg();
    }
    na = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((5 as i32)) as isize));
    if !(na).is_null() {
        DATARMNETc4af21d05e = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((80u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((80u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNET0331d6732d);
        if (!(!(DATARMNETc4af21d05e).is_null())) {
            {
            }
            DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (920 as i32));
            return (0 as i32);
        }
        if ((nla_memcpy((((((&raw mut (*(DATARMNETc4af21d05e)).DATARMNET54338da2ff)) as *mut DATARMNETbf4d34b241)) as *mut core::ffi::c_void), ((na) as *const nlattr), (((48u64)) as i32))) > ((0 as i32))) {
            if ((((((*(DATARMNETc4af21d05e)).DATARMNET54338da2ff).DATARMNET969cfb9094) as i32)) == ((1 as i32))) {
                DATARMNET2ac305d296(DATARMNETc4af21d05e);
            } else {
                if ((((((*(DATARMNETc4af21d05e)).DATARMNET54338da2ff).DATARMNET969cfb9094) as i32)) == ((0 as i32))) {
                    DATARMNETd52d50282d(DATARMNETc4af21d05e);
                }
            }
            DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (929 as i32));
        } else {
            {
            }
            DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (920 as i32));
            return (0 as i32);
        }
    } else {
        {
        }
        DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (920 as i32));
        return (0 as i32);
    }
    return (0 as i32);
}

// source line 143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET2b7c02fa2c(mut DATARMNETaafc1d9519: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut na: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut DATARMNET9c9f014b92: DATARMNET506d6d2edb = core::mem::zeroed::<DATARMNET506d6d2edb>();
    let mut i: i32 = 0 as i32;
    {
    }
    if ((DATARMNET54338da2ff) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut genl_info))) {
        {
        }
        return ((1 as i32)).wrapping_neg();
    }
    na = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((7 as i32)) as isize));
    if !(na).is_null() {
        if ((nla_memcpy((((((&raw mut (DATARMNET9c9f014b92))) as *mut DATARMNET506d6d2edb)) as *mut core::ffi::c_void), ((na) as *const nlattr), (((76u64)) as i32))) > ((0 as i32))) {
            (DATARMNETecc0627c70).DATARMNET637025ccc1 = (DATARMNET9c9f014b92).DATARMNET637025ccc1;
            (DATARMNETecc0627c70).DATARMNET2f954f58f8 = ((hweight_long((((DATARMNET9c9f014b92).DATARMNET637025ccc1) as u64))) as u8);
            (DATARMNETecc0627c70).DATARMNETf510b48c29 = (((!((((DATARMNETecc0627c70).DATARMNET637025ccc1) as i32)))) as u8);
            (DATARMNETecc0627c70).DATARMNET85a9848b29 = (((DATARMNET9c9f014b92).DATARMNET85a9848b29) as u16);
            (DATARMNETecc0627c70).DATARMNETe306607c08 = (DATARMNET9c9f014b92).DATARMNETe306607c08;
            if ((((((DATARMNETecc0627c70).DATARMNET85a9848b29) as i32)) & ((2 as i32)))) != 0 {
                DATARMNET12565c8f98 = (((1 as i32)) as u32);
            }
            {
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
                    (*((((&raw mut (DATARMNET4793ed48af))) as *mut u64)).wrapping_offset((i) as isize)) = (((*((((&raw mut (DATARMNET9c9f014b92).DATARMNETef524c3133)) as *mut u32)).wrapping_offset((i) as isize))) as u64);
                    (*((((&raw mut (DATARMNET713717107f))) as *mut u64)).wrapping_offset((i) as isize)) = (((*((((&raw mut (DATARMNET9c9f014b92).DATARMNET6beee7b91c)) as *mut u32)).wrapping_offset((i) as isize))) as u64);
                    {
                    }
                }
            }
            DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (539 as i32));
        } else {
            {
            }
            DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (530 as i32));
            return (0 as i32);
        }
    } else {
        {
        }
        DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (530 as i32));
        return (0 as i32);
    }
    return (0 as i32);
}

// source line 175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETd81d2866ba(mut DATARMNETaafc1d9519: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut na: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut DATARMNET1317c6a4a2: DATARMNET837c876a22 = core::mem::zeroed::<DATARMNET837c876a22>();
    let mut rc: i32 = (0 as i32);
    {
    }
    if ((DATARMNET54338da2ff) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut genl_info))) {
        {
        }
        return ((1 as i32)).wrapping_neg();
    }
    na = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((4 as i32)) as isize));
    if !(na).is_null() {
        if ((nla_memcpy((((((&raw mut (DATARMNET1317c6a4a2))) as *mut DATARMNET837c876a22)) as *mut core::ffi::c_void), ((na) as *const nlattr), (((8u64)) as i32))) > ((0 as i32))) {
            {
            }
            rc = DATARMNETf85599b9d8((DATARMNET1317c6a4a2).DATARMNET8c11bd9466, (((DATARMNET1317c6a4a2).DATARMNET87636d0152) as u8));
            if ((rc) == ((1 as i32))) {
                DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (929 as i32));
                trace_rmnet_shs_wq_high((((9 as i32)) as u8), (((58 as i32)) as u8), (DATARMNET1317c6a4a2).DATARMNET8c11bd9466, (DATARMNET1317c6a4a2).DATARMNET87636d0152, (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            } else {
                DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (920 as i32));
                trace_rmnet_shs_wq_high((((9 as i32)) as u8), (((59 as i32)) as u8), (DATARMNET1317c6a4a2).DATARMNET8c11bd9466, (DATARMNET1317c6a4a2).DATARMNET87636d0152, (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                return (0 as i32);
            }
        } else {
            {
            }
            DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (920 as i32));
            return (0 as i32);
        }
    } else {
        {
        }
        DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (920 as i32));
        return (0 as i32);
    }
    return (0 as i32);
}

// source line 203
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET9bbfc822c2(mut DATARMNETaafc1d9519: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut na: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut DATARMNET8641231b50: DATARMNET1ac24ff95c = core::mem::zeroed::<DATARMNET1ac24ff95c>();
    let mut rc: i32 = (0 as i32);
    {
    }
    if ((DATARMNET54338da2ff) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut genl_info))) {
        {
        }
        return ((1 as i32)).wrapping_neg();
    }
    na = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((6 as i32)) as isize));
    if !(na).is_null() {
        if ((nla_memcpy((((((&raw mut (DATARMNET8641231b50))) as *mut DATARMNET1ac24ff95c)) as *mut core::ffi::c_void), ((na) as *const nlattr), (((8u64)) as i32))) > ((0 as i32))) {
            {
            }
            rc = DATARMNET1faf2b953f((DATARMNET8641231b50).DATARMNET8c11bd9466, (DATARMNET8641231b50).ack_thresh);
            if ((rc) == ((1 as i32))) {
                DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (931 as i32));
            } else {
                DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (930 as i32));
                return (0 as i32);
            }
        } else {
            {
            }
            DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (930 as i32));
            return (0 as i32);
        }
    } else {
        {
        }
        DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (930 as i32));
        return (0 as i32);
    }
    return (0 as i32);
}

// source line 225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET29175fb5fc(mut DATARMNETaafc1d9519: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    let mut na: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut DATARMNET7f0ce2d6ad: DATARMNET6c41b886b2 = core::mem::zeroed::<DATARMNET6c41b886b2>();
    let mut rc: i32 = (0 as i32);
    {
    }
    if ((DATARMNET54338da2ff) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut genl_info))) {
        {
        }
        return ((1 as i32)).wrapping_neg();
    }
    na = (*((*(DATARMNET54338da2ff)).attrs).wrapping_offset(((3 as i32)) as isize));
    if !(na).is_null() {
        if ((nla_memcpy((((((&raw mut (DATARMNET7f0ce2d6ad))) as *mut DATARMNET6c41b886b2)) as *mut core::ffi::c_void), ((na) as *const nlattr), (((12u64)) as i32))) > ((0 as i32))) {
            {
            }
            if (((((((DATARMNET7f0ce2d6ad).DATARMNET208ea67e1d) as i32)) >= ((8 as i32)))) || ((((((DATARMNET7f0ce2d6ad).DATARMNETc790ff30fc) as i32)) >= ((8 as i32))))) {
                { let __lp = ((((((&raw mut (DATARMNET930a441406))) as *mut u64)).wrapping_offset(((1 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (301 as i32));
                return ((1 as i32)).wrapping_neg();
            }
            if (((DATARMNET7f0ce2d6ad).DATARMNETa3f89581b5) == ((((6 as i32)) as u32))) {
                DATARMNET3874292c18 = (((DATARMNET7f0ce2d6ad).DATARMNET208ea67e1d) as u32);
                trace_rmnet_shs_wq_high((((9 as i32)) as u8), (((53 as i32)) as u8), (((DATARMNET7f0ce2d6ad).DATARMNETc790ff30fc) as u32), (((DATARMNET7f0ce2d6ad).DATARMNET208ea67e1d) as u32), (((DATARMNET7f0ce2d6ad).DATARMNET4da4612f1e) as u64), (((DATARMNET7f0ce2d6ad).DATARMNETa3f89581b5) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (300 as i32));
                return (0 as i32);
            }
            if (((DATARMNET7f0ce2d6ad).DATARMNETa3f89581b5) == ((((7 as i32)) as u32))) {
                DATARMNETbb1a9dff8b = (((DATARMNET7f0ce2d6ad).DATARMNET208ea67e1d) as u32);
                trace_rmnet_shs_wq_high((((9 as i32)) as u8), (((53 as i32)) as u8), (((DATARMNET7f0ce2d6ad).DATARMNETc790ff30fc) as u32), (((DATARMNET7f0ce2d6ad).DATARMNET208ea67e1d) as u32), (((DATARMNET7f0ce2d6ad).DATARMNET4da4612f1e) as u64), (((DATARMNET7f0ce2d6ad).DATARMNETa3f89581b5) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (300 as i32));
                return (0 as i32);
            }
            if (((DATARMNET7f0ce2d6ad).DATARMNETa3f89581b5) == ((((5 as i32)) as u32))) {
                { let __lp = ((((((&raw mut (DATARMNETb7ddf3c5dd))) as *mut u64)).wrapping_offset(((6 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                if (((!(((((((1 as i32)) << (((((DATARMNET7f0ce2d6ad).DATARMNET208ea67e1d) as i32)) as u32))) & ((((DATARMNETecc0627c70).DATARMNET637025ccc1) as i32)))) != 0))) || (((((((1 as i32)) << (((((DATARMNETecc0627c70).DATARMNET5c24e1df05) as i32)) as u32))) & ((((DATARMNETecc0627c70).DATARMNET637025ccc1) as i32)))) != 0)) {
                    DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (300 as i32));
                    return ((1 as i32)).wrapping_neg();
                }
                if ((((((((1 as i32)) << (((((DATARMNET7f0ce2d6ad).DATARMNET208ea67e1d) as i32)) as u32))) as u32)) & (DATARMNETf55430ea0a))) != 0 {
                    { let __lp = ((((((&raw mut (DATARMNETb7ddf3c5dd))) as *mut u64)).wrapping_offset(((18 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (301 as i32));
                    return ((1 as i32)).wrapping_neg();
                }
                (DATARMNETecc0627c70).DATARMNET5c24e1df05 = (((DATARMNET7f0ce2d6ad).DATARMNET208ea67e1d) as u8);
                rcu_read_lock();
                DATARMNET8f9da46b14();
                rcu_read_unlock();
                DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (300 as i32));
                return (0 as i32);
            }
            if (((DATARMNET7f0ce2d6ad).DATARMNETa3f89581b5) == ((((4 as i32)) as u32))) {
                { let __lp = ((((((&raw mut (DATARMNETb7ddf3c5dd))) as *mut u64)).wrapping_offset(((7 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                if (!(((((((1 as i32)) << (((((DATARMNET7f0ce2d6ad).DATARMNET208ea67e1d) as i32)) as u32))) & ((((DATARMNETecc0627c70).DATARMNETf510b48c29) as i32)))) != 0)) {
                    DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (300 as i32));
                    return ((1 as i32)).wrapping_neg();
                }
                if ((((((((1 as i32)) << (((((DATARMNET7f0ce2d6ad).DATARMNET208ea67e1d) as i32)) as u32))) as u32)) & (DATARMNETf55430ea0a))) != 0 {
                    { let __lp = ((((((&raw mut (DATARMNETb7ddf3c5dd))) as *mut u64)).wrapping_offset(((17 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (301 as i32));
                    return ((1 as i32)).wrapping_neg();
                }
                if (((((((DATARMNETecc0627c70).DATARMNET7d667e828e) as i32)) == ((((DATARMNET7f0ce2d6ad).DATARMNET208ea67e1d) as i32)))) && ((((((DATARMNETecc0627c70).DATARMNET5c24e1df05) as i32)) == ((((DATARMNET7f0ce2d6ad).DATARMNET208ea67e1d) as i32))))) {
                    DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (300 as i32));
                    return (0 as i32);
                }
                if ((((((((1 as i32)) << (((((DATARMNET7f0ce2d6ad).DATARMNET208ea67e1d) as i32)) as u32))) & ((((DATARMNETecc0627c70).DATARMNETf510b48c29) as i32)))) != 0) && (((((((1 as i32)) << (((((DATARMNETecc0627c70).DATARMNET7d667e828e) as i32)) as u32))) & ((((DATARMNETecc0627c70).DATARMNETf510b48c29) as i32)))) != 0)) {
                    { let __lp = ((((((&raw mut (DATARMNETb7ddf3c5dd))) as *mut u64)).wrapping_offset(((19 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
                (DATARMNETecc0627c70).DATARMNET5c24e1df05 = (((DATARMNET7f0ce2d6ad).DATARMNET208ea67e1d) as u8);
                rcu_read_lock();
                DATARMNET8f9da46b14();
                rcu_read_unlock();
                DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (300 as i32));
                return (0 as i32);
            }
            rc = DATARMNET5f72606f6f((DATARMNET7f0ce2d6ad).DATARMNETc790ff30fc, (DATARMNET7f0ce2d6ad).DATARMNET208ea67e1d, (DATARMNET7f0ce2d6ad).DATARMNET4da4612f1e, (DATARMNET7f0ce2d6ad).DATARMNETa3f89581b5);
            if ((rc) == ((1 as i32))) {
                DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (727 as i32));
                trace_rmnet_shs_wq_high((((9 as i32)) as u8), (((53 as i32)) as u8), (((DATARMNET7f0ce2d6ad).DATARMNETc790ff30fc) as u32), (((DATARMNET7f0ce2d6ad).DATARMNET208ea67e1d) as u32), (((DATARMNET7f0ce2d6ad).DATARMNET4da4612f1e) as u64), (((DATARMNET7f0ce2d6ad).DATARMNETa3f89581b5) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            } else {
                DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (720 as i32));
                trace_rmnet_shs_wq_high((((9 as i32)) as u8), (((54 as i32)) as u8), (((DATARMNET7f0ce2d6ad).DATARMNETc790ff30fc) as u32), (((DATARMNET7f0ce2d6ad).DATARMNET208ea67e1d) as u32), (((DATARMNET7f0ce2d6ad).DATARMNET4da4612f1e) as u64), (((DATARMNET7f0ce2d6ad).DATARMNETa3f89581b5) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                return (0 as i32);
            }
        } else {
            {
            }
            DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (720 as i32));
            return (0 as i32);
        }
    } else {
        {
        }
        DATARMNET5d4ca1da1c(DATARMNET54338da2ff, (720 as i32));
        return (0 as i32);
    }
    return (0 as i32);
}

// source line 301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETc850634243(mut DATARMNETaafc1d9519: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    {
    }
    if (!((DATARMNETc252c204a8) != 0)) {
        DATARMNETc252c204a8 = (1 as i32);
    }
    trace_rmnet_shs_wq_high((((9 as i32)) as u8), (((55 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((DATARMNET54338da2ff) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut genl_info))) {
        {
        }
        return ((1 as i32)).wrapping_neg();
    }
    DATARMNETb01cbc5ec9 = genl_info_net(((DATARMNET54338da2ff) as *const genl_info));
    DATARMNET373156e169 = (*(DATARMNET54338da2ff)).snd_portid;
    {
    }
    return (0 as i32);
}

// source line 312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET8d0d510d45(mut DATARMNETaf3d356342: u32, mut DATARMNET60b6e12cfd: *mut DATARMNET177911299b) {
    let mut DATARMNET7baa284dc5: DATARMNETe5f1cf1a69 = core::mem::zeroed::<DATARMNETe5f1cf1a69>();
    let mut time: timespec64 = core::mem::zeroed::<timespec64>();
    if ((DATARMNET60b6e12cfd) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET177911299b))) {
        {
        }
        return;
    }
    memset(((DATARMNET60b6e12cfd) as *mut core::ffi::c_void), (0 as i32), (120u64));
    memset((((((&raw mut (DATARMNET7baa284dc5))) as *mut DATARMNETe5f1cf1a69)) as *mut core::ffi::c_void), (0 as i32), (8u64));
    ktime_get_real_ts64((((&raw mut (time))) as *mut timespec64));
    (*(DATARMNET60b6e12cfd)).timestamp = (((((((time).tv_sec).wrapping_mul((((1000000000 as i32)) as i64)))).wrapping_add((time).tv_nsec))) as u64);
    (DATARMNET7baa284dc5).DATARMNETaf3d356342 = DATARMNETaf3d356342;
    (DATARMNET7baa284dc5).DATARMNET43a8300dfd = (((1 as i32)) as u8);
    memcpy((((((&raw mut ((*((((&raw mut (*(DATARMNET60b6e12cfd)).list)) as *mut DATARMNET4a3b3209dd)).wrapping_offset(((0 as i32)) as isize))).DATARMNETdf2dbc641f)) as *mut [u8; 98])) as *mut core::ffi::c_void), (((((&raw mut (DATARMNET7baa284dc5))) as *mut DATARMNETe5f1cf1a69)) as *const core::ffi::c_void), (8u64));
    ((*((((&raw mut (*(DATARMNET60b6e12cfd)).list)) as *mut DATARMNET4a3b3209dd)).wrapping_offset(((0 as i32)) as isize))).msg_type = (((1 as i32)) as u16);
    (*(DATARMNET60b6e12cfd)).valid = (((1 as i32)) as u8);
    (*(DATARMNET60b6e12cfd)).list_len = (((1 as i32)) as u16);
}

// source line 326
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET88ef60041c(mut seq: u8, mut DATARMNET60b6e12cfd: *mut DATARMNET177911299b) {
    let mut DATARMNET28ce320ddf: DATARMNET1564093dbc = core::mem::zeroed::<DATARMNET1564093dbc>();
    if ((DATARMNET60b6e12cfd) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET177911299b))) {
        {
        }
        return;
    }
    memset(((DATARMNET60b6e12cfd) as *mut core::ffi::c_void), (0 as i32), (120u64));
    memset((((((&raw mut (DATARMNET28ce320ddf))) as *mut DATARMNET1564093dbc)) as *mut core::ffi::c_void), (0 as i32), (1u64));
    memcpy((((((&raw mut ((*((((&raw mut (*(DATARMNET60b6e12cfd)).list)) as *mut DATARMNET4a3b3209dd)).wrapping_offset(((0 as i32)) as isize))).DATARMNETdf2dbc641f)) as *mut [u8; 98])) as *mut core::ffi::c_void), (((((&raw mut (DATARMNET28ce320ddf))) as *mut DATARMNET1564093dbc)) as *const core::ffi::c_void), (1u64));
    ((*((((&raw mut (*(DATARMNET60b6e12cfd)).list)) as *mut DATARMNET4a3b3209dd)).wrapping_offset(((0 as i32)) as isize))).msg_type = (((3 as i32)) as u16);
    (*(DATARMNET60b6e12cfd)).valid = (((1 as i32)) as u8);
    (*(DATARMNET60b6e12cfd)).list_len = (((1 as i32)) as u16);
}

// source line 336
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET1d4b1eff85(mut DATARMNET60b6e12cfd: *mut DATARMNET177911299b, mut DATARMNET907a90c6af: u8, mut DATARMNET9a4544e068: u8) {
    let mut DATARMNETc909849dcb: DATARMNET80e227e008 = core::mem::zeroed::<DATARMNET80e227e008>();
    let mut time: timespec64 = core::mem::zeroed::<timespec64>();
    if ((DATARMNET60b6e12cfd) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET177911299b))) {
        {
        }
        return;
    }
    memset(((DATARMNET60b6e12cfd) as *mut core::ffi::c_void), (0 as i32), (120u64));
    memset((((((&raw mut (DATARMNETc909849dcb))) as *mut DATARMNET80e227e008)) as *mut core::ffi::c_void), (0 as i32), (2u64));
    ktime_get_real_ts64((((&raw mut (time))) as *mut timespec64));
    (*(DATARMNET60b6e12cfd)).timestamp = (((((((time).tv_sec).wrapping_mul((((1000000000 as i32)) as i64)))).wrapping_add((time).tv_nsec))) as u64);
    (DATARMNETc909849dcb).DATARMNET035f475d5c = DATARMNET907a90c6af;
    (DATARMNETc909849dcb).DATARMNETcfb5dc7296 = DATARMNET9a4544e068;
    memcpy((((((&raw mut ((*((((&raw mut (*(DATARMNET60b6e12cfd)).list)) as *mut DATARMNET4a3b3209dd)).wrapping_offset(((0 as i32)) as isize))).DATARMNETdf2dbc641f)) as *mut [u8; 98])) as *mut core::ffi::c_void), (((((&raw mut (DATARMNETc909849dcb))) as *mut DATARMNET80e227e008)) as *const core::ffi::c_void), (2u64));
    ((*((((&raw mut (*(DATARMNET60b6e12cfd)).list)) as *mut DATARMNET4a3b3209dd)).wrapping_offset(((0 as i32)) as isize))).msg_type = (((2 as i32)) as u16);
    (*(DATARMNET60b6e12cfd)).valid = (((1 as i32)) as u8);
    (*(DATARMNET60b6e12cfd)).list_len = (((1 as i32)) as u16);
}

// source line 350
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETb5d58adbe7(mut msg_ptr: *mut DATARMNET177911299b) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msg_head: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rc: i32 = 0 as i32;
    '__lbl_DATARMNETbf4095f79e: {
        if ((DATARMNET77097baa98) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut net))) {
            {
            }
            return ((1 as i32)).wrapping_neg();
        }
        skb = genlmsg_new((3776 as u64), (2080 as u32));
        if ((skb) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff))) {
            break '__lbl_DATARMNETbf4095f79e;
        }
        msg_head = genlmsg_put(skb, (0 as u32), { let __old = DATARMNETf1e47cb243; let __nv = (__old).wrapping_add(1); DATARMNETf1e47cb243 = __nv; __old }, (((((&raw mut (rmnet_shs_genl_msg_family))) as *mut genl_family)) as *const genl_family), (0 as i32), (((1 as i32)) as u8));
        if ((msg_head) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            rc = ((12 as i32)).wrapping_neg();
            {
            }
            kfree(((skb) as *const core::ffi::c_void));
            break '__lbl_DATARMNETbf4095f79e;
        }
        rc = nla_put(skb, (2 as i32), (((120u64)) as i32), ((msg_ptr) as *const core::ffi::c_void));
        if ((rc) != ((0 as i32))) {
            {
            }
            kfree(((skb) as *const core::ffi::c_void));
            break '__lbl_DATARMNETbf4095f79e;
        }
        genlmsg_end(skb, msg_head);
        rc = genlmsg_unicast(DATARMNET77097baa98, skb, DATARMNET990a29d492);
        if ((rc) != ((0 as i32))) {
            break '__lbl_DATARMNETbf4095f79e;
        }
        {
        }
        return (0 as i32);
    } // label: DATARMNETbf4095f79e
    {
    }
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 369
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETd65d1351b9(mut DATARMNETaafc1d9519: *mut sk_buff, mut DATARMNET54338da2ff: *mut genl_info) -> i32 {
    {
    }
    if (!((DATARMNETc252c204a8) != 0)) {
        {
        }
        return ((1 as i32)).wrapping_neg();
    }
    if ((DATARMNET54338da2ff) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut genl_info))) {
        {
        }
        return ((1 as i32)).wrapping_neg();
    }
    DATARMNET77097baa98 = genl_info_net(((DATARMNET54338da2ff) as *const genl_info));
    DATARMNET990a29d492 = (*(DATARMNET54338da2ff)).snd_portid;
    {
    }
    return (0 as i32);
}

// source line 379
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET0dbc627e8f() -> i32 {
    let mut ret: i32 = 0 as i32;
    DATARMNETc252c204a8 = (0 as i32);
    ret = genl_register_family((((&raw mut (DATARMNETecc643c219))) as *mut genl_family));
    if ((ret) != ((0 as i32))) {
        {
        }
        genl_unregister_family((((((&raw mut (DATARMNETecc643c219))) as *mut genl_family)) as *const genl_family));
        return ((1 as i32)).wrapping_neg();
    }
    {
    }
    ret = genl_register_family((((&raw mut (rmnet_shs_genl_msg_family))) as *mut genl_family));
    if ((ret) != ((0 as i32))) {
        {
        }
        genl_unregister_family((((((&raw mut (rmnet_shs_genl_msg_family))) as *mut genl_family)) as *const genl_family));
    } else {
        {
        }
    }
    return (0 as i32);
}

// source line 391
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETeabd69d1ab() -> i32 {
    let mut ret: i32 = 0 as i32;
    DATARMNET5945236cd3((42 as i32));
    ret = genl_unregister_family((((((&raw mut (DATARMNETecc643c219))) as *mut genl_family)) as *const genl_family));
    if ((ret) != ((0 as i32))) {
        {
        }
    }
    DATARMNETc252c204a8 = (0 as i32);
    ret = genl_unregister_family((((((&raw mut (rmnet_shs_genl_msg_family))) as *mut genl_family)) as *const genl_family));
    if ((ret) != ((0 as i32))) {
        {
        }
    }
    return (0 as i32);
}

