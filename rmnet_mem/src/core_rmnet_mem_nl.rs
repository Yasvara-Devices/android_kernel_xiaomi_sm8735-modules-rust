// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_mem_nl
// Source: qcom/opensource/datarmnet-ext/mem/rmnet_mem_nl.c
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
    #[unsafe(no_mangle)]
    pub static mut rmnet_shs_genl_seqnum: u32 = 0 as u32;
    pub static mut rmnet_mem_nl_policy: [nla_policy; 5] = unsafe { { let mut __init: [nla_policy; 5] = core::mem::zeroed();
__init[1].r#type = (((11 as i32)) as u8);
__init[1].validation_type = (((1 as i32)) as u8);
__init[1].min = (((8u64)) as i16);
__init[1].max = (((8u64)) as i16);
__init[2].r#type = (((11 as i32)) as u8);
__init[2].validation_type = (((1 as i32)) as u8);
__init[2].min = (((20u64)) as i16);
__init[2].max = (((20u64)) as i16);
__init[4].r#type = (((11 as i32)) as u8);
__init[4].validation_type = (((1 as i32)) as u8);
__init[4].min = (((4u64)) as i16);
__init[4].max = (((4u64)) as i16);
__init } };
    pub static rmnet_mem_nl_ops: [genl_ops; 4] = unsafe { { let mut __init: [genl_ops; 4] = core::mem::zeroed();
__init[0].cmd = (((1 as i32)) as u8);
__init[0].doit = Some(rmnet_mem_nl_cmd_update_mode);
__init[1].cmd = (((2 as i32)) as u8);
__init[1].doit = Some(rmnet_mem_nl_cmd_update_pool_size);
__init[2].cmd = (((3 as i32)) as u8);
__init[2].doit = Some(rmnet_mem_nl_cmd_peak_pool_size);
__init[3].cmd = (((4 as i32)) as u8);
__init[3].doit = Some(rmnet_mem_nl_cmd_set_lowmem_mode);
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..ro_after_init")]
    #[used(compiler)]
    pub static mut rmnet_aps_nl_family: genl_family = unsafe { { let mut __init: genl_family = core::mem::zeroed();
__init.hdrsize = (0 as u32);
__init.name[0] = 82u8;
__init.name[1] = 77u8;
__init.name[2] = 78u8;
__init.name[3] = 69u8;
__init.name[4] = 84u8;
__init.name[5] = 95u8;
__init.name[6] = 77u8;
__init.name[7] = 69u8;
__init.name[8] = 77u8;
__init.version = (((1 as i32)) as u32);
__init.maxattr = (((4 as i32)) as u32);
__init.policy = (((((&raw mut (rmnet_mem_nl_policy))) as *mut nla_policy)) as *const nla_policy);
__init.ops = (((&raw const (rmnet_mem_nl_ops))) as *const genl_ops);
__init.n_ops = (((4 as u64)) as u8);
__init } };
}
pub use __globals::rmnet_shs_genl_seqnum;
use __globals::rmnet_mem_nl_policy;
use __globals::rmnet_mem_nl_ops;
pub use __globals::rmnet_aps_nl_family;

// source line 66
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_mem_genl_send_int_to_userspace_no_info(mut val: i32, mut info: *mut genl_info) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msg_head: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rc: i32 = 0 as i32;
    '__lbl_out: {
        skb = genlmsg_new((3776 as u64), (2080 as u32));
        if ((skb) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff))) {
            break '__lbl_out;
        }
        msg_head = genlmsg_put(skb, (0 as u32), (0 as u32), (((((&raw mut (rmnet_aps_nl_family))) as *mut genl_family)) as *const genl_family), (0 as i32), (((1 as i32)) as u8));
        if ((msg_head) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            rc = ((12 as i32)).wrapping_neg();
            {
            }
            kfree(((skb) as *const core::ffi::c_void));
            break '__lbl_out;
        }
        rc = nla_put_u32(skb, (3 as i32), ((val) as u32));
        if ((rc) != ((0 as i32))) {
            {
            }
            kfree(((skb) as *const core::ffi::c_void));
            break '__lbl_out;
        }
        genlmsg_end(skb, msg_head);
        rc = genlmsg_reply(skb, info);
        if ((rc) != ((0 as i32))) {
            break '__lbl_out;
        }
        {
        }
        return (0 as i32);
    } // label: out
    {
    }
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_mem_nl_register() -> i32 {
    return genl_register_family((((&raw mut (rmnet_aps_nl_family))) as *mut genl_family));
}

// source line 109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_mem_nl_unregister() {
    genl_unregister_family((((((&raw mut (rmnet_aps_nl_family))) as *mut genl_family)) as *const genl_family));
}

