// ===========================================================================
// LAYER 1: Module Core Logic — ipa_wdi3
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_clients/ipa_wdi3.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_ipam_t47_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut opt_dpath_info: [ipa_wdi_opt_dpath_info; 2] = [unsafe { core::mem::zeroed() }; 2];
    pub static mut ipa_wdi_ctx_list: [*mut ipa_wdi_context; 2] = [(core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_context); 2];
}
pub use __globals::opt_dpath_info;
use __globals::ipa_wdi_ctx_list;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_get_wdi_version: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_get_wdi_version ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_is_tx1_used: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_is_tx1_used ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_opt_dpath_ctrl_enabled: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_opt_dpath_ctrl_enabled ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_get_capabilities: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_get_capabilities ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_init_per_inst: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_init_per_inst ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_reg_intf_per_inst: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_reg_intf_per_inst ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_conn_pipes_per_inst: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_conn_pipes_per_inst ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_enable_pipes_per_inst: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_enable_pipes_per_inst ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_set_perf_profile_per_inst: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_set_perf_profile_per_inst ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_create_smmu_mapping_per_inst: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_create_smmu_mapping_per_inst ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_release_smmu_mapping_per_inst: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_release_smmu_mapping_per_inst ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_opt_dpath_register_flt_cb_per_inst: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_opt_dpath_register_flt_cb_per_inst ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_opt_dpath_register_flt_cb_per_inst_v2: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_opt_dpath_register_flt_cb_per_inst_v2 ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_opt_dpath_notify_flt_rsvd_per_inst: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_opt_dpath_notify_flt_rsvd_per_inst ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_opt_dpath_notify_flt_rlsd_per_inst: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_opt_dpath_notify_flt_rlsd_per_inst ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_opt_dpath_rsrv_filter_req: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_opt_dpath_rsrv_filter_req ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_opt_dpath_add_filter_req: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_opt_dpath_add_filter_req ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_opt_dpath_remove_filter_req: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_opt_dpath_remove_filter_req ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_opt_dpath_remove_all_filter_req: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_opt_dpath_remove_all_filter_req ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_opt_dpath_add_ctrl_filter_req: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_opt_dpath_add_ctrl_filter_req ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_opt_dpath_notify_ctrl_flt_rem_per_inst: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_opt_dpath_notify_ctrl_flt_rem_per_inst ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_opt_dpath_remove_ctrl_filter_req: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_opt_dpath_remove_ctrl_filter_req ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_opt_dpath_remove_all_ctrl_filter_req: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_opt_dpath_remove_all_ctrl_filter_req ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_opt_dpath_enable_clk_per_inst: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_opt_dpath_enable_clk_per_inst ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_opt_dpath_disable_clk_per_inst: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_opt_dpath_disable_clk_per_inst ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_cleanup_per_inst: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_cleanup_per_inst ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_dereg_intf_per_inst: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_dereg_intf_per_inst ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_disconn_pipes_per_inst: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_disconn_pipes_per_inst ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_disable_pipes_per_inst: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_disable_pipes_per_inst ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_get_outstanding_buffers: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_get_outstanding_buffers ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_cleanup: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_cleanup ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_reg_intf: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_reg_intf ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_dereg_intf: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_dereg_intf ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_conn_pipes: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_conn_pipes ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_disconn_pipes: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_disconn_pipes ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_enable_pipes: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_enable_pipes ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_disable_pipes: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_disable_pipes ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wdi_set_perf_profile: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wdi_set_perf_profile ; .previous");

// source line 127
unsafe extern "C" fn assign_hdl_for_inst(mut inst_id: i32) -> i32 {
    let mut hdl: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Assigning handle for instance id %d\n\0".as_ptr()) as *const u8), ((b"assign_hdl_for_inst\0".as_ptr()) as *const u8), (131 as i32), inst_id);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Assigning handle for instance id %d\n\0".as_ptr()) as *const u8), ((b"assign_hdl_for_inst\0".as_ptr()) as *const u8), (131 as i32), inst_id);
            }
        }
    }
    if ((inst_id) <= (((2 as i32)).wrapping_neg())) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d Invalid instance id %d\n\0".as_ptr()) as *const u8), ((b"assign_hdl_for_inst\0".as_ptr()) as *const u8), (133 as i32), inst_id) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Invalid instance id %d\n\0".as_ptr()) as *const u8), ((b"assign_hdl_for_inst\0".as_ptr()) as *const u8), (133 as i32), inst_id);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Invalid instance id %d\n\0".as_ptr()) as *const u8), ((b"assign_hdl_for_inst\0".as_ptr()) as *const u8), (133 as i32), inst_id);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    } else {
        if ((!((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((0 as i32)) as isize))).is_null()) && (((((inst_id) == (((1 as i32)).wrapping_neg()))) || ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((0 as i32)) as isize)))).inst_id) == (((1 as i32)).wrapping_neg())))))) {
            {
                { {
}
_printk(((b"\x013ipa_wdi %s:%d Invalid instance id %d\n\0".as_ptr()) as *const u8), ((b"assign_hdl_for_inst\0".as_ptr()) as *const u8), (138 as i32), inst_id) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Invalid instance id %d\n\0".as_ptr()) as *const u8), ((b"assign_hdl_for_inst\0".as_ptr()) as *const u8), (138 as i32), inst_id);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Invalid instance id %d\n\0".as_ptr()) as *const u8), ((b"assign_hdl_for_inst\0".as_ptr()) as *const u8), (138 as i32), inst_id);
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        } else {
            {
                hdl = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = hdl; let __nv = (__old).wrapping_add(1); hdl = __nv; __old }; }
                    if !(((hdl) < ((2 as i32)))) { break '__kf_loop_1; }
                    if (!(!((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize))).is_null())) {
                        break '__kf_loop_1;
                    }
                }
            }
        }
    }
    if ((hdl) == ((2 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d Already Maximum Instance Registered\n\0".as_ptr()) as *const u8), ((b"assign_hdl_for_inst\0".as_ptr()) as *const u8), (148 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Already Maximum Instance Registered\n\0".as_ptr()) as *const u8), ((b"assign_hdl_for_inst\0".as_ptr()) as *const u8), (148 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Already Maximum Instance Registered\n\0".as_ptr()) as *const u8), ((b"assign_hdl_for_inst\0".as_ptr()) as *const u8), (148 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return hdl;
}

// source line 155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_get_wdi_version() -> i32 {
    if !((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((0 as i32)) as isize))).is_null() {
        return (((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((0 as i32)) as isize)))).wdi_version) as i32);
    }
    return (2 as i32);
}

// source line 164
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_is_tx1_used() -> bool {
    if !((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((0 as i32)) as isize))).is_null() {
        return (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((0 as i32)) as isize)))).is_tx1_used;
    }
    return ((0 as i32)) != 0;
}

// source line 172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_opt_dpath_ctrl_enabled(mut hdl: u32) -> bool {
    return (atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).is_ctrl_cb_registered)) as *mut atomic_t)) as *const atomic_t))) != 0;
}

// source line 178
unsafe extern "C" fn ipa_wdi_pm_cb(mut p: *mut core::ffi::c_void, mut event: u32) {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d received pm event %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_pm_cb\0".as_ptr()) as *const u8), (180 as i32), event);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d received pm event %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_pm_cb\0".as_ptr()) as *const u8), (180 as i32), event);
            }
        }
    }
}

// source line 183
unsafe extern "C" fn ipa_wdi_ctrl_pm_cb(mut p: *mut core::ffi::c_void, mut event: u32) {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d received ctrl pm event %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_ctrl_pm_cb\0".as_ptr()) as *const u8), (185 as i32), event);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d received ctrl pm event %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_ctrl_pm_cb\0".as_ptr()) as *const u8), (185 as i32), event);
            }
        }
    }
    match ((event) as i128) {
        0 => '__kf_sw_1: {
            if (((!((atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).is_ctrl_cb_registered)) as *mut atomic_t)) as *const atomic_t))) != 0))) || (((((match (((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).clk_cb) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d clock cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_ctrl_pm_cb\0".as_ptr()) as *const u8), (190 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d clock cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_ctrl_pm_cb\0".as_ptr()) as *const u8), (190 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d clock cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_ctrl_pm_cb\0".as_ptr()) as *const u8), (190 as i32));
                            }
                        }
                    }
                }
            } else {
                ((((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).clk_cb).unwrap_unchecked())(((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).r#priv, ((1 as i32)) != 0);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 201
unsafe extern "C" fn ipa_wdi_commit_partial_hdr(mut hdr: *mut ipa_ioc_add_hdr, mut netdev_name: *const u8, mut hdr_info: *mut ipa_wdi_hdr_info) -> i32 {
    let mut i: i32 = 0 as i32;
    if (((((!(!(hdr).is_null()))) || ((!(!(hdr_info).is_null()))))) || ((!(!(netdev_name).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_commit_partial_hdr\0".as_ptr()) as *const u8), (209 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_commit_partial_hdr\0".as_ptr()) as *const u8), (209 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_commit_partial_hdr\0".as_ptr()) as *const u8), (209 as i32));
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
_printk(((b"\x013ipa_wdi %s:%d fail to add partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_commit_partial_hdr\0".as_ptr()) as *const u8), (230 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to add partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_commit_partial_hdr\0".as_ptr()) as *const u8), (230 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to add partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_commit_partial_hdr\0".as_ptr()) as *const u8), (230 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 245
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_get_capabilities(mut out: *mut ipa_wdi_capabilities_out_params) -> i32 {
    if ((out) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_capabilities_out_params))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d invalid params out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_get_capabilities\0".as_ptr()) as *const u8), (249 as i32), out) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d invalid params out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_get_capabilities\0".as_ptr()) as *const u8), (249 as i32), out);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d invalid params out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_get_capabilities\0".as_ptr()) as *const u8), (249 as i32), out);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(out)).num_of_instances = (((2 as i32)) as u8);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Wdi Capability: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_get_capabilities\0".as_ptr()) as *const u8), (254 as i32), (((*(out)).num_of_instances) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Wdi Capability: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_get_capabilities\0".as_ptr()) as *const u8), (254 as i32), (((*(out)).num_of_instances) as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 267
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_init_per_inst(mut r#in: *mut ipa_wdi_init_in_params, mut out: *mut ipa_wdi_init_out_params) -> i32 {
    let mut uc_ready_params: ipa_wdi_uc_ready_params = core::mem::zeroed::<ipa_wdi_uc_ready_params>();
    let mut smmu_in: ipa_smmu_in_params = core::mem::zeroed::<ipa_smmu_in_params>();
    let mut smmu_out: ipa_smmu_out_params = core::mem::zeroed::<ipa_smmu_out_params>();
    let mut hdl: i32 = 0 as i32;
    if (!(((!(r#in).is_null()) && (!(out).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_init_per_inst\0".as_ptr()) as *const u8), (276 as i32), r#in, out) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_init_per_inst\0".as_ptr()) as *const u8), (276 as i32), r#in, out);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_init_per_inst\0".as_ptr()) as *const u8), (276 as i32), r#in, out);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(r#in)).wdi_version) > ((((3 as i32)) as u32)))) || ((((*(r#in)).wdi_version) < ((0 as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d wrong wdi version: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_init_per_inst\0".as_ptr()) as *const u8), (281 as i32), (*(r#in)).wdi_version) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d wrong wdi version: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_init_per_inst\0".as_ptr()) as *const u8), (281 as i32), (*(r#in)).wdi_version);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d wrong wdi version: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_init_per_inst\0".as_ptr()) as *const u8), (281 as i32), (*(r#in)).wdi_version);
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    hdl = assign_hdl_for_inst((*(r#in)).inst_id);
    if ((hdl) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d Error assigning hdl\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_init_per_inst\0".as_ptr()) as *const u8), (287 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Error assigning hdl\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_init_per_inst\0".as_ptr()) as *const u8), (287 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Error assigning hdl\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_init_per_inst\0".as_ptr()) as *const u8), (287 as i32));
                }
            }
        }
        return hdl;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Assigned Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_init_per_inst\0".as_ptr()) as *const u8), (291 as i32), hdl);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Assigned Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_init_per_inst\0".as_ptr()) as *const u8), (291 as i32), hdl);
            }
        }
    }
    (*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((152u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((152u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_wdi_context);
    if (((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_context))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to alloc wdi ctx\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_init_per_inst\0".as_ptr()) as *const u8), (294 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to alloc wdi ctx\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_init_per_inst\0".as_ptr()) as *const u8), (294 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to alloc wdi ctx\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_init_per_inst\0".as_ptr()) as *const u8), (294 as i32));
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).lock)) as *mut mutex), ((b"&ipa_wdi_ctx_list[hdl]->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).clk_lock)) as *mut mutex), ((b"&ipa_wdi_ctx_list[hdl]->clk_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    init_completion((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_completion)) as *mut completion));
    INIT_LIST_HEAD((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).head_intf_list)) as *mut list_head));
    (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).inst_id = (*(r#in)).inst_id;
    (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version = (*(r#in)).wdi_version;
    ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).r#priv = (*(r#in)).r#priv;
    (uc_ready_params).notify = (*(r#in)).notify;
    (uc_ready_params).r#priv = (*(r#in)).r#priv;
    if ((ipa3_uc_reg_rdyCB((((&raw mut (uc_ready_params))) as *mut ipa_wdi_uc_ready_params))) != ((0 as i32))) {
        mutex_destroy((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).lock)) as *mut mutex));
        mutex_destroy((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).clk_lock)) as *mut mutex));
        kfree((((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize))) as *const core::ffi::c_void));
        (*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_context);
        return ((14 as i32)).wrapping_neg();
    }
    (*(out)).is_uC_ready = (uc_ready_params).is_uC_ready;
    if (((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).inst_id) == ((0 as i32)))) || ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).inst_id) == (((1 as i32)).wrapping_neg())))) {
        (smmu_in).smmu_client = (0 as u32);
    } else {
        (smmu_in).smmu_client = (((3 as i32)) as u32);
    }
    if (ipa_get_smmu_params((((&raw mut (smmu_in))) as *mut ipa_smmu_in_params), (((&raw mut (smmu_out))) as *mut ipa_smmu_out_params))) != 0 {
        (*(out)).is_smmu_enabled = ((0 as i32)) != 0;
    } else {
        (*(out)).is_smmu_enabled = (smmu_out).smmu_enable;
    }
    (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).is_smmu_enabled = (((*(out)).is_smmu_enabled) as u8);
    if ((((((((*(ipa3_ctx)).ipa_wdi2_over_gsi) as i32)) != 0) && (((ipa_get_wdi_version()) == ((1 as i32)))))) || ((((*(r#in)).wdi_version) >= ((((2 as i32)) as u32))))) {
        (*(out)).is_over_gsi = ((1 as i32)) != 0;
    } else {
        (*(out)).is_over_gsi = ((0 as i32)) != 0;
    }
    if (*(ipa3_ctx)).ipa_wdi_opt_dpath {
        (*(out)).opt_wdi_dpath = ((1 as i32)) != 0;
        (*(out)).opt_wdi_ctrl_dpath = ((1 as i32)) != 0;
    } else {
        (*(out)).opt_wdi_dpath = ((0 as i32)) != 0;
        (*(out)).opt_wdi_ctrl_dpath = ((0 as i32)) != 0;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d opt_wdi_dpath enabled: %d, hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_init_per_inst\0".as_ptr()) as *const u8), (343 as i32), (((*(out)).opt_wdi_dpath) as i32), hdl);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d opt_wdi_dpath enabled: %d, hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_init_per_inst\0".as_ptr()) as *const u8), (343 as i32), (((*(out)).opt_wdi_dpath) as i32), hdl);
            }
        }
    }
    (*(out)).hdl = ((hdl) as u32);
    return (0 as i32);
}

// source line 358
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_reg_intf_per_inst(mut r#in: *mut ipa_wdi_reg_intf_in_params) -> i32 {
    let mut hdr: *mut ipa_ioc_add_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_hdr);
    let mut new_intf: *mut ipa_wdi_intf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_intf_info);
    let mut entry: *mut ipa_wdi_intf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_intf_info);
    let mut tx: ipa_tx_intf = core::mem::zeroed::<ipa_tx_intf>();
    let mut rx: ipa_rx_intf = core::mem::zeroed::<ipa_rx_intf>();
    let mut tx_prop: [ipa_ioc_tx_intf_prop; 2] = core::mem::zeroed::<[ipa_ioc_tx_intf_prop; 2]>();
    let mut rx_prop: [ipa_ioc_rx_intf_prop; 2] = core::mem::zeroed::<[ipa_ioc_rx_intf_prop; 2]>();
    let mut len: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_alloc_hdr: {
        '__lbl_fail_commit_hdr: {
            ret = (0 as i32);
            if ((r#in) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_reg_intf_in_params))) {
                {
                    { {
}
_printk(((b"\x013ipa_wdi %s:%d invalid params in=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (372 as i32), r#in) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d invalid params in=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (372 as i32), r#in);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d invalid params in=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (372 as i32), r#in);
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if (((((*(r#in)).hdl) < ((0 as u32)))) || ((((*(r#in)).hdl) >= ((((2 as i32)) as u32))))) {
                {
                    { {
}
_printk(((b"\x013ipa_wdi %s:%d Invalid handle =%d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (377 as i32), (*(r#in)).hdl) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Invalid handle =%d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (377 as i32), (*(r#in)).hdl);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Invalid handle =%d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (377 as i32), (*(r#in)).hdl);
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if (!(!((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize))).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa_wdi %s:%d wdi ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (382 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d wdi ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (382 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d wdi ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (382 as i32));
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            if (((((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).wdi_version) >= ((0 as u32)))) && ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).wdi_version) < ((((2 as i32)) as u32)))))) && ((((*(r#in)).hdl) > ((0 as u32))))) {
                {
                    { {
}
_printk(((b"\x013ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (390 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).wdi_version) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (390 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).wdi_version);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (390 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).wdi_version);
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d register interface for netdev %s\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (395 as i32), (*(r#in)).netdev_name);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d register interface for netdev %s\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (395 as i32), (*(r#in)).netdev_name);
                    }
                }
            }
            mutex_lock((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).lock)) as *mut mutex));
            {
                entry = { {
}
((((((((*((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).head_intf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_wdi_intf_info) };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa_wdi_intf_info = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_wdi_intf_info) }; entry = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).head_intf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if ((strcmp((((((&raw mut (*(entry)).netdev_name)) as *mut u8)) as *const u8), (*(r#in)).netdev_name)) == ((0 as i32))) {
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d intf was added before.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (400 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d intf was added before.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (400 as i32));
                                }
                            }
                        }
                        mutex_unlock((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).lock)) as *mut mutex));
                        return (0 as i32);
                    }
                }
            }
            if ((((((((*(ipa3_ctx)).ipa_wdi3_over_gsi) as i32)) != 0) && (((((*(r#in)).is_tx1_used) as i32)) != 0))) && ((!((*(ipa3_ctx)).is_wdi3_tx1_needed)))) {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d tx1 reg intr not sprtd, adng it to default pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (408 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d tx1 reg intr not sprtd, adng it to default pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (408 as i32));
                        }
                    }
                }
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d intf was not added before, proceed.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (411 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d intf was not added before, proceed.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (411 as i32));
                    }
                }
            }
            new_intf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_wdi_intf_info);
            if ((new_intf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_intf_info))) {
                {
                    { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to alloc new intf\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (414 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to alloc new intf\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (414 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to alloc new intf\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (414 as i32));
                        }
                    }
                }
                mutex_unlock((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).lock)) as *mut mutex));
                return ((12 as i32)).wrapping_neg();
            }
            INIT_LIST_HEAD((((&raw mut (*(new_intf)).link)) as *mut list_head));
            sized_strscpy((((&raw mut (*(new_intf)).netdev_name)) as *mut u8), (*(r#in)).netdev_name, (32 as u64));
            (*(new_intf)).hdr_len = ((*((((&raw mut (*(r#in)).hdr_info)) as *mut ipa_wdi_hdr_info)).wrapping_offset(((0 as i32)) as isize))).hdr_len;
            if (*(ipa3_ctx)).ipa_wdi_opt_dpath {
                ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((*(r#in)).hdl) as isize))).hdr_len = (((*(new_intf)).hdr_len) as u32);
            }
            len = (((620 as u64)) as u32);
            hdr = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut ipa_ioc_add_hdr);
            if ((hdr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_hdr))) {
                {
                    { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to alloc %d bytes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (430 as i32), len) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to alloc %d bytes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (430 as i32), len);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to alloc %d bytes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (430 as i32), len);
                        }
                    }
                }
                ret = ((14 as i32)).wrapping_neg();
                break '__lbl_fail_alloc_hdr;
            }
            if (ipa_wdi_commit_partial_hdr(hdr, (*(r#in)).netdev_name, (((&raw mut (*(r#in)).hdr_info)) as *mut ipa_wdi_hdr_info))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to commit partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (436 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to commit partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (436 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to commit partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (436 as i32));
                        }
                    }
                }
                ret = ((14 as i32)).wrapping_neg();
                break '__lbl_fail_commit_hdr;
            }
            (*((((&raw mut (*(new_intf)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((0 as i32)) as isize))).hdr_hdl;
            (*((((&raw mut (*(new_intf)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((1 as i32)) as isize))).hdr_hdl;
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d IPv4 hdr hdl: %d IPv6 hdr hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (444 as i32), ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((0 as i32)) as isize))).hdr_hdl, ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((1 as i32)) as isize))).hdr_hdl);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d IPv4 hdr hdl: %d IPv6 hdr hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (444 as i32), ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((0 as i32)) as isize))).hdr_hdl, ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((1 as i32)) as isize))).hdr_hdl);
                    }
                }
            }
            (tx).num_props = (((2 as i32)) as u32);
            (tx).prop = (((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop);
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Setting tx/rx props\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (449 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Setting tx/rx props\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (449 as i32));
                    }
                }
            }
            memset((((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)) as *mut core::ffi::c_void), (0 as i32), (400u64));
            ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).ip = (0 as u32);
            if (*(ipa3_get_ctx())).ipa_wdi3_over_gsi {
                if ((((((*(r#in)).is_tx1_used) as i32)) != 0) && (((((*(ipa3_ctx)).is_wdi3_tx1_needed) as i32)) != 0)) {
                    ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).dst_pipe = (((119 as i32)) as u32);
                } else {
                    if (((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).inst_id) == ((0 as i32)))) || ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).inst_id) == (((1 as i32)).wrapping_neg())))) {
                        ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).dst_pipe = (((13 as i32)) as u32);
                    } else {
                        ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).dst_pipe = (((17 as i32)) as u32);
                    }
                }
            } else {
                ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).dst_pipe = (((11 as i32)) as u32);
            }
            ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).alt_dst_pipe = (*(r#in)).alt_dst_pipe;
            ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).hdr_l2_type = ((*((((&raw mut (*(r#in)).hdr_info)) as *mut ipa_wdi_hdr_info)).wrapping_offset(((0 as i32)) as isize))).hdr_type;
            sized_strscpy((((&raw mut ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).hdr_name)) as *mut u8), (((((&raw mut ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((0 as i32)) as isize))).name)) as *mut u8)) as *const u8), (32 as u64));
            ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).ip = (((1 as i32)) as u32);
            if (*(ipa3_get_ctx())).ipa_wdi3_over_gsi {
                if ((((((*(r#in)).is_tx1_used) as i32)) != 0) && (((((*(ipa3_ctx)).is_wdi3_tx1_needed) as i32)) != 0)) {
                    ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).dst_pipe = (((119 as i32)) as u32);
                } else {
                    if (((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).inst_id) == ((0 as i32)))) || ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).inst_id) == (((1 as i32)).wrapping_neg())))) {
                        ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).dst_pipe = (((13 as i32)) as u32);
                    } else {
                        ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).dst_pipe = (((17 as i32)) as u32);
                    }
                }
            } else {
                ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).dst_pipe = (((11 as i32)) as u32);
            }
            ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).alt_dst_pipe = (*(r#in)).alt_dst_pipe;
            ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).hdr_l2_type = ((*((((&raw mut (*(r#in)).hdr_info)) as *mut ipa_wdi_hdr_info)).wrapping_offset(((1 as i32)) as isize))).hdr_type;
            sized_strscpy((((&raw mut ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).hdr_name)) as *mut u8), (((((&raw mut ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((1 as i32)) as isize))).name)) as *mut u8)) as *const u8), (32 as u64));
            (rx).num_props = (((2 as i32)) as u32);
            (rx).prop = (((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop);
            memset((((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)) as *mut core::ffi::c_void), (0 as i32), (328u64));
            ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).ip = (0 as u32);
            if (((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).wdi_version) >= ((((2 as i32)) as u32))) {
                if (((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).inst_id) == ((0 as i32)))) || ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).inst_id) == (((1 as i32)).wrapping_neg())))) {
                    ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).src_pipe = (((12 as i32)) as u32);
                } else {
                    ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).src_pipe = (((14 as i32)) as u32);
                }
            } else {
                ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).src_pipe = (((10 as i32)) as u32);
            }
            ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).hdr_l2_type = ((*((((&raw mut (*(r#in)).hdr_info)) as *mut ipa_wdi_hdr_info)).wrapping_offset(((0 as i32)) as isize))).hdr_type;
            if ((*(r#in)).is_meta_data_valid) != 0 {
                { let __lp = ((&raw mut (((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).attrib).attrib_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16384 as u64)) as u32))); *__lp = __nv; __nv };
                (((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).attrib).meta_data = (*(r#in)).meta_data;
                (((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).attrib).meta_data_mask = (*(r#in)).meta_data_mask;
            }
            ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).ip = (((1 as i32)) as u32);
            if (((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).wdi_version) >= ((((2 as i32)) as u32))) {
                if (((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).inst_id) == ((0 as i32)))) || ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).inst_id) == (((1 as i32)).wrapping_neg())))) {
                    ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).src_pipe = (((12 as i32)) as u32);
                } else {
                    ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).src_pipe = (((14 as i32)) as u32);
                }
            } else {
                ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).src_pipe = (((10 as i32)) as u32);
            }
            ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).hdr_l2_type = ((*((((&raw mut (*(r#in)).hdr_info)) as *mut ipa_wdi_hdr_info)).wrapping_offset(((1 as i32)) as isize))).hdr_type;
            if ((*(r#in)).is_meta_data_valid) != 0 {
                { let __lp = ((&raw mut (((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).attrib).attrib_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16384 as u64)) as u32))); *__lp = __nv; __nv };
                (((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).attrib).meta_data = (*(r#in)).meta_data;
                (((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).attrib).meta_data_mask = (*(r#in)).meta_data_mask;
            }
            if (ipa_register_intf((*(r#in)).netdev_name, (((((&raw mut (tx))) as *mut ipa_tx_intf)) as *const ipa_tx_intf), (((((&raw mut (rx))) as *mut ipa_rx_intf)) as *const ipa_rx_intf))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to add interface prop\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (519 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to add interface prop\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (519 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to add interface prop\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (519 as i32));
                        }
                    }
                }
                ret = ((14 as i32)).wrapping_neg();
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Done Register Interface\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (522 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Done Register Interface\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf_per_inst\0".as_ptr()) as *const u8), (522 as i32));
                    }
                }
            }
            list_add((((&raw mut (*(new_intf)).link)) as *mut list_head), (((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).head_intf_list)) as *mut list_head));
            init_completion((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).wdi_completion)) as *mut completion));
            kfree(((hdr) as *const core::ffi::c_void));
            mutex_unlock((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).lock)) as *mut mutex));
            return (0 as i32);
        } // label: fail_commit_hdr
        kfree(((hdr) as *const core::ffi::c_void));
    } // label: fail_alloc_hdr
    kfree(((new_intf) as *const core::ffi::c_void));
    mutex_unlock((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 549
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_conn_pipes_per_inst(mut r#in: *mut ipa_wdi_conn_in_params, mut out: *mut ipa_wdi_conn_out_params) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut pm_params: ipa_pm_register_params = core::mem::zeroed::<ipa_pm_register_params>();
    let mut pm_params1: ipa_pm_register_params = core::mem::zeroed::<ipa_pm_register_params>();
    let mut in_tx: ipa_wdi_in_params = core::mem::zeroed::<ipa_wdi_in_params>();
    let mut in_rx: ipa_wdi_in_params = core::mem::zeroed::<ipa_wdi_in_params>();
    let mut out_tx: ipa_wdi_out_params = core::mem::zeroed::<ipa_wdi_out_params>();
    let mut out_rx: ipa_wdi_out_params = core::mem::zeroed::<ipa_wdi_out_params>();
    let mut ipa_ep_idx_tx1: i32 = 0 as i32;
    '__lbl_fail_setup_sys_pipe: {
        '__lbl_fail_ctrl_pm_register: {
            '__lbl_fail_connect_pipe: {
                '__lbl_fail: {
                    ret = (0 as i32);
                    ipa_ep_idx_tx1 = ((1 as i32)).wrapping_neg();
                    if (!(((!(r#in).is_null()) && (!(out).is_null())))) {
                        {
                            { {
}
_printk(((b"\x013ipa_wdi %s:%d empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (561 as i32), r#in, out) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (561 as i32), r#in, out);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (561 as i32), r#in, out);
                                }
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                    if (((((*(r#in)).hdl) < ((0 as u32)))) || ((((*(r#in)).hdl) >= ((((2 as i32)) as u32))))) {
                        {
                            { {
}
_printk(((b"\x013ipa_wdi %s:%d Invalid handle %d \n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (566 as i32), (*(r#in)).hdl) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Invalid handle %d \n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (566 as i32), (*(r#in)).hdl);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Invalid handle %d \n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (566 as i32), (*(r#in)).hdl);
                                }
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                    if (!(!((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize))).is_null())) {
                        {
                            { {
}
_printk(((b"\x013ipa_wdi %s:%d wdi ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (571 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d wdi ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (571 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d wdi ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (571 as i32));
                                }
                            }
                        }
                        return ((1 as i32)).wrapping_neg();
                    }
                    if (((((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).wdi_version) >= ((0 as u32)))) && ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).wdi_version) < ((((2 as i32)) as u32)))))) && ((((*(r#in)).hdl) > ((0 as u32))))) {
                        {
                            { {
}
_printk(((b"\x013ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (579 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).wdi_version) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (579 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).wdi_version);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (579 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).wdi_version);
                                }
                            }
                        }
                        return ((1 as i32)).wrapping_neg();
                    }
                    if (((((*(r#in)).num_sys_pipe_needed) as i32)) > ((3 as i32))) {
                        {
                            { {
}
_printk(((b"\x013ipa_wdi %s:%d ipa can only support up to %d sys pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (585 as i32), (3 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d ipa can only support up to %d sys pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (585 as i32), (3 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d ipa can only support up to %d sys pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (585 as i32), (3 as i32));
                                }
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                    (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).num_sys_pipe_needed = (*(r#in)).num_sys_pipe_needed;
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d number of sys pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (589 as i32), (((*(r#in)).num_sys_pipe_needed) as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d number of sys pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (589 as i32), (((*(r#in)).num_sys_pipe_needed) as i32));
                            }
                        }
                    }
                    ipa_ep_idx_tx1 = ipa_get_ep_mapping((((119 as i32)) as u32));
                    if ((((((ipa_ep_idx_tx1) != (((1 as i32)).wrapping_neg()))) && (((ipa_ep_idx_tx1) < ((31 as i32)))))) && (((((*(ipa3_ctx)).is_wdi3_tx1_needed) as i32)) != 0)) {
                        (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).is_tx1_used = (*(r#in)).is_tx1_used;
                    } else {
                        (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).is_tx1_used = ((0 as i32)) != 0;
                    }
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d number of sys pipe %d,Tx1 asked=%d,Tx1 supported=%d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (599 as i32), (((*(r#in)).num_sys_pipe_needed) as i32), (((*(r#in)).is_tx1_used) as i32), (((*(ipa3_ctx)).is_wdi3_tx1_needed) as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d number of sys pipe %d,Tx1 asked=%d,Tx1 supported=%d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (599 as i32), (((*(r#in)).num_sys_pipe_needed) as i32), (((*(r#in)).is_tx1_used) as i32), (((*(ipa3_ctx)).is_wdi3_tx1_needed) as i32));
                            }
                        }
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((((*(r#in)).num_sys_pipe_needed) as i32)))) { break '__kf_loop_1; }
                            ret = ipa_setup_sys_pipe((((((((&raw mut (*(r#in)).sys_in)) as *mut ipa_sys_connect_params)).wrapping_offset((i) as isize))) as *mut ipa_sys_connect_params), (((((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).sys_pipe_hdl)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32));
                            if (ret) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to setup sys pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (606 as i32), i) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to setup sys pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (606 as i32), i);
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to setup sys pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (606 as i32), i);
                                        }
                                    }
                                }
                                ret = ((14 as i32)).wrapping_neg();
                                break '__lbl_fail_setup_sys_pipe;
                            }
                        }
                    }
                    memset((((((&raw mut (pm_params))) as *mut ipa_pm_register_params)) as *mut core::ffi::c_void), (0 as i32), (32u64));
                    if (((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).inst_id) == ((0 as i32)))) || ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).inst_id) == (((1 as i32)).wrapping_neg())))) {
                        (pm_params).name = ((b"wdi\0".as_ptr()) as *const u8);
                    } else {
                        (pm_params).name = ((b"wdi1\0".as_ptr()) as *const u8);
                    }
                    (pm_params).callback = Some(ipa_wdi_pm_cb);
                    (pm_params).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                    (pm_params).group = (0 as u32);
                    if (ipa_pm_register((((&raw mut (pm_params))) as *mut ipa_pm_register_params), (((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).ipa_pm_hdl)) as *mut u32))) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to register ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (621 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to register ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (621 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to register ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (621 as i32));
                                }
                            }
                        }
                        ret = ((14 as i32)).wrapping_neg();
                        break '__lbl_fail_setup_sys_pipe;
                    }
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d PM handle Registered\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (625 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d PM handle Registered\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (625 as i32));
                            }
                        }
                    }
                    ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((*(r#in)).hdl) as isize))).ipa_pm_hdl = (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).ipa_pm_hdl;
                    if (atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((*(r#in)).hdl) as isize))).is_ctrl_cb_registered)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                        memset((((((&raw mut (pm_params1))) as *mut ipa_pm_register_params)) as *mut core::ffi::c_void), (0 as i32), (32u64));
                        if (((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).inst_id) == ((0 as i32)))) || ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).inst_id) == (((1 as i32)).wrapping_neg())))) {
                            (pm_params1).name = ((b"wdi_ctrl\0".as_ptr()) as *const u8);
                        } else {
                            (pm_params1).name = ((b"wdi1_ctrl\0".as_ptr()) as *const u8);
                        }
                        (pm_params1).callback = Some(ipa_wdi_ctrl_pm_cb);
                        (pm_params1).user_data = (*(r#in)).r#priv;
                        (pm_params1).group = (0 as u32);
                        if (ipa_pm_register((((&raw mut (pm_params1))) as *mut ipa_pm_register_params), (((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).ipa_pm_hdl_ctrl)) as *mut u32))) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to register ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (638 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to register ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (638 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to register ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (638 as i32));
                                    }
                                }
                            }
                            ret = ((14 as i32)).wrapping_neg();
                            break '__lbl_fail_ctrl_pm_register;
                        }
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d CTRL PM handle Registered\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (642 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d CTRL PM handle Registered\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (642 as i32));
                                }
                            }
                        }
                        ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((*(r#in)).hdl) as isize))).ipa_pm_hdl_ctrl = (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).ipa_pm_hdl_ctrl;
                    }
                    if (((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).wdi_version) >= ((((2 as i32)) as u32))) {
                        if (ipa3_conn_wdi3_pipes(r#in, out, (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).wdi_notify)) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to setup wdi pipes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (649 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to setup wdi pipes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (649 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to setup wdi pipes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (649 as i32));
                                    }
                                }
                            }
                            ret = ((14 as i32)).wrapping_neg();
                            break '__lbl_fail_connect_pipe;
                        }
                    } else {
                        memset((((((&raw mut (in_tx))) as *mut ipa_wdi_in_params)) as *mut core::ffi::c_void), (0 as i32), (360u64));
                        memset((((((&raw mut (in_rx))) as *mut ipa_wdi_in_params)) as *mut core::ffi::c_void), (0 as i32), (360u64));
                        memset((((((&raw mut (out_tx))) as *mut ipa_wdi_out_params)) as *mut core::ffi::c_void), (0 as i32), (16u64));
                        memset((((((&raw mut (out_rx))) as *mut ipa_wdi_out_params)) as *mut core::ffi::c_void), (0 as i32), (16u64));
                        (in_rx).wdi_notify = (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).wdi_notify;
                        if (((((*(r#in)).is_smmu_enabled) as i32)) == ((0 as i32))) {
                            ((in_rx).sys).ipa_ep_cfg = (((*(r#in)).u_rx).rx).ipa_ep_cfg;
                            ((in_rx).sys).client = (((*(r#in)).u_rx).rx).client;
                            ((in_rx).sys).notify = (*(r#in)).notify;
                            ((in_rx).sys).r#priv = (*(r#in)).r#priv;
                            (in_rx).smmu_enabled = (*(r#in)).is_smmu_enabled;
                            (((in_rx).u).ul).rdy_ring_base_pa = (((*(r#in)).u_rx).rx).transfer_ring_base_pa;
                            (((in_rx).u).ul).rdy_ring_size = (((*(r#in)).u_rx).rx).transfer_ring_size;
                            (((in_rx).u).ul).rdy_ring_rp_pa = (((*(r#in)).u_rx).rx).transfer_ring_doorbell_pa;
                            (((in_rx).u).ul).rdy_comp_ring_base_pa = (((*(r#in)).u_rx).rx).event_ring_base_pa;
                            (((in_rx).u).ul).rdy_comp_ring_wp_pa = (((*(r#in)).u_rx).rx).event_ring_doorbell_pa;
                            (((in_rx).u).ul).rdy_comp_ring_size = (((*(r#in)).u_rx).rx).event_ring_size;
                            (((in_rx).u).ul).is_txr_rn_db_pcie_addr = (((*(r#in)).u_rx).rx).is_txr_rn_db_pcie_addr;
                            (((in_rx).u).ul).is_evt_rn_db_pcie_addr = (((*(r#in)).u_rx).rx).is_evt_rn_db_pcie_addr;
                            if (ipa_connect_wdi_pipe((((&raw mut (in_rx))) as *mut ipa_wdi_in_params), (((&raw mut (out_rx))) as *mut ipa_wdi_out_params))) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to setup rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (685 as i32)) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to setup rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (685 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to setup rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (685 as i32));
                                        }
                                    }
                                }
                                ret = ((14 as i32)).wrapping_neg();
                                break '__lbl_fail_connect_pipe;
                            }
                            (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).rx_pipe_hdl = (out_rx).clnt_hdl;
                            (*(out)).rx_uc_db_pa = (out_rx).uc_door_bell_pa;
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d rx uc db pa: 0x%pad\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (691 as i32), (((&raw mut (*(out)).rx_uc_db_pa)) as *mut u64));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d rx uc db pa: 0x%pad\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (691 as i32), (((&raw mut (*(out)).rx_uc_db_pa)) as *mut u64));
                                    }
                                }
                            }
                            ((in_tx).sys).ipa_ep_cfg = (((*(r#in)).u_tx).tx).ipa_ep_cfg;
                            ((in_tx).sys).client = (((*(r#in)).u_tx).tx).client;
                            (in_tx).smmu_enabled = (*(r#in)).is_smmu_enabled;
                            (((in_tx).u).dl).comp_ring_base_pa = (((*(r#in)).u_tx).tx).transfer_ring_base_pa;
                            (((in_tx).u).dl).comp_ring_size = (((*(r#in)).u_tx).tx).transfer_ring_size;
                            (((in_tx).u).dl).ce_ring_base_pa = (((*(r#in)).u_tx).tx).event_ring_base_pa;
                            (((in_tx).u).dl).ce_door_bell_pa = (((*(r#in)).u_tx).tx).event_ring_doorbell_pa;
                            (((in_tx).u).dl).ce_ring_size = (((*(r#in)).u_tx).tx).event_ring_size;
                            (((in_tx).u).dl).num_tx_buffers = (((((*(r#in)).u_tx).tx).num_pkt_buffers) as u32);
                            (((in_tx).u).dl).is_txr_rn_db_pcie_addr = (((*(r#in)).u_tx).tx).is_txr_rn_db_pcie_addr;
                            (((in_tx).u).dl).is_evt_rn_db_pcie_addr = (((*(r#in)).u_tx).tx).is_evt_rn_db_pcie_addr;
                            if (ipa_connect_wdi_pipe((((&raw mut (in_tx))) as *mut ipa_wdi_in_params), (((&raw mut (out_tx))) as *mut ipa_wdi_out_params))) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to setup tx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (714 as i32)) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to setup tx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (714 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to setup tx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (714 as i32));
                                        }
                                    }
                                }
                                ret = ((14 as i32)).wrapping_neg();
                                break '__lbl_fail;
                            }
                            (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).tx_pipe_hdl = (out_tx).clnt_hdl;
                            (*(out)).tx_uc_db_pa = (out_tx).uc_door_bell_pa;
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d tx uc db pa: 0x%pad\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (720 as i32), (((&raw mut (*(out)).tx_uc_db_pa)) as *mut u64));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d tx uc db pa: 0x%pad\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (720 as i32), (((&raw mut (*(out)).tx_uc_db_pa)) as *mut u64));
                                    }
                                }
                            }
                        } else {
                            ((in_rx).sys).ipa_ep_cfg = (((*(r#in)).u_rx).rx_smmu).ipa_ep_cfg;
                            ((in_rx).sys).client = (((*(r#in)).u_rx).rx_smmu).client;
                            ((in_rx).sys).notify = (*(r#in)).notify;
                            ((in_rx).sys).r#priv = (*(r#in)).r#priv;
                            (in_rx).smmu_enabled = (*(r#in)).is_smmu_enabled;
                            (((in_rx).u).ul_smmu).rdy_ring = (((*(r#in)).u_rx).rx_smmu).transfer_ring_base;
                            (((in_rx).u).ul_smmu).rdy_ring_size = (((*(r#in)).u_rx).rx_smmu).transfer_ring_size;
                            (((in_rx).u).ul_smmu).rdy_ring_rp_pa = (((*(r#in)).u_rx).rx_smmu).transfer_ring_doorbell_pa;
                            (((in_rx).u).ul_smmu).rdy_comp_ring = (((*(r#in)).u_rx).rx_smmu).event_ring_base;
                            (((in_rx).u).ul_smmu).rdy_comp_ring_wp_pa = (((*(r#in)).u_rx).rx_smmu).event_ring_doorbell_pa;
                            (((in_rx).u).ul_smmu).rdy_comp_ring_size = (((*(r#in)).u_rx).rx_smmu).event_ring_size;
                            (((in_rx).u).ul_smmu).is_txr_rn_db_pcie_addr = (((*(r#in)).u_rx).rx_smmu).is_txr_rn_db_pcie_addr;
                            (((in_rx).u).ul_smmu).is_evt_rn_db_pcie_addr = (((*(r#in)).u_rx).rx_smmu).is_evt_rn_db_pcie_addr;
                            if (ipa_connect_wdi_pipe((((&raw mut (in_rx))) as *mut ipa_wdi_in_params), (((&raw mut (out_rx))) as *mut ipa_wdi_out_params))) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to setup rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (745 as i32)) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to setup rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (745 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to setup rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (745 as i32));
                                        }
                                    }
                                }
                                ret = ((14 as i32)).wrapping_neg();
                                break '__lbl_fail_connect_pipe;
                            }
                            (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).rx_pipe_hdl = (out_rx).clnt_hdl;
                            (*(out)).rx_uc_db_pa = (out_rx).uc_door_bell_pa;
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d rx uc db pa: 0x%pad\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (751 as i32), (((&raw mut (*(out)).rx_uc_db_pa)) as *mut u64));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d rx uc db pa: 0x%pad\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (751 as i32), (((&raw mut (*(out)).rx_uc_db_pa)) as *mut u64));
                                    }
                                }
                            }
                            ((in_tx).sys).ipa_ep_cfg = (((*(r#in)).u_tx).tx_smmu).ipa_ep_cfg;
                            ((in_tx).sys).client = (((*(r#in)).u_tx).tx_smmu).client;
                            (in_tx).smmu_enabled = (*(r#in)).is_smmu_enabled;
                            (((in_tx).u).dl_smmu).comp_ring = (((*(r#in)).u_tx).tx_smmu).transfer_ring_base;
                            (((in_tx).u).dl_smmu).comp_ring_size = (((*(r#in)).u_tx).tx_smmu).transfer_ring_size;
                            (((in_tx).u).dl_smmu).ce_ring = (((*(r#in)).u_tx).tx_smmu).event_ring_base;
                            (((in_tx).u).dl_smmu).ce_door_bell_pa = (((*(r#in)).u_tx).tx_smmu).event_ring_doorbell_pa;
                            (((in_tx).u).dl_smmu).ce_ring_size = (((*(r#in)).u_tx).tx_smmu).event_ring_size;
                            (((in_tx).u).dl_smmu).num_tx_buffers = (((((*(r#in)).u_tx).tx_smmu).num_pkt_buffers) as u32);
                            (((in_tx).u).dl_smmu).is_txr_rn_db_pcie_addr = (((*(r#in)).u_tx).tx_smmu).is_txr_rn_db_pcie_addr;
                            (((in_tx).u).dl_smmu).is_evt_rn_db_pcie_addr = (((*(r#in)).u_tx).tx_smmu).is_evt_rn_db_pcie_addr;
                            if (ipa_connect_wdi_pipe((((&raw mut (in_tx))) as *mut ipa_wdi_in_params), (((&raw mut (out_tx))) as *mut ipa_wdi_out_params))) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to setup tx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (774 as i32)) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to setup tx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (774 as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to setup tx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (774 as i32));
                                        }
                                    }
                                }
                                ret = ((14 as i32)).wrapping_neg();
                                break '__lbl_fail;
                            }
                            (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).tx_pipe_hdl = (out_tx).clnt_hdl;
                            (*(out)).tx_uc_db_pa = (out_tx).uc_door_bell_pa;
                            ret = ipa_pm_associate_ipa_cons_to_client((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).ipa_pm_hdl, ((in_tx).sys).client);
                            if (ret) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to associate cons with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (783 as i32), ret) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to associate cons with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (783 as i32), ret);
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to associate cons with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (783 as i32), ret);
                                        }
                                    }
                                }
                                break '__lbl_fail;
                            }
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d tx uc db pa: 0x%pad\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (786 as i32), (((&raw mut (*(out)).tx_uc_db_pa)) as *mut u64));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d tx uc db pa: 0x%pad\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (786 as i32), (((&raw mut (*(out)).tx_uc_db_pa)) as *mut u64));
                                    }
                                }
                            }
                        }
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d conn pipes done\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (788 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d conn pipes done\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes_per_inst\0".as_ptr()) as *const u8), (788 as i32));
                                }
                            }
                        }
                    }
                    if (*(ipa3_ctx)).ipa_wdi_opt_dpath {
                        if (((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).wdi_version) >= ((((2 as i32)) as u32))) {
                            if (((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).inst_id) == ((0 as i32)))) || ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).inst_id) == (((1 as i32)).wrapping_neg())))) {
                                ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((*(r#in)).hdl) as isize))).ipa_ep_idx_rx = ipa_get_ep_mapping((((12 as i32)) as u32));
                                ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((*(r#in)).hdl) as isize))).ipa_ep_idx_tx = ipa_get_ep_mapping((((13 as i32)) as u32));
                            } else {
                                ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((*(r#in)).hdl) as isize))).ipa_ep_idx_rx = ipa_get_ep_mapping((((14 as i32)) as u32));
                                ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((*(r#in)).hdl) as isize))).ipa_ep_idx_tx = ipa_get_ep_mapping((((17 as i32)) as u32));
                            }
                        } else {
                            ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((*(r#in)).hdl) as isize))).ipa_ep_idx_rx = ipa_get_ep_mapping((((10 as i32)) as u32));
                            ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((*(r#in)).hdl) as isize))).ipa_ep_idx_tx = ipa_get_ep_mapping((((11 as i32)) as u32));
                        }
                    }
                    return (0 as i32);
                } // label: fail
                ipa_disconnect_wdi_pipe((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).rx_pipe_hdl);
            } // label: fail_connect_pipe
            ipa_pm_deregister((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).ipa_pm_hdl);
            if (atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((*(r#in)).hdl) as isize))).is_ctrl_cb_registered)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                ipa_pm_deregister((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).ipa_pm_hdl_ctrl);
            }
        } // label: fail_ctrl_pm_register
        ipa_pm_deregister((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).ipa_pm_hdl);
    } // label: fail_setup_sys_pipe
    {
        j = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < (i))) { break '__kf_loop_2; }
            ipa_teardown_sys_pipe((*((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((*(r#in)).hdl) as isize)))).sys_pipe_hdl)) as *mut u32)).wrapping_offset((j) as isize)));
        }
    }
    return ret;
    0 as i32
}

// source line 837
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_enable_pipes_per_inst(mut hdl: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ipa_ep_idx_tx: i32 = 0 as i32;
    let mut ipa_ep_idx_rx: i32 = 0 as i32;
    let mut ipa_ep_idx_tx1: i32 = ((1 as i32)).wrapping_neg();
    if ((((hdl) < ((0 as u32)))) || (((hdl) >= ((((2 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d Invalid handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (844 as i32), hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Invalid handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (844 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Invalid handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (844 as i32), hdl);
                }
            }
        }
    }
    if (!(!((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize))).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (848 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (848 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (848 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (((((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) >= ((0 as u32)))) && ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) < ((((2 as i32)) as u32)))))) && (((hdl) > ((0 as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (856 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (856 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (856 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version);
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) >= ((((2 as i32)) as u32))) {
        if (((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).inst_id) == ((0 as i32)))) || ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).inst_id) == (((1 as i32)).wrapping_neg())))) {
            ipa_ep_idx_rx = ipa_get_ep_mapping((((12 as i32)) as u32));
            ipa_ep_idx_tx = ipa_get_ep_mapping((((13 as i32)) as u32));
        } else {
            ipa_ep_idx_rx = ipa_get_ep_mapping((((14 as i32)) as u32));
            ipa_ep_idx_tx = ipa_get_ep_mapping((((17 as i32)) as u32));
        }
        if (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).is_tx1_used {
            ipa_ep_idx_tx1 = ipa_get_ep_mapping((((119 as i32)) as u32));
        }
    } else {
        ipa_ep_idx_rx = ipa_get_ep_mapping((((10 as i32)) as u32));
        ipa_ep_idx_tx = ipa_get_ep_mapping((((11 as i32)) as u32));
    }
    if ((((ipa_ep_idx_tx) <= ((0 as i32)))) || (((ipa_ep_idx_rx) <= ((0 as i32))))) {
        return ((14 as i32)).wrapping_neg();
    }
    ret = ipa_pm_activate_sync((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).ipa_pm_hdl);
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to activate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (880 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to activate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (880 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to activate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (880 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Enable WDI pipes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (883 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Enable WDI pipes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (883 as i32));
            }
        }
    }
    if (((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) >= ((((2 as i32)) as u32))) {
        if (ipa3_enable_wdi3_pipes(ipa_ep_idx_tx, ipa_ep_idx_rx, ipa_ep_idx_tx1)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to enable wdi pipes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (887 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to enable wdi pipes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (887 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to enable wdi pipes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (887 as i32));
                    }
                }
            }
            {
                let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
                let mut ret: i32 = 0 as i32;
                snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d fail to enable wdi pipes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (888 as i32));
                ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
            }
            return ((14 as i32)).wrapping_neg();
        }
    } else {
        if (((((((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).tx_pipe_hdl) >= ((((31 as i32)) as u32)))) || ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).tx_pipe_hdl) < ((0 as u32)))))) || ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).rx_pipe_hdl) >= ((((31 as i32)) as u32)))))) || ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).rx_pipe_hdl) < ((0 as u32))))) {
            {
                { {
}
_printk(((b"\x013ipa_wdi %s:%d pipe handle not valid\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (896 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d pipe handle not valid\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (896 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d pipe handle not valid\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (896 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if (ipa_enable_wdi_pipe((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).tx_pipe_hdl)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to enable wdi tx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (900 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to enable wdi tx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (900 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to enable wdi tx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (900 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if (ipa_resume_wdi_pipe((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).tx_pipe_hdl)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to resume wdi tx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (904 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to resume wdi tx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (904 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to resume wdi tx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (904 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if (ipa_enable_wdi_pipe((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).rx_pipe_hdl)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to enable wdi rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (908 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to enable wdi rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (908 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to enable wdi rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (908 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if (ipa_resume_wdi_pipe((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).rx_pipe_hdl)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to resume wdi rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (912 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to resume wdi rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (912 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to resume wdi rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (912 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
    }
    if (*(ipa3_ctx)).ipa_wdi_opt_dpath {
        ret = ipa_pm_deferred_deactivate((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).ipa_pm_hdl);
        if (ret) != 0 {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (920 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_enable_pipes_per_inst\0".as_ptr()) as *const u8), (920 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        atomic_set((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).ipa_wdi_enable_state)) as *mut atomic_t), (1 as i32));
    }
    return (0 as i32);
}

// source line 938
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_set_perf_profile_per_inst(mut hdl: u32, mut profile: *mut ipa_wdi_perf_profile) -> i32 {
    let mut res: i32 = (0 as i32);
    if ((profile) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_perf_profile))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_set_perf_profile_per_inst\0".as_ptr()) as *const u8), (943 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_set_perf_profile_per_inst\0".as_ptr()) as *const u8), (943 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_set_perf_profile_per_inst\0".as_ptr()) as *const u8), (943 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((hdl) < ((0 as u32)))) || (((hdl) >= ((((2 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_set_perf_profile_per_inst\0".as_ptr()) as *const u8), (948 as i32), hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_set_perf_profile_per_inst\0".as_ptr()) as *const u8), (948 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_set_perf_profile_per_inst\0".as_ptr()) as *const u8), (948 as i32), hdl);
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize))).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_set_perf_profile_per_inst\0".as_ptr()) as *const u8), (953 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_set_perf_profile_per_inst\0".as_ptr()) as *const u8), (953 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_set_perf_profile_per_inst\0".as_ptr()) as *const u8), (953 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (((((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) >= ((0 as u32)))) && ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) < ((((2 as i32)) as u32)))))) && (((hdl) > ((0 as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_set_perf_profile_per_inst\0".as_ptr()) as *const u8), (961 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_set_perf_profile_per_inst\0".as_ptr()) as *const u8), (961 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_set_perf_profile_per_inst\0".as_ptr()) as *const u8), (961 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version);
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (*(ipa3_ctx)).use_pm_wrapper {
        res = ipa_pm_wrapper_wdi_set_perf_profile_internal(profile);
    } else {
        res = ipa_pm_set_throughput((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).ipa_pm_hdl, (((*(profile)).max_supported_bw_mbps) as i32));
    }
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to set pm throughput\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_set_perf_profile_per_inst\0".as_ptr()) as *const u8), (973 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to set pm throughput\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_set_perf_profile_per_inst\0".as_ptr()) as *const u8), (973 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to set pm throughput\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_set_perf_profile_per_inst\0".as_ptr()) as *const u8), (973 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    return res;
}

// source line 988
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_create_smmu_mapping_per_inst(mut hdl: u32, mut num_buffers: u32, mut info: *mut ipa_wdi_buffer_info) -> i32 {
    let mut cb: *mut ipa_smmu_cb_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_smmu_cb_ctx);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut prot: i32 = (3 as i32);
    if (!(!(info).is_null())) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_wdi_create_smmu_mapping_per_inst\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d info = %pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_create_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (998 as i32), info) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d info = %pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_create_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (998 as i32), info);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d info = %pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_create_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (998 as i32), info);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((hdl) < ((0 as u32)))) || (((hdl) >= ((((2 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_create_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1003 as i32), hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_create_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1003 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_create_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1003 as i32), hdl);
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize))).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_create_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1008 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_create_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1008 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_create_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1008 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).inst_id) == ((0 as i32)))) || ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).inst_id) == (((1 as i32)).wrapping_neg())))) {
        cb = ipa3_get_smmu_ctx((((1 as i32)) as u32));
    } else {
        cb = ipa3_get_smmu_ctx((((2 as i32)) as u32));
    }
    if (!((*(cb)).valid)) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d No SMMU CB setup\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_create_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1018 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d No SMMU CB setup\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_create_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1018 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d No SMMU CB setup\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_create_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1018 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).inst_id) == ((0 as i32)))) || ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).inst_id) == (((1 as i32)).wrapping_neg()))))) && (((((*((((&raw mut (*(ipa3_ctx)).s1_bypass_arr)) as *mut bool)).wrapping_offset(((1 as i32)) as isize))) as i32)) != 0))) || ((((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).inst_id) == ((1 as i32)))) && (((((*((((&raw mut (*(ipa3_ctx)).s1_bypass_arr)) as *mut bool)).wrapping_offset(((2 as i32)) as isize))) as i32)) != 0)))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d IPA SMMU not enabled\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_create_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1026 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d IPA SMMU not enabled\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_create_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1026 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d IPA SMMU not enabled\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_create_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1026 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_buffers))) { break '__kf_loop_1; }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d i=%d pa=0x%pa iova=0x%lx sz=0x%zx\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_create_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1032 as i32), i, (((&raw mut ((*(info).wrapping_offset((i) as isize))).pa)) as *mut u64), ((*(info).wrapping_offset((i) as isize))).iova, ((*(info).wrapping_offset((i) as isize))).size);
                    }
                }
            }
            ((*(info).wrapping_offset((i) as isize))).result = ipa3_iommu_map((*(cb)).iommu_domain, { let mut __x: u64 = ((*(info).wrapping_offset((i) as isize))).iova;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, { let mut __x: u64 = ((*(info).wrapping_offset((i) as isize))).pa;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, { let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = ((((((((*(info).wrapping_offset((i) as isize))).size).wrapping_add(((*(info).wrapping_offset((i) as isize))).pa))).wrapping_sub({ let mut __x: u64 = ((*(info).wrapping_offset((i) as isize))).pa;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }))).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }, prot);
        }
    }
    return ret;
}

// source line 1054
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_release_smmu_mapping_per_inst(mut hdl: u32, mut num_buffers: u32, mut info: *mut ipa_wdi_buffer_info) -> i32 {
    let mut cb: *mut ipa_smmu_cb_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_smmu_cb_ctx);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    if (!(!(info).is_null())) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_wdi_release_smmu_mapping_per_inst\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d info = %pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_release_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1063 as i32), info) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d info = %pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_release_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1063 as i32), info);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d info = %pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_release_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1063 as i32), info);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((hdl) < ((0 as u32)))) || (((hdl) >= ((((2 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_release_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1068 as i32), hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_release_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1068 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_release_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1068 as i32), hdl);
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize))).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_release_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1073 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_release_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1073 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_release_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1073 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).inst_id) == ((0 as i32)))) || ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).inst_id) == (((1 as i32)).wrapping_neg())))) {
        cb = ipa3_get_smmu_ctx((((1 as i32)) as u32));
    } else {
        cb = ipa3_get_smmu_ctx((((2 as i32)) as u32));
    }
    if (!((*(cb)).valid)) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d No SMMU CB setup\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_release_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1083 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d No SMMU CB setup\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_release_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1083 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d No SMMU CB setup\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_release_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1083 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_buffers))) { break '__kf_loop_1; }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d i=%d pa=0x%pa iova=0x%lx sz=0x%zx\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_release_smmu_mapping_per_inst\0".as_ptr()) as *const u8), (1089 as i32), i, (((&raw mut ((*(info).wrapping_offset((i) as isize))).pa)) as *mut u64), ((*(info).wrapping_offset((i) as isize))).iova, ((*(info).wrapping_offset((i) as isize))).size);
                    }
                }
            }
            ((*(info).wrapping_offset((i) as isize))).result = ((iommu_unmap((*(cb)).iommu_domain, { let mut __x: u64 = ((*(info).wrapping_offset((i) as isize))).iova;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, { let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = ((((((((*(info).wrapping_offset((i) as isize))).size).wrapping_add(((*(info).wrapping_offset((i) as isize))).pa))).wrapping_sub({ let mut __x: u64 = ((*(info).wrapping_offset((i) as isize))).pa;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }))).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) })) as i32);
        }
    }
    return ret;
}

// source line 1108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_opt_dpath_register_flt_cb_per_inst(mut hdl: u32, mut flt_rsrv_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut ipa_wdi_opt_dpath_flt_rsrv_cb_params) -> i32>, mut flt_rsrv_rel_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, mut flt_add_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut ipa_wdi_opt_dpath_flt_add_cb_params) -> i32>, mut flt_rem_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut ipa_wdi_opt_dpath_flt_rem_cb_params) -> i32>) -> i32 {
    let mut ret: i32 = (0 as i32);
    if ((((hdl) < ((0 as u32)))) || (((hdl) >= ((((2 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_register_flt_cb_per_inst\0".as_ptr()) as *const u8), (1119 as i32), hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_register_flt_cb_per_inst\0".as_ptr()) as *const u8), (1119 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_register_flt_cb_per_inst\0".as_ptr()) as *const u8), (1119 as i32), hdl);
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize))).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_register_flt_cb_per_inst\0".as_ptr()) as *const u8), (1124 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_register_flt_cb_per_inst\0".as_ptr()) as *const u8), (1124 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_register_flt_cb_per_inst\0".as_ptr()) as *const u8), (1124 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).flt_rsrv_cb = flt_rsrv_cb;
    ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).flt_rsrv_rel_cb = flt_rsrv_rel_cb;
    ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).flt_add_cb = flt_add_cb;
    ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).flt_rem_cb = flt_rem_cb;
    atomic_set((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).is_opt_dp_cb_registered)) as *mut atomic_t), (1 as i32));
    atomic_set((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).is_ctrl_cb_registered)) as *mut atomic_t), (0 as i32));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d wdi_opt_dpath_register_flt_cb: callbacks registered.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_register_flt_cb_per_inst\0".as_ptr()) as *const u8), (1136 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d wdi_opt_dpath_register_flt_cb: callbacks registered.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_register_flt_cb_per_inst\0".as_ptr()) as *const u8), (1136 as i32));
                }
            }
        }
    }
    return ret;
}

// source line 1151
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_opt_dpath_register_flt_cb_per_inst_v2(mut hdl: u32, mut flt_rsrv_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut ipa_wdi_opt_dpath_flt_rsrv_cb_params) -> i32>, mut flt_rsrv_rel_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, mut flt_add_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut ipa_wdi_opt_dpath_flt_add_cb_params) -> i32>, mut flt_rem_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut ipa_wdi_opt_dpath_flt_rem_cb_params) -> i32>, mut ctrl_flt_add_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut ipa_wdi_opt_dpath_flt_add_cb_params) -> i32>, mut ctrl_flt_rem_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut ipa_wdi_opt_dpath_flt_rem_cb_params) -> i32>, mut clk_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool) -> i32>) -> i32 {
    let mut ret: i32 = (0 as i32);
    if ((((hdl) < ((0 as u32)))) || (((hdl) >= ((((2 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_register_flt_cb_per_inst_v2\0".as_ptr()) as *const u8), (1164 as i32), hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_register_flt_cb_per_inst_v2\0".as_ptr()) as *const u8), (1164 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_register_flt_cb_per_inst_v2\0".as_ptr()) as *const u8), (1164 as i32), hdl);
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize))).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_register_flt_cb_per_inst_v2\0".as_ptr()) as *const u8), (1169 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_register_flt_cb_per_inst_v2\0".as_ptr()) as *const u8), (1169 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_register_flt_cb_per_inst_v2\0".as_ptr()) as *const u8), (1169 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).flt_rsrv_cb = flt_rsrv_cb;
    ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).flt_rsrv_rel_cb = flt_rsrv_rel_cb;
    ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).flt_add_cb = flt_add_cb;
    ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).flt_rem_cb = flt_rem_cb;
    ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).ctrl_flt_add_cb = ctrl_flt_add_cb;
    ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).ctrl_flt_rem_cb = ctrl_flt_rem_cb;
    ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).clk_cb = clk_cb;
    {
        let mut i: i32 = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).ctrl_flt)) as *mut filter_info)).wrapping_offset((i) as isize))).hdl = (0 as u32);
            ((*((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).ctrl_flt)) as *mut filter_info)).wrapping_offset((i) as isize))).index = (0 as u32);
        }
    }
    atomic_set((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).is_opt_dp_cb_registered)) as *mut atomic_t), (1 as i32));
    atomic_set((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).is_ctrl_cb_registered)) as *mut atomic_t), (1 as i32));
    atomic_set((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).num_ctrl_pkts)) as *mut atomic_t), (0 as i32));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d wdi_opt_dpath_register_flt_cb_v2: callbacks registered.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_register_flt_cb_per_inst_v2\0".as_ptr()) as *const u8), (1188 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d wdi_opt_dpath_register_flt_cb_v2: callbacks registered.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_register_flt_cb_per_inst_v2\0".as_ptr()) as *const u8), (1188 as i32));
                }
            }
        }
    }
    return ret;
}

// source line 1202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_opt_dpath_notify_flt_rsvd_per_inst(mut hdl: u32, mut is_success: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut ind: ipa_wlan_opt_dp_rsrv_filter_complt_ind_msg_v01 = core::mem::zeroed::<ipa_wlan_opt_dp_rsrv_filter_complt_ind_msg_v01>();
    if ((((hdl) < ((0 as u32)))) || (((hdl) >= ((((2 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_notify_flt_rsvd_per_inst\0".as_ptr()) as *const u8), (1209 as i32), hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_notify_flt_rsvd_per_inst\0".as_ptr()) as *const u8), (1209 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_notify_flt_rsvd_per_inst\0".as_ptr()) as *const u8), (1209 as i32), hdl);
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_notify_flt_rsvd_per_inst\0".as_ptr()) as *const u8), (1210 as i32), hdl);
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize))).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_notify_flt_rsvd_per_inst\0".as_ptr()) as *const u8), (1215 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_notify_flt_rsvd_per_inst\0".as_ptr()) as *const u8), (1215 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_notify_flt_rsvd_per_inst\0".as_ptr()) as *const u8), (1215 as i32));
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_notify_flt_rsvd_per_inst\0".as_ptr()) as *const u8), (1216 as i32));
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (((((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) >= ((0 as u32)))) && ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) < ((((2 as i32)) as u32)))))) && (((hdl) > ((0 as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_notify_flt_rsvd_per_inst\0".as_ptr()) as *const u8), (1224 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_notify_flt_rsvd_per_inst\0".as_ptr()) as *const u8), (1224 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_notify_flt_rsvd_per_inst\0".as_ptr()) as *const u8), (1224 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version);
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_notify_flt_rsvd_per_inst\0".as_ptr()) as *const u8), (1226 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version);
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
        return ((1 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (ind))) as *mut ipa_wlan_opt_dp_rsrv_filter_complt_ind_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    ((ind).rsrv_filter_status).result = (((if ((((is_success) as i32)) == ((1 as i32))) { (0 as i32) } else { (1 as i32) })) as u16);
    ((ind).rsrv_filter_status).error = (0 as u16);
    ret = ipa3_qmi_send_wdi_opt_dpath_rsrv_flt_ind((((&raw mut (ind))) as *mut ipa_wlan_opt_dp_rsrv_filter_complt_ind_msg_v01));
    return ret;
}

// source line 1247
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_opt_dpath_notify_flt_rlsd_per_inst(mut hdl: u32, mut is_success: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut ind: ipa_wlan_opt_dp_remove_all_filter_complt_ind_msg_v01 = core::mem::zeroed::<ipa_wlan_opt_dp_remove_all_filter_complt_ind_msg_v01>();
    if ((((hdl) < ((0 as u32)))) || (((hdl) >= ((((2 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_notify_flt_rlsd_per_inst\0".as_ptr()) as *const u8), (1254 as i32), hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_notify_flt_rlsd_per_inst\0".as_ptr()) as *const u8), (1254 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_notify_flt_rlsd_per_inst\0".as_ptr()) as *const u8), (1254 as i32), hdl);
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_notify_flt_rlsd_per_inst\0".as_ptr()) as *const u8), (1255 as i32), hdl);
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize))).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_notify_flt_rlsd_per_inst\0".as_ptr()) as *const u8), (1260 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_notify_flt_rlsd_per_inst\0".as_ptr()) as *const u8), (1260 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_notify_flt_rlsd_per_inst\0".as_ptr()) as *const u8), (1260 as i32));
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_notify_flt_rlsd_per_inst\0".as_ptr()) as *const u8), (1261 as i32));
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
        return ((1 as i32)).wrapping_neg();
    }
    ret = ipa_pm_deferred_deactivate((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).ipa_pm_hdl);
    ipa3_check_wdi_opt_chn_empty(((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).ipa_ep_idx_rx);
    memset((((((&raw mut (ind))) as *mut ipa_wlan_opt_dp_remove_all_filter_complt_ind_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    ((ind).filter_removal_all_status).result = (((if ((((is_success) as i32)) == ((1 as i32))) { (0 as i32) } else { (1 as i32) })) as u16);
    ((ind).filter_removal_all_status).error = (0 as u16);
    ret = ipa3_qmi_send_wdi_opt_dpath_rmv_all_flt_ind((((&raw mut (ind))) as *mut ipa_wlan_opt_dp_remove_all_filter_complt_ind_msg_v01));
    return ret;
}

// source line 1289
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_opt_dpath_rsrv_filter_req(mut req: *mut ipa_wlan_opt_dp_rsrv_filter_req_msg_v01, mut resp: *mut ipa_wlan_opt_dp_rsrv_filter_resp_msg_v01) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut ret1: i32 = (0 as i32);
    let mut rsrv_filter_req: ipa_wdi_opt_dpath_flt_rsrv_cb_params = core::mem::zeroed::<ipa_wdi_opt_dpath_flt_rsrv_cb_params>();
    let mut set_wlan_ep_req: ipa_wlan_opt_dp_set_wlan_per_info_req_msg_v01 = core::mem::zeroed::<ipa_wlan_opt_dp_set_wlan_per_info_req_msg_v01>();
    memset(((resp) as *mut core::ffi::c_void), (0 as i32), (4u64));
    memset((((((&raw mut (rsrv_filter_req))) as *mut ipa_wdi_opt_dpath_flt_rsrv_cb_params)) as *mut core::ffi::c_void), (0 as i32), (8u64));
    memset((((((&raw mut (set_wlan_ep_req))) as *mut ipa_wlan_opt_dp_set_wlan_per_info_req_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (84u64));
    if (!((atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).is_opt_dp_cb_registered)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d filter reserve cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_rsrv_filter_req\0".as_ptr()) as *const u8), (1303 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d filter reserve cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_rsrv_filter_req\0".as_ptr()) as *const u8), (1303 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d filter reserve cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_rsrv_filter_req\0".as_ptr()) as *const u8), (1303 as i32));
                    }
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d filter reserve cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_rsrv_filter_req\0".as_ptr()) as *const u8), (1304 as i32));
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
        ((*(resp)).resp).result = (((1 as i32)) as u16);
        ((*(resp)).resp).error = (((3 as i32)) as u16);
        return ((1 as i32)).wrapping_neg();
    }
    if ((((((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ipa_ep_idx_tx) <= ((0 as i32)))) || (((((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ipa_ep_idx_rx) <= ((0 as i32))))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d Either TX/RX ep is not configured. \n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_rsrv_filter_req\0".as_ptr()) as *const u8), (1311 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Either TX/RX ep is not configured. \n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_rsrv_filter_req\0".as_ptr()) as *const u8), (1311 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Either TX/RX ep is not configured. \n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_rsrv_filter_req\0".as_ptr()) as *const u8), (1311 as i32));
                }
            }
        }
        ((*(resp)).resp).result = (((1 as i32)) as u16);
        ((*(resp)).resp).error = (((3 as i32)) as u16);
        return ((1 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep_tx = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_rsrv_filter_req\0".as_ptr()) as *const u8), (1317 as i32), ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ipa_ep_idx_tx);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep_tx = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_rsrv_filter_req\0".as_ptr()) as *const u8), (1317 as i32), ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ipa_ep_idx_tx);
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep_rx = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_rsrv_filter_req\0".as_ptr()) as *const u8), (1318 as i32), ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ipa_ep_idx_rx);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep_rx = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_rsrv_filter_req\0".as_ptr()) as *const u8), (1318 as i32), ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ipa_ep_idx_rx);
                }
            }
        }
    }
    {
        let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
        let mut ret: i32 = 0 as i32;
        snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d rsrv_filter_req: ep_tx = %d, ep_rx = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_rsrv_filter_req\0".as_ptr()) as *const u8), (1321 as i32), ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ipa_ep_idx_tx, ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ipa_ep_idx_rx);
        ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
    }
    (set_wlan_ep_req).dest_wlan_endp_id = ((((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ipa_ep_idx_tx) as u32);
    (set_wlan_ep_req).src_wlan_endp_id = ((((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ipa_ep_idx_rx) as u32);
    (set_wlan_ep_req).dest_apps_endp_id = ((ipa_get_ep_mapping((((33 as i32)) as u32))) as u32);
    (set_wlan_ep_req).hdr_len = (if (((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).hdr_len) != 0 { ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).hdr_len } else { (((14 as i32)) as u32) });
    ret = ipa_pm_activate_sync(((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ipa_pm_hdl);
    if (ret) != 0 {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to activate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_rsrv_filter_req\0".as_ptr()) as *const u8), (1332 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to activate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_rsrv_filter_req\0".as_ptr()) as *const u8), (1332 as i32));
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d fail to activate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_rsrv_filter_req\0".as_ptr()) as *const u8), (1333 as i32));
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
        ((*(resp)).resp).result = (((1 as i32)) as u16);
        ((*(resp)).resp).error = (((3 as i32)) as u16);
        return ((14 as i32)).wrapping_neg();
    }
    ipa3_qmi_send_wdi_opt_dpath_ep_info((((&raw mut (set_wlan_ep_req))) as *mut ipa_wlan_opt_dp_set_wlan_per_info_req_msg_v01));
    (rsrv_filter_req).num_filters = (*(req)).num_filters;
    (rsrv_filter_req).rsrv_timeout = (*(req)).timeout_val_ms;
    ret = ((((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).flt_rsrv_cb).unwrap_unchecked())(((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).r#priv, (((&raw mut (rsrv_filter_req))) as *mut ipa_wdi_opt_dpath_flt_rsrv_cb_params));
    if (!((ret) != 0)) {
        atomic_set((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).rsrv_req)) as *mut atomic_t), (1 as i32));
        ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).q6_rtng_table_index = (*(req)).q6_rtng_table_index;
        ipa3_enable_wdi3_opt_dpath(((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ipa_ep_idx_rx, ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ipa_ep_idx_tx, ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).q6_rtng_table_index);
    } else {
        ret1 = ipa_pm_deferred_deactivate(((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ipa_pm_hdl);
        if (ret1) != 0 {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_rsrv_filter_req\0".as_ptr()) as *const u8), (1360 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_rsrv_filter_req\0".as_ptr()) as *const u8), (1360 as i32));
                    }
                }
            }
            {
                let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
                let mut ret: i32 = 0 as i32;
                snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_rsrv_filter_req\0".as_ptr()) as *const u8), (1361 as i32));
                ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
            }
        }
    }
    ((*(resp)).resp).result = ((ret) as u16);
    ((*(resp)).resp).error = (0 as u16);
    return ret;
}

// source line 1384
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_opt_dpath_add_filter_req(mut req: *mut ipa_wlan_opt_dp_add_filter_req_msg_v01, mut ind: *mut ipa_wlan_opt_dp_add_filter_complt_ind_msg_v01) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut flt_add_req: ipa_wdi_opt_dpath_flt_add_cb_params = core::mem::zeroed::<ipa_wdi_opt_dpath_flt_add_cb_params>();
    memset(((ind) as *mut core::ffi::c_void), (0 as i32), (16u64));
    memset((((((&raw mut (flt_add_req))) as *mut ipa_wdi_opt_dpath_flt_add_cb_params)) as *mut core::ffi::c_void), (0 as i32), (244u64));
    if (!((atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).is_opt_dp_cb_registered)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d filter add cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_filter_req\0".as_ptr()) as *const u8), (1396 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d filter add cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_filter_req\0".as_ptr()) as *const u8), (1396 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d filter add cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_filter_req\0".as_ptr()) as *const u8), (1396 as i32));
                    }
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d filter add cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_filter_req\0".as_ptr()) as *const u8), (1397 as i32));
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
        ((*(ind)).filter_add_status).result = (((1 as i32)) as u16);
        ((*(ind)).filter_add_status).error = (((3 as i32)) as u16);
        (*(ind)).filter_idx = (*(req)).filter_idx;
        return ((1 as i32)).wrapping_neg();
    }
    if (((((*(req)).ip_type) != ((1 as i32)))) && ((((*(req)).ip_type) != ((2 as i32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Invalid IP Type: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_filter_req\0".as_ptr()) as *const u8), (1406 as i32), (*(req)).ip_type) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid IP Type: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_filter_req\0".as_ptr()) as *const u8), (1406 as i32), (*(req)).ip_type);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid IP Type: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_filter_req\0".as_ptr()) as *const u8), (1406 as i32), (*(req)).ip_type);
                    }
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d Invalid IP Type: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_filter_req\0".as_ptr()) as *const u8), (1407 as i32), (*(req)).ip_type);
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
        ((*(ind)).filter_add_status).result = (((1 as i32)) as u16);
        ((*(ind)).filter_add_status).error = (((3 as i32)) as u16);
        (*(ind)).filter_idx = (*(req)).filter_idx;
        return ((1 as i32)).wrapping_neg();
    }
    (flt_add_req).num_tuples = (((1 as i32)) as u8);
    ((*((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).version = (((if (((*(req)).ip_type) == ((1 as i32))) { (0 as i32) } else { (1 as i32) })) as u8);
    if (!((((*((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).version) != 0)) {
        (((*((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).ipv4_addr).ipv4_saddr = ((*(req)).v4_addr).source;
        (((*((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).ipv4_addr).ipv4_daddr = ((*(req)).v4_addr).dest;
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPv4 saddr:0x%x, daddr:0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_filter_req\0".as_ptr()) as *const u8), (1421 as i32), (((*((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).ipv4_addr).ipv4_saddr, (((*((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).ipv4_addr).ipv4_daddr);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPv4 saddr:0x%x, daddr:0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_filter_req\0".as_ptr()) as *const u8), (1421 as i32), (((*((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).ipv4_addr).ipv4_saddr, (((*((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).ipv4_addr).ipv4_daddr);
                    }
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d IPv4 saddr:0x%x, daddr:0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_filter_req\0".as_ptr()) as *const u8), (1424 as i32), (((*((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).ipv4_addr).ipv4_saddr, (((*((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).ipv4_addr).ipv4_daddr);
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
    } else {
        memcpy((((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut ((*(req)).v6_addr).source)) as *mut u32)) as *const core::ffi::c_void), (16u64));
        memcpy((((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut ((*(req)).v6_addr).dest)) as *mut u32)) as *const core::ffi::c_void), (16u64));
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPv6 saddr:0x%x:%x:%x:%x, daddr:0x%x:%x:%x:%x\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_filter_req\0".as_ptr()) as *const u8), (1440 as i32), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPv6 saddr:0x%x:%x:%x:%x, daddr:0x%x:%x:%x:%x\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_filter_req\0".as_ptr()) as *const u8), (1440 as i32), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
                    }
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d IPv6 saddr:0x%x:%x:%x:%x, daddr:0x%x:%x:%x:%x\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_filter_req\0".as_ptr()) as *const u8), (1449 as i32), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
    }
    ret = ((((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).flt_add_cb).unwrap_unchecked())(((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).r#priv, (((&raw mut (flt_add_req))) as *mut ipa_wdi_opt_dpath_flt_add_cb_params));
    (*(ind)).filter_idx = (*(req)).filter_idx;
    (*(ind)).filter_handle_valid = (((1 as i32)) as u8);
    (*(ind)).filter_handle = ((*((((&raw mut (flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).out_hdl;
    ((*(ind)).filter_add_status).result = ((ret) as u16);
    ((*(ind)).filter_add_status).error = (0 as u16);
    return ret;
}

// source line 1477
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_opt_dpath_remove_filter_req(mut req: *mut ipa_wlan_opt_dp_remove_filter_req_msg_v01, mut ind: *mut ipa_wlan_opt_dp_remove_filter_complt_ind_msg_v01) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut flt_rem_req: ipa_wdi_opt_dpath_flt_rem_cb_params = core::mem::zeroed::<ipa_wdi_opt_dpath_flt_rem_cb_params>();
    memset(((ind) as *mut core::ffi::c_void), (0 as i32), (8u64));
    memset((((((&raw mut (flt_rem_req))) as *mut ipa_wdi_opt_dpath_flt_rem_cb_params)) as *mut core::ffi::c_void), (0 as i32), (24u64));
    if (!((atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).is_opt_dp_cb_registered)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d filter remove cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_filter_req\0".as_ptr()) as *const u8), (1490 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d filter remove cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_filter_req\0".as_ptr()) as *const u8), (1490 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d filter remove cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_filter_req\0".as_ptr()) as *const u8), (1490 as i32));
                    }
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d filter remove cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_filter_req\0".as_ptr()) as *const u8), (1491 as i32));
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
        ((*(ind)).filter_removal_status).result = (0 as u16);
        ((*(ind)).filter_removal_status).error = (0 as u16);
        (*(ind)).filter_idx = (*(req)).filter_idx;
        return ((1 as i32)).wrapping_neg();
    }
    (flt_rem_req).num_tuples = (((1 as i32)) as u8);
    (*((((&raw mut (flt_rem_req).hdl_info)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(req)).filter_handle;
    ret = ((((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).flt_rem_cb).unwrap_unchecked())(((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).r#priv, (((&raw mut (flt_rem_req))) as *mut ipa_wdi_opt_dpath_flt_rem_cb_params));
    (*(ind)).filter_idx = (*(req)).filter_idx;
    ((*(ind)).filter_removal_status).result = ((ret) as u16);
    ((*(ind)).filter_removal_status).error = (0 as u16);
    return ret;
}

// source line 1526
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_opt_dpath_remove_all_filter_req(mut req: *mut ipa_wlan_opt_dp_remove_all_filter_req_msg_v01, mut resp: *mut ipa_wlan_opt_dp_remove_all_filter_resp_msg_v01) -> i32 {
    let mut ret: i32 = (0 as i32);
    memset(((resp) as *mut core::ffi::c_void), (0 as i32), (4u64));
    if (!((atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).is_opt_dp_cb_registered)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d filter release cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_all_filter_req\0".as_ptr()) as *const u8), (1536 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d filter release cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_all_filter_req\0".as_ptr()) as *const u8), (1536 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d filter release cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_all_filter_req\0".as_ptr()) as *const u8), (1536 as i32));
                    }
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d filter release cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_all_filter_req\0".as_ptr()) as *const u8), (1537 as i32));
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (!((atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).rsrv_req)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Reservation request not sent. IGNORE\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_all_filter_req\0".as_ptr()) as *const u8), (1543 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Reservation request not sent. IGNORE\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_all_filter_req\0".as_ptr()) as *const u8), (1543 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Reservation request not sent. IGNORE\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_all_filter_req\0".as_ptr()) as *const u8), (1543 as i32));
                    }
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d Reservation request not sent. IGNORE\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_all_filter_req\0".as_ptr()) as *const u8), (1544 as i32));
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
        return (0 as i32);
    }
    atomic_set((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).rsrv_req)) as *mut atomic_t), (0 as i32));
    ret = ((((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).flt_rsrv_rel_cb).unwrap_unchecked())(((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).r#priv);
    if ((((((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ipa_ep_idx_rx) <= ((0 as i32)))) || (((((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ipa_ep_idx_tx) <= ((0 as i32))))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d Either RX ep or TX ep is not configured.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_all_filter_req\0".as_ptr()) as *const u8), (1555 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Either RX ep or TX ep is not configured.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_all_filter_req\0".as_ptr()) as *const u8), (1555 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Either RX ep or TX ep is not configured.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_all_filter_req\0".as_ptr()) as *const u8), (1555 as i32));
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d Either RX ep or TX ep is not configured.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_all_filter_req\0".as_ptr()) as *const u8), (1556 as i32));
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
        return (0 as i32);
    }
    ipa3_disable_wdi3_opt_dpath(((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ipa_ep_idx_rx, ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ipa_ep_idx_tx);
    ((*(resp)).resp).result = ((ret) as u16);
    ((*(resp)).resp).error = (0 as u16);
    return ret;
}

// source line 1578
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_opt_dpath_wlan_ctrl_pkt_rcvd_req(mut req: *mut ipa_wlan_opt_dp_wlan_ctrl_pkt_rcvd_req_msg_v01) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!((atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).is_ctrl_cb_registered)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d ctrl dpath is not enabled.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_wlan_ctrl_pkt_rcvd_req\0".as_ptr()) as *const u8), (1584 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ctrl dpath is not enabled.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_wlan_ctrl_pkt_rcvd_req\0".as_ptr()) as *const u8), (1584 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ctrl dpath is not enabled.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_wlan_ctrl_pkt_rcvd_req\0".as_ptr()) as *const u8), (1584 as i32));
                    }
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d ctrl dpath is not enabled.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_wlan_ctrl_pkt_rcvd_req\0".as_ptr()) as *const u8), (1585 as i32));
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (((!((atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).num_ctrl_pkts)) as *mut atomic_t)) as *const atomic_t))) != 0))) && ((((*(req)).packet_count) != ((0 as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d num ctrl pkts previously 0\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_wlan_ctrl_pkt_rcvd_req\0".as_ptr()) as *const u8), (1590 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d num ctrl pkts previously 0\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_wlan_ctrl_pkt_rcvd_req\0".as_ptr()) as *const u8), (1590 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d num ctrl pkts previously 0\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_wlan_ctrl_pkt_rcvd_req\0".as_ptr()) as *const u8), (1590 as i32));
                    }
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d num ctrl pkts previously 0\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_wlan_ctrl_pkt_rcvd_req\0".as_ptr()) as *const u8), (1591 as i32));
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
        return ((1 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((0 as i32)) as isize)))).clk_lock)) as *mut mutex));
    atomic_sub((((*(req)).packet_count) as i32), (((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).num_ctrl_pkts)) as *mut atomic_t));
    if ((atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).num_ctrl_pkts)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        ret = ipa_pm_deferred_deactivate(((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ipa_pm_hdl_ctrl);
        if (ret) != 0 {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_wlan_ctrl_pkt_rcvd_req\0".as_ptr()) as *const u8), (1600 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_wlan_ctrl_pkt_rcvd_req\0".as_ptr()) as *const u8), (1600 as i32));
                    }
                }
            }
            {
                let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
                let mut ret: i32 = 0 as i32;
                snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_wlan_ctrl_pkt_rcvd_req\0".as_ptr()) as *const u8), (1601 as i32));
                ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
            }
        }
    }
    mutex_unlock((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset(((0 as i32)) as isize)))).clk_lock)) as *mut mutex));
    return ret;
}

// source line 1619
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_opt_dpath_add_ctrl_filter_req(mut req: *mut ipa_wlan_opt_dp_add_filter_req_msg_v01, mut ind: *mut ipa_wlan_opt_dp_add_filter_complt_ind_msg_v01) -> i32 {
    let mut resp: i32 = (0 as i32);
    let mut ctrl_flt_add_req: ipa_wdi_opt_dpath_flt_add_cb_params = core::mem::zeroed::<ipa_wdi_opt_dpath_flt_add_cb_params>();
    memset(((ind) as *mut core::ffi::c_void), (0 as i32), (16u64));
    memset((((((&raw mut (ctrl_flt_add_req))) as *mut ipa_wdi_opt_dpath_flt_add_cb_params)) as *mut core::ffi::c_void), (0 as i32), (244u64));
    if (((!((atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).is_ctrl_cb_registered)) as *mut atomic_t)) as *const atomic_t))) != 0))) || (((((match (((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ctrl_flt_add_cb) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d filter add cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1632 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d filter add cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1632 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d filter add cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1632 as i32));
                    }
                }
            }
        }
        ((*(ind)).filter_add_status).result = (((1 as i32)) as u16);
        ((*(ind)).filter_add_status).error = (((3 as i32)) as u16);
        (*(ind)).filter_idx = (*(req)).filter_idx;
        return ((1 as i32)).wrapping_neg();
    }
    if (((((*(req)).ip_type) != ((1 as i32)))) && ((((*(req)).ip_type) != ((2 as i32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Invalid IP Type: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1641 as i32), (*(req)).ip_type) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid IP Type: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1641 as i32), (*(req)).ip_type);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid IP Type: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1641 as i32), (*(req)).ip_type);
                    }
                }
            }
        }
        ((*(ind)).filter_add_status).result = (((1 as i32)) as u16);
        ((*(ind)).filter_add_status).error = (((3 as i32)) as u16);
        (*(ind)).filter_idx = (*(req)).filter_idx;
        return ((1 as i32)).wrapping_neg();
    }
    (ctrl_flt_add_req).num_tuples = (((1 as i32)) as u8);
    ((*((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).version = (((if (((*(req)).ip_type) == ((1 as i32))) { (0 as i32) } else { (1 as i32) })) as u8);
    if (!((((*((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).version) != 0)) {
        (((*((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).ipv4_addr).ipv4_saddr = ((*(req)).v4_addr).source;
        (((*((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).ipv4_addr).ipv4_daddr = ((*(req)).v4_addr).dest;
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPv4 saddr:0x%x, daddr:0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1655 as i32), (((*((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).ipv4_addr).ipv4_saddr, (((*((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).ipv4_addr).ipv4_daddr);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPv4 saddr:0x%x, daddr:0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1655 as i32), (((*((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).ipv4_addr).ipv4_saddr, (((*((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).ipv4_addr).ipv4_daddr);
                    }
                }
            }
        }
    } else {
        memcpy((((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut ((*(req)).v6_addr).source)) as *mut u32)) as *const core::ffi::c_void), (16u64));
        memcpy((((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut ((*(req)).v6_addr).dest)) as *mut u32)) as *const core::ffi::c_void), (16u64));
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPv6 saddr:0x%x:%x:%x:%x, daddr:0x%x:%x:%x:%x\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1671 as i32), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPv6 saddr:0x%x:%x:%x:%x, daddr:0x%x:%x:%x:%x\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1671 as i32), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
                    }
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d IPv6 saddr:0x%x:%x:%x:%x, daddr:0x%x:%x:%x:%x\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1680 as i32), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_saddr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*((filter_tuple_info::__fld_ptr_ipv6_addr((((((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))) as *mut filter_tuple_info))) as *mut __anon_rec_51e465c5fe87)).ipv6_daddr)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
    }
    ((*((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).protocol = (((17 as i32)) as u8);
    ((*((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).sport = (*(req)).src_port_num;
    ((*((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).dport = (*(req)).dest_port_num;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Src_port:0x%x, dst_port:0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1687 as i32), ((((*((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).sport) as i32), ((((*((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).dport) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Src_port:0x%x, dst_port:0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1687 as i32), ((((*((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).sport) as i32), ((((*((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).dport) as i32));
                }
            }
        }
    }
    {
        let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
        let mut ret: i32 = 0 as i32;
        snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d Src_port:0x%x, dst_port:0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1690 as i32), ((((*((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).sport) as i32), ((((*((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).dport) as i32));
        ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
    }
    resp = ((((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ctrl_flt_add_cb).unwrap_unchecked())(((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).r#priv, (((&raw mut (ctrl_flt_add_req))) as *mut ipa_wdi_opt_dpath_flt_add_cb_params));
    if (!((resp) != 0)) {
        let mut i: i32 = 0 as i32;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
                if ((((((*((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ctrl_flt)) as *mut filter_info)).wrapping_offset((i) as isize))).index) == ((0 as u32)))) && (((((*((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ctrl_flt)) as *mut filter_info)).wrapping_offset((i) as isize))).hdl) == ((0 as u32))))) {
                    ((*((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ctrl_flt)) as *mut filter_info)).wrapping_offset((i) as isize))).index = (*(req)).filter_idx;
                    ((*((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ctrl_flt)) as *mut filter_info)).wrapping_offset((i) as isize))).hdl = ((*((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).out_hdl;
                    break '__kf_loop_1;
                }
            }
        }
        if ((i) == ((3 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d MAX WDI filters reached\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1708 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d MAX WDI filters reached\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1708 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d MAX WDI filters reached\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1708 as i32));
                        }
                    }
                }
            }
            {
                let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
                let mut ret: i32 = 0 as i32;
                snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d MAX WDI filters reached\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_add_ctrl_filter_req\0".as_ptr()) as *const u8), (1709 as i32));
                ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
            }
            ((*(ind)).filter_add_status).result = (((1 as i32)) as u16);
            ((*(ind)).filter_add_status).error = (((3 as i32)) as u16);
            (*(ind)).filter_idx = (*(req)).filter_idx;
            return ((1 as i32)).wrapping_neg();
        }
    }
    (*(ind)).filter_idx = (*(req)).filter_idx;
    (*(ind)).filter_handle_valid = (((1 as i32)) as u8);
    (*(ind)).filter_handle = ((*((((&raw mut (ctrl_flt_add_req).flt_info)) as *mut filter_tuple_info)).wrapping_offset(((0 as i32)) as isize))).out_hdl;
    ((*(ind)).filter_add_status).result = (((if ((resp) == ((0 as i32))) { (0 as i32) } else { (1 as i32) })) as u16);
    ((*(ind)).filter_add_status).error = ((resp) as u16);
    return resp;
}

// source line 1728
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_opt_dpath_notify_ctrl_flt_rem_per_inst(mut hdl: u32, mut fltr_hdl: u32, mut resp: u16) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut ind: ipa_wlan_opt_dp_remove_ctrl_filter_complt_ind_msg_v01 = core::mem::zeroed::<ipa_wlan_opt_dp_remove_ctrl_filter_complt_ind_msg_v01>();
    if ((((hdl) < ((0 as u32)))) || (((hdl) >= ((((2 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_notify_ctrl_flt_rem_per_inst\0".as_ptr()) as *const u8), (1738 as i32), hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_notify_ctrl_flt_rem_per_inst\0".as_ptr()) as *const u8), (1738 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_notify_ctrl_flt_rem_per_inst\0".as_ptr()) as *const u8), (1738 as i32), hdl);
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (ind))) as *mut ipa_wlan_opt_dp_remove_ctrl_filter_complt_ind_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (8u64));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            if ((fltr_hdl) == (((*((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).ctrl_flt)) as *mut filter_info)).wrapping_offset((i) as isize))).hdl)) {
                (ind).filter_idx = ((*((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).ctrl_flt)) as *mut filter_info)).wrapping_offset((i) as isize))).index;
                ((*((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).ctrl_flt)) as *mut filter_info)).wrapping_offset((i) as isize))).hdl = (0 as u32);
                ((*((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).ctrl_flt)) as *mut filter_info)).wrapping_offset((i) as isize))).index = (0 as u32);
                break '__kf_loop_1;
            }
        }
    }
    ((ind).ctrl_filter_removal_status).result = (((if ((((((((((resp) as i32)) == ((0 as i32)))) || (((((resp) as i32)) == ((203 as i32)))))) || (((((resp) as i32)) == ((205 as i32)))))) || (((((resp) as i32)) == ((204 as i32))))) { (0 as i32) } else { (1 as i32) })) as u16);
    ((ind).ctrl_filter_removal_status).error = resp;
    ret = ipa3_qmi_send_wdi_opt_dpath_rmv_ctrl_flt_ind((((&raw mut (ind))) as *mut ipa_wlan_opt_dp_remove_ctrl_filter_complt_ind_msg_v01));
    return ret;
}

// source line 1774
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_opt_dpath_remove_ctrl_filter_req(mut req: *mut ipa_wlan_opt_dp_remove_filter_req_msg_v01, mut ind: *mut ipa_wlan_opt_dp_remove_filter_complt_ind_msg_v01) -> i32 {
    let mut resp: i32 = (0 as i32);
    let mut ctrl_flt_rem_req: ipa_wdi_opt_dpath_flt_rem_cb_params = core::mem::zeroed::<ipa_wdi_opt_dpath_flt_rem_cb_params>();
    memset((((((&raw mut (ctrl_flt_rem_req))) as *mut ipa_wdi_opt_dpath_flt_rem_cb_params)) as *mut core::ffi::c_void), (0 as i32), (24u64));
    memset(((ind) as *mut core::ffi::c_void), (0 as i32), (8u64));
    if (((!((atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).is_ctrl_cb_registered)) as *mut atomic_t)) as *const atomic_t))) != 0))) || (((((match (((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ctrl_flt_rem_cb) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d filter remove cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_ctrl_filter_req\0".as_ptr()) as *const u8), (1787 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d filter remove cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_ctrl_filter_req\0".as_ptr()) as *const u8), (1787 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d filter remove cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_ctrl_filter_req\0".as_ptr()) as *const u8), (1787 as i32));
                    }
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d filter remove cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_ctrl_filter_req\0".as_ptr()) as *const u8), (1788 as i32));
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
        ((*(ind)).filter_removal_status).result = (0 as u16);
        ((*(ind)).filter_removal_status).error = (0 as u16);
        (*(ind)).filter_idx = (*(req)).filter_idx;
        return ((1 as i32)).wrapping_neg();
    }
    (ctrl_flt_rem_req).num_tuples = (((1 as i32)) as u8);
    (*((((&raw mut (ctrl_flt_rem_req).hdl_info)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(req)).filter_handle;
    resp = ((((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ctrl_flt_rem_cb).unwrap_unchecked())(((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).r#priv, (((&raw mut (ctrl_flt_rem_req))) as *mut ipa_wdi_opt_dpath_flt_rem_cb_params));
    ((*(ind)).filter_removal_status).result = (((if ((((resp) == ((0 as i32)))) || (((resp) == ((201 as i32))))) { (0 as i32) } else { (1 as i32) })) as u16);
    ((*(ind)).filter_removal_status).error = ((resp) as u16);
    (*(ind)).filter_idx = (*(req)).filter_idx;
    return (if ((resp) == ((202 as i32))) { ((1 as i32)).wrapping_neg() } else { (0 as i32) });
}

// source line 1821
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_opt_dpath_remove_all_ctrl_filter_req() -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((!((atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).is_ctrl_cb_registered)) as *mut atomic_t)) as *const atomic_t))) != 0))) || (((((match (((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ctrl_flt_rem_cb) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d ctrl filter remove cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_all_ctrl_filter_req\0".as_ptr()) as *const u8), (1827 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ctrl filter remove cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_all_ctrl_filter_req\0".as_ptr()) as *const u8), (1827 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ctrl filter remove cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_all_ctrl_filter_req\0".as_ptr()) as *const u8), (1827 as i32));
                    }
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d ctrl filter remove cb not registered\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_all_ctrl_filter_req\0".as_ptr()) as *const u8), (1828 as i32));
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
        return ((1 as i32)).wrapping_neg();
    }
    ret = ((((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ctrl_flt_rem_cb).unwrap_unchecked())(((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).r#priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_opt_dpath_flt_rem_cb_params));
    ret = ipa_pm_deferred_deactivate(((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ipa_pm_hdl_ctrl);
    if (ret) != 0 {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_all_ctrl_filter_req\0".as_ptr()) as *const u8), (1839 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_remove_all_ctrl_filter_req\0".as_ptr()) as *const u8), (1839 as i32));
            }
        }
    }
    return ret;
}

// source line 1852
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_opt_dpath_enable_clk_per_inst(mut hdl: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!((atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).is_ctrl_cb_registered)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d ctrl dpath is not enabled.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_enable_clk_per_inst\0".as_ptr()) as *const u8), (1857 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ctrl dpath is not enabled.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_enable_clk_per_inst\0".as_ptr()) as *const u8), (1857 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ctrl dpath is not enabled.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_enable_clk_per_inst\0".as_ptr()) as *const u8), (1857 as i32));
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (!((atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).ipa_wdi_enable_state)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d wdi pipes is not enabled.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_enable_clk_per_inst\0".as_ptr()) as *const u8), (1862 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d wdi pipes is not enabled.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_enable_clk_per_inst\0".as_ptr()) as *const u8), (1862 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d wdi pipes is not enabled.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_enable_clk_per_inst\0".as_ptr()) as *const u8), (1862 as i32));
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).clk_lock)) as *mut mutex));
    atomic_inc((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).num_ctrl_pkts)) as *mut atomic_t));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d enabling clk: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_enable_clk_per_inst\0".as_ptr()) as *const u8), (1870 as i32), atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).num_ctrl_pkts)) as *mut atomic_t)) as *const atomic_t)));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d enabling clk: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_enable_clk_per_inst\0".as_ptr()) as *const u8), (1870 as i32), atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).num_ctrl_pkts)) as *mut atomic_t)) as *const atomic_t)));
                }
            }
        }
    }
    {
        let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
        let mut ret: i32 = 0 as i32;
        snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d enabling clk: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_enable_clk_per_inst\0".as_ptr()) as *const u8), (1872 as i32), atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).num_ctrl_pkts)) as *mut atomic_t)) as *const atomic_t)));
        ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
    }
    ret = ipa_pm_activate(((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).ipa_pm_hdl_ctrl);
    mutex_unlock((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).clk_lock)) as *mut mutex));
    return ret;
}

// source line 1888
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_opt_dpath_disable_clk_per_inst(mut hdl: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!((atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).is_ctrl_cb_registered)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d ctrl dpath is not enabled.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_disable_clk_per_inst\0".as_ptr()) as *const u8), (1893 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ctrl dpath is not enabled.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_disable_clk_per_inst\0".as_ptr()) as *const u8), (1893 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ctrl dpath is not enabled.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_disable_clk_per_inst\0".as_ptr()) as *const u8), (1893 as i32));
                    }
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d ctrl dpath is not enabled.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_disable_clk_per_inst\0".as_ptr()) as *const u8), (1894 as i32));
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (!((atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).ipa_wdi_enable_state)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d wdi pipes is not enabled.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_disable_clk_per_inst\0".as_ptr()) as *const u8), (1899 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d wdi pipes is not enabled.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_disable_clk_per_inst\0".as_ptr()) as *const u8), (1899 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d wdi pipes is not enabled.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_disable_clk_per_inst\0".as_ptr()) as *const u8), (1899 as i32));
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (!((atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).num_ctrl_pkts)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d trying to disable clocks with num ctrl pkts 0\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_disable_clk_per_inst\0".as_ptr()) as *const u8), (1904 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d trying to disable clocks with num ctrl pkts 0\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_disable_clk_per_inst\0".as_ptr()) as *const u8), (1904 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d trying to disable clocks with num ctrl pkts 0\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_disable_clk_per_inst\0".as_ptr()) as *const u8), (1904 as i32));
                    }
                }
            }
        }
        {
            let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
            let mut ret: i32 = 0 as i32;
            snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d trying to disable clocks with num ctrl pkts 0\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_disable_clk_per_inst\0".as_ptr()) as *const u8), (1905 as i32));
            ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
        }
        return ((1 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).clk_lock)) as *mut mutex));
    atomic_dec((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).num_ctrl_pkts)) as *mut atomic_t));
    {
        let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
        let mut ret: i32 = 0 as i32;
        snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d num_ctrl_pkts: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_disable_clk_per_inst\0".as_ptr()) as *const u8), (1911 as i32), atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).num_ctrl_pkts)) as *mut atomic_t)) as *const atomic_t)));
        ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
    }
    if ((atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).num_ctrl_pkts)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        ret = ipa_pm_deferred_deactivate(((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).ipa_pm_hdl_ctrl);
        if (ret) != 0 {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_disable_clk_per_inst\0".as_ptr()) as *const u8), (1916 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_opt_dpath_disable_clk_per_inst\0".as_ptr()) as *const u8), (1916 as i32));
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).clk_lock)) as *mut mutex));
    return ret;
}

// source line 1931
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_cleanup_per_inst(mut hdl: u32) -> i32 {
    let mut entry: *mut ipa_wdi_intf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_intf_info);
    let mut next: *mut ipa_wdi_intf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_intf_info);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d client hdl = %d, Instance = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_cleanup_per_inst\0".as_ptr()) as *const u8), (1936 as i32), hdl, (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).inst_id);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d client hdl = %d, Instance = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_cleanup_per_inst\0".as_ptr()) as *const u8), (1936 as i32), hdl, (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).inst_id);
            }
        }
    }
    if ((((hdl) < ((0 as u32)))) || (((hdl) >= ((((2 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_cleanup_per_inst\0".as_ptr()) as *const u8), (1938 as i32), hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_cleanup_per_inst\0".as_ptr()) as *const u8), (1938 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_cleanup_per_inst\0".as_ptr()) as *const u8), (1938 as i32), hdl);
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize))).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_cleanup_per_inst\0".as_ptr()) as *const u8), (1943 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_cleanup_per_inst\0".as_ptr()) as *const u8), (1943 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_cleanup_per_inst\0".as_ptr()) as *const u8), (1943 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (((((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) >= ((0 as u32)))) && ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) < ((((2 as i32)) as u32)))))) && (((hdl) > ((0 as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_cleanup_per_inst\0".as_ptr()) as *const u8), (1951 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_cleanup_per_inst\0".as_ptr()) as *const u8), (1951 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_cleanup_per_inst\0".as_ptr()) as *const u8), (1951 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version);
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    {
        { { let __v: *mut ipa_wdi_intf_info = { {
}
((((((((*((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).head_intf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_wdi_intf_info) }; entry = __v; __v }; { let __v: *mut ipa_wdi_intf_info = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_wdi_intf_info) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ipa_wdi_intf_info = next; entry = __v; __v }; { let __v: *mut ipa_wdi_intf_info = { {
}
(((((((((*(next)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_wdi_intf_info) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).head_intf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(entry)).link)) as *mut list_head));
            kfree(((entry) as *const core::ffi::c_void));
        }
    }
    atomic_set((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).is_opt_dp_cb_registered)) as *mut atomic_t), (0 as i32));
    atomic_set((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).is_ctrl_cb_registered)) as *mut atomic_t), (0 as i32));
    atomic_set((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).num_ctrl_pkts)) as *mut atomic_t), (0 as i32));
    mutex_destroy((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).clk_lock)) as *mut mutex));
    kfree((((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize))) as *const core::ffi::c_void));
    ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ipa_ep_idx_rx = (0 as i32);
    ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset(((0 as i32)) as isize))).ipa_ep_idx_tx = (0 as i32);
    (*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_context);
    return (0 as i32);
}

// source line 1979
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_dereg_intf_per_inst(mut netdev_name: *const u8, mut hdl: u32) -> i32 {
    let mut len: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut hdr: *mut ipa_ioc_del_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_del_hdr);
    let mut entry: *mut ipa_wdi_intf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_intf_info);
    let mut next: *mut ipa_wdi_intf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_intf_info);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail: {
        ret = (0 as i32);
        hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_del_hdr);
        if (!(!(netdev_name).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa_wdi %s:%d no netdev name.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (1987 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d no netdev name.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (1987 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d no netdev name.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (1987 as i32));
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if ((((hdl) < ((0 as u32)))) || (((hdl) >= ((((2 as i32)) as u32))))) {
            {
                { {
}
_printk(((b"\x013ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (1992 as i32), hdl) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (1992 as i32), hdl);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (1992 as i32), hdl);
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if (!(!((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize))).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (1997 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (1997 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (1997 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        if (((((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) >= ((0 as u32)))) && ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) < ((((2 as i32)) as u32)))))) && (((hdl) > ((0 as u32))))) {
            {
                { {
}
_printk(((b"\x013ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (2006 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (2006 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (2006 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version);
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        if (!(!((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize))).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (2011 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (2011 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (2011 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Deregister Instance hdl %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (2014 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Deregister Instance hdl %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (2014 as i32), hdl);
                }
            }
        }
        mutex_lock((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).lock)) as *mut mutex));
        {
            { { let __v: *mut ipa_wdi_intf_info = { {
}
((((((((*((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).head_intf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_wdi_intf_info) }; entry = __v; __v }; { let __v: *mut ipa_wdi_intf_info = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_wdi_intf_info) }; next = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ipa_wdi_intf_info = next; entry = __v; __v }; { let __v: *mut ipa_wdi_intf_info = { {
}
(((((((((*(next)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_wdi_intf_info) }; next = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).head_intf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if ((strcmp((((((&raw mut (*(entry)).netdev_name)) as *mut u8)) as *const u8), netdev_name)) == ((0 as i32))) {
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
                        {
                            { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to alloc %d bytes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (2023 as i32), len) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to alloc %d bytes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (2023 as i32), len);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to alloc %d bytes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (2023 as i32), len);
                                }
                            }
                        }
                        mutex_unlock((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).lock)) as *mut mutex));
                        return ((12 as i32)).wrapping_neg();
                    }
                    (*(hdr)).commit = (((1 as i32)) as u8);
                    (*(hdr)).num_hdls = (((2 as i32)) as u8);
                    ((*((((&raw mut (*(hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((0 as i32)) as isize))).hdl = (*((((&raw mut (*(entry)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                    ((*((((&raw mut (*(hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((1 as i32)) as isize))).hdl = (*((((&raw mut (*(entry)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d IPv4 hdr hdl: %d IPv6 hdr hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (2033 as i32), ((*((((&raw mut (*(hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((0 as i32)) as isize))).hdl, ((*((((&raw mut (*(hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((1 as i32)) as isize))).hdl);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d IPv4 hdr hdl: %d IPv6 hdr hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (2033 as i32), ((*((((&raw mut (*(hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((0 as i32)) as isize))).hdl, ((*((((&raw mut (*(hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((1 as i32)) as isize))).hdl);
                            }
                        }
                    }
                    if (ipa_del_hdr(hdr)) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to delete partial header\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (2036 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to delete partial header\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (2036 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to delete partial header\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (2036 as i32));
                                }
                            }
                        }
                        ret = ((14 as i32)).wrapping_neg();
                        break '__lbl_fail;
                    }
                    if (ipa_deregister_intf((((((&raw mut (*(entry)).netdev_name)) as *mut u8)) as *const u8))) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to del interface props\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (2042 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to del interface props\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (2042 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to del interface props\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_dereg_intf_per_inst\0".as_ptr()) as *const u8), (2042 as i32));
                                }
                            }
                        }
                        ret = ((14 as i32)).wrapping_neg();
                        break '__lbl_fail;
                    }
                    list_del((((&raw mut (*(entry)).link)) as *mut list_head));
                    kfree(((entry) as *const core::ffi::c_void));
                    break '__kf_loop_1;
                }
            }
        }
    } // label: fail
    kfree(((hdr) as *const core::ffi::c_void));
    mutex_unlock((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 2068
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_disconn_pipes_per_inst(mut hdl: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ipa_ep_idx_rx: i32 = 0 as i32;
    let mut ipa_ep_idx_tx: i32 = 0 as i32;
    let mut ipa_ep_idx_tx1: i32 = ((1 as i32)).wrapping_neg();
    if ((((hdl) < ((0 as u32)))) || (((hdl) >= ((((2 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2074 as i32), hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2074 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2074 as i32), hdl);
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize))).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2079 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2079 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2079 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (((((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) >= ((0 as u32)))) && ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) < ((((2 as i32)) as u32)))))) && (((hdl) > ((0 as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2088 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2088 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2088 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version);
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Disconnect pipes for hdl %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2092 as i32), hdl);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Disconnect pipes for hdl %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2092 as i32), hdl);
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).num_sys_pipe_needed) as i32)))) { break '__kf_loop_1; }
            if (ipa_teardown_sys_pipe((*((((&raw mut (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).sys_pipe_hdl)) as *mut u32)).wrapping_offset((i) as isize)))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to tear down sys pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2096 as i32), i) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to tear down sys pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2096 as i32), i);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to tear down sys pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2096 as i32), i);
                        }
                    }
                }
                return ((14 as i32)).wrapping_neg();
            }
        }
    }
    if (((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) >= ((((2 as i32)) as u32))) {
        if (((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).inst_id) == ((0 as i32)))) || ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).inst_id) == (((1 as i32)).wrapping_neg())))) {
            ipa_ep_idx_rx = ipa_get_ep_mapping((((12 as i32)) as u32));
            ipa_ep_idx_tx = ipa_get_ep_mapping((((13 as i32)) as u32));
        } else {
            ipa_ep_idx_rx = ipa_get_ep_mapping((((14 as i32)) as u32));
            ipa_ep_idx_tx = ipa_get_ep_mapping((((17 as i32)) as u32));
        }
        if (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).is_tx1_used {
            ipa_ep_idx_tx1 = ipa_get_ep_mapping((((119 as i32)) as u32));
        }
    } else {
        ipa_ep_idx_rx = ipa_get_ep_mapping((((10 as i32)) as u32));
        ipa_ep_idx_tx = ipa_get_ep_mapping((((11 as i32)) as u32));
    }
    if (((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) >= ((((2 as i32)) as u32))) {
        if (ipa3_disconn_wdi3_pipes(ipa_ep_idx_tx, ipa_ep_idx_rx, ipa_ep_idx_tx1)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to tear down wdi pipes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2121 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to tear down wdi pipes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2121 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to tear down wdi pipes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2121 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
    } else {
        if (ipa_disconnect_wdi_pipe((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).tx_pipe_hdl)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to tear down wdi tx pipes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2126 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to tear down wdi tx pipes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2126 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to tear down wdi tx pipes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2126 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if (ipa_disconnect_wdi_pipe((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).rx_pipe_hdl)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to tear down wdi rx pipes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2130 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to tear down wdi rx pipes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2130 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to tear down wdi rx pipes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2130 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
    }
    if (ipa_pm_deregister((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).ipa_pm_hdl)) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to deregister ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2136 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to deregister ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2136 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to deregister ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2136 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).is_ctrl_cb_registered)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        if (ipa_pm_deregister((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).ipa_pm_hdl_ctrl)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to deregister ipa pm ctrl\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2142 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to deregister ipa pm ctrl\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2142 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to deregister ipa pm ctrl\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disconn_pipes_per_inst\0".as_ptr()) as *const u8), (2142 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 2159
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_disable_pipes_per_inst(mut hdl: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ipa_ep_idx_tx: i32 = 0 as i32;
    let mut ipa_ep_idx_rx: i32 = 0 as i32;
    let mut ipa_ep_idx_tx1: i32 = ((1 as i32)).wrapping_neg();
    if ((((hdl) < ((0 as u32)))) || (((hdl) >= ((((2 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2167 as i32), hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2167 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2167 as i32), hdl);
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize))).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2172 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2172 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2172 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (((((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) >= ((0 as u32)))) && ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) < ((((2 as i32)) as u32)))))) && (((hdl) > ((0 as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2180 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2180 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2180 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version);
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) >= ((((2 as i32)) as u32))) {
        if (((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).inst_id) == ((0 as i32)))) || ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).inst_id) == (((1 as i32)).wrapping_neg())))) {
            ipa_ep_idx_rx = ipa_get_ep_mapping((((12 as i32)) as u32));
            ipa_ep_idx_tx = ipa_get_ep_mapping((((13 as i32)) as u32));
        } else {
            ipa_ep_idx_rx = ipa_get_ep_mapping((((14 as i32)) as u32));
            ipa_ep_idx_tx = ipa_get_ep_mapping((((17 as i32)) as u32));
        }
        if (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).is_tx1_used {
            ipa_ep_idx_tx1 = ipa_get_ep_mapping((((119 as i32)) as u32));
        }
    } else {
        ipa_ep_idx_rx = ipa_get_ep_mapping((((10 as i32)) as u32));
        ipa_ep_idx_tx = ipa_get_ep_mapping((((11 as i32)) as u32));
    }
    if (((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) >= ((((2 as i32)) as u32))) {
        if (ipa3_disable_wdi3_pipes(ipa_ep_idx_tx, ipa_ep_idx_rx, ipa_ep_idx_tx1)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to disable wdi pipes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2204 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to disable wdi pipes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2204 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to disable wdi pipes\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2204 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
    } else {
        if (ipa_suspend_wdi_pipe((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).tx_pipe_hdl)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to suspend wdi tx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2209 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to suspend wdi tx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2209 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to suspend wdi tx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2209 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if (ipa_disable_wdi_pipe((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).tx_pipe_hdl)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to disable wdi tx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2213 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to disable wdi tx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2213 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to disable wdi tx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2213 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if (ipa_suspend_wdi_pipe((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).rx_pipe_hdl)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to suspend wdi rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2217 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to suspend wdi rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2217 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to suspend wdi rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2217 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if (ipa_disable_wdi_pipe((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).rx_pipe_hdl)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to disable wdi rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2221 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to disable wdi rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2221 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to disable wdi rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2221 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
    }
    if (atomic_read((((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).is_ctrl_cb_registered)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        ret = ipa_pm_deactivate_sync((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).ipa_pm_hdl_ctrl);
        if (ret) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to deactivate ipa pm ctrl\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2230 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to deactivate ipa pm ctrl\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2230 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to deactivate ipa pm ctrl\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2230 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        atomic_set((((&raw mut ((*((((&raw mut (opt_dpath_info))) as *mut ipa_wdi_opt_dpath_info)).wrapping_offset((hdl) as isize))).ipa_wdi_enable_state)) as *mut atomic_t), (0 as i32));
    }
    ret = ipa_pm_deactivate_sync((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).ipa_pm_hdl);
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2238 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2238 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_disable_pipes_per_inst\0".as_ptr()) as *const u8), (2238 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2246
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_get_outstanding_buffers(mut hdl: u32, mut out: *mut ipa_wdi_outstanding_buffs) -> i32 {
    let mut ipa_ep_idx_tx: i32 = (0 as i32);
    let mut ipa_ep_idx_rx: i32 = (0 as i32);
    if ((out) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_outstanding_buffs))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d invalid params out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_get_outstanding_buffers\0".as_ptr()) as *const u8), (2252 as i32), out) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d invalid params out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_get_outstanding_buffers\0".as_ptr()) as *const u8), (2252 as i32), out);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d invalid params out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_get_outstanding_buffers\0".as_ptr()) as *const u8), (2252 as i32), out);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((hdl) < ((0 as u32)))) || (((hdl) >= ((((2 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_get_outstanding_buffers\0".as_ptr()) as *const u8), (2257 as i32), hdl) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_get_outstanding_buffers\0".as_ptr()) as *const u8), (2257 as i32), hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Invalid Handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_get_outstanding_buffers\0".as_ptr()) as *const u8), (2257 as i32), hdl);
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize))).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_get_outstanding_buffers\0".as_ptr()) as *const u8), (2262 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_get_outstanding_buffers\0".as_ptr()) as *const u8), (2262 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d wdi ctx is not initialized.\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_get_outstanding_buffers\0".as_ptr()) as *const u8), (2262 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (((((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) >= ((0 as u32)))) && ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) < ((((2 as i32)) as u32)))))) && (((hdl) > ((0 as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_get_outstanding_buffers\0".as_ptr()) as *const u8), (2270 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_get_outstanding_buffers\0".as_ptr()) as *const u8), (2270 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d More than one instance not supported for WDI ver = %d\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_get_outstanding_buffers\0".as_ptr()) as *const u8), (2270 as i32), (*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version);
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).wdi_version) >= ((((2 as i32)) as u32))) {
        if (((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).inst_id) == ((0 as i32)))) || ((((*((*((((&raw mut (ipa_wdi_ctx_list))) as *mut *mut ipa_wdi_context)).wrapping_offset((hdl) as isize)))).inst_id) == (((1 as i32)).wrapping_neg())))) {
            ipa_ep_idx_rx = ipa_get_ep_mapping((((12 as i32)) as u32));
            ipa_ep_idx_tx = ipa_get_ep_mapping((((13 as i32)) as u32));
        } else {
            ipa_ep_idx_rx = ipa_get_ep_mapping((((14 as i32)) as u32));
            ipa_ep_idx_tx = ipa_get_ep_mapping((((17 as i32)) as u32));
        }
    } else {
        ipa_ep_idx_rx = ipa_get_ep_mapping((((10 as i32)) as u32));
        ipa_ep_idx_tx = ipa_get_ep_mapping((((11 as i32)) as u32));
    }
    if ((((ipa_ep_idx_tx) < ((0 as i32)))) || (((ipa_ep_idx_rx) < ((0 as i32))))) {
        return ((14 as i32)).wrapping_neg();
    }
    return ipa3_get_outstanding_buffers_wdi3(ipa_ep_idx_rx, ipa_ep_idx_tx, out);
}

// source line 2294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_init(mut r#in: *mut ipa_wdi_init_in_params, mut out: *mut ipa_wdi_init_out_params) -> i32 {
    if ((r#in) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_init_in_params))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d invalid params in=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_init\0".as_ptr()) as *const u8), (2298 as i32), r#in) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d invalid params in=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_init\0".as_ptr()) as *const u8), (2298 as i32), r#in);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d invalid params in=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_init\0".as_ptr()) as *const u8), (2298 as i32), r#in);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(r#in)).inst_id = ((1 as i32)).wrapping_neg();
    return ipa_wdi_init_per_inst(r#in, out);
}

// source line 2307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_cleanup() -> i32 {
    return ipa_wdi_cleanup_per_inst((0 as u32));
}

// source line 2313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_reg_intf(mut r#in: *mut ipa_wdi_reg_intf_in_params) -> i32 {
    if ((r#in) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_reg_intf_in_params))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d invalid params in=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf\0".as_ptr()) as *const u8), (2316 as i32), r#in) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d invalid params in=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf\0".as_ptr()) as *const u8), (2316 as i32), r#in);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d invalid params in=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_reg_intf\0".as_ptr()) as *const u8), (2316 as i32), r#in);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(r#in)).hdl = (0 as u32);
    return ipa_wdi_reg_intf_per_inst(r#in);
}

// source line 2324
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_dereg_intf(mut netdev_name: *const u8) -> i32 {
    return ipa_wdi_dereg_intf_per_inst(netdev_name, (0 as u32));
}

// source line 2330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_conn_pipes(mut r#in: *mut ipa_wdi_conn_in_params, mut out: *mut ipa_wdi_conn_out_params) -> i32 {
    if (!(((!(r#in).is_null()) && (!(out).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes\0".as_ptr()) as *const u8), (2334 as i32), r#in, out) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes\0".as_ptr()) as *const u8), (2334 as i32), r#in, out);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_conn_pipes\0".as_ptr()) as *const u8), (2334 as i32), r#in, out);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(r#in)).hdl = (0 as u32);
    return ipa_wdi_conn_pipes_per_inst(r#in, out);
}

// source line 2343
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_disconn_pipes() -> i32 {
    return ipa_wdi_disconn_pipes_per_inst((0 as u32));
}

// source line 2349
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_enable_pipes() -> i32 {
    return ipa_wdi_enable_pipes_per_inst((0 as u32));
}

// source line 2355
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_disable_pipes() -> i32 {
    return ipa_wdi_disable_pipes_per_inst((0 as u32));
}

// source line 2361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wdi_set_perf_profile(mut profile: *mut ipa_wdi_perf_profile) -> i32 {
    if ((profile) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_perf_profile))) {
        {
            { {
}
_printk(((b"\x013ipa_wdi %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_set_perf_profile\0".as_ptr()) as *const u8), (2364 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wdi %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_set_perf_profile\0".as_ptr()) as *const u8), (2364 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wdi %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_wdi_set_perf_profile\0".as_ptr()) as *const u8), (2364 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return ipa_wdi_set_perf_profile_per_inst((0 as u32), profile);
}

