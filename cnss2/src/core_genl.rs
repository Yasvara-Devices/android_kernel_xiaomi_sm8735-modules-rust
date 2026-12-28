// ===========================================================================
// LAYER 1: Module Core Logic — genl
// Source: qcom/opensource/wlan/platform/cnss2/genl.c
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
    pub static mut cnss_genl_msg_policy: [nla_policy; 10] = unsafe { { let mut __init: [nla_policy; 10] = core::mem::zeroed();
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
    pub static mut cnss_genl_xdump_policy: [nla_policy; 7] = unsafe { { let mut __init: [nla_policy; 7] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init[2].r#type = (((14 as i32)) as u8);
__init[3].r#type = (((3 as i32)) as u8);
__init[4].r#type = (((3 as i32)) as u8);
__init[5].r#type = (((6 as i32)) as u8);
__init[6].r#type = (((6 as i32)) as u8);
__init } };
    pub static mut cnss_genl_ops: [genl_ops; 2] = unsafe { { let mut __init: [genl_ops; 2] = core::mem::zeroed();
__init[0].cmd = (((1 as i32)) as u8);
__init[0].doit = Some(cnss_genl_process_msg);
__init[0].policy = (((((&raw mut (cnss_genl_msg_policy))) as *mut nla_policy)) as *const nla_policy);
__init[0].maxattr = (((9 as i32)) as u32);
__init[1].cmd = (((2 as i32)) as u8);
__init[1].doit = Some(cnss_genl_process_xdump);
__init[1].policy = (((((&raw mut (cnss_genl_xdump_policy))) as *mut nla_policy)) as *const nla_policy);
__init[1].maxattr = (((6 as i32)) as u32);
__init } };
    pub static mut cnss_genl_mcast_grp: [genl_multicast_group; 1] = unsafe { { let mut __init: [genl_multicast_group; 1] = core::mem::zeroed();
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
    pub static mut cnss_genl_family: genl_family = unsafe { { let mut __init: genl_family = core::mem::zeroed();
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
__init.module = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((((&raw mut (cnss_genl_ops))) as *mut genl_ops)) as *const genl_ops);
__init.n_ops = (((2 as u64)) as u8);
__init.mcgrps = (((((&raw mut (cnss_genl_mcast_grp))) as *mut genl_multicast_group)) as *const genl_multicast_group);
__init.n_mcgrps = (((1 as u64)) as u8);
__init } };
}
use __globals::cnss_genl_msg_policy;
use __globals::cnss_genl_xdump_policy;
use __globals::cnss_genl_ops;
use __globals::cnss_genl_mcast_grp;
use __globals::cnss_genl_family;

// source line 41
unsafe extern "C" fn cnss_genl_process_msg(mut skb: *mut sk_buff, mut info: *mut genl_info) -> i32 {
    return (0 as i32);
}

// source line 53
unsafe extern "C" fn cnss_genl_xdump_bt_arrival_hdl(mut plat_priv: *mut cnss_plat_data, mut attrs: *mut *mut nlattr) {
    let mut bt_cap: *mut cnss_xdump_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_xdump_cap);
    bt_cap = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cnss_xdump_cap);
    if (!(!(bt_cap).is_null())) {
        cnss_genl_send_xdump_wlan_arrival((0 as u8), (0 as u8), (0 as u32), (0 as u32));
        return;
    }
    cnss_xdump_cap::__bf_set_indicated(((bt_cap) as *mut cnss_xdump_cap), (((1 as i32)) as u8));
    cnss_xdump_cap::__bf_set_wl_over_bt(((bt_cap) as *mut cnss_xdump_cap), ((nla_get_flag((((*(attrs).wrapping_offset(((5 as i32)) as isize))) as *const nlattr))) as u8));
    cnss_xdump_cap::__bf_set_bt_over_wl(((bt_cap) as *mut cnss_xdump_cap), ((nla_get_flag((((*(attrs).wrapping_offset(((6 as i32)) as isize))) as *const nlattr))) as u8));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_genl_xdump_bt_arrival_hdl\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Received XDUMP_SUBCMD_BT_ARRIVAL: wl_over_bt: %d, bt_over_wl %d\n\0".as_ptr()) as *mut u8), ((cnss_xdump_cap::__bf_get_wl_over_bt(((bt_cap) as *const cnss_xdump_cap))) as i32), ((cnss_xdump_cap::__bf_get_bt_over_wl(((bt_cap) as *const cnss_xdump_cap))) as i32));
    cnss_driver_event_post(plat_priv, (((23 as i32)) as u32), (0 as u32), ((bt_cap) as *mut core::ffi::c_void));
}

// source line 84
unsafe extern "C" fn cnss_genl_xdump_bt_over_wl_req_hdl(mut plat_priv: *mut cnss_plat_data, mut attrs: *mut *mut nlattr) {
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_genl_xdump_bt_over_wl_req_hdl\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Received XDUMP_SUBCMD_BT_OVER_WL_REQ\n\0".as_ptr()) as *mut u8));
    cnss_driver_event_post(plat_priv, (((24 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 102
unsafe extern "C" fn cnss_genl_xdump_wl_over_bt_resp_hdl(mut plat_priv: *mut cnss_plat_data, mut attrs: *mut *mut nlattr) {
    let mut result: i32 = nla_get_s32((((*(attrs).wrapping_offset(((2 as i32)) as isize))) as *const nlattr));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_genl_xdump_wl_over_bt_resp_hdl\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Received XDUMP_SUBCMD_WL_OVER_BT_RESP: result %d\n\0".as_ptr()) as *mut u8), result);
    cnss_xdump_wl_over_bt_complete(plat_priv, result);
}

// source line 120
unsafe extern "C" fn cnss_genl_process_xdump(mut skb: *mut sk_buff, mut info: *mut genl_info) -> i32 {
    let mut subcmd: u8 = 0 as u8;
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut attrs: *mut *mut nlattr = (*(info)).attrs;
    plat_priv = cnss_get_first_plat_priv();
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_genl_process_xdump\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"cnss not ready\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    if (!(!((*(attrs).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_genl_process_xdump\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"No CNSS_GENL_ATTR_XDUMP_SUBCMD\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    subcmd = nla_get_u8((((*(attrs).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
    match ((((subcmd) as i32)) as i128) {
        1 => '__kf_sw_1: {
            cnss_genl_xdump_bt_arrival_hdl(plat_priv, attrs);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            cnss_genl_xdump_bt_over_wl_req_hdl(plat_priv, attrs);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            cnss_genl_xdump_wl_over_bt_resp_hdl(plat_priv, attrs);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_genl_process_xdump\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unrecognized subcmd: %d\n\0".as_ptr()) as *mut u8), ((subcmd) as i32));
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_genl_send_xdump_wlan_arrival(mut wlan_dump_over_bt: u8, mut bt_dump_over_wlan: u8, mut sram_start: u32, mut sram_size: u32) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msg_header: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ret: i32 = 0 as i32;
    let mut subcmd: u8 = 0 as u8;
    '__lbl_out: {
        '__lbl_fail: {
            ret = (0 as i32);
            subcmd = (((4 as i32)) as u8);
            skb = genlmsg_new((((((((((((((((16 as u64)) as i32)).wrapping_add(nla_total_size((((1u64)) as i32))))).wrapping_add(nla_total_size((((1u64)) as i32))))).wrapping_add(nla_total_size((((1u64)) as i32))))).wrapping_add(nla_total_size((((4u64)) as i32))))).wrapping_add(nla_total_size((((4u64)) as i32))))) as u64), (3264 as u32));
            if (!(!(skb).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            msg_header = genlmsg_put(skb, (0 as u32), (0 as u32), (((((&raw mut (cnss_genl_family))) as *mut genl_family)) as *const genl_family), (0 as i32), (((2 as i32)) as u8));
            if (!(!(msg_header).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            ret = nla_put_u8(skb, (1 as i32), subcmd);
            if ((ret) < ((0 as i32))) {
                break '__lbl_fail;
            }
            if (wlan_dump_over_bt) != 0 {
                ret = nla_put_flag(skb, (5 as i32));
                if ((ret) < ((0 as i32))) {
                    break '__lbl_fail;
                }
            }
            if (bt_dump_over_wlan) != 0 {
                ret = nla_put_flag(skb, (6 as i32));
                if ((ret) < ((0 as i32))) {
                    break '__lbl_fail;
                }
            }
            ret = nla_put_u32(skb, (3 as i32), sram_start);
            if ((ret) < ((0 as i32))) {
                break '__lbl_fail;
            }
            ret = nla_put_u32(skb, (4 as i32), sram_size);
            if ((ret) < ((0 as i32))) {
                break '__lbl_fail;
            }
            genlmsg_end(skb, msg_header);
            ret = genlmsg_multicast((((((&raw mut (cnss_genl_family))) as *mut genl_family)) as *const genl_family), skb, (0 as u32), (0 as u32), (3264 as u32));
            break '__lbl_out;
        } // label: fail
        if !(skb).is_null() {
            nlmsg_free(skb);
        }
    } // label: out
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_genl_send_xdump_wlan_arrival\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Send XDUMP_SUBCMD_WL_ARRIVAL(wl_over_bt: %d, bt_over_wl: %d, sram_addr: 0x%x, sram_size: 0x%x): %d\n\0".as_ptr()) as *mut u8), ((wlan_dump_over_bt) as i32), ((bt_dump_over_wlan) as i32), sram_start, sram_size, ret);
    return ret;
    0 as i32
}

// source line 258
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_genl_send_xdump_bt_over_wl_resp(mut result: i32) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msg_header: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ret: i32 = 0 as i32;
    let mut subcmd: u8 = 0 as u8;
    '__lbl_out: {
        '__lbl_fail: {
            ret = (0 as i32);
            subcmd = (((3 as i32)) as u8);
            skb = genlmsg_new((((((((((16 as u64)) as i32)).wrapping_add(nla_total_size((((1u64)) as i32))))).wrapping_add(nla_total_size((((4u64)) as i32))))) as u64), (3264 as u32));
            if (!(!(skb).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            msg_header = genlmsg_put(skb, (0 as u32), (0 as u32), (((((&raw mut (cnss_genl_family))) as *mut genl_family)) as *const genl_family), (0 as i32), (((2 as i32)) as u8));
            if (!(!(msg_header).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            ret = nla_put_u8(skb, (1 as i32), subcmd);
            if ((ret) < ((0 as i32))) {
                break '__lbl_fail;
            }
            ret = nla_put_s32(skb, (2 as i32), result);
            if ((ret) < ((0 as i32))) {
                break '__lbl_fail;
            }
            genlmsg_end(skb, msg_header);
            ret = genlmsg_multicast((((((&raw mut (cnss_genl_family))) as *mut genl_family)) as *const genl_family), skb, (0 as u32), (0 as u32), (3264 as u32));
            break '__lbl_out;
        } // label: fail
        if !(skb).is_null() {
            nlmsg_free(skb);
        }
    } // label: out
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_genl_send_xdump_bt_over_wl_resp\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Send XDUMP_SUBCMD_BT_OVER_WL_RESP(%d): %d\n\0".as_ptr()) as *mut u8), result, ret);
    return ret;
    0 as i32
}

// source line 302
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_genl_send_xdump_wl_over_bt_req() -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msg_header: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ret: i32 = 0 as i32;
    let mut subcmd: u8 = 0 as u8;
    '__lbl_out: {
        '__lbl_fail: {
            ret = (0 as i32);
            subcmd = (((5 as i32)) as u8);
            skb = genlmsg_new((((((((16 as u64)) as i32)).wrapping_add(nla_total_size((((1u64)) as i32))))) as u64), (3264 as u32));
            if (!(!(skb).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            msg_header = genlmsg_put(skb, (0 as u32), (0 as u32), (((((&raw mut (cnss_genl_family))) as *mut genl_family)) as *const genl_family), (0 as i32), (((2 as i32)) as u8));
            if (!(!(msg_header).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            ret = nla_put_u8(skb, (1 as i32), subcmd);
            if ((ret) < ((0 as i32))) {
                break '__lbl_fail;
            }
            genlmsg_end(skb, msg_header);
            ret = genlmsg_multicast((((((&raw mut (cnss_genl_family))) as *mut genl_family)) as *const genl_family), skb, (0 as u32), (0 as u32), (3264 as u32));
            break '__lbl_out;
        } // label: fail
        if !(skb).is_null() {
            nlmsg_free(skb);
        }
    } // label: out
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_genl_send_xdump_wl_over_bt_req\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Send XDUMP_SUBCMD_WL_OVER_BT_REQ: %d\n\0".as_ptr()) as *mut u8), ret);
    return ret;
    0 as i32
}

// source line 340
unsafe extern "C" fn cnss_genl_send_data(mut r#type: u8, mut file_name: *mut u8, mut total_size: u32, mut seg_id: u32, mut end: u8, mut data_len: u32, mut msg_buff: *mut u8) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msg_header: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ret: i32 = 0 as i32;
    let mut filename: [u8; 17] = core::mem::zeroed::<[u8; 17]>();
    '__lbl_fail: {
        skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        msg_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        ret = (0 as i32);
        cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_genl_send_data\0".as_ptr()) as *const u8), (((8 as i32)) as u32), (((8 as i32)) as u32), ((b"type: %u, file_name %s, total_size: %x, seg_id %u, end %u, data_len %u\n\0".as_ptr()) as *mut u8), ((r#type) as i32), file_name, total_size, seg_id, ((end) as i32), data_len);
        if (!(!(file_name).is_null())) {
            sized_strscpy((((&raw mut (filename))) as *mut u8), ((b"default\0".as_ptr()) as *const u8), (17 as u64));
        } else {
            sized_strscpy((((&raw mut (filename))) as *mut u8), ((file_name) as *const u8), (17 as u64));
        }
        skb = genlmsg_new((((((((((((((((((((16 as u64)) as i32)).wrapping_add(nla_total_size((((1u64)) as i32))))).wrapping_add(nla_total_size(((((strlen((((((&raw mut (filename))) as *mut u8)) as *const u8))).wrapping_add((((1 as i32)) as u64)))) as i32))))).wrapping_add(nla_total_size((((4u64)) as i32))))).wrapping_add(nla_total_size((((4u64)) as i32))))).wrapping_add(nla_total_size((((1u64)) as i32))))).wrapping_add(nla_total_size((((4u64)) as i32))))).wrapping_add(nla_total_size(((data_len) as i32))))) as u64), (3264 as u32));
        if (!(!(skb).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        msg_header = genlmsg_put(skb, (0 as u32), (0 as u32), (((((&raw mut (cnss_genl_family))) as *mut genl_family)) as *const genl_family), (0 as i32), (((1 as i32)) as u8));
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
        ret = genlmsg_multicast((((((&raw mut (cnss_genl_family))) as *mut genl_family)) as *const genl_family), skb, (0 as u32), (0 as u32), (3264 as u32));
        return ret;
    } // label: fail
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_genl_send_data\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to generate genl msg: %d\n\0".as_ptr()) as *mut u8), ret);
    if !(skb).is_null() {
        nlmsg_free(skb);
    }
    return ret;
    0 as i32
}

// source line 408
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_genl_send_msg(mut buff: *mut core::ffi::c_void, mut r#type: u8, mut file_name: *mut u8, mut total_size: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut msg_buff: *mut u8 = ((buff) as *mut u8);
    let mut remaining: u32 = total_size;
    let mut seg_id: u32 = (0 as u32);
    let mut data_len: u32 = (0 as u32);
    let mut end: u8 = (0 as u8);
    let mut retry: u8 = 0 as u8;
    cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_genl_send_msg\0".as_ptr()) as *const u8), (((8 as i32)) as u32), (((8 as i32)) as u32), ((b"type: %u, total_size: %x\n\0".as_ptr()) as *mut u8), ((r#type) as i32), total_size);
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
                if !(((((retry) as i32)) < ((10 as i32)))) { break '__kf_loop_2; }
                ret = cnss_genl_send_data(r#type, file_name, total_size, seg_id, end, data_len, msg_buff);
                if ((ret) >= ((0 as i32))) {
                    break '__kf_loop_2;
                }
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_genl_send_msg\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Fail to send genl seg_id %d: %d, try %d\n\0".as_ptr()) as *mut u8), seg_id, ret, ((((retry) as i32)).wrapping_add((1 as i32))));
                msleep((((200 as i32)) as u32));
            }
        }
        if ((ret) < ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_genl_send_msg\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"fail to send genl msg, ret %d\n\0".as_ptr()) as *mut u8), ret);
            return ret;
        }
        { let __old = remaining; let __nv = __old.wrapping_sub(data_len); remaining = __nv; __nv };
        { let __old = msg_buff; let __nv = __old.wrapping_offset((data_len) as isize); msg_buff = __nv; __nv };
        { let __old = seg_id; let __nv = (__old).wrapping_add(1); seg_id = __nv; __old };
    }
    return ret;
}

// source line 454
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_genl_init() -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = genl_register_family((((&raw mut (cnss_genl_family))) as *mut genl_family));
    if ((ret) != ((0 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_genl_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"genl_register_family fail: %d\n\0".as_ptr()) as *mut u8), ret);
    }
    return ret;
}

// source line 465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_genl_exit() {
    genl_unregister_family((((((&raw mut (cnss_genl_family))) as *mut genl_family)) as *const genl_family));
}

