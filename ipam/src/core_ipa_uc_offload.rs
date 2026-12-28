// ===========================================================================
// LAYER 1: Module Core Logic — ipa_uc_offload
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_clients/ipa_uc_offload.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_ipam_t49_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut ipa_uc_offload_ctx: [*mut ipa_uc_offload_ctx; 4] = [(core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_uc_offload_ctx); 4];
}
use __globals::ipa_uc_offload_ctx;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_uc_offload_reg_intf: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_uc_offload_reg_intf ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_uc_offload_conn_pipes: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_uc_offload_conn_pipes ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_uc_offload_disconn_pipes: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_uc_offload_disconn_pipes ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_uc_offload_cleanup: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_uc_offload_cleanup ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_uc_offload_reg_rdyCB: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_uc_offload_reg_rdyCB ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_uc_offload_dereg_rdyCB: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_uc_offload_dereg_rdyCB ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_set_perf_profile: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_set_perf_profile ; .previous");

// source line 74
unsafe extern "C" fn ipa_commit_partial_hdr(mut hdr: *mut ipa_ioc_add_hdr, mut netdev_name: *const u8, mut hdr_info: *mut ipa_hdr_info) -> i32 {
    let mut i: i32 = 0 as i32;
    if ((((hdr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_hdr)))) || (((hdr_info) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_hdr_info))))) {
        {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_commit_partial_hdr\0".as_ptr()) as *const u8), (82 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_commit_partial_hdr\0".as_ptr()) as *const u8), (82 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_commit_partial_hdr\0".as_ptr()) as *const u8), (82 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(hdr)).commit = (0 as u8);
    (*(hdr)).num_hdrs = (((2 as i32)) as u8);
    snprintf((((&raw mut ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((0 as i32)) as isize))).name)) as *mut u8), (32u64), ((b"%s_ipv4\0".as_ptr()) as *const u8), netdev_name);
    snprintf((((&raw mut ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((1 as i32)) as isize))).name)) as *mut u8), (32u64), ((b"%s_ipv6\0".as_ptr()) as *const u8), netdev_name);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).hdr_len = ((*(hdr_info).wrapping_offset((i) as isize))).hdr_len;
            memcpy((((((&raw mut ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).hdr)) as *mut u8)) as *mut core::ffi::c_void), ((((*(hdr_info).wrapping_offset((i) as isize))).hdr) as *const core::ffi::c_void), ((((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).hdr_len) as u64));
            ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).r#type = ((*(hdr_info).wrapping_offset((i) as isize))).hdr_type;
            ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).is_partial = (((1 as i32)) as u8);
            ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).is_eth2_ofst_valid = (((1 as i32)) as u8);
            ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).eth2_ofst = ((((*(hdr_info).wrapping_offset((i) as isize))).dst_mac_addr_offset) as u16);
        }
    }
    if (ipa_add_hdr(hdr)) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d fail to add partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_commit_partial_hdr\0".as_ptr()) as *const u8), (103 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d fail to add partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_commit_partial_hdr\0".as_ptr()) as *const u8), (103 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d fail to add partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_commit_partial_hdr\0".as_ptr()) as *const u8), (103 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 110
unsafe extern "C" fn ipa_uc_offload_ntn_pm_cb(mut p: *mut core::ffi::c_void, mut event: u32) {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d event = %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_pm_cb\0".as_ptr()) as *const u8), (113 as i32), event);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d event = %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_pm_cb\0".as_ptr()) as *const u8), (113 as i32), event);
            }
        }
    }
}

// source line 116
unsafe extern "C" fn ipa_uc_offload_ntn_register_pm_client(mut ntn_ctx: *mut ipa_uc_offload_ctx) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut params: ipa_pm_register_params = core::mem::zeroed::<ipa_pm_register_params>();
    memset((((((&raw mut (params))) as *mut ipa_pm_register_params)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    if (((*(ntn_ctx)).proto) == ((((3 as i32)) as u32))) {
        (params).name = ((b"ETH_v2x\0".as_ptr()) as *const u8);
    } else {
        (params).name = ((b"ETH\0".as_ptr()) as *const u8);
    }
    (params).callback = Some(ipa_uc_offload_ntn_pm_cb);
    (params).user_data = ((ntn_ctx) as *mut core::ffi::c_void);
    (params).group = (0 as u32);
    res = ipa_pm_register((((&raw mut (params))) as *mut ipa_pm_register_params), (((&raw mut (*(ntn_ctx)).pm_hdl)) as *mut u32));
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d fail to register with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_register_pm_client\0".as_ptr()) as *const u8), (133 as i32), res) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d fail to register with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_register_pm_client\0".as_ptr()) as *const u8), (133 as i32), res);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d fail to register with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_register_pm_client\0".as_ptr()) as *const u8), (133 as i32), res);
                }
            }
        }
        return res;
    }
    if (((*(ntn_ctx)).proto) == ((((3 as i32)) as u32))) {
        res = ipa_pm_associate_ipa_cons_to_client((*(ntn_ctx)).pm_hdl, (((117 as i32)) as u32));
    } else {
        res = ipa_pm_associate_ipa_cons_to_client((*(ntn_ctx)).pm_hdl, (((49 as i32)) as u32));
    }
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d fail to associate. PM (%d) Prot: %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_register_pm_client\0".as_ptr()) as *const u8), (144 as i32), res, (*(ntn_ctx)).proto) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d fail to associate. PM (%d) Prot: %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_register_pm_client\0".as_ptr()) as *const u8), (144 as i32), res, (*(ntn_ctx)).proto);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d fail to associate. PM (%d) Prot: %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_register_pm_client\0".as_ptr()) as *const u8), (144 as i32), res, (*(ntn_ctx)).proto);
                }
            }
        }
        ipa_pm_deregister((*(ntn_ctx)).pm_hdl);
        (*(ntn_ctx)).pm_hdl = (((!((0 as i32)))) as u32);
        return res;
    }
    return (0 as i32);
}

// source line 153
unsafe extern "C" fn ipa_uc_offload_ntn_deregister_pm_client(mut ntn_ctx: *mut ipa_uc_offload_ctx) {
    ipa_pm_deactivate_sync((*(ntn_ctx)).pm_hdl);
    ipa_pm_deregister((*(ntn_ctx)).pm_hdl);
}

// source line 160
unsafe extern "C" fn ipa_uc_offload_ntn_reg_intf(mut inp: *mut ipa_uc_offload_intf_params, mut outp: *mut ipa_uc_offload_out_params, mut ntn_ctx: *mut ipa_uc_offload_ctx) -> i32 {
    let mut hdr: *mut ipa_ioc_add_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_hdr);
    let mut tx: ipa_tx_intf = core::mem::zeroed::<ipa_tx_intf>();
    let mut rx: ipa_rx_intf = core::mem::zeroed::<ipa_rx_intf>();
    let mut tx_prop: [ipa_ioc_tx_intf_prop; 2] = core::mem::zeroed::<[ipa_ioc_tx_intf_prop; 2]>();
    let mut rx_prop: [ipa_ioc_rx_intf_prop; 2] = core::mem::zeroed::<[ipa_ioc_rx_intf_prop; 2]>();
    let mut ret: i32 = 0 as i32;
    let mut len: u32 = 0 as u32;
    let mut is_vlan_mode: bool = false;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_alloc: {
        '__lbl_fail: {
            hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_hdr);
            ret = (0 as i32);
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d register interface for netdev %s\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_reg_intf\0".as_ptr()) as *const u8), (175 as i32), (*(inp)).netdev_name);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d register interface for netdev %s\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_reg_intf\0".as_ptr()) as *const u8), (175 as i32), (*(inp)).netdev_name);
                    }
                }
            }
            ret = ipa_uc_offload_ntn_register_pm_client(ntn_ctx);
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_uc_offload %s:%d fail to register PM client\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_reg_intf\0".as_ptr()) as *const u8), (178 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d fail to register PM client\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_reg_intf\0".as_ptr()) as *const u8), (178 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d fail to register PM client\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_reg_intf\0".as_ptr()) as *const u8), (178 as i32));
                        }
                    }
                }
                return ((14 as i32)).wrapping_neg();
            }
            memcpy((((((&raw mut (*(ntn_ctx)).netdev_name)) as *mut u8)) as *mut core::ffi::c_void), (((*(inp)).netdev_name) as *const core::ffi::c_void), (((32 as i32)) as u64));
            (*(ntn_ctx)).hdr_len = ((*((((&raw mut (*(inp)).hdr_info)) as *mut ipa_hdr_info)).wrapping_offset(((0 as i32)) as isize))).hdr_len;
            (*(ntn_ctx)).notify = (*(inp)).notify;
            (*(ntn_ctx)).r#priv = (*(inp)).r#priv;
            len = (((620 as u64)) as u32);
            hdr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_add_hdr);
            if ((hdr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_hdr))) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_fail_alloc;
            }
            ret = ipa_is_vlan_mode((0 as u32), (((&raw mut (is_vlan_mode))) as *mut bool));
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_uc_offload %s:%d get vlan mode failed\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_reg_intf\0".as_ptr()) as *const u8), (196 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d get vlan mode failed\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_reg_intf\0".as_ptr()) as *const u8), (196 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d get vlan mode failed\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_reg_intf\0".as_ptr()) as *const u8), (196 as i32));
                        }
                    }
                }
                break '__lbl_fail;
            }
            if is_vlan_mode {
                if ((((((*((((&raw mut (*(inp)).hdr_info)) as *mut ipa_hdr_info)).wrapping_offset(((0 as i32)) as isize))).hdr_type) != ((((3 as i32)) as u32)))) || (((((*((((&raw mut (*(inp)).hdr_info)) as *mut ipa_hdr_info)).wrapping_offset(((1 as i32)) as isize))).hdr_type) != ((((3 as i32)) as u32))))) {
                    {
                        { {
}
_printk(((b"\x013ipa_uc_offload %s:%d hdr_type mismatch in vlan mode\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_reg_intf\0".as_ptr()) as *const u8), (204 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d hdr_type mismatch in vlan mode\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_reg_intf\0".as_ptr()) as *const u8), (204 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d hdr_type mismatch in vlan mode\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_reg_intf\0".as_ptr()) as *const u8), (204 as i32));
                            }
                        }
                    }
                    (0 as i32);
                    ret = ((14 as i32)).wrapping_neg();
                    break '__lbl_fail;
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d vlan HEADER type compatible\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_reg_intf\0".as_ptr()) as *const u8), (209 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d vlan HEADER type compatible\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_reg_intf\0".as_ptr()) as *const u8), (209 as i32));
                        }
                    }
                }
                if ((((((((*((((&raw mut (*(inp)).hdr_info)) as *mut ipa_hdr_info)).wrapping_offset(((0 as i32)) as isize))).hdr_len) as i32)) < ((18 as i32)))) || (((((((*((((&raw mut (*(inp)).hdr_info)) as *mut ipa_hdr_info)).wrapping_offset(((1 as i32)) as isize))).hdr_len) as i32)) < ((18 as i32))))) {
                    {
                        { {
}
_printk(((b"\x013ipa_uc_offload %s:%d hdr_len shorter than vlan len (%u) (%u)\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_reg_intf\0".as_ptr()) as *const u8), (218 as i32), ((((*((((&raw mut (*(inp)).hdr_info)) as *mut ipa_hdr_info)).wrapping_offset(((0 as i32)) as isize))).hdr_len) as i32), ((((*((((&raw mut (*(inp)).hdr_info)) as *mut ipa_hdr_info)).wrapping_offset(((1 as i32)) as isize))).hdr_len) as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d hdr_len shorter than vlan len (%u) (%u)\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_reg_intf\0".as_ptr()) as *const u8), (218 as i32), ((((*((((&raw mut (*(inp)).hdr_info)) as *mut ipa_hdr_info)).wrapping_offset(((0 as i32)) as isize))).hdr_len) as i32), ((((*((((&raw mut (*(inp)).hdr_info)) as *mut ipa_hdr_info)).wrapping_offset(((1 as i32)) as isize))).hdr_len) as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d hdr_len shorter than vlan len (%u) (%u)\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_reg_intf\0".as_ptr()) as *const u8), (218 as i32), ((((*((((&raw mut (*(inp)).hdr_info)) as *mut ipa_hdr_info)).wrapping_offset(((0 as i32)) as isize))).hdr_len) as i32), ((((*((((&raw mut (*(inp)).hdr_info)) as *mut ipa_hdr_info)).wrapping_offset(((1 as i32)) as isize))).hdr_len) as i32));
                            }
                        }
                    }
                    (0 as i32);
                    ret = ((14 as i32)).wrapping_neg();
                    break '__lbl_fail;
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d vlan HEADER len compatible (%u) (%u)\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_reg_intf\0".as_ptr()) as *const u8), (226 as i32), ((((*((((&raw mut (*(inp)).hdr_info)) as *mut ipa_hdr_info)).wrapping_offset(((0 as i32)) as isize))).hdr_len) as i32), ((((*((((&raw mut (*(inp)).hdr_info)) as *mut ipa_hdr_info)).wrapping_offset(((1 as i32)) as isize))).hdr_len) as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d vlan HEADER len compatible (%u) (%u)\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_reg_intf\0".as_ptr()) as *const u8), (226 as i32), ((((*((((&raw mut (*(inp)).hdr_info)) as *mut ipa_hdr_info)).wrapping_offset(((0 as i32)) as isize))).hdr_len) as i32), ((((*((((&raw mut (*(inp)).hdr_info)) as *mut ipa_hdr_info)).wrapping_offset(((1 as i32)) as isize))).hdr_len) as i32));
                        }
                    }
                }
            }
            if (ipa_commit_partial_hdr(hdr, (((((&raw mut (*(ntn_ctx)).netdev_name)) as *mut u8)) as *const u8), (((&raw mut (*(inp)).hdr_info)) as *mut ipa_hdr_info))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_uc_offload %s:%d fail to commit partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_reg_intf\0".as_ptr()) as *const u8), (230 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d fail to commit partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_reg_intf\0".as_ptr()) as *const u8), (230 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d fail to commit partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_reg_intf\0".as_ptr()) as *const u8), (230 as i32));
                        }
                    }
                }
                ret = ((14 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            (tx).num_props = (((2 as i32)) as u32);
            (tx).prop = (((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop);
            memset((((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)) as *mut core::ffi::c_void), (0 as i32), (400u64));
            ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).ip = (0 as u32);
            ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).dst_pipe = (((49 as i32)) as u32);
            ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).hdr_l2_type = ((*((((&raw mut (*(inp)).hdr_info)) as *mut ipa_hdr_info)).wrapping_offset(((0 as i32)) as isize))).hdr_type;
            memcpy((((((&raw mut ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).hdr_name)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((0 as i32)) as isize))).name)) as *mut u8)) as *const core::ffi::c_void), (32u64));
            ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).ip = (((1 as i32)) as u32);
            ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).dst_pipe = (((49 as i32)) as u32);
            ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).hdr_l2_type = ((*((((&raw mut (*(inp)).hdr_info)) as *mut ipa_hdr_info)).wrapping_offset(((1 as i32)) as isize))).hdr_type;
            memcpy((((((&raw mut ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).hdr_name)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((1 as i32)) as isize))).name)) as *mut u8)) as *const core::ffi::c_void), (32u64));
            (rx).num_props = (((2 as i32)) as u32);
            (rx).prop = (((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop);
            memset((((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)) as *mut core::ffi::c_void), (0 as i32), (328u64));
            ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).ip = (0 as u32);
            ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).src_pipe = (((48 as i32)) as u32);
            ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).hdr_l2_type = ((*((((&raw mut (*(inp)).hdr_info)) as *mut ipa_hdr_info)).wrapping_offset(((0 as i32)) as isize))).hdr_type;
            if ((*(inp)).is_meta_data_valid) != 0 {
                { let __lp = ((&raw mut (((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).attrib).attrib_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16384 as u64)) as u32))); *__lp = __nv; __nv };
                (((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).attrib).meta_data = (*(inp)).meta_data;
                (((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).attrib).meta_data_mask = (*(inp)).meta_data_mask;
            }
            ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).ip = (((1 as i32)) as u32);
            ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).src_pipe = (((48 as i32)) as u32);
            ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).hdr_l2_type = ((*((((&raw mut (*(inp)).hdr_info)) as *mut ipa_hdr_info)).wrapping_offset(((1 as i32)) as isize))).hdr_type;
            if ((*(inp)).is_meta_data_valid) != 0 {
                { let __lp = ((&raw mut (((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).attrib).attrib_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16384 as u64)) as u32))); *__lp = __nv; __nv };
                (((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).attrib).meta_data = (*(inp)).meta_data;
                (((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).attrib).meta_data_mask = (*(inp)).meta_data_mask;
            }
            if (ipa_register_intf((*(inp)).netdev_name, (((((&raw mut (tx))) as *mut ipa_tx_intf)) as *const ipa_tx_intf), (((((&raw mut (rx))) as *mut ipa_rx_intf)) as *const ipa_rx_intf))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_uc_offload %s:%d fail to add interface prop\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_reg_intf\0".as_ptr()) as *const u8), (276 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d fail to add interface prop\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_reg_intf\0".as_ptr()) as *const u8), (276 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d fail to add interface prop\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_ntn_reg_intf\0".as_ptr()) as *const u8), (276 as i32));
                        }
                    }
                }
                memset(((ntn_ctx) as *mut core::ffi::c_void), (0 as i32), (304u64));
                ret = ((14 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            (*((((&raw mut (*(ntn_ctx)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((0 as i32)) as isize))).hdr_hdl;
            (*((((&raw mut (*(ntn_ctx)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((1 as i32)) as isize))).hdr_hdl;
            init_completion((((&raw mut (*(ntn_ctx)).ntn_completion)) as *mut completion));
            (*(ntn_ctx)).state = (((1 as i32)) as u32);
            kfree(((hdr) as *const core::ffi::c_void));
            return ret;
        } // label: fail
        kfree(((hdr) as *const core::ffi::c_void));
    } // label: fail_alloc
    ipa_uc_offload_ntn_deregister_pm_client(ntn_ctx);
    return ret;
    0 as i32
}

// source line 297
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_uc_offload_reg_intf(mut inp: *mut ipa_uc_offload_intf_params, mut outp: *mut ipa_uc_offload_out_params) -> i32 {
    let mut ctx: *mut ipa_uc_offload_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_uc_offload_ctx);
    let mut ret: i32 = (0 as i32);
    if ((((inp) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_uc_offload_intf_params)))) || (((outp) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_uc_offload_out_params))))) {
        {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d invalid params in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_reg_intf\0".as_ptr()) as *const u8), (306 as i32), inp, outp) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d invalid params in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_reg_intf\0".as_ptr()) as *const u8), (306 as i32), inp, outp);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d invalid params in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_reg_intf\0".as_ptr()) as *const u8), (306 as i32), inp, outp);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(inp)).proto) <= ((0 as u32)))) || ((((*(inp)).proto) >= ((((4 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d invalid proto %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_reg_intf\0".as_ptr()) as *const u8), (312 as i32), (*(inp)).proto) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d invalid proto %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_reg_intf\0".as_ptr()) as *const u8), (312 as i32), (*(inp)).proto);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d invalid proto %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_reg_intf\0".as_ptr()) as *const u8), (312 as i32), (*(inp)).proto);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (ipa_uc_offload_ctx))) as *mut *mut ipa_uc_offload_ctx)).wrapping_offset(((*(inp)).proto) as isize))).is_null())) {
        ctx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((304u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((304u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_uc_offload_ctx);
        if ((ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_uc_offload_ctx))) {
            {
                { {
}
_printk(((b"\x013ipa_uc_offload %s:%d fail to alloc uc offload ctx\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_reg_intf\0".as_ptr()) as *const u8), (319 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d fail to alloc uc offload ctx\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_reg_intf\0".as_ptr()) as *const u8), (319 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d fail to alloc uc offload ctx\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_reg_intf\0".as_ptr()) as *const u8), (319 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        (*((((&raw mut (ipa_uc_offload_ctx))) as *mut *mut ipa_uc_offload_ctx)).wrapping_offset(((*(inp)).proto) as isize)) = ctx;
        (*(ctx)).proto = (*(inp)).proto;
    } else {
        ctx = (*((((&raw mut (ipa_uc_offload_ctx))) as *mut *mut ipa_uc_offload_ctx)).wrapping_offset(((*(inp)).proto) as isize));
    }
    if (((*(ctx)).state) != ((0 as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d Already Initialized\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_reg_intf\0".as_ptr()) as *const u8), (328 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d Already Initialized\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_reg_intf\0".as_ptr()) as *const u8), (328 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d Already Initialized\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_reg_intf\0".as_ptr()) as *const u8), (328 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(ctx)).proto) == ((((2 as i32)) as u32))) {
        ret = ipa_uc_offload_ntn_reg_intf(inp, outp, ctx);
        if (!((ret) != 0)) {
            (*(outp)).clnt_hndl = (((2 as i32)) as u32);
        }
    }
    if (((*(ctx)).proto) == ((((3 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x016ipa_uc_offload %s:%d v2x hdr_len %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_reg_intf\0".as_ptr()) as *const u8), (343 as i32), ((((*((((&raw mut (*(inp)).hdr_info)) as *mut ipa_hdr_info)).wrapping_offset(((0 as i32)) as isize))).hdr_len) as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d v2x hdr_len %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_reg_intf\0".as_ptr()) as *const u8), (343 as i32), ((((*((((&raw mut (*(inp)).hdr_info)) as *mut ipa_hdr_info)).wrapping_offset(((0 as i32)) as isize))).hdr_len) as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d v2x hdr_len %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_reg_intf\0".as_ptr()) as *const u8), (343 as i32), ((((*((((&raw mut (*(inp)).hdr_info)) as *mut ipa_hdr_info)).wrapping_offset(((0 as i32)) as isize))).hdr_len) as i32));
                }
            }
        }
        (*(ctx)).hdr_len = ((*((((&raw mut (*(inp)).hdr_info)) as *mut ipa_hdr_info)).wrapping_offset(((0 as i32)) as isize))).hdr_len;
        ret = ipa_uc_offload_ntn_register_pm_client(ctx);
        if (!((ret) != 0)) {
            (*(outp)).clnt_hndl = (((3 as i32)) as u32);
        } else {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d fail to create pm resource\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_reg_intf\0".as_ptr()) as *const u8), (349 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d fail to create pm resource\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_reg_intf\0".as_ptr()) as *const u8), (349 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d fail to create pm resource\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_reg_intf\0".as_ptr()) as *const u8), (349 as i32));
                }
            }
        }
        (*(ctx)).state = (((1 as i32)) as u32);
    }
    return ret;
}

// source line 359
unsafe extern "C" fn ipa_uc_ntn_alloc_conn_smmu_info(mut dest: *mut ipa_ntn_setup_info, mut source: *mut ipa_ntn_setup_info) -> i32 {
    let mut result: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d Allocating smmu info\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_alloc_conn_smmu_info\0".as_ptr()) as *const u8), (364 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d Allocating smmu info\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_alloc_conn_smmu_info\0".as_ptr()) as *const u8), (364 as i32));
            }
        }
    }
    memcpy(((dest) as *mut core::ffi::c_void), ((source) as *const core::ffi::c_void), (96u64));
    (*(dest)).data_buff_list = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((*(dest)).num_buffers) as u64), (16u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((*(dest)).num_buffers) as u64), (16u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ntn_buff_smmu_map);
    if (((*(dest)).data_buff_list) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ntn_buff_smmu_map))) {
        {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d failed to alloc smmu info\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_alloc_conn_smmu_info\0".as_ptr()) as *const u8), (372 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d failed to alloc smmu info\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_alloc_conn_smmu_info\0".as_ptr()) as *const u8), (372 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d failed to alloc smmu info\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_alloc_conn_smmu_info\0".as_ptr()) as *const u8), (372 as i32));
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    memcpy((((*(dest)).data_buff_list) as *mut core::ffi::c_void), (((*(source)).data_buff_list) as *const core::ffi::c_void), (((16u64)).wrapping_mul((((*(dest)).num_buffers) as u64))));
    result = ipa_smmu_store_sgt((((&raw mut (*(dest)).buff_pool_base_sgt)) as *mut *mut sg_table), (*(source)).buff_pool_base_sgt);
    if (result) != 0 {
        kfree((((*(dest)).data_buff_list) as *const core::ffi::c_void));
        (*(dest)).data_buff_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ntn_buff_smmu_map);
        return result;
    }
    result = ipa_smmu_store_sgt((((&raw mut (*(dest)).ring_base_sgt)) as *mut *mut sg_table), (*(source)).ring_base_sgt);
    if (result) != 0 {
        kfree((((*(dest)).data_buff_list) as *const core::ffi::c_void));
        (*(dest)).data_buff_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ntn_buff_smmu_map);
        ipa_smmu_free_sgt((((&raw mut (*(dest)).buff_pool_base_sgt)) as *mut *mut sg_table));
        return result;
    }
    return (0 as i32);
}

// source line 399
unsafe extern "C" fn ipa_uc_ntn_free_conn_smmu_info(mut params: *mut ipa_ntn_setup_info) {
    kfree((((*(params)).data_buff_list) as *const core::ffi::c_void));
    (*(params)).data_buff_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ntn_buff_smmu_map);
    ipa_smmu_free_sgt((((&raw mut (*(params)).buff_pool_base_sgt)) as *mut *mut sg_table));
    ipa_smmu_free_sgt((((&raw mut (*(params)).ring_base_sgt)) as *mut *mut sg_table));
}

// source line 407
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_uc_ntn_conn_pipes(mut inp: *mut ipa_ntn_conn_in_params, mut outp: *mut ipa_ntn_conn_out_params, mut ntn_ctx: *mut ipa_uc_offload_ctx) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut prev_state: u32 = 0 as u32;
    '__lbl_fail: {
        result = (0 as i32);
        if (((((((*(ntn_ctx)).conn).dl).smmu_enabled) as i32)) != ((((((*(ntn_ctx)).conn).ul).smmu_enabled) as i32))) {
            {
                { {
}
_printk(((b"\x013ipa_uc_offload %s:%d ul and dl smmu enablement do not match\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_conn_pipes\0".as_ptr()) as *const u8), (415 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d ul and dl smmu enablement do not match\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_conn_pipes\0".as_ptr()) as *const u8), (415 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d ul and dl smmu enablement do not match\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_conn_pipes\0".as_ptr()) as *const u8), (415 as i32));
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        prev_state = (*(ntn_ctx)).state;
        if ((({ let __a: u64 = ((*(inp)).dl).ring_base_pa; let __b: u64 = (((8 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0) || (({ let __a: u64 = ((*(inp)).dl).buff_pool_base_pa; let __b: u64 = (((8 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
            {
                { {
}
_printk(((b"\x013ipa_uc_offload %s:%d alignment failure on TX\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_conn_pipes\0".as_ptr()) as *const u8), (422 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d alignment failure on TX\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_conn_pipes\0".as_ptr()) as *const u8), (422 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d alignment failure on TX\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_conn_pipes\0".as_ptr()) as *const u8), (422 as i32));
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if ((({ let __a: u64 = ((*(inp)).ul).ring_base_pa; let __b: u64 = (((8 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0) || (({ let __a: u64 = ((*(inp)).ul).buff_pool_base_pa; let __b: u64 = (((8 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
            {
                { {
}
_printk(((b"\x013ipa_uc_offload %s:%d alignment failure on RX\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_conn_pipes\0".as_ptr()) as *const u8), (427 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d alignment failure on RX\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_conn_pipes\0".as_ptr()) as *const u8), (427 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d alignment failure on RX\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_conn_pipes\0".as_ptr()) as *const u8), (427 as i32));
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        result = ipa_pm_activate_sync((*(ntn_ctx)).pm_hdl);
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_uc_offload %s:%d fail to activate: %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_conn_pipes\0".as_ptr()) as *const u8), (433 as i32), result) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d fail to activate: %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_conn_pipes\0".as_ptr()) as *const u8), (433 as i32), result);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d fail to activate: %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_conn_pipes\0".as_ptr()) as *const u8), (433 as i32), result);
                    }
                }
            }
            return result;
        }
        (*(ntn_ctx)).state = (((2 as i32)) as u32);
        result = ipa3_setup_uc_ntn_pipes(inp, (*(ntn_ctx)).notify, (*(ntn_ctx)).r#priv, (*(ntn_ctx)).hdr_len, outp);
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_uc_offload %s:%d fail to setup uc offload pipes: %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_conn_pipes\0".as_ptr()) as *const u8), (442 as i32), result) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d fail to setup uc offload pipes: %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_conn_pipes\0".as_ptr()) as *const u8), (442 as i32), result);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d fail to setup uc offload pipes: %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_conn_pipes\0".as_ptr()) as *const u8), (442 as i32), result);
                    }
                }
            }
            (*(ntn_ctx)).state = prev_state;
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        if (((*(ntn_ctx)).conn).dl).smmu_enabled {
            result = ipa_uc_ntn_alloc_conn_smmu_info((((&raw mut ((*(ntn_ctx)).conn).dl)) as *mut ipa_ntn_setup_info), (((&raw mut (*(inp)).dl)) as *mut ipa_ntn_setup_info));
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_uc_offload %s:%d alloc failure on TX\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_conn_pipes\0".as_ptr()) as *const u8), (452 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d alloc failure on TX\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_conn_pipes\0".as_ptr()) as *const u8), (452 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d alloc failure on TX\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_conn_pipes\0".as_ptr()) as *const u8), (452 as i32));
                        }
                    }
                }
                break '__lbl_fail;
            }
            result = ipa_uc_ntn_alloc_conn_smmu_info((((&raw mut ((*(ntn_ctx)).conn).ul)) as *mut ipa_ntn_setup_info), (((&raw mut (*(inp)).ul)) as *mut ipa_ntn_setup_info));
            if (result) != 0 {
                ipa_uc_ntn_free_conn_smmu_info((((&raw mut ((*(ntn_ctx)).conn).dl)) as *mut ipa_ntn_setup_info));
                {
                    { {
}
_printk(((b"\x013ipa_uc_offload %s:%d alloc failure on RX\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_conn_pipes\0".as_ptr()) as *const u8), (459 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d alloc failure on RX\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_conn_pipes\0".as_ptr()) as *const u8), (459 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d alloc failure on RX\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_conn_pipes\0".as_ptr()) as *const u8), (459 as i32));
                        }
                    }
                }
                break '__lbl_fail;
            }
        }
    } // label: fail
    return result;
    0 as i32
}

// source line 468
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_uc_offload_conn_pipes(mut inp: *mut ipa_uc_offload_conn_in_params, mut outp: *mut ipa_uc_offload_conn_out_params) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut offload_ctx: *mut ipa_uc_offload_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_uc_offload_ctx);
    if (!(((!(inp).is_null()) && (!(outp).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d bad parm. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_conn_pipes\0".as_ptr()) as *const u8), (475 as i32), inp, outp) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d bad parm. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_conn_pipes\0".as_ptr()) as *const u8), (475 as i32), inp, outp);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d bad parm. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_conn_pipes\0".as_ptr()) as *const u8), (475 as i32), inp, outp);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(inp)).clnt_hndl) <= ((0 as u32)))) || ((((*(inp)).clnt_hndl) >= ((((4 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d invalid client handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_conn_pipes\0".as_ptr()) as *const u8), (482 as i32), (*(inp)).clnt_hndl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d invalid client handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_conn_pipes\0".as_ptr()) as *const u8), (482 as i32), (*(inp)).clnt_hndl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d invalid client handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_conn_pipes\0".as_ptr()) as *const u8), (482 as i32), (*(inp)).clnt_hndl);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    offload_ctx = (*((((&raw mut (ipa_uc_offload_ctx))) as *mut *mut ipa_uc_offload_ctx)).wrapping_offset(((*(inp)).clnt_hndl) as isize));
    if (!(!(offload_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d Invalid ctx %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_conn_pipes\0".as_ptr()) as *const u8), (488 as i32), (*(inp)).clnt_hndl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d Invalid ctx %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_conn_pipes\0".as_ptr()) as *const u8), (488 as i32), (*(inp)).clnt_hndl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d Invalid ctx %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_conn_pipes\0".as_ptr()) as *const u8), (488 as i32), (*(inp)).clnt_hndl);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(offload_ctx)).state) != ((((1 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d Invalid state %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_conn_pipes\0".as_ptr()) as *const u8), (493 as i32), (*(offload_ctx)).state) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d Invalid state %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_conn_pipes\0".as_ptr()) as *const u8), (493 as i32), (*(offload_ctx)).state);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d Invalid state %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_conn_pipes\0".as_ptr()) as *const u8), (493 as i32), (*(offload_ctx)).state);
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    match (((*(offload_ctx)).proto) as i128) {
        3 | 2 => '__kf_sw_1: {
            ret = ipa_uc_ntn_conn_pipes((((&raw mut ((*(inp)).u).ntn)) as *mut ipa_ntn_conn_in_params), (((&raw mut ((*(outp)).u).ntn)) as *mut ipa_ntn_conn_out_params), offload_ctx);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_uc_offload %s:%d Invalid Proto :%d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_conn_pipes\0".as_ptr()) as *const u8), (505 as i32), (*(offload_ctx)).proto) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d Invalid Proto :%d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_conn_pipes\0".as_ptr()) as *const u8), (505 as i32), (*(offload_ctx)).proto);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d Invalid Proto :%d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_conn_pipes\0".as_ptr()) as *const u8), (505 as i32), (*(offload_ctx)).proto);
                    }
                }
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 514
unsafe extern "C" fn ipa_uc_ntn_disconn_pipes(mut ntn_ctx: *mut ipa_uc_offload_ctx) -> i32 {
    let mut ipa_ep_idx_ul: i32 = 0 as i32;
    let mut ipa_ep_idx_dl: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    if (((((((*(ntn_ctx)).conn).dl).smmu_enabled) as i32)) != ((((((*(ntn_ctx)).conn).ul).smmu_enabled) as i32))) {
        {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d ul and dl smmu enablement do not match\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_disconn_pipes\0".as_ptr()) as *const u8), (520 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d ul and dl smmu enablement do not match\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_disconn_pipes\0".as_ptr()) as *const u8), (520 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d ul and dl smmu enablement do not match\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_disconn_pipes\0".as_ptr()) as *const u8), (520 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(ntn_ctx)).state = (((1 as i32)) as u32);
    ret = ipa_pm_deactivate_sync((*(ntn_ctx)).pm_hdl);
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d fail to deactivate res: %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_disconn_pipes\0".as_ptr()) as *const u8), (528 as i32), ret) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d fail to deactivate res: %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_disconn_pipes\0".as_ptr()) as *const u8), (528 as i32), ret);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d fail to deactivate res: %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_disconn_pipes\0".as_ptr()) as *const u8), (528 as i32), ret);
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (((*(ntn_ctx)).proto) == ((((3 as i32)) as u32))) {
        ipa_ep_idx_ul = ipa_get_ep_mapping((((116 as i32)) as u32));
        ipa_ep_idx_dl = ipa_get_ep_mapping((((117 as i32)) as u32));
    } else {
        ipa_ep_idx_ul = ipa_get_ep_mapping((((48 as i32)) as u32));
        ipa_ep_idx_dl = ipa_get_ep_mapping((((49 as i32)) as u32));
    }
    ret = ipa3_tear_down_uc_offload_pipes(ipa_ep_idx_ul, ipa_ep_idx_dl, (((&raw mut (*(ntn_ctx)).conn)) as *mut ipa_ntn_conn_in_params));
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d fail to tear down ntn offload pipes, %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_disconn_pipes\0".as_ptr()) as *const u8), (543 as i32), ret) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d fail to tear down ntn offload pipes, %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_disconn_pipes\0".as_ptr()) as *const u8), (543 as i32), ret);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d fail to tear down ntn offload pipes, %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_disconn_pipes\0".as_ptr()) as *const u8), (543 as i32), ret);
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (((*(ntn_ctx)).conn).dl).smmu_enabled {
        ipa_uc_ntn_free_conn_smmu_info((((&raw mut ((*(ntn_ctx)).conn).dl)) as *mut ipa_ntn_setup_info));
        ipa_uc_ntn_free_conn_smmu_info((((&raw mut ((*(ntn_ctx)).conn).ul)) as *mut ipa_ntn_setup_info));
    }
    return ret;
}

// source line 554
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_uc_offload_disconn_pipes(mut clnt_hdl: u32) -> i32 {
    let mut offload_ctx: *mut ipa_uc_offload_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_uc_offload_ctx);
    let mut ret: i32 = (0 as i32);
    if ((((clnt_hdl) <= ((0 as u32)))) || (((clnt_hdl) >= ((((4 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d Invalid client handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_disconn_pipes\0".as_ptr()) as *const u8), (561 as i32), clnt_hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d Invalid client handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_disconn_pipes\0".as_ptr()) as *const u8), (561 as i32), clnt_hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d Invalid client handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_disconn_pipes\0".as_ptr()) as *const u8), (561 as i32), clnt_hdl);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    offload_ctx = (*((((&raw mut (ipa_uc_offload_ctx))) as *mut *mut ipa_uc_offload_ctx)).wrapping_offset((clnt_hdl) as isize));
    if (!(!(offload_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d Invalid client Handle\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_disconn_pipes\0".as_ptr()) as *const u8), (567 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d Invalid client Handle\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_disconn_pipes\0".as_ptr()) as *const u8), (567 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d Invalid client Handle\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_disconn_pipes\0".as_ptr()) as *const u8), (567 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(offload_ctx)).state) != ((((2 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d Invalid state\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_disconn_pipes\0".as_ptr()) as *const u8), (572 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d Invalid state\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_disconn_pipes\0".as_ptr()) as *const u8), (572 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d Invalid state\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_disconn_pipes\0".as_ptr()) as *const u8), (572 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(offload_ctx)).proto) as i128) {
        3 | 2 => '__kf_sw_1: {
            ret = ipa_uc_ntn_disconn_pipes(offload_ctx);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_uc_offload %s:%d Invalid Proto :%d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_disconn_pipes\0".as_ptr()) as *const u8), (583 as i32), clnt_hdl) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d Invalid Proto :%d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_disconn_pipes\0".as_ptr()) as *const u8), (583 as i32), clnt_hdl);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d Invalid Proto :%d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_disconn_pipes\0".as_ptr()) as *const u8), (583 as i32), clnt_hdl);
                    }
                }
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 592
unsafe extern "C" fn ipa_uc_ntn_cleanup(mut ntn_ctx: *mut ipa_uc_offload_ctx) -> i32 {
    let mut len: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut hdr: *mut ipa_ioc_del_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_del_hdr);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail: {
        result = (0 as i32);
        ipa_uc_offload_ntn_deregister_pm_client(ntn_ctx);
        len = (((20 as u64)) as i32);
        hdr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_del_hdr);
        if ((hdr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_del_hdr))) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(hdr)).commit = (((1 as i32)) as u8);
        (*(hdr)).num_hdls = (((2 as i32)) as u8);
        ((*((((&raw mut (*(hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((0 as i32)) as isize))).hdl = (*((((&raw mut (*(ntn_ctx)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        ((*((((&raw mut (*(hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((1 as i32)) as isize))).hdl = (*((((&raw mut (*(ntn_ctx)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        if (ipa_del_hdr(hdr)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_uc_offload %s:%d fail to delete partial header\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_cleanup\0".as_ptr()) as *const u8), (610 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d fail to delete partial header\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_cleanup\0".as_ptr()) as *const u8), (610 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d fail to delete partial header\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_cleanup\0".as_ptr()) as *const u8), (610 as i32));
                    }
                }
            }
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        if (ipa_deregister_intf((((((&raw mut (*(ntn_ctx)).netdev_name)) as *mut u8)) as *const u8))) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_uc_offload %s:%d fail to delete interface prop\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_cleanup\0".as_ptr()) as *const u8), (616 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d fail to delete interface prop\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_cleanup\0".as_ptr()) as *const u8), (616 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d fail to delete interface prop\n\0".as_ptr()) as *const u8), ((b"ipa_uc_ntn_cleanup\0".as_ptr()) as *const u8), (616 as i32));
                    }
                }
            }
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
    } // label: fail
    kfree(((hdr) as *const core::ffi::c_void));
    return result;
    0 as i32
}

// source line 626
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_uc_offload_cleanup(mut clnt_hdl: u32) -> i32 {
    let mut offload_ctx: *mut ipa_uc_offload_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_uc_offload_ctx);
    let mut ret: i32 = (0 as i32);
    if ((((clnt_hdl) <= ((0 as u32)))) || (((clnt_hdl) >= ((((4 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d Invalid client handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_cleanup\0".as_ptr()) as *const u8), (633 as i32), clnt_hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d Invalid client handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_cleanup\0".as_ptr()) as *const u8), (633 as i32), clnt_hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d Invalid client handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_cleanup\0".as_ptr()) as *const u8), (633 as i32), clnt_hdl);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    offload_ctx = (*((((&raw mut (ipa_uc_offload_ctx))) as *mut *mut ipa_uc_offload_ctx)).wrapping_offset((clnt_hdl) as isize));
    if (!(!(offload_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d Invalid client handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_cleanup\0".as_ptr()) as *const u8), (639 as i32), clnt_hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d Invalid client handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_cleanup\0".as_ptr()) as *const u8), (639 as i32), clnt_hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d Invalid client handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_cleanup\0".as_ptr()) as *const u8), (639 as i32), clnt_hdl);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(offload_ctx)).state) != ((((1 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d Invalid State %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_cleanup\0".as_ptr()) as *const u8), (644 as i32), (*(offload_ctx)).state) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d Invalid State %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_cleanup\0".as_ptr()) as *const u8), (644 as i32), (*(offload_ctx)).state);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d Invalid State %d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_cleanup\0".as_ptr()) as *const u8), (644 as i32), (*(offload_ctx)).state);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(offload_ctx)).proto) as i128) {
        2 => '__kf_sw_1: {
            ret = ipa_uc_ntn_cleanup(offload_ctx);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ipa_uc_offload_ntn_deregister_pm_client(offload_ctx);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_uc_offload %s:%d Invalid Proto :%d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_cleanup\0".as_ptr()) as *const u8), (659 as i32), clnt_hdl) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d Invalid Proto :%d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_cleanup\0".as_ptr()) as *const u8), (659 as i32), clnt_hdl);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d Invalid Proto :%d\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_cleanup\0".as_ptr()) as *const u8), (659 as i32), clnt_hdl);
                    }
                }
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    if (!((ret) != 0)) {
        kfree(((offload_ctx) as *const core::ffi::c_void));
        offload_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_uc_offload_ctx);
        (*((((&raw mut (ipa_uc_offload_ctx))) as *mut *mut ipa_uc_offload_ctx)).wrapping_offset((clnt_hdl) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_uc_offload_ctx);
    }
    return ret;
}

// source line 683
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_uc_offload_reg_rdyCB(mut inp: *mut ipa_uc_ready_params) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(inp).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_reg_rdyCB\0".as_ptr()) as *const u8), (688 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_reg_rdyCB\0".as_ptr()) as *const u8), (688 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_uc_offload_reg_rdyCB\0".as_ptr()) as *const u8), (688 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(inp)).proto) == ((((2 as i32)) as u32)))) || ((((*(inp)).proto) == ((((3 as i32)) as u32))))) {
        ret = ipa3_ntn_uc_reg_rdyCB((*(inp)).notify, (*(inp)).r#priv);
    }
    if ((ret) == (((17 as i32)).wrapping_neg())) {
        (*(inp)).is_uC_ready = ((1 as i32)) != 0;
        ret = (0 as i32);
    } else {
        (*(inp)).is_uC_ready = ((0 as i32)) != 0;
    }
    return ret;
}

// source line 705
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_uc_offload_dereg_rdyCB(mut proto: u32) {
    if ((((proto) == ((((2 as i32)) as u32)))) || (((proto) == ((((3 as i32)) as u32))))) {
        ipa3_ntn_uc_dereg_rdyCB();
    }
}

// source line 712
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_set_perf_profile(mut profile: *mut ipa_perf_profile) -> i32 {
    if (!(!(profile).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_set_perf_profile\0".as_ptr()) as *const u8), (715 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_set_perf_profile\0".as_ptr()) as *const u8), (715 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_set_perf_profile\0".as_ptr()) as *const u8), (715 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(profile)).client) != ((((48 as i32)) as u32)))) && ((((*(profile)).client) != ((((49 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_uc_offload %s:%d not supported\n\0".as_ptr()) as *const u8), ((b"ipa_set_perf_profile\0".as_ptr()) as *const u8), (721 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d not supported\n\0".as_ptr()) as *const u8), ((b"ipa_set_perf_profile\0".as_ptr()) as *const u8), (721 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d not supported\n\0".as_ptr()) as *const u8), ((b"ipa_set_perf_profile\0".as_ptr()) as *const u8), (721 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_uc_offload %s:%d setting throughput to %d\n\0".as_ptr()) as *const u8), ((b"ipa_set_perf_profile\0".as_ptr()) as *const u8), (726 as i32), (*(profile)).max_supported_bw_mbps);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_uc_offload %s:%d setting throughput to %d\n\0".as_ptr()) as *const u8), ((b"ipa_set_perf_profile\0".as_ptr()) as *const u8), (726 as i32), (*(profile)).max_supported_bw_mbps);
            }
        }
    }
    return ipa_pm_set_throughput((*((*((((&raw mut (ipa_uc_offload_ctx))) as *mut *mut ipa_uc_offload_ctx)).wrapping_offset(((2 as i32)) as isize)))).pm_hdl, (((*(profile)).max_supported_bw_mbps) as i32));
}

