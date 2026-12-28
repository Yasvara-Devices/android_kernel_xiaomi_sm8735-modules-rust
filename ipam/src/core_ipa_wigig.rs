// ===========================================================================
// LAYER 1: Module Core Logic — ipa_wigig
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_clients/ipa_wigig.c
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
    pub static mut ipa_wigig_ctx: *mut ipa_wigig_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_context);
    pub static ipa_wigig_conn_clients_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(ipa_wigig_read_conn_clients);
__init } };
    pub static ipa_wigig_smmu_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(ipa_wigig_read_smmu_status);
__init } };
}
use __globals::ipa_wigig_ctx;
use __globals::ipa_wigig_conn_clients_ops;
use __globals::ipa_wigig_smmu_ops;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wigig_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wigig_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wigig_cleanup: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wigig_cleanup ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wigig_is_smmu_enabled: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wigig_is_smmu_enabled ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wigig_reg_intf: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wigig_reg_intf ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wigig_dereg_intf: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wigig_dereg_intf ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wigig_conn_rx_pipe: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wigig_conn_rx_pipe ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wigig_save_regs: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wigig_save_regs ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wigig_conn_rx_pipe_smmu: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wigig_conn_rx_pipe_smmu ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wigig_set_perf_profile: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wigig_set_perf_profile ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wigig_conn_client: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wigig_conn_client ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wigig_conn_client_smmu: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wigig_conn_client_smmu ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wigig_disconn_pipe: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wigig_disconn_pipe ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wigig_enable_pipe: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wigig_enable_pipe ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wigig_disable_pipe: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wigig_disable_pipe ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wigig_tx_dp: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wigig_tx_dp ; .previous");

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wigig_init(mut r#in: *mut ipa_wigig_init_in_params, mut out: *mut ipa_wigig_init_out_params) -> i32 {
    let mut inout: ipa_wdi_uc_ready_params = core::mem::zeroed::<ipa_wdi_uc_ready_params>();
    if (((!(!(r#in).is_null()))) || ((!(!(out).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipa_wigig %s:%d invalid params in=%pK, out %pK\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init\0".as_ptr()) as *const u8), (134 as i32), r#in, out) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d invalid params in=%pK, out %pK\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init\0".as_ptr()) as *const u8), (134 as i32), r#in, out);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d invalid params in=%pK, out %pK\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init\0".as_ptr()) as *const u8), (134 as i32), r#in, out);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init\0".as_ptr()) as *const u8), (138 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init\0".as_ptr()) as *const u8), (138 as i32));
            }
        }
    }
    if !(ipa_wigig_ctx).is_null() {
        {
            { {
}
_printk(((b"\x013ipa_wigig %s:%d ipa_wigig_ctx was initialized before\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init\0".as_ptr()) as *const u8), (140 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d ipa_wigig_ctx was initialized before\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init\0".as_ptr()) as *const u8), (140 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d ipa_wigig_ctx was initialized before\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init\0".as_ptr()) as *const u8), (140 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ipa_wigig_ctx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((912u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((912u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_wigig_context);
    if ((ipa_wigig_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_context))) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(ipa_wigig_ctx)).lock)) as *mut mutex), ((b"&ipa_wigig_ctx->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    INIT_LIST_HEAD((((&raw mut (*(ipa_wigig_ctx)).head_intf_list)) as *mut list_head));
    (*(ipa_wigig_ctx)).pseudo_cause_pa = (*(r#in)).pseudo_cause_pa;
    (*(ipa_wigig_ctx)).int_gen_tx_pa = (*(r#in)).int_gen_tx_pa;
    (*(ipa_wigig_ctx)).int_gen_rx_pa = (*(r#in)).int_gen_rx_pa;
    (*(ipa_wigig_ctx)).dma_ep_misc_pa = (*(r#in)).dma_ep_misc_pa;
    (*(ipa_wigig_ctx)).periph_baddr_pa = (*(r#in)).periph_baddr_pa;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d periph_baddr_pa 0x%pa pseudo_cause_pa 0x%pa, int_gen_tx_pa 0x%pa, int_gen_rx_pa 0x%pa, dma_ep_misc_pa 0x%pa\0".as_ptr()) as *const u8), ((b"ipa_wigig_init\0".as_ptr()) as *const u8), (163 as i32), (((&raw mut (*(ipa_wigig_ctx)).periph_baddr_pa)) as *mut u64), (((&raw mut (*(ipa_wigig_ctx)).pseudo_cause_pa)) as *mut u64), (((&raw mut (*(ipa_wigig_ctx)).int_gen_tx_pa)) as *mut u64), (((&raw mut (*(ipa_wigig_ctx)).int_gen_rx_pa)) as *mut u64), (((&raw mut (*(ipa_wigig_ctx)).dma_ep_misc_pa)) as *mut u64));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d periph_baddr_pa 0x%pa pseudo_cause_pa 0x%pa, int_gen_tx_pa 0x%pa, int_gen_rx_pa 0x%pa, dma_ep_misc_pa 0x%pa\0".as_ptr()) as *const u8), ((b"ipa_wigig_init\0".as_ptr()) as *const u8), (163 as i32), (((&raw mut (*(ipa_wigig_ctx)).periph_baddr_pa)) as *mut u64), (((&raw mut (*(ipa_wigig_ctx)).pseudo_cause_pa)) as *mut u64), (((&raw mut (*(ipa_wigig_ctx)).int_gen_tx_pa)) as *mut u64), (((&raw mut (*(ipa_wigig_ctx)).int_gen_rx_pa)) as *mut u64), (((&raw mut (*(ipa_wigig_ctx)).dma_ep_misc_pa)) as *mut u64));
            }
        }
    }
    (inout).notify = (*(r#in)).notify;
    (inout).r#priv = (*(r#in)).r#priv;
    if (ipa3_wigig_internal_init((((&raw mut (inout))) as *mut ipa_wdi_uc_ready_params), (*(r#in)).int_notify, (((&raw mut (*(out)).uc_db_pa)) as *mut u64))) != 0 {
        kfree(((ipa_wigig_ctx) as *const core::ffi::c_void));
        ipa_wigig_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_context);
        return ((14 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d uc_db_pa 0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init\0".as_ptr()) as *const u8), (174 as i32), (((&raw mut (*(out)).uc_db_pa)) as *mut u64));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d uc_db_pa 0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init\0".as_ptr()) as *const u8), (174 as i32), (((&raw mut (*(out)).uc_db_pa)) as *mut u64));
            }
        }
    }
    (*(out)).is_uc_ready = (inout).is_uC_ready;
    (*(out)).lan_rx_napi_enable = ipa_get_lan_rx_napi();
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d LAN RX NAPI enabled = %s\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init\0".as_ptr()) as *const u8), (180 as i32), (if ((((*(out)).lan_rx_napi_enable) as i32)) != 0 { ((b"True\0".as_ptr()) as *mut u8) } else { ((b"False\0".as_ptr()) as *mut u8) }));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d LAN RX NAPI enabled = %s\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init\0".as_ptr()) as *const u8), (180 as i32), (if ((((*(out)).lan_rx_napi_enable) as i32)) != 0 { ((b"True\0".as_ptr()) as *mut u8) } else { ((b"False\0".as_ptr()) as *mut u8) }));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init\0".as_ptr()) as *const u8), (182 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init\0".as_ptr()) as *const u8), (182 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 188
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wigig_cleanup() -> i32 {
    let mut entry: *mut ipa_wigig_intf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_intf_info);
    let mut next: *mut ipa_wigig_intf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_intf_info);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_cleanup\0".as_ptr()) as *const u8), (193 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_cleanup\0".as_ptr()) as *const u8), (193 as i32));
            }
        }
    }
    if (!(!(ipa_wigig_ctx).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    {
        { { let __v: *mut ipa_wigig_intf_info = { {
}
((((((((*((((&raw mut (*(ipa_wigig_ctx)).head_intf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_wigig_intf_info) }; entry = __v; __v }; { let __v: *mut ipa_wigig_intf_info = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_wigig_intf_info) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ipa_wigig_intf_info = next; entry = __v; __v }; { let __v: *mut ipa_wigig_intf_info = { {
}
(((((((((*(next)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_wigig_intf_info) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ipa_wigig_ctx)).head_intf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(entry)).link)) as *mut list_head));
            kfree(((entry) as *const core::ffi::c_void));
        }
    }
    mutex_destroy((((&raw mut (*(ipa_wigig_ctx)).lock)) as *mut mutex));
    ipa_wigig_deinit_debugfs();
    kfree(((ipa_wigig_ctx) as *const core::ffi::c_void));
    ipa_wigig_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_context);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_cleanup\0".as_ptr()) as *const u8), (212 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_cleanup\0".as_ptr()) as *const u8), (212 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wigig_is_smmu_enabled() -> bool {
    let mut r#in: ipa_smmu_in_params = core::mem::zeroed::<ipa_smmu_in_params>();
    let mut out: ipa_smmu_out_params = core::mem::zeroed::<ipa_smmu_out_params>();
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_is_smmu_enabled\0".as_ptr()) as *const u8), (222 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_is_smmu_enabled\0".as_ptr()) as *const u8), (222 as i32));
            }
        }
    }
    (r#in).smmu_client = (((2 as i32)) as u32);
    ipa_get_smmu_params((((&raw mut (r#in))) as *mut ipa_smmu_in_params), (((&raw mut (out))) as *mut ipa_smmu_out_params));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit (%d)\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_is_smmu_enabled\0".as_ptr()) as *const u8), (227 as i32), (((out).smmu_enable) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit (%d)\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_is_smmu_enabled\0".as_ptr()) as *const u8), (227 as i32), (((out).smmu_enable) as i32));
            }
        }
    }
    return (out).smmu_enable;
}

// source line 233
unsafe extern "C" fn ipa_wigig_init_smmu_params() -> i32 {
    let mut r#in: ipa_smmu_in_params = core::mem::zeroed::<ipa_smmu_in_params>();
    let mut out: ipa_smmu_out_params = core::mem::zeroed::<ipa_smmu_out_params>();
    let mut ret: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init_smmu_params\0".as_ptr()) as *const u8), (239 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init_smmu_params\0".as_ptr()) as *const u8), (239 as i32));
            }
        }
    }
    (r#in).smmu_client = (((2 as i32)) as u32);
    ret = ipa_get_smmu_params((((&raw mut (r#in))) as *mut ipa_smmu_in_params), (((&raw mut (out))) as *mut ipa_smmu_out_params));
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_wigig %s:%d couldn't get SMMU params %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init_smmu_params\0".as_ptr()) as *const u8), (244 as i32), ret) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't get SMMU params %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init_smmu_params\0".as_ptr()) as *const u8), (244 as i32), ret);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't get SMMU params %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init_smmu_params\0".as_ptr()) as *const u8), (244 as i32), ret);
                }
            }
        }
        return ret;
    }
    (*(ipa_wigig_ctx)).smmu_en = (out).smmu_enable;
    (*(ipa_wigig_ctx)).shared_cb = (out).shared_cb;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d SMMU (%s), 11ad CB (%s)\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init_smmu_params\0".as_ptr()) as *const u8), (251 as i32), (if ((((out).smmu_enable) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }), (if ((((out).shared_cb) as i32)) != 0 { ((b"shared\0".as_ptr()) as *mut u8) } else { ((b"not shared\0".as_ptr()) as *mut u8) }));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d SMMU (%s), 11ad CB (%s)\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init_smmu_params\0".as_ptr()) as *const u8), (251 as i32), (if ((((out).smmu_enable) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }), (if ((((out).shared_cb) as i32)) != 0 { ((b"shared\0".as_ptr()) as *mut u8) } else { ((b"not shared\0".as_ptr()) as *mut u8) }));
            }
        }
    }
    return (0 as i32);
}

// source line 256
unsafe extern "C" fn ipa_wigig_commit_partial_hdr(mut hdr: *mut ipa_ioc_add_hdr, mut netdev_name: *const u8, mut hdr_info: *mut ipa_wigig_hdr_info) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_commit_partial_hdr\0".as_ptr()) as *const u8), (263 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_commit_partial_hdr\0".as_ptr()) as *const u8), (263 as i32));
            }
        }
    }
    if (!(!(netdev_name).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_wigig %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_commit_partial_hdr\0".as_ptr()) as *const u8), (266 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_commit_partial_hdr\0".as_ptr()) as *const u8), (266 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_commit_partial_hdr\0".as_ptr()) as *const u8), (266 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d dst_mac_addr_offset %d hdr_len %d hdr_type %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_commit_partial_hdr\0".as_ptr()) as *const u8), (273 as i32), (((*(hdr_info)).dst_mac_addr_offset) as i32), (((*(hdr_info)).hdr_len) as i32), (*(hdr_info)).hdr_type);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d dst_mac_addr_offset %d hdr_len %d hdr_type %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_commit_partial_hdr\0".as_ptr()) as *const u8), (273 as i32), (((*(hdr_info)).dst_mac_addr_offset) as i32), (((*(hdr_info)).hdr_len) as i32), (*(hdr_info)).hdr_type);
            }
        }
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
_printk(((b"\x013ipa_wigig %s:%d fail to add partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_commit_partial_hdr\0".as_ptr()) as *const u8), (292 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d fail to add partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_commit_partial_hdr\0".as_ptr()) as *const u8), (292 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d fail to add partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_commit_partial_hdr\0".as_ptr()) as *const u8), (292 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_commit_partial_hdr\0".as_ptr()) as *const u8), (296 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_commit_partial_hdr\0".as_ptr()) as *const u8), (296 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 301
unsafe extern "C" fn ipa_wigig_get_devname(mut netdev_name: *mut u8) -> i32 {
    let mut entry: *mut ipa_wigig_intf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_intf_info);
    mutex_lock((((&raw mut (*(ipa_wigig_ctx)).lock)) as *mut mutex));
    if (!((list_is_singular((((((&raw mut (*(ipa_wigig_ctx)).head_intf_list)) as *mut list_head)) as *const list_head))) != 0)) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d list is not singular, was an IF registered?\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_devname\0".as_ptr()) as *const u8), (308 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d list is not singular, was an IF registered?\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_devname\0".as_ptr()) as *const u8), (308 as i32));
                }
            }
        }
        mutex_unlock((((&raw mut (*(ipa_wigig_ctx)).lock)) as *mut mutex));
        return ((14 as i32)).wrapping_neg();
    }
    entry = { {
}
((((((((*((((&raw mut (*(ipa_wigig_ctx)).head_intf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_wigig_intf_info) };
    sized_strscpy(netdev_name, (((((&raw mut (*(entry)).netdev_name)) as *mut u8)) as *const u8), (((32 as i32)) as u64));
    mutex_unlock((((&raw mut (*(ipa_wigig_ctx)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 322
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wigig_reg_intf(mut r#in: *mut ipa_wigig_reg_intf_in_params) -> i32 {
    let mut new_intf: *mut ipa_wigig_intf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_intf_info);
    let mut entry: *mut ipa_wigig_intf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_intf_info);
    let mut tx: ipa_tx_intf = core::mem::zeroed::<ipa_tx_intf>();
    let mut rx: ipa_rx_intf = core::mem::zeroed::<ipa_rx_intf>();
    let mut tx_prop: [ipa_ioc_tx_intf_prop; 2] = core::mem::zeroed::<[ipa_ioc_tx_intf_prop; 2]>();
    let mut rx_prop: [ipa_ioc_rx_intf_prop; 2] = core::mem::zeroed::<[ipa_ioc_rx_intf_prop; 2]>();
    let mut hdr: *mut ipa_ioc_add_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_hdr);
    let mut del_hdr: *mut ipa_ioc_del_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_del_hdr);
    let mut len: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail: {
        '__lbl_fail_alloc_hdr: {
            '__lbl_fail_commit_hdr: {
                '__lbl_fail_register: {
                    '__lbl_fail_sendmsg: {
                        del_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_del_hdr);
                        ret = (0 as i32);
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (336 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (336 as i32));
                                }
                            }
                        }
                        if ((r#in) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_reg_intf_in_params))) {
                            {
                                { {
}
_printk(((b"\x013ipa_wigig %s:%d invalid params in=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (339 as i32), r#in) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d invalid params in=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (339 as i32), r#in);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d invalid params in=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (339 as i32), r#in);
                                    }
                                }
                            }
                            return ((22 as i32)).wrapping_neg();
                        }
                        if (!(!(ipa_wigig_ctx).is_null())) {
                            {
                                { {
}
_printk(((b"\x013ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (344 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (344 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (344 as i32));
                                    }
                                }
                            }
                            return ((1 as i32)).wrapping_neg();
                        }
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d register interface for netdev %s, MAC 0x[%X][%X][%X][%X][%X][%X]\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (352 as i32), (*(r#in)).netdev_name, (((*((((&raw mut (*(r#in)).netdev_mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).netdev_mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).netdev_mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).netdev_mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).netdev_mac)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).netdev_mac)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d register interface for netdev %s, MAC 0x[%X][%X][%X][%X][%X][%X]\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (352 as i32), (*(r#in)).netdev_name, (((*((((&raw mut (*(r#in)).netdev_mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).netdev_mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).netdev_mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).netdev_mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).netdev_mac)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).netdev_mac)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32));
                                }
                            }
                        }
                        mutex_lock((((&raw mut (*(ipa_wigig_ctx)).lock)) as *mut mutex));
                        {
                            entry = { {
}
((((((((*((((&raw mut (*(ipa_wigig_ctx)).head_intf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_wigig_intf_info) };
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa_wigig_intf_info = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_wigig_intf_info) }; entry = __v; __v }; }
                                if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ipa_wigig_ctx)).head_intf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                                if ((strcmp((((((&raw mut (*(entry)).netdev_name)) as *mut u8)) as *const u8), (*(r#in)).netdev_name)) == ((0 as i32))) {
                                    {
                                        (0 as i32);
                                        {
                                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d intf was added before.\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (357 as i32));
                                            }
                                        }
                                        {
                                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d intf was added before.\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (357 as i32));
                                            }
                                        }
                                    }
                                    mutex_unlock((((&raw mut (*(ipa_wigig_ctx)).lock)) as *mut mutex));
                                    return (0 as i32);
                                }
                            }
                        }
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d intf was not added before, proceed.\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (362 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d intf was not added before, proceed.\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (362 as i32));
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
_res } }) as *mut ipa_wigig_intf_info);
                        if ((new_intf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_intf_info))) {
                            ret = ((12 as i32)).wrapping_neg();
                            break '__lbl_fail;
                        }
                        INIT_LIST_HEAD((((&raw mut (*(new_intf)).link)) as *mut list_head));
                        sized_strscpy((((&raw mut (*(new_intf)).netdev_name)) as *mut u8), (*(r#in)).netdev_name, (32 as u64));
                        (*(new_intf)).hdr_len = ((*((((&raw mut (*(r#in)).hdr_info)) as *mut ipa_wigig_hdr_info)).wrapping_offset(((0 as i32)) as isize))).hdr_len;
                        memcpy((((((&raw mut (*(new_intf)).netdev_mac)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(r#in)).netdev_mac)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64));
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
                            ret = ((14 as i32)).wrapping_neg();
                            break '__lbl_fail_alloc_hdr;
                        }
                        if (ipa_wigig_commit_partial_hdr(hdr, (*(r#in)).netdev_name, (((&raw mut (*(r#in)).hdr_info)) as *mut ipa_wigig_hdr_info))) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_wigig %s:%d fail to commit partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (386 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d fail to commit partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (386 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d fail to commit partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (386 as i32));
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
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d IPv4 hdr hdl: %d IPv6 hdr hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (394 as i32), ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((0 as i32)) as isize))).hdr_hdl, ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((1 as i32)) as isize))).hdr_hdl);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d IPv4 hdr hdl: %d IPv6 hdr hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (394 as i32), ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((0 as i32)) as isize))).hdr_hdl, ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((1 as i32)) as isize))).hdr_hdl);
                                }
                            }
                        }
                        (tx).num_props = (((2 as i32)) as u32);
                        (tx).prop = (((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop);
                        memset((((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)) as *mut core::ffi::c_void), (0 as i32), (400u64));
                        ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).ip = (0 as u32);
                        ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).dst_pipe = (((87 as i32)) as u32);
                        ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).hdr_l2_type = ((*((((&raw mut (*(r#in)).hdr_info)) as *mut ipa_wigig_hdr_info)).wrapping_offset(((0 as i32)) as isize))).hdr_type;
                        sized_strscpy((((&raw mut ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).hdr_name)) as *mut u8), (((((&raw mut ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((0 as i32)) as isize))).name)) as *mut u8)) as *const u8), (32 as u64));
                        ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).ip = (((1 as i32)) as u32);
                        ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).dst_pipe = (((87 as i32)) as u32);
                        ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).hdr_l2_type = ((*((((&raw mut (*(r#in)).hdr_info)) as *mut ipa_wigig_hdr_info)).wrapping_offset(((1 as i32)) as isize))).hdr_type;
                        sized_strscpy((((&raw mut ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).hdr_name)) as *mut u8), (((((&raw mut ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((1 as i32)) as isize))).name)) as *mut u8)) as *const u8), (32 as u64));
                        (rx).num_props = (((2 as i32)) as u32);
                        (rx).prop = (((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop);
                        memset((((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)) as *mut core::ffi::c_void), (0 as i32), (328u64));
                        ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).ip = (0 as u32);
                        ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).src_pipe = (((86 as i32)) as u32);
                        ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((0 as i32)) as isize))).hdr_l2_type = ((*((((&raw mut (*(r#in)).hdr_info)) as *mut ipa_wigig_hdr_info)).wrapping_offset(((0 as i32)) as isize))).hdr_type;
                        ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).ip = (((1 as i32)) as u32);
                        ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).src_pipe = (((86 as i32)) as u32);
                        ((*((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)).wrapping_offset(((1 as i32)) as isize))).hdr_l2_type = ((*((((&raw mut (*(r#in)).hdr_info)) as *mut ipa_wigig_hdr_info)).wrapping_offset(((1 as i32)) as isize))).hdr_type;
                        if (ipa_register_intf((*(r#in)).netdev_name, (((((&raw mut (tx))) as *mut ipa_tx_intf)) as *const ipa_tx_intf), (((((&raw mut (rx))) as *mut ipa_rx_intf)) as *const ipa_rx_intf))) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_wigig %s:%d fail to add interface prop\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (431 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d fail to add interface prop\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (431 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d fail to add interface prop\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (431 as i32));
                                    }
                                }
                            }
                            ret = ((14 as i32)).wrapping_neg();
                            break '__lbl_fail_register;
                        }
                        if (ipa_wigig_send_wlan_msg((((6 as i32)) as u32), (*(r#in)).netdev_name, (((&raw mut (*(r#in)).netdev_mac)) as *mut u8))) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_wigig %s:%d couldn't send msg to IPACM\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (439 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't send msg to IPACM\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (439 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't send msg to IPACM\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (439 as i32));
                                    }
                                }
                            }
                            ret = ((14 as i32)).wrapping_neg();
                            break '__lbl_fail_sendmsg;
                        }
                        list_add((((&raw mut (*(new_intf)).link)) as *mut list_head), (((&raw mut (*(ipa_wigig_ctx)).head_intf_list)) as *mut list_head));
                        kfree(((hdr) as *const core::ffi::c_void));
                        mutex_unlock((((&raw mut (*(ipa_wigig_ctx)).lock)) as *mut mutex));
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (449 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_reg_intf\0".as_ptr()) as *const u8), (449 as i32));
                                }
                            }
                        }
                        return (0 as i32);
                    } // label: fail_sendmsg
                    ipa_deregister_intf((*(r#in)).netdev_name);
                } // label: fail_register
                del_hdr = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kzalloc_noprof((20 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kzalloc_noprof((20 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut ipa_ioc_del_hdr);
                if !(del_hdr).is_null() {
                    (*(del_hdr)).commit = (((1 as i32)) as u8);
                    (*(del_hdr)).num_hdls = (((2 as i32)) as u8);
                    ((*((((&raw mut (*(del_hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((0 as i32)) as isize))).hdl = (*((((&raw mut (*(new_intf)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                    ((*((((&raw mut (*(del_hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((1 as i32)) as isize))).hdl = (*((((&raw mut (*(new_intf)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
                    ipa_del_hdr(del_hdr);
                    kfree(((del_hdr) as *const core::ffi::c_void));
                }
                (*((((&raw mut (*(new_intf)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
                (*((((&raw mut (*(new_intf)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
            } // label: fail_commit_hdr
            kfree(((hdr) as *const core::ffi::c_void));
        } // label: fail_alloc_hdr
        kfree(((new_intf) as *const core::ffi::c_void));
    } // label: fail
    mutex_unlock((((&raw mut (*(ipa_wigig_ctx)).lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 476
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wigig_dereg_intf(mut netdev_name: *const u8) -> i32 {
    let mut len: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut hdr: *mut ipa_ioc_del_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_del_hdr);
    let mut entry: *mut ipa_wigig_intf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_intf_info);
    let mut next: *mut ipa_wigig_intf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_intf_info);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail: {
        hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_del_hdr);
        if (!(!(netdev_name).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa_wigig %s:%d no netdev name\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_dereg_intf\0".as_ptr()) as *const u8), (484 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d no netdev name\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_dereg_intf\0".as_ptr()) as *const u8), (484 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d no netdev name\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_dereg_intf\0".as_ptr()) as *const u8), (484 as i32));
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d netdev %s\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_dereg_intf\0".as_ptr()) as *const u8), (488 as i32), netdev_name);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d netdev %s\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_dereg_intf\0".as_ptr()) as *const u8), (488 as i32), netdev_name);
                }
            }
        }
        if (!(!(ipa_wigig_ctx).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_dereg_intf\0".as_ptr()) as *const u8), (491 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_dereg_intf\0".as_ptr()) as *const u8), (491 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_dereg_intf\0".as_ptr()) as *const u8), (491 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ipa_wigig_ctx)).lock)) as *mut mutex));
        ret = ((14 as i32)).wrapping_neg();
        {
            { { let __v: *mut ipa_wigig_intf_info = { {
}
((((((((*((((&raw mut (*(ipa_wigig_ctx)).head_intf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_wigig_intf_info) }; entry = __v; __v }; { let __v: *mut ipa_wigig_intf_info = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_wigig_intf_info) }; next = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ipa_wigig_intf_info = next; entry = __v; __v }; { let __v: *mut ipa_wigig_intf_info = { {
}
(((((((((*(next)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_wigig_intf_info) }; next = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ipa_wigig_ctx)).head_intf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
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
                        mutex_unlock((((&raw mut (*(ipa_wigig_ctx)).lock)) as *mut mutex));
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
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d IPv4 hdr hdl: %d IPv6 hdr hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_dereg_intf\0".as_ptr()) as *const u8), (515 as i32), ((*((((&raw mut (*(hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((0 as i32)) as isize))).hdl, ((*((((&raw mut (*(hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((1 as i32)) as isize))).hdl);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d IPv4 hdr hdl: %d IPv6 hdr hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_dereg_intf\0".as_ptr()) as *const u8), (515 as i32), ((*((((&raw mut (*(hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((0 as i32)) as isize))).hdl, ((*((((&raw mut (*(hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((1 as i32)) as isize))).hdl);
                            }
                        }
                    }
                    if (ipa_del_hdr(hdr)) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa_wigig %s:%d fail to delete partial header\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_dereg_intf\0".as_ptr()) as *const u8), (519 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d fail to delete partial header\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_dereg_intf\0".as_ptr()) as *const u8), (519 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d fail to delete partial header\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_dereg_intf\0".as_ptr()) as *const u8), (519 as i32));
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
_printk(((b"\x013ipa_wigig %s:%d fail to del interface props\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_dereg_intf\0".as_ptr()) as *const u8), (525 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d fail to del interface props\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_dereg_intf\0".as_ptr()) as *const u8), (525 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d fail to del interface props\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_dereg_intf\0".as_ptr()) as *const u8), (525 as i32));
                                }
                            }
                        }
                        ret = ((14 as i32)).wrapping_neg();
                        break '__lbl_fail;
                    }
                    if (ipa_wigig_send_wlan_msg((((7 as i32)) as u32), (((((&raw mut (*(entry)).netdev_name)) as *mut u8)) as *const u8), (((&raw mut (*(entry)).netdev_mac)) as *mut u8))) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa_wigig %s:%d couldn't send msg to IPACM\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_dereg_intf\0".as_ptr()) as *const u8), (533 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't send msg to IPACM\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_dereg_intf\0".as_ptr()) as *const u8), (533 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't send msg to IPACM\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_dereg_intf\0".as_ptr()) as *const u8), (533 as i32));
                                }
                            }
                        }
                        ret = ((14 as i32)).wrapping_neg();
                        break '__lbl_fail;
                    }
                    list_del((((&raw mut (*(entry)).link)) as *mut list_head));
                    kfree(((entry) as *const core::ffi::c_void));
                    ret = (0 as i32);
                    break '__kf_loop_1;
                }
            }
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_dereg_intf\0".as_ptr()) as *const u8), (545 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_dereg_intf\0".as_ptr()) as *const u8), (545 as i32));
                }
            }
        }
    } // label: fail
    kfree(((hdr) as *const core::ffi::c_void));
    mutex_unlock((((&raw mut (*(ipa_wigig_ctx)).lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 553
unsafe extern "C" fn ipa_wigig_pm_cb(mut p: *mut core::ffi::c_void, mut event: u32) {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d received pm event %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_pm_cb\0".as_ptr()) as *const u8), (555 as i32), event);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d received pm event %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_pm_cb\0".as_ptr()) as *const u8), (555 as i32), event);
            }
        }
    }
}

// source line 558
unsafe extern "C" fn ipa_wigig_store_pipe_info(mut pipe: *mut ipa_wigig_pipe_setup_info, mut idx: u32) -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d idx %d: desc_ring HWHEAD_pa %pa, HWTAIL_pa %pa, status_ring HWHEAD_pa %pa, HWTAIL_pa %pa\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_pipe_info\0".as_ptr()) as *const u8), (567 as i32), idx, (((&raw mut (*(pipe)).desc_ring_HWHEAD_pa)) as *mut u64), (((&raw mut (*(pipe)).desc_ring_HWTAIL_pa)) as *mut u64), (((&raw mut (*(pipe)).status_ring_HWHEAD_pa)) as *mut u64), (((&raw mut (*(pipe)).status_ring_HWTAIL_pa)) as *mut u64));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d idx %d: desc_ring HWHEAD_pa %pa, HWTAIL_pa %pa, status_ring HWHEAD_pa %pa, HWTAIL_pa %pa\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_pipe_info\0".as_ptr()) as *const u8), (567 as i32), idx, (((&raw mut (*(pipe)).desc_ring_HWHEAD_pa)) as *mut u64), (((&raw mut (*(pipe)).desc_ring_HWTAIL_pa)) as *mut u64), (((&raw mut (*(pipe)).status_ring_HWHEAD_pa)) as *mut u64), (((&raw mut (*(pipe)).status_ring_HWTAIL_pa)) as *mut u64));
            }
        }
    }
    ((*((((&raw mut ((*(ipa_wigig_ctx)).pipes).flat)) as *mut ipa_wigig_pipe_setup_info)).wrapping_offset((idx) as isize))).desc_ring_HWHEAD_pa = (*(pipe)).desc_ring_HWHEAD_pa;
    ((*((((&raw mut ((*(ipa_wigig_ctx)).pipes).flat)) as *mut ipa_wigig_pipe_setup_info)).wrapping_offset((idx) as isize))).desc_ring_HWTAIL_pa = (*(pipe)).desc_ring_HWTAIL_pa;
    ((*((((&raw mut ((*(ipa_wigig_ctx)).pipes).flat)) as *mut ipa_wigig_pipe_setup_info)).wrapping_offset((idx) as isize))).status_ring_HWHEAD_pa = (*(pipe)).status_ring_HWHEAD_pa;
    ((*((((&raw mut ((*(ipa_wigig_ctx)).pipes).flat)) as *mut ipa_wigig_pipe_setup_info)).wrapping_offset((idx) as isize))).status_ring_HWTAIL_pa = (*(pipe)).status_ring_HWTAIL_pa;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_pipe_info\0".as_ptr()) as *const u8), (581 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_pipe_info\0".as_ptr()) as *const u8), (581 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 586
unsafe extern "C" fn ipa_wigig_pipe_to_bit_val(mut client: i32) -> u8 {
    let mut shift_val: u8 = 0 as u8;
    match ((client) as i128) {
        86 => '__kf_sw_1: {
            shift_val = (((1 as i32)) as u8);
            break '__kf_sw_1;
        },
        87 => '__kf_sw_1: {
            shift_val = (((2 as i32)) as u8);
            break '__kf_sw_1;
        },
        89 => '__kf_sw_1: {
            shift_val = (((4 as i32)) as u8);
            break '__kf_sw_1;
        },
        91 => '__kf_sw_1: {
            shift_val = (((8 as i32)) as u8);
            break '__kf_sw_1;
        },
        93 => '__kf_sw_1: {
            shift_val = (((16 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_wigig %s:%d invalid pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_pipe_to_bit_val\0".as_ptr()) as *const u8), (607 as i32), client) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d invalid pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_pipe_to_bit_val\0".as_ptr()) as *const u8), (607 as i32), client);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d invalid pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_pipe_to_bit_val\0".as_ptr()) as *const u8), (607 as i32), client);
                    }
                }
            }
            return (((1 as i32)) as u8);
        },
    }
    return shift_val;
}

// source line 614
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wigig_conn_rx_pipe(mut r#in: *mut ipa_wigig_conn_rx_in_params, mut out: *mut ipa_wigig_conn_out_params) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut pm_params: ipa_pm_register_params = core::mem::zeroed::<ipa_pm_register_params>();
    '__lbl_fail_pm: {
        '__lbl_fail_msi: {
            '__lbl_fail_connect_pipe: {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (620 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (620 as i32));
                        }
                    }
                }
                if (((!(!(r#in).is_null()))) || ((!(!(out).is_null())))) {
                    {
                        { {
}
_printk(((b"\x013ipa_wigig %s:%d empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (623 as i32), r#in, out) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (623 as i32), r#in, out);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (623 as i32), r#in, out);
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                if (!(!(ipa_wigig_ctx).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (628 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (628 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (628 as i32));
                            }
                        }
                    }
                    return ((1 as i32)).wrapping_neg();
                }
                ret = ipa3_uc_state_check();
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_wigig %s:%d uC not ready\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (634 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d uC not ready\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (634 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d uC not ready\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (634 as i32));
                            }
                        }
                    }
                    return ret;
                }
                if (ipa_wigig_init_smmu_params()) != 0 {
                    return ((22 as i32)).wrapping_neg();
                }
                if (*(ipa_wigig_ctx)).smmu_en {
                    {
                        { {
}
_printk(((b"\x013ipa_wigig %s:%d IPA SMMU is enabled, wrong API used\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (642 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d IPA SMMU is enabled, wrong API used\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (642 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d IPA SMMU is enabled, wrong API used\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (642 as i32));
                            }
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                memset((((((&raw mut (pm_params))) as *mut ipa_pm_register_params)) as *mut core::ffi::c_void), (0 as i32), (32u64));
                (pm_params).name = ((b"wigig\0".as_ptr()) as *const u8);
                (pm_params).callback = Some(ipa_wigig_pm_cb);
                (pm_params).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                (pm_params).group = (0 as u32);
                if (ipa_pm_register((((&raw mut (pm_params))) as *mut ipa_pm_register_params), (((&raw mut (*(ipa_wigig_ctx)).ipa_pm_hdl)) as *mut u32))) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_wigig %s:%d fail to register ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (652 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d fail to register ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (652 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d fail to register ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (652 as i32));
                            }
                        }
                    }
                    ret = ((14 as i32)).wrapping_neg();
                    break '__lbl_fail_pm;
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d pm hdl %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (656 as i32), (*(ipa_wigig_ctx)).ipa_pm_hdl);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d pm hdl %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (656 as i32), (*(ipa_wigig_ctx)).ipa_pm_hdl);
                        }
                    }
                }
                ret = ipa3_wigig_uc_msi_init(((1 as i32)) != 0, (*(ipa_wigig_ctx)).periph_baddr_pa, (*(ipa_wigig_ctx)).pseudo_cause_pa, (*(ipa_wigig_ctx)).int_gen_tx_pa, (*(ipa_wigig_ctx)).int_gen_rx_pa, (*(ipa_wigig_ctx)).dma_ep_misc_pa);
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_wigig %s:%d failed configuring msi regs at uC\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (665 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d failed configuring msi regs at uC\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (665 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d failed configuring msi regs at uC\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (665 as i32));
                            }
                        }
                    }
                    ret = ((14 as i32)).wrapping_neg();
                    break '__lbl_fail_msi;
                }
                if (ipa3_conn_wigig_rx_pipe_i(((r#in) as *mut core::ffi::c_void), out, (((&raw mut (*(ipa_wigig_ctx)).parent)) as *mut *mut dentry))) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_wigig %s:%d fail to connect rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (671 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d fail to connect rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (671 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d fail to connect rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (671 as i32));
                            }
                        }
                    }
                    ret = ((14 as i32)).wrapping_neg();
                    break '__lbl_fail_connect_pipe;
                }
                (*(ipa_wigig_ctx)).tx_notify = (*(r#in)).notify;
                (*(ipa_wigig_ctx)).r#priv = (*(r#in)).r#priv;
                if !((*(ipa_wigig_ctx)).parent).is_null() {
                    ipa_wigig_init_debugfs((*(ipa_wigig_ctx)).parent);
                }
                ipa_wigig_store_pipe_info((((&raw mut ((*(ipa_wigig_ctx)).pipes).flat)) as *mut ipa_wigig_pipe_setup_info), (0 as u32));
                { let __lp = ((&raw mut (*(ipa_wigig_ctx)).conn_pipes)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((ipa_wigig_pipe_to_bit_val((86 as i32))) as i32)) as u8))); *__lp = __nv; __nv };
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (688 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe\0".as_ptr()) as *const u8), (688 as i32));
                        }
                    }
                }
                return (0 as i32);
            } // label: fail_connect_pipe
            ipa3_wigig_uc_msi_init(((0 as i32)) != 0, (*(ipa_wigig_ctx)).periph_baddr_pa, (*(ipa_wigig_ctx)).pseudo_cause_pa, (*(ipa_wigig_ctx)).int_gen_tx_pa, (*(ipa_wigig_ctx)).int_gen_rx_pa, (*(ipa_wigig_ctx)).dma_ep_misc_pa);
        } // label: fail_msi
        ipa_pm_deregister((*(ipa_wigig_ctx)).ipa_pm_hdl);
    } // label: fail_pm
    return ret;
    0 as i32
}

// source line 706
unsafe extern "C" fn ipa_wigig_client_to_idx(mut client: u32, mut idx: *mut u32) -> i32 {
    match ((client) as i128) {
        87 => '__kf_sw_1: {
            (*(idx)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        89 => '__kf_sw_1: {
            (*(idx)) = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        91 => '__kf_sw_1: {
            (*(idx)) = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        93 => '__kf_sw_1: {
            (*(idx)) = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_wigig %s:%d invalid client %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_client_to_idx\0".as_ptr()) as *const u8), (723 as i32), client) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d invalid client %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_client_to_idx\0".as_ptr()) as *const u8), (723 as i32), client);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d invalid client %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_client_to_idx\0".as_ptr()) as *const u8), (723 as i32), client);
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 730
unsafe extern "C" fn ipa_wigig_clean_pipe_info(mut idx: u32) -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d cleaning pipe %d info\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_clean_pipe_info\0".as_ptr()) as *const u8), (732 as i32), idx);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d cleaning pipe %d info\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_clean_pipe_info\0".as_ptr()) as *const u8), (732 as i32), idx);
            }
        }
    }
    if ((idx) >= ((((5 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_wigig %s:%d invalid index %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_clean_pipe_info\0".as_ptr()) as *const u8), (735 as i32), idx) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d invalid index %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_clean_pipe_info\0".as_ptr()) as *const u8), (735 as i32), idx);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d invalid index %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_clean_pipe_info\0".as_ptr()) as *const u8), (735 as i32), idx);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (*(ipa_wigig_ctx)).smmu_en {
        sg_free_table((((&raw mut ((*((((&raw mut ((*(ipa_wigig_ctx)).pipes).smmu)) as *mut ipa_wigig_pipe_setup_info_smmu)).wrapping_offset((idx) as isize))).desc_ring_base)) as *mut sg_table));
        sg_free_table((((&raw mut ((*((((&raw mut ((*(ipa_wigig_ctx)).pipes).smmu)) as *mut ipa_wigig_pipe_setup_info_smmu)).wrapping_offset((idx) as isize))).status_ring_base)) as *mut sg_table));
        memset(((((((&raw mut ((*(ipa_wigig_ctx)).pipes).smmu)) as *mut ipa_wigig_pipe_setup_info_smmu)).wrapping_offset((idx) as isize)) as *mut core::ffi::c_void), (0 as i32), (96u64));
    } else {
        memset(((((((&raw mut ((*(ipa_wigig_ctx)).pipes).flat)) as *mut ipa_wigig_pipe_setup_info)).wrapping_offset((idx) as isize)) as *mut core::ffi::c_void), (0 as i32), (64u64));
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_clean_pipe_info\0".as_ptr()) as *const u8), (753 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_clean_pipe_info\0".as_ptr()) as *const u8), (753 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 758
unsafe extern "C" fn ipa_wigig_clone_sg_table(mut source: *mut sg_table, mut dst: *mut sg_table) -> i32 {
    let mut next: *mut scatterlist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    let mut s: *mut scatterlist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    let mut sglist: *mut scatterlist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    let mut i: i32 = 0 as i32;
    let mut nents: i32 = (((*(source)).nents) as i32);
    if (sg_alloc_table(dst, ((nents) as u32), (3264 as u32))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    next = (*(dst)).sgl;
    sglist = (*(source)).sgl;
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut scatterlist = sglist; s = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __v: *mut scatterlist = sg_next(s); s = __v; __v } }; }
            if !(((i) < (nents))) { break '__kf_loop_1; }
            (*(next)) = (*(s));
            next = sg_next(next);
        }
    }
    (*(dst)).nents = ((nents) as u32);
    (*(dst)).orig_nents = (*(source)).orig_nents;
    return (0 as i32);
}

// source line 779
unsafe extern "C" fn ipa_wigig_store_pipe_smmu_info(mut pipe_smmu: *mut ipa_wigig_pipe_setup_info_smmu, mut idx: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_fail_desc: {
        '__lbl_fail_stat: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d idx %d: desc_ring HWHEAD_pa %pa, HWTAIL_pa %pa, status_ring HWHEAD_pa %pa, HWTAIL_pa %pa, desc_ring_base 0x%llx, status_ring_base 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_pipe_smmu_info\0".as_ptr()) as *const u8), (792 as i32), idx, (((&raw mut (*(pipe_smmu)).desc_ring_HWHEAD_pa)) as *mut u64), (((&raw mut (*(pipe_smmu)).desc_ring_HWTAIL_pa)) as *mut u64), (((&raw mut (*(pipe_smmu)).status_ring_HWHEAD_pa)) as *mut u64), (((&raw mut (*(pipe_smmu)).status_ring_HWTAIL_pa)) as *mut u64), (*(pipe_smmu)).desc_ring_base_iova, (*(pipe_smmu)).status_ring_base_iova);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d idx %d: desc_ring HWHEAD_pa %pa, HWTAIL_pa %pa, status_ring HWHEAD_pa %pa, HWTAIL_pa %pa, desc_ring_base 0x%llx, status_ring_base 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_pipe_smmu_info\0".as_ptr()) as *const u8), (792 as i32), idx, (((&raw mut (*(pipe_smmu)).desc_ring_HWHEAD_pa)) as *mut u64), (((&raw mut (*(pipe_smmu)).desc_ring_HWTAIL_pa)) as *mut u64), (((&raw mut (*(pipe_smmu)).status_ring_HWHEAD_pa)) as *mut u64), (((&raw mut (*(pipe_smmu)).status_ring_HWTAIL_pa)) as *mut u64), (*(pipe_smmu)).desc_ring_base_iova, (*(pipe_smmu)).status_ring_base_iova);
                    }
                }
            }
            ((*((((&raw mut ((*(ipa_wigig_ctx)).pipes).smmu)) as *mut ipa_wigig_pipe_setup_info_smmu)).wrapping_offset((idx) as isize))).desc_ring_HWHEAD_pa = (*(pipe_smmu)).desc_ring_HWHEAD_pa;
            ((*((((&raw mut ((*(ipa_wigig_ctx)).pipes).smmu)) as *mut ipa_wigig_pipe_setup_info_smmu)).wrapping_offset((idx) as isize))).desc_ring_HWTAIL_pa = (*(pipe_smmu)).desc_ring_HWTAIL_pa;
            ((*((((&raw mut ((*(ipa_wigig_ctx)).pipes).smmu)) as *mut ipa_wigig_pipe_setup_info_smmu)).wrapping_offset((idx) as isize))).status_ring_HWHEAD_pa = (*(pipe_smmu)).status_ring_HWHEAD_pa;
            ((*((((&raw mut ((*(ipa_wigig_ctx)).pipes).smmu)) as *mut ipa_wigig_pipe_setup_info_smmu)).wrapping_offset((idx) as isize))).status_ring_HWTAIL_pa = (*(pipe_smmu)).status_ring_HWTAIL_pa;
            ((*((((&raw mut ((*(ipa_wigig_ctx)).pipes).smmu)) as *mut ipa_wigig_pipe_setup_info_smmu)).wrapping_offset((idx) as isize))).desc_ring_base_iova = (*(pipe_smmu)).desc_ring_base_iova;
            ((*((((&raw mut ((*(ipa_wigig_ctx)).pipes).smmu)) as *mut ipa_wigig_pipe_setup_info_smmu)).wrapping_offset((idx) as isize))).status_ring_base_iova = (*(pipe_smmu)).status_ring_base_iova;
            ret = ipa_wigig_clone_sg_table((((&raw mut (*(pipe_smmu)).desc_ring_base)) as *mut sg_table), (((&raw mut ((*((((&raw mut ((*(ipa_wigig_ctx)).pipes).smmu)) as *mut ipa_wigig_pipe_setup_info_smmu)).wrapping_offset((idx) as isize))).desc_ring_base)) as *mut sg_table));
            if (ret) != 0 {
                break '__lbl_fail_desc;
            }
            ret = ipa_wigig_clone_sg_table((((&raw mut (*(pipe_smmu)).status_ring_base)) as *mut sg_table), (((&raw mut ((*((((&raw mut ((*(ipa_wigig_ctx)).pipes).smmu)) as *mut ipa_wigig_pipe_setup_info_smmu)).wrapping_offset((idx) as isize))).status_ring_base)) as *mut sg_table));
            if (ret) != 0 {
                break '__lbl_fail_stat;
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_pipe_smmu_info\0".as_ptr()) as *const u8), (824 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_pipe_smmu_info\0".as_ptr()) as *const u8), (824 as i32));
                    }
                }
            }
            return (0 as i32);
        } // label: fail_stat
        sg_free_table((((&raw mut ((*((((&raw mut ((*(ipa_wigig_ctx)).pipes).smmu)) as *mut ipa_wigig_pipe_setup_info_smmu)).wrapping_offset((idx) as isize))).desc_ring_base)) as *mut sg_table));
        memset((((((&raw mut ((*((((&raw mut ((*(ipa_wigig_ctx)).pipes).smmu)) as *mut ipa_wigig_pipe_setup_info_smmu)).wrapping_offset((idx) as isize))).desc_ring_base)) as *mut sg_table)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    } // label: fail_desc
    return ret;
    0 as i32
}

// source line 835
unsafe extern "C" fn ipa_wigig_get_pipe_smmu_info(mut pipe_smmu: *mut *mut ipa_wigig_pipe_setup_info_smmu, mut idx: u32) -> i32 {
    if ((idx) >= ((((5 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_wigig %s:%d exceeded pipe num %d > %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_pipe_smmu_info\0".as_ptr()) as *const u8), (840 as i32), idx, (5 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exceeded pipe num %d > %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_pipe_smmu_info\0".as_ptr()) as *const u8), (840 as i32), idx, (5 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exceeded pipe num %d > %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_pipe_smmu_info\0".as_ptr()) as *const u8), (840 as i32), idx, (5 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(pipe_smmu)) = (((((((&raw mut ((*(ipa_wigig_ctx)).pipes).smmu)) as *mut ipa_wigig_pipe_setup_info_smmu)).wrapping_offset((idx) as isize))) as *mut ipa_wigig_pipe_setup_info_smmu);
    return (0 as i32);
}

// source line 849
unsafe extern "C" fn ipa_wigig_get_pipe_info(mut pipe: *mut *mut ipa_wigig_pipe_setup_info, mut idx: u32) -> i32 {
    if ((idx) >= ((((5 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_wigig %s:%d exceeded pipe num %d >= %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_pipe_info\0".as_ptr()) as *const u8), (854 as i32), idx, (5 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exceeded pipe num %d >= %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_pipe_info\0".as_ptr()) as *const u8), (854 as i32), idx, (5 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exceeded pipe num %d >= %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_pipe_info\0".as_ptr()) as *const u8), (854 as i32), idx, (5 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(pipe)) = (((((((&raw mut ((*(ipa_wigig_ctx)).pipes).flat)) as *mut ipa_wigig_pipe_setup_info)).wrapping_offset((idx) as isize))) as *mut ipa_wigig_pipe_setup_info);
    return (0 as i32);
}

// source line 863
unsafe extern "C" fn ipa_wigig_get_regs_addr(mut desc_ring_h: *mut *mut core::ffi::c_void, mut desc_ring_t: *mut *mut core::ffi::c_void, mut status_ring_h: *mut *mut core::ffi::c_void, mut status_ring_t: *mut *mut core::ffi::c_void, mut idx: u32) -> i32 {
    let mut pipe: *mut ipa_wigig_pipe_setup_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_pipe_setup_info);
    let mut pipe_smmu: *mut ipa_wigig_pipe_setup_info_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_pipe_setup_info_smmu);
    let mut ret: i32 = 0 as i32;
    '__lbl_fail_map_desc_h: {
        '__lbl_fail_map_desc_t: {
            '__lbl_fail_map_status_h: {
                '__lbl_fail_map_status_t: {
                    ret = (0 as i32);
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (872 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (872 as i32));
                            }
                        }
                    }
                    if ((idx) >= ((((5 as i32)) as u32))) {
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exceeded pipe num %d >= %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (876 as i32), idx, (5 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exceeded pipe num %d >= %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (876 as i32), idx, (5 as i32));
                                }
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                    if (!(!(ipa_wigig_ctx).is_null())) {
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (881 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (881 as i32));
                                }
                            }
                        }
                        return ((1 as i32)).wrapping_neg();
                    }
                    if (!(((((((*(ipa_wigig_ctx)).conn_pipes) as i32)) & (((ipa_wigig_pipe_to_bit_val((86 as i32))) as i32)))) != 0)) {
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d must connect rx pipe before connecting any client\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (888 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d must connect rx pipe before connecting any client\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (888 as i32));
                                }
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                    if (*(ipa_wigig_ctx)).smmu_en {
                        ret = ipa_wigig_get_pipe_smmu_info((((&raw mut (pipe_smmu))) as *mut *mut ipa_wigig_pipe_setup_info_smmu), idx);
                        if (ret) != 0 {
                            return ((22 as i32)).wrapping_neg();
                        }
                        (*(desc_ring_h)) = __ioremap_prot((*(pipe_smmu)).desc_ring_HWHEAD_pa, (4u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
                        if (!(!((*(desc_ring_h))).is_null())) {
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't ioremap desc ring head address\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (901 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't ioremap desc ring head address\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (901 as i32));
                                    }
                                }
                            }
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_fail_map_desc_h;
                        }
                        (*(desc_ring_t)) = __ioremap_prot((*(pipe_smmu)).desc_ring_HWTAIL_pa, (4u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
                        if (!(!((*(desc_ring_t))).is_null())) {
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't ioremap desc ring tail address\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (909 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't ioremap desc ring tail address\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (909 as i32));
                                    }
                                }
                            }
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_fail_map_desc_t;
                        }
                        (*(status_ring_h)) = __ioremap_prot((*(pipe_smmu)).status_ring_HWHEAD_pa, (4u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
                        if (!(!((*(status_ring_h))).is_null())) {
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't ioremap status ring head address\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (917 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't ioremap status ring head address\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (917 as i32));
                                    }
                                }
                            }
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_fail_map_status_h;
                        }
                        (*(status_ring_t)) = __ioremap_prot((*(pipe_smmu)).status_ring_HWTAIL_pa, (4u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
                        if (!(!((*(status_ring_t))).is_null())) {
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't ioremap status ring tail address\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (925 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't ioremap status ring tail address\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (925 as i32));
                                    }
                                }
                            }
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_fail_map_status_t;
                        }
                    } else {
                        ret = ipa_wigig_get_pipe_info((((&raw mut (pipe))) as *mut *mut ipa_wigig_pipe_setup_info), idx);
                        if (ret) != 0 {
                            return ((22 as i32)).wrapping_neg();
                        }
                        (*(desc_ring_h)) = __ioremap_prot((*(pipe)).desc_ring_HWHEAD_pa, (4u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
                        if (!(!((*(desc_ring_h))).is_null())) {
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't ioremap desc ring head address\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (937 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't ioremap desc ring head address\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (937 as i32));
                                    }
                                }
                            }
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_fail_map_desc_h;
                        }
                        (*(desc_ring_t)) = __ioremap_prot((*(pipe)).desc_ring_HWTAIL_pa, (4u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
                        if (!(!((*(desc_ring_t))).is_null())) {
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't ioremap desc ring tail address\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (944 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't ioremap desc ring tail address\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (944 as i32));
                                    }
                                }
                            }
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_fail_map_desc_t;
                        }
                        (*(status_ring_h)) = __ioremap_prot((*(pipe)).status_ring_HWHEAD_pa, (4u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
                        if (!(!((*(status_ring_h))).is_null())) {
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't ioremap status ring head address\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (952 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't ioremap status ring head address\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (952 as i32));
                                    }
                                }
                            }
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_fail_map_status_h;
                        }
                        (*(status_ring_t)) = __ioremap_prot((*(pipe)).status_ring_HWTAIL_pa, (4u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
                        if (!(!((*(status_ring_t))).is_null())) {
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't ioremap status ring tail address\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (960 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't ioremap status ring tail address\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (960 as i32));
                                    }
                                }
                            }
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_fail_map_status_t;
                        }
                    }
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (966 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (966 as i32));
                            }
                        }
                    }
                    return (0 as i32);
                } // label: fail_map_status_t
                iounmap((((*(status_ring_h))) as *mut core::ffi::c_void));
            } // label: fail_map_status_h
            iounmap((((*(desc_ring_t))) as *mut core::ffi::c_void));
        } // label: fail_map_desc_t
        iounmap((((*(desc_ring_h))) as *mut core::ffi::c_void));
    } // label: fail_map_desc_h
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't get regs information idx %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (976 as i32), idx);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't get regs information idx %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_regs_addr\0".as_ptr()) as *const u8), (976 as i32), idx);
            }
        }
    }
    return ret;
    0 as i32
}

// source line 980
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wigig_save_regs() -> i32 {
    let mut desc_ring_h: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut desc_ring_t: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status_ring_h: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status_ring_t: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut int_gen_rx_pa: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut int_gen_tx_pa: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut readval: u32 = 0 as u32;
    let mut pipe_connected: u8 = 0 as u8;
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut mask: u32 = 0 as u32;
    let mut shift: u8 = 0 as u8;
    '__lbl_fail_map_gen_rx: {
        '__lbl_fail_map_gen_tx: {
            desc_ring_h = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            desc_ring_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            status_ring_h = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            status_ring_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            int_gen_rx_pa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            int_gen_tx_pa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            ret = (0 as i32);
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d Start collecting pipes information\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (989 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d Start collecting pipes information\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (989 as i32));
                    }
                }
            }
            if (!(!(ipa_wigig_ctx).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (992 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (992 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (992 as i32));
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            if (!(((((((*(ipa_wigig_ctx)).conn_pipes) as i32)) & (((ipa_wigig_pipe_to_bit_val((86 as i32))) as i32)))) != 0)) {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d must connect rx pipe before connecting any client\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (998 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d must connect rx pipe before connecting any client\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (998 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d must connect rx pipe before connecting any client\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (998 as i32));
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
                    if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
                    pipe_connected = (((((((*(ipa_wigig_ctx)).conn_pipes) as i32)) & ((((1 as i32)) << ((i) as u32))))) as u8);
                    if (pipe_connected) != 0 {
                        ret = ipa_wigig_get_regs_addr((((&raw mut (desc_ring_h))) as *mut *mut core::ffi::c_void), (((&raw mut (desc_ring_t))) as *mut *mut core::ffi::c_void), (((&raw mut (status_ring_h))) as *mut *mut core::ffi::c_void), (((&raw mut (status_ring_t))) as *mut *mut core::ffi::c_void), ((i) as u32));
                        if (ret) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_wigig %s:%d couldn't get registers information on client %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (1015 as i32), i) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't get registers information on client %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (1015 as i32), i);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't get registers information on client %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (1015 as i32), i);
                                    }
                                }
                            }
                            return ((22 as i32)).wrapping_neg();
                        }
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d collecting pipe info of index %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (1019 as i32), i);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d collecting pipe info of index %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (1019 as i32), i);
                                }
                            }
                        }
                        if ((i) == ((0 as i32))) {
                            ((*((((&raw mut ((*(ipa_wigig_ctx)).regs_save).pipes_val)) as *mut ipa_wigig_pipe_values)).wrapping_offset((i) as isize))).dir = (0 as u8);
                        } else {
                            ((*((((&raw mut ((*(ipa_wigig_ctx)).regs_save).pipes_val)) as *mut ipa_wigig_pipe_values)).wrapping_offset((i) as isize))).dir = (((1 as i32)) as u8);
                            ((*((((&raw mut ((*(ipa_wigig_ctx)).regs_save).pipes_val)) as *mut ipa_wigig_pipe_values)).wrapping_offset((i) as isize))).tx_ring_id = ((((i).wrapping_add((1 as i32)))) as u8);
                        }
                        readval = readl_relaxed(((desc_ring_h) as *const core::ffi::c_void));
                        ((*((((&raw mut ((*(ipa_wigig_ctx)).regs_save).pipes_val)) as *mut ipa_wigig_pipe_values)).wrapping_offset((i) as isize))).desc_ring_HWHEAD = readval;
                        if ((i) != ((0 as i32))) {
                            mask = (4294901760 as u32);
                            shift = (((16 as i32)) as u8);
                            if (({ let __a: i32 = ((((*((((&raw mut ((*(ipa_wigig_ctx)).regs_save).pipes_val)) as *mut ipa_wigig_pipe_values)).wrapping_offset((i) as isize))).tx_ring_id) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as i32))) {
                                mask = (((65535 as i32)) as u32);
                                shift = (0 as u8);
                            }
                            ((*((((&raw mut ((*(ipa_wigig_ctx)).regs_save).pipes_val)) as *mut ipa_wigig_pipe_values)).wrapping_offset((i) as isize))).desc_ring_HWHEAD_masked = ((((((readval) & (mask))) >> ((((shift) as i32)) as u32))) as u16);
                        }
                        readval = readl_relaxed(((desc_ring_t) as *const core::ffi::c_void));
                        ((*((((&raw mut ((*(ipa_wigig_ctx)).regs_save).pipes_val)) as *mut ipa_wigig_pipe_values)).wrapping_offset((i) as isize))).desc_ring_HWTAIL = readval;
                        readval = readl_relaxed(((status_ring_h) as *const core::ffi::c_void));
                        ((*((((&raw mut ((*(ipa_wigig_ctx)).regs_save).pipes_val)) as *mut ipa_wigig_pipe_values)).wrapping_offset((i) as isize))).status_ring_HWHEAD = readval;
                        if ((i) == ((0 as i32))) {
                            mask = (4294901760 as u32);
                            shift = (((16 as i32)) as u8);
                        } else {
                            mask = (((65535 as i32)) as u32);
                            shift = (0 as u8);
                        }
                        ((*((((&raw mut ((*(ipa_wigig_ctx)).regs_save).pipes_val)) as *mut ipa_wigig_pipe_values)).wrapping_offset((i) as isize))).status_ring_HWHEAD_masked = ((((((readval) & (mask))) >> ((((shift) as i32)) as u32))) as u16);
                        readval = readl_relaxed(((status_ring_t) as *const core::ffi::c_void));
                        ((*((((&raw mut ((*(ipa_wigig_ctx)).regs_save).pipes_val)) as *mut ipa_wigig_pipe_values)).wrapping_offset((i) as isize))).status_ring_HWTAIL = readval;
                        iounmap(((desc_ring_h) as *mut core::ffi::c_void));
                        iounmap(((desc_ring_t) as *mut core::ffi::c_void));
                        iounmap(((status_ring_h) as *mut core::ffi::c_void));
                        iounmap(((status_ring_t) as *mut core::ffi::c_void));
                    }
                }
            }
            int_gen_rx_pa = __ioremap_prot((*(ipa_wigig_ctx)).int_gen_rx_pa, (4u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
            if (!(!(int_gen_rx_pa).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d couldn't ioremap gen rx address\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (1076 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't ioremap gen rx address\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (1076 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't ioremap gen rx address\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (1076 as i32));
                        }
                    }
                }
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_fail_map_gen_rx;
            }
            int_gen_tx_pa = __ioremap_prot((*(ipa_wigig_ctx)).int_gen_tx_pa, (4u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
            if (!(!(int_gen_tx_pa).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d couldn't ioremap gen tx address\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (1082 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't ioremap gen tx address\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (1082 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't ioremap gen tx address\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (1082 as i32));
                        }
                    }
                }
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_fail_map_gen_tx;
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d collecting int_gen_rx_pa info\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (1087 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d collecting int_gen_rx_pa info\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (1087 as i32));
                    }
                }
            }
            readval = readl_relaxed(((int_gen_rx_pa) as *const core::ffi::c_void));
            ((*(ipa_wigig_ctx)).regs_save).int_gen_rx_val = readval;
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d collecting int_gen_tx_pa info\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (1091 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d collecting int_gen_tx_pa info\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (1091 as i32));
                    }
                }
            }
            readval = readl_relaxed(((int_gen_tx_pa) as *const core::ffi::c_void));
            ((*(ipa_wigig_ctx)).regs_save).int_gen_tx_val = readval;
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d Finish collecting pipes info\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (1095 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d Finish collecting pipes info\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (1095 as i32));
                    }
                }
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (1096 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_save_regs\0".as_ptr()) as *const u8), (1096 as i32));
                    }
                }
            }
            iounmap(((int_gen_tx_pa) as *mut core::ffi::c_void));
        } // label: fail_map_gen_tx
        iounmap(((int_gen_rx_pa) as *mut core::ffi::c_void));
    } // label: fail_map_gen_rx
    return ret;
    0 as i32
}

// source line 1106
unsafe extern "C" fn ipa_wigig_clean_rx_buff_smmu_info() {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d clearing rx buff smmu info\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_clean_rx_buff_smmu_info\0".as_ptr()) as *const u8), (1108 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d clearing rx buff smmu info\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_clean_rx_buff_smmu_info\0".as_ptr()) as *const u8), (1108 as i32));
            }
        }
    }
    sg_free_table((((&raw mut ((*(ipa_wigig_ctx)).rx_buff_smmu).data_buffer_base)) as *mut sg_table));
    memset((((((&raw mut (*(ipa_wigig_ctx)).rx_buff_smmu)) as *mut ipa_wigig_rx_pipe_data_buffer_info_smmu)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_clean_rx_buff_smmu_info\0".as_ptr()) as *const u8), (1115 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_clean_rx_buff_smmu_info\0".as_ptr()) as *const u8), (1115 as i32));
            }
        }
    }
}

// source line 1118
unsafe extern "C" fn ipa_wigig_store_rx_buff_smmu_info(mut dbuff_smmu: *mut ipa_wigig_rx_pipe_data_buffer_info_smmu) -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_rx_buff_smmu_info\0".as_ptr()) as *const u8), (1121 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_rx_buff_smmu_info\0".as_ptr()) as *const u8), (1121 as i32));
            }
        }
    }
    if (ipa_wigig_clone_sg_table((((&raw mut (*(dbuff_smmu)).data_buffer_base)) as *mut sg_table), (((&raw mut ((*(ipa_wigig_ctx)).rx_buff_smmu).data_buffer_base)) as *mut sg_table))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    ((*(ipa_wigig_ctx)).rx_buff_smmu).data_buffer_base_iova = (*(dbuff_smmu)).data_buffer_base_iova;
    ((*(ipa_wigig_ctx)).rx_buff_smmu).data_buffer_size = (*(dbuff_smmu)).data_buffer_size;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_rx_buff_smmu_info\0".as_ptr()) as *const u8), (1131 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_rx_buff_smmu_info\0".as_ptr()) as *const u8), (1131 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 1136
unsafe extern "C" fn ipa_wigig_get_rx_buff_smmu_info(mut dbuff_smmu: *mut *mut ipa_wigig_rx_pipe_data_buffer_info_smmu) -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_rx_buff_smmu_info\0".as_ptr()) as *const u8), (1139 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_rx_buff_smmu_info\0".as_ptr()) as *const u8), (1139 as i32));
            }
        }
    }
    (*(dbuff_smmu)) = (((&raw mut (*(ipa_wigig_ctx)).rx_buff_smmu)) as *mut ipa_wigig_rx_pipe_data_buffer_info_smmu);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_rx_buff_smmu_info\0".as_ptr()) as *const u8), (1143 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_rx_buff_smmu_info\0".as_ptr()) as *const u8), (1143 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 1148
unsafe extern "C" fn ipa_wigig_store_tx_buff_smmu_info(mut dbuff_smmu: *mut ipa_wigig_tx_pipe_data_buffer_info_smmu, mut idx: u32) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut tx_buff_smmu: *mut ipa_wigig_tx_pipe_data_buffer_info_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_tx_pipe_data_buffer_info_smmu);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_iova: {
        '__lbl_fail_sg_clone: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_tx_buff_smmu_info\0".as_ptr()) as *const u8), (1155 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_tx_buff_smmu_info\0".as_ptr()) as *const u8), (1155 as i32));
                    }
                }
            }
            if ((idx) > ((((3 as i32)) as u32))) {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d invalid tx index %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_tx_buff_smmu_info\0".as_ptr()) as *const u8), (1158 as i32), idx) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d invalid tx index %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_tx_buff_smmu_info\0".as_ptr()) as *const u8), (1158 as i32), idx);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d invalid tx index %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_tx_buff_smmu_info\0".as_ptr()) as *const u8), (1158 as i32), idx);
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            tx_buff_smmu = ((((&raw mut (*(ipa_wigig_ctx)).tx_buff_smmu)) as *mut ipa_wigig_tx_pipe_data_buffer_info_smmu)).wrapping_offset((idx) as isize);
            (*(tx_buff_smmu)).data_buffer_base = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((*(dbuff_smmu)).num_buffers) as u64), (16u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((*(dbuff_smmu)).num_buffers) as u64), (16u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sg_table);
            if (!(!((*(tx_buff_smmu)).data_buffer_base).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            (*(tx_buff_smmu)).data_buffer_base_iova = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof((((*(dbuff_smmu)).num_buffers) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof((((*(dbuff_smmu)).num_buffers) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u64);
            if (!(!((*(tx_buff_smmu)).data_buffer_base_iova).is_null())) {
                result = ((12 as i32)).wrapping_neg();
                break '__lbl_fail_iova;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(dbuff_smmu)).num_buffers))) { break '__kf_loop_1; }
                    result = ipa_wigig_clone_sg_table(((*(dbuff_smmu)).data_buffer_base).wrapping_offset((i) as isize), ((*(tx_buff_smmu)).data_buffer_base).wrapping_offset((i) as isize));
                    if (result) != 0 {
                        break '__lbl_fail_sg_clone;
                    }
                    (*((*(tx_buff_smmu)).data_buffer_base_iova).wrapping_offset((i) as isize)) = (*((*(dbuff_smmu)).data_buffer_base_iova).wrapping_offset((i) as isize));
                }
            }
            (*(tx_buff_smmu)).num_buffers = (*(dbuff_smmu)).num_buffers;
            (*(tx_buff_smmu)).data_buffer_size = (*(dbuff_smmu)).data_buffer_size;
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_tx_buff_smmu_info\0".as_ptr()) as *const u8), (1192 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_tx_buff_smmu_info\0".as_ptr()) as *const u8), (1192 as i32));
                    }
                }
            }
            return (0 as i32);
        } // label: fail_sg_clone
        { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old };
        {
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
                sg_free_table(((*(tx_buff_smmu)).data_buffer_base).wrapping_offset((i) as isize));
            }
        }
        kfree((((*(tx_buff_smmu)).data_buffer_base_iova) as *const core::ffi::c_void));
        (*(tx_buff_smmu)).data_buffer_base_iova = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    } // label: fail_iova
    kfree((((*(tx_buff_smmu)).data_buffer_base) as *const core::ffi::c_void));
    (*(tx_buff_smmu)).data_buffer_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    return result;
    0 as i32
}

// source line 1207
unsafe extern "C" fn ipa_wigig_clean_tx_buff_smmu_info(mut idx: u32) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut dbuff_smmu: *mut ipa_wigig_tx_pipe_data_buffer_info_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_tx_pipe_data_buffer_info_smmu);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_clean_tx_buff_smmu_info\0".as_ptr()) as *const u8), (1212 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_clean_tx_buff_smmu_info\0".as_ptr()) as *const u8), (1212 as i32));
            }
        }
    }
    if ((idx) > ((((3 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_wigig %s:%d invalid tx index %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_clean_tx_buff_smmu_info\0".as_ptr()) as *const u8), (1215 as i32), idx) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d invalid tx index %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_clean_tx_buff_smmu_info\0".as_ptr()) as *const u8), (1215 as i32), idx);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d invalid tx index %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_clean_tx_buff_smmu_info\0".as_ptr()) as *const u8), (1215 as i32), idx);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    dbuff_smmu = (((((((&raw mut (*(ipa_wigig_ctx)).tx_buff_smmu)) as *mut ipa_wigig_tx_pipe_data_buffer_info_smmu)).wrapping_offset((idx) as isize))) as *mut ipa_wigig_tx_pipe_data_buffer_info_smmu);
    if (!(!((*(dbuff_smmu)).data_buffer_base).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_wigig %s:%d no pa has been allocated\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_clean_tx_buff_smmu_info\0".as_ptr()) as *const u8), (1222 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d no pa has been allocated\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_clean_tx_buff_smmu_info\0".as_ptr()) as *const u8), (1222 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d no pa has been allocated\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_clean_tx_buff_smmu_info\0".as_ptr()) as *const u8), (1222 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(dbuff_smmu)).num_buffers))) { break '__kf_loop_1; }
            sg_free_table(((*(dbuff_smmu)).data_buffer_base).wrapping_offset((i) as isize));
        }
    }
    kfree((((*(dbuff_smmu)).data_buffer_base) as *const core::ffi::c_void));
    (*(dbuff_smmu)).data_buffer_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    kfree((((*(dbuff_smmu)).data_buffer_base_iova) as *const core::ffi::c_void));
    (*(dbuff_smmu)).data_buffer_base_iova = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    (*(dbuff_smmu)).data_buffer_size = (0 as u32);
    (*(dbuff_smmu)).num_buffers = (0 as u32);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_clean_tx_buff_smmu_info\0".as_ptr()) as *const u8), (1238 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_clean_tx_buff_smmu_info\0".as_ptr()) as *const u8), (1238 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 1243
unsafe extern "C" fn ipa_wigig_get_tx_buff_smmu_info(mut dbuff_smmu: *mut *mut ipa_wigig_tx_pipe_data_buffer_info_smmu, mut idx: u32) -> i32 {
    if ((idx) > ((((3 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_wigig %s:%d invalid tx index %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_tx_buff_smmu_info\0".as_ptr()) as *const u8), (1248 as i32), idx) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d invalid tx index %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_tx_buff_smmu_info\0".as_ptr()) as *const u8), (1248 as i32), idx);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d invalid tx index %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_tx_buff_smmu_info\0".as_ptr()) as *const u8), (1248 as i32), idx);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(dbuff_smmu)) = (((((((&raw mut (*(ipa_wigig_ctx)).tx_buff_smmu)) as *mut ipa_wigig_tx_pipe_data_buffer_info_smmu)).wrapping_offset((idx) as isize))) as *mut ipa_wigig_tx_pipe_data_buffer_info_smmu);
    return (0 as i32);
}

// source line 1257
unsafe extern "C" fn ipa_wigig_store_rx_smmu_info(mut r#in: *mut ipa_wigig_conn_rx_in_params_smmu) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_fail_buff: {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_rx_smmu_info\0".as_ptr()) as *const u8), (1262 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_rx_smmu_info\0".as_ptr()) as *const u8), (1262 as i32));
                }
            }
        }
        ret = ipa_wigig_store_pipe_smmu_info((((&raw mut (*(r#in)).pipe_smmu)) as *mut ipa_wigig_pipe_setup_info_smmu), (0 as u32));
        if (ret) != 0 {
            return ret;
        }
        if (!((*(ipa_wigig_ctx)).shared_cb)) {
            ret = ipa_wigig_store_rx_buff_smmu_info((((&raw mut (*(r#in)).dbuff_smmu)) as *mut ipa_wigig_rx_pipe_data_buffer_info_smmu));
            if (ret) != 0 {
                break '__lbl_fail_buff;
            }
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_rx_smmu_info\0".as_ptr()) as *const u8), (1275 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_rx_smmu_info\0".as_ptr()) as *const u8), (1275 as i32));
                }
            }
        }
        return (0 as i32);
    } // label: fail_buff
    ipa_wigig_clean_pipe_info((0 as u32));
    return ret;
    0 as i32
}

// source line 1284
unsafe extern "C" fn ipa_wigig_store_client_smmu_info(mut r#in: *mut ipa_wigig_conn_tx_in_params_smmu, mut client: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut idx: u32 = 0 as u32;
    '__lbl_fail_buff: {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_client_smmu_info\0".as_ptr()) as *const u8), (1290 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_client_smmu_info\0".as_ptr()) as *const u8), (1290 as i32));
                }
            }
        }
        ret = ipa_wigig_client_to_idx(client, (((&raw mut (idx))) as *mut u32));
        if (ret) != 0 {
            return ret;
        }
        ret = ipa_wigig_store_pipe_smmu_info((((&raw mut (*(r#in)).pipe_smmu)) as *mut ipa_wigig_pipe_setup_info_smmu), idx);
        if (ret) != 0 {
            return ret;
        }
        if (!((*(ipa_wigig_ctx)).shared_cb)) {
            ret = ipa_wigig_store_tx_buff_smmu_info((((&raw mut (*(r#in)).dbuff_smmu)) as *mut ipa_wigig_tx_pipe_data_buffer_info_smmu), ((idx).wrapping_sub((((1 as i32)) as u32))));
            if (ret) != 0 {
                break '__lbl_fail_buff;
            }
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_client_smmu_info\0".as_ptr()) as *const u8), (1307 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_client_smmu_info\0".as_ptr()) as *const u8), (1307 as i32));
                }
            }
        }
        return (0 as i32);
    } // label: fail_buff
    ipa_wigig_clean_pipe_info((0 as u32));
    return ret;
    0 as i32
}

// source line 1316
unsafe extern "C" fn ipa_wigig_get_rx_smmu_info(mut pipe_smmu: *mut *mut ipa_wigig_pipe_setup_info_smmu, mut dbuff_smmu: *mut *mut ipa_wigig_rx_pipe_data_buffer_info_smmu) -> i32 {
    let mut ret: i32 = ipa_wigig_get_pipe_smmu_info(pipe_smmu, (0 as u32));
    if (ret) != 0 {
        return ret;
    }
    ret = ipa_wigig_get_rx_buff_smmu_info(dbuff_smmu);
    if (ret) != 0 {
        return ret;
    }
    return (0 as i32);
}

// source line 1334
unsafe extern "C" fn ipa_wigig_get_tx_smmu_info(mut pipe_smmu: *mut *mut ipa_wigig_pipe_setup_info_smmu, mut dbuff_smmu: *mut *mut ipa_wigig_tx_pipe_data_buffer_info_smmu, mut client: u32) -> i32 {
    let mut idx: u32 = 0 as u32;
    let mut ret: i32 = ipa_wigig_client_to_idx(client, (((&raw mut (idx))) as *mut u32));
    if (ret) != 0 {
        return ret;
    }
    ret = ipa_wigig_get_pipe_smmu_info(pipe_smmu, idx);
    if (ret) != 0 {
        return ret;
    }
    ret = ipa_wigig_get_tx_buff_smmu_info(dbuff_smmu, ((idx).wrapping_sub((((1 as i32)) as u32))));
    if (ret) != 0 {
        return ret;
    }
    return (0 as i32);
}

// source line 1357
unsafe extern "C" fn ipa_wigig_clean_smmu_info(mut client: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    if ((client) == ((((86 as i32)) as u32))) {
        ret = ipa_wigig_clean_pipe_info((0 as u32));
        if (ret) != 0 {
            return ret;
        }
        if (!((*(ipa_wigig_ctx)).shared_cb)) {
            ipa_wigig_clean_rx_buff_smmu_info();
        }
    } else {
        let mut idx: u32 = 0 as u32;
        ret = ipa_wigig_client_to_idx(client, (((&raw mut (idx))) as *mut u32));
        if (ret) != 0 {
            return ret;
        }
        ret = ipa_wigig_clean_pipe_info(idx);
        if (ret) != 0 {
            return ret;
        }
        if (!((*(ipa_wigig_ctx)).shared_cb)) {
            ret = ipa_wigig_clean_tx_buff_smmu_info(((idx).wrapping_sub((((1 as i32)) as u32))));
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d cleaned tx pipe info but wasn't able to clean buff info, client %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_clean_smmu_info\0".as_ptr()) as *const u8), (1383 as i32), client) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d cleaned tx pipe info but wasn't able to clean buff info, client %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_clean_smmu_info\0".as_ptr()) as *const u8), (1383 as i32), client);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d cleaned tx pipe info but wasn't able to clean buff info, client %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_clean_smmu_info\0".as_ptr()) as *const u8), (1383 as i32), client);
                        }
                    }
                }
                { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_wigig_218();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                return ret;
            }
        }
    }
    return (0 as i32);
}

// source line 1392
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wigig_conn_rx_pipe_smmu(mut r#in: *mut ipa_wigig_conn_rx_in_params_smmu, mut out: *mut ipa_wigig_conn_out_params) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut pm_params: ipa_pm_register_params = core::mem::zeroed::<ipa_pm_register_params>();
    '__lbl_fail_pm: {
        '__lbl_fail_msi: {
            '__lbl_fail_connect_pipe: {
                '__lbl_fail_smmu_store: {
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1399 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1399 as i32));
                            }
                        }
                    }
                    if (((!(!(r#in).is_null()))) || ((!(!(out).is_null())))) {
                        {
                            { {
}
_printk(((b"\x013ipa_wigig %s:%d empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1402 as i32), r#in, out) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1402 as i32), r#in, out);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1402 as i32), r#in, out);
                                }
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                    if (!(!(ipa_wigig_ctx).is_null())) {
                        {
                            { {
}
_printk(((b"\x013ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1407 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1407 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1407 as i32));
                                }
                            }
                        }
                        return ((1 as i32)).wrapping_neg();
                    }
                    ret = ipa3_uc_state_check();
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa_wigig %s:%d uC not ready\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1413 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d uC not ready\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1413 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d uC not ready\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1413 as i32));
                                }
                            }
                        }
                        return ret;
                    }
                    if (ipa_wigig_init_smmu_params()) != 0 {
                        return ((22 as i32)).wrapping_neg();
                    }
                    if (!((*(ipa_wigig_ctx)).smmu_en)) {
                        {
                            { {
}
_printk(((b"\x013ipa_wigig %s:%d IPA SMMU is disabled, wrong API used\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1421 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d IPA SMMU is disabled, wrong API used\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1421 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d IPA SMMU is disabled, wrong API used\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1421 as i32));
                                }
                            }
                        }
                        return ((14 as i32)).wrapping_neg();
                    }
                    memset((((((&raw mut (pm_params))) as *mut ipa_pm_register_params)) as *mut core::ffi::c_void), (0 as i32), (32u64));
                    (pm_params).name = ((b"wigig\0".as_ptr()) as *const u8);
                    (pm_params).callback = Some(ipa_wigig_pm_cb);
                    (pm_params).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                    (pm_params).group = (0 as u32);
                    if (ipa_pm_register((((&raw mut (pm_params))) as *mut ipa_pm_register_params), (((&raw mut (*(ipa_wigig_ctx)).ipa_pm_hdl)) as *mut u32))) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa_wigig %s:%d fail to register ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1431 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d fail to register ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1431 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d fail to register ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1431 as i32));
                                }
                            }
                        }
                        ret = ((14 as i32)).wrapping_neg();
                        break '__lbl_fail_pm;
                    }
                    ret = ipa3_wigig_uc_msi_init(((1 as i32)) != 0, (*(ipa_wigig_ctx)).periph_baddr_pa, (*(ipa_wigig_ctx)).pseudo_cause_pa, (*(ipa_wigig_ctx)).int_gen_tx_pa, (*(ipa_wigig_ctx)).int_gen_rx_pa, (*(ipa_wigig_ctx)).dma_ep_misc_pa);
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa_wigig %s:%d failed configuring msi regs at uC\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1443 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d failed configuring msi regs at uC\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1443 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d failed configuring msi regs at uC\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1443 as i32));
                                }
                            }
                        }
                        ret = ((14 as i32)).wrapping_neg();
                        break '__lbl_fail_msi;
                    }
                    if (ipa3_conn_wigig_rx_pipe_i(((r#in) as *mut core::ffi::c_void), out, (((&raw mut (*(ipa_wigig_ctx)).parent)) as *mut *mut dentry))) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa_wigig %s:%d fail to connect rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1449 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d fail to connect rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1449 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d fail to connect rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1449 as i32));
                                }
                            }
                        }
                        ret = ((14 as i32)).wrapping_neg();
                        break '__lbl_fail_connect_pipe;
                    }
                    if !((*(ipa_wigig_ctx)).parent).is_null() {
                        ipa_wigig_init_debugfs((*(ipa_wigig_ctx)).parent);
                    }
                    if (ipa_wigig_store_rx_smmu_info(r#in)) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa_wigig %s:%d fail to store smmu data for rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1458 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d fail to store smmu data for rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1458 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d fail to store smmu data for rx pipe\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1458 as i32));
                                }
                            }
                        }
                        ret = ((14 as i32)).wrapping_neg();
                        break '__lbl_fail_smmu_store;
                    }
                    (*(ipa_wigig_ctx)).tx_notify = (*(r#in)).notify;
                    (*(ipa_wigig_ctx)).r#priv = (*(r#in)).r#priv;
                    { let __lp = ((&raw mut (*(ipa_wigig_ctx)).conn_pipes)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((ipa_wigig_pipe_to_bit_val((86 as i32))) as i32)) as u8))); *__lp = __nv; __nv };
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1469 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_rx_pipe_smmu\0".as_ptr()) as *const u8), (1469 as i32));
                            }
                        }
                    }
                    return (0 as i32);
                } // label: fail_smmu_store
                ipa3_disconn_wigig_pipe_i((((86 as i32)) as u32), (((&raw mut (*(r#in)).pipe_smmu)) as *mut ipa_wigig_pipe_setup_info_smmu), (((((&raw mut (*(r#in)).dbuff_smmu)) as *mut ipa_wigig_rx_pipe_data_buffer_info_smmu)) as *mut core::ffi::c_void));
            } // label: fail_connect_pipe
            ipa3_wigig_uc_msi_init(((0 as i32)) != 0, (*(ipa_wigig_ctx)).periph_baddr_pa, (*(ipa_wigig_ctx)).pseudo_cause_pa, (*(ipa_wigig_ctx)).int_gen_tx_pa, (*(ipa_wigig_ctx)).int_gen_rx_pa, (*(ipa_wigig_ctx)).dma_ep_misc_pa);
        } // label: fail_msi
        ipa_pm_deregister((*(ipa_wigig_ctx)).ipa_pm_hdl);
    } // label: fail_pm
    return ret;
    0 as i32
}

// source line 1491
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wigig_set_perf_profile(mut max_supported_bw_mbps: u32) -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d setting throughput to %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_set_perf_profile\0".as_ptr()) as *const u8), (1493 as i32), max_supported_bw_mbps);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d setting throughput to %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_set_perf_profile\0".as_ptr()) as *const u8), (1493 as i32), max_supported_bw_mbps);
            }
        }
    }
    if (!(!(ipa_wigig_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_set_perf_profile\0".as_ptr()) as *const u8), (1496 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_set_perf_profile\0".as_ptr()) as *const u8), (1496 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_set_perf_profile\0".as_ptr()) as *const u8), (1496 as i32));
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d ipa_pm handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_set_perf_profile\0".as_ptr()) as *const u8), (1500 as i32), (*(ipa_wigig_ctx)).ipa_pm_hdl);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d ipa_pm handle %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_set_perf_profile\0".as_ptr()) as *const u8), (1500 as i32), (*(ipa_wigig_ctx)).ipa_pm_hdl);
            }
        }
    }
    if (ipa_pm_set_throughput((*(ipa_wigig_ctx)).ipa_pm_hdl, ((max_supported_bw_mbps) as i32))) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_wigig %s:%d fail to setup pm perf profile\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_set_perf_profile\0".as_ptr()) as *const u8), (1503 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d fail to setup pm perf profile\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_set_perf_profile\0".as_ptr()) as *const u8), (1503 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d fail to setup pm perf profile\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_set_perf_profile\0".as_ptr()) as *const u8), (1503 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_set_perf_profile\0".as_ptr()) as *const u8), (1506 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_set_perf_profile\0".as_ptr()) as *const u8), (1506 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 1512
unsafe extern "C" fn ipa_wigig_store_client_mac(mut client: u32, mut mac: *const u8) -> i32 {
    let mut idx: u32 = 0 as u32;
    if (ipa_wigig_client_to_idx(client, (((&raw mut (idx))) as *mut u32))) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_wigig %s:%d couldn't acquire idx\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_client_mac\0".as_ptr()) as *const u8), (1518 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't acquire idx\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_client_mac\0".as_ptr()) as *const u8), (1518 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't acquire idx\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_store_client_mac\0".as_ptr()) as *const u8), (1518 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    memcpy((((((((((&raw mut (*(ipa_wigig_ctx)).clients_mac)) as *mut [u8; 6])).wrapping_offset((((idx).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((mac) as *const core::ffi::c_void), (((6 as i32)) as u64));
    return (0 as i32);
}

// source line 1525
unsafe extern "C" fn ipa_wigig_get_client_mac(mut client: u32, mut mac: *mut u8) -> i32 {
    let mut idx: u32 = 0 as u32;
    if (ipa_wigig_client_to_idx(client, (((&raw mut (idx))) as *mut u32))) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_wigig %s:%d couldn't acquire idx\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_client_mac\0".as_ptr()) as *const u8), (1530 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't acquire idx\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_client_mac\0".as_ptr()) as *const u8), (1530 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't acquire idx\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_get_client_mac\0".as_ptr()) as *const u8), (1530 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    memcpy(((mac) as *mut core::ffi::c_void), (((((((((&raw mut (*(ipa_wigig_ctx)).clients_mac)) as *mut [u8; 6])).wrapping_offset((((idx).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64));
    return (0 as i32);
}

// source line 1537
unsafe extern "C" fn ipa_wigig_clean_client_mac(mut client: u32) -> i32 {
    let mut zero_mac: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    return ipa_wigig_store_client_mac(client, (((((&raw mut (zero_mac))) as *mut u8)) as *const u8));
}

// source line 1544
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wigig_conn_client(mut r#in: *mut ipa_wigig_conn_tx_in_params, mut out: *mut ipa_wigig_conn_out_params) -> i32 {
    let mut dev_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut idx: u32 = 0 as u32;
    '__lbl_fail_convert_client_to_idx: {
        '__lbl_fail_sendmsg: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1550 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1550 as i32));
                    }
                }
            }
            if (((!(!(r#in).is_null()))) || ((!(!(out).is_null())))) {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1553 as i32), r#in, out) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1553 as i32), r#in, out);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1553 as i32), r#in, out);
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if (!(!(ipa_wigig_ctx).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1558 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1558 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1558 as i32));
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            if (!(((((((*(ipa_wigig_ctx)).conn_pipes) as i32)) & (((ipa_wigig_pipe_to_bit_val((86 as i32))) as i32)))) != 0)) {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d must connect rx pipe before connecting any client\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1566 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d must connect rx pipe before connecting any client\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1566 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d must connect rx pipe before connecting any client\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1566 as i32));
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if (*(ipa_wigig_ctx)).smmu_en {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d IPA SMMU is enabled, wrong API used\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1571 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d IPA SMMU is enabled, wrong API used\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1571 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d IPA SMMU is enabled, wrong API used\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1571 as i32));
                        }
                    }
                }
                return ((14 as i32)).wrapping_neg();
            }
            if (ipa3_uc_state_check()) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d uC not ready\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1576 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d uC not ready\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1576 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d uC not ready\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1576 as i32));
                        }
                    }
                }
                return ((14 as i32)).wrapping_neg();
            }
            if (ipa_wigig_get_devname((((&raw mut (dev_name))) as *mut u8))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d couldn't get dev name\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1581 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't get dev name\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1581 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't get dev name\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1581 as i32));
                        }
                    }
                }
                return ((14 as i32)).wrapping_neg();
            }
            if (ipa3_conn_wigig_client_i(((r#in) as *mut core::ffi::c_void), out, (*(ipa_wigig_ctx)).tx_notify, (*(ipa_wigig_ctx)).r#priv)) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d fail to connect client. MAC [%X][%X][%X][%X][%X][%X]\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1590 as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d fail to connect client. MAC [%X][%X][%X][%X][%X][%X]\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1590 as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d fail to connect client. MAC [%X][%X][%X][%X][%X][%X]\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1590 as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32));
                        }
                    }
                }
                return ((14 as i32)).wrapping_neg();
            }
            if (ipa_wigig_client_to_idx((*(out)).client, (((&raw mut (idx))) as *mut u32))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d couldn't acquire idx\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1595 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't acquire idx\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1595 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't acquire idx\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1595 as i32));
                        }
                    }
                }
                break '__lbl_fail_convert_client_to_idx;
            }
            ipa_wigig_store_pipe_info((((&raw mut (*(r#in)).pipe)) as *mut ipa_wigig_pipe_setup_info), idx);
            if (ipa_wigig_send_msg((40 as i32), (((((&raw mut (dev_name))) as *mut u8)) as *const u8), (((&raw mut (*(r#in)).client_mac)) as *mut u8), (*(out)).client, ((0 as i32)) != 0)) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d couldn't send msg to IPACM\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1604 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't send msg to IPACM\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1604 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't send msg to IPACM\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1604 as i32));
                        }
                    }
                }
                break '__lbl_fail_sendmsg;
            }
            { let __lp = ((&raw mut (*(ipa_wigig_ctx)).conn_pipes)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((ipa_wigig_pipe_to_bit_val((((*(out)).client) as i32))) as i32)) as u8))); *__lp = __nv; __nv };
            ipa_wigig_store_client_mac((*(out)).client, (((((&raw mut (*(r#in)).client_mac)) as *mut u8)) as *const u8));
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1614 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client\0".as_ptr()) as *const u8), (1614 as i32));
                    }
                }
            }
            return (0 as i32);
        } // label: fail_sendmsg
        ipa_wigig_clean_pipe_info(idx);
    } // label: fail_convert_client_to_idx
    ipa3_disconn_wigig_pipe_i((*(out)).client, (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_pipe_setup_info_smmu), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 1625
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wigig_conn_client_smmu(mut r#in: *mut ipa_wigig_conn_tx_in_params_smmu, mut out: *mut ipa_wigig_conn_out_params) -> i32 {
    let mut netdev_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut ret: i32 = 0 as i32;
    '__lbl_fail_sendmsg: {
        '__lbl_fail_smmu: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1632 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1632 as i32));
                    }
                }
            }
            if (((!(!(r#in).is_null()))) || ((!(!(out).is_null())))) {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1635 as i32), r#in, out) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1635 as i32), r#in, out);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d empty parameters. in=%pK out=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1635 as i32), r#in, out);
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if (!(!(ipa_wigig_ctx).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1640 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1640 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d wigig ctx is not initialized\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1640 as i32));
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            if (!(((((((*(ipa_wigig_ctx)).conn_pipes) as i32)) & (((ipa_wigig_pipe_to_bit_val((86 as i32))) as i32)))) != 0)) {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d must connect rx pipe before connecting any client\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1648 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d must connect rx pipe before connecting any client\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1648 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d must connect rx pipe before connecting any client\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1648 as i32));
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if (!((*(ipa_wigig_ctx)).smmu_en)) {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d IPA SMMU is disabled, wrong API used\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1653 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d IPA SMMU is disabled, wrong API used\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1653 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d IPA SMMU is disabled, wrong API used\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1653 as i32));
                        }
                    }
                }
                return ((14 as i32)).wrapping_neg();
            }
            ret = ipa3_uc_state_check();
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d uC not ready\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1659 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d uC not ready\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1659 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d uC not ready\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1659 as i32));
                        }
                    }
                }
                return ret;
            }
            if (ipa_wigig_get_devname((((&raw mut (netdev_name))) as *mut u8))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d couldn't get dev name\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1664 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't get dev name\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1664 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't get dev name\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1664 as i32));
                        }
                    }
                }
                return ((14 as i32)).wrapping_neg();
            }
            if (ipa3_conn_wigig_client_i(((r#in) as *mut core::ffi::c_void), out, (*(ipa_wigig_ctx)).tx_notify, (*(ipa_wigig_ctx)).r#priv)) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d fail to connect client. MAC [%X][%X][%X][%X][%X][%X]\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1674 as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d fail to connect client. MAC [%X][%X][%X][%X][%X][%X]\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1674 as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d fail to connect client. MAC [%X][%X][%X][%X][%X][%X]\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1674 as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (*(r#in)).client_mac)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32));
                        }
                    }
                }
                return ((14 as i32)).wrapping_neg();
            }
            if (ipa_wigig_send_msg((40 as i32), (((((&raw mut (netdev_name))) as *mut u8)) as *const u8), (((&raw mut (*(r#in)).client_mac)) as *mut u8), (*(out)).client, ((0 as i32)) != 0)) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d couldn't send msg to IPACM\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1681 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't send msg to IPACM\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1681 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't send msg to IPACM\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1681 as i32));
                        }
                    }
                }
                ret = ((14 as i32)).wrapping_neg();
                break '__lbl_fail_sendmsg;
            }
            ret = ipa_wigig_store_client_smmu_info(r#in, (*(out)).client);
            if (ret) != 0 {
                break '__lbl_fail_smmu;
            }
            { let __lp = ((&raw mut (*(ipa_wigig_ctx)).conn_pipes)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((ipa_wigig_pipe_to_bit_val((((*(out)).client) as i32))) as i32)) as u8))); *__lp = __nv; __nv };
            ipa_wigig_store_client_mac((*(out)).client, (((((&raw mut (*(r#in)).client_mac)) as *mut u8)) as *const u8));
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1696 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_conn_client_smmu\0".as_ptr()) as *const u8), (1696 as i32));
                    }
                }
            }
            return (0 as i32);
        } // label: fail_smmu
        ipa_wigig_send_wlan_msg((((1 as i32)) as u32), (((((&raw mut (netdev_name))) as *mut u8)) as *const u8), (((&raw mut (*(r#in)).client_mac)) as *mut u8));
    } // label: fail_sendmsg
    ipa3_disconn_wigig_pipe_i((*(out)).client, (((&raw mut (*(r#in)).pipe_smmu)) as *mut ipa_wigig_pipe_setup_info_smmu), (((((&raw mut (*(r#in)).dbuff_smmu)) as *mut ipa_wigig_tx_pipe_data_buffer_info_smmu)) as *mut core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1712
#[inline(always)]
unsafe extern "C" fn ipa_wigig_validate_client_type(mut client: u32) -> i32 {
    match ((client) as i128) {
        86 | 87 | 89 | 91 | 93 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_wigig_validate_client_type\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa_wigig %s:%d invalid client type %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_validate_client_type\0".as_ptr()) as *const u8), (1722 as i32), client) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d invalid client type %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_validate_client_type\0".as_ptr()) as *const u8), (1722 as i32), client);
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 1729
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wigig_disconn_pipe(mut client: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut dev_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut client_mac: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disconn_pipe\0".as_ptr()) as *const u8), (1735 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disconn_pipe\0".as_ptr()) as *const u8), (1735 as i32));
            }
        }
    }
    ret = ipa_wigig_validate_client_type(client);
    if (ret) != 0 {
        return ret;
    }
    if ((client) != ((((86 as i32)) as u32))) {
        if (ipa_wigig_get_devname((((&raw mut (dev_name))) as *mut u8))) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_wigig %s:%d couldn't get dev name\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disconn_pipe\0".as_ptr()) as *const u8), (1743 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't get dev name\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disconn_pipe\0".as_ptr()) as *const u8), (1743 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't get dev name\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disconn_pipe\0".as_ptr()) as *const u8), (1743 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if (ipa_wigig_get_client_mac(client, (((&raw mut (client_mac))) as *mut u8))) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_wigig %s:%d couldn't get client mac\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disconn_pipe\0".as_ptr()) as *const u8), (1748 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't get client mac\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disconn_pipe\0".as_ptr()) as *const u8), (1748 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't get client mac\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disconn_pipe\0".as_ptr()) as *const u8), (1748 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d disconnecting ipa_client_type %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disconn_pipe\0".as_ptr()) as *const u8), (1753 as i32), client);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d disconnecting ipa_client_type %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disconn_pipe\0".as_ptr()) as *const u8), (1753 as i32), client);
            }
        }
    }
    if ipa_wigig_is_smmu_enabled() {
        let mut pipe_smmu: *mut ipa_wigig_pipe_setup_info_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_pipe_setup_info_smmu);
        let mut rx_dbuff_smmu: *mut ipa_wigig_rx_pipe_data_buffer_info_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_rx_pipe_data_buffer_info_smmu);
        let mut tx_dbuff_smmu: *mut ipa_wigig_tx_pipe_data_buffer_info_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_tx_pipe_data_buffer_info_smmu);
        if ((client) == ((((86 as i32)) as u32))) {
            ret = ipa_wigig_get_rx_smmu_info((((&raw mut (pipe_smmu))) as *mut *mut ipa_wigig_pipe_setup_info_smmu), (((&raw mut (rx_dbuff_smmu))) as *mut *mut ipa_wigig_rx_pipe_data_buffer_info_smmu));
            if (ret) != 0 {
                return ret;
            }
            ret = ipa3_disconn_wigig_pipe_i(client, pipe_smmu, ((rx_dbuff_smmu) as *mut core::ffi::c_void));
        } else {
            ret = ipa_wigig_get_tx_smmu_info((((&raw mut (pipe_smmu))) as *mut *mut ipa_wigig_pipe_setup_info_smmu), (((&raw mut (tx_dbuff_smmu))) as *mut *mut ipa_wigig_tx_pipe_data_buffer_info_smmu), client);
            if (ret) != 0 {
                return ret;
            }
            ret = ipa3_disconn_wigig_pipe_i(client, pipe_smmu, ((tx_dbuff_smmu) as *mut core::ffi::c_void));
        }
    } else {
        ret = ipa3_disconn_wigig_pipe_i(client, (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_pipe_setup_info_smmu), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_wigig %s:%d couldn't disconnect client %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disconn_pipe\0".as_ptr()) as *const u8), (1785 as i32), client) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d couldn't disconnect client %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disconn_pipe\0".as_ptr()) as *const u8), (1785 as i32), client);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d couldn't disconnect client %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disconn_pipe\0".as_ptr()) as *const u8), (1785 as i32), client);
                }
            }
        }
        return ret;
    }
    if ((client) == ((((86 as i32)) as u32))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d Rx pipe disconnected, deIniting uc\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disconn_pipe\0".as_ptr()) as *const u8), (1791 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d Rx pipe disconnected, deIniting uc\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disconn_pipe\0".as_ptr()) as *const u8), (1791 as i32));
                }
            }
        }
        ret = ipa3_wigig_uc_msi_init(((0 as i32)) != 0, (*(ipa_wigig_ctx)).periph_baddr_pa, (*(ipa_wigig_ctx)).pseudo_cause_pa, (*(ipa_wigig_ctx)).int_gen_tx_pa, (*(ipa_wigig_ctx)).int_gen_rx_pa, (*(ipa_wigig_ctx)).dma_ep_misc_pa);
        if (ret) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_wigig %s:%d failed unmapping msi regs\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disconn_pipe\0".as_ptr()) as *const u8), (1799 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d failed unmapping msi regs\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disconn_pipe\0".as_ptr()) as *const u8), (1799 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d failed unmapping msi regs\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disconn_pipe\0".as_ptr()) as *const u8), (1799 as i32));
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_wigig_219();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        }
        ret = ipa_pm_deregister((*(ipa_wigig_ctx)).ipa_pm_hdl);
        if (ret) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_wigig %s:%d failed dereg pm\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disconn_pipe\0".as_ptr()) as *const u8), (1805 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d failed dereg pm\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disconn_pipe\0".as_ptr()) as *const u8), (1805 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d failed dereg pm\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disconn_pipe\0".as_ptr()) as *const u8), (1805 as i32));
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_wigig_220();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        }
        { let __lp = ((&raw mut (*(ipa_wigig_ctx)).conn_pipes)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!(((ipa_wigig_pipe_to_bit_val((86 as i32))) as i32)))) as u8))); *__lp = __nv; __nv };
        { let mut __ret_warn_on: i32 = (((!((!(((*(ipa_wigig_ctx)).conn_pipes) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_wigig_221();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    } else {
        ipa_wigig_send_wlan_msg((((1 as i32)) as u32), (((((&raw mut (dev_name))) as *mut u8)) as *const u8), (((&raw mut (client_mac))) as *mut u8));
        ipa_wigig_clean_client_mac(client);
        { let __lp = ((&raw mut (*(ipa_wigig_ctx)).conn_pipes)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!(((ipa_wigig_pipe_to_bit_val(((client) as i32))) as i32)))) as u8))); *__lp = __nv; __nv };
    }
    if ipa_wigig_is_smmu_enabled() {
        ipa_wigig_clean_smmu_info(client);
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disconn_pipe\0".as_ptr()) as *const u8), (1828 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disconn_pipe\0".as_ptr()) as *const u8), (1828 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 1833
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wigig_enable_pipe(mut client: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_fail_pm_active: {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_enable_pipe\0".as_ptr()) as *const u8), (1837 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_enable_pipe\0".as_ptr()) as *const u8), (1837 as i32));
                }
            }
        }
        ret = ipa_wigig_validate_client_type(client);
        if (ret) != 0 {
            return ret;
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d enabling pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_enable_pipe\0".as_ptr()) as *const u8), (1843 as i32), client);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d enabling pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_enable_pipe\0".as_ptr()) as *const u8), (1843 as i32), client);
                }
            }
        }
        ret = ipa3_enable_wigig_pipe_i(client);
        if (ret) != 0 {
            return ret;
        }
        if ((client) == ((((86 as i32)) as u32))) {
            ret = ipa_pm_activate_sync((*(ipa_wigig_ctx)).ipa_pm_hdl);
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d fail to activate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_enable_pipe\0".as_ptr()) as *const u8), (1853 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d fail to activate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_enable_pipe\0".as_ptr()) as *const u8), (1853 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d fail to activate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_enable_pipe\0".as_ptr()) as *const u8), (1853 as i32));
                        }
                    }
                }
                ret = ((14 as i32)).wrapping_neg();
                break '__lbl_fail_pm_active;
            }
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_enable_pipe\0".as_ptr()) as *const u8), (1859 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_enable_pipe\0".as_ptr()) as *const u8), (1859 as i32));
                }
            }
        }
        return (0 as i32);
    } // label: fail_pm_active
    ipa3_disable_wigig_pipe_i(client);
    return ret;
    0 as i32
}

// source line 1868
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wigig_disable_pipe(mut client: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disable_pipe\0".as_ptr()) as *const u8), (1872 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disable_pipe\0".as_ptr()) as *const u8), (1872 as i32));
            }
        }
    }
    ret = ipa_wigig_validate_client_type(client);
    if (ret) != 0 {
        return ret;
    }
    ret = ipa3_disable_wigig_pipe_i(client);
    if (ret) != 0 {
        return ret;
    }
    if ((client) == ((((86 as i32)) as u32))) {
        ret = ipa_pm_deactivate_sync((*(ipa_wigig_ctx)).ipa_pm_hdl);
        if (ret) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_wigig %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disable_pipe\0".as_ptr()) as *const u8), (1886 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disable_pipe\0".as_ptr()) as *const u8), (1886 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disable_pipe\0".as_ptr()) as *const u8), (1886 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disable_pipe\0".as_ptr()) as *const u8), (1891 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_disable_pipe\0".as_ptr()) as *const u8), (1891 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 1896
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wigig_tx_dp(mut dst: u32, mut skb: *mut sk_buff) -> i32 {
    let mut ret: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_tx_dp\0".as_ptr()) as *const u8), (1900 as i32));
            }
        }
    }
    ret = ipa_wigig_validate_client_type(dst);
    if core::hint::unlikely((ret) != 0) {
        return ret;
    }
    ret = ipa_tx_dp(dst, skb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_tx_meta));
    if core::hint::unlikely((ret) != 0) {
        return ret;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_tx_dp\0".as_ptr()) as *const u8), (1910 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 1919
unsafe extern "C" fn ipa_wigig_read_conn_clients(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut i: i32 = 0 as i32;
    let mut nbytes: i32 = 0 as i32;
    let mut pipe_connected: u8 = 0 as u8;
    let mut dbg_buff: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i64 = 0 as i64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_finish: {
        nbytes = (0 as i32);
        dbg_buff = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(dbg_buff).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        if (!(!(ipa_wigig_ctx).is_null())) {
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((dbg_buff).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"IPA WIGIG not initialized\n\0".as_ptr()) as *const u8))); nbytes = __nv; __nv };
            break '__lbl_finish;
        }
        if (!(((*(ipa_wigig_ctx)).conn_pipes) != 0)) {
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((dbg_buff).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"no WIGIG pipes connected\n\0".as_ptr()) as *const u8))); nbytes = __nv; __nv };
            break '__lbl_finish;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
                pipe_connected = (((((((*(ipa_wigig_ctx)).conn_pipes) as i32)) & ((((1 as i32)) << ((i) as u32))))) as u8);
                match ((i) as i128) {
                    0 => '__kf_sw_2: {
                        { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((dbg_buff).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"IPA_CLIENT_WIGIG_PROD\0".as_ptr()) as *const u8))); nbytes = __nv; __nv };
                        break '__kf_sw_2;
                    },
                    1 | 2 | 3 | 4 => '__kf_sw_2: {
                        { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((dbg_buff).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"IPA_CLIENT_WIGIG%d_CONS\0".as_ptr()) as *const u8), i)); nbytes = __nv; __nv };
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        {
                            { {
}
_printk(((b"\x013ipa_wigig %s:%d invalid pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_read_conn_clients\0".as_ptr()) as *const u8), (1964 as i32), i) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d invalid pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_read_conn_clients\0".as_ptr()) as *const u8), (1964 as i32), i);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d invalid pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_read_conn_clients\0".as_ptr()) as *const u8), (1964 as i32), i);
                                }
                            }
                        }
                        { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((dbg_buff).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"invalid pipe %d\0".as_ptr()) as *const u8), i)); nbytes = __nv; __nv };
                        break '__kf_sw_2;
                    },
                }
                { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((dbg_buff).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b" %s connected\n\0".as_ptr()) as *const u8), (if (((pipe_connected) as i32)) != 0 { ((b"is\0".as_ptr()) as *mut u8) } else { ((b"not\0".as_ptr()) as *mut u8) }))); nbytes = __nv; __nv };
            }
        }
    } // label: finish
    ret = simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, ((dbg_buff) as *const core::ffi::c_void), ((nbytes) as u64));
    kfree(((dbg_buff) as *const core::ffi::c_void));
    return ret;
    0 as i64
}

// source line 1983
unsafe extern "C" fn ipa_wigig_read_smmu_status(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = 0 as i32;
    let mut dbg_buff: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i64 = 0 as i64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_finish: {
        nbytes = (0 as i32);
        dbg_buff = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(dbg_buff).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        if (!(!(ipa_wigig_ctx).is_null())) {
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((dbg_buff).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"IPA WIGIG not initialized\n\0".as_ptr()) as *const u8))); nbytes = __nv; __nv };
            break '__lbl_finish;
        }
        if (*(ipa_wigig_ctx)).smmu_en {
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((dbg_buff).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"SMMU enabled\n\0".as_ptr()) as *const u8))); nbytes = __nv; __nv };
            if (*(ipa_wigig_ctx)).shared_cb {
                { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((dbg_buff).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"CB shared\n\0".as_ptr()) as *const u8))); nbytes = __nv; __nv };
            } else {
                { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((dbg_buff).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"CB not shared\n\0".as_ptr()) as *const u8))); nbytes = __nv; __nv };
            }
        } else {
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf((dbg_buff).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"SMMU in S1 bypass\n\0".as_ptr()) as *const u8))); nbytes = __nv; __nv };
        }
    } // label: finish
    ret = simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, ((dbg_buff) as *const core::ffi::c_void), ((nbytes) as u64));
    kfree(((dbg_buff) as *const core::ffi::c_void));
    return ret;
    0 as i64
}

// source line 2034
#[inline(always)]
unsafe extern "C" fn ipa_wigig_deinit_debugfs() {
    debugfs_remove((*(ipa_wigig_ctx)).dent_conn_clients);
    debugfs_remove((*(ipa_wigig_ctx)).dent_smmu);
}

// source line 2040
unsafe extern "C" fn ipa_wigig_init_debugfs(mut parent: *mut dentry) -> i32 {
    let mut read_only_mode: u32 = 0 as u32;
    '__lbl_fail_conn_clients: {
        '__lbl_fail_smmu: {
            read_only_mode = (((292 as i32)) as u32);
            (*(ipa_wigig_ctx)).dent_conn_clients = debugfs_create_file_full(((b"conn_clients\0".as_ptr()) as *const u8), ((read_only_mode) as u16), parent, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (ipa_wigig_conn_clients_ops))) as *const file_operations));
            if IS_ERR_OR_NULL((((*(ipa_wigig_ctx)).dent_conn_clients) as *const core::ffi::c_void)) {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d fail to create file %s\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init_debugfs\0".as_ptr()) as *const u8), (2048 as i32), ((b"conn_clients\0".as_ptr()) as *mut u8)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d fail to create file %s\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init_debugfs\0".as_ptr()) as *const u8), (2048 as i32), ((b"conn_clients\0".as_ptr()) as *mut u8));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d fail to create file %s\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init_debugfs\0".as_ptr()) as *const u8), (2048 as i32), ((b"conn_clients\0".as_ptr()) as *mut u8));
                        }
                    }
                }
                break '__lbl_fail_conn_clients;
            }
            (*(ipa_wigig_ctx)).dent_smmu = debugfs_create_file_full(((b"smmu\0".as_ptr()) as *const u8), ((read_only_mode) as u16), parent, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (ipa_wigig_smmu_ops))) as *const file_operations));
            if IS_ERR_OR_NULL((((*(ipa_wigig_ctx)).dent_smmu) as *const core::ffi::c_void)) {
                {
                    { {
}
_printk(((b"\x013ipa_wigig %s:%d fail to create file %s\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init_debugfs\0".as_ptr()) as *const u8), (2056 as i32), ((b"smmu\0".as_ptr()) as *mut u8)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_wigig %s:%d fail to create file %s\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init_debugfs\0".as_ptr()) as *const u8), (2056 as i32), ((b"smmu\0".as_ptr()) as *mut u8));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_wigig %s:%d fail to create file %s\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_init_debugfs\0".as_ptr()) as *const u8), (2056 as i32), ((b"smmu\0".as_ptr()) as *mut u8));
                        }
                    }
                }
                break '__lbl_fail_smmu;
            }
            return (0 as i32);
        } // label: fail_smmu
        debugfs_remove((*(ipa_wigig_ctx)).dent_conn_clients);
    } // label: fail_conn_clients
    return ((14 as i32)).wrapping_neg();
    0 as i32
}

