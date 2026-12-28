// ===========================================================================
// LAYER 1: Module Core Logic — ipa_wigig_i
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_wigig_i.c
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
    pub static mut smmu_reg_addr_list: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (smmu_reg_addr_list))) as *mut list_head);
__init.prev = (((&raw mut (smmu_reg_addr_list))) as *mut list_head);
__init } };
    pub static mut smmu_ring_addr_list: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (smmu_ring_addr_list))) as *mut list_head);
__init.prev = (((&raw mut (smmu_ring_addr_list))) as *mut list_head);
__init } };
    pub static mut smmu_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    #[unsafe(no_mangle)]
    pub static mut wigig_dent: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    pub static mut uc_loaded_notifier: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.notifier_call = Some(ipa3_wigig_uc_loaded_handler);
__init } };
    pub static mut int_modt: u16 = (((15 as i32)) as u16);
    pub static mut int_modc: u8 = (((200 as i32)) as u8);
    pub static mut tx_hwtail_mod_threshold: u8 = (((200 as i32)) as u8);
    pub static mut rx_hwtail_mod_threshold: u8 = (((200 as i32)) as u8);
}
use __globals::smmu_reg_addr_list;
use __globals::smmu_ring_addr_list;
use __globals::smmu_lock;
pub use __globals::wigig_dent;
use __globals::uc_loaded_notifier;
use __globals::int_modt;
use __globals::int_modc;
use __globals::tx_hwtail_mod_threshold;
use __globals::rx_hwtail_mod_threshold;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_wigig_internal_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_wigig_internal_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_conn_wigig_rx_pipe_i: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_conn_wigig_rx_pipe_i ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_conn_wigig_client_i: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_conn_wigig_client_i ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_disconn_wigig_pipe_i: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_disconn_wigig_pipe_i ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_wigig_uc_msi_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_wigig_uc_msi_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_enable_wigig_pipe_i: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_enable_wigig_pipe_i ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_disable_wigig_pipe_i: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_disable_wigig_pipe_i ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wigig_send_wlan_msg: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wigig_send_wlan_msg ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_wigig_send_msg: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_wigig_send_msg ; .previous");

// source line 53
unsafe extern "C" fn ipa3_wigig_uc_loaded_handler(mut __kw_self: *mut notifier_block, mut val: u64, mut data: *mut core::ffi::c_void) -> i32 {
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d val %ld\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_loaded_handler\0".as_ptr()) as *const u8), (56 as i32), val);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d val %ld\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_loaded_handler\0".as_ptr()) as *const u8), (56 as i32), val);
                }
            }
        }
    }
    if (!(!(ipa3_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d IPA ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_loaded_handler\0".as_ptr()) as *const u8), (59 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_loaded_handler\0".as_ptr()) as *const u8), (59 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_loaded_handler\0".as_ptr()) as *const u8), (59 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    { let mut __ret_warn_on: i32 = (((!((!(((data) != (((ipa3_ctx) as *mut core::ffi::c_void)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_wigig_i_95();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    if (((*(ipa3_ctx)).uc_wigig_ctx).uc_ready_cb).is_some() {
        ((((*(ipa3_ctx)).uc_wigig_ctx).uc_ready_cb).unwrap_unchecked())(((*(ipa3_ctx)).uc_wigig_ctx).r#priv);
        ((*(ipa3_ctx)).uc_wigig_ctx).uc_ready_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
        ((*(ipa3_ctx)).uc_wigig_ctx).r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_loaded_handler\0".as_ptr()) as *const u8), (74 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_loaded_handler\0".as_ptr()) as *const u8), (74 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 82
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_wigig_init_i() -> i32 {
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_init_i\0".as_ptr()) as *const u8), (84 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_init_i\0".as_ptr()) as *const u8), (84 as i32));
                }
            }
        }
    }
    ipa3_uc_register_ready_cb((((&raw mut (uc_loaded_notifier))) as *mut notifier_block));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_init_i\0".as_ptr()) as *const u8), (88 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_init_i\0".as_ptr()) as *const u8), (88 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 93
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_wigig_deinit_i() -> i32 {
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_deinit_i\0".as_ptr()) as *const u8), (95 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_deinit_i\0".as_ptr()) as *const u8), (95 as i32));
                }
            }
        }
    }
    ipa3_uc_unregister_ready_cb((((&raw mut (uc_loaded_notifier))) as *mut notifier_block));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_deinit_i\0".as_ptr()) as *const u8), (99 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_deinit_i\0".as_ptr()) as *const u8), (99 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_wigig_internal_init(mut inout: *mut ipa_wdi_uc_ready_params, mut int_notify: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, mut uc_db_pa: *mut u64) -> i32 {
    let mut result: i32 = (0 as i32);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_internal_init\0".as_ptr()) as *const u8), (111 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_internal_init\0".as_ptr()) as *const u8), (111 as i32));
                }
            }
        }
    }
    if ((inout) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wdi_uc_ready_params))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d inout is NULL\0".as_ptr()) as *const u8), ((b"ipa3_wigig_internal_init\0".as_ptr()) as *const u8), (114 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d inout is NULL\0".as_ptr()) as *const u8), ((b"ipa3_wigig_internal_init\0".as_ptr()) as *const u8), (114 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d inout is NULL\0".as_ptr()) as *const u8), ((b"ipa3_wigig_internal_init\0".as_ptr()) as *const u8), (114 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((match (int_notify) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d int_notify is NULL\0".as_ptr()) as *const u8), ((b"ipa3_wigig_internal_init\0".as_ptr()) as *const u8), (119 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d int_notify is NULL\0".as_ptr()) as *const u8), ((b"ipa3_wigig_internal_init\0".as_ptr()) as *const u8), (119 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d int_notify is NULL\0".as_ptr()) as *const u8), ((b"ipa3_wigig_internal_init\0".as_ptr()) as *const u8), (119 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    result = ipa3_uc_state_check();
    if (result) != 0 {
        (*(inout)).is_uC_ready = ((0 as i32)) != 0;
        ((*(ipa3_ctx)).uc_wigig_ctx).uc_ready_cb = (*(inout)).notify;
    } else {
        (*(inout)).is_uC_ready = ((1 as i32)) != 0;
    }
    ((*(ipa3_ctx)).uc_wigig_ctx).r#priv = (*(inout)).r#priv;
    ((*(ipa3_ctx)).uc_wigig_ctx).misc_notify_cb = int_notify;
    (*(uc_db_pa)) = (((((((*(ipa3_ctx)).ipa_wrapper_base).wrapping_add(ipahal_get_reg_base()))).wrapping_add(ipahal_get_reg_mn_ofst((((66 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32))))) as u64);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_internal_init\0".as_ptr()) as *const u8), (140 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_internal_init\0".as_ptr()) as *const u8), (140 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 146
unsafe extern "C" fn ipa3_wigig_tx_bit_to_ep(mut tx_bit_num: u8, mut r#type: *mut u32) -> i32 {
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d tx_bit_num %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_tx_bit_to_ep\0".as_ptr()) as *const u8), (150 as i32), ((tx_bit_num) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tx_bit_num %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_tx_bit_to_ep\0".as_ptr()) as *const u8), (150 as i32), ((tx_bit_num) as i32));
                }
            }
        }
    }
    match ((((tx_bit_num) as i32)) as i128) {
        2 => '__kf_sw_1: {
            (*(r#type)) = (((87 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(r#type)) = (((89 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(r#type)) = (((91 as i32)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            (*(r#type)) = (((93 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d invalid tx_bit_num %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_tx_bit_to_ep\0".as_ptr()) as *const u8), (166 as i32), ((tx_bit_num) as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid tx_bit_num %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_tx_bit_to_ep\0".as_ptr()) as *const u8), (166 as i32), ((tx_bit_num) as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid tx_bit_num %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_tx_bit_to_ep\0".as_ptr()) as *const u8), (166 as i32), ((tx_bit_num) as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        },
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_tx_bit_to_ep\0".as_ptr()) as *const u8), (170 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_tx_bit_to_ep\0".as_ptr()) as *const u8), (170 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 174
unsafe extern "C" fn ipa3_wigig_smmu_map_buffers(mut Rx: bool, mut pipe_smmu: *mut ipa_wigig_pipe_setup_info_smmu, mut buff: *mut core::ffi::c_void, mut map: bool) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut dbuff_smmu: *mut ipa_wigig_rx_pipe_data_buffer_info_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_rx_pipe_data_buffer_info_smmu);
    let mut num_elem: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut dbuff_smmu__1: *mut ipa_wigig_tx_pipe_data_buffer_info_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_tx_pipe_data_buffer_info_smmu);
    '__lbl_fail_map_buff: {
        if Rx {
            dbuff_smmu = ((buff) as *mut ipa_wigig_rx_pipe_data_buffer_info_smmu);
            num_elem = { let __a: i32 = (((*(pipe_smmu)).desc_ring_size) as i32); let __b: i32 = (32 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
            result = ipa3_smmu_map_peer_buff((*(dbuff_smmu)).data_buffer_base_iova, (((*(dbuff_smmu)).data_buffer_size).wrapping_mul(((num_elem) as u32))), map, (((&raw mut (*(dbuff_smmu)).data_buffer_base)) as *mut sg_table), (((4 as i32)) as u32));
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to %s rx data_buffer %d, num elem %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_buffers\0".as_ptr()) as *const u8), (200 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result, num_elem) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to %s rx data_buffer %d, num elem %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_buffers\0".as_ptr()) as *const u8), (200 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result, num_elem);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to %s rx data_buffer %d, num elem %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_buffers\0".as_ptr()) as *const u8), (200 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result, num_elem);
                            }
                        }
                    }
                }
                break '__lbl_fail_map_buff;
            }
        } else {
            dbuff_smmu__1 = ((buff) as *mut ipa_wigig_tx_pipe_data_buffer_info_smmu);
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(dbuff_smmu__1)).num_buffers))) { break '__kf_loop_1; }
                    result = ipa3_smmu_map_peer_buff((*(((*(dbuff_smmu__1)).data_buffer_base_iova).wrapping_offset((i) as isize))), (*(dbuff_smmu__1)).data_buffer_size, map, ((*(dbuff_smmu__1)).data_buffer_base).wrapping_offset((i) as isize), (((4 as i32)) as u32));
                    if (result) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d %d: failed to %s tx data buffer %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_buffers\0".as_ptr()) as *const u8), (220 as i32), i, (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %d: failed to %s tx data buffer %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_buffers\0".as_ptr()) as *const u8), (220 as i32), i, (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %d: failed to %s tx data buffer %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_buffers\0".as_ptr()) as *const u8), (220 as i32), i, (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                    }
                                }
                            }
                        }
                        {
                            { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old };
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                                if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
                                result = ipa3_smmu_map_peer_buff((*(((*(dbuff_smmu__1)).data_buffer_base_iova).wrapping_offset((i) as isize))), (*(dbuff_smmu__1)).data_buffer_size, (!(map)), ((*(dbuff_smmu__1)).data_buffer_base).wrapping_offset((i) as isize), (((4 as i32)) as u32));
                            }
                        }
                        break '__lbl_fail_map_buff;
                    }
                }
            }
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_buffers\0".as_ptr()) as *const u8), (236 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_buffers\0".as_ptr()) as *const u8), (236 as i32));
                    }
                }
            }
        }
        return (0 as i32);
    } // label: fail_map_buff
    return result;
    0 as i32
}

// source line 243
unsafe extern "C" fn ipa3_wigig_smmu_map_reg(mut phys_addr: u64, mut map: bool, mut cb_type: u32) -> i32 {
    let mut entry: *mut ipa_wigig_smmu_reg_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_smmu_reg_addr);
    let mut next: *mut ipa_wigig_smmu_reg_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_smmu_reg_addr);
    let mut result: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_finish: {
        result = (0 as i32);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d addr %pa, %s\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_reg\0".as_ptr()) as *const u8), (250 as i32), (((&raw mut (phys_addr))) as *mut u64), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d addr %pa, %s\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_reg\0".as_ptr()) as *const u8), (250 as i32), (((&raw mut (phys_addr))) as *mut u64), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }));
                    }
                }
            }
        }
        mutex_lock((((&raw mut (smmu_lock))) as *mut mutex));
        {
            { { let __v: *mut ipa_wigig_smmu_reg_addr = { {
}
((((((((*((((&raw mut (smmu_reg_addr_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_wigig_smmu_reg_addr) }; entry = __v; __v }; { let __v: *mut ipa_wigig_smmu_reg_addr = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_wigig_smmu_reg_addr) }; next = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ipa_wigig_smmu_reg_addr = next; entry = __v; __v }; { let __v: *mut ipa_wigig_smmu_reg_addr = { {
}
(((((((((*(next)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_wigig_smmu_reg_addr) }; next = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (smmu_reg_addr_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((((*(entry)).phys_addr) == (phys_addr))) && ((((*(entry)).cb_type) == (cb_type)))) {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d cb %d, page %pa already mapped, \0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_reg\0".as_ptr()) as *const u8), (256 as i32), cb_type, (((&raw mut (phys_addr))) as *mut u64));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d cb %d, page %pa already mapped, \0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_reg\0".as_ptr()) as *const u8), (256 as i32), cb_type, (((&raw mut (phys_addr))) as *mut u64));
                                }
                            }
                        }
                    }
                    if map {
                        { let __lp = ((&raw mut (*(entry)).count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d inc to %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_reg\0".as_ptr()) as *const u8), (259 as i32), (((*(entry)).count) as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d inc to %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_reg\0".as_ptr()) as *const u8), (259 as i32), (((*(entry)).count) as i32));
                                    }
                                }
                            }
                        }
                    } else {
                        { let __lp = ((&raw mut (*(entry)).count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv };
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d dec to %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_reg\0".as_ptr()) as *const u8), (262 as i32), (((*(entry)).count) as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d dec to %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_reg\0".as_ptr()) as *const u8), (262 as i32), (((*(entry)).count) as i32));
                                    }
                                }
                            }
                        }
                        if (!(((*(entry)).count) != 0)) {
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d unmap and delete\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_reg\0".as_ptr()) as *const u8), (264 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d unmap and delete\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_reg\0".as_ptr()) as *const u8), (264 as i32));
                                        }
                                    }
                                }
                            }
                            result = ipa3_smmu_map_peer_reg(phys_addr, map, cb_type);
                            if (result) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d failed to unmap %pa\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_reg\0".as_ptr()) as *const u8), (269 as i32), (((&raw mut (phys_addr))) as *mut u64)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to unmap %pa\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_reg\0".as_ptr()) as *const u8), (269 as i32), (((&raw mut (phys_addr))) as *mut u64));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to unmap %pa\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_reg\0".as_ptr()) as *const u8), (269 as i32), (((&raw mut (phys_addr))) as *mut u64));
                                            }
                                        }
                                    }
                                }
                                break '__lbl_finish;
                            }
                            list_del((((&raw mut (*(entry)).link)) as *mut list_head));
                            kfree(((entry) as *const core::ffi::c_void));
                        }
                    }
                    break '__lbl_finish;
                }
            }
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d new page found %pa, map and add to list CB %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_reg\0".as_ptr()) as *const u8), (280 as i32), (((&raw mut (phys_addr))) as *mut u64), cb_type);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d new page found %pa, map and add to list CB %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_reg\0".as_ptr()) as *const u8), (280 as i32), (((&raw mut (phys_addr))) as *mut u64), cb_type);
                    }
                }
            }
        }
        result = ipa3_smmu_map_peer_reg(phys_addr, map, cb_type);
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to map %pa\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_reg\0".as_ptr()) as *const u8), (283 as i32), (((&raw mut (phys_addr))) as *mut u64)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to map %pa\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_reg\0".as_ptr()) as *const u8), (283 as i32), (((&raw mut (phys_addr))) as *mut u64));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to map %pa\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_reg\0".as_ptr()) as *const u8), (283 as i32), (((&raw mut (phys_addr))) as *mut u64));
                        }
                    }
                }
            }
            break '__lbl_finish;
        }
        entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_wigig_smmu_reg_addr);
        if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_smmu_reg_addr))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d couldn't allocate for %pa\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_reg\0".as_ptr()) as *const u8), (289 as i32), (((&raw mut (phys_addr))) as *mut u64)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d couldn't allocate for %pa\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_reg\0".as_ptr()) as *const u8), (289 as i32), (((&raw mut (phys_addr))) as *mut u64));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d couldn't allocate for %pa\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_reg\0".as_ptr()) as *const u8), (289 as i32), (((&raw mut (phys_addr))) as *mut u64));
                        }
                    }
                }
            }
            ipa3_smmu_map_peer_reg(phys_addr, (!(map)), cb_type);
            result = ((12 as i32)).wrapping_neg();
            break '__lbl_finish;
        }
        INIT_LIST_HEAD((((&raw mut (*(entry)).link)) as *mut list_head));
        (*(entry)).phys_addr = phys_addr;
        (*(entry)).cb_type = cb_type;
        (*(entry)).count = (((1 as i32)) as u8);
        list_add((((&raw mut (*(entry)).link)) as *mut list_head), (((&raw mut (smmu_reg_addr_list))) as *mut list_head));
    } // label: finish
    mutex_unlock((((&raw mut (smmu_lock))) as *mut mutex));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_reg\0".as_ptr()) as *const u8), (302 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_reg\0".as_ptr()) as *const u8), (302 as i32));
                }
            }
        }
    }
    return result;
    0 as i32
}

// source line 306
unsafe extern "C" fn ipa3_wigig_smmu_map_ring(mut iova: u64, mut size: u32, mut map: bool, mut sgt: *mut sg_table, mut cb_type: u32) -> i32 {
    let mut entry: *mut ipa_wigig_smmu_ring_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_smmu_ring_addr);
    let mut next: *mut ipa_wigig_smmu_ring_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_smmu_ring_addr);
    let mut result: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_finish: {
        result = (0 as i32);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d iova %llX, %s\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_ring\0".as_ptr()) as *const u8), (313 as i32), iova, (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d iova %llX, %s\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_ring\0".as_ptr()) as *const u8), (313 as i32), iova, (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }));
                    }
                }
            }
        }
        mutex_lock((((&raw mut (smmu_lock))) as *mut mutex));
        {
            { { let __v: *mut ipa_wigig_smmu_ring_addr = { {
}
((((((((*((((&raw mut (smmu_ring_addr_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_wigig_smmu_ring_addr) }; entry = __v; __v }; { let __v: *mut ipa_wigig_smmu_ring_addr = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_wigig_smmu_ring_addr) }; next = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ipa_wigig_smmu_ring_addr = next; entry = __v; __v }; { let __v: *mut ipa_wigig_smmu_ring_addr = { {
}
(((((((((*(next)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_wigig_smmu_ring_addr) }; next = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (smmu_ring_addr_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((((*(entry)).iova) == (iova))) && ((((*(entry)).cb_type) == (cb_type)))) {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d cb %d, page 0x%llX already mapped, \0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_ring\0".as_ptr()) as *const u8), (319 as i32), cb_type, iova);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d cb %d, page 0x%llX already mapped, \0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_ring\0".as_ptr()) as *const u8), (319 as i32), cb_type, iova);
                                }
                            }
                        }
                    }
                    if map {
                        { let __lp = ((&raw mut (*(entry)).count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d inc to %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_ring\0".as_ptr()) as *const u8), (322 as i32), (((*(entry)).count) as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d inc to %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_ring\0".as_ptr()) as *const u8), (322 as i32), (((*(entry)).count) as i32));
                                    }
                                }
                            }
                        }
                    } else {
                        { let __lp = ((&raw mut (*(entry)).count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv };
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d dec to %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_ring\0".as_ptr()) as *const u8), (325 as i32), (((*(entry)).count) as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d dec to %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_ring\0".as_ptr()) as *const u8), (325 as i32), (((*(entry)).count) as i32));
                                    }
                                }
                            }
                        }
                        if (!(((*(entry)).count) != 0)) {
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d unmap and delete\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_ring\0".as_ptr()) as *const u8), (327 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d unmap and delete\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_ring\0".as_ptr()) as *const u8), (327 as i32));
                                        }
                                    }
                                }
                            }
                            result = ipa3_smmu_map_peer_buff(iova, size, map, sgt, cb_type);
                            if (result) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d failed to unmap 0x%llX\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_ring\0".as_ptr()) as *const u8), (333 as i32), iova) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to unmap 0x%llX\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_ring\0".as_ptr()) as *const u8), (333 as i32), iova);
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to unmap 0x%llX\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_ring\0".as_ptr()) as *const u8), (333 as i32), iova);
                                            }
                                        }
                                    }
                                }
                                break '__lbl_finish;
                            }
                            list_del((((&raw mut (*(entry)).link)) as *mut list_head));
                            kfree(((entry) as *const core::ffi::c_void));
                        }
                    }
                    break '__lbl_finish;
                }
            }
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d new page found 0x%llX, map and add to list\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_ring\0".as_ptr()) as *const u8), (343 as i32), iova);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d new page found 0x%llX, map and add to list\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_ring\0".as_ptr()) as *const u8), (343 as i32), iova);
                    }
                }
            }
        }
        result = ipa3_smmu_map_peer_buff(iova, size, map, sgt, cb_type);
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to map 0x%llX\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_ring\0".as_ptr()) as *const u8), (346 as i32), iova) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to map 0x%llX\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_ring\0".as_ptr()) as *const u8), (346 as i32), iova);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to map 0x%llX\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_ring\0".as_ptr()) as *const u8), (346 as i32), iova);
                        }
                    }
                }
            }
            break '__lbl_finish;
        }
        entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_wigig_smmu_ring_addr);
        if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_smmu_ring_addr))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d couldn't allocate for 0x%llX\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_ring\0".as_ptr()) as *const u8), (352 as i32), iova) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d couldn't allocate for 0x%llX\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_ring\0".as_ptr()) as *const u8), (352 as i32), iova);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d couldn't allocate for 0x%llX\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_ring\0".as_ptr()) as *const u8), (352 as i32), iova);
                        }
                    }
                }
            }
            ipa3_smmu_map_peer_buff(iova, size, (!(map)), sgt, cb_type);
            result = ((12 as i32)).wrapping_neg();
            break '__lbl_finish;
        }
        INIT_LIST_HEAD((((&raw mut (*(entry)).link)) as *mut list_head));
        (*(entry)).iova = iova;
        (*(entry)).cb_type = cb_type;
        (*(entry)).count = (((1 as i32)) as u8);
        list_add((((&raw mut (*(entry)).link)) as *mut list_head), (((&raw mut (smmu_ring_addr_list))) as *mut list_head));
    } // label: finish
    mutex_unlock((((&raw mut (smmu_lock))) as *mut mutex));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_ring\0".as_ptr()) as *const u8), (365 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_ring\0".as_ptr()) as *const u8), (365 as i32));
                }
            }
        }
    }
    return result;
    0 as i32
}

// source line 369
unsafe extern "C" fn ipa3_wigig_smmu_map_channel(mut Rx: bool, mut pipe_smmu: *mut ipa_wigig_pipe_setup_info_smmu, mut buff: *mut core::ffi::c_void, mut map: bool) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut smmu_ctx: *mut ipa_smmu_cb_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_smmu_cb_ctx);
    let mut __x: u64 = 0 as u64;
    let mut __x__1: u64 = 0 as u64;
    let mut __x__2: u64 = 0 as u64;
    let mut __x__3: u64 = 0 as u64;
    let mut __x__4: u64 = 0 as u64;
    let mut __x__5: u64 = 0 as u64;
    let mut __x__6: u64 = 0 as u64;
    let mut __x__7: u64 = 0 as u64;
    let mut __x__8: u64 = 0 as u64;
    let mut __x__9: u64 = 0 as u64;
    '__lbl_fail: {
        '__lbl_fail_desc_HWHEAD: {
            '__lbl_fail_status_HWTAIL: {
                '__lbl_fail_desc_HWTAIL: {
                    '__lbl_fail_desc_ring: {
                        '__lbl_fail_status_ring: {
                            '__lbl_fail_buffers: {
                                result = (0 as i32);
                                smmu_ctx = ipa3_get_smmu_ctx((((4 as i32)) as u32));
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (377 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (377 as i32));
                                            }
                                        }
                                    }
                                }
                                if (!(!(smmu_ctx).is_null())) {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d 11AD SMMU ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (397 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d 11AD SMMU ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (397 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d 11AD SMMU ctx is null\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (397 as i32));
                                                }
                                            }
                                        }
                                    }
                                    return ((22 as i32)).wrapping_neg();
                                }
                                if Rx {
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d RX %s status_ring_HWHEAD_pa %pa uC CB\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (404 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), (((&raw mut (*(pipe_smmu)).status_ring_HWHEAD_pa)) as *mut u64));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d RX %s status_ring_HWHEAD_pa %pa uC CB\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (404 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), (((&raw mut (*(pipe_smmu)).status_ring_HWHEAD_pa)) as *mut u64));
                                                }
                                            }
                                        }
                                    }
                                    result = ipa3_wigig_smmu_map_reg({ let mut __x: u64 = (*(pipe_smmu)).status_ring_HWHEAD_pa;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, map, (((3 as i32)) as u32));
                                    if (result) != 0 {
                                        {
                                            { {
}
_printk(((b"\x013ipa %s:%d failed to %s status_ring_HWAHEAD %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (413 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result) };
                                            if !(ipa3_ctx).is_null() {
                                                {
                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to %s status_ring_HWAHEAD %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (413 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                    }
                                                }
                                                {
                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to %s status_ring_HWAHEAD %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (413 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                    }
                                                }
                                            }
                                        }
                                        break '__lbl_fail;
                                    }
                                } else {
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d TX %s status_ring_HWHEAD_pa %pa AP CB\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (419 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), (((&raw mut (*(pipe_smmu)).status_ring_HWHEAD_pa)) as *mut u64));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d TX %s status_ring_HWHEAD_pa %pa AP CB\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (419 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), (((&raw mut (*(pipe_smmu)).status_ring_HWHEAD_pa)) as *mut u64));
                                                }
                                            }
                                        }
                                    }
                                    result = ipa3_wigig_smmu_map_reg({ let mut __x__1: u64 = (*(pipe_smmu)).status_ring_HWHEAD_pa;
((__x__1).wrapping_sub({ let __a: u64 = __x__1; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, map, (0 as u32));
                                    if (result) != 0 {
                                        {
                                            { {
}
_printk(((b"\x013ipa %s:%d failed to %s status_ring_HWAHEAD %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (429 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result) };
                                            if !(ipa3_ctx).is_null() {
                                                {
                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to %s status_ring_HWAHEAD %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (429 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                    }
                                                }
                                                {
                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to %s status_ring_HWAHEAD %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (429 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                    }
                                                }
                                            }
                                        }
                                        break '__lbl_fail;
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d TX %s desc_ring_HWHEAD_pa %pa uC CB\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (435 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), (((&raw mut (*(pipe_smmu)).desc_ring_HWHEAD_pa)) as *mut u64));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d TX %s desc_ring_HWHEAD_pa %pa uC CB\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (435 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), (((&raw mut (*(pipe_smmu)).desc_ring_HWHEAD_pa)) as *mut u64));
                                                }
                                            }
                                        }
                                    }
                                    result = ipa3_wigig_smmu_map_reg({ let mut __x__2: u64 = (*(pipe_smmu)).desc_ring_HWHEAD_pa;
((__x__2).wrapping_sub({ let __a: u64 = __x__2; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, map, (((3 as i32)) as u32));
                                    if (result) != 0 {
                                        {
                                            { {
}
_printk(((b"\x013ipa %s:%d failed to %s desc_ring_HWHEAD %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (444 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result) };
                                            if !(ipa3_ctx).is_null() {
                                                {
                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to %s desc_ring_HWHEAD %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (444 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                    }
                                                }
                                                {
                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to %s desc_ring_HWHEAD %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (444 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                    }
                                                }
                                            }
                                        }
                                        break '__lbl_fail_desc_HWHEAD;
                                    }
                                }
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s status_ring_HWTAIL_pa %pa AP CB\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (451 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), (((&raw mut (*(pipe_smmu)).status_ring_HWTAIL_pa)) as *mut u64));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s status_ring_HWTAIL_pa %pa AP CB\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (451 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), (((&raw mut (*(pipe_smmu)).status_ring_HWTAIL_pa)) as *mut u64));
                                            }
                                        }
                                    }
                                }
                                result = ipa3_wigig_smmu_map_reg({ let mut __x__3: u64 = (*(pipe_smmu)).status_ring_HWTAIL_pa;
((__x__3).wrapping_sub({ let __a: u64 = __x__3; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, map, (0 as u32));
                                if (result) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to %s status_ring_HWTAIL %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (460 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to %s status_ring_HWTAIL %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (460 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to %s status_ring_HWTAIL %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (460 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                        }
                                    }
                                    break '__lbl_fail_status_HWTAIL;
                                }
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s desc_ring_HWTAIL_pa %pa AP CB\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (466 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), (((&raw mut (*(pipe_smmu)).desc_ring_HWTAIL_pa)) as *mut u64));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s desc_ring_HWTAIL_pa %pa AP CB\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (466 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), (((&raw mut (*(pipe_smmu)).desc_ring_HWTAIL_pa)) as *mut u64));
                                            }
                                        }
                                    }
                                }
                                result = ipa3_wigig_smmu_map_reg({ let mut __x__4: u64 = (*(pipe_smmu)).desc_ring_HWTAIL_pa;
((__x__4).wrapping_sub({ let __a: u64 = __x__4; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, map, (0 as u32));
                                if (result) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to %s desc_ring_HWTAIL %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (474 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to %s desc_ring_HWTAIL %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (474 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to %s desc_ring_HWTAIL %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (474 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                        }
                                    }
                                    break '__lbl_fail_desc_HWTAIL;
                                }
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s desc_ring_base_iova %llX AP CB\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (481 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), (*(pipe_smmu)).desc_ring_base_iova);
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s desc_ring_base_iova %llX AP CB\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (481 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), (*(pipe_smmu)).desc_ring_base_iova);
                                            }
                                        }
                                    }
                                }
                                result = ipa3_wigig_smmu_map_ring((*(pipe_smmu)).desc_ring_base_iova, (((*(pipe_smmu)).desc_ring_size) as u32), map, (((&raw mut (*(pipe_smmu)).desc_ring_base)) as *mut sg_table), (0 as u32));
                                if (result) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to %s desc_ring_base %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (491 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to %s desc_ring_base %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (491 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to %s desc_ring_base %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (491 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                        }
                                    }
                                    break '__lbl_fail_desc_ring;
                                }
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s status_ring_base_iova %llX AP CB\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (497 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), (*(pipe_smmu)).status_ring_base_iova);
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s status_ring_base_iova %llX AP CB\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (497 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), (*(pipe_smmu)).status_ring_base_iova);
                                            }
                                        }
                                    }
                                }
                                result = ipa3_wigig_smmu_map_ring((*(pipe_smmu)).status_ring_base_iova, (((*(pipe_smmu)).status_ring_size) as u32), map, (((&raw mut (*(pipe_smmu)).status_ring_base)) as *mut sg_table), (0 as u32));
                                if (result) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to %s status_ring_base %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (507 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to %s status_ring_base %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (507 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to %s status_ring_base %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (507 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                        }
                                    }
                                    break '__lbl_fail_status_ring;
                                }
                                if (!((*(smmu_ctx)).shared)) {
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d CB not shared - map buffers\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (512 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d CB not shared - map buffers\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (512 as i32));
                                                }
                                            }
                                        }
                                    }
                                    result = ipa3_wigig_smmu_map_buffers(Rx, pipe_smmu, buff, map);
                                    if (result) != 0 {
                                        {
                                            { {
}
_printk(((b"\x013ipa %s:%d failed to %s buffers %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (517 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result) };
                                            if !(ipa3_ctx).is_null() {
                                                {
                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to %s buffers %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (517 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                    }
                                                }
                                                {
                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to %s buffers %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (517 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                    }
                                                }
                                            }
                                        }
                                        break '__lbl_fail_buffers;
                                    }
                                }
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (522 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_smmu_map_channel\0".as_ptr()) as *const u8), (522 as i32));
                                            }
                                        }
                                    }
                                }
                                return (0 as i32);
                            } // label: fail_buffers
                            ipa3_wigig_smmu_map_ring((*(pipe_smmu)).status_ring_base_iova, (((*(pipe_smmu)).status_ring_size) as u32), (!(map)), (((&raw mut (*(pipe_smmu)).status_ring_base)) as *mut sg_table), (0 as u32));
                        } // label: fail_status_ring
                        ipa3_wigig_smmu_map_ring((*(pipe_smmu)).desc_ring_base_iova, (((*(pipe_smmu)).desc_ring_size) as u32), (!(map)), (((&raw mut (*(pipe_smmu)).desc_ring_base)) as *mut sg_table), (0 as u32));
                    } // label: fail_desc_ring
                    ipa3_wigig_smmu_map_reg({ let mut __x__5: u64 = (*(pipe_smmu)).desc_ring_HWTAIL_pa;
((__x__5).wrapping_sub({ let __a: u64 = __x__5; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, (!(map)), (0 as u32));
                } // label: fail_desc_HWTAIL
                ipa3_wigig_smmu_map_reg({ let mut __x__6: u64 = (*(pipe_smmu)).status_ring_HWTAIL_pa;
((__x__6).wrapping_sub({ let __a: u64 = __x__6; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, (!(map)), (0 as u32));
            } // label: fail_status_HWTAIL
            if Rx {
                ipa3_wigig_smmu_map_reg({ let mut __x__7: u64 = (*(pipe_smmu)).status_ring_HWHEAD_pa;
((__x__7).wrapping_sub({ let __a: u64 = __x__7; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, (!(map)), (((3 as i32)) as u32));
            } else {
                ipa3_wigig_smmu_map_reg({ let mut __x__8: u64 = (*(pipe_smmu)).desc_ring_HWHEAD_pa;
((__x__8).wrapping_sub({ let __a: u64 = __x__8; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, (!(map)), (((3 as i32)) as u32));
            }
        } // label: fail_desc_HWHEAD
        if (!(Rx)) {
            ipa3_wigig_smmu_map_reg({ let mut __x__9: u64 = (*(pipe_smmu)).status_ring_HWHEAD_pa;
((__x__9).wrapping_sub({ let __a: u64 = __x__9; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, (!(map)), (0 as u32));
        }
    } // label: fail
    return result;
    0 as i32
}

// source line 558
unsafe extern "C" fn ipa_gsi_chan_err_cb(mut notify: *mut gsi_chan_err_notify) {
    match (((*(notify)).evt_id) as i128) {
        0 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_INVALID_TRE_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (562 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_INVALID_TRE_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (562 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_INVALID_TRE_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (562 as i32));
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_NON_ALLOCATED_EVT_ACCESS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (565 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_NON_ALLOCATED_EVT_ACCESS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (565 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_NON_ALLOCATED_EVT_ACCESS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (565 as i32));
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (568 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (568 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (568 as i32));
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (571 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (571 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (571 as i32));
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (574 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (574 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (574 as i32));
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_HWO_1_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (577 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_HWO_1_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (577 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_HWO_1_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (577 as i32));
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (580 as i32), (*(notify)).evt_id) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (580 as i32), (*(notify)).evt_id);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_chan_err_cb\0".as_ptr()) as *const u8), (580 as i32), (*(notify)).evt_id);
                        }
                    }
                }
            }
        },
    }
    ipa_assert();
}

// source line 585
unsafe extern "C" fn ipa_gsi_evt_ring_err_cb(mut notify: *mut gsi_evt_err_notify) {
    match (((*(notify)).evt_id) as i128) {
        0 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_EVT_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (589 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_EVT_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (589 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_EVT_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (589 as i32));
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_EVT_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (592 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_EVT_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (592 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_EVT_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (592 as i32));
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_EVT_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (595 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_EVT_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (595 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_EVT_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (595 as i32));
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_EVT_EVT_RING_EMPTY_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (598 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_EVT_EVT_RING_EMPTY_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (598 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_EVT_EVT_RING_EMPTY_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (598 as i32));
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (601 as i32), (*(notify)).evt_id) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (601 as i32), (*(notify)).evt_id);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (601 as i32), (*(notify)).evt_id);
                        }
                    }
                }
            }
        },
    }
    ipa_assert();
}

// source line 611
unsafe extern "C" fn ipa3_wigig_config_gsi(mut Rx: bool, mut smmu_en: bool, mut pipe_info: *mut core::ffi::c_void, mut buff: *mut core::ffi::c_void, mut ep_gsi: *const ipa_gsi_ep_config, mut ep: *mut ipa3_ep_context) -> i32 {
    let mut evt_props: gsi_evt_ring_props = core::mem::zeroed::<gsi_evt_ring_props>();
    let mut channel_props: gsi_chan_props = core::mem::zeroed::<gsi_chan_props>();
    let mut gsi_scratch: gsi_channel_scratch = core::mem::zeroed::<gsi_channel_scratch>();
    let mut gsi_res: i32 = 0 as i32;
    let mut pipe_smmu: *mut ipa_wigig_pipe_setup_info_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_pipe_setup_info_smmu);
    let mut pipe: *mut ipa_wigig_pipe_setup_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_pipe_setup_info);
    let mut rx_dbuff: *mut ipa_wigig_rx_pipe_data_buffer_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_rx_pipe_data_buffer_info);
    let mut rx_dbuff_smmu: *mut ipa_wigig_rx_pipe_data_buffer_info_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_rx_pipe_data_buffer_info_smmu);
    let mut tx_dbuff: *mut ipa_wigig_tx_pipe_data_buffer_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_tx_pipe_data_buffer_info);
    let mut tx_dbuff_smmu: *mut ipa_wigig_tx_pipe_data_buffer_info_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_tx_pipe_data_buffer_info_smmu);
    let mut evt_scratch: gsi_evt_scratch = core::mem::zeroed::<gsi_evt_scratch>();
    '__lbl_fail_write_evt_scratch: {
        '__lbl_fail_alloc_channel: {
            '__lbl_fail_write_channel_scratch: {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s, %s\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (629 as i32), (if (((Rx) as i32)) != 0 { ((b"Rx\0".as_ptr()) as *mut u8) } else { ((b"Tx\0".as_ptr()) as *mut u8) }), (if (((smmu_en) as i32)) != 0 { ((b"smmu en\0".as_ptr()) as *mut u8) } else { ((b"smmu dis\0".as_ptr()) as *mut u8) }));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s, %s\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (629 as i32), (if (((Rx) as i32)) != 0 { ((b"Rx\0".as_ptr()) as *mut u8) } else { ((b"Tx\0".as_ptr()) as *mut u8) }), (if (((smmu_en) as i32)) != 0 { ((b"smmu en\0".as_ptr()) as *mut u8) } else { ((b"smmu dis\0".as_ptr()) as *mut u8) }));
                            }
                        }
                    }
                }
                memset((((((&raw mut (evt_props))) as *mut gsi_evt_ring_props)) as *mut core::ffi::c_void), (0 as i32), (128u64));
                (evt_props).intf = (((9 as i32)) as u32);
                (evt_props).re_size = (((16 as i32)) as u32);
                (evt_props).intr = (0 as u32);
                (evt_props).intvec = (0 as u32);
                (evt_props).exclusive = ((1 as i32)) != 0;
                (evt_props).err_cb = Some(ipa_gsi_evt_ring_err_cb);
                (evt_props).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                (evt_props).int_modc = int_modc;
                (evt_props).int_modt = int_modt;
                (evt_props).ring_base_vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                if smmu_en {
                    pipe_smmu = ((pipe_info) as *mut ipa_wigig_pipe_setup_info_smmu);
                    (evt_props).ring_base_addr = (*(pipe_smmu)).desc_ring_base_iova;
                    (evt_props).ring_len = (((*(pipe_smmu)).desc_ring_size) as u32);
                    (evt_props).msi_addr = (*(pipe_smmu)).desc_ring_HWTAIL_pa;
                } else {
                    pipe = ((pipe_info) as *mut ipa_wigig_pipe_setup_info);
                    (evt_props).ring_base_addr = (*(pipe)).desc_ring_base_pa;
                    (evt_props).ring_len = (((*(pipe)).desc_ring_size) as u32);
                    (evt_props).msi_addr = (*(pipe)).desc_ring_HWTAIL_pa;
                }
                gsi_res = gsi_alloc_evt_ring((((&raw mut (evt_props))) as *mut gsi_evt_ring_props), (*(ipa3_ctx)).gsi_dev_hdl, (((&raw mut (*(ep)).gsi_evt_ring_hdl)) as *mut u64));
                if ((gsi_res) != ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Error allocating event ring: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (661 as i32), gsi_res) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error allocating event ring: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (661 as i32), gsi_res);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error allocating event ring: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (661 as i32), gsi_res);
                                }
                            }
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                if Rx {
                    memset((((((&raw mut (evt_scratch))) as *mut gsi_evt_scratch)) as *mut core::ffi::c_void), (0 as i32), (8u64));
                    gsi_11ad_evt_scratch::__bf_set_update_status_hwtail_mod_threshold((((&raw mut (evt_scratch).w11ad)) as *mut gsi_11ad_evt_scratch), ((rx_hwtail_mod_threshold) as u32));
                    gsi_res = gsi_write_evt_ring_scratch((*(ep)).gsi_evt_ring_hdl, evt_scratch);
                    if ((gsi_res) != ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d Error writing WIGIG event ring scratch: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (676 as i32), gsi_res) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error writing WIGIG event ring scratch: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (676 as i32), gsi_res);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error writing WIGIG event ring scratch: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (676 as i32), gsi_res);
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_write_evt_scratch;
                    }
                }
                ((*(ep)).gsi_mem_info).evt_ring_len = (evt_props).ring_len;
                ((*(ep)).gsi_mem_info).evt_ring_base_addr = (evt_props).ring_base_addr;
                ((*(ep)).gsi_mem_info).evt_ring_base_vaddr = (evt_props).ring_base_vaddr;
                memset((((((&raw mut (channel_props))) as *mut gsi_chan_props)) as *mut core::ffi::c_void), (0 as i32), (120u64));
                memset((((((&raw mut (gsi_scratch))) as *mut gsi_channel_scratch)) as *mut core::ffi::c_void), (0 as i32), (24u64));
                if Rx {
                    (channel_props).dir = (((1 as i32)) as u32);
                } else {
                    (channel_props).dir = (0 as u32);
                }
                (channel_props).re_size = (((16 as i32)) as u32);
                (channel_props).prot = (((9 as i32)) as u32);
                (channel_props).ch_id = (((*(ep_gsi)).ipa_gsi_chan_num) as u8);
                (channel_props).evt_ring_hdl = (*(ep)).gsi_evt_ring_hdl;
                (channel_props).xfer_cb = (Option::<unsafe extern "C" fn(*mut gsi_chan_xfer_notify)>::None);
                (channel_props).db_in_bytes = (0 as u8);
                (channel_props).use_db_eng = (((1 as i32)) as u32);
                (channel_props).max_prefetch = (0 as u32);
                (channel_props).prefetch_mode = (*(ep_gsi)).prefetch_mode;
                (channel_props).empty_lvl_threshold = (*(ep_gsi)).prefetch_threshold;
                (channel_props).low_weight = (((1 as i32)) as u8);
                (channel_props).err_cb = Some(ipa_gsi_chan_err_cb);
                (channel_props).ring_base_vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                if Rx {
                    if smmu_en {
                        rx_dbuff_smmu = ((buff) as *mut ipa_wigig_rx_pipe_data_buffer_info_smmu);
                        (channel_props).ring_base_addr = (*(pipe_smmu)).status_ring_base_iova;
                        (channel_props).ring_len = (((*(pipe_smmu)).status_ring_size) as u32);
                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).rx_11ad)) as *mut gsi_11ad_rx_channel_scratch)).status_ring_hwtail_address_lsb)) as *mut u32, (((((*(pipe_smmu)).status_ring_HWTAIL_pa) & ((((4294967295 as u32)) as u64)))) as u32));
                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).rx_11ad)) as *mut gsi_11ad_rx_channel_scratch)).status_ring_hwtail_address_msb)) as *mut u32, (((((((*(pipe_smmu)).status_ring_HWTAIL_pa) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32));
                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).rx_11ad)) as *mut gsi_11ad_rx_channel_scratch)).data_buffers_base_address_lsb)) as *mut u32, (((((*(rx_dbuff_smmu)).data_buffer_base_iova) & ((((4294967295 as u32)) as u64)))) as u32));
                        gsi_11ad_rx_channel_scratch::__bf_set_data_buffers_base_address_msb((((&raw mut (gsi_scratch).rx_11ad)) as *mut gsi_11ad_rx_channel_scratch), (((((((*(rx_dbuff_smmu)).data_buffer_base_iova) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32));
                        gsi_11ad_rx_channel_scratch::__bf_set_fixed_data_buffer_size_pow_2((((&raw mut (gsi_scratch).rx_11ad)) as *mut gsi_11ad_rx_channel_scratch), ((__ilog2_u32((*(rx_dbuff_smmu)).data_buffer_size)) as u32));
                    } else {
                        rx_dbuff = ((buff) as *mut ipa_wigig_rx_pipe_data_buffer_info);
                        (channel_props).ring_base_addr = (*(pipe)).status_ring_base_pa;
                        (channel_props).ring_len = (((*(pipe)).status_ring_size) as u32);
                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).rx_11ad)) as *mut gsi_11ad_rx_channel_scratch)).status_ring_hwtail_address_lsb)) as *mut u32, (((((*(pipe)).status_ring_HWTAIL_pa) & ((((4294967295 as u32)) as u64)))) as u32));
                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).rx_11ad)) as *mut gsi_11ad_rx_channel_scratch)).status_ring_hwtail_address_msb)) as *mut u32, (((((((*(pipe)).status_ring_HWTAIL_pa) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32));
                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).rx_11ad)) as *mut gsi_11ad_rx_channel_scratch)).data_buffers_base_address_lsb)) as *mut u32, (((((*(rx_dbuff)).data_buffer_base_pa) & ((((4294967295 as u32)) as u64)))) as u32));
                        gsi_11ad_rx_channel_scratch::__bf_set_data_buffers_base_address_msb((((&raw mut (gsi_scratch).rx_11ad)) as *mut gsi_11ad_rx_channel_scratch), (((((((*(rx_dbuff)).data_buffer_base_pa) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32));
                        gsi_11ad_rx_channel_scratch::__bf_set_fixed_data_buffer_size_pow_2((((&raw mut (gsi_scratch).rx_11ad)) as *mut gsi_11ad_rx_channel_scratch), ((__ilog2_u32((*(rx_dbuff)).data_buffer_size)) as u32));
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx scratch: status_ring_hwtail_address_lsb 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (756 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).rx_11ad)) as *mut gsi_11ad_rx_channel_scratch)).status_ring_hwtail_address_lsb)) as *const u32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx scratch: status_ring_hwtail_address_lsb 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (756 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).rx_11ad)) as *mut gsi_11ad_rx_channel_scratch)).status_ring_hwtail_address_lsb)) as *const u32));
                                }
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx scratch: status_ring_hwtail_address_msb 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (758 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).rx_11ad)) as *mut gsi_11ad_rx_channel_scratch)).status_ring_hwtail_address_msb)) as *const u32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx scratch: status_ring_hwtail_address_msb 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (758 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).rx_11ad)) as *mut gsi_11ad_rx_channel_scratch)).status_ring_hwtail_address_msb)) as *const u32));
                                }
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx scratch: data_buffers_base_address_lsb 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (760 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).rx_11ad)) as *mut gsi_11ad_rx_channel_scratch)).data_buffers_base_address_lsb)) as *const u32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx scratch: data_buffers_base_address_lsb 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (760 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).rx_11ad)) as *mut gsi_11ad_rx_channel_scratch)).data_buffers_base_address_lsb)) as *const u32));
                                }
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx scratch: data_buffers_base_address_msb 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (762 as i32), ((gsi_11ad_rx_channel_scratch::__bf_get_data_buffers_base_address_msb((((&raw mut (gsi_scratch).rx_11ad)) as *const gsi_11ad_rx_channel_scratch))) as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx scratch: data_buffers_base_address_msb 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (762 as i32), ((gsi_11ad_rx_channel_scratch::__bf_get_data_buffers_base_address_msb((((&raw mut (gsi_scratch).rx_11ad)) as *const gsi_11ad_rx_channel_scratch))) as i32));
                                }
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx scratch: fixed_data_buffer_size_pow_2 %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (764 as i32), ((gsi_11ad_rx_channel_scratch::__bf_get_fixed_data_buffer_size_pow_2((((&raw mut (gsi_scratch).rx_11ad)) as *const gsi_11ad_rx_channel_scratch))) as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx scratch: fixed_data_buffer_size_pow_2 %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (764 as i32), ((gsi_11ad_rx_channel_scratch::__bf_get_fixed_data_buffer_size_pow_2((((&raw mut (gsi_scratch).rx_11ad)) as *const gsi_11ad_rx_channel_scratch))) as i32));
                                }
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rx scratch 0x[%X][%X][%X][%X]\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (769 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word1)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word2)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word3)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word4)) as *const u32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rx scratch 0x[%X][%X][%X][%X]\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (769 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word1)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word2)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word3)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word4)) as *const u32));
                                }
                            }
                        }
                    }
                } else {
                    if smmu_en {
                        tx_dbuff_smmu = ((buff) as *mut ipa_wigig_tx_pipe_data_buffer_info_smmu);
                        (channel_props).ring_base_addr = (*(pipe_smmu)).desc_ring_base_iova;
                        (channel_props).ring_len = (((*(pipe_smmu)).desc_ring_size) as u32);
                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).tx_11ad)) as *mut gsi_11ad_tx_channel_scratch)).status_ring_hwtail_address_lsb)) as *mut u32, (((((*(pipe_smmu)).status_ring_HWTAIL_pa) & ((((4294967295 as u32)) as u64)))) as u32));
                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).tx_11ad)) as *mut gsi_11ad_tx_channel_scratch)).status_ring_hwhead_address_lsb)) as *mut u32, (((((*(pipe_smmu)).status_ring_HWHEAD_pa) & ((((4294967295 as u32)) as u64)))) as u32));
                        gsi_11ad_tx_channel_scratch::__bf_set_status_ring_hwhead_hwtail_8_msb((((&raw mut (gsi_scratch).tx_11ad)) as *mut gsi_11ad_tx_channel_scratch), (((((((*(pipe_smmu)).status_ring_HWHEAD_pa) & ((((1095216660480 as i64)) as u64)))) >> (((32 as i32)) as u32))) as u32));
                        gsi_11ad_tx_channel_scratch::__bf_set_fixed_data_buffer_size_pow_2((((&raw mut (gsi_scratch).tx_11ad)) as *mut gsi_11ad_tx_channel_scratch), ((__ilog2_u32((*(tx_dbuff_smmu)).data_buffer_size)) as u32));
                        gsi_11ad_tx_channel_scratch::__bf_set_status_ring_num_elem((((&raw mut (gsi_scratch).tx_11ad)) as *mut gsi_11ad_tx_channel_scratch), (({ let __a: i32 = (((*(pipe_smmu)).status_ring_size) as i32); let __b: i32 = (16 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32));
                    } else {
                        tx_dbuff = ((buff) as *mut ipa_wigig_tx_pipe_data_buffer_info);
                        (channel_props).ring_base_addr = (*(pipe)).desc_ring_base_pa;
                        (channel_props).ring_len = (((*(pipe)).desc_ring_size) as u32);
                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).tx_11ad)) as *mut gsi_11ad_tx_channel_scratch)).status_ring_hwtail_address_lsb)) as *mut u32, (((((*(pipe)).status_ring_HWTAIL_pa) & ((((4294967295 as u32)) as u64)))) as u32));
                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).tx_11ad)) as *mut gsi_11ad_tx_channel_scratch)).status_ring_hwhead_address_lsb)) as *mut u32, (((((*(pipe)).status_ring_HWHEAD_pa) & ((((4294967295 as u32)) as u64)))) as u32));
                        gsi_11ad_tx_channel_scratch::__bf_set_status_ring_hwhead_hwtail_8_msb((((&raw mut (gsi_scratch).tx_11ad)) as *mut gsi_11ad_tx_channel_scratch), (((((((*(pipe)).status_ring_HWHEAD_pa) & ((((1095216660480 as i64)) as u64)))) >> (((32 as i32)) as u32))) as u32));
                        gsi_11ad_tx_channel_scratch::__bf_set_status_ring_num_elem((((&raw mut (gsi_scratch).tx_11ad)) as *mut gsi_11ad_tx_channel_scratch), (({ let __a: i32 = (((*(pipe)).status_ring_size) as i32); let __b: i32 = (16 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32));
                        gsi_11ad_tx_channel_scratch::__bf_set_fixed_data_buffer_size_pow_2((((&raw mut (gsi_scratch).tx_11ad)) as *mut gsi_11ad_tx_channel_scratch), ((__ilog2_u32((*(tx_dbuff)).data_buffer_size)) as u32));
                    }
                    gsi_11ad_tx_channel_scratch::__bf_set_update_status_hwtail_mod_threshold((((&raw mut (gsi_scratch).tx_11ad)) as *mut gsi_11ad_tx_channel_scratch), ((tx_hwtail_mod_threshold) as u32));
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d tx scratch: status_ring_hwtail_address_lsb 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (821 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).tx_11ad)) as *mut gsi_11ad_tx_channel_scratch)).status_ring_hwtail_address_lsb)) as *const u32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tx scratch: status_ring_hwtail_address_lsb 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (821 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).tx_11ad)) as *mut gsi_11ad_tx_channel_scratch)).status_ring_hwtail_address_lsb)) as *const u32));
                                }
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d tx scratch: status_ring_hwhead_address_lsb 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (823 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).tx_11ad)) as *mut gsi_11ad_tx_channel_scratch)).status_ring_hwhead_address_lsb)) as *const u32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tx scratch: status_ring_hwhead_address_lsb 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (823 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).tx_11ad)) as *mut gsi_11ad_tx_channel_scratch)).status_ring_hwhead_address_lsb)) as *const u32));
                                }
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d tx scratch: status_ring_hwhead_hwtail_8_msb 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (825 as i32), ((gsi_11ad_tx_channel_scratch::__bf_get_status_ring_hwhead_hwtail_8_msb((((&raw mut (gsi_scratch).tx_11ad)) as *const gsi_11ad_tx_channel_scratch))) as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tx scratch: status_ring_hwhead_hwtail_8_msb 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (825 as i32), ((gsi_11ad_tx_channel_scratch::__bf_get_status_ring_hwhead_hwtail_8_msb((((&raw mut (gsi_scratch).tx_11ad)) as *const gsi_11ad_tx_channel_scratch))) as i32));
                                }
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d tx scratch:status_ring_num_elem %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (827 as i32), ((gsi_11ad_tx_channel_scratch::__bf_get_status_ring_num_elem((((&raw mut (gsi_scratch).tx_11ad)) as *const gsi_11ad_tx_channel_scratch))) as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tx scratch:status_ring_num_elem %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (827 as i32), ((gsi_11ad_tx_channel_scratch::__bf_get_status_ring_num_elem((((&raw mut (gsi_scratch).tx_11ad)) as *const gsi_11ad_tx_channel_scratch))) as i32));
                                }
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d tx scratch:fixed_data_buffer_size_pow_2 %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (829 as i32), ((gsi_11ad_tx_channel_scratch::__bf_get_fixed_data_buffer_size_pow_2((((&raw mut (gsi_scratch).tx_11ad)) as *const gsi_11ad_tx_channel_scratch))) as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tx scratch:fixed_data_buffer_size_pow_2 %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (829 as i32), ((gsi_11ad_tx_channel_scratch::__bf_get_fixed_data_buffer_size_pow_2((((&raw mut (gsi_scratch).tx_11ad)) as *const gsi_11ad_tx_channel_scratch))) as i32));
                                }
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d tx scratch 0x[%X][%X][%X][%X]\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (834 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word1)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word2)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word3)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word4)) as *const u32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tx scratch 0x[%X][%X][%X][%X]\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (834 as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word1)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word2)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word3)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (gsi_scratch).data)) as *mut __anon_rec_0dca295237c2)).word4)) as *const u32));
                                }
                            }
                        }
                    }
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ch_id: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (837 as i32), (((channel_props).ch_id) as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ch_id: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (837 as i32), (((channel_props).ch_id) as i32));
                            }
                        }
                    }
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d evt_ring_hdl: %ld\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (838 as i32), (channel_props).evt_ring_hdl);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d evt_ring_hdl: %ld\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (838 as i32), (channel_props).evt_ring_hdl);
                            }
                        }
                    }
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d re_size: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (839 as i32), (channel_props).re_size);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d re_size: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (839 as i32), (channel_props).re_size);
                            }
                        }
                    }
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d GSI channel ring len: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (840 as i32), (channel_props).ring_len);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d GSI channel ring len: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (840 as i32), (channel_props).ring_len);
                            }
                        }
                    }
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d channel ring  base addr = 0x%llX\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (842 as i32), (channel_props).ring_base_addr);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d channel ring  base addr = 0x%llX\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (842 as i32), (channel_props).ring_base_addr);
                            }
                        }
                    }
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Allocating GSI channel\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (844 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Allocating GSI channel\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (844 as i32));
                            }
                        }
                    }
                }
                gsi_res = gsi_alloc_channel((((&raw mut (channel_props))) as *mut gsi_chan_props), (*(ipa3_ctx)).gsi_dev_hdl, (((&raw mut (*(ep)).gsi_chan_hdl)) as *mut u64));
                if ((gsi_res) != ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d gsi_alloc_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (849 as i32), gsi_res) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d gsi_alloc_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (849 as i32), gsi_res);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d gsi_alloc_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (849 as i32), gsi_res);
                                }
                            }
                        }
                    }
                    break '__lbl_fail_alloc_channel;
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Writing Channel scratch\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (853 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Writing Channel scratch\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (853 as i32));
                            }
                        }
                    }
                }
                ((*(ep)).gsi_mem_info).chan_ring_len = (channel_props).ring_len;
                ((*(ep)).gsi_mem_info).chan_ring_base_addr = (channel_props).ring_base_addr;
                ((*(ep)).gsi_mem_info).chan_ring_base_vaddr = (channel_props).ring_base_vaddr;
                gsi_res = gsi_write_channel_scratch((*(ep)).gsi_chan_hdl, gsi_scratch);
                if ((gsi_res) != ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d gsi_write_channel_scratch failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (863 as i32), gsi_res) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d gsi_write_channel_scratch failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (863 as i32), gsi_res);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d gsi_write_channel_scratch failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (863 as i32), gsi_res);
                                }
                            }
                        }
                    }
                    break '__lbl_fail_write_channel_scratch;
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (867 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_gsi\0".as_ptr()) as *const u8), (867 as i32));
                            }
                        }
                    }
                }
                return (0 as i32);
            } // label: fail_write_channel_scratch
            gsi_dealloc_channel((*(ep)).gsi_chan_hdl);
        } // label: fail_alloc_channel
    } // label: fail_write_evt_scratch
    gsi_dealloc_evt_ring((*(ep)).gsi_evt_ring_hdl);
    return ((14 as i32)).wrapping_neg();
    0 as i32
}

// source line 878
unsafe extern "C" fn ipa3_wigig_config_uc(mut init: bool, mut Rx: bool, mut wifi_ch: u8, mut gsi_ch: u8, mut HWHEAD: u64) -> i32 {
    let mut cmd: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut command: u32 = 0 as u32;
    let mut result: i32 = 0 as i32;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_uc\0".as_ptr()) as *const u8), (888 as i32), (if (((init) as i32)) != 0 { ((b"init\0".as_ptr()) as *mut u8) } else { ((b"Deinit\0".as_ptr()) as *mut u8) }));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_uc\0".as_ptr()) as *const u8), (888 as i32), (if (((init) as i32)) != 0 { ((b"init\0".as_ptr()) as *mut u8) } else { ((b"Deinit\0".as_ptr()) as *mut u8) }));
                }
            }
        }
    }
    if init {
        let mut cmd_data: *mut IpaHwOffloadSetUpCmdData_t_v4_0 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwOffloadSetUpCmdData_t_v4_0);
        (cmd).size = (((28u64)) as u32);
        (cmd).base = dma_alloc_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (((&raw mut (cmd).phys_base)) as *mut u64), (3264 as u32));
        if (((cmd).base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_uc\0".as_ptr()) as *const u8), (896 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_uc\0".as_ptr()) as *const u8), (896 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_uc\0".as_ptr()) as *const u8), (896 as i32));
                        }
                    }
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        cmd_data = (((cmd).base) as *mut IpaHwOffloadSetUpCmdData_t_v4_0);
        core::ptr::write_unaligned(((&raw mut (*(cmd_data)).protocol)) as *mut u32, (((2 as i32)) as u32));
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(cmd_data)).SetupCh_params)) as *mut uc_channel_setup_cmd_hw)).w11ad_params)) as *mut uc_channel_setup_cmd_hw_11ad)).dir)) as *mut u8, (((if (((Rx) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u8));
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(cmd_data)).SetupCh_params)) as *mut uc_channel_setup_cmd_hw)).w11ad_params)) as *mut uc_channel_setup_cmd_hw_11ad)).gsi_ch)) as *mut u8, gsi_ch);
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(cmd_data)).SetupCh_params)) as *mut uc_channel_setup_cmd_hw)).w11ad_params)) as *mut uc_channel_setup_cmd_hw_11ad)).wifi_ch)) as *mut u8, wifi_ch);
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(cmd_data)).SetupCh_params)) as *mut uc_channel_setup_cmd_hw)).w11ad_params)) as *mut uc_channel_setup_cmd_hw_11ad)).wifi_hp_addr_msb)) as *mut u32, ((((((HWHEAD) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32));
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(cmd_data)).SetupCh_params)) as *mut uc_channel_setup_cmd_hw)).w11ad_params)) as *mut uc_channel_setup_cmd_hw_11ad)).wifi_hp_addr_lsb)) as *mut u32, ((((HWHEAD) & ((((4294967295 as u32)) as u64)))) as u32));
        command = (((193 as i32)) as u32);
    } else {
        let mut cmd_data: *mut IpaHwOffloadCommonChCmdData_t_v4_0 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwOffloadCommonChCmdData_t_v4_0);
        (cmd).size = (((8u64)) as u32);
        (cmd).base = dma_alloc_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (((&raw mut (cmd).phys_base)) as *mut u64), (3264 as u32));
        if (((cmd).base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_uc\0".as_ptr()) as *const u8), (921 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_uc\0".as_ptr()) as *const u8), (921 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_uc\0".as_ptr()) as *const u8), (921 as i32));
                        }
                    }
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        cmd_data = (((cmd).base) as *mut IpaHwOffloadCommonChCmdData_t_v4_0);
        core::ptr::write_unaligned(((&raw mut (*(cmd_data)).protocol)) as *mut u32, (((2 as i32)) as u32));
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(cmd_data)).CommonCh_params)) as *mut uc_channel_teardown_cmd_hw)).w11ad_params)) as *mut uc_channel_teardown_cmd_hw_11ad)).gsi_ch)) as *mut u8, gsi_ch);
        command = (((194 as i32)) as u32);
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (933 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_wigig_config_uc\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    result = ipa3_uc_send_cmd((((cmd).phys_base) as u32), command, (((192 as i32)) as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to %s uc for %s gsi channel %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_uc\0".as_ptr()) as *const u8), (942 as i32), (if (((init) as i32)) != 0 { ((b"init\0".as_ptr()) as *mut u8) } else { ((b"deinit\0".as_ptr()) as *mut u8) }), (if (((Rx) as i32)) != 0 { ((b"Rx\0".as_ptr()) as *mut u8) } else { ((b"Tx\0".as_ptr()) as *mut u8) }), ((gsi_ch) as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to %s uc for %s gsi channel %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_uc\0".as_ptr()) as *const u8), (942 as i32), (if (((init) as i32)) != 0 { ((b"init\0".as_ptr()) as *mut u8) } else { ((b"deinit\0".as_ptr()) as *mut u8) }), (if (((Rx) as i32)) != 0 { ((b"Rx\0".as_ptr()) as *mut u8) } else { ((b"Tx\0".as_ptr()) as *mut u8) }), ((gsi_ch) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to %s uc for %s gsi channel %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_uc\0".as_ptr()) as *const u8), (942 as i32), (if (((init) as i32)) != 0 { ((b"init\0".as_ptr()) as *mut u8) } else { ((b"deinit\0".as_ptr()) as *mut u8) }), (if (((Rx) as i32)) != 0 { ((b"Rx\0".as_ptr()) as *mut u8) } else { ((b"Tx\0".as_ptr()) as *mut u8) }), ((gsi_ch) as i32));
                    }
                }
            }
        }
    }
    dma_free_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (cmd).base, (cmd).phys_base);
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (947 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_wigig_config_uc\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_uc\0".as_ptr()) as *const u8), (949 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_config_uc\0".as_ptr()) as *const u8), (949 as i32));
                }
            }
        }
    }
    return result;
}

// source line 953
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_conn_wigig_rx_pipe_i(mut r#in: *mut core::ffi::c_void, mut out: *mut ipa_wigig_conn_out_params, mut parent: *mut *mut dentry) -> i32 {
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_cfg: ipa_ep_cfg = core::mem::zeroed::<ipa_ep_cfg>();
    let mut rx_client: u32 = 0 as u32;
    let mut is_smmu_enabled: bool = false;
    let mut input_smmu: *mut ipa_wigig_conn_rx_in_params_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_conn_rx_in_params_smmu);
    let mut input: *mut ipa_wigig_conn_rx_in_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_conn_rx_in_params);
    let mut ep_gsi: *const ipa_gsi_ep_config = (core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_gsi_ep_config);
    let mut pipe_info: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut buff: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status_ring_HWHEAD_pa: u64 = 0 as u64;
    let mut result: i32 = 0 as i32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut dbuff_smmu: *mut ipa_wigig_rx_pipe_data_buffer_info_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_rx_pipe_data_buffer_info_smmu);
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__3: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__4: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__5: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__6: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__7: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_fail: {
        '__lbl_fail_gsi: {
            '__lbl_fail_uc_config: {
                rx_client = (((86 as i32)) as u32);
                input_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_conn_rx_in_params_smmu);
                input = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_conn_rx_in_params);
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (969 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (969 as i32));
                            }
                        }
                    }
                }
                (*(parent)) = wigig_dent;
                ipa_ep_idx = ipa_get_ep_mapping(rx_client);
                if ((((ipa_ep_idx) == (((1 as i32)).wrapping_neg()))) || (((((ipa_ep_idx) as u32)) >= (ipa3_get_max_num_pipes())))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail to get ep (IPA_CLIENT_WIGIG_PROD) %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (977 as i32), ipa_ep_idx) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to get ep (IPA_CLIENT_WIGIG_PROD) %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (977 as i32), ipa_ep_idx);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to get ep (IPA_CLIENT_WIGIG_PROD) %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (977 as i32), ipa_ep_idx);
                                }
                            }
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context);
                if ((*(ep)).valid) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d EP %d already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (983 as i32), ipa_ep_idx) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d EP %d already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (983 as i32), ipa_ep_idx);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d EP %d already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (983 as i32), ipa_ep_idx);
                                }
                            }
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                if ((*(ep)).gsi_offload_state) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d WIGIG channel bad state 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (989 as i32), (*(ep)).gsi_offload_state) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d WIGIG channel bad state 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (989 as i32), (*(ep)).gsi_offload_state);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d WIGIG channel bad state 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (989 as i32), (*(ep)).gsi_offload_state);
                                }
                            }
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                ep_gsi = ipa_get_gsi_ep_info(rx_client);
                if (!(!(ep_gsi).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (996 as i32), rx_client) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (996 as i32), rx_client);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (996 as i32), rx_client);
                                }
                            }
                        }
                    }
                    return ((1 as i32)).wrapping_neg();
                }
                memset(((ep) as *mut core::ffi::c_void), (0 as i32), (472 as u64));
                {
                    (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *mut u8) });
                    (log_info).line = (1002 as i32);
                    (log_info).r#type = (((1 as i32)) as u32);
                    (log_info).id_string = ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8);
                    ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                }
                (*(ep)).valid = (1 as i32);
                (*(ep)).client = rx_client;
                result = ipa3_disable_data_path(((ipa_ep_idx) as u32));
                if (result) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1010 as i32), result, ipa_ep_idx) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1010 as i32), result, ipa_ep_idx);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1010 as i32), result, ipa_ep_idx);
                                }
                            }
                        }
                    }
                    {
                        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *mut u8) });
                        (log_info__1).line = (1011 as i32);
                        (log_info__1).r#type = (((1 as i32)) as u32);
                        (log_info__1).id_string = ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8);
                        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                is_smmu_enabled = (!((*((((&raw mut (*(ipa3_ctx)).s1_bypass_arr)) as *mut bool)).wrapping_offset(((4 as i32)) as isize))));
                if is_smmu_enabled {
                    input_smmu = ((r#in) as *mut ipa_wigig_conn_rx_in_params_smmu);
                    dbuff_smmu = (((&raw mut (*(input_smmu)).dbuff_smmu)) as *mut ipa_wigig_rx_pipe_data_buffer_info_smmu);
                    (*(ep)).client_notify = (*(input_smmu)).notify;
                    (*(ep)).r#priv = (*(input_smmu)).r#priv;
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d desc_ring_base_iova 0x%llX desc_ring_size %d status_ring_base_iova 0x%llX status_ring_size %d\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1029 as i32), ((*(input_smmu)).pipe_smmu).desc_ring_base_iova, ((((*(input_smmu)).pipe_smmu).desc_ring_size) as i32), ((*(input_smmu)).pipe_smmu).status_ring_base_iova, ((((*(input_smmu)).pipe_smmu).status_ring_size) as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d desc_ring_base_iova 0x%llX desc_ring_size %d status_ring_base_iova 0x%llX status_ring_size %d\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1029 as i32), ((*(input_smmu)).pipe_smmu).desc_ring_base_iova, ((((*(input_smmu)).pipe_smmu).desc_ring_size) as i32), ((*(input_smmu)).pipe_smmu).status_ring_base_iova, ((((*(input_smmu)).pipe_smmu).status_ring_size) as i32));
                                }
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d data_buffer_base_iova 0x%llX data_buffer_size %d\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1032 as i32), (*(dbuff_smmu)).data_buffer_base_iova, ((*(input_smmu)).dbuff_smmu).data_buffer_size);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d data_buffer_base_iova 0x%llX data_buffer_size %d\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1032 as i32), (*(dbuff_smmu)).data_buffer_base_iova, ((*(input_smmu)).dbuff_smmu).data_buffer_size);
                                }
                            }
                        }
                    }
                    if ((((((((((*(dbuff_smmu)).data_buffer_base_iova) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32)) & ((4294967040 as u32)))) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d data_buffers_base_address_msb is over the 8 bit limit (0x%llX)\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1039 as i32), (*(dbuff_smmu)).data_buffer_base_iova) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d data_buffers_base_address_msb is over the 8 bit limit (0x%llX)\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1039 as i32), (*(dbuff_smmu)).data_buffer_base_iova);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d data_buffers_base_address_msb is over the 8 bit limit (0x%llX)\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1039 as i32), (*(dbuff_smmu)).data_buffer_base_iova);
                                    }
                                }
                            }
                        }
                        {
                            (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *mut u8) });
                            (log_info__2).line = (1040 as i32);
                            (log_info__2).r#type = (((1 as i32)) as u32);
                            (log_info__2).id_string = ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8);
                            ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
                        }
                        return ((14 as i32)).wrapping_neg();
                    }
                    if ((((*(dbuff_smmu)).data_buffer_size) >> (((16 as i32)) as u32))) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d data_buffer_size is over the 16 bit limit (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1046 as i32), (*(dbuff_smmu)).data_buffer_size) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d data_buffer_size is over the 16 bit limit (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1046 as i32), (*(dbuff_smmu)).data_buffer_size);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d data_buffer_size is over the 16 bit limit (%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1046 as i32), (*(dbuff_smmu)).data_buffer_size);
                                    }
                                }
                            }
                        }
                        {
                            (log_info__3).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *mut u8) });
                            (log_info__3).line = (1047 as i32);
                            (log_info__3).r#type = (((1 as i32)) as u32);
                            (log_info__3).id_string = ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8);
                            ipa3_dec_client_disable_clks((((&raw mut (log_info__3))) as *mut ipa_active_client_logging_info));
                        }
                        return ((14 as i32)).wrapping_neg();
                    }
                } else {
                    input = ((r#in) as *mut ipa_wigig_conn_rx_in_params);
                    (*(ep)).client_notify = (*(input)).notify;
                    (*(ep)).r#priv = (*(input)).r#priv;
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d desc_ring_base_pa %pa desc_ring_size %d status_ring_base_pa %pa status_ring_size %d\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1060 as i32), (((&raw mut ((*(input)).pipe).desc_ring_base_pa)) as *mut u64), ((((*(input)).pipe).desc_ring_size) as i32), (((&raw mut ((*(input)).pipe).status_ring_base_pa)) as *mut u64), ((((*(input)).pipe).status_ring_size) as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d desc_ring_base_pa %pa desc_ring_size %d status_ring_base_pa %pa status_ring_size %d\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1060 as i32), (((&raw mut ((*(input)).pipe).desc_ring_base_pa)) as *mut u64), ((((*(input)).pipe).desc_ring_size) as i32), (((&raw mut ((*(input)).pipe).status_ring_base_pa)) as *mut u64), ((((*(input)).pipe).status_ring_size) as i32));
                                }
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d data_buffer_base_pa %pa data_buffer_size %d\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1063 as i32), (((&raw mut ((*(input)).dbuff).data_buffer_base_pa)) as *mut u64), ((*(input)).dbuff).data_buffer_size);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d data_buffer_base_pa %pa data_buffer_size %d\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1063 as i32), (((&raw mut ((*(input)).dbuff).data_buffer_base_pa)) as *mut u64), ((*(input)).dbuff).data_buffer_size);
                                }
                            }
                        }
                    }
                    if (((((((((((*(input)).dbuff).data_buffer_base_pa) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32)) & ((4294967040 as u32)))) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d data_buffers_base_address_msb is over the 8 bit limit (0x%pa)\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1069 as i32), (((&raw mut ((*(input)).dbuff).data_buffer_base_pa)) as *mut u64)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d data_buffers_base_address_msb is over the 8 bit limit (0x%pa)\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1069 as i32), (((&raw mut ((*(input)).dbuff).data_buffer_base_pa)) as *mut u64));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d data_buffers_base_address_msb is over the 8 bit limit (0x%pa)\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1069 as i32), (((&raw mut ((*(input)).dbuff).data_buffer_base_pa)) as *mut u64));
                                    }
                                }
                            }
                        }
                        {
                            (log_info__4).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *mut u8) });
                            (log_info__4).line = (1070 as i32);
                            (log_info__4).r#type = (((1 as i32)) as u32);
                            (log_info__4).id_string = ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8);
                            ipa3_dec_client_disable_clks((((&raw mut (log_info__4))) as *mut ipa_active_client_logging_info));
                        }
                        return ((14 as i32)).wrapping_neg();
                    }
                    if (((((*(input)).dbuff).data_buffer_size) >> (((16 as i32)) as u32))) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d data_buffer_size is over the 16 bit limit (0x%X)\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1076 as i32), ((*(input)).dbuff).data_buffer_size) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d data_buffer_size is over the 16 bit limit (0x%X)\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1076 as i32), ((*(input)).dbuff).data_buffer_size);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d data_buffer_size is over the 16 bit limit (0x%X)\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1076 as i32), ((*(input)).dbuff).data_buffer_size);
                                    }
                                }
                            }
                        }
                        {
                            (log_info__5).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *mut u8) });
                            (log_info__5).line = (1077 as i32);
                            (log_info__5).r#type = (((1 as i32)) as u32);
                            (log_info__5).id_string = ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8);
                            ipa3_dec_client_disable_clks((((&raw mut (log_info__5))) as *mut ipa_active_client_logging_info));
                        }
                        return ((14 as i32)).wrapping_neg();
                    }
                }
                memset((((((&raw mut (ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
                ((ep_cfg).nat).nat_en = (((1 as i32)) as u32);
                ((ep_cfg).hdr).hdr_len = (((14 as i32)) as u32);
                ((ep_cfg).hdr).hdr_ofst_pkt_size_valid = (0 as u32);
                ((ep_cfg).hdr).hdr_ofst_pkt_size = (0 as u32);
                ((ep_cfg).hdr).hdr_additional_const_len = (0 as u32);
                ((ep_cfg).hdr_ext).hdr_little_endian = ((1 as i32)) != 0;
                ((ep_cfg).hdr).hdr_ofst_metadata_valid = (0 as u32);
                ((ep_cfg).hdr).hdr_metadata_reg_valid = (((1 as i32)) as u32);
                ((ep_cfg).mode).mode = (0 as u32);
                if (ipa3_cfg_ep(((ipa_ep_idx) as u32), (((((&raw mut (ep_cfg))) as *mut ipa_ep_cfg)) as *const ipa_ep_cfg))) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail to setup rx pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1095 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to setup rx pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1095 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to setup rx pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1095 as i32));
                                }
                            }
                        }
                    }
                    result = ((14 as i32)).wrapping_neg();
                    break '__lbl_fail;
                }
                if is_smmu_enabled {
                    result = ipa3_wigig_smmu_map_channel(((1 as i32)) != 0, (((&raw mut (*(input_smmu)).pipe_smmu)) as *mut ipa_wigig_pipe_setup_info_smmu), (((((&raw mut (*(input_smmu)).dbuff_smmu)) as *mut ipa_wigig_rx_pipe_data_buffer_info_smmu)) as *mut core::ffi::c_void), ((1 as i32)) != 0);
                    if (result) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d failed to setup rx pipe smmu map\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1106 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to setup rx pipe smmu map\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1106 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to setup rx pipe smmu map\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1106 as i32));
                                    }
                                }
                            }
                        }
                        result = ((14 as i32)).wrapping_neg();
                        break '__lbl_fail;
                    }
                    pipe_info = (((((&raw mut (*(input_smmu)).pipe_smmu)) as *mut ipa_wigig_pipe_setup_info_smmu)) as *mut core::ffi::c_void);
                    buff = (((((&raw mut (*(input_smmu)).dbuff_smmu)) as *mut ipa_wigig_rx_pipe_data_buffer_info_smmu)) as *mut core::ffi::c_void);
                    status_ring_HWHEAD_pa = ((*(input_smmu)).pipe_smmu).status_ring_HWHEAD_pa;
                } else {
                    pipe_info = (((((&raw mut (*(input)).pipe)) as *mut ipa_wigig_pipe_setup_info)) as *mut core::ffi::c_void);
                    buff = (((((&raw mut (*(input)).dbuff)) as *mut ipa_wigig_rx_pipe_data_buffer_info)) as *mut core::ffi::c_void);
                    status_ring_HWHEAD_pa = ((*(input)).pipe).status_ring_HWHEAD_pa;
                }
                result = ipa3_wigig_config_gsi(((1 as i32)) != 0, is_smmu_enabled, pipe_info, buff, ep_gsi, ep);
                if (result) != 0 {
                    break '__lbl_fail_gsi;
                }
                result = ipa3_wigig_config_uc(((1 as i32)) != 0, ((1 as i32)) != 0, (0 as u8), (((*(ep_gsi)).ipa_gsi_chan_num) as u8), status_ring_HWHEAD_pa);
                if (result) != 0 {
                    break '__lbl_fail_uc_config;
                }
                ipa3_install_dflt_flt_rules(((ipa_ep_idx) as u32));
                (*(out)).client = (((86 as i32)) as u32);
                { let __lp = ((&raw mut (*(ep)).gsi_offload_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
                {
                    (log_info__6).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *mut u8) });
                    (log_info__6).line = (1142 as i32);
                    (log_info__6).r#type = (((1 as i32)) as u32);
                    (log_info__6).id_string = ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8);
                    ipa3_dec_client_disable_clks((((&raw mut (log_info__6))) as *mut ipa_active_client_logging_info));
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d wigig rx pipe connected successfully\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1144 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d wigig rx pipe connected successfully\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1144 as i32));
                            }
                        }
                    }
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1145 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8), (1145 as i32));
                            }
                        }
                    }
                }
                return (0 as i32);
            } // label: fail_uc_config
            ipa3_release_gsi_channel(((ipa_ep_idx) as u32));
        } // label: fail_gsi
        if !(input_smmu).is_null() {
            ipa3_wigig_smmu_map_channel(((1 as i32)) != 0, (((&raw mut (*(input_smmu)).pipe_smmu)) as *mut ipa_wigig_pipe_setup_info_smmu), (((((&raw mut (*(input_smmu)).dbuff_smmu)) as *mut ipa_wigig_rx_pipe_data_buffer_info_smmu)) as *mut core::ffi::c_void), ((0 as i32)) != 0);
        }
    } // label: fail
    {
        (log_info__7).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *mut u8) });
        (log_info__7).line = (1157 as i32);
        (log_info__7).r#type = (((1 as i32)) as u32);
        (log_info__7).id_string = ((b"ipa3_conn_wigig_rx_pipe_i\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__7))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 1162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_conn_wigig_client_i(mut r#in: *mut core::ffi::c_void, mut out: *mut ipa_wigig_conn_out_params, mut tx_notify: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u64)>, mut r#priv: *mut core::ffi::c_void) -> i32 {
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_cfg: ipa_ep_cfg = core::mem::zeroed::<ipa_ep_cfg>();
    let mut tx_client: u32 = 0 as u32;
    let mut is_smmu_enabled: bool = false;
    let mut input_smmu: *mut ipa_wigig_conn_tx_in_params_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_conn_tx_in_params_smmu);
    let mut input: *mut ipa_wigig_conn_tx_in_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_conn_tx_in_params);
    let mut ep_gsi: *const ipa_gsi_ep_config = (core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_gsi_ep_config);
    let mut aggr_byte_limit: u32 = 0 as u32;
    let mut result: i32 = 0 as i32;
    let mut pipe_info: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut buff: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut desc_ring_HWHEAD_pa: u64 = 0 as u64;
    let mut wifi_ch: u8 = 0 as u8;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_fail: {
        '__lbl_fail_gsi: {
            '__lbl_fail_uc_config: {
                input_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_conn_tx_in_params_smmu);
                input = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_conn_tx_in_params);
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1182 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1182 as i32));
                            }
                        }
                    }
                }
                is_smmu_enabled = (!((*((((&raw mut (*(ipa3_ctx)).s1_bypass_arr)) as *mut bool)).wrapping_offset(((4 as i32)) as isize))));
                if is_smmu_enabled {
                    input_smmu = ((r#in) as *mut ipa_wigig_conn_tx_in_params_smmu);
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d desc_ring_base_iova 0x%llX desc_ring_size %d status_ring_base_iova 0x%llX status_ring_size %d\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1193 as i32), ((*(input_smmu)).pipe_smmu).desc_ring_base_iova, ((((*(input_smmu)).pipe_smmu).desc_ring_size) as i32), ((*(input_smmu)).pipe_smmu).status_ring_base_iova, ((((*(input_smmu)).pipe_smmu).status_ring_size) as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d desc_ring_base_iova 0x%llX desc_ring_size %d status_ring_base_iova 0x%llX status_ring_size %d\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1193 as i32), ((*(input_smmu)).pipe_smmu).desc_ring_base_iova, ((((*(input_smmu)).pipe_smmu).desc_ring_size) as i32), ((*(input_smmu)).pipe_smmu).status_ring_base_iova, ((((*(input_smmu)).pipe_smmu).status_ring_size) as i32));
                                }
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d num buffers %d, data buffer size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1196 as i32), ((*(input_smmu)).dbuff_smmu).num_buffers, ((*(input_smmu)).dbuff_smmu).data_buffer_size);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d num buffers %d, data buffer size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1196 as i32), ((*(input_smmu)).dbuff_smmu).num_buffers, ((*(input_smmu)).dbuff_smmu).data_buffer_size);
                                }
                            }
                        }
                    }
                    if (ipa3_wigig_tx_bit_to_ep((*(input_smmu)).int_gen_tx_bit_num, (((&raw mut (tx_client))) as *mut u32))) != 0 {
                        return ((22 as i32)).wrapping_neg();
                    }
                    if (((((*(input_smmu)).dbuff_smmu).data_buffer_size) >> (((16 as i32)) as u32))) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d data_buffer_size is over the 16 bit limit (0x%X)\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1205 as i32), ((*(input_smmu)).dbuff_smmu).data_buffer_size) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d data_buffer_size is over the 16 bit limit (0x%X)\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1205 as i32), ((*(input_smmu)).dbuff_smmu).data_buffer_size);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d data_buffer_size is over the 16 bit limit (0x%X)\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1205 as i32), ((*(input_smmu)).dbuff_smmu).data_buffer_size);
                                    }
                                }
                            }
                        }
                        return ((14 as i32)).wrapping_neg();
                    }
                    if ((((((((((*(input_smmu)).pipe_smmu).status_ring_HWHEAD_pa) & ((((1095216660480 as i64)) as u64)))) >> (((32 as i32)) as u32))) as u32)) != (((((((((*(input_smmu)).pipe_smmu).status_ring_HWTAIL_pa) & ((((1095216660480 as i64)) as u64)))) >> (((32 as i32)) as u32))) as u32))) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d status ring HWHEAD and HWTAIL differ in 8 MSbs head 0x%llX tail 0x%llX\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1216 as i32), ((*(input_smmu)).pipe_smmu).status_ring_HWHEAD_pa, ((*(input_smmu)).pipe_smmu).status_ring_HWTAIL_pa) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d status ring HWHEAD and HWTAIL differ in 8 MSbs head 0x%llX tail 0x%llX\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1216 as i32), ((*(input_smmu)).pipe_smmu).status_ring_HWHEAD_pa, ((*(input_smmu)).pipe_smmu).status_ring_HWTAIL_pa);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d status ring HWHEAD and HWTAIL differ in 8 MSbs head 0x%llX tail 0x%llX\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1216 as i32), ((*(input_smmu)).pipe_smmu).status_ring_HWHEAD_pa, ((*(input_smmu)).pipe_smmu).status_ring_HWTAIL_pa);
                                    }
                                }
                            }
                        }
                        return ((14 as i32)).wrapping_neg();
                    }
                    wifi_ch = (*(input_smmu)).int_gen_tx_bit_num;
                    aggr_byte_limit = { let __a: u32 = ((*(input_smmu)).dbuff_smmu).data_buffer_size; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                } else {
                    input = ((r#in) as *mut ipa_wigig_conn_tx_in_params);
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d desc_ring_base_pa %pa desc_ring_size %d status_ring_base_pa %pa status_ring_size %d\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1233 as i32), (((&raw mut ((*(input)).pipe).desc_ring_base_pa)) as *mut u64), ((((*(input)).pipe).desc_ring_size) as i32), (((&raw mut ((*(input)).pipe).status_ring_base_pa)) as *mut u64), ((((*(input)).pipe).status_ring_size) as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d desc_ring_base_pa %pa desc_ring_size %d status_ring_base_pa %pa status_ring_size %d\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1233 as i32), (((&raw mut ((*(input)).pipe).desc_ring_base_pa)) as *mut u64), ((((*(input)).pipe).desc_ring_size) as i32), (((&raw mut ((*(input)).pipe).status_ring_base_pa)) as *mut u64), ((((*(input)).pipe).status_ring_size) as i32));
                                }
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d data_buffer_size %d\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1234 as i32), ((*(input)).dbuff).data_buffer_size);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d data_buffer_size %d\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1234 as i32), ((*(input)).dbuff).data_buffer_size);
                                }
                            }
                        }
                    }
                    if (ipa3_wigig_tx_bit_to_ep((*(input)).int_gen_tx_bit_num, (((&raw mut (tx_client))) as *mut u32))) != 0 {
                        return ((22 as i32)).wrapping_neg();
                    }
                    if (((((*(input)).dbuff).data_buffer_size) >> (((16 as i32)) as u32))) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d data_buffer_size is over the 16 bit limit (0x%X)\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1244 as i32), ((*(input)).dbuff).data_buffer_size) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d data_buffer_size is over the 16 bit limit (0x%X)\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1244 as i32), ((*(input)).dbuff).data_buffer_size);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d data_buffer_size is over the 16 bit limit (0x%X)\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1244 as i32), ((*(input)).dbuff).data_buffer_size);
                                    }
                                }
                            }
                        }
                        return ((14 as i32)).wrapping_neg();
                    }
                    if ((((((((((*(input)).pipe).status_ring_HWHEAD_pa) & ((((1095216660480 as i64)) as u64)))) >> (((32 as i32)) as u32))) as u32)) != (((((((((*(input)).pipe).status_ring_HWTAIL_pa) & ((((1095216660480 as i64)) as u64)))) >> (((32 as i32)) as u32))) as u32))) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d status ring HWHEAD and HWTAIL differ in 8 MSbs head 0x%llX tail 0x%llX\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1255 as i32), ((*(input)).pipe).status_ring_HWHEAD_pa, ((*(input)).pipe).status_ring_HWTAIL_pa) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d status ring HWHEAD and HWTAIL differ in 8 MSbs head 0x%llX tail 0x%llX\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1255 as i32), ((*(input)).pipe).status_ring_HWHEAD_pa, ((*(input)).pipe).status_ring_HWTAIL_pa);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d status ring HWHEAD and HWTAIL differ in 8 MSbs head 0x%llX tail 0x%llX\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1255 as i32), ((*(input)).pipe).status_ring_HWHEAD_pa, ((*(input)).pipe).status_ring_HWTAIL_pa);
                                    }
                                }
                            }
                        }
                        return ((14 as i32)).wrapping_neg();
                    }
                    wifi_ch = (*(input)).int_gen_tx_bit_num;
                    aggr_byte_limit = { let __a: u32 = ((*(input)).dbuff).data_buffer_size; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client type is %d\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1265 as i32), tx_client);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client type is %d\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1265 as i32), tx_client);
                            }
                        }
                    }
                }
                ipa_ep_idx = ipa_get_ep_mapping(tx_client);
                if ((((ipa_ep_idx) == (((1 as i32)).wrapping_neg()))) || (((((ipa_ep_idx) as u32)) >= (ipa3_get_max_num_pipes())))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail to get ep (%d) %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1271 as i32), tx_client, ipa_ep_idx) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to get ep (%d) %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1271 as i32), tx_client, ipa_ep_idx);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to get ep (%d) %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1271 as i32), tx_client, ipa_ep_idx);
                                }
                            }
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context);
                if ((*(ep)).valid) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d EP %d already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1277 as i32), ipa_ep_idx) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d EP %d already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1277 as i32), ipa_ep_idx);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d EP %d already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1277 as i32), ipa_ep_idx);
                                }
                            }
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                if ((*(ep)).gsi_offload_state) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d WIGIG channel bad state 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1283 as i32), (*(ep)).gsi_offload_state) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d WIGIG channel bad state 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1283 as i32), (*(ep)).gsi_offload_state);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d WIGIG channel bad state 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1283 as i32), (*(ep)).gsi_offload_state);
                                }
                            }
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                ep_gsi = ipa_get_gsi_ep_info(tx_client);
                if (!(!(ep_gsi).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1290 as i32), tx_client) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1290 as i32), tx_client);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1290 as i32), tx_client);
                                }
                            }
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                memset(((ep) as *mut core::ffi::c_void), (0 as i32), (472 as u64));
                {
                    (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *mut u8) });
                    (log_info).line = (1295 as i32);
                    (log_info).r#type = (((1 as i32)) as u32);
                    (log_info).id_string = ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8);
                    ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                }
                (*(ep)).valid = (1 as i32);
                (*(ep)).client = tx_client;
                result = ipa3_disable_data_path(((ipa_ep_idx) as u32));
                if (result) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1303 as i32), result, ipa_ep_idx) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1303 as i32), result, ipa_ep_idx);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1303 as i32), result, ipa_ep_idx);
                                }
                            }
                        }
                    }
                    break '__lbl_fail;
                }
                (*(ep)).client_notify = tx_notify;
                (*(ep)).r#priv = r#priv;
                memset((((((&raw mut (ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
                ((ep_cfg).nat).nat_en = (((2 as i32)) as u32);
                ((ep_cfg).hdr).hdr_len = (((14 as i32)) as u32);
                ((ep_cfg).hdr).hdr_ofst_pkt_size_valid = (0 as u32);
                ((ep_cfg).hdr).hdr_ofst_pkt_size = (0 as u32);
                ((ep_cfg).hdr).hdr_additional_const_len = (0 as u32);
                ((ep_cfg).hdr_ext).hdr_little_endian = ((1 as i32)) != 0;
                ((ep_cfg).mode).mode = (0 as u32);
                ((ep_cfg).aggr).aggr_en = (((1 as i32)) as u32);
                ((ep_cfg).aggr).aggr = (((4 as i32)) as u32);
                ((ep_cfg).aggr).aggr_pkt_limit = (((1 as i32)) as u32);
                ((ep_cfg).aggr).aggr_byte_limit = aggr_byte_limit;
                ((ep_cfg).aggr).aggr_hard_byte_limit_en = (((1 as i32)) as u32);
                if (ipa3_cfg_ep(((ipa_ep_idx) as u32), (((((&raw mut (ep_cfg))) as *mut ipa_ep_cfg)) as *const ipa_ep_cfg))) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail to setup rx pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1327 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to setup rx pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1327 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to setup rx pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1327 as i32));
                                }
                            }
                        }
                    }
                    result = ((14 as i32)).wrapping_neg();
                    break '__lbl_fail;
                }
                if is_smmu_enabled {
                    result = ipa3_wigig_smmu_map_channel(((0 as i32)) != 0, (((&raw mut (*(input_smmu)).pipe_smmu)) as *mut ipa_wigig_pipe_setup_info_smmu), (((((&raw mut (*(input_smmu)).dbuff_smmu)) as *mut ipa_wigig_tx_pipe_data_buffer_info_smmu)) as *mut core::ffi::c_void), ((1 as i32)) != 0);
                    if (result) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d failed to setup tx pipe smmu map client %d (ep %d)\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1340 as i32), tx_client, ipa_ep_idx) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to setup tx pipe smmu map client %d (ep %d)\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1340 as i32), tx_client, ipa_ep_idx);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to setup tx pipe smmu map client %d (ep %d)\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1340 as i32), tx_client, ipa_ep_idx);
                                    }
                                }
                            }
                        }
                        result = ((14 as i32)).wrapping_neg();
                        break '__lbl_fail;
                    }
                    pipe_info = (((((&raw mut (*(input_smmu)).pipe_smmu)) as *mut ipa_wigig_pipe_setup_info_smmu)) as *mut core::ffi::c_void);
                    buff = (((((&raw mut (*(input_smmu)).dbuff_smmu)) as *mut ipa_wigig_tx_pipe_data_buffer_info_smmu)) as *mut core::ffi::c_void);
                    desc_ring_HWHEAD_pa = ((*(input_smmu)).pipe_smmu).desc_ring_HWHEAD_pa;
                } else {
                    pipe_info = (((((&raw mut (*(input)).pipe)) as *mut ipa_wigig_pipe_setup_info)) as *mut core::ffi::c_void);
                    buff = (((((&raw mut (*(input)).dbuff)) as *mut ipa_wigig_tx_pipe_data_buffer_info)) as *mut core::ffi::c_void);
                    desc_ring_HWHEAD_pa = ((*(input)).pipe).desc_ring_HWHEAD_pa;
                }
                result = ipa3_wigig_config_gsi(((0 as i32)) != 0, is_smmu_enabled, pipe_info, buff, ep_gsi, ep);
                if (result) != 0 {
                    break '__lbl_fail_gsi;
                }
                result = ipa3_wigig_config_uc(((1 as i32)) != 0, ((0 as i32)) != 0, wifi_ch, (((*(ep_gsi)).ipa_gsi_chan_num) as u8), desc_ring_HWHEAD_pa);
                if (result) != 0 {
                    break '__lbl_fail_uc_config;
                }
                (*(out)).client = tx_client;
                { let __lp = ((&raw mut (*(ep)).gsi_offload_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
                {
                    (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *mut u8) });
                    (log_info__1).line = (1374 as i32);
                    (log_info__1).r#type = (((1 as i32)) as u32);
                    (log_info__1).id_string = ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8);
                    ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d wigig client %d (ep %d) connected successfully\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1377 as i32), tx_client, ipa_ep_idx);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d wigig client %d (ep %d) connected successfully\n\0".as_ptr()) as *const u8), ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8), (1377 as i32), tx_client, ipa_ep_idx);
                            }
                        }
                    }
                }
                return (0 as i32);
            } // label: fail_uc_config
            ipa3_release_gsi_channel(((ipa_ep_idx) as u32));
        } // label: fail_gsi
        if !(input_smmu).is_null() {
            ipa3_wigig_smmu_map_channel(((0 as i32)) != 0, (((&raw mut (*(input_smmu)).pipe_smmu)) as *mut ipa_wigig_pipe_setup_info_smmu), (((((&raw mut (*(input_smmu)).dbuff_smmu)) as *mut ipa_wigig_tx_pipe_data_buffer_info_smmu)) as *mut core::ffi::c_void), ((0 as i32)) != 0);
        }
    } // label: fail
    (*(ep)).valid = (0 as i32);
    {
        (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *mut u8) });
        (log_info__2).line = (1389 as i32);
        (log_info__2).r#type = (((1 as i32)) as u32);
        (log_info__2).id_string = ((b"ipa3_conn_wigig_client_i\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 1394
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_disconn_wigig_pipe_i(mut client: u32, mut pipe_smmu: *mut ipa_wigig_pipe_setup_info_smmu, mut dbuff: *mut core::ffi::c_void) -> i32 {
    let mut is_smmu_enabled: bool = false;
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_gsi: *const ipa_gsi_ep_config = (core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_gsi_ep_config);
    let mut result: i32 = 0 as i32;
    let mut rx: bool = false;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __ret_warn_on__1: i32 = 0 as i32;
    let mut __ret_warn_on__2: i32 = 0 as i32;
    let mut __ret_warn_on__3: i32 = 0 as i32;
    let mut __ret_warn_on__4: i32 = 0 as i32;
    let mut log_info__5: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__6: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_fail: {
        rx = ((0 as i32)) != 0;
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1405 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1405 as i32));
                    }
                }
            }
        }
        ipa_ep_idx = ipa_get_ep_mapping(client);
        if ((((ipa_ep_idx) == (((1 as i32)).wrapping_neg()))) || (((((ipa_ep_idx) as u32)) >= (ipa3_get_max_num_pipes())))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to get ep (%d) %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1411 as i32), client, ipa_ep_idx) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to get ep (%d) %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1411 as i32), client, ipa_ep_idx);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to get ep (%d) %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1411 as i32), client, ipa_ep_idx);
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context);
        if (!(((*(ep)).valid) != 0)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Invalid EP\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1417 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid EP\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1417 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid EP\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1417 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        ep_gsi = ipa_get_gsi_ep_info(client);
        if (!(!(ep_gsi).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1424 as i32), client) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1424 as i32), client);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1424 as i32), client);
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if (((((*(ep)).gsi_offload_state) as u64)) != ((1 as u64))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d client in bad state(client %d) 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1430 as i32), client, (*(ep)).gsi_offload_state) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client in bad state(client %d) 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1430 as i32), client, (*(ep)).gsi_offload_state);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client in bad state(client %d) 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1430 as i32), client, (*(ep)).gsi_offload_state);
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if ((client) == ((((86 as i32)) as u32))) {
            rx = ((1 as i32)) != 0;
        }
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (1437 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        result = ipa3_release_gsi_channel(((ipa_ep_idx) as u32));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to deallocate channel\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1442 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to deallocate channel\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1442 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to deallocate channel\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1442 as i32));
                        }
                    }
                }
            }
            break '__lbl_fail;
        }
        result = ipa3_wigig_config_uc(((0 as i32)) != 0, rx, (0 as u8), (((*(ep_gsi)).ipa_gsi_chan_num) as u8), (0 as u64));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed uC channel teardown %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1451 as i32), result) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed uC channel teardown %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1451 as i32), result);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed uC channel teardown %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1451 as i32), result);
                        }
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_wigig_i_96();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        }
        is_smmu_enabled = (!((*((((&raw mut (*(ipa3_ctx)).s1_bypass_arr)) as *mut bool)).wrapping_offset(((4 as i32)) as isize))));
        if is_smmu_enabled {
            if (((!(!(pipe_smmu).is_null()))) || ((!(!(dbuff).is_null())))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d smmu input is null %pK %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1459 as i32), pipe_smmu, dbuff) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d smmu input is null %pK %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1459 as i32), pipe_smmu, dbuff);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d smmu input is null %pK %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1459 as i32), pipe_smmu, dbuff);
                            }
                        }
                    }
                }
                { let mut __ret_warn_on__1: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__1) != 0) {
    __kabi_asm_ipam_ipa_wigig_i_97();
}
((core::hint::unlikely((__ret_warn_on__1) != 0)) as i64) };
            } else {
                result = ipa3_wigig_smmu_map_channel(rx, pipe_smmu, dbuff, ((0 as i32)) != 0);
                if (result) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to unmap pipe smmu %d (ep %d)\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1469 as i32), client, ipa_ep_idx) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to unmap pipe smmu %d (ep %d)\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1469 as i32), client, ipa_ep_idx);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to unmap pipe smmu %d (ep %d)\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1469 as i32), client, ipa_ep_idx);
                                }
                            }
                        }
                    }
                    result = ((14 as i32)).wrapping_neg();
                    break '__lbl_fail;
                }
            }
            if rx {
                if (!((list_empty((((((&raw mut (smmu_reg_addr_list))) as *mut list_head)) as *const list_head))) != 0)) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d smmu_reg_addr_list not empty\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1477 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d smmu_reg_addr_list not empty\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1477 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d smmu_reg_addr_list not empty\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1477 as i32));
                                }
                            }
                        }
                    }
                    { let mut __ret_warn_on__2: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__2) != 0) {
    __kabi_asm_ipam_ipa_wigig_i_98();
}
((core::hint::unlikely((__ret_warn_on__2) != 0)) as i64) };
                }
                if (!((list_empty((((((&raw mut (smmu_ring_addr_list))) as *mut list_head)) as *const list_head))) != 0)) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d smmu_ring_addr_list not empty\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1482 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d smmu_ring_addr_list not empty\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1482 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d smmu_ring_addr_list not empty\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1482 as i32));
                                }
                            }
                        }
                    }
                    { let mut __ret_warn_on__3: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__3) != 0) {
    __kabi_asm_ipam_ipa_wigig_i_99();
}
((core::hint::unlikely((__ret_warn_on__3) != 0)) as i64) };
                }
            }
        } else {
            if ((!(pipe_smmu).is_null()) || (!(dbuff).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d smmu input is not null %pK %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1488 as i32), pipe_smmu, dbuff) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d smmu input is not null %pK %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1488 as i32), pipe_smmu, dbuff);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d smmu input is not null %pK %pK\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1488 as i32), pipe_smmu, dbuff);
                            }
                        }
                    }
                }
                { let mut __ret_warn_on__4: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__4) != 0) {
    __kabi_asm_ipam_ipa_wigig_i_100();
}
((core::hint::unlikely((__ret_warn_on__4) != 0)) as i64) };
            }
        }
        memset(((ep) as *mut core::ffi::c_void), (0 as i32), (480u64));
        (*(ep)).gsi_offload_state = (0 as u32);
        {
            (log_info__5).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *mut u8) });
            (log_info__5).line = (1496 as i32);
            (log_info__5).r#type = (((1 as i32)) as u32);
            (log_info__5).id_string = ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8);
            ipa3_dec_client_disable_clks((((&raw mut (log_info__5))) as *mut ipa_active_client_logging_info));
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1498 as i32), ipa_ep_idx);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1498 as i32), ipa_ep_idx);
                    }
                }
            }
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1500 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8), (1500 as i32));
                    }
                }
            }
        }
        return (0 as i32);
    } // label: fail
    {
        (log_info__6).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *mut u8) });
        (log_info__6).line = (1504 as i32);
        (log_info__6).r#type = (((1 as i32)) as u32);
        (log_info__6).id_string = ((b"ipa3_disconn_wigig_pipe_i\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__6))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 1509
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_wigig_uc_msi_init(mut init: bool, mut periph_baddr_pa: u64, mut pseudo_cause_pa: u64, mut int_gen_tx_pa: u64, mut int_gen_rx_pa: u64, mut dma_ep_misc_pa: u64) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut cmd: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut command: u32 = 0 as u32;
    let mut map: bool = false;
    let mut __x: u64 = 0 as u64;
    let mut __x__1: u64 = 0 as u64;
    let mut __x__2: u64 = 0 as u64;
    let mut __x__3: u64 = 0 as u64;
    let mut cmd_data: *mut IpaHwPeripheralInitCmdData_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwPeripheralInitCmdData_t);
    let mut cmd_data__4: *mut IpaHwPeripheralDeinitCmdData_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwPeripheralDeinitCmdData_t);
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__5: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__6: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut __x__7: u64 = 0 as u64;
    let mut __x__8: u64 = 0 as u64;
    let mut __x__9: u64 = 0 as u64;
    let mut __x__10: u64 = 0 as u64;
    '__lbl_fail: {
        '__lbl_fail_gen_tx: {
            '__lbl_fail_gen_rx: {
                '__lbl_fail_dma_ep_misc: {
                    '__lbl_fail_alloc: {
                        '__lbl_fail_command: {
                            map = ((0 as i32)) != 0;
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d params: %s, %pa, %pa, %pa, %pa, %pa\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1527 as i32), (if (((init) as i32)) != 0 { ((b"init\0".as_ptr()) as *mut u8) } else { ((b"deInit\0".as_ptr()) as *mut u8) }), (((&raw mut (periph_baddr_pa))) as *mut u64), (((&raw mut (pseudo_cause_pa))) as *mut u64), (((&raw mut (int_gen_tx_pa))) as *mut u64), (((&raw mut (int_gen_rx_pa))) as *mut u64), (((&raw mut (dma_ep_misc_pa))) as *mut u64));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d params: %s, %pa, %pa, %pa, %pa, %pa\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1527 as i32), (if (((init) as i32)) != 0 { ((b"init\0".as_ptr()) as *mut u8) } else { ((b"deInit\0".as_ptr()) as *mut u8) }), (((&raw mut (periph_baddr_pa))) as *mut u64), (((&raw mut (pseudo_cause_pa))) as *mut u64), (((&raw mut (int_gen_tx_pa))) as *mut u64), (((&raw mut (int_gen_rx_pa))) as *mut u64), (((&raw mut (dma_ep_misc_pa))) as *mut u64));
                                        }
                                    }
                                }
                            }
                            if (!((*((((&raw mut (*(ipa3_ctx)).s1_bypass_arr)) as *mut bool)).wrapping_offset(((3 as i32)) as isize)))) {
                                if init {
                                    map = ((1 as i32)) != 0;
                                }
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d SMMU enabled, map %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1534 as i32), ((map) as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d SMMU enabled, map %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1534 as i32), ((map) as i32));
                                            }
                                        }
                                    }
                                }
                                result = ipa3_smmu_map_peer_reg({ let mut __x: u64 = pseudo_cause_pa;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, map, (((3 as i32)) as u32));
                                if (result) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to %s pseudo_cause reg %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1544 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to %s pseudo_cause reg %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1544 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to %s pseudo_cause reg %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1544 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                        }
                                    }
                                    break '__lbl_fail;
                                }
                                result = ipa3_smmu_map_peer_reg({ let mut __x__1: u64 = int_gen_tx_pa;
((__x__1).wrapping_sub({ let __a: u64 = __x__1; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, map, (((3 as i32)) as u32));
                                if (result) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to %s int_gen_tx reg %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1556 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to %s int_gen_tx reg %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1556 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to %s int_gen_tx reg %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1556 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                        }
                                    }
                                    break '__lbl_fail_gen_tx;
                                }
                                result = ipa3_smmu_map_peer_reg({ let mut __x__2: u64 = int_gen_rx_pa;
((__x__2).wrapping_sub({ let __a: u64 = __x__2; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, map, (((3 as i32)) as u32));
                                if (result) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to %s int_gen_rx reg %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1568 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to %s int_gen_rx reg %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1568 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to %s int_gen_rx reg %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1568 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                        }
                                    }
                                    break '__lbl_fail_gen_rx;
                                }
                                result = ipa3_smmu_map_peer_reg({ let mut __x__3: u64 = dma_ep_misc_pa;
((__x__3).wrapping_sub({ let __a: u64 = __x__3; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, map, (((3 as i32)) as u32));
                                if (result) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to %s dma_ep_misc reg %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1580 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to %s dma_ep_misc reg %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1580 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to %s dma_ep_misc reg %d\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1580 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                                                }
                                            }
                                        }
                                    }
                                    break '__lbl_fail_dma_ep_misc;
                                }
                            }
                            if init {
                                (cmd).size = (((12u64)) as u32);
                                (cmd).base = dma_alloc_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (((&raw mut (cmd).phys_base)) as *mut u64), (3264 as u32));
                                if (((cmd).base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1593 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1593 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1593 as i32));
                                                }
                                            }
                                        }
                                    }
                                    result = ((12 as i32)).wrapping_neg();
                                    if map {
                                        break '__lbl_fail_alloc;
                                    }
                                    return result;
                                }
                                cmd_data = (((cmd).base) as *mut IpaHwPeripheralInitCmdData_t);
                                core::ptr::write_unaligned(((&raw mut (*(cmd_data)).protocol)) as *mut u32, (((2 as i32)) as u32));
                                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(cmd_data)).Init_params)) as *mut IpaHwPeripheralInitCmd)).W11AdInit_params)) as *mut IpaHw11adInitCmdData_t)).periph_baddr_msb)) as *mut u32, ((((((periph_baddr_pa) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32));
                                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(cmd_data)).Init_params)) as *mut IpaHwPeripheralInitCmd)).W11AdInit_params)) as *mut IpaHw11adInitCmdData_t)).periph_baddr_lsb)) as *mut u32, ((((periph_baddr_pa) & ((((4294967295 as u32)) as u64)))) as u32));
                                command = (((195 as i32)) as u32);
                            } else {
                                (cmd).size = (((8u64)) as u32);
                                (cmd).base = dma_alloc_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (((&raw mut (cmd).phys_base)) as *mut u64), (3264 as u32));
                                if (((cmd).base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1613 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1613 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1613 as i32));
                                                }
                                            }
                                        }
                                    }
                                    result = ((12 as i32)).wrapping_neg();
                                    if map {
                                        break '__lbl_fail_alloc;
                                    }
                                    return result;
                                }
                                cmd_data__4 = (((cmd).base) as *mut IpaHwPeripheralDeinitCmdData_t);
                                core::ptr::write_unaligned(((&raw mut (*(cmd_data__4)).protocol)) as *mut u32, (((2 as i32)) as u32));
                                command = (((196 as i32)) as u32);
                            }
                            {
                                (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *mut u8) });
                                (log_info).line = (1624 as i32);
                                (log_info).r#type = (((1 as i32)) as u32);
                                (log_info).id_string = ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8);
                                ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                            }
                            result = ipa3_uc_send_cmd((((cmd).phys_base) as u32), command, (((192 as i32)) as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
                            if (result) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d fail to %s uc MSI config\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1631 as i32), (if (((init) as i32)) != 0 { ((b"init\0".as_ptr()) as *mut u8) } else { ((b"deinit\0".as_ptr()) as *mut u8) })) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to %s uc MSI config\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1631 as i32), (if (((init) as i32)) != 0 { ((b"init\0".as_ptr()) as *mut u8) } else { ((b"deinit\0".as_ptr()) as *mut u8) }));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to %s uc MSI config\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1631 as i32), (if (((init) as i32)) != 0 { ((b"init\0".as_ptr()) as *mut u8) } else { ((b"deinit\0".as_ptr()) as *mut u8) }));
                                            }
                                        }
                                    }
                                }
                                break '__lbl_fail_command;
                            }
                            dma_free_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (cmd).base, (cmd).phys_base);
                            {
                                (log_info__5).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *mut u8) });
                                (log_info__5).line = (1637 as i32);
                                (log_info__5).r#type = (((1 as i32)) as u32);
                                (log_info__5).id_string = ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8);
                                ipa3_dec_client_disable_clks((((&raw mut (log_info__5))) as *mut ipa_active_client_logging_info));
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1639 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8), (1639 as i32));
                                        }
                                    }
                                }
                            }
                            return (0 as i32);
                        } // label: fail_command
                        dma_free_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (cmd).base, (cmd).phys_base);
                        {
                            (log_info__6).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *mut u8) });
                            (log_info__6).line = (1646 as i32);
                            (log_info__6).r#type = (((1 as i32)) as u32);
                            (log_info__6).id_string = ((b"ipa3_wigig_uc_msi_init\0".as_ptr()) as *const u8);
                            ipa3_dec_client_disable_clks((((&raw mut (log_info__6))) as *mut ipa_active_client_logging_info));
                        }
                    } // label: fail_alloc
                    ipa3_smmu_map_peer_reg({ let mut __x__7: u64 = dma_ep_misc_pa;
((__x__7).wrapping_sub({ let __a: u64 = __x__7; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, (!(map)), (((3 as i32)) as u32));
                } // label: fail_dma_ep_misc
                ipa3_smmu_map_peer_reg({ let mut __x__8: u64 = int_gen_rx_pa;
((__x__8).wrapping_sub({ let __a: u64 = __x__8; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, (!(map)), (((3 as i32)) as u32));
            } // label: fail_gen_rx
            ipa3_smmu_map_peer_reg({ let mut __x__9: u64 = int_gen_tx_pa;
((__x__9).wrapping_sub({ let __a: u64 = __x__9; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, (!(map)), (((3 as i32)) as u32));
        } // label: fail_gen_tx
        ipa3_smmu_map_peer_reg({ let mut __x__10: u64 = pseudo_cause_pa;
((__x__10).wrapping_sub({ let __a: u64 = __x__10; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, (!(map)), (((3 as i32)) as u32));
    } // label: fail
    return result;
    0 as i32
}

// source line 1664
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_enable_wigig_pipe_i(mut client: u32) -> i32 {
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_cfg_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    let mut retry_cnt: i32 = 0 as i32;
    let mut val: u64 = 0 as u64;
    let mut holb_max_cnt: u32 = 0 as u32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut val__1: u64 = 0 as u64;
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                retry_cnt = (0 as i32);
                holb_max_cnt = (((*(ipa3_ctx)).uc_ctx).holb_monitor).max_cnt_11ad;
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1673 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1673 as i32));
                            }
                        }
                    }
                }
                ipa_ep_idx = ipa_get_ep_mapping(client);
                if ((((ipa_ep_idx) == (((1 as i32)).wrapping_neg()))) || (((((ipa_ep_idx) as u32)) >= (ipa3_get_max_num_pipes())))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail to get ep (%d) %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1679 as i32), client, ipa_ep_idx) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to get ep (%d) %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1679 as i32), client, ipa_ep_idx);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to get ep (%d) %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1679 as i32), client, ipa_ep_idx);
                                }
                            }
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context);
                if (!(((*(ep)).valid) != 0)) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Invalid EP\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1686 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid EP\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1686 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid EP\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1686 as i32));
                                }
                            }
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                if (((((*(ep)).gsi_offload_state) as u64)) != ((1 as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d WIGIG channel bad state 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1692 as i32), (*(ep)).gsi_offload_state) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d WIGIG channel bad state 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1692 as i32), (*(ep)).gsi_offload_state);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d WIGIG channel bad state 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1692 as i32), (*(ep)).gsi_offload_state);
                                }
                            }
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                {
                    (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *mut u8) });
                    (log_info).line = (1696 as i32);
                    (log_info).r#type = (0 as u32);
                    (log_info).id_string = (if ((((client) < ((0 as u32)))) || (((client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((client) as isize)) });
                    ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                }
                res = ipa3_enable_data_path(((ipa_ep_idx) as u32));
                if (res) != 0 {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
                ipa_cfg_ep_ctrl(((ipa_ep_idx) as u32), (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
                val = ((((*(ep)).gsi_mem_info).evt_ring_base_addr).wrapping_add(((((*(ep)).gsi_mem_info).evt_ring_len) as u64)));
                res = gsi_ring_evt_ring_db((*(ep)).gsi_evt_ring_hdl, val);
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail to ring evt ring db %d. hdl=%lu wp=0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1713 as i32), res, (*(ep)).gsi_evt_ring_hdl, val) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to ring evt ring db %d. hdl=%lu wp=0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1713 as i32), res, (*(ep)).gsi_evt_ring_hdl, val);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to ring evt ring db %d. hdl=%lu wp=0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1713 as i32), res, (*(ep)).gsi_evt_ring_hdl, val);
                                }
                            }
                        }
                    }
                    res = ((14 as i32)).wrapping_neg();
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d start channel\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1718 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d start channel\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1718 as i32));
                            }
                        }
                    }
                }
                res = gsi_start_channel((*(ep)).gsi_chan_hdl);
                if ((res) != ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d gsi_start_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1721 as i32), res) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d gsi_start_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1721 as i32), res);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d gsi_start_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1721 as i32), res);
                                }
                            }
                        }
                    }
                    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_wigig_i_101();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                    res = ((14 as i32)).wrapping_neg();
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (((((((((((((((*(ep)).client) == ((((19 as i32)) as u32)))) || ((((*(ep)).client) == ((((13 as i32)) as u32)))))) || ((((*(ep)).client) == ((((11 as i32)) as u32)))))) || ((((*(ep)).client) == ((((87 as i32)) as u32)))))) || ((((*(ep)).client) == ((((89 as i32)) as u32)))))) || ((((*(ep)).client) == ((((91 as i32)) as u32)))))) || ((((*(ep)).client) == ((((93 as i32)) as u32))))) {
                    res = ipa3_uc_client_add_holb_monitor((((*(ep)).gsi_chan_hdl) as u16), (((3 as i32)) as u32), holb_max_cnt, (0 as u8));
                    if (res) != 0 {
                        { {
}
_printk(((b"\x013ipa %s:%d Add HOLB monitor failed for gsi ch %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1732 as i32), (*(ep)).gsi_chan_hdl) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Add HOLB monitor failed for gsi ch %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1732 as i32), (*(ep)).gsi_chan_hdl);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Add HOLB monitor failed for gsi ch %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1732 as i32), (*(ep)).gsi_chan_hdl);
                                }
                            }
                        }
                    }
                }
                if ((client) != ((((86 as i32)) as u32))) {
                    val__1 = ((((((*(ep)).gsi_mem_info).chan_ring_base_addr).wrapping_add(((((*(ep)).gsi_mem_info).chan_ring_len) as u64)))).wrapping_sub((((32 as i32)) as u64)));
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ring ch doorbell (0x%llX) TX %ld\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1744 as i32), val__1, (*(ep)).gsi_chan_hdl);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ring ch doorbell (0x%llX) TX %ld\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1744 as i32), val__1, (*(ep)).gsi_chan_hdl);
                                }
                            }
                        }
                    }
                    res = gsi_ring_ch_ring_db((*(ep)).gsi_chan_hdl, val__1);
                    if (res) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d fail to ring channel db %d. hdl=%lu wp=0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1750 as i32), res, (*(ep)).gsi_chan_hdl, val__1) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to ring channel db %d. hdl=%lu wp=0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1750 as i32), res, (*(ep)).gsi_chan_hdl, val__1);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to ring channel db %d. hdl=%lu wp=0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1750 as i32), res, (*(ep)).gsi_chan_hdl, val__1);
                                    }
                                }
                            }
                        }
                        res = ((14 as i32)).wrapping_neg();
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                }
                { let __lp = ((&raw mut (*(ep)).gsi_offload_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1758 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1758 as i32));
                            }
                        }
                    }
                }
                return (0 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: fail_ring_ch
            1 => {
                res = ipa_stop_gsi_channel(((ipa_ep_idx) as u32));
                if ((((((res) != ((0 as i32)))) && (((res) != (((12 as i32)).wrapping_neg()))))) && (((res) != (((11 as i32)).wrapping_neg())))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to stop channel res = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1766 as i32), res) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to stop channel res = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1766 as i32), res);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to stop channel res = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1766 as i32), res);
                                }
                            }
                        }
                    }
                } else {
                    if ((res) == (((12 as i32)).wrapping_neg())) {
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d GSI stop channel failed retry cnt = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1769 as i32), retry_cnt);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d GSI stop channel failed retry cnt = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1769 as i32), retry_cnt);
                                    }
                                }
                            }
                        }
                        { let __old = retry_cnt; let __nv = (__old).wrapping_add(1); retry_cnt = __nv; __old };
                        if ((retry_cnt) < ((10 as i32))) {
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                    } else {
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d GSI channel %ld STOP\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1774 as i32), (*(ep)).gsi_chan_hdl);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d GSI channel %ld STOP\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_wigig_pipe_i\0".as_ptr()) as *const u8), (1774 as i32), (*(ep)).gsi_chan_hdl);
                                    }
                                }
                            }
                        }
                    }
                }
                res = ((14 as i32)).wrapping_neg();
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: fail_gsi_start
            2 => {
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: fail_ring_evt
            3 => {
                ipa3_disable_data_path(((ipa_ep_idx) as u32));
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: fail_enable_datapath
            4 => {
                {
                    (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *mut u8) });
                    (log_info__2).line = (1781 as i32);
                    (log_info__2).r#type = (0 as u32);
                    (log_info__2).id_string = (if ((((client) < ((0 as u32)))) || (((client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((client) as isize)) });
                    ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
                }
                return res;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1786
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_disable_wigig_pipe_i(mut client: u32) -> i32 {
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_ctrl_scnd: ipahal_ep_cfg_ctrl_scnd = core::mem::zeroed::<ipahal_ep_cfg_ctrl_scnd>();
    let mut ep_cfg_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    let mut disable_force_clear: bool = false;
    let mut source_pipe_bitmask: u32 = 0 as u32;
    let mut source_pipe_reg_idx: u32 = 0 as u32;
    let mut retry_cnt: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ep_ctrl_scnd = { let mut __init: ipahal_ep_cfg_ctrl_scnd = core::mem::zeroed();
__init.endp_delay = ((0 as i32)) != 0;
__init };
                disable_force_clear = ((0 as i32)) != 0;
                source_pipe_bitmask = (0 as u32);
                source_pipe_reg_idx = (0 as u32);
                retry_cnt = (0 as i32);
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1797 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1797 as i32));
                            }
                        }
                    }
                }
                ipa_ep_idx = ipa_get_ep_mapping(client);
                if ((ipa_ep_idx) == (((1 as i32)).wrapping_neg())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail to get ep (%d) %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1802 as i32), client, ipa_ep_idx) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to get ep (%d) %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1802 as i32), client, ipa_ep_idx);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to get ep (%d) %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1802 as i32), client, ipa_ep_idx);
                                }
                            }
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                if ((((ipa_ep_idx) as u32)) >= (ipa3_get_max_num_pipes())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d ep %d out of range.\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1806 as i32), ipa_ep_idx) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep %d out of range.\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1806 as i32), ipa_ep_idx);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep %d out of range.\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1806 as i32), ipa_ep_idx);
                                }
                            }
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context);
                if (!(((*(ep)).valid) != 0)) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Invalid EP\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1813 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid EP\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1813 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid EP\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1813 as i32));
                                }
                            }
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                if (((((*(ep)).gsi_offload_state) as u64)) != ((3 as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d WIGIG channel bad state 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1820 as i32), (*(ep)).gsi_offload_state) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d WIGIG channel bad state 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1820 as i32), (*(ep)).gsi_offload_state);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d WIGIG channel bad state 0x%X\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1820 as i32), (*(ep)).gsi_offload_state);
                                }
                            }
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1824 as i32), ipa_ep_idx);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1824 as i32), ipa_ep_idx);
                            }
                        }
                    }
                }
                if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
                    source_pipe_bitmask = ipahal_get_ep_bit(((ipa_ep_idx) as u32));
                    source_pipe_reg_idx = ipahal_get_ep_reg_idx(((ipa_ep_idx) as u32));
                    res = ipa3_enable_force_clear(((ipa_ep_idx) as u32), ((0 as i32)) != 0, source_pipe_bitmask, source_pipe_reg_idx);
                    if (res) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d failed to force clear %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1836 as i32), res) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to force clear %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1836 as i32), res);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to force clear %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1836 as i32), res);
                                    }
                                }
                            }
                        }
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d remove delay from SCND reg\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1837 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d remove delay from SCND reg\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1837 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d remove delay from SCND reg\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1837 as i32));
                                    }
                                }
                            }
                        }
                        if (*(ipa3_ctx)).ipa_endp_delay_wa_v2 {
                            ipa3_remove_secondary_flow_ctrl((((*(ep)).gsi_chan_hdl) as i32));
                        } else {
                            (ep_ctrl_scnd).endp_delay = ((0 as i32)) != 0;
                            ipahal_write_reg_n_fields((((50 as i32)) as u32), ((ipa_ep_idx) as u32), (((((&raw mut (ep_ctrl_scnd))) as *mut ipahal_ep_cfg_ctrl_scnd)) as *const core::ffi::c_void));
                        }
                    } else {
                        disable_force_clear = ((1 as i32)) != 0;
                    }
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry_gsi_stop
            1 => {
                res = ipa_stop_gsi_channel(((ipa_ep_idx) as u32));
                if ((((((res) != ((0 as i32)))) && (((res) != (((12 as i32)).wrapping_neg()))))) && (((res) != (((11 as i32)).wrapping_neg())))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to stop channel res = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1856 as i32), res) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to stop channel res = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1856 as i32), res);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to stop channel res = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1856 as i32), res);
                                }
                            }
                        }
                    }
                    __kforge_lbl = 2; continue '__kforge_sm;
                } else {
                    if ((res) == (((12 as i32)).wrapping_neg())) {
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d GSI stop channel failed retry cnt = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1860 as i32), retry_cnt);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d GSI stop channel failed retry cnt = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1860 as i32), retry_cnt);
                                    }
                                }
                            }
                        }
                        { let __old = retry_cnt; let __nv = (__old).wrapping_add(1); retry_cnt = __nv; __old };
                        if ((retry_cnt) >= ((10 as i32))) {
                            __kforge_lbl = 2; continue '__kforge_sm;
                        }
                        __kforge_lbl = 1; continue '__kforge_sm;
                    } else {
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d GSI channel %ld STOP\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1866 as i32), (*(ep)).gsi_chan_hdl);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d GSI channel %ld STOP\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1866 as i32), (*(ep)).gsi_chan_hdl);
                                    }
                                }
                            }
                        }
                    }
                }
                res = ipa3_reset_gsi_channel(((ipa_ep_idx) as u32));
                if ((res) != ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Failed to reset chan: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1871 as i32), res) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to reset chan: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1871 as i32), res);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to reset chan: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1871 as i32), res);
                                }
                            }
                        }
                    }
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if disable_force_clear {
                    ipa3_disable_force_clear(((ipa_ep_idx) as u32));
                }
                res = ipa3_disable_data_path(((ipa_ep_idx) as u32));
                if (res) != 0 {
                    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_wigig_i_102();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                    return res;
                }
                if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
                    memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
                    (ep_cfg_ctrl).ipa_ep_delay = ((1 as i32)) != 0;
                    ipa_cfg_ep_ctrl(((ipa_ep_idx) as u32), (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
                }
                { let __lp = ((&raw mut (*(ep)).gsi_offload_state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as u64)))) as u32))); *__lp = __nv; __nv };
                {
                    (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_wigig_i.c\0".as_ptr()) as *mut u8) });
                    (log_info).line = (1893 as i32);
                    (log_info).r#type = (0 as u32);
                    (log_info).id_string = (if ((((ipa3_get_client_mapping(ipa_ep_idx)) < ((0 as u32)))) || (((ipa3_get_client_mapping(ipa_ep_idx)) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(ipa_ep_idx)) as isize)) });
                    ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1894 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_wigig_pipe_i\0".as_ptr()) as *const u8), (1894 as i32));
                            }
                        }
                    }
                }
                return (0 as i32);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: fail_stop_channel
            2 => {
                ipa_assert();
                return res;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1903
unsafe extern "C" fn ipa_wigig_free_msg(mut msg: *mut core::ffi::c_void, mut len: u32, mut r#type: u32) {
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d free msg type:%d, len:%d, buff %pK\0".as_ptr()) as *const u8), ((b"ipa_wigig_free_msg\0".as_ptr()) as *const u8), (1905 as i32), r#type, len, msg);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d free msg type:%d, len:%d, buff %pK\0".as_ptr()) as *const u8), ((b"ipa_wigig_free_msg\0".as_ptr()) as *const u8), (1905 as i32), r#type, len, msg);
                }
            }
        }
    }
    kfree(((msg) as *const core::ffi::c_void));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_free_msg\0".as_ptr()) as *const u8), (1907 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_free_msg\0".as_ptr()) as *const u8), (1907 as i32));
                }
            }
        }
    }
}

// source line 1910
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wigig_send_wlan_msg(mut msg_type: u32, mut netdev_name: *const u8, mut mac: *mut u8) -> i32 {
    let mut msg_meta: ipa_msg_meta = core::mem::zeroed::<ipa_msg_meta>();
    let mut wlan_msg: *mut ipa_wlan_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wlan_msg);
    let mut ret: i32 = 0 as i32;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_send_wlan_msg\0".as_ptr()) as *const u8), (1917 as i32), msg_type);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %d\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_send_wlan_msg\0".as_ptr()) as *const u8), (1917 as i32), msg_type);
                }
            }
        }
    }
    wlan_msg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_wlan_msg);
    if ((wlan_msg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wlan_msg))) {
        return ((12 as i32)).wrapping_neg();
    }
    sized_strscpy((((&raw mut (*(wlan_msg)).name)) as *mut u8), netdev_name, (((32 as i32)) as u64));
    memcpy((((((&raw mut (*(wlan_msg)).mac_addr)) as *mut u8)) as *mut core::ffi::c_void), ((mac) as *const core::ffi::c_void), (((6 as i32)) as u64));
    (msg_meta).msg_len = (((40u64)) as u16);
    (msg_meta).msg_type = ((msg_type) as u8);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d send msg type:%d, len:%d, buff %pK\0".as_ptr()) as *const u8), ((b"ipa_wigig_send_wlan_msg\0".as_ptr()) as *const u8), (1928 as i32), (((msg_meta).msg_type) as i32), (((msg_meta).msg_len) as i32), wlan_msg);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d send msg type:%d, len:%d, buff %pK\0".as_ptr()) as *const u8), ((b"ipa_wigig_send_wlan_msg\0".as_ptr()) as *const u8), (1928 as i32), (((msg_meta).msg_type) as i32), (((msg_meta).msg_len) as i32), wlan_msg);
                }
            }
        }
    }
    ret = ipa_send_msg((((&raw mut (msg_meta))) as *mut ipa_msg_meta), ((wlan_msg) as *mut core::ffi::c_void), Some(ipa_wigig_free_msg));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_send_wlan_msg\0".as_ptr()) as *const u8), (1931 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_send_wlan_msg\0".as_ptr()) as *const u8), (1931 as i32));
                }
            }
        }
    }
    return ret;
}

// source line 1937
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_wigig_send_msg(mut msg_type: i32, mut netdev_name: *const u8, mut mac: *mut u8, mut client: u32, mut to_wigig: bool) -> i32 {
    let mut msg_meta: ipa_msg_meta = core::mem::zeroed::<ipa_msg_meta>();
    let mut wigig_msg: *mut ipa_wigig_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_msg);
    let mut ret: i32 = 0 as i32;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_send_msg\0".as_ptr()) as *const u8), (1945 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa_wigig_send_msg\0".as_ptr()) as *const u8), (1945 as i32));
                }
            }
        }
    }
    wigig_msg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((44u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((44u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_wigig_msg);
    if ((wigig_msg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wigig_msg))) {
        return ((12 as i32)).wrapping_neg();
    }
    sized_strscpy((((&raw mut (*(wigig_msg)).name)) as *mut u8), netdev_name, (((32 as i32)) as u64));
    memcpy((((((&raw mut (*(wigig_msg)).client_mac_addr)) as *mut u8)) as *mut core::ffi::c_void), ((mac) as *const core::ffi::c_void), (((6 as i32)) as u64));
    if ((msg_type) == ((40 as i32))) {
        ((*(wigig_msg)).u).ipa_client = client;
    } else {
        ((*(wigig_msg)).u).to_wigig = ((to_wigig) as u8);
    }
    (msg_meta).msg_type = ((msg_type) as u8);
    (msg_meta).msg_len = (((44u64)) as u16);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d send msg type:%d, len:%d, buff %pK\0".as_ptr()) as *const u8), ((b"ipa_wigig_send_msg\0".as_ptr()) as *const u8), (1961 as i32), (((msg_meta).msg_type) as i32), (((msg_meta).msg_len) as i32), wigig_msg);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d send msg type:%d, len:%d, buff %pK\0".as_ptr()) as *const u8), ((b"ipa_wigig_send_msg\0".as_ptr()) as *const u8), (1961 as i32), (((msg_meta).msg_type) as i32), (((msg_meta).msg_len) as i32), wigig_msg);
                }
            }
        }
    }
    ret = ipa_send_msg((((&raw mut (msg_meta))) as *mut ipa_msg_meta), ((wigig_msg) as *mut core::ffi::c_void), Some(ipa_wigig_free_msg));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_send_msg\0".as_ptr()) as *const u8), (1964 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_wigig_send_msg\0".as_ptr()) as *const u8), (1964 as i32));
                }
            }
        }
    }
    return ret;
}

// source line 1973
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_wigig_init_debugfs_i(mut parent: *mut dentry) -> i32 {
    let mut read_write_mode: u32 = (((436 as i32)) as u32);
    let mut dent: *mut dentry = debugfs_create_dir(((b"ipa_wigig\0".as_ptr()) as *const u8), parent);
    if IS_ERR_OR_NULL(((dent) as *const core::ffi::c_void)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to create folder in debug_fs\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_init_debugfs_i\0".as_ptr()) as *const u8), (1980 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create folder in debug_fs\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_init_debugfs_i\0".as_ptr()) as *const u8), (1980 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create folder in debug_fs\n\0".as_ptr()) as *const u8), ((b"ipa3_wigig_init_debugfs_i\0".as_ptr()) as *const u8), (1980 as i32));
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    wigig_dent = dent;
    debugfs_create_u8(((b"modc\0".as_ptr()) as *const u8), ((read_write_mode) as u16), dent, (((&raw mut (int_modc))) as *mut u8));
    debugfs_create_u16(((b"modt\0".as_ptr()) as *const u8), ((read_write_mode) as u16), dent, (((&raw mut (int_modt))) as *mut u16));
    debugfs_create_u8(((b"rx_mod_th\0".as_ptr()) as *const u8), ((read_write_mode) as u16), dent, (((&raw mut (rx_hwtail_mod_threshold))) as *mut u8));
    debugfs_create_u8(((b"tx_mod_th\0".as_ptr()) as *const u8), ((read_write_mode) as u16), dent, (((&raw mut (tx_hwtail_mod_threshold))) as *mut u8));
    return (0 as i32);
}

