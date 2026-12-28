// ===========================================================================
// LAYER 1: Module Core Logic — genl
// Source: qcom/opensource/wlan/platform/icnss2/genl.c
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
    pub static mut icnss_genl_msg_policy: [nla_policy; 8] = unsafe { { let mut __init: [nla_policy; 8] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init[2].r#type = (((10 as i32)) as u8);
__init[2].len = (((16 as i32)) as u16);
__init[3].r#type = (((3 as i32)) as u8);
__init[4].r#type = (((3 as i32)) as u8);
__init[5].r#type = (((1 as i32)) as u8);
__init[6].r#type = (((3 as i32)) as u8);
__init[7].r#type = (((11 as i32)) as u8);
__init[7].len = (((15360 as i32)) as u16);
__init } };
    pub static mut icnss_genl_ops: [genl_ops; 1] = unsafe { { let mut __init: [genl_ops; 1] = core::mem::zeroed();
__init[0].cmd = (((1 as i32)) as u8);
__init[0].doit = Some(icnss_genl_process_msg);
__init } };
    pub static mut icnss_genl_mcast_grp: [genl_multicast_group; 1] = unsafe { { let mut __init: [genl_multicast_group; 1] = core::mem::zeroed();
__init[0].name[0] = 99u8;
__init[0].name[1] = 110u8;
__init[0].name[2] = 115u8;
__init[0].name[3] = 115u8;
__init[0].name[4] = 45u8;
__init[0].name[5] = 103u8;
__init[0].name[6] = 101u8;
__init[0].name[7] = 110u8;
__init[0].name[8] = 108u8;
__init[0].name[9] = 45u8;
__init[0].name[10] = 103u8;
__init[0].name[11] = 114u8;
__init[0].name[12] = 112u8;
__init } };
    pub static mut icnss_genl_family: genl_family = unsafe { { let mut __init: genl_family = core::mem::zeroed();
__init.id = (0 as i32);
__init.hdrsize = (0 as u32);
__init.name[0] = 99u8;
__init.name[1] = 110u8;
__init.name[2] = 115u8;
__init.name[3] = 115u8;
__init.name[4] = 45u8;
__init.name[5] = 103u8;
__init.name[6] = 101u8;
__init.name[7] = 110u8;
__init.name[8] = 108u8;
__init.version = (((1 as i32)) as u32);
__init.maxattr = (((7 as i32)) as u32);
__init.policy = (((((&raw mut (icnss_genl_msg_policy))) as *mut nla_policy)) as *const nla_policy);
__init.module = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((((&raw mut (icnss_genl_ops))) as *mut genl_ops)) as *const genl_ops);
__init.n_ops = (((1 as u64)) as u8);
__init.mcgrps = (((((&raw mut (icnss_genl_mcast_grp))) as *mut genl_multicast_group)) as *const genl_multicast_group);
__init.n_mcgrps = (((1 as u64)) as u8);
__init } };
}
use __globals::icnss_genl_msg_policy;
use __globals::icnss_genl_ops;
use __globals::icnss_genl_mcast_grp;
use __globals::icnss_genl_family;

// source line 57
unsafe extern "C" fn icnss_genl_process_msg(mut skb: *mut sk_buff, mut info: *mut genl_info) -> i32 {
    return (0 as i32);
}

// source line 89
unsafe extern "C" fn icnss_genl_send_data(mut r#type: u8, mut file_name: *mut u8, mut total_size: u32, mut seg_id: u32, mut end: u8, mut data_len: u32, mut msg_buff: *mut u8) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msg_header: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ret: i32 = 0 as i32;
    let mut filename: [u8; 17] = core::mem::zeroed::<[u8; 17]>();
    '__lbl_fail: {
        skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        msg_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        ret = (0 as i32);
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"cnss_genl: type: %u, file_name %s, total_size: %x, seg_id %u, end %u, data_len %u\n\0".as_ptr()) as *const u8), ((r#type) as i32), file_name, total_size, seg_id, ((end) as i32), data_len);
        }
        if (!(!(file_name).is_null())) {
            sized_strscpy((((&raw mut (filename))) as *mut u8), ((b"default\0".as_ptr()) as *const u8), (17 as u64));
        } else {
            sized_strscpy((((&raw mut (filename))) as *mut u8), ((file_name) as *const u8), (17 as u64));
        }
        skb = genlmsg_new((((((((((((((((((((16 as u64)) as i32)).wrapping_add(nla_total_size((((1u64)) as i32))))).wrapping_add(nla_total_size(((((strlen((((((&raw mut (filename))) as *mut u8)) as *const u8))).wrapping_add((((1 as i32)) as u64)))) as i32))))).wrapping_add(nla_total_size((((4u64)) as i32))))).wrapping_add(nla_total_size((((4u64)) as i32))))).wrapping_add(nla_total_size((((1u64)) as i32))))).wrapping_add(nla_total_size((((4u64)) as i32))))).wrapping_add(nla_total_size(((data_len) as i32))))) as u64), (3264 as u32));
        if (!(!(skb).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        msg_header = genlmsg_put(skb, (0 as u32), (0 as u32), (((((&raw mut (icnss_genl_family))) as *mut genl_family)) as *const genl_family), (0 as i32), (((1 as i32)) as u8));
        if (!(!(msg_header).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        ret = nla_put_u8(skb, (1 as i32), r#type);
        if ((ret) < ((0 as i32))) {
            break '__lbl_fail;
        }
        ret = nla_put_string(skb, (2 as i32), (((((&raw mut (filename))) as *mut u8)) as *const u8));
        if ((ret) < ((0 as i32))) {
            break '__lbl_fail;
        }
        ret = nla_put_u32(skb, (3 as i32), total_size);
        if ((ret) < ((0 as i32))) {
            break '__lbl_fail;
        }
        ret = nla_put_u32(skb, (4 as i32), seg_id);
        if ((ret) < ((0 as i32))) {
            break '__lbl_fail;
        }
        ret = nla_put_u8(skb, (5 as i32), end);
        if ((ret) < ((0 as i32))) {
            break '__lbl_fail;
        }
        ret = nla_put_u32(skb, (6 as i32), data_len);
        if ((ret) < ((0 as i32))) {
            break '__lbl_fail;
        }
        ret = nla_put(skb, (7 as i32), ((data_len) as i32), ((msg_buff) as *const core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            break '__lbl_fail;
        }
        genlmsg_end(skb, msg_header);
        ret = genlmsg_multicast((((((&raw mut (icnss_genl_family))) as *mut genl_family)) as *const genl_family), skb, (0 as u32), (0 as u32), (3264 as u32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"%scnss_genl: Fail to send genl msg: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%scnss_genl: Fail to send genl msg: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
        }
        return ret;
    } // label: fail
    {
        { {
}
_printk(((b"%scnss_genl: Fail to generate genl msg: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
        ipc_log_string(icnss_ipc_log_context, ((b"%scnss_genl: Fail to generate genl msg: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
    }
    if !(skb).is_null() {
        nlmsg_free(skb);
    }
    return ret;
    0 as i32
}

// source line 159
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_genl_send_msg(mut buff: *mut core::ffi::c_void, mut r#type: u8, mut file_name: *mut u8, mut total_size: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut msg_buff: *mut u8 = ((buff) as *mut u8);
    let mut remaining: u32 = total_size;
    let mut seg_id: u32 = (0 as u32);
    let mut data_len: u32 = (0 as u32);
    let mut end: u8 = (0 as u8);
    let mut retry: u8 = 0 as u8;
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"cnss_genl: type: %u, total_size: %x\n\0".as_ptr()) as *const u8), ((r#type) as i32), total_size);
    }
    '__kf_loop_1: while (remaining) != 0 {
        if ((remaining) > ((((15360 as i32)) as u32))) {
            data_len = (((15360 as i32)) as u32);
        } else {
            data_len = remaining;
            end = (((1 as i32)) as u8);
        }
        {
            retry = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old }; }
                if !(((((retry) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
                ret = icnss_genl_send_data(r#type, file_name, total_size, seg_id, end, data_len, msg_buff);
                if ((ret) >= ((0 as i32))) {
                    break '__kf_loop_2;
                }
                msleep((((100 as i32)) as u32));
            }
        }
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%scnss_genl: fail to send genl data, ret %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%scnss_genl: fail to send genl data, ret %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            return ret;
        }
        { let __old = remaining; let __nv = __old.wrapping_sub(data_len); remaining = __nv; __nv };
        { let __old = msg_buff; let __nv = __old.wrapping_offset((data_len) as isize); msg_buff = __nv; __nv };
        { let __old = seg_id; let __nv = (__old).wrapping_add(1); seg_id = __nv; __old };
    }
    return ret;
}

// source line 201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_genl_init() -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = genl_register_family((((&raw mut (icnss_genl_family))) as *mut genl_family));
    if ((ret) != ((0 as i32))) {
        { {
}
_printk(((b"%scnss_genl: genl_register_family fail: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
        ipc_log_string(icnss_ipc_log_context, ((b"%scnss_genl: genl_register_family fail: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
    }
    return ret;
}

// source line 212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_genl_exit() {
    genl_unregister_family((((((&raw mut (icnss_genl_family))) as *mut genl_family)) as *const genl_family));
}

