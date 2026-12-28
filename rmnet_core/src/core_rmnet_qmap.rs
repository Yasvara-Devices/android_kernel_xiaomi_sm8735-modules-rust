// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_qmap
// Source: qcom/opensource/datarmnet/core/rmnet_qmap.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_rmnet_core_t14_trace_dfc_qmap"]
    fn trace_dfc_qmap(data: *const core::ffi::c_void, len: u64, r#in: bool, chn: u8);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut qmap_txid: atomic_t = unsafe { core::mem::zeroed() };
    pub static mut rmnet_ctl_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    pub static mut rmnet_port: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    pub static mut real_data_dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    pub static mut rmnet_ctl: *mut rmnet_ctl_client_if = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ctl_client_if);
    pub static mut cb: rmnet_ctl_client_hooks = unsafe { { let mut __init: rmnet_ctl_client_hooks = core::mem::zeroed();
__init.ctl_dl_client_hook = Some(rmnet_qmap_cmd_handler);
__init } };
}
use __globals::qmap_txid;
use __globals::rmnet_ctl_handle;
use __globals::rmnet_port;
use __globals::real_data_dev;
use __globals::rmnet_ctl;
use __globals::cb;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_qmap_send: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_qmap_send ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_qmap_next_txid: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_qmap_next_txid ; .previous");

// source line 28
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_qmap_send(mut skb: *mut sk_buff, mut ch: u8, mut flush: bool) -> i32 {
    trace_dfc_qmap((((*(skb)).data) as *const core::ffi::c_void), (((*(skb)).len) as u64), ((0 as i32)) != 0, ch);
    if ((((((ch) as i32)) != ((255 as i32)))) && (!(real_data_dev).is_null())) {
        (*(skb)).protocol = (((((((63744 as i32)) as u16)) as i32)) as u16);
        (*(skb)).dev = real_data_dev;
        (((*(rmnet_ctl)).log).unwrap_unchecked())((((3 as i32)) as u32), ((b"TXI\0".as_ptr()) as *const u8), (0 as i32), (((*(skb)).data) as *const core::ffi::c_void), (*(skb)).len);
        rmnet_map_tx_qmap_cmd(skb, ch, flush);
        return (0 as i32);
    }
    if ((((*(rmnet_ctl)).send).unwrap_unchecked())(rmnet_ctl_handle, skb)) != 0 {
        { {
}
_printk(((b"\x013Failed to send to rmnet ctl\n\0".as_ptr()) as *const u8)) };
        return ((70 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 51
unsafe extern "C" fn rmnet_qmap_cmd_handler(mut skb: *mut sk_buff) {
    let mut cmd: *mut qmap_cmd_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmap_cmd_hdr);
    let mut rc: i32 = 0 as i32;
    '__lbl_free_skb: {
        rc = ((1 as i32)).wrapping_neg();
        if (!(!(skb).is_null())) {
            return;
        }
        trace_dfc_qmap((((*(skb)).data) as *const core::ffi::c_void), (((*(skb)).len) as u64), ((1 as i32)) != 0, (((255 as i32)) as u8));
        if (((((*(skb)).len) as u64)) < ((12u64))) {
            break '__lbl_free_skb;
        }
        cmd = (((*(skb)).data) as *mut qmap_cmd_hdr);
        if (((!((qmap_cmd_hdr::__bf_get_cd_bit(((cmd) as *const qmap_cmd_hdr))) != 0))) || ((((((*(skb)).len) as u64)) != (((((((((__fswab16((*(cmd)).pkt_len)) as i32)) as u16)) as u64)).wrapping_add((4u64))))))) {
            break '__lbl_free_skb;
        }
        rcu_read_lock();
        match (((((*(cmd)).cmd_name) as i32)) as i128) {
            10 | 11 | 12 | 13 | 14 => '__kf_sw_1: {
                rc = dfc_qmap_cmd_handler(skb);
                break '__kf_sw_1;
            },
            25 | 26 => '__kf_sw_1: {
                rc = ll_qmap_cmd_handler(skb);
                break '__kf_sw_1;
            },
            34 => '__kf_sw_1: {
                rmnet_module_hook_aps_data_report(skb);
                rc = ((1 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
            31 | 32 | 40 | 41 | 42 => '__kf_sw_1: {
                rmnet_module_hook_perf_cmd_ingress(skb);
                rc = ((1 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                if ((((qmap_cmd_hdr::__bf_get_cmd_type(((cmd) as *const qmap_cmd_hdr))) as i32)) == ((0 as i32))) {
                    rc = (2 as i32);
                }
            },
        }
        if ((rc) != (((1 as i32)).wrapping_neg())) {
            if ((rc) == (((2 as i32)).wrapping_neg())) {
                qmap_cmd_hdr::__bf_set_cmd_type(((cmd) as *mut qmap_cmd_hdr), (((1 as i32)) as u8));
                rmnet_qmap_send(skb, (0 as u8), ((0 as i32)) != 0);
            } else {
                qmap_cmd_hdr::__bf_set_cmd_type(((cmd) as *mut qmap_cmd_hdr), ((rc) as u8));
                rmnet_qmap_send(skb, (((255 as i32)) as u8), ((0 as i32)) != 0);
            }
            rcu_read_unlock();
            return;
        }
        rcu_read_unlock();
    } // label: free_skb
    kfree_skb(skb);
}

// source line 126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_qmap_next_txid() -> i32 {
    return atomic_inc_return((((&raw mut (qmap_txid))) as *mut atomic_t));
}

// source line 132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_qmap_get_dev(mut mux_id: u8) -> *mut net_device {
    return rmnet_get_rmnet_dev(rmnet_port, mux_id);
}

// source line 137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_qmap_init(mut port: *mut core::ffi::c_void) -> i32 {
    if !(rmnet_ctl_handle).is_null() {
        return (0 as i32);
    }
    atomic_set((((&raw mut (qmap_txid))) as *mut atomic_t), (0 as i32));
    rmnet_port = port;
    real_data_dev = rmnet_get_real_dev(rmnet_port);
    rmnet_ctl = rmnet_ctl_if();
    if (!(!(rmnet_ctl).is_null())) {
        { {
}
_printk(((b"\x013rmnet_ctl module not loaded\n\0".as_ptr()) as *const u8)) };
        return ((14 as i32)).wrapping_neg();
    }
    if ((*(rmnet_ctl)).reg).is_some() {
        rmnet_ctl_handle = (((*(rmnet_ctl)).reg).unwrap_unchecked())((((&raw mut (cb))) as *mut rmnet_ctl_client_hooks));
    }
    if (!(!(rmnet_ctl_handle).is_null())) {
        { {
}
_printk(((b"\x013Failed to register with rmnet ctl\n\0".as_ptr()) as *const u8)) };
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_qmap_exit() {
    if ((!(rmnet_ctl).is_null()) && (((*(rmnet_ctl)).dereg).is_some())) {
        (((*(rmnet_ctl)).dereg).unwrap_unchecked())(rmnet_ctl_handle);
    }
    rmnet_ctl_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    real_data_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    rmnet_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

