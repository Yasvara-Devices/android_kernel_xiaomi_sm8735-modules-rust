// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_aps_genl
// Source: qcom/opensource/datarmnet-ext/aps/rmnet_aps_genl.c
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
    pub static mut DATARMNET157d4c7a8a: [nla_policy; 8] = unsafe { { let mut __init: [nla_policy; 8] = core::mem::zeroed();
__init[1].r#type = (((11 as i32)) as u8);
__init[1].validation_type = (((1 as i32)) as u8);
__init[1].min = (((20u64)) as i16);
__init[1].max = (((20u64)) as i16);
__init[2].r#type = (((11 as i32)) as u8);
__init[2].validation_type = (((1 as i32)) as u8);
__init[2].min = (((12u64)) as i16);
__init[2].max = (((12u64)) as i16);
__init[3].r#type = (((11 as i32)) as u8);
__init[3].validation_type = (((1 as i32)) as u8);
__init[3].min = (((56u64)) as i16);
__init[3].max = (((56u64)) as i16);
__init[4].r#type = (((11 as i32)) as u8);
__init[4].validation_type = (((1 as i32)) as u8);
__init[4].min = (((32u64)) as i16);
__init[4].max = (((32u64)) as i16);
__init[5].r#type = (((11 as i32)) as u8);
__init[5].validation_type = (((1 as i32)) as u8);
__init[5].min = (((128u64)) as i16);
__init[5].max = (((128u64)) as i16);
__init[6].r#type = (((11 as i32)) as u8);
__init[6].validation_type = (((1 as i32)) as u8);
__init[6].min = (((12u64)) as i16);
__init[6].max = (((12u64)) as i16);
__init[7].r#type = (((11 as i32)) as u8);
__init[7].validation_type = (((1 as i32)) as u8);
__init[7].min = (((36u64)) as i16);
__init[7].max = (((36u64)) as i16);
__init } };
    pub static DATARMNET27a52625e4: [genl_ops; 4] = unsafe { { let mut __init: [genl_ops; 4] = core::mem::zeroed();
__init[0].cmd = (((1 as i32)) as u8);
__init[0].doit = Some(DATARMNET37a9efbbcb);
__init[0].dumpit = (Option::<unsafe extern "C" fn(*mut sk_buff, *mut netlink_callback) -> i32>::None);
__init[0].flags = (0 as u8);
__init[1].cmd = (((2 as i32)) as u8);
__init[1].doit = Some(DATARMNET1998d09852);
__init[1].dumpit = (Option::<unsafe extern "C" fn(*mut sk_buff, *mut netlink_callback) -> i32>::None);
__init[1].flags = (0 as u8);
__init[2].cmd = (((3 as i32)) as u8);
__init[2].doit = Some(DATARMNETae6b282c61);
__init[2].dumpit = (Option::<unsafe extern "C" fn(*mut sk_buff, *mut netlink_callback) -> i32>::None);
__init[2].flags = (0 as u8);
__init[3].cmd = (((4 as i32)) as u8);
__init[3].doit = Some(DATARMNET568dffe281);
__init[3].dumpit = (Option::<unsafe extern "C" fn(*mut sk_buff, *mut netlink_callback) -> i32>::None);
__init[3].flags = (0 as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNETcdba30eca9: genl_family = unsafe { { let mut __init: genl_family = core::mem::zeroed();
__init.hdrsize = (0 as u32);
__init.name[0] = 82u8;
__init.name[1] = 77u8;
__init.name[2] = 78u8;
__init.name[3] = 69u8;
__init.name[4] = 84u8;
__init.name[5] = 95u8;
__init.name[6] = 65u8;
__init.name[7] = 80u8;
__init.name[8] = 83u8;
__init.version = (((1 as i32)) as u32);
__init.maxattr = (((7 as i32)) as u32);
__init.policy = (((((&raw mut (DATARMNET157d4c7a8a))) as *mut nla_policy)) as *const nla_policy);
__init.ops = (((&raw const (DATARMNET27a52625e4))) as *const genl_ops);
__init.n_ops = (((4 as u64)) as u8);
__init } };
}
use __globals::DATARMNET157d4c7a8a;
use __globals::DATARMNET27a52625e4;
pub use __globals::DATARMNETcdba30eca9;

// source line 37
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETcfa8d492f8() -> i32 {
    return genl_register_family((((&raw mut (DATARMNETcdba30eca9))) as *mut genl_family));
}

// source line 38
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETca7606cfd1() {
    genl_unregister_family((((((&raw mut (DATARMNETcdba30eca9))) as *mut genl_family)) as *const genl_family));
}

